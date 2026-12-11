//! One shared MR–SW scenario, using the same active-store setup as the CLI.
#![allow(clippy::expect_used)]

use bpfman_fs::{RuntimeDirectory, RuntimeLayout};
use bpfman_lock::AcquireOptions;
use bpfman_model::Symbol;
use bpfman_runtime::{ActiveStore, Bpfman, Cancellation};
use bpfman_store::{CommitLoad, LoadRecord, OpenStore, ProgramReader};
use std::{collections::BTreeMap, num::NonZeroU32, sync::mpsc, time::Duration};

const BUDGET: Duration = Duration::from_secs(5);

fn exercise<S: OpenStore + CommitLoad + Copy + Send + Sync>(backend: S)
where
    S::Reader: bpfman_store::LinkReader,
{
    let temporary = tempfile::tempdir().expect("runtime directory");
    let layout = RuntimeLayout::try_from(temporary.path().to_owned()).expect("layout");
    let store = ActiveStore::open(backend, &layout, BUDGET).expect("startup");
    let shared = Bpfman::new(
        ActiveStore::open(backend, &layout, BUDGET).expect("shared application"),
        bpfman_kernel_aya::Kernel::default(),
        Duration::from_millis(50),
    );
    let runtime = RuntimeDirectory::open_existing(layout.clone())
        .expect("open runtime")
        .expect("existing runtime");

    runtime
        .with_writer(
            AcquireOptions {
                timeout: BUDGET,
                cancelled: None,
            },
            |writer| {
                std::thread::scope(|scope| {
                    let mut workers = Vec::new();

                    for _ in 0..4 {
                        let (request, requests) = mpsc::channel();
                        let (reply, replies) = mpsc::channel();
                        let layout = &layout;
                        let shared = &shared;

                        scope.spawn(move || {
                            // Startup and opening a fresh reader must complete while
                            // the other thread owns the giant lock, before it releases it.
                            let active = ActiveStore::open_with_cancellation(
                                backend,
                                layout,
                                Duration::from_millis(50),
                                &Cancellation::new(),
                            )
                            .expect("reader startup must not wait for writer");
                            let runtime = RuntimeDirectory::open_existing(layout.clone())
                                .expect("read-only runtime")
                                .expect("runtime");
                            let mut reader = active
                                .open_reader(&runtime)
                                .expect("reader")
                                .expect("store");

                            let bpfman = Bpfman::new(
                                active,
                                bpfman_kernel_aya::Kernel::default(),
                                Duration::from_millis(50),
                            );
                            assert!(
                                bpfman
                                    .list_entries(&Default::default())
                                    .expect("full listing must not wait for writer")
                                    .is_empty()
                            );
                            let missing = bpfman
                                .get(NonZeroU32::new(u32::MAX).expect("id"))
                                .expect_err("missing record, without waiting for writer");

                            assert_eq!(
                                missing.kind(),
                                bpfman_runtime::ObservationErrorKind::NotFound
                            );
                            reply.send(()).expect("ready");

                            while requests.recv().is_ok() {
                                let records = reader
                                    .read_records()
                                    .expect("complete snapshot during publication");
                                let mut ids: Vec<_> =
                                    records.iter().map(|row| row.id.get()).collect();
                                ids.sort_unstable();

                                assert_eq!(ids, (1..=ids.len() as u32).collect::<Vec<_>>());
                                for row in records {
                                    assert_eq!(row.map_set, row.id);
                                    assert_eq!(row.metadata["sequence"], row.id.to_string());
                                    assert_eq!(row.spec.name().as_str(), "trace");
                                }

                                // Exercise application reads too; separate calls may
                                // legitimately observe different committed generations.
                                bpfman
                                    .list(&Default::default())
                                    .expect("listing must not wait for writer");
                                shared
                                    .list(&Default::default())
                                    .expect("shared instance permits concurrent readers");
                                reply.send(()).expect("read completed");
                            }
                        });

                        workers.push((request, replies));
                    }

                    for (_, replies) in &workers {
                        replies
                            .recv_timeout(BUDGET)
                            .expect("readers opened with writer held");
                    }

                    for sequence in 1..=32 {
                        for (request, _) in &workers {
                            request.send(()).expect("read concurrently");
                        }

                        store
                            .commit_program(
                                &writer,
                                LoadRecord {
                                    owner: "",
                                    map_owner: None,
                                    shared_maps: &[],
                                    globals: &Default::default(),
                                    id: NonZeroU32::new(sequence).expect("id"),
                                    spec: &bpfman_model::ProgramSpec::Tracepoint(
                                        Symbol::try_from("trace").expect("symbol"),
                                    ),
                                    source: &bpfman_model::ProgramSource::File(Some(
                                        "/source.o".into(),
                                    )),
                                    license: "GPL",
                                    created_at: "2026-10-03T12:00:00Z",
                                    metadata: &BTreeMap::from([(
                                        "sequence".into(),
                                        sequence.to_string(),
                                    )]),
                                },
                            )
                            .expect("single writer commit");

                        for (_, replies) in &workers {
                            replies
                                .recv_timeout(BUDGET)
                                .expect("readers progressed with writer held");
                        }
                    }
                });
            },
        )
        .expect("writer scope");

    assert_eq!(
        shared
            .list(&Default::default())
            .expect("latest state through retained handle")
            .len(),
        32
    );
    let mut reader = store.open_reader(&runtime).expect("reader").expect("store");
    assert_eq!(
        reader.read_records().expect("final committed state").len(),
        32
    );
}

