//! Existing readers bypass the writer lock; missing state is created under it.

use crate::{
    ActiveStore, Error,
    error::{filesystem_error, store_error},
};
use bpfman_core::EffectFailure;
use bpfman_fs::{RuntimeDirectory, RuntimeLayout, RuntimeWriter};
use bpfman_lock::AcquireOptions;
use bpfman_store::{
    CommitLoad, LoadRecord, OpenStore, ProgramReader, UnloadObservation, UnloadStore,
};
use std::num::NonZeroU32;
use std::time::Duration;

fn invalid(message: &'static str) -> bpfman_store::Error {
    bpfman_store::Error::new(
        bpfman_store::ErrorKind::InvalidData,
        std::io::Error::other(message),
    )
}

impl<S: OpenStore> ActiveStore<S> {
    pub(super) fn reader(&self) -> S::Reader {
        self.reader.clone()
    }

    pub(super) fn read<T>(
        &self,
        timeout: Duration,
        cancellation: &crate::Cancellation,
        mut operation: impl FnMut(&mut S::Reader) -> Result<T, bpfman_store::Error>,
    ) -> Result<T, Error> {
        read_after_upgrade(&self.runtime, timeout, cancellation, || {
            operation(&mut self.reader())
        })
    }

    /// Open a ready store, creating or upgrading it under writer authority when needed.
    pub fn open(backend: S, layout: &RuntimeLayout, timeout: Duration) -> Result<Self, Error> {
        Self::open_with_cancellation(backend, layout, timeout, &crate::Cancellation::new())
    }

    /// Open a ready store with cancellable initialization lock waiting.
    /// Once initialization begins, its atomic publication is allowed to finish.
    #[tracing::instrument(name = "store.open", level = "debug", skip_all, fields(runtime = %layout.root().display()), err)]
    pub fn open_with_cancellation(
        backend: S,
        layout: &RuntimeLayout,
        timeout: Duration,
        cancellation: &crate::Cancellation,
    ) -> Result<Self, Error> {
        cancellation.check()?;
        let runtime = match RuntimeDirectory::open_existing(layout.clone())
            .map_err(filesystem_error)?
        {
            Some(runtime) => runtime,
            None => RuntimeDirectory::open_or_create(layout.clone()).map_err(filesystem_error)?,
        };

        cancellation.check()?;

        let reader = match probe(&backend, &runtime, cancellation)? {
            Some(reader) => reader,
            None => open_writer(&backend, &runtime, timeout, cancellation)?,
        };
        cancellation.check()?;

        Ok(Self {
            backend,
            reader,
            runtime,
        })
    }
}

fn probe<S: OpenStore>(
    backend: &S,
    runtime: &RuntimeDirectory,
    cancellation: &crate::Cancellation,
) -> Result<Option<S::Reader>, Error> {
    retry_open(cancellation, || match backend.open_reader(runtime) {
        Err(error)
            if upgrade_required(&error)
                || error.kind() == bpfman_store::ErrorKind::SetupRequired =>
        {
            Ok(None)
        }
        result => result,
    })
}

fn retry_open<T>(
    cancellation: &crate::Cancellation,
    mut open: impl FnMut() -> Result<T, bpfman_store::Error>,
) -> Result<T, Error> {
    let mut backoffs = [50, 200, 800].into_iter().map(Duration::from_millis);
    loop {
        cancellation.check()?;
        let error = match open() {
            Ok(store) => return Ok(store),
            Err(error) => error,
        };
        if error.kind() != bpfman_store::ErrorKind::Contended {
            return Err(store_error(error));
        }
        let Some(delay) = backoffs.next() else {
            return Err(store_error(error));
        };
        tracing::debug!(?delay, "store open busy, retrying");
        let started = std::time::Instant::now();
        while let Some(remaining) = delay.checked_sub(started.elapsed()) {
            cancellation.check()?;
            std::thread::sleep(remaining.min(Duration::from_millis(10)));
        }
    }
}

fn upgrade_required(error: &bpfman_store::Error) -> bool {
    error.kind() == bpfman_store::ErrorKind::UpgradeRequired
}

fn read_after_upgrade<T>(
    runtime: &RuntimeDirectory,
    timeout: Duration,
    cancellation: &crate::Cancellation,
    mut read: impl FnMut() -> Result<T, bpfman_store::Error>,
) -> Result<T, Error> {
    cancellation.check()?;
    match read() {
        Err(error) if upgrade_required(&error) => {
            tracing::debug!("waiting to recheck database schema");
            runtime
                .after_writer(
                    AcquireOptions {
                        timeout,
                        cancelled: Some(cancellation.flag()),
                    },
                    || {
                        cancellation.check()?;
                        read().map_err(store_error)
                    },
                )
                .map_err(filesystem_error)?
        }
        result => result.map_err(store_error),
    }
}

