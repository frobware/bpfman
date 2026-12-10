//! Full store/kernel views. Wire DTOs remain in the CLI.

use crate::{ActiveStore, Bpfman, ObservationError, ObservationErrorKind};
use bpfman_fs::{RuntimeDirectory, RuntimeLayout};
use bpfman_model::{
    KernelMap, KernelProgram, ObservedMap, ObservedProgram, ProgramEntry, ProgramStats,
    StoredProgram,
};
use bpfman_store::{OpenStore, ProgramReader};
use std::num::NonZeroU32;

#[derive(Debug, thiserror::Error)]
pub(super) enum Failure {
    #[error("observation cancelled")]
    Cancelled,
    #[error("program {0} does not exist")]
    Missing(NonZeroU32),
    #[error(
        "program {id} was recorded in the store snapshot but was absent during kernel observation"
    )]
    KernelMissing {
        id: NonZeroU32,
        #[source]
        cause: Box<dyn std::error::Error + Send + Sync>,
    },
    #[error(transparent)]
    Link(#[from] crate::LinkCause),
    #[error("observe kernel object")]
    Kernel(#[source] Box<dyn std::error::Error + Send + Sync>),
    #[error(transparent)]
    Store(#[from] bpfman_store::Error),
    #[error(transparent)]
    Admission(#[from] crate::Error),
    #[error(transparent)]
    Filesystem(#[from] bpfman_fs::Error),
    #[error("observed runtime path is not UTF-8")]
    Path,
    #[error("kernel enumeration returned inconsistent program identity or ordering")]
    Inventory,
}

impl From<bpfman_kernel::Error> for Failure {
    fn from(cause: bpfman_kernel::Error) -> Self {
        Self::Kernel(Box::new(cause))
    }
}

impl From<Failure> for ObservationError {
    fn from(cause: Failure) -> Self {
        Self { cause }
    }
}

impl ObservationError {
    /// Classify absence separately from denied or failed observation.
    pub fn kind(&self) -> ObservationErrorKind {
        match self.cause {
            Failure::Cancelled => ObservationErrorKind::Cancelled,
            Failure::Admission(ref error) if error.kind() == crate::ErrorKind::Cancelled => {
                ObservationErrorKind::Cancelled
            }
            Failure::Missing(_) => ObservationErrorKind::NotFound,
            Failure::KernelMissing { .. } => ObservationErrorKind::KernelMissing,
            Failure::Link(ref error) if error.kind() == crate::LinkErrorKind::Cancelled => {
                ObservationErrorKind::Cancelled
            }
            _ => ObservationErrorKind::Unavailable,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum View {
    Load,
    Get(std::time::Duration),
}

trait KernelObservations {
    fn program(&mut self, id: NonZeroU32)
    -> Result<(KernelProgram, Option<ProgramStats>), Failure>;

    fn map(&mut self, id: u32) -> Result<KernelMap, Failure>;
}

struct Kernel<'a, K>(&'a K);

impl<K: bpfman_kernel::ProgramObservations> KernelObservations for Kernel<'_, K> {
    fn program(
        &mut self,
        id: NonZeroU32,
    ) -> Result<(KernelProgram, Option<ProgramStats>), Failure> {
        self.0.program(id).map_err(|cause| {
            if cause.kind() == bpfman_kernel::ErrorKind::Missing {
                Failure::KernelMissing {
                    id,
                    cause: Box::new(cause),
                }
            } else {
                cause.into()
            }
        })
    }

    fn map(&mut self, id: u32) -> Result<KernelMap, Failure> {
        self.0.map(id).map_err(Failure::from)
    }
}

fn records<S: OpenStore>(
    store: &ActiveStore<S>,
    timeout: std::time::Duration,
    cancellation: &crate::Cancellation,
) -> Result<Vec<StoredProgram>, Failure> {
    store
        .read(timeout, cancellation, ProgramReader::read_records)
        .map_err(Failure::from)
}

fn path(path: std::path::PathBuf) -> Result<String, Failure> {
    path.into_os_string()
        .into_string()
        .map_err(|_| Failure::Path)
}

impl<S: OpenStore, K: bpfman_kernel::ProgramObservations + bpfman_kernel::LinkObservations>
    Bpfman<S, K>
where
    S::Reader: bpfman_store::LinkReader,
{
    /// List managed programs selected by active kernel links, without taking
    /// the writer lock. Both attachment selections exclude unmanaged programs.
    /// Store, program, link and pin observations form independent snapshots.
    pub fn list_entries_by_attachment(
        &self,
        filter: &bpfman_core::ProgramFilter,
        attachment: bpfman_core::AttachmentFilter,
    ) -> Result<Vec<bpfman_model::ProgramListEntry>, ObservationError> {
        self.list_entries_by_attachment_with_cancellation(
            filter,
            attachment,
            &crate::Cancellation::new(),
        )
    }

    /// Select by live link evidence. An unknown attachment is excluded from
    /// both filters unless another link confirms attachment.
    #[tracing::instrument(name = "program.list_by_attachment", level = "debug", skip_all, err)]
    pub fn list_entries_by_attachment_with_cancellation(
        &self,
        filter: &bpfman_core::ProgramFilter,
        attachment: bpfman_core::AttachmentFilter,
        cancellation: &crate::Cancellation,
    ) -> Result<Vec<bpfman_model::ProgramListEntry>, ObservationError> {
        use bpfman_core::AttachmentState;
        use bpfman_kernel::ErrorKind;
        use bpfman_model::{LinkState, ProgramListEntry};
        use std::collections::BTreeMap;

        let programs = bpfman_core::select_records(
            records(&self.store, self.lock_timeout, cancellation)?,
            filter,
        );
        let mut states: BTreeMap<_, _> = programs
            .iter()
            .map(|program| (program.id, AttachmentState::Absent))
            .collect();
        let links = self
            .list_link_records_with_cancellation(cancellation)
            .map_err(Failure::from)?;

        for record in links {
            check(cancellation)?;
            let Some(state) = states.get_mut(&record.program_id) else {
                continue;
            };
            if matches!(state, AttachmentState::Attached) {
                continue;
            }
            let LinkState::Attached { kernel_id } = record.state else {
                continue;
            };
            let mut observed = self.kernel.link_owner(kernel_id);
            check(cancellation)?;
            if observed
                .as_ref()
                .is_err_and(|error| error.kind() == ErrorKind::Unsettled)
            {
                observed = self.kernel.link_owner(kernel_id);
                check(cancellation)?;
            }
            let owner = match observed {
                Ok(owner) => Ok(owner),
                Err(error) if error.kind() == ErrorKind::Missing => Ok(None),
                Err(error) => Err((kernel_id, error)),
            };
            state.observe(record.program_id, owner);
        }

        let mut entries = Vec::new();
        for record in programs {
            check(cancellation)?;
            let state = &states[&record.id];
            if let AttachmentState::Unknown((kernel_id, error)) = state {
                let cause = std::iter::successors(Some(error as &dyn std::error::Error), |error| {
                    error.source()
                })
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(": ");
                tracing::warn!(program_id = record.id.get(), kernel_link_id = kernel_id.get(), error = %cause, "attachment state unknown");
            }
            if state.matches(attachment) {
                let kernel = Kernel(&self.kernel).program(record.id);
                check(cancellation)?;
                let kernel = kernel.ok().map(|(program, _)| program);
                entries.push(ProgramListEntry::Managed(Box::new(ProgramEntry {
                    record,
                    kernel,
                })));
            }
        }

        Ok(entries)
    }

    /// Observe a managed record and its live kernel data without the writer lock.
    /// Kernel and pin observations may change after the store snapshot.
    pub fn get(&self, id: NonZeroU32) -> Result<ObservedProgram, ObservationError> {
        self.get_with_cancellation(id, &crate::Cancellation::new())
    }

    /// Observe a program with cancellation between snapshot and kernel reads.
    #[tracing::instrument(name = "program.get", level = "debug", skip_all, fields(program_id = id.get()), err)]
    pub fn get_with_cancellation(
        &self,
        id: NonZeroU32,
        cancellation: &crate::Cancellation,
    ) -> Result<ObservedProgram, ObservationError> {
        let mut observed = observe_cancellable(
            &self.kernel,
            &self.store,
            self.store.runtime(),
            id,
            View::Get(self.lock_timeout),
            cancellation,
        )?;
        check(cancellation)?;
        let links = self
            .list_links_with_cancellation(
                &bpfman_core::LinkFilter {
                    program_id: Some(id),
                    ..Default::default()
                },
                cancellation,
            )
            .map_err(Failure::from)?;

        // Store, kernel and pin observations are independent snapshots. Links
        // removed concurrently may be absent; never synthesize their presence.
        for record in links {
            observed.links.push(
                crate::link_observation::observe_record(
                    &self.kernel,
                    self.store.runtime(),
                    record,
                    cancellation,
                )
                .map_err(Failure::from)?,
            );
        }

        Ok(observed)
    }
}

pub(super) fn observe<S: OpenStore, K: bpfman_kernel::ProgramObservations>(
    kernel: &K,
    store: &ActiveStore<S>,
    runtime: &RuntimeDirectory,
    id: NonZeroU32,
    view: View,
) -> Result<ObservedProgram, ObservationError> {
    observe_cancellable(
        kernel,
        store,
        runtime,
        id,
        view,
        &crate::Cancellation::new(),
    )
}

fn check(cancellation: &crate::Cancellation) -> Result<(), Failure> {
    if cancellation.is_cancelled() {
        Err(Failure::Cancelled)
    } else {
        Ok(())
    }
}

fn observe_cancellable<S: OpenStore, K: bpfman_kernel::ProgramObservations>(
    kernel: &K,
    store: &ActiveStore<S>,
    runtime: &RuntimeDirectory,
    id: NonZeroU32,
    view: View,
    cancellation: &crate::Cancellation,
) -> Result<ObservedProgram, ObservationError> {
    check(cancellation)?;
    let snapshot = match view {
        View::Load => store.reader().read_record(id).map_err(Failure::from)?,
        View::Get(timeout) => store
            .read(timeout, cancellation, |reader| reader.read_record(id))
            .map_err(Failure::from)?,
    };
    check(cancellation)?;
    let snapshot = snapshot.ok_or(Failure::Missing(id))?;
    let record = snapshot.record;
    let pins = match view {
        View::Load => Vec::new(),
        View::Get(_) => kernel
            .map_pins(runtime, record.map_set)
            .map_err(Failure::from)?,
    };
    check(cancellation)?;
    build(
        &mut CancellableKernel(kernel, cancellation),
        runtime.layout(),
        record,
        snapshot.map_users,
        pins,
        view,
    )
    .map_err(ObservationError::from)
}

fn build<K: KernelObservations>(
    effects: &mut K,
    layout: &RuntimeLayout,
    record: StoredProgram,
    users: Vec<NonZeroU32>,
    pins: Vec<bpfman_fs::ObservedMapPin>,
    view: View,
) -> Result<ObservedProgram, Failure> {
    let (kernel, stats) = effects.program(record.id)?;
    let directory = layout.map_directory_path(record.map_set);
    let mut maps = Vec::new();

    for id in kernel.map_ids.as_deref().unwrap_or_default() {
        // Go omits an individually unreadable map; never synthesize attributes.
        let map = match effects.map(*id) {
            Ok(map) => map,
            Err(Failure::Cancelled) => return Err(Failure::Cancelled),
            Err(_) => continue,
        };
        let (pin_path, present) = match view {
            View::Load => (None, false),
            View::Get(_) => match pins.iter().find(|pin| pin.id == map.id) {
                Some(pin) => (Some(path(directory.join(&pin.name))?), true),
                None if map.name.starts_with('.') => (None, false),
                None => (Some(path(directory.join(&map.name))?), false),
            },
        };
        maps.push(ObservedMap {
            kernel: map,
            pin_path,
            present,
        });
    }

    Ok(ObservedProgram {
        prog_pin: path(layout.program_pin_path(record.id))?,
        bytecode: path(layout.bytecode_path(record.id))?,
        map_dir: path(directory)?,
        record,
        kernel,
        stats: match view {
            View::Load => None,
            View::Get(_) => stats,
        },
        maps,
        map_used_by: users,
        links: Vec::new(),
    })
}

impl<S: OpenStore, K: bpfman_kernel::ProgramObservations> Bpfman<S, K> {
    /// List full records and optional live kernel data without the writer lock.
    /// Missing kernel objects are null; other lookup failures remain errors.
    /// Use `list` for summaries without kernel privileges.
    pub fn list_entries(
        &self,
        filter: &bpfman_core::ProgramFilter,
    ) -> Result<Vec<ProgramEntry>, ObservationError> {
        self.list_entries_with_cancellation(filter, &crate::Cancellation::new())
    }

    /// Observe entries with cancellation between individual kernel queries.
    #[tracing::instrument(name = "program.list_observed", level = "debug", skip_all, err)]
    pub fn list_entries_with_cancellation(
        &self,
        filter: &bpfman_core::ProgramFilter,
        cancellation: &crate::Cancellation,
    ) -> Result<Vec<ProgramEntry>, ObservationError> {
        check(cancellation)?;
        let records = bpfman_core::select_records(
            records(&self.store, self.lock_timeout, cancellation)?,
            filter,
        );

        check(cancellation)?;
        entries(&mut CancellableKernel(&self.kernel, cancellation), records)
            .map_err(ObservationError::from)
    }
}

fn entries<K: KernelObservations>(
    effects: &mut K,
    records: Vec<StoredProgram>,
) -> Result<Vec<ProgramEntry>, Failure> {
    records
        .into_iter()
        .map(|record| {
            let kernel = match effects.program(record.id) {
                Ok((kernel, _)) => Some(kernel),
                Err(Failure::KernelMissing { .. }) => None,
                Err(error) => return Err(error),
            };

            Ok(ProgramEntry { record, kernel })
        })
        .collect()
}

impl<S: OpenStore, K: bpfman_kernel::ProgramInventory> Bpfman<S, K> {
    /// Join a store snapshot with all observable kernel programs without the
    /// writer lock. Objects disappearing during the walk are omitted; other
    /// observation failures fail the operation. The combined view is not atomic
    /// across the store and kernel.
    pub fn list_all_entries(
        &self,
        filter: &bpfman_core::ProgramFilter,
    ) -> Result<Vec<bpfman_model::ProgramListEntry>, ObservationError> {
        self.list_all_entries_with_cancellation(filter, &crate::Cancellation::new())
    }

    /// List managed and kernel-only entries with cancellation between every
    /// enumeration and observation, including disappearing objects.
    #[tracing::instrument(name = "program.list_all", level = "debug", skip_all, err)]
    pub fn list_all_entries_with_cancellation(
        &self,
        filter: &bpfman_core::ProgramFilter,
        cancellation: &crate::Cancellation,
    ) -> Result<Vec<bpfman_model::ProgramListEntry>, ObservationError> {
        check(cancellation)?;
        inventory_entries(
            &self.kernel,
            records(&self.store, self.lock_timeout, cancellation)?,
            filter,
            cancellation,
        )
    }
}

/// List kernel-only programs for a runtime whose store has not been created.
pub fn list_unmanaged_programs(
    kernel: &impl bpfman_kernel::ProgramInventory,
    filter: &bpfman_core::ProgramFilter,
    cancellation: &crate::Cancellation,
) -> Result<Vec<bpfman_model::ProgramListEntry>, ObservationError> {
    inventory_entries(kernel, Vec::new(), filter, cancellation)
}

fn inventory_entries(
    source: &impl bpfman_kernel::ProgramInventory,
    records: Vec<StoredProgram>,
    filter: &bpfman_core::ProgramFilter,
    cancellation: &crate::Cancellation,
) -> Result<Vec<bpfman_model::ProgramListEntry>, ObservationError> {
    let mut kernel = Vec::new();
    let mut previous = None;

    loop {
        check(cancellation)?;
        let next = source.next_program_id(previous);
        check(cancellation)?;
        let Some(id) = next.map_err(Failure::from)? else {
            break;
        };
        if previous.is_some_and(|previous| id <= previous) {
            return Err(Failure::Inventory.into());
        }
        previous = Some(id);
        let observed = source.program(id);
        check(cancellation)?;
        match observed {
            Ok((program, _)) if program.id == id => kernel.push(program),
            Ok(_) => return Err(Failure::Inventory.into()),
            Err(error) if error.kind() == bpfman_kernel::ErrorKind::Missing => {}
            Err(error) => return Err(Failure::from(error).into()),
        }
    }

    check(cancellation)?;
    Ok(bpfman_core::list_program_entries(records, kernel, filter))
}

#[cfg(test)]
mod tests;

struct CancellableKernel<'a, K>(&'a K, &'a crate::Cancellation);

impl<K: bpfman_kernel::ProgramObservations> KernelObservations for CancellableKernel<'_, K> {
    fn program(
        &mut self,
        id: NonZeroU32,
    ) -> Result<(KernelProgram, Option<ProgramStats>), Failure> {
        check(self.1)?;
        let result = Kernel(self.0).program(id)?;
        check(self.1)?;
        Ok(result)
    }

    fn map(&mut self, id: u32) -> Result<KernelMap, Failure> {
        check(self.1)?;
        let result = Kernel(self.0).map(id)?;
        check(self.1)?;
        Ok(result)
    }
}
