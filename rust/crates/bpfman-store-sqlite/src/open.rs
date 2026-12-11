use std::{io, path::Path};

use rusqlite::{Connection, OpenFlags};

use crate::{Error, SCHEMA_VERSION, Store, error::Failure};

impl Store {
    /// Observe an existing store without creating or migrating it.
    ///
    /// `None` means the path was absent. Existing empty/corrupt databases,
    /// dangling symlinks, and permission errors are failures, not absence.
    /// Call under the writer lock when this observation drives opening decisions.
    pub fn inspect(path: &Path) -> Result<Option<Self>, Error> {
        Self::inspect_path(path, || Self::open_observed(path))
    }

    pub(super) fn inspect_ready(path: &Path) -> Result<Option<Self>, Error> {
        Self::inspect_path(path, || {
            let mut connection = connection(path)?;
            let tx = connection.transaction()?;
            let version = schema_version(&tx)?;
            require_supported(version)?;
            let versions = crate::queries::recorded_migrations(&tx)?;
            crate::create::require_migration_history(&versions, version)?;
            if crate::queries::journal_mode(&tx)? != "wal" {
                return Err(Failure::WalRequired);
            }
            tx.commit()?;
            Ok(Self::with_reader(path, connection, version))
        })
    }

    pub(super) fn inspect_for_write(
        writer: &bpfman_fs::RuntimeWriter<'_>,
    ) -> Result<Option<(i64, Connection)>, Error> {
        Self::inspect_path(&writer.database_path(), || {
            // SQLite can recover a hot rollback journal during schema admission.
            let mut connection = existing_write_connection(writer)?;
            let version = observe_version(&mut connection)?;
            Ok((version, connection))
        })
    }

    fn inspect_path<T>(
        path: &Path,
        open: impl FnOnce() -> Result<T, Failure>,
    ) -> Result<Option<T>, Error> {
        match std::fs::symlink_metadata(path) {
            Ok(_) => open().map(Some).map_err(Error::from),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(source) => Err(Failure::Filesystem {
                path: path.to_owned(),
                source,
            }
            .into()),
        }
    }

    /// Open a required existing store and validate the supported schema.
    ///
    /// Never creates files or applies migrations. Runtime uses this to
    /// check the postcondition after creation while still under the lock.
    pub fn open(path: &Path) -> Result<Self, Error> {
        let store = Self::open_observed(path)?;
        require_supported(store.schema_version)?;

        Ok(store)
    }

    /// Schema version observed when this handle was opened.
    ///
    /// It is an observation, not a guarantee against later external changes.
    pub fn schema_version(&self) -> i64 {
        self.schema_version
    }

    fn open_observed(path: &Path) -> Result<Self, Failure> {
        let mut connection = connection(path)?;
        let version = observe_version(&mut connection)?;
        Ok(Self::with_reader(path, connection, version))
    }

    fn with_reader(path: &Path, connection: Connection, schema_version: i64) -> Self {
        Self {
            reader: std::sync::Arc::new(crate::reader::Reader::new(path, connection)),
            schema_version,
        }
    }
}

fn observe_version(connection: &mut Connection) -> Result<i64, Failure> {
    let tx = connection.transaction()?;
    let version = schema_version(&tx)?;
    tx.commit()?;
    Ok(version)
}

pub(super) fn schema_version(connection: &Connection) -> Result<i64, Failure> {
    match crate::queries::schema_version(connection) {
        Ok(version) => Ok(version),
        Err(error) if error.sqlite_error_code() == Some(rusqlite::ErrorCode::Unknown) => {
            if crate::queries::is_legacy_schema(connection).map_err(Failure::SchemaVersion)? {
                Ok(0)
            } else {
                Err(Failure::SchemaVersion(error))
            }
        }
        Err(error) => Err(Failure::SchemaVersion(error)),
    }
}

pub(super) fn require_supported(found: i64) -> Result<(), Failure> {
    if found != SCHEMA_VERSION {
        return Err(Failure::UnsupportedSchema { found });
    }

    Ok(())
}