#[test]
fn sqlite_multiple_readers_single_writer() {
    exercise(bpfman_store_sqlite::Backend);
}

fn concurrent_startup<S: OpenStore + Copy + Send>(backend: S) {
    let temporary = tempfile::tempdir().expect("tempdir");
    let layout = RuntimeLayout::try_from(temporary.path().join("runtime")).expect("layout");

    let start = std::sync::Barrier::new(4);

    std::thread::scope(|scope| {
        let start = &start;
        let mut threads = Vec::new();

        for _ in 0..4 {
            let layout = &layout;
            threads.push(scope.spawn(move || {
                start.wait();
                let active = ActiveStore::open(backend, layout, BUDGET).expect("startup");
                let bpfman = Bpfman::new(active, bpfman_kernel_aya::Kernel::default(), BUDGET);
                let records = bpfman
                    .list(&Default::default())
                    .expect("complete initialized store");

                assert!(records.is_empty());
            }));
        }

        for thread in threads {
            thread.join().expect("startup thread");
        }
    });
}

#[test]
fn sqlite_concurrent_startup() {
    concurrent_startup(bpfman_store_sqlite::Backend);
}

#[test]
fn readers_recheck_after_writer_upgrades_numbered_and_legacy_schemas() {
    struct ObservedBackend(mpsc::Sender<()>);

    impl OpenStore for ObservedBackend {
        type Reader = bpfman_store_sqlite::Store;

        fn open_reader(
            &self,
            runtime: &RuntimeDirectory,
        ) -> Result<Option<Self::Reader>, bpfman_store::Error> {
            let result = bpfman_store_sqlite::Backend.open_reader(runtime);
            if matches!(&result, Err(error) if error.kind() == bpfman_store::ErrorKind::UpgradeRequired)
            {
                self.0.send(()).expect("report older schema");
            }
            result
        }

        fn open(
            &self,
            _: &bpfman_fs::RuntimeWriter<'_>,
        ) -> Result<Self::Reader, bpfman_store::Error> {
            Err(bpfman_store::Error::new(
                bpfman_store::ErrorKind::InvalidData,
                std::io::Error::other("reader tried to migrate"),
            ))
        }
    }

    for legacy in [false, true] {
        let temp = tempfile::tempdir().expect("directory");
        let layout = RuntimeLayout::try_from(temp.path().join("runtime")).expect("layout");
        let active =
            ActiveStore::open(bpfman_store_sqlite::Backend, &layout, BUDGET).expect("store");
        let runtime = RuntimeDirectory::open_existing(layout.clone())
            .expect("open")
            .expect("runtime");
        let options = AcquireOptions {
            timeout: BUDGET,
            cancelled: None,
        };
        let (seen, observations) = mpsc::channel();
        let app = Bpfman::new(
            active,
            bpfman_kernel_aya::Kernel::default(),
            Duration::from_millis(10),
        );

        std::thread::scope(|scope| {
            let worker = runtime
                .with_writer(options, |writer| {
                    let connection = rusqlite::Connection::open_with_flags(
                        layout.database_path(),
                        rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE,
                    )
                    .expect("existing connection");
                    connection
                        .execute_batch(
                            "DROP INDEX idx_link_tcx_by_hook_priority;
                     DROP INDEX idx_managed_programs_map_set;
                     DELETE FROM goose_db_version WHERE version_id = 3;",
                        )
                        .expect("schema version 2");
                    if legacy {
                        connection
                            .execute_batch(
                                "DROP TABLE link_lsm_details;
                         DROP TABLE goose_db_version;
                         PRAGMA user_version=16;",
                            )
                            .expect("legacy schema");
                    }

                    // Keep writer authority until the retained reader has exhausted its budget.
                    let app_ref = &app;
                    let error = scope
                        .spawn(move || app_ref.list(&Default::default()))
                        .join()
                        .expect("retained reader")
                        .expect_err("held writer lock");
                    assert_eq!(
                        error.kind(),
                        bpfman_runtime::ErrorKind::TimedOut,
                        "{error:#}"
                    );

                    let layout = &layout;
                    let worker = scope.spawn(move || {
                        ActiveStore::open_with_cancellation(
                            ObservedBackend(seen),
                            layout,
                            BUDGET,
                            &Cancellation::new(),
                        )
                        .expect("recheck upgraded store")
                    });

                    observations
                        .recv_timeout(BUDGET)
                        .expect("reader saw older schema");
                    bpfman_store_sqlite::Backend.open(&writer).expect("upgrade");
                    worker
                })
                .expect("writer scope");
            let upgraded = worker.join().expect("reader");
            let reader = Bpfman::new(upgraded, bpfman_kernel_aya::Kernel::default(), BUDGET);
            assert!(
                reader
                    .list(&Default::default())
                    .expect("new reader")
                    .is_empty()
            );
            assert!(
                app.list(&Default::default())
                    .expect("retained reader")
                    .is_empty()
            );
        });
    }
}

