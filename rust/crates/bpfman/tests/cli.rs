//! Process-level checks for the initial CLI surface; no privileged setup.

use std::process::{Command, Output};

fn run(args: &[&str]) -> std::io::Result<Output> {
    Command::new(env!("CARGO_BIN_EXE_bpfman"))
        .env(
            "BPFMAN_CONFIG",
            concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/cli.toml"),
        )
        .env_remove("BPFMAN_RUNTIME_DIR")
        .env_remove("BPFMAN_LOCK_TIMEOUT")
        .env_remove("BPFMAN_STORE")
        .env(
            "BPFMAN_CONFIG",
            concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/cli.toml"),
        )
        .args(args)
        .output()
}

#[test]
fn invalid_flags_are_rejected_before_opening_the_database() -> Result<(), Box<dyn std::error::Error>>
{
    for args in [
        vec!["--runtime-dir", "relative", "program", "list"],
        vec!["program", "list", "--type", "bogus"],
        vec!["program", "list", "--output", "yaml"],
        vec!["program", "list", "--attached", "--unattached"],
        vec!["--store", "unknown", "program", "list"],
        vec!["--store", "sqlite", "program", "list"],
        vec!["--store", "json", "program", "list"],
    ] {
        let output = run(&args)?;

        assert_eq!(output.status.code(), Some(2));
        assert!(!String::from_utf8(output.stderr)?.contains("SQLite"));
    }

    Ok(())
}

#[test]
fn absent_runtime_reads_ignore_the_retired_store_environment()
-> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    std::fs::write(directory.path().join("config.toml"), "")?;
    let command = || {
        let mut command = Command::new(env!("CARGO_BIN_EXE_bpfman"));
        command.env(
            "BPFMAN_CONFIG",
            concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/cli.toml"),
        );

        command
            .arg("--runtime-dir")
            .arg(directory.path())
            .arg("--config")
            .arg(directory.path().join("config.toml"))
            .args(["program", "list", "-o", "json"])
            .env("BPFMAN_STORE", "json");

        command
    };

    let initial = command().output()?;

    assert!(
        initial.status.success(),
        "{}",
        String::from_utf8_lossy(&initial.stderr)
    );

    let programs: serde_json::Value = serde_json::from_slice(&initial.stdout)?;
    assert_eq!(programs["programs"], serde_json::json!([]));

    assert!(!directory.path().join("db").exists());
    assert!(!directory.path().join(".lock").exists());

    let reopened = command().output()?;

    assert!(reopened.status.success());
    assert_eq!(reopened.stdout, initial.stdout);

    Ok(())
}

#[test]
fn incompatible_store_is_refused_without_replacement() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    std::fs::create_dir(directory.path().join("db"))?;
    let database = directory.path().join("db/store.db");
    let original = br#"{"version":16,"identity":"0123456789abcdef0123456789abcdef","next_generation":1,"programs":[],"map_sets":[],"links":[]}"#;
    std::fs::write(&database, original)?;

    let refused = Command::new(env!("CARGO_BIN_EXE_bpfman"))
        .env(
            "BPFMAN_CONFIG",
            concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/cli.toml"),
        )
        .arg("--runtime-dir")
        .arg(directory.path())
        .args(["program", "list", "-o", "json"])
        .output()?;

    assert_eq!(refused.status.code(), Some(1));
    assert!(refused.stdout.is_empty());
    assert_eq!(std::fs::read(database)?, original);

    Ok(())
}

#[test]
fn help_describes_the_command_line_tools() -> Result<(), Box<dyn std::error::Error>> {
    let output = run(&["--help"])?;

    assert!(output.status.success());

    let stdout = String::from_utf8(output.stdout)?;

    assert!(stdout.contains("Usage: bpfman"));
    assert!(stdout.contains("BPF program manager"));
    assert!(stdout.contains("--lock-timeout"));
    assert!(stdout.contains("--version"));
    assert!(!stdout.contains("--store"));
    assert!(output.stderr.is_empty());

    Ok(())
}

#[test]
fn invalid_timeout_does_not_touch_runtime() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let runtime = directory.path().join("absent");

    for value in ["-bogus", "potato"] {
        let output = Command::new(env!("CARGO_BIN_EXE_bpfman"))
            .env(
                "BPFMAN_CONFIG",
                concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/cli.toml"),
            )
            .env("BPFMAN_RUNTIME_DIR", &runtime)
            .args(["program", "list", &format!("--lock-timeout={value}")])
            .output()?;

        assert_eq!(output.status.code(), Some(2));
        assert!(!runtime.exists());
    }

    Ok(())
}