#[tracing::instrument(name = "store.connection.open", level = "debug", skip_all, err)]
pub(super) fn connection(path: &Path) -> Result<Connection, Failure> {
    let connection = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    connection.busy_timeout(std::time::Duration::from_secs(5))?;
    crate::queries::enable_foreign_keys(&connection)?;

    Ok(connection)
}

#[tracing::instrument(name = "store.connection.open_writer", level = "debug", skip_all, err)]
pub(super) fn write_connection(
    writer: &bpfman_fs::RuntimeWriter<'_>,
) -> Result<Connection, Failure> {
    let connection = existing_write_connection(writer)?;
    require_supported(schema_version(&connection)?)?;
    crate::queries::enable_wal(&connection)?;
    Ok(connection)
}

pub(super) fn existing_write_connection(
    writer: &bpfman_fs::RuntimeWriter<'_>,
) -> Result<Connection, Failure> {
    let connection =
        Connection::open_with_flags(writer.database_path(), OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    connection.busy_timeout(std::time::Duration::from_secs(5))?;
    crate::queries::enable_foreign_keys(&connection)?;
    crate::queries::set_full_synchronous(&connection)?;
    Ok(connection)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writer_refuses_newer_schema_before_changing_journal_mode()
    -> Result<(), Box<dyn std::error::Error>> {
        let directory = tempfile::tempdir()?;
        let layout = bpfman_fs::RuntimeLayout::try_from(directory.path().to_owned())?;
        let runtime = bpfman_fs::RuntimeDirectory::open_or_create(layout)?;
        runtime.with_writer(
            bpfman_lock::AcquireOptions {
                timeout: std::time::Duration::from_secs(1),
                cancelled: None,
            },
            |writer| -> Result<(), Box<dyn std::error::Error>> {
                use bpfman_store::DispatcherStore;
                let path = writer.database_path();
                let setup = Connection::open(&path)?;
                setup.execute_batch(
                    "CREATE TABLE goose_db_version (version_id INTEGER);
                     INSERT INTO goose_db_version VALUES (99);",
                )?;
                setup.close().map_err(|(_, error)| error)?;
                let before = std::fs::read(&path)?;
                let error = crate::Backend
                    .delete_dispatcher(
                        &writer,
                        bpfman_model::DispatcherKey::Xdp(bpfman_model::XdpKey {
                            nsid: std::num::NonZeroU64::MIN,
                            ifindex: std::num::NonZeroU32::MIN,
                        }),
                    )
                    .expect_err("newer schema");
                assert_eq!(error.kind(), bpfman_store::ErrorKind::IncompatibleState);
                let observed = connection(&path)?;
                let journal: String =
                    observed.pragma_query_value(None, "journal_mode", |row| row.get(0))?;
                assert_eq!(journal, "delete");
                assert!(
                    std::fs::read(path)? == before,
                    "database bytes changed after refusal"
                );
                Ok(())
            },
        )??;
        Ok(())
    }

    #[test]
    fn existing_writer_uses_full_synchronization() -> Result<(), Box<dyn std::error::Error>> {
        let directory = tempfile::tempdir()?;
        let layout = bpfman_fs::RuntimeLayout::try_from(directory.path().to_owned())?;
        let runtime = bpfman_fs::RuntimeDirectory::open_or_create(layout)?;
        runtime.with_writer(
            bpfman_lock::AcquireOptions {
                timeout: std::time::Duration::from_secs(1),
                cancelled: None,
            },
            |writer| -> Result<(), Box<dyn std::error::Error>> {
                crate::create_if_missing(&writer)?;
                let connection = write_connection(&writer)?;
                let synchronous: i64 =
                    connection.pragma_query_value(None, "synchronous", |row| row.get(0))?;
                assert_eq!(synchronous, 2, "SQLite FULL synchronous mode");
                Ok(())
            },
        )??;
        Ok(())
    }
}
