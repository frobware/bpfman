use std::{
    fs::OpenOptions,
    io,
    os::unix::fs::{OpenOptionsExt, PermissionsExt},
    path::Path,
};

use rusqlite::{Connection, OpenFlags, TransactionBehavior};

use crate::{Error, error::Failure};

// Go remains the schema authority. These files contain plain SQL plus Goose
// comment directives; execute each Up section in its own transaction.
const MIGRATIONS: [(i64, &str); 3] = [
    (
        1,
        include_str!("../../../../platform/store/sqlite/migrations/00001_baseline.sql"),
    ),
    (
        2,
        include_str!("../../../../platform/store/sqlite/migrations/00002_add_lsm.sql"),
    ),
    (
        3,
        include_str!("../../../../platform/store/sqlite/migrations/00003_index_observations.sql"),
    ),
];

/// Create a missing database using Go's schema and a runtime-bound writer.
///
/// The runtime capability has already prepared the parent directory.
/// Existing paths are never replaced, repaired, or migrated. Creation happens
/// in a temporary sibling file, published without clobbering any competing
/// creator's database. Callers must still validate existing state when reading.
///
/// Acquire authority once and borrow it for each operation:
///
/// ```no_run
/// use bpfman_fs::RuntimeDirectory;
/// use bpfman_lock::AcquireOptions;
/// use bpfman_store_sqlite::create_if_missing;
/// fn create(runtime: &RuntimeDirectory, options: AcquireOptions<'_>)
///     -> Result<(), Box<dyn std::error::Error>> {
///     runtime.with_writer(options, |writer| create_if_missing(&writer))??;
///     Ok(())
/// }
/// ```
///
/// An unlocked directory is not write authority:
///
/// ```compile_fail
/// use bpfman_fs::RuntimeDirectory;
/// use bpfman_store_sqlite::create_if_missing;
/// fn unlocked(runtime: &RuntimeDirectory) {
///     create_if_missing(runtime);
/// }
/// ```
///
/// Nor is a path combined with an arbitrary lock:
///
/// ```compile_fail
/// use bpfman_lock::WritePermit;
/// use bpfman_store_sqlite::create_if_missing;
/// fn mismatched(path: &std::path::Path, permit: &WritePermit<'_>) {
///     create_if_missing(path, permit);
/// }
/// ```
#[tracing::instrument(name = "store.create", level = "debug", skip_all, fields(runtime = %writer.layout().root().display()), err)]
pub fn create_if_missing(writer: &bpfman_fs::RuntimeWriter<'_>) -> Result<(), Error> {
    create(&writer.database_path(), &MIGRATIONS).map_err(Error::from)
}

fn create(path: &Path, migrations: &[(i64, &str)]) -> Result<(), Failure> {
    let filesystem = |source| Failure::Filesystem {
        path: path.to_owned(),
        source,
    };

    // Inspect the entry itself: a dangling symlink is existing state too.
    match std::fs::symlink_metadata(path) {
        Ok(_) => return Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(filesystem(error)),
    }

    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let temporary = staging_directory(parent).map_err(filesystem)?;
    let staged = temporary.path().join("store.db");
    // The staged inode keeps its permissions when published. Close its raw
    // descriptor before SQLite opens the file and takes advisory locks.
    drop(
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&staged)
            .map_err(filesystem)?,
    );
    let mut connection = Connection::open_with_flags(&staged, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    crate::queries::set_full_synchronous(&connection)?;
    crate::queries::enable_foreign_keys(&connection)?;
    migrate(&mut connection, migrations)?;
    crate::queries::checkpoint_staged(&connection)?;
    connection
        .close()
        .map_err(|(_, error)| Failure::Sqlite(error))?;

    let directory = std::fs::File::open(parent).map_err(filesystem)?;
    std::fs::hard_link(staged, path).map_err(filesystem)?;
    directory.sync_all().map_err(filesystem)
}

fn staging_directory(parent: &Path) -> io::Result<tempfile::TempDir> {
    tempfile::Builder::new()
        .prefix(".store-init-")
        .permissions(std::fs::Permissions::from_mode(0o700))
        .tempdir_in(parent)
}

pub(super) fn migrate_existing(connection: &mut Connection) -> Result<(), Failure> {
    migrate(connection, &MIGRATIONS)
}

pub(super) fn require_migration_history(versions: &[i64], current: i64) -> Result<(), Failure> {
    require_history(versions, current, &MIGRATIONS)
}

fn require_history(
    versions: &[i64],
    current: i64,
    migrations: &[(i64, &str)],
) -> Result<(), Failure> {
    if let Some(&(version, _)) = migrations
        .iter()
        .find(|(version, _)| *version < current && !versions.contains(version))
    {
        return Err(Failure::MissingMigration { version, current });
    }
    Ok(())
}

fn migrate(connection: &mut Connection, migrations: &[(i64, &str)]) -> Result<(), Failure> {
    let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let versions = crate::queries::migration_history(&tx)?;
    let current = versions
        .iter()
        .copied()
        .max()
        .ok_or(Failure::EmptyMigrationHistory)?;
    if current > crate::SCHEMA_VERSION {
        return Err(Failure::UnsupportedSchema { found: current });
    }
    require_history(&versions, current, migrations)?;
    tx.commit()?;
    crate::queries::enable_wal(connection)?;

    for &(version, sql) in migrations.iter().filter(|(version, _)| *version > current) {
        let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let up = sql.split_once("-- +goose Down").map_or(sql, |(up, _)| up);
        // Rusqlite prepares each statement in the embedded migration in order.
        tx.execute_batch(up)?;
        crate::queries::record_schema_version(&tx, version)?;
        tx.commit()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creation_reports_filesystem_errors_without_backend_types()
    -> Result<(), Box<dyn std::error::Error>> {
        let directory = tempfile::tempdir()?;
        let parent = directory.path().join("not-a-directory");
        std::fs::write(&parent, b"preserve me")?;

        // Exercise the adapter's error translation directly. The public API
        // cannot accept an arbitrary destination or an unrelated lock anymore.
        let error =
            Error::from(create(&parent.join("store.db"), &MIGRATIONS).expect_err("invalid parent"));

        assert_eq!(error.kind(), crate::ErrorKind::Unavailable);
        assert_eq!(std::fs::read(parent)?, b"preserve me");

        Ok(())
    }

    #[test]
    fn staging_directory_is_owner_only() -> Result<(), Box<dyn std::error::Error>> {
        let parent = tempfile::tempdir()?;
        let staging = staging_directory(parent.path())?;
        assert_eq!(
            std::fs::metadata(staging.path())?.permissions().mode() & 0o777,
            0o700
        );
        Ok(())
    }

    #[test]
    fn published_database_is_owner_only() -> Result<(), Box<dyn std::error::Error>> {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("store.db");
        create(&path, &MIGRATIONS)?;

        assert_eq!(std::fs::metadata(path)?.permissions().mode() & 0o777, 0o600);
        Ok(())
    }

    #[test]
    fn failed_schema_creation_is_not_published() -> Result<(), Box<dyn std::error::Error>> {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("store.db");
        let migrations = [
            (1, "CREATE TABLE partial (id INTEGER);"),
            (2, "invalid SQL;"),
        ];

        assert!(create(&path, &migrations).is_err());
        assert!(!path.exists());
        assert_eq!(std::fs::read_dir(directory.path())?.count(), 0);

        Ok(())
    }
}