#[test]
fn retained_dispatcher_reads_honor_cancellation_during_schema_admission() {
    let temp = tempfile::tempdir().expect("directory");
    let layout = RuntimeLayout::try_from(temp.path().join("runtime")).expect("layout");
    let backend = bpfman_store_sqlite::Backend;
    let active = ActiveStore::open(backend, &layout, BUDGET).expect("store");
    let app = Bpfman::new(active, (), Duration::from_millis(50));
    let runtime = RuntimeDirectory::open_existing(layout.clone())
        .expect("open")
        .expect("runtime");
    runtime
        .with_writer(
            AcquireOptions {
                timeout: BUDGET,
                cancelled: None,
            },
            |_| {
                let connection = rusqlite::Connection::open_with_flags(
                    layout.database_path(),
                    rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE,
                )
                .expect("existing connection");
                for older_schema in [false, true] {
                    if older_schema {
                        connection
                            .execute("DELETE FROM goose_db_version WHERE version_id = 3", [])
                            .expect("older schema");
                    }
                    let cancellation = Cancellation::new();
                    cancellation.cancel();
                    let nsid = std::num::NonZeroU64::MIN;
                    let ifindex = NonZeroU32::MIN;
                    std::thread::scope(|scope| {
                        scope
                            .spawn(|| {
                                let xdp = bpfman_model::XdpKey { nsid, ifindex };
                                let tc = bpfman_model::TcKey {
                                    nsid,
                                    ifindex,
                                    direction: bpfman_model::TcDirection::Ingress,
                                };
                                for result in [
                                    app.list_xdp_dispatchers_with_cancellation(&cancellation)
                                        .map(|_| ()),
                                    app.get_xdp_dispatcher_with_cancellation(xdp, &cancellation)
                                        .map(|_| ()),
                                    app.list_tc_dispatchers_with_cancellation(&cancellation)
                                        .map(|_| ()),
                                    app.get_tc_dispatcher_with_cancellation(tc, &cancellation)
                                        .map(|_| ()),
                                ] {
                                    let error = result.expect_err("pre-cancelled dispatcher read");
                                    assert_eq!(
                                        error.kind(),
                                        bpfman_runtime::LinkErrorKind::Cancelled,
                                        "{error:#}"
                                    );
                                }
                            })
                            .join()
                            .expect("reader")
                    });
                }
            },
        )
        .expect("writer scope");
}