#[test]
fn conflicting_attachment_filters_do_not_create_runtime() -> Result<(), Box<dyn std::error::Error>>
{
    let directory = tempfile::tempdir()?;
    let runtime = directory.path().join("absent");
    let output = Command::new(env!("CARGO_BIN_EXE_bpfman"))
        .env(
            "BPFMAN_CONFIG",
            concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/cli.toml"),
        )
        .arg("--runtime-dir")
        .arg(&runtime)
        .args(["program", "list", "--attached", "--unattached"])
        .output()?;

    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(!runtime.exists());
    Ok(())
}

#[test]
fn malformed_metadata_selectors_do_not_create_runtime() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let runtime = directory.path().join("absent");
    for (flag, value) in [
        ("-m", "owner"),
        ("--metadata-selector", "=value"),
        ("-m", "  =value"),
        ("-l", "app in (demo"),
        ("--selector", "app=bad/value"),
        ("-l", "app,,debug"),
        ("-l", "app>9223372036854775808"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_bpfman"))
            .env(
                "BPFMAN_CONFIG",
                concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/cli.toml"),
            )
            .arg("--runtime-dir")
            .arg(&runtime)
            .args(["program", "list", flag, value])
            .output()?;
        assert_eq!(output.status.code(), Some(2), "{flag} {value}");
        assert!(output.stdout.is_empty());
        assert!(!runtime.exists());
    }
    Ok(())
}

#[test]
fn invalid_runtime_roots_fail_at_the_input_boundary() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;

    for root in ["", "relative-runtime", "/", "/tmp/.."] {
        for via_environment in [true, false] {
            let mut command = Command::new(env!("CARGO_BIN_EXE_bpfman"));
            command.env(
                "BPFMAN_CONFIG",
                concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/cli.toml"),
            );
            command
                .current_dir(directory.path())
                .env_remove("BPFMAN_RUNTIME_DIR")
                .env_remove("BPFMAN_LOCK_TIMEOUT")
                .args(["program", "list"]);

            if via_environment {
                command.env("BPFMAN_RUNTIME_DIR", root);
            } else {
                command.args(["--runtime-dir", root]);
            }

            let output = command.output()?;

            assert_eq!(output.status.code(), Some(2));
            assert!(output.stdout.is_empty());
            assert!(!String::from_utf8(output.stderr)?.contains("SQLite"));
            assert_eq!(std::fs::read_dir(directory.path())?.count(), 0);
        }
    }

    Ok(())
}

#[test]
fn version_identifies_the_new_workspace_build() -> Result<(), Box<dyn std::error::Error>> {
    let output = run(&["--version"])?;

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout)?,
        concat!("bpfman ", env!("CARGO_PKG_VERSION"), "\n")
    );
    assert!(output.stderr.is_empty());

    Ok(())
}

#[test]
fn absent_and_unimplemented_commands_do_not_report_success()
-> Result<(), Box<dyn std::error::Error>> {
    for args in [&[][..], &["program", "load"][..], &["--unknown"][..]] {
        let output = run(args)?;

        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
    }

    Ok(())
}

#[test]
fn get_rejects_bad_ids_before_runtime_creation() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let runtime = directory.path().join("absent");

    for id in ["0", "-1", "4294967296", "abc"] {
        let output = Command::new(env!("CARGO_BIN_EXE_bpfman"))
            .env(
                "BPFMAN_CONFIG",
                concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/cli.toml"),
            )
            .env("BPFMAN_RUNTIME_DIR", &runtime)
            .args(["program", "get", id, "-o", "json"])
            .output()?;

        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert!(!runtime.exists());
    }

    Ok(())
}

