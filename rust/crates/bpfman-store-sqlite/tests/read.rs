//! Read-only contract against the Go migration SQL, with no kernel dependency.

use bpfman_fs::{RuntimeDirectory, RuntimeLayout};
use bpfman_store_sqlite::{ErrorKind, Store, create_if_missing};

#[path = "../../../tests/support/mod.rs"]
mod support;

fn read_programs(
    path: &std::path::Path,
) -> Result<Vec<bpfman_model::StoredProgramSummary>, bpfman_store_sqlite::Error> {
    Store::open(path)?.read_programs()
}

fn create_store(layout: &RuntimeLayout) -> Result<(), Box<dyn std::error::Error>> {
    let runtime = RuntimeDirectory::open_or_create(layout.clone())?;
    runtime.with_writer(
        bpfman_lock::AcquireOptions {
            timeout: std::time::Duration::from_secs(1),
            cancelled: None,
        },
        |writer| create_if_missing(&writer),
    )??;

    Ok(())
}

#[test]
fn reads_go_schema_and_leaves_database_unchanged() -> Result<(), Box<dyn std::error::Error>> {
    let db = support::database()?;
    support::seed(&db)?;
    let before = std::fs::read(&db.path)?;
    let programs = read_programs(&db.path)?;

    assert_eq!(
        programs.iter().map(|p| p.id().get()).collect::<Vec<_>>(),
        [7, 42]
    );
    assert_eq!(programs[1].name(), "pass");
    assert_eq!(programs[1].application(), "demo");
    assert_eq!(
        programs[1]
            .links()
            .iter()
            .map(|id| id.get())
            .collect::<Vec<_>>(),
        [2, 10]
    );
    assert_eq!(before, std::fs::read(&db.path)?);
    assert_eq!(std::fs::read_dir(db.runtime.join("db"))?.count(), 1);

    Ok(())
}

#[test]
fn missing_database_is_not_created() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("missing.db");
    let error = read_programs(&path).expect_err("missing database");

    assert_eq!(error.kind(), ErrorKind::Unavailable);
    assert!(!path.exists());

    Ok(())
}

#[test]
fn refuses_old_and_new_schemas_without_migrating() -> Result<(), Box<dyn std::error::Error>> {
    for version in [2, 4] {
        let db = support::database()?;
        db.connection
            .execute("UPDATE goose_db_version SET version_id = ?1", [version])?;
        let before = std::fs::read(&db.path)?;
        create_store(&RuntimeLayout::try_from(db.runtime.clone())?)?;

        assert_eq!(
            read_programs(&db.path)
                .expect_err("unsupported schema")
                .kind(),
            ErrorKind::IncompatibleSchema
        );
        assert_eq!(before, std::fs::read(&db.path)?);
    }

    Ok(())
}

#[test]
fn creates_go_schema_and_history_idempotently() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let layout = RuntimeLayout::try_from(directory.path().join("runtime"))?;
    let path = layout.database_path();
    create_store(&layout)?;

    assert!(read_programs(&path)?.is_empty());

    let before = std::fs::read(&path)?;
    create_store(&layout)?;

    assert_eq!(before, std::fs::read(&path)?);

    let actual = rusqlite::Connection::open(&path)?;
    let expected = support::database()?;

    for query in [
        "SELECT name, sql FROM sqlite_schema WHERE name NOT LIKE 'sqlite_%' ORDER BY name",
        "SELECT CAST(version_id AS TEXT), CAST(is_applied AS TEXT) FROM goose_db_version ORDER BY id",
    ] {
        let values =
            |connection: &rusqlite::Connection| -> rusqlite::Result<Vec<(String, String)>> {
                connection
                    .prepare(query)?
                    .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
                    .collect()
            };

        assert_eq!(values(&actual)?, values(&expected.connection)?);
    }

    let mode: String = actual.pragma_query_value(None, "journal_mode", |row| row.get(0))?;
    assert_eq!(mode, "wal");

    for entry in std::fs::read_dir(path.parent().ok_or("missing parent")?)? {
        assert!(matches!(
            entry?.file_name().to_str(),
            Some("store.db" | "store.db-wal" | "store.db-shm")
        ));
    }

    Ok(())
}

