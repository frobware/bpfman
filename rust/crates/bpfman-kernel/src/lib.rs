//! Backend-independent kernel observation and lifecycle capabilities.
//!
//! Reads borrow one backend supplied at application construction. Implementations
//! own resource reuse and synchronization; observations confer no removal authority.

mod tracing;
pub use tracing::TracingLinks;
mod kprobe;
mod uprobe;
pub use kprobe::KprobeLinks;
pub use uprobe::UprobeLinks;

mod tcx;
pub use tcx::TcxLinks;

mod error;
mod tc;
pub use tc::{TcLifecycle, TcRemoval};
mod lifecycle;
mod xdp_replace;
pub use lifecycle::{
    Acquisition, Acquisitions, ObjectInfo, ObjectLoader, ProgramLoad, ProgramResources, Removal,
    TracepointLinks, UnloadArtifacts, XdpArtifacts, XdpLifecycle,
};
pub use xdp_replace::{XdpDispatcherArtifacts, XdpReplacement};

use bpfman_fs::{ObservedMapPin, RuntimeDirectory, RuntimeWriter};
use bpfman_model::{KernelLink, KernelMap, KernelProgram, ProgramStats, XdpLink};
use std::{
    collections::BTreeMap,
    num::{NonZeroU32, NonZeroU64},
};

/// Program and map observations, independent of the kernel implementation.
pub trait ProgramObservations {
    /// Read a live program; distinguish missing objects from failed inspection.
    fn program(&self, id: NonZeroU32) -> Result<(KernelProgram, Option<ProgramStats>), Error>;

    /// Read a live map without manufacturing inaccessible attributes.
    fn map(&self, id: u32) -> Result<KernelMap, Error>;

    /// Correlate managed map pins beneath this runtime's adopted root.
    /// Concrete adapters delegate confinement and traversal to bpfman-fs.
    fn map_pins(
        &self,
        runtime: &RuntimeDirectory,
        map_set: NonZeroU32,
    ) -> Result<Vec<ObservedMapPin>, Error>;

    /// Read the public map names and exact IDs retained when a program loaded.
    /// None means older artifacts or a backend without this evidence. Invalid
    /// provenance must fail rather than fall back to weaker observations.
    fn published_map_inventory(
        &self,
        _writer: &RuntimeWriter<'_>,
        _program: NonZeroU32,
        _map_set: NonZeroU32,
    ) -> Result<Option<BTreeMap<String, u32>>, Error> {
        Ok(None)
    }
}

/// Read-only kernel program enumeration, separate from managed-ID observations.
pub trait ProgramInventory: ProgramObservations {
    /// Return the next live program ID strictly greater than `after`.
    /// None starts at zero; an empty result ends this walk. Objects can disappear
    /// before a subsequent observation, and errors must not be treated as absence.
    fn next_program_id(&self, after: Option<NonZeroU32>) -> Result<Option<NonZeroU32>, Error>;
}

/// Standalone and dispatcher-member link observations.
pub trait LinkObservations {
    /// Read the live link owner independently of the link type.
    /// A live but defunct link has no owner.
    fn link_owner(&self, id: NonZeroU32) -> Result<Option<NonZeroU32>, Error>;

    /// Read a canonical legacy TC freplace pin.
    fn tc_pin(
        &self,
        _runtime: &RuntimeDirectory,
        _link: &bpfman_model::TcLink,
    ) -> Result<Option<KernelLink>, Error> {
        Err(Error::new(
            ErrorKind::Unsupported,
            "TC pin inspection",
            std::io::Error::other("TC is unsupported by this backend"),
        ))
    }

    /// Inspect a native TCX link by its kernel ID.
    fn tcx_link(&self, _id: NonZeroU32) -> Result<KernelLink, Error> {
        Err(Error::new(
            ErrorKind::Unsupported,
            "TCX link observation",
            std::io::Error::other("TCX unsupported"),
        ))
    }
    /// Inspect a native TCX pin through confined traversal.
    fn tcx_pin(
        &self,
        _runtime: &RuntimeDirectory,
        _target: &bpfman_model::TcxLink,
        _program: NonZeroU32,
    ) -> Result<Option<KernelLink>, Error> {
        Err(Error::new(
            ErrorKind::Unsupported,
            "TCX pin observation",
            std::io::Error::other("TCX unsupported"),
        ))
    }
    /// Read a canonical native tracing pin without granting teardown authority.
    fn tracing_pin(
        &self,
        _runtime: &RuntimeDirectory,
        _id: NonZeroU64,
        _kind: bpfman_model::TracingKind,
    ) -> Result<Option<KernelLink>, Error> {
        Err(Error::new(
            ErrorKind::Unsupported,
            "tracing pin observation",
            std::io::Error::other("function tracing unsupported"),
        ))
    }

    /// Inspect a perf-event link by kernel identity.
    fn tracepoint_link(&self, id: NonZeroU32) -> Result<KernelLink, Error>;

    /// Inspect an extension link, including its actual dispatcher target.
    fn extension_link(&self, id: NonZeroU32) -> Result<KernelLink, Error>;

    /// Read a canonical standalone pin without granting removal authority.
    fn tracepoint_pin(
        &self,
        runtime: &RuntimeDirectory,
        id: NonZeroU64,
    ) -> Result<Option<KernelLink>, Error>;

    /// Read a canonical dispatcher-member pin beneath the adopted runtime.
    fn extension_pin(
        &self,
        runtime: &RuntimeDirectory,
        link: &XdpLink,
    ) -> Result<Option<KernelLink>, Error>;
}

/// Portable classification of a kernel operation failure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ErrorKind {
    /// The object, request, or requested map reuse is invalid.
    InvalidInput,
    /// Capability outside the implemented slice.
    Unsupported,
    /// The requested kernel ID no longer exists.
    Missing,
    /// The object is temporarily unsettled and observation may be retried.
    Unsettled,
    /// Observation was denied or failed at an OS boundary.
    Unavailable,
    /// Inconsistent data or unsafe pin traversal.
    InvalidData,
}

/// Classified failure retaining backend diagnostics only through its source.
#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub struct Error {
    cause: Box<error::Cause>,
}