#[test]
fn invalid_link_requests_fail_before_runtime_creation() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let runtime = directory.path().join("absent");

    for args in [
        vec!["get", "0"],
        vec!["detach", "18446744073709551616"],
        vec!["attach", "kprobe", "42", "../bad"],
        vec!["attach", "kprobe", "0", "function"],
        vec!["attach", "kprobe", "42", "function", "--offset", "-1"],
        vec![
            "attach",
            "kprobe",
            "42",
            "function",
            "--offset",
            "18446744073709551615",
        ],
        vec!["attach", "tracepoint", "0", "syscalls/sys_enter_kill"],
        vec!["attach", "tracepoint", "42", "../event"],
        vec!["attach", "tracepoint", "42", "a/b/c"],
        vec!["attach", "tracepoint", "42", "a/b", "-m", "=value"],
        vec!["attach", "xdp", "42", "lo"],
        vec!["--kind", "bogus"],
        vec!["--output", "yaml"],
        vec!["-m", "owner"],
        vec!["--quiet", "get", "42"],
        vec!["list", "--all"],
        vec!["list", "--program-id", "4294967296"],
        vec!["list", "--kind", "tracing"],
        vec!["list", "--kind", "tracepoint,"],
        vec!["list", "--program-type", "bogus"],
        vec!["list", "-m", "owner"],
        vec!["list", "--metadata-selector", "  =value"],
        vec!["list", "--selector", "owner=acme"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_bpfman"))
            .env(
                "BPFMAN_CONFIG",
                concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/cli.toml"),
            )
            .env("BPFMAN_RUNTIME_DIR", &runtime)
            .arg("link")
            .args(args)
            .output()?;
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert!(!runtime.exists());
    }

    Ok(())
}

#[test]
fn invalid_xdp_config_fails_before_runtime_creation() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let runtime = directory.path().join("absent");
    let config = directory.path().join("bpfman.toml");

    for (contents, diagnostic) in [
        (None, "read bpfman config"),
        (Some("[interfaces"), "parse bpfman config"),
        (
            Some("[interfaces.lo]\nxdp_mode = \"bogus\"\n"),
            "invalid xdp_mode",
        ),
    ] {
        if let Some(contents) = contents {
            std::fs::write(&config, contents)?;
        }
        let output = Command::new(env!("CARGO_BIN_EXE_bpfman"))
            .env(
                "BPFMAN_CONFIG",
                concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/cli.toml"),
            )
            .env("BPFMAN_RUNTIME_DIR", &runtime)
            .env_remove("BPFMAN_STORE")
            .env_remove("BPFMAN_LOCK_TIMEOUT")
            .arg("--config")
            .arg(&config)
            .args(["link", "attach", "xdp", "42", "lo", "--priority", "50"])
            .output()?;

        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8(output.stderr)?.contains(diagnostic));
        assert!(!runtime.exists());
    }

    Ok(())
}