#[test]
fn existing_empty_or_corrupt_files_are_never_repaired() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let layout = RuntimeLayout::try_from(directory.path().join("runtime"))?;
    let path = layout.database_path();
    std::fs::create_dir_all(path.parent().ok_or("missing database parent")?)?;

    for bytes in [b"".as_slice(), b"not a SQLite database".as_slice()] {
        std::fs::write(&path, bytes)?;
        create_store(&layout)?;
        assert!(read_programs(&path).is_err());
        assert_eq!(std::fs::read(&path)?, bytes);
    }

    Ok(())
}

#[test]
fn reads_committed_wal_state() -> Result<(), Box<dyn std::error::Error>> {
    let db = support::database()?;
    db.connection.pragma_update(None, "journal_mode", "WAL")?;
    support::seed(&db)?;

    assert_eq!(read_programs(&db.path)?.len(), 2);

    Ok(())
}

#[test]
fn inspection_distinguishes_absence_from_incompatible_or_broken_state()
-> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let missing = directory.path().join("missing/store.db");

    assert!(Store::inspect(&missing)?.is_none());
    assert!(!directory.path().join("missing").exists());

    let db = support::database()?;
    db.connection
        .execute("UPDATE goose_db_version SET version_id = 99", [])?;
    let before = std::fs::read(&db.path)?;
    let mut observed = Store::inspect(&db.path)?.ok_or("existing store")?;

    assert_eq!(observed.schema_version(), 99);
    assert_eq!(
        observed
            .read_programs()
            .expect_err("unsupported schema")
            .kind(),
        ErrorKind::IncompatibleSchema
    );
    assert_eq!(std::fs::read(&db.path)?, before);

    let corrupt = directory.path().join("corrupt.db");
    std::fs::write(&corrupt, b"not SQLite")?;

    assert!(Store::inspect(&corrupt).is_err());

    let dangling = directory.path().join("dangling.db");
    std::os::unix::fs::symlink(&missing, &dangling)?;

    assert!(Store::inspect(&dangling).is_err());
    assert!(!missing.exists());

    Ok(())
}

#[test]
fn reads_recheck_schema_after_opening_observation() -> Result<(), Box<dyn std::error::Error>> {
    let db = support::database()?;
    let mut store = Store::open(&db.path)?;

    assert_eq!(store.schema_version(), 3);
    db.connection
        .execute("UPDATE goose_db_version SET version_id = 4", [])?;
    assert_eq!(
        store.read_programs().expect_err("schema changed").kind(),
        ErrorKind::IncompatibleSchema
    );

    Ok(())
}

#[test]
fn writer_upgrades_go_schemas_in_place() -> Result<(), Box<dyn std::error::Error>> {
    use bpfman_store::OpenStore;

    for version in [0, 1, 2, 3] {
        let db = support::database()?;
        support::seed(&db)?;
        if version < 3 {
            db.connection.execute_batch(
                include_str!(
                    "../../../../platform/store/sqlite/migrations/00003_index_observations.sql"
                )
                .split_once("-- +goose Down")
                .expect("migration has a Down section")
                .1,
            )?;
        }
        if version < 2 {
            db.connection.execute_batch("DROP TABLE link_lsm_details")?;
        }
        db.connection.execute(
            "DELETE FROM goose_db_version WHERE version_id > ?1",
            [version],
        )?;

        if version == 0 {
            db.connection
                .execute_batch("DROP TABLE goose_db_version; PRAGMA user_version=16")?;
        }

        let layout = RuntimeLayout::try_from(db.runtime.clone())?;
        let runtime = RuntimeDirectory::open_existing(layout)?.expect("runtime");
        let mut store = runtime.with_writer(
            bpfman_lock::AcquireOptions {
                timeout: std::time::Duration::from_secs(1),
                cancelled: None,
            },
            |writer| bpfman_store_sqlite::Backend.open(&writer),
        )??;
        assert_eq!(store.schema_version(), bpfman_store_sqlite::SCHEMA_VERSION);
        assert_eq!(store.read_programs()?.len(), 2);
    }

    Ok(())
}

