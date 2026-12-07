//! Real CLI signals, synchronized by lock-wait telemetry rather than sleeps.
#![allow(clippy::expect_used)]

use bpfman_fs::{RuntimeDirectory, RuntimeLayout};
use bpfman_lock::AcquireOptions;
use std::{
    io::{BufRead, BufReader},
    process::{Child, Command, Stdio},
    sync::mpsc,
    time::{Duration, Instant},
};

struct Process(Child);

impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn signals_cancel_initialization_mutable_open_and_upgrade_waits() {
    for signal in ["INT", "TERM"] {
        for operands in [
            None,
            Some(&["program", "list", "-q"][..]),
            Some(&["program", "unload", "42"][..]),
            Some(&["program", "unload", "0", "--ignore-missing"][..]),
            Some(&["program", "unload", "42", "43", "--ignore-missing"][..]),
            Some(&["program", "delete", "42", "43", "-r"][..]),
            Some(&["program", "delete", "--all"][..]),
            Some(&["dispatcher", "delete", "xdp", "1", "7"][..]),
            Some(&["link", "delete", "42", "43", "-r"][..]),
            Some(&["link", "detach", "42"][..]),
            Some(&["link", "detach", "0", "--ignore-missing"][..]),
            Some(&["link", "detach", "42", "43", "--ignore-missing"][..]),
        ] {
            let existing = operands.is_some();
            let temp = tempfile::tempdir().expect("runtime");
            let layout = RuntimeLayout::try_from(temp.path().join("runtime")).expect("layout");
            let trace = temp.path().join("trace.json");
            if existing {
                bpfman_runtime::ActiveStore::open(
                    bpfman_store_sqlite::Backend,
                    &layout,
                    Duration::from_secs(3),
                )
                .expect("initialize");
                if operands.is_some_and(|args| args.contains(&"list")) {
                    let database = rusqlite::Connection::open_with_flags(
                        layout.database_path(),
                        rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE,
                    )
                    .expect("open existing database");
                    database
                        .execute("DELETE FROM goose_db_version WHERE version_id = 3", [])
                        .expect("mark older schema");
                }
            }

            let runtime = RuntimeDirectory::open_or_create(layout.clone()).expect("runtime");

            runtime
                .with_writer(
                    AcquireOptions {
                        timeout: Duration::from_secs(3),
                        cancelled: None,
                    },
                    |_| {
                        let mut command = Command::new(env!("CARGO_BIN_EXE_bpfman"));
                        command.env(
                            "BPFMAN_CONFIG",
                            concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/cli.toml"),
                        );
                        command
                            .arg("--runtime-dir")
                            .arg(layout.root())
                            .arg("--trace-file")
                            .arg(&trace)
                            .args(["--lock-timeout", "0"])
                            .env("RUST_LOG", "bpfman_lock=trace,bpfman_runtime=debug")
                            .stdout(Stdio::piped())
                            .stderr(Stdio::piped());
                        if let Some(operands) = operands {
                            command.args(operands);
                            if operands.contains(&"0") {
                                command.arg("--lock-timeout=-1s");
                            }
                        } else {
                            command.args(["program", "unload", "42"]);
                        }
                        let mut process = Process(command.spawn().expect("CLI"));
                        let stderr = process.0.stderr.take().expect("stderr");
                        let (send, receive) = mpsc::channel();
                        let reader = std::thread::spawn(move || {
                            let mut output = String::new();
                            for line in BufReader::new(stderr).lines() {
                                let line = line.expect("stderr line");
                                if line.contains("\"name\":\"lock.wait\"")
                                    && line.contains("\"message\":\"new\"")
                                {
                                    let _ = send.send(());
                                }
                                output.push_str(&line);
                                output.push('\n');
                            }
                            output
                        });
                        receive
                            .recv_timeout(Duration::from_secs(5))
                            .expect("CLI waiting for lock with handlers installed");

                        assert!(
                            Command::new("kill")
                                .arg(format!("-{signal}"))
                                .arg(process.0.id().to_string())
                                .status()
                                .expect("signal")
                                .success()
                        );
                        let deadline = Instant::now() + Duration::from_secs(3);
                        let status = loop {
                            if let Some(status) = process.0.try_wait().expect("wait") {
                                break status;
                            }
                            assert!(
                                Instant::now() < deadline,
                                "cancellation did not stop lock wait"
                            );
                            std::thread::sleep(Duration::from_millis(5));
                        };
                        let stderr = reader.join().expect("reader");

                        assert_eq!(
                            status.code(),
                            Some(if signal == "INT" { 130 } else { 143 }),
                            "{stderr}"
                        );
                        assert!(stderr.contains("cancelled"), "{stderr}");
                        let events: serde_json::Value =
                            serde_json::from_slice(&std::fs::read(&trace).expect("trace"))
                                .expect("flushed trace");
                        assert!(
                            !events
                                .as_array()
                                .expect("events")
                                .iter()
                                .any(|event| event["name"] == "lock.held")
                        );
                    },
                )
                .expect("writer");

            assert_eq!(
                layout.database_path().exists(),
                existing,
                "cancelled startup must not create a store"
            );
        }
    }
}
