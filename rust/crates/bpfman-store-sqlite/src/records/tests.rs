//! Decode actual SQL projections using a connection-local Go schema.

use super::*;
use crate::{ErrorKind, test_support};

type Result = std::result::Result<(), Box<dyn std::error::Error>>;

#[test]
fn timestamps_match_go_rfc3339nano_without_losing_precision() -> Result {
    for (input, expected) in [
        ("2026-07-07T12:00:00.000000000Z", "2026-07-07T12:00:00Z"),
        (
            "2026-07-07T12:00:00.000000001Z",
            "2026-07-07T12:00:00.000000001Z",
        ),
        (
            "2026-07-07T12:00:00.120000000+01:00",
            "2026-07-07T12:00:00.12+01:00",
        ),
        ("2026-07-07T12:00:00+00:00", "2026-07-07T12:00:00Z"),
    ] {
        assert_eq!(timestamp(input.into(), 7)?, expected);
    }

    Ok(())
}

#[test]
fn malformed_full_records_fail_instead_of_being_omitted() -> Result {
    for update in [
        "UPDATE managed_programs SET created_at='broken' WHERE program_id=7",
        "UPDATE managed_programs SET updated_at='broken' WHERE program_id=7",
        "UPDATE managed_programs SET global_data='{\"x\":\"not base64!\"}' WHERE program_id=7",
        "UPDATE managed_programs SET global_data='[]' WHERE program_id=7",
        "UPDATE managed_programs SET image_source='{\"url\":\"image\",\"pull_policy\":\"Sometimes\"}' WHERE program_id=7",
        "UPDATE managed_programs SET program_type='fentry', attach_func=NULL WHERE program_id=7",
        "UPDATE managed_programs SET program_id=0 WHERE program_id=7",
    ] {
        let mut connection = test_support::database()?;
        test_support::seed(&connection)?;
        connection.execute(update, [])?;

        assert_eq!(
            Error::from(read(&mut connection).expect_err(update)).kind(),
            ErrorKind::InvalidData
        );
    }

    let mut connection = test_support::database()?;
    test_support::seed(&connection)?;
    connection.execute_batch("PRAGMA foreign_keys=OFF; DELETE FROM map_sets;")?;

    assert!(read(&mut connection).is_err());

    Ok(())
}

#[test]
fn attachment_candidates_share_the_program_snapshot_during_a_commit() -> Result {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("store.db");
    let mut writer = rusqlite::Connection::open(&path)?;
    test_support::initialize(&mut writer)?;
    crate::queries::enable_wal(&writer)?;
    test_support::seed(&writer)?;
    writer.execute_batch(
        "DELETE FROM links;
         UPDATE managed_programs SET metadata_json = '{\"bpfman.io/application\":\"demo\"}'
         WHERE program_id = 7;
         INSERT INTO links (id, kind, kernel_prog_id, kernel_link_id, pin_path, created_at)
         VALUES (2, 'tracepoint', 7, 100, '/pins/2', '2026-07-07T12:00:00Z'),
                (10, 'tracepoint', 7, NULL, '/pins/10', '2026-07-07T12:00:00Z');
         INSERT INTO link_tracepoint_details (id, tp_group, tp_name)
         VALUES (2, 'sched', 'sched_switch'), (10, 'sched', 'sched_wakeup');",
    )?;
    let store = Store::inspect(&path)?.expect("existing store");

    let snapshot = read_attachment_snapshot(&store, &mut |program| {
        if program.id.get() != 7 {
            return false;
        }
        // Commit after reading the program rows and before reading any link rows.
        let tx = writer.transaction().expect("begin concurrent write");
        tx.execute("DELETE FROM links WHERE id = 2", [])
            .expect("remove attached link");
        tx.execute(
            "UPDATE managed_programs SET metadata_json = '{}' WHERE program_id = 7",
            [],
        )
        .expect("change program metadata");
        tx.commit().expect("commit concurrent write");
        true
    })?;

    assert_eq!(snapshot.programs.len(), 1);
    let program = &snapshot.programs[0];
    assert_eq!(program.id.get(), 7);
    assert_eq!(program.metadata["bpfman.io/application"], "demo");
    assert_eq!(
        program.links.iter().map(|id| id.get()).collect::<Vec<_>>(),
        [2, 10]
    );
    assert_eq!(snapshot.candidates.len(), 1);
    let candidate = &snapshot.candidates[0];
    assert_eq!(candidate.program_id(), program.id);
    assert_eq!(candidate.kernel_link_id().get(), 100);

    let fresh = read_attachment_snapshot(&store, &mut |program| program.id.get() == 7)?;
    assert!(fresh.programs[0].metadata.is_empty());
    assert_eq!(
        fresh.programs[0].links,
        [NonZeroU64::new(10).expect("nonzero link ID")]
    );
    assert!(fresh.candidates.is_empty());
    Ok(())
}

#[test]
fn attachment_snapshot_rejects_a_mismatched_lsm_hook() -> Result {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("store.db");
    let mut writer = rusqlite::Connection::open(&path)?;
    test_support::initialize(&mut writer)?;
    test_support::seed(&writer)?;
    writer.execute_batch(
        "DELETE FROM links;
         UPDATE managed_programs SET program_type = 'lsm', attach_func = 'file_open'
         WHERE program_id = 7;
         INSERT INTO links (id, kind, kernel_prog_id, kernel_link_id, pin_path, created_at)
         VALUES (12, 'lsm', 7, 100, '/pins/12', '2026-07-07T12:00:00Z');
         INSERT INTO link_lsm_details (id, hook_name) VALUES (12, 'file_permission');",
    )?;
    let store = Store::open(&path)?;

    let result = read_attachment_snapshot(&store, &mut |program| program.id.get() == 7);
    assert!(
        matches!(
            result,
            Err(ref error) if error.kind() == ErrorKind::InvalidData
        ),
        "a mismatched LSM hook must fail validation"
    );
    writer.execute(
        "UPDATE link_lsm_details SET hook_name = 'file_open' WHERE id = 12",
        [],
    )?;
    let snapshot = read_attachment_snapshot(&store, &mut |program| program.id.get() == 7)?;
    assert_eq!(snapshot.candidates.len(), 1);
    assert_eq!(snapshot.candidates[0].kernel_link_id().get(), 100);
    Ok(())
}

#[test]
fn empty_full_record_read_requires_the_links_table() -> Result {
    let mut connection = test_support::database()?;
    assert!(read(&mut connection)?.is_empty());

    connection.execute("DROP TABLE links", [])?;
    let error = read(&mut connection).expect_err("missing links table");
    let source = std::error::Error::source(&error).expect("SQLite cause");
    assert!(
        source.to_string().contains("no such table: links"),
        "{source}"
    );
    Ok(())
}
