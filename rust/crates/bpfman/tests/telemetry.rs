//! Process-level evidence for filtered telemetry and reader/writer lock scopes.
#![allow(clippy::expect_used)]

use bpfman_fs::{RuntimeDirectory, RuntimeLayout};
use bpfman_lock::AcquireOptions;
use serde_json::Value;
use std::{
    path::Path,
    process::{Command, Output},
    time::Duration,
};

fn run(root: &Path, trace: &Path, filter: &str, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_bpfman"))
        .env(
            "BPFMAN_CONFIG",
            concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/cli.toml"),
        )
        .env("RUST_LOG", filter)
        .env_remove("BPFMAN_RUNTIME_DIR")
        .env_remove("BPFMAN_LOCK_TIMEOUT")
        .arg("--runtime-dir")
        .arg(root)
        .arg("--trace-file")
        .arg(trace)
        .args(args)
        .output()
        .expect("CLI")
}

fn initialize(root: &Path) {
    let layout = RuntimeLayout::try_from(root.to_owned()).expect("layout");
    bpfman_runtime::ActiveStore::open(
        bpfman_store_sqlite::Backend,
        &layout,
        Duration::from_secs(1),
    )
    .expect("initialized store");
}

fn names(path: &Path) -> Vec<String> {
    let trace: Value = serde_json::from_slice(&std::fs::read(path).expect("trace file"))
        .expect("complete trace, including after a command error");
    trace
        .as_array()
        .expect("trace events")
        .iter()
        .filter_map(|event| event["name"].as_str().map(str::to_owned))
        .collect()
}

#[test]
fn timeline_distinguishes_creation_reader_and_lock_timeout() {
    let temp = tempfile::tempdir().expect("tempdir");
    let root = temp.path().join("runtime");
    let initial = temp.path().join("initial.json");
    let filter = "bpfman_runtime=debug,bpfman_store_sqlite=debug,bpfman_fs=trace,bpfman_lock=trace";
    let output = run(
        &root,
        &initial,
        filter,
        &["program", "unload", "42", "--ignore-missing"],
    );

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stdout.is_empty());
    let initial_names = names(&initial);
    for required in [
        "store.open",
        "store.create",
        "store.connection.open",
        "lock.wait",
        "lock.held",
    ] {
        assert!(
            initial_names.iter().any(|name| name == required),
            "missing {required}"
        );
    }

    let runtime =
        RuntimeDirectory::open_existing(RuntimeLayout::try_from(root.clone()).expect("layout"))
            .expect("runtime")
            .expect("existing");
    runtime
        .with_writer(
            AcquireOptions {
                timeout: Duration::from_secs(1),
                cancelled: None,
            },
            |_| {
                let read_trace = temp.path().join("reader.json");
                let output = run(
                    &root,
                    &read_trace,
                    filter,
                    &["program", "list", "-q", "--lock-timeout", "25ms"],
                );

                assert!(
                    output.status.success(),
                    "{}",
                    String::from_utf8_lossy(&output.stderr)
                );
                assert!(output.stdout.is_empty());
                let read_names = names(&read_trace);
                assert!(read_names.iter().any(|name| name == "store.read_summaries"));
                assert!(!read_names.iter().any(|name| matches!(
                    name.as_str(),
                    "lock.wait" | "lock.held" | "store.create"
                )));

                let full_trace = temp.path().join("full-reader.json");
                let output = run(
                    &root,
                    &full_trace,
                    filter,
                    &["program", "list", "-o", "json", "--lock-timeout", "25ms"],
                );

                assert!(
                    output.status.success(),
                    "{}",
                    String::from_utf8_lossy(&output.stderr)
                );
                let value: Value = serde_json::from_slice(&output.stdout).expect("list JSON");
                assert_eq!(value["programs"], serde_json::json!([]));
                assert!(!names(&full_trace).iter().any(|name| matches!(
                    name.as_str(),
                    "lock.wait" | "lock.held" | "store.create"
                )));

                let get_trace = temp.path().join("get-reader.json");
                let output = run(
                    &root,
                    &get_trace,
                    filter,
                    &["program", "get", "42", "--lock-timeout", "25ms"],
                );

                assert_eq!(output.status.code(), Some(1));
                assert!(
                    String::from_utf8_lossy(&output.stderr).contains("program 42 does not exist")
                );
                assert!(!names(&get_trace).iter().any(|name| matches!(
                    name.as_str(),
                    "lock.wait" | "lock.held" | "store.create"
                )));

                let blocked_trace = temp.path().join("blocked.json");
                let output = run(
                    &root,
                    &blocked_trace,
                    filter,
                    &["program", "unload", "42", "--lock-timeout", "25ms"],
                );

                assert_eq!(output.status.code(), Some(1));
                assert!(
                    String::from_utf8_lossy(&output.stderr).contains("timed out waiting for lock")
                );
                let blocked_names = names(&blocked_trace);
                assert!(blocked_names.iter().any(|name| name == "lock.wait"));
                assert!(!blocked_names.iter().any(|name| name == "lock.held"));
            },
        )
        .expect("writer");
}

