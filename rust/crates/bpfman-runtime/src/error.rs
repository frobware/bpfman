use crate::{Error, ErrorKind};

impl Error {
    /// Application classification, independent of the concrete adapter.
    pub fn kind(&self) -> ErrorKind {
        self.kind
    }
}

#[derive(Debug, thiserror::Error)]
pub(super) enum Failure {
    #[error("operation cancelled")]
    Cancelled,
    #[error(transparent)]
    Store(bpfman_store::Error),
    #[error(transparent)]
    Filesystem(bpfman_fs::Error),
}

impl From<Error> for crate::LinkCause {
    fn from(error: Error) -> Self {
        use crate::link_error::Cause;
        match error.source {
            Failure::Cancelled => Cause::Cancelled.into(),
            Failure::Store(error) => error.into(),
            Failure::Filesystem(error) => error.into(),
        }
    }
}

pub(super) fn store_error(source: bpfman_store::Error) -> Error {
    let kind = match source.kind() {
        bpfman_store::ErrorKind::Unavailable
        | bpfman_store::ErrorKind::Contended
        | bpfman_store::ErrorKind::SetupRequired => ErrorKind::Unavailable,
        bpfman_store::ErrorKind::IncompatibleState | bpfman_store::ErrorKind::UpgradeRequired => {
            ErrorKind::IncompatibleState
        }
        bpfman_store::ErrorKind::Unsupported | bpfman_store::ErrorKind::InvalidData => {
            ErrorKind::InvalidState
        }
    };
    Error {
        kind,
        source: Failure::Store(source),
    }
}

pub(super) fn filesystem_error(source: bpfman_fs::Error) -> Error {
    let kind = match source.kind() {
        bpfman_fs::ErrorKind::TimedOut => ErrorKind::TimedOut,
        bpfman_fs::ErrorKind::Cancelled => ErrorKind::Cancelled,
        bpfman_fs::ErrorKind::UnsafeLayout => ErrorKind::InvalidState,
        bpfman_fs::ErrorKind::Unavailable => ErrorKind::Unavailable,
    };
    Error {
        kind,
        source: Failure::Filesystem(source),
    }
}
