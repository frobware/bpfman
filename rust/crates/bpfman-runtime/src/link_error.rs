use crate::{LinkCause, LinkError, LinkErrorKind, LinkReport};
use bpfman_store::LinkStore;
use std::fmt;

#[derive(Debug, thiserror::Error)]
pub(super) enum Cause {
    #[error("link operation cancelled")]
    Cancelled,
    #[error("managed program or link not found")]
    NotFound,
    #[error("managed link {0} does not exist")]
    LinkNotFound(std::num::NonZeroU64),
    #[error("attachment is outside the supported slice")]
    Unsupported,
    #[error("program already attached to TCX hook as link {0}; detach it first")]
    AlreadyAttached(std::num::NonZeroU64),
    #[error("invalid attachment state: {0}")]
    Invalid(&'static str),
    #[error("program {id} is a {actual} program; cannot attach as {requested}")]
    ProgramMismatch {
        id: std::num::NonZeroU32,
        actual: bpfman_model::ProgramType,
        requested: bpfman_model::ProgramType,
    },
    #[error(transparent)]
    XdpPlan(bpfman_core::XdpPlanError),
    #[error(transparent)]
    Store(#[from] bpfman_store::Error),
    #[error(transparent)]
    Filesystem(#[from] bpfman_fs::Error),
    #[error(transparent)]
    Kernel(#[from] bpfman_kernel::Error),
}

pub(super) enum Failure<S: LinkStore, K: bpfman_kernel::TracepointLinks> {
    Before(LinkCause),
    After(Box<LinkReport<S, K>>),
    Admission {
        cause: LinkCause,
        report: Box<LinkReport<S, K>>,
    },
}

impl From<Cause> for LinkCause {
    fn from(cause: Cause) -> Self {
        Self { cause }
    }
}

impl From<bpfman_fs::Error> for LinkCause {
    fn from(cause: bpfman_fs::Error) -> Self {
        Cause::Filesystem(cause).into()
    }
}

impl From<bpfman_store::Error> for LinkCause {
    fn from(cause: bpfman_store::Error) -> Self {
        Cause::Store(cause).into()
    }
}

impl From<bpfman_kernel::Error> for LinkCause {
    fn from(cause: bpfman_kernel::Error) -> Self {
        Cause::Kernel(cause).into()
    }
}

impl<S: LinkStore, K: bpfman_kernel::TracepointLinks> From<LinkCause> for LinkError<S, K> {
    fn from(cause: LinkCause) -> Self {
        Self {
            failure: Failure::Before(cause),
        }
    }
}

impl LinkCause {
    /// The loaded program family cannot drive the requested attachment.
    pub fn is_program_mismatch(&self) -> bool {
        matches!(self.cause, Cause::ProgramMismatch { .. })
    }

    /// A kernel adapter rejected the requested attachment target before effects.
    pub fn is_invalid_input(&self) -> bool {
        matches!(&self.cause,Cause::Kernel(error) if error.kind() == bpfman_kernel::ErrorKind::InvalidInput)
    }

    /// Stable classification; adapter diagnostics remain in the source chain.
    pub fn kind(&self) -> LinkErrorKind {
        match &self.cause {
            Cause::Cancelled => LinkErrorKind::Cancelled,
            Cause::NotFound | Cause::LinkNotFound(_) => LinkErrorKind::NotFound,
            Cause::Unsupported => LinkErrorKind::Unsupported,
            Cause::AlreadyAttached(_)
            | Cause::Invalid(_)
            | Cause::XdpPlan(_)
            | Cause::ProgramMismatch { .. } => LinkErrorKind::InvalidState,
            Cause::Kernel(cause) => match cause.kind() {
                bpfman_kernel::ErrorKind::Unsupported => LinkErrorKind::Unsupported,
                bpfman_kernel::ErrorKind::Missing => LinkErrorKind::NotFound,
                bpfman_kernel::ErrorKind::InvalidInput | bpfman_kernel::ErrorKind::InvalidData => {
                    LinkErrorKind::InvalidState
                }
                _ => LinkErrorKind::Unavailable,
            },
            Cause::Filesystem(cause) => match cause.kind() {
                bpfman_fs::ErrorKind::Cancelled => LinkErrorKind::Cancelled,
                bpfman_fs::ErrorKind::TimedOut => LinkErrorKind::TimedOut,
                bpfman_fs::ErrorKind::UnsafeLayout => LinkErrorKind::InvalidState,
                _ => LinkErrorKind::Unavailable,
            },
            Cause::Store(cause) => match cause.kind() {
                bpfman_store::ErrorKind::Unsupported => LinkErrorKind::Unsupported,
                bpfman_store::ErrorKind::InvalidData
                | bpfman_store::ErrorKind::UpgradeRequired
                | bpfman_store::ErrorKind::IncompatibleState => LinkErrorKind::InvalidState,
                _ => LinkErrorKind::Unavailable,
            },
        }
    }
}

impl<S: LinkStore, K: bpfman_kernel::TracepointLinks> LinkReport<S, K> {
    /// Managed handle identifying the record associated with this cleanup.
    pub fn link_id(&self) -> std::num::NonZeroU64 {
        self.id
    }

    /// Original forward failure, retained even after successful explicit cleanup.
    pub fn primary_failure(&self) -> Option<&LinkCause> {
        self.primary.as_ref()
    }

    /// Every actual cleanup attempt, including successful effects and prior passes.
    pub fn attempts(&self) -> &[bpfman_core::LinkAttempt<LinkCause>] {
        self.cleanup.attempts()
    }

    /// Number of unresolved effects, including blocked record deletion.
    pub fn unresolved(&self) -> usize {
        self.cleanup.unresolved()
    }

    fn cause(&self) -> Option<&LinkCause> {
        self.primary.as_ref().or_else(|| {
            self.attempts()
                .iter()
                .find_map(|attempt| attempt.outcome.as_ref().err())
        })
    }
}

impl<S: LinkStore, K: bpfman_kernel::TracepointLinks> LinkError<S, K> {
    /// Application failure category, including a cancelled explicit retry admission.
    pub fn kind(&self) -> LinkErrorKind {
        self.cause()
            .map_or(LinkErrorKind::Unavailable, LinkCause::kind)
    }

    /// Primary classified cause, without exposing concrete backend errors.
    pub fn primary_failure(&self) -> Option<&LinkCause> {
        self.cause()
    }

    /// Cleanup progress; absent when the operation failed before owning intent.
    pub fn report(&self) -> Option<&LinkReport<S, K>> {
        match &self.failure {
            Failure::Before(_) => None,
            Failure::After(report) | Failure::Admission { report, .. } => Some(report),
        }
    }

    fn cause(&self) -> Option<&LinkCause> {
        match &self.failure {
            Failure::Before(cause) | Failure::Admission { cause, .. } => Some(cause),
            Failure::After(report) => report.cause(),
        }
    }
}

impl<S: LinkStore, K: bpfman_kernel::TracepointLinks> fmt::Debug for LinkReport<S, K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LinkReport")
            .field("link_id", &self.id)
            .field("primary", &self.primary)
            .field("attempts", &self.attempts())
            .field("unresolved", &self.unresolved())
            .finish()
    }
}

impl<S: LinkStore, K: bpfman_kernel::TracepointLinks> fmt::Debug for LinkError<S, K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LinkError")
            .field("cause", &self.cause())
            .field("report", &self.report())
            .finish()
    }
}

impl<S: LinkStore, K: bpfman_kernel::TracepointLinks> fmt::Display for LinkError<S, K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "link operation failed; {} unresolved cleanup effects",
            self.report().map_or(0, LinkReport::unresolved)
        )
    }
}

impl<S: LinkStore, K: bpfman_kernel::TracepointLinks> std::error::Error for LinkError<S, K> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.cause().map(|cause| cause as _)
    }
}