#[test]
fn startup_rejects_a_gap_in_the_current_migration_ledger() {
    let temporary = tempfile::tempdir().expect("runtime");
    let layout = RuntimeLayout::try_from(temporary.path().to_owned()).expect("layout");
    let backend = bpfman_store_sqlite::Backend;
    drop(ActiveStore::open(backend, &layout, BUDGET).expect("initialize"));
    let connection = rusqlite::Connection::open(layout.database_path()).expect("database");
    connection
        .execute("DELETE FROM goose_db_version WHERE version_id = 2", [])
        .expect("remove migration entry");
    let error = ActiveStore::open(backend, &layout, BUDGET)
        .err()
        .expect("reject ledger gap");
    assert_eq!(error.kind(), bpfman_runtime::ErrorKind::IncompatibleState);
    assert!(
        std::iter::successors(Some(&error as &dyn std::error::Error), |cause| cause
            .source())
        .any(|cause| cause.to_string().contains("migration 2")),
        "{error:?}"
    );
}

#[test]
fn startup_restores_wal_for_a_current_store() {
    let temporary = tempfile::tempdir().expect("runtime");
    let layout = RuntimeLayout::try_from(temporary.path().to_owned()).expect("layout");
    let backend = bpfman_store_sqlite::Backend;
    drop(ActiveStore::open(backend, &layout, BUDGET).expect("initialize"));
    let connection = rusqlite::Connection::open(layout.database_path()).expect("database");
    let mode: String = connection
        .query_row("PRAGMA journal_mode = DELETE", [], |row| row.get(0))
        .expect("switch journal mode");
    assert_eq!(mode, "delete");
    drop(connection);

    let runtime = RuntimeDirectory::open_existing(layout.clone())
        .expect("open runtime")
        .expect("runtime");
    runtime
        .with_writer(
            AcquireOptions {
                timeout: BUDGET,
                cancelled: None,
            },
            |_| {
                let error = std::thread::scope(|scope| {
                    scope
                        .spawn(|| ActiveStore::open(backend, &layout, Duration::from_millis(20)))
                        .join()
                        .expect("database startup")
                        .err()
                        .expect("WAL setup must wait for writer")
                });
                assert_eq!(
                    error.kind(),
                    bpfman_runtime::ErrorKind::TimedOut,
                    "{error:?}"
                );
            },
        )
        .expect("held writer lock");

    let _store = ActiveStore::open(backend, &layout, BUDGET).expect("restore WAL");
    let connection = rusqlite::Connection::open(layout.database_path()).expect("database");
    let mode: String = connection
        .query_row("PRAGMA journal_mode", [], |row| row.get(0))
        .expect("read journal mode");
    assert_eq!(mode, "wal");
}

#[test]
fn startup_retries_a_busy_sqlite_probe() {
    struct ObserveBusy(mpsc::Sender<()>);

    impl OpenStore for ObserveBusy {
        type Reader = bpfman_store_sqlite::Store;

        fn open_reader(
            &self,
            runtime: &RuntimeDirectory,
        ) -> Result<Option<Self::Reader>, bpfman_store::Error> {
            let result = bpfman_store_sqlite::Backend.open_reader(runtime);
            if result.is_err() {
                self.0.send(()).expect("notify that the probe failed");
            }
            result
        }

        fn open(
            &self,
            writer: &bpfman_fs::RuntimeWriter<'_>,
        ) -> Result<Self::Reader, bpfman_store::Error> {
            bpfman_store_sqlite::Backend.open(writer)
        }
    }

    let temporary = tempfile::tempdir().expect("runtime");
    let layout = RuntimeLayout::try_from(temporary.path().to_owned()).expect("layout");
    drop(ActiveStore::open(bpfman_store_sqlite::Backend, &layout, BUDGET).expect("initialize"));
    let connection = rusqlite::Connection::open(layout.database_path()).expect("database");
    let mode: String = connection
        .query_row("PRAGMA journal_mode = DELETE", [], |row| row.get(0))
        .expect("switch journal mode");
    assert_eq!(mode, "delete");
    connection
        .execute_batch("BEGIN EXCLUSIVE")
        .expect("hold SQLite lock");

    std::thread::scope(|scope| {
        let (notify, observed) = mpsc::channel();
        let worker = scope.spawn(|| ActiveStore::open(ObserveBusy(notify), &layout, BUDGET));
        let first_attempt = observed.recv_timeout(BUDGET * 2);
        connection
            .execute_batch("ROLLBACK")
            .expect("release SQLite lock");
        first_attempt.expect("observe the probe exhaust SQLite's busy timeout");
        worker
            .join()
            .expect("startup thread")
            .expect("retry startup");
    });
}