fn open_writer<S: OpenStore>(
    backend: &S,
    runtime: &RuntimeDirectory,
    timeout: Duration,
    cancellation: &crate::Cancellation,
) -> Result<S::Reader, Error> {
    runtime
        .with_writer(
            AcquireOptions {
                timeout,
                cancelled: Some(cancellation.flag()),
            },
            |writer| {
                cancellation.check()?;
                match probe(backend, runtime, cancellation)? {
                    Some(reader) => Ok(reader),
                    None => retry_open(cancellation, || backend.open(&writer)),
                }
            },
        )
        .map_err(filesystem_error)?
}

impl<S: OpenStore> ActiveStore<S> {
    pub(super) fn runtime(&self) -> &RuntimeDirectory {
        &self.runtime
    }

    fn check_root(&self, identity: bpfman_fs::RuntimeIdentity) -> Result<(), bpfman_store::Error> {
        let root = self
            .runtime
            .identity()
            .map_err(|e| bpfman_store::Error::new(bpfman_store::ErrorKind::Unavailable, e))?;
        if root != identity {
            return Err(invalid("active store belongs to another runtime"));
        }

        Ok(())
    }

    fn check_writer(&self, writer: &RuntimeWriter<'_>) -> Result<(), bpfman_store::Error> {
        self.check_root(
            writer
                .identity()
                .map_err(|e| bpfman_store::Error::new(bpfman_store::ErrorKind::Unavailable, e))?,
        )
    }
}

impl<S: OpenStore> OpenStore for ActiveStore<S> {
    type Reader = S::Reader;

    fn open_reader(
        &self,
        runtime: &RuntimeDirectory,
    ) -> Result<Option<Self::Reader>, bpfman_store::Error> {
        self.check_root(
            runtime
                .identity()
                .map_err(|e| bpfman_store::Error::new(bpfman_store::ErrorKind::Unavailable, e))?,
        )?;
        let mut reader = self.reader();
        reader.validate()?;

        Ok(Some(reader))
    }

    fn open(&self, writer: &RuntimeWriter<'_>) -> Result<Self::Reader, bpfman_store::Error> {
        self.check_writer(writer)?;
        let mut reader = self.reader();
        reader.validate()?;

        Ok(reader)
    }
}

impl<S: OpenStore + CommitLoad> CommitLoad for ActiveStore<S> {
    fn commit_programs(
        &self,
        writer: &RuntimeWriter<'_>,
        records: &[LoadRecord<'_>],
    ) -> Result<(), bpfman_store::Error> {
        self.check_writer(writer)?;
        self.backend.commit_programs(writer, records)
    }
}

impl<S: OpenStore + UnloadStore> UnloadStore for ActiveStore<S> {
    type ProgramReceipt = S::ProgramReceipt;
    type MapSetReceipt = S::MapSetReceipt;

    fn observe_unload(
        &self,
        writer: &RuntimeWriter<'_>,
        id: NonZeroU32,
    ) -> Result<UnloadObservation<Self>, bpfman_store::Error> {
        self.check_writer(writer)?;
        self.backend.observe_unload(writer, id)
    }

    fn delete_program(
        &self,
        writer: &RuntimeWriter<'_>,
        receipt: Self::ProgramReceipt,
    ) -> Result<(), EffectFailure<Self::ProgramReceipt, bpfman_store::Error>> {
        if let Err(cause) = self.check_writer(writer) {
            return Err(EffectFailure {
                remaining: receipt,
                cause,
            });
        }

        self.backend.delete_program(writer, receipt)
    }

    fn retire_map_set(
        &self,
        writer: &RuntimeWriter<'_>,
        receipt: Self::MapSetReceipt,
    ) -> Result<(), EffectFailure<Self::MapSetReceipt, bpfman_store::Error>> {
        if let Err(cause) = self.check_writer(writer) {
            return Err(EffectFailure {
                remaining: receipt,
                cause,
            });
        }

        self.backend.retire_map_set(writer, receipt)
    }

    fn delete_map_set(
        &self,
        writer: &RuntimeWriter<'_>,
        receipt: Self::MapSetReceipt,
    ) -> Result<(), EffectFailure<Self::MapSetReceipt, bpfman_store::Error>> {
        if let Err(cause) = self.check_writer(writer) {
            return Err(EffectFailure {
                remaining: receipt,
                cause,
            });
        }

        self.backend.delete_map_set(writer, receipt)
    }
}

pub(super) fn open_store<S: OpenStore>(
    store: &S,
    writer: &RuntimeWriter<'_>,
) -> Result<S::Reader, Error> {
    store.open(writer).map_err(store_error)
}

impl<S: OpenStore + bpfman_store::LinkStore> bpfman_store::LinkStore for ActiveStore<S> {
    type LinkReceipt = S::LinkReceipt;