#[test]
fn host_probe_admission_precedes_runtime_creation() -> Result<(), Box<dyn std::error::Error>> {
    let temp = tempfile::tempdir()?;
    let runtime = temp.path().join("absent");
    for args in [
        vec!["link", "attach", "uprobe", "42", ".", "--fn-name", "malloc"],
        vec!["link", "attach", "uprobe", "42", "/bin/target"],
        vec![
            "link",
            "attach",
            "uprobe",
            "0",
            "/bin/target",
            "--fn-name",
            "entry",
        ],
        vec![
            "link",
            "attach",
            "uprobe",
            "42",
            "/bin/target",
            "--fn-name",
            "bad:symbol",
        ],
        vec![
            "link",
            "attach",
            "uprobe",
            "42",
            "/bin/target",
            "--offset",
            "0",
        ],
        vec![
            "link",
            "attach",
            "uprobe",
            "42",
            "/bin/target",
            "--offset",
            "-1",
        ],
        vec![
            "link",
            "attach",
            "uprobe",
            "42",
            "/bin/target",
            "--offset",
            "18446744073709551615",
        ],
        vec![
            "link",
            "attach",
            "uprobe",
            "42",
            "/bin/target",
            "--fn-name",
            "entry",
            "--pid",
            "-1",
        ],
        vec![
            "link",
            "attach",
            "uprobe",
            "42",
            "/bin/target",
            "--fn-name",
            "entry",
            "--pid",
            "2147483648",
        ],
        vec![
            "link",
            "attach",
            "uprobe",
            "42",
            "/bin/target",
            "--fn-name",
            "entry",
            "--container-pid",
            "2147483648",
        ],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_bpfman"))
            .env(
                "BPFMAN_CONFIG",
                concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/cli.toml"),
            )
            .env("BPFMAN_RUNTIME_DIR", &runtime)
            .args(&args)
            .output()?;
        assert_eq!(
            output.status.code(),
            Some(2),
            "{args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(!runtime.exists());
    }
    // Noncanonical zero spellings bypass Clap's literal conditional but must
    // still fail domain preparation before any store/runtime effects.
    let output = Command::new(env!("CARGO_BIN_EXE_bpfman"))
        .env(
            "BPFMAN_CONFIG",
            concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/cli.toml"),
        )
        .env("BPFMAN_RUNTIME_DIR", &runtime)
        .args([
            "link",
            "attach",
            "uprobe",
            "42",
            "/bin/target",
            "--offset",
            "00",
        ])
        .output()?;
    assert_eq!(output.status.code(), Some(1));
    assert!(!runtime.exists());

    Ok(())
}

#[test]
fn invalid_dispatcher_requests_fail_before_runtime_creation()
-> Result<(), Box<dyn std::error::Error>> {
    let parent = tempfile::tempdir()?;
    let runtime = parent.path().join("absent-runtime");
    for args in [
        vec!["--type", "bogus"],
        vec!["list", "--nsid", "-1"],
        vec!["list", "--ifindex", "4294967296"],
        vec!["list", "--output", "yaml"],
        vec!["get", "xdp", "0", "9"],
        vec!["get", "tc-egress", "123", "0"],
        vec!["get", "tc-ingress", "123", "9", "--output", "yaml"],
        vec!["get", "bogus", "123", "9"],
        vec!["--type", "xdp", "get", "xdp", "123", "9"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_bpfman"))
            .env(
                "BPFMAN_CONFIG",
                concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/cli.toml"),
            )
            .arg("--runtime-dir")
            .arg(&runtime)
            .arg("dispatcher")
            .args(&args)
            .output()?;
        assert_eq!(
            output.status.code(),
            Some(2),
            "{args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(output.stdout.is_empty());
        assert!(!runtime.exists());
    }
    Ok(())
}

#[test]
fn empty_dispatcher_listing_reopens_in_both_formats() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    for args in [
        vec![],
        vec!["list"],
        vec!["--type", "xdp"],
        vec!["list", "--type", "tc-egress", "-o", "text"],
        vec!["-o", "json"],
        vec!["list", "-o", "json"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_bpfman"))
            .env(
                "BPFMAN_CONFIG",
                concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/cli.toml"),
            )
            .arg("--runtime-dir")
            .arg(directory.path())
            .arg("dispatcher")
            .args(&args)
            .output()?;
        assert!(
            output.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(output.stderr.is_empty());
        if args.contains(&"json") {
            assert_eq!(
                serde_json::from_slice::<serde_json::Value>(&output.stdout)?,
                serde_json::json!({"dispatchers": []})
            );
        } else {
            assert!(output.stdout.is_empty());
        }
    }
    assert!(!directory.path().join("fs").exists());
    Ok(())
}

#[test]
fn default_link_listing_reopens_without_the_writer_lock() -> Result<(), Box<dyn std::error::Error>>
{
    let directory = tempfile::tempdir()?;
    let layout = bpfman_fs::RuntimeLayout::try_from(directory.path().to_owned())?;
    bpfman_runtime::ActiveStore::open(
        bpfman_store_sqlite::Backend,
        &layout,
        std::time::Duration::from_secs(1),
    )?;
    let initial = Command::new(env!("CARGO_BIN_EXE_bpfman"))
        .env(
            "BPFMAN_CONFIG",
            concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/cli.toml"),
        )
        .arg("--runtime-dir")
        .arg(directory.path())
        .args(["link", "-o", "json"])
        .output()?;
    assert!(
        initial.status.success(),
        "{}",
        String::from_utf8_lossy(&initial.stderr)
    );
    bpfman_lock::with_write_lock(
        &directory.path().join(".lock"),
        bpfman_lock::AcquireOptions {
            timeout: std::time::Duration::from_secs(1),
            cancelled: None,
        },
        |_| -> Result<(), Box<dyn std::error::Error>> {
            for args in [
                vec![],
                vec!["list"],
                vec!["--kind", "tracepoint"],
                vec!["--application", "absent"],
                vec!["-o", "json"],
                vec!["list", "-o", "json"],
                vec!["--quiet", "-o", "json"],
            ] {
                let output = Command::new(env!("CARGO_BIN_EXE_bpfman"))
                    .env(
                        "BPFMAN_CONFIG",
                        concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/cli.toml"),
                    )
                    .arg("--runtime-dir")
                    .arg(directory.path())
                    .arg("--lock-timeout=1ms")
                    .arg("link")
                    .args(&args)
                    .output()?;
                assert!(
                    output.status.success(),
                    "{args:?}: {}",
                    String::from_utf8_lossy(&output.stderr)
                );
                assert!(output.stderr.is_empty());
                if args.contains(&"json") && !args.contains(&"--quiet") {
                    assert_eq!(
                        serde_json::from_slice::<serde_json::Value>(&output.stdout)?,
                        serde_json::json!({"links": []})
                    );
                } else {
                    assert!(output.stdout.is_empty());
                }
            }
            Ok(())
        },
    )??;
    assert!(!directory.path().join("fs").exists());
    Ok(())
}

#[test]
fn default_program_listing_reopens_without_the_writer_lock()
-> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let layout = bpfman_fs::RuntimeLayout::try_from(directory.path().to_owned())?;
    bpfman_runtime::ActiveStore::open(
        bpfman_store_sqlite::Backend,
        &layout,
        std::time::Duration::from_secs(1),
    )?;
    let initial = Command::new(env!("CARGO_BIN_EXE_bpfman"))
        .env(
            "BPFMAN_CONFIG",
            concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/cli.toml"),
        )
        .arg("--runtime-dir")
        .arg(directory.path())
        .args(["program", "-o", "json"])
        .output()?;
    assert!(
        initial.status.success(),
        "{}",
        String::from_utf8_lossy(&initial.stderr)
    );
    bpfman_lock::with_write_lock(
        &directory.path().join(".lock"),
        bpfman_lock::AcquireOptions {
            timeout: std::time::Duration::from_secs(1),
            cancelled: None,
        },
        |_| -> Result<(), Box<dyn std::error::Error>> {
            for args in [
                vec![],
                vec!["list"],
                vec!["--type", "XDP,TC"],
                vec![
                    "-p",
                    "tracepoint",
                    "--application",
                    "absent",
                    "-m",
                    "owner=acme",
                    "-l",
                    "owner in (acme)",
                ],
                vec!["-o", "json"],
                vec!["list", "-o", "json"],
                vec!["--quiet", "-o", "json"],
            ] {
                let output = Command::new(env!("CARGO_BIN_EXE_bpfman"))
                    .env(
                        "BPFMAN_CONFIG",
                        concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/cli.toml"),
                    )
                    .arg("--runtime-dir")
                    .arg(directory.path())
                    .arg("--lock-timeout=1ms")
                    .arg("program")
                    .args(&args)
                    .output()?;
                assert!(
                    output.status.success(),
                    "{args:?}: {}",
                    String::from_utf8_lossy(&output.stderr)
                );
                assert!(output.stderr.is_empty());
                if args.contains(&"json") && !args.contains(&"--quiet") {
                    assert_eq!(
                        serde_json::from_slice::<serde_json::Value>(&output.stdout)?,
                        serde_json::json!({"programs": []})
                    );
                } else {
                    assert!(output.stdout.is_empty());
                }
            }
            Ok(())
        },
    )??;
    assert!(!directory.path().join("fs").exists());
    Ok(())
}

#[test]
fn malformed_default_program_listing_does_not_create_runtime()
-> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let runtime = directory.path().join("absent");
    for args in [
        vec!["--attached", "--unattached"],
        vec!["--type", "bogus"],
        vec!["-o", "yaml"],
        vec!["-m", "owner"],
        vec!["-l", "app in (demo"],
        vec!["--all", "get", "1"],
        vec![
            "--quiet",
            "load",
            "file",
            "missing.o",
            "--programs",
            "xdp:pass",
        ],
        vec!["bogus"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_bpfman"))
            .env(
                "BPFMAN_CONFIG",
                concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/cli.toml"),
            )
            .arg("--runtime-dir")
            .arg(&runtime)
            .arg("program")
            .args(&args)
            .output()?;
        assert_eq!(
            output.status.code(),
            Some(2),
            "{args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(output.stdout.is_empty());
        assert!(!runtime.exists());
    }
    Ok(())
}

#[test]
fn absent_store_attachment_filters_exclude_kernel_only_programs()
-> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let runtime = directory.path().join("absent");
    for filter in ["--attached", "--unattached"] {
        let output = run(&[
            "--runtime-dir",
            runtime.to_str().ok_or("runtime path")?,
            "program",
            "list",
            "--all",
            filter,
            "-o",
            "json",
        ])?;
        assert!(
            output.status.success(),
            "{filter}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&output.stdout)?,
            serde_json::json!({"programs": []})
        );
        assert!(!runtime.exists());
    }
    Ok(())
}
