use crate::SCHEMA_VERSION;

/// Backend-independent classification of a store failure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ErrorKind {
    /// The requested mutation is outside this adapter's implemented scope.
    Unsupported,
    /// State could not be created, opened, or read.
    Unavailable,
    /// State is uninitialised or uses an unsupported schema.
    IncompatibleSchema,
    /// Stored values violate the expected domain contract.
    InvalidData,
}

/// Opaque store failure; concrete backend types stay behind this boundary.
#[derive(Debug, thiserror::Error)]
#[error("access program store")]
pub struct Error {
    #[source]
    cause: Failure,
}

impl Error {
    /// Classification for callers; the backend cause is diagnostic information.
    pub fn kind(&self) -> ErrorKind {
        match self.cause {
            Failure::Unsupported(_) | Failure::UnsupportedLink => ErrorKind::Unsupported,
            Failure::WalRequired
            | Failure::Sqlite(_)
            | Failure::Runtime(_)
            | Failure::Filesystem { .. } => ErrorKind::Unavailable,
            Failure::SchemaVersion(_)
            | Failure::UnsupportedSchema { .. }
            | Failure::MissingMigration { .. }
            | Failure::EmptyMigrationHistory => ErrorKind::IncompatibleSchema,
            Failure::InvalidRecord { .. }
            | Failure::InvalidLink(_)
            | Failure::LinkMetadata(_)
            | Failure::Metadata { .. } => ErrorKind::InvalidData,
        }
    }
}

impl From<Failure> for Error {
    fn from(cause: Failure) -> Self {
        Self { cause }
    }
}

#[derive(Debug, thiserror::Error)]
pub(super) enum Failure {
    #[error(transparent)]
    Runtime(#[from] bpfman_fs::Error),
    #[error("unsupported unload: {0}")]
    Unsupported(&'static str),
    #[error("only standalone tracepoint links are implemented")]
    UnsupportedLink,
    #[error("invalid link: {0}")]
    InvalidLink(&'static str),
    #[error("invalid link metadata")]
    LinkMetadata(#[source] serde_json::Error),
    #[error("SQLite store requires WAL setup")]
    WalRequired,
    #[error("SQLite operation failed")]
    Sqlite(#[from] rusqlite::Error),
    #[error("access database at {}", path.display())]
    Filesystem {
        path: std::path::PathBuf,
        source: std::io::Error,
    },
    #[error("cannot read Go schema version")]
    SchemaVersion(#[source] rusqlite::Error),
    #[error("schema version mismatch: database is at {found}, expected {SCHEMA_VERSION}")]
    UnsupportedSchema { found: i64 },
    #[error(
        "schema version mismatch: migration {version} is missing below database version {current}"
    )]
    MissingMigration { version: i64, current: i64 },
    #[error("schema version mismatch: empty migration history")]
    EmptyMigrationHistory,
    #[error("invalid program {id}: {reason}")]
    InvalidRecord { id: i64, reason: String },
    #[error("invalid metadata for program {id}")]
    Metadata { id: i64, source: serde_json::Error },
}

impl From<Error> for bpfman_store::Error {
    fn from(error: Error) -> Self {
        use bpfman_store::ErrorKind as Kind;
        if let Failure::Sqlite(rusqlite::Error::SqliteFailure(cause, _))
        | Failure::SchemaVersion(rusqlite::Error::SqliteFailure(cause, _)) = &error.cause
        {
            if cause.code == rusqlite::ErrorCode::DatabaseBusy {
                return Self::new(Kind::Contended, error.cause);
            }
            if cause.extended_code == rusqlite::ffi::SQLITE_READONLY_ROLLBACK {
                return Self::new(Kind::SetupRequired, error.cause);
            }
        }
        if matches!(&error.cause, Failure::WalRequired) {
            return Self::new(Kind::SetupRequired, error.cause);
        }
        let kind = match error.kind() {
            ErrorKind::Unavailable => Kind::Unavailable,
            ErrorKind::IncompatibleSchema => match error.cause {
                Failure::UnsupportedSchema { found } if found < SCHEMA_VERSION => {
                    Kind::UpgradeRequired
                }
                _ => Kind::IncompatibleState,
            },
            ErrorKind::InvalidData => Kind::InvalidData,
            ErrorKind::Unsupported => Kind::Unsupported,
        };
        Self::new(kind, error.cause)
    }
}