    fn create_pending_uprobe(
        &self,
        writer: &bpfman_fs::RuntimeWriter<'_>,
        request: bpfman_store::PendingUprobe<'_>,
    ) -> Result<(bpfman_model::StoredLink, Self::LinkReceipt), bpfman_store::Error> {
        self.check_writer(writer)?;
        self.backend.create_pending_uprobe(writer, request)
    }

    fn create_pending_tracing(
        &self,
        writer: &bpfman_fs::RuntimeWriter<'_>,
        request: bpfman_store::PendingTracing<'_>,
    ) -> Result<(bpfman_model::StoredLink, Self::LinkReceipt), bpfman_store::Error> {
        self.check_writer(writer)?;
        self.backend.create_pending_tracing(writer, request)
    }

    fn create_pending_kprobe(
        &self,
        writer: &bpfman_fs::RuntimeWriter<'_>,
        request: bpfman_store::PendingKprobe<'_>,
    ) -> Result<(bpfman_model::StoredLink, Self::LinkReceipt), bpfman_store::Error> {
        self.backend.create_pending_kprobe(writer, request)
    }

    fn create_pending_tcx(
        &self,
        writer: &RuntimeWriter<'_>,
        request: bpfman_store::PendingTcx<'_>,
    ) -> Result<(bpfman_model::StoredLink, Self::LinkReceipt), bpfman_store::Error> {
        self.check_writer(writer)?;
        self.backend.create_pending_tcx(writer, request)
    }

    fn create_pending_tracepoint(
        &self,
        writer: &RuntimeWriter<'_>,
        request: bpfman_store::PendingTracepoint<'_>,
    ) -> Result<(bpfman_model::StoredLink, Self::LinkReceipt), bpfman_store::Error> {
        self.check_writer(writer)?;
        self.backend.create_pending_tracepoint(writer, request)
    }

    fn finalise_link(
        &self,
        writer: &RuntimeWriter<'_>,
        receipt: Self::LinkReceipt,
        kernel_id: NonZeroU32,
    ) -> Result<bpfman_model::StoredLink, EffectFailure<Self::LinkReceipt, bpfman_store::Error>>
    {
        if let Err(cause) = self.check_writer(writer) {
            return Err(EffectFailure {
                remaining: receipt,
                cause,
            });
        }

        self.backend.finalise_link(writer, receipt, kernel_id)
    }

    fn observe_link(
        &self,
        writer: &RuntimeWriter<'_>,
        id: std::num::NonZeroU64,
    ) -> Result<bpfman_store::LinkObservation<Self>, bpfman_store::Error> {
        self.check_writer(writer)?;
        self.backend.observe_link(writer, id)
    }

    fn delete_link(
        &self,
        writer: &RuntimeWriter<'_>,
        receipt: Self::LinkReceipt,
    ) -> Result<(), EffectFailure<Self::LinkReceipt, bpfman_store::Error>> {
        if let Err(cause) = self.check_writer(writer) {
            return Err(EffectFailure {
                remaining: receipt,
                cause,
            });
        }

        self.backend.delete_link(writer, receipt)
    }
}

impl<S: bpfman_store::XdpStore> bpfman_store::XdpStore for ActiveStore<S> {
    type XdpReceipt = S::XdpReceipt;
    fn preflight_xdp(
        &self,
        w: &RuntimeWriter<'_>,
        key: bpfman_model::XdpKey,
        program: NonZeroU32,
    ) -> Result<(), bpfman_store::Error> {
        self.check_writer(w)?;
        self.backend.preflight_xdp(w, key, program)
    }
    fn commit_xdp(
        &self,
        w: &RuntimeWriter<'_>,
        r: bpfman_store::XdpCommit<'_>,
    ) -> Result<bpfman_model::StoredLink, bpfman_store::Error> {
        self.check_writer(w)?;
        self.backend.commit_xdp(w, r)
    }
    fn observe_xdp(
        &self,
        w: &RuntimeWriter<'_>,
        id: std::num::NonZeroU64,
    ) -> Result<Option<(bpfman_model::XdpSnapshot, Self::XdpReceipt)>, bpfman_store::Error> {
        self.check_writer(w)?;
        self.backend.observe_xdp(w, id)
    }
    fn delete_xdp(
        &self,
        w: &RuntimeWriter<'_>,
        r: Self::XdpReceipt,
    ) -> Result<(), EffectFailure<Self::XdpReceipt, bpfman_store::Error>> {
        if let Err(cause) = self.check_writer(w) {
            return Err(EffectFailure {
                cause,
                remaining: r,
            });
        }
        self.backend.delete_xdp(w, r)
    }
}

#[cfg(test)]
pub(crate) mod testing;
#[cfg(test)]
mod tests;

impl<S: bpfman_store::XdpReplacementStore> bpfman_store::XdpReplacementStore for ActiveStore<S> {
    fn observe_xdp_dispatcher(
        &self,
        w: &RuntimeWriter<'_>,
        key: bpfman_model::XdpKey,
    ) -> Result<Option<(bpfman_model::XdpDispatcherSnapshot, Self::XdpReceipt)>, bpfman_store::Error>
    {
        self.check_writer(w)?;
        self.backend.observe_xdp_dispatcher(w, key)
    }