#[test]
fn rust_log_filters_components_without_changing_command_output() {
    let temp = tempfile::tempdir().expect("tempdir");
    let root = temp.path().join("runtime");
    initialize(&root);
    let trace = temp.path().join("store-only.json");
    let output = run(
        &root,
        &trace,
        "bpfman_store_sqlite=debug",
        &["program", "list", "-o", "json"],
    );

    assert!(output.status.success());
    let value: Value = serde_json::from_slice(&output.stdout).expect("command JSON");
    assert_eq!(value["programs"], serde_json::json!([]));
    let stderr = String::from_utf8(output.stderr).expect("stderr");
    assert!(!stderr.is_empty());
    for line in stderr.lines() {
        let event: Value = serde_json::from_str(line).expect("structured stderr");
        assert!(
            event["target"]
                .as_str()
                .expect("target")
                .starts_with("bpfman_store_sqlite")
        );
    }
    assert!(!names(&trace).iter().any(|name| name == "lock.wait"));

    let silent = run(
        &root,
        &temp.path().join("off.json"),
        "off",
        &["program", "list", "-o", "json"],
    );
    assert!(silent.status.success());
    assert_eq!(silent.stdout, output.stdout);
    assert!(silent.stderr.is_empty());
}

#[test]
fn existing_trace_destination_is_never_truncated() {
    let temp = tempfile::tempdir().expect("tempdir");
    let root = temp.path().join("absent");
    let trace = temp.path().join("existing.json");
    std::fs::write(&trace, b"preserve").expect("existing file");
    let output = run(&root, &trace, "debug", &["program", "list"]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(std::fs::read(&trace).expect("existing file"), b"preserve");
    assert!(!root.exists());
}

#[test]
fn go_log_components_and_configured_json_override_rust_log() {
    let temp = tempfile::tempdir().expect("tempdir");
    let root = temp.path().join("runtime");
    initialize(&root);
    let config = temp.path().join("logging.toml");
    std::fs::write(&config, "[logging]\nformat = 'json'\n").expect("config");
    let output = run(
        &root,
        &temp.path().join("trace.json"),
        "off",
        &[
            "--config",
            config.to_str().expect("path"),
            "--log=error,store=debug",
            "program",
            "list",
            "-q",
        ],
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).expect("stderr");
    assert!(!stderr.is_empty());
    for line in stderr.lines() {
        let event: Value = serde_json::from_str(line).expect("configured JSON logging");
        assert!(
            event["target"]
                .as_str()
                .expect("target")
                .starts_with("bpfman_store_sqlite")
        );
    }
}

#[test]
fn list_reuses_the_store_handle_opened_at_startup() {
    let temp = tempfile::tempdir().expect("tempdir");
    let root = temp.path().join("runtime");

    initialize(&root);
    for stage in ["first", "reopened"] {
        let trace = temp.path().join(format!("{stage}.json"));
        let output = run(&root, &trace, "debug", &["program", "list", "-q"]);

        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(output.stdout.is_empty());
        let events: Vec<Value> = String::from_utf8(output.stderr)
            .expect("stderr")
            .lines()
            .map(|line| serde_json::from_str(line).expect("telemetry JSON"))
            .collect();
        let opens = |name: &str| {
            events
                .iter()
                .filter(|event| {
                    event["fields"]["message"] == "new" && event["span"]["name"] == name
                })
                .count()
        };

        assert_eq!(
            opens("store.open_reader"),
            1,
            "{stage}: no second open for list"
        );
        assert_eq!(opens("store.connection.open"), 1, "one read connection");
        assert!(
            events.iter().any(|event| {
                event["fields"]["message"] == "reader acquired" && event["fields"]["reused"] == true
            }),
            "the listing must reuse the startup connection"
        );
    }
}

#[test]
fn batch_mutations_hold_one_writer_scope_for_all_operands() {
    let temp = tempfile::tempdir().expect("tempdir");
    let root = temp.path().join("runtime");
    initialize(&root);

    for (family, verb, ignore) in [
        ("program", "unload", false),
        ("program", "unload", true),
        ("link", "detach", false),
        ("link", "detach", true),
        ("program", "delete", false),
        ("link", "delete", false),
        ("dispatcher", "delete", false),
    ] {
        let trace = temp
            .path()
            .join(format!("batch-{family}-{verb}-{ignore}.json"));
        let mut args = vec![family, verb, "43", "42", "43"];
        if family == "dispatcher" {
            args = vec![family, verb, "xdp", "1", "7"];
        }
        if ignore {
            args.push("--ignore-missing");
        }
        let output = run(&root, &trace, "trace", &args);
        assert_eq!(output.status.success(), ignore);
        assert!(output.stdout.is_empty());
        let events: Vec<Value> = String::from_utf8(output.stderr)
            .expect("stderr")
            .lines()
            .filter_map(|line| serde_json::from_str(line).ok())
            .collect();
        let opens = |name: &str| {
            events
                .iter()
                .filter(|event| {
                    event["fields"]["message"] == "new" && event["span"]["name"] == name
                })
                .count()
        };
        assert_eq!(opens("lock.wait"), 1, "one lock acquisition for the batch");
        assert_eq!(opens("lock.held"), 1, "one writer scope for the batch");
        assert_eq!(opens("store.open_reader"), 1, "open the current store once");
        assert_eq!(
            opens("store.open_or_create"),
            0,
            "startup requires no writer"
        );
        assert!(!names(&trace).iter().any(|name| name == "store.create"));
    }
}
