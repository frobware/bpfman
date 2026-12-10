use crate::{Error, ErrorKind, Kernel, observe};
use bpfman_fs::{ObservedMapPin, RuntimeDirectory};
use bpfman_kernel::{LinkObservations, ProgramObservations};
use bpfman_model::{KernelLink, KernelMap, KernelProgram, ProgramStats, XdpLink};
use std::num::{NonZeroU32, NonZeroU64};

fn filesystem(error: bpfman_fs::Error) -> Error {
    let kind = match error.kind() {
        bpfman_fs::ErrorKind::UnsafeLayout => ErrorKind::InvalidData,
        _ => ErrorKind::Unavailable,
    };
    Error::new(kind, "observe managed kernel pin", error)
}

impl ProgramObservations for Kernel {
    fn program(&self, id: NonZeroU32) -> Result<(KernelProgram, Option<ProgramStats>), Error> {
        observe::observe_program(id)
    }

    fn map(&self, id: u32) -> Result<KernelMap, Error> {
        observe::observe_map(id)
    }

    fn map_pins(
        &self,
        runtime: &RuntimeDirectory,
        map_set: NonZeroU32,
    ) -> Result<Vec<ObservedMapPin>, Error> {
        runtime.read_map_pins(self, map_set).map_err(filesystem)
    }

    fn published_map_inventory(
        &self,
        writer: &bpfman_fs::RuntimeWriter<'_>,
        program: NonZeroU32,
        map_set: NonZeroU32,
    ) -> Result<Option<std::collections::BTreeMap<String, u32>>, Error> {
        crate::maps::inventory(writer, program, map_set)
    }
}

impl bpfman_kernel::ProgramInventory for Kernel {
    fn next_program_id(&self, after: Option<NonZeroU32>) -> Result<Option<NonZeroU32>, Error> {
        observe::next_program_id(after)
    }
}

impl LinkObservations for Kernel {
    fn link_owner(&self, id: NonZeroU32) -> Result<Option<NonZeroU32>, Error> {
        observe::link_identity(id).map(|link| NonZeroU32::new(link.program_id))
    }

    fn tcx_link(&self, id: NonZeroU32) -> Result<KernelLink, Error> {
        crate::tcx::observe(id)
    }

    fn tcx_pin(
        &self,
        runtime: &RuntimeDirectory,
        target: &bpfman_model::TcxLink,
        program: NonZeroU32,
    ) -> Result<Option<KernelLink>, Error> {
        runtime
            .read_tcx_link_pin(self, target, program)
            .map_err(filesystem)
    }

    fn tc_pin(
        &self,
        runtime: &RuntimeDirectory,
        link: &bpfman_model::TcLink,
    ) -> Result<Option<KernelLink>, Error> {
        runtime.read_tc_link_pin(self, link).map_err(filesystem)
    }

    fn tracepoint_link(&self, id: NonZeroU32) -> Result<KernelLink, Error> {
        observe::observe_tracepoint_link(id)
    }

    fn extension_link(&self, id: NonZeroU32) -> Result<KernelLink, Error> {
        observe::observe_extension_link(id)
    }

    fn tracing_pin(
        &self,
        runtime: &RuntimeDirectory,
        id: NonZeroU64,
        kind: bpfman_model::TracingKind,
    ) -> Result<Option<KernelLink>, Error> {
        runtime
            .read_tracing_link_pin(self, id, kind)
            .map_err(filesystem)
    }

    fn tracepoint_pin(
        &self,
        runtime: &RuntimeDirectory,
        id: NonZeroU64,
    ) -> Result<Option<KernelLink>, Error> {
        runtime.read_link_pin(self, id).map_err(filesystem)
    }

    fn extension_pin(
        &self,
        runtime: &RuntimeDirectory,
        link: &XdpLink,
    ) -> Result<Option<KernelLink>, Error> {
        runtime.read_xdp_link_pin(self, link).map_err(filesystem)
    }
}