#[test]
fn failed_upgrade_keeps_committed_steps_and_reports_the_failure()
-> Result<(), Box<dyn std::error::Error>> {
    use bpfman_store::OpenStore;
    let db = support::database()?;
    support::seed(&db)?;
    db.connection.execute_batch(
        "DROP TABLE link_lsm_details;
         DROP INDEX idx_managed_programs_map_set;
         DELETE FROM goose_db_version WHERE version_id > 1;",
    )?;
    // The still-existing TCX index makes the second statement of migration 3 fail.
    let runtime = RuntimeDirectory::open_existing(RuntimeLayout::try_from(db.runtime.clone())?)?
        .expect("runtime");
    let error = runtime
        .with_writer(
            bpfman_lock::AcquireOptions {
                timeout: std::time::Duration::from_secs(1),
                cancelled: None,
            },
            |writer| bpfman_store_sqlite::Backend.open(&writer),
        )?
        .expect_err("migration must fail");
    assert_eq!(error.kind(), bpfman_store::ErrorKind::Unavailable);
    let version: i64 =
        db.connection
            .query_row("SELECT MAX(version_id) FROM goose_db_version", [], |row| {
                row.get(0)
            })?;
    assert_eq!(version, 2);
    let programs: i64 =
        db.connection
            .query_row("SELECT COUNT(*) FROM managed_programs", [], |row| {
                row.get(0)
            })?;
    assert_eq!(programs, 2);
    let index_count: i64 = db.connection.query_row(
        "SELECT COUNT(*) FROM sqlite_schema WHERE name = 'idx_managed_programs_map_set'",
        [],
        |row| row.get(0),
    )?;
    assert_eq!(index_count, 0);
    Ok(())
}

#[test]
fn writer_refuses_missing_migration_history_below_current_version()
-> Result<(), Box<dyn std::error::Error>> {
    use bpfman_store::OpenStore;
    let db = support::database()?;
    db.connection
        .execute("DELETE FROM goose_db_version WHERE version_id = 2", [])?;
    let runtime = RuntimeDirectory::open_existing(RuntimeLayout::try_from(db.runtime.clone())?)?
        .expect("runtime");
    let error = runtime
        .with_writer(
            bpfman_lock::AcquireOptions {
                timeout: std::time::Duration::from_secs(1),
                cancelled: None,
            },
            |writer| bpfman_store_sqlite::Backend.open(&writer),
        )?
        .expect_err("missing migration");
    assert_eq!(error.kind(), bpfman_store::ErrorKind::IncompatibleState);
    Ok(())
}

#[test]
fn mutable_open_recovers_a_hot_rollback_journal() -> Result<(), Box<dyn std::error::Error>> {
    use bpfman_store::OpenStore;
    use rusqlite::{Connection, OpenFlags};

    if let Some(path) = std::env::var_os("BPFMAN_TEST_CRASH_DATABASE") {
        let mut connection = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        connection.pragma_update(None, "cache_size", 1)?;
        let tx = connection.transaction()?;
        tx.execute("UPDATE map_sets SET pin_path = printf('%01048576d', 1)", [])?;
        // Simulate an interrupted writer without running SQLite cleanup.
        std::process::exit(0);
    }

    let db = support::database()?;
    support::seed(&db)?;
    let child = std::process::Command::new(std::env::current_exe()?)
        .args(["--exact", "mutable_open_recovers_a_hot_rollback_journal"])
        .env("BPFMAN_TEST_CRASH_DATABASE", &db.path)
        .output()?;
    assert!(child.status.success(), "{child:?}");

    let reader = Connection::open_with_flags(&db.path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let error = reader
        .query_row("SELECT MAX(version_id) FROM goose_db_version", [], |row| {
            row.get::<_, i64>(0)
        })
        .expect_err("read-only connection cannot recover a hot rollback journal");
    assert!(
        matches!(error, rusqlite::Error::SqliteFailure(error, _) if error.extended_code == rusqlite::ffi::SQLITE_READONLY_ROLLBACK)
    );
    drop(reader);

    let layout = RuntimeLayout::try_from(db.runtime.clone())?;
    let runtime = RuntimeDirectory::open_existing(layout)?.expect("runtime");
    let mut store = runtime.with_writer(
        bpfman_lock::AcquireOptions {
            timeout: std::time::Duration::from_secs(1),
            cancelled: None,
        },
        |writer| bpfman_store_sqlite::Backend.open(&writer),
    )??;
    assert_eq!(store.read_programs()?.len(), 2);
    let pin: String =
        db.connection
            .query_row("SELECT pin_path FROM map_sets WHERE id = 42", [], |row| {
                row.get(0)
            })?;
    assert_eq!(pin, "/run/bpfman/fs/maps/42");
    Ok(())
}