    fn replace_xdp(
        &self,
        w: &RuntimeWriter<'_>,
        receipt: Self::XdpReceipt,
        request: bpfman_store::XdpReplace<'_>,
    ) -> Result<
        bpfman_model::XdpDispatcherSnapshot,
        EffectFailure<Self::XdpReceipt, bpfman_store::Error>,
    > {
        if let Err(cause) = self.check_writer(w) {
            return Err(EffectFailure {
                cause,
                remaining: receipt,
            });
        }
        self.backend.replace_xdp(w, receipt, request)
    }
}

impl<S: bpfman_store::TcStore> bpfman_store::TcStore for ActiveStore<S> {
    type TcReceipt = S::TcReceipt;
    fn preflight_tc(
        &self,
        w: &RuntimeWriter<'_>,
        key: bpfman_model::TcKey,
        program: NonZeroU32,
    ) -> Result<(), bpfman_store::Error> {
        self.check_writer(w)?;
        self.backend.preflight_tc(w, key, program)
    }
    fn commit_tc(
        &self,
        w: &RuntimeWriter<'_>,
        r: bpfman_store::TcCommit<'_>,
    ) -> Result<bpfman_model::StoredLink, bpfman_store::Error> {
        self.check_writer(w)?;
        self.backend.commit_tc(w, r)
    }
    fn observe_tc(
        &self,
        w: &RuntimeWriter<'_>,
        id: std::num::NonZeroU64,
    ) -> Result<Option<(bpfman_model::TcSnapshot, Self::TcReceipt)>, bpfman_store::Error> {
        self.check_writer(w)?;
        self.backend.observe_tc(w, id)
    }
    fn observe_tc_member_dispatcher(
        &self,
        w: &RuntimeWriter<'_>,
        id: std::num::NonZeroU64,
    ) -> Result<Option<(bpfman_model::TcDispatcherSnapshot, Self::TcReceipt)>, bpfman_store::Error>
    {
        self.check_writer(w)?;
        self.backend.observe_tc_member_dispatcher(w, id)
    }

    fn observe_tc_dispatcher(
        &self,
        w: &RuntimeWriter<'_>,
        key: bpfman_model::TcKey,
    ) -> Result<Option<(bpfman_model::TcDispatcherSnapshot, Self::TcReceipt)>, bpfman_store::Error>
    {
        self.check_writer(w)?;
        self.backend.observe_tc_dispatcher(w, key)
    }

    fn replace_tc(
        &self,
        w: &RuntimeWriter<'_>,
        receipt: Self::TcReceipt,
        request: bpfman_store::TcReplace<'_>,
    ) -> Result<
        bpfman_model::TcDispatcherSnapshot,
        EffectFailure<Self::TcReceipt, bpfman_store::Error>,
    > {
        if let Err(cause) = self.check_writer(w) {
            return Err(EffectFailure {
                cause,
                remaining: receipt,
            });
        }
        self.backend.replace_tc(w, receipt, request)
    }

    fn delete_tc(
        &self,
        w: &RuntimeWriter<'_>,
        r: Self::TcReceipt,
    ) -> Result<(), EffectFailure<Self::TcReceipt, bpfman_store::Error>> {
        if let Err(cause) = self.check_writer(w) {
            return Err(EffectFailure {
                cause,
                remaining: r,
            });
        }
        self.backend.delete_tc(w, r)
    }
}

impl<S: bpfman_store::DispatcherStore> bpfman_store::DispatcherStore for ActiveStore<S> {
    fn delete_dispatcher(
        &self,
        writer: &RuntimeWriter<'_>,
        key: bpfman_model::DispatcherKey,
    ) -> Result<bool, bpfman_store::Error> {
        self.check_writer(writer)?;
        self.backend.delete_dispatcher(writer, key)
    }
}
