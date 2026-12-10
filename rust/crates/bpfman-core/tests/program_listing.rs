//! Go's managed and kernel-only listing/filter contracts over complete observations.
#![allow(clippy::expect_used)]

#[path = "../../../tests/observation.rs"]
mod sample;

use bpfman_core::{ProgramFilter, list_program_entries};
use bpfman_model::{ProgramListEntry, ProgramSpec, ProgramType};
use std::num::NonZeroU32;

#[test]
fn managed_identity_precedes_filtering_and_missing_kernel_records_survive() {
    let mut record = sample::record();
    record.spec = ProgramSpec::Tcx("classifier".try_into().expect("symbol"));
    record
        .metadata
        .insert("bpfman.io/application".into(), "app".into());
    let mut observed = sample::kernel();
    observed.kind = "schedcls".into();
    let mut stray = observed.clone();
    stray.id = NonZeroU32::new(1).expect("id");
    let mut missing = record.clone();
    missing.id = NonZeroU32::new(100).expect("id");
    let rows = list_program_entries(
        vec![missing.clone(), record.clone()],
        vec![observed.clone(), stray.clone()],
        &Default::default(),
    );

    assert_eq!(
        rows.iter().map(|p| p.id().get()).collect::<Vec<_>>(),
        [1, 42, 100]
    );
    assert_eq!(rows[0], ProgramListEntry::KernelOnly(stray.clone()));
    assert!(
        matches!(&rows[2], ProgramListEntry::Managed(p) if p.kernel.is_none() && p.record == missing)
    );

    let selected = list_program_entries(
        vec![record.clone()],
        vec![observed.clone(), stray.clone()],
        &ProgramFilter {
            types: vec![ProgramType::Tc],
            application: None,
            ..Default::default()
        },
    );
    assert_eq!(selected, [ProgramListEntry::KernelOnly(stray.clone())]);

    for application in [
        Some("app".into()),
        Some("other".into()),
        Some(String::new()),
    ] {
        let rows = list_program_entries(
            vec![record.clone()],
            vec![stray.clone(), observed.clone()],
            &ProgramFilter {
                types: Vec::new(),
                application: application.clone(),
                ..Default::default()
            },
        );
        match application.as_deref() {
            Some("app") => assert!(matches!(rows.as_slice(), [ProgramListEntry::Managed(_)])),
            Some("other") => assert!(rows.is_empty()),
            _ => assert_eq!(rows.len(), 2),
        }
    }
}

#[test]
fn fine_types_project_to_kernel_taxonomy_and_unknown_types_remain_visible() {
    for kind in ProgramType::ALL {
        let expected = match kind {
            ProgramType::Tc | ProgramType::Tcx => "schedcls",
            ProgramType::Kprobe
            | ProgramType::Kretprobe
            | ProgramType::Uprobe
            | ProgramType::Uretprobe => "kprobe",
            ProgramType::Fentry | ProgramType::Fexit => "tracing",
            _ => kind.as_str(),
        };
        let mut kernel = sample::kernel();
        kernel.kind = expected.into();
        let mut unknown = kernel.clone();
        unknown.id = NonZeroU32::new(99).expect("id");
        unknown.kind = "programtype(99)".into();
        let filter = ProgramFilter {
            types: vec![kind],
            application: None,
            ..Default::default()
        };
        assert_eq!(
            list_program_entries(Vec::new(), vec![unknown.clone(), kernel.clone()], &filter),
            [ProgramListEntry::KernelOnly(kernel)]
        );
        assert_eq!(
            list_program_entries(Vec::new(), vec![unknown], &Default::default()).len(),
            1
        );
    }
}

#[test]
fn metadata_selection_is_identical_for_summaries_records_and_inventory() {
    use bpfman_core::{list_programs, select_records};
    use bpfman_model::StoredProgramSummary;
    use std::collections::BTreeMap;

    let mut record = sample::record();
    record.metadata = BTreeMap::from([
        ("bpfman.io/application".into(), "demo".into()),
        ("owner".into(), "acme".into()),
        ("arbitrary key".into(), "value=with spaces".into()),
        ("empty".into(), String::new()),
    ]);
    let summary = StoredProgramSummary::new(
        record.id,
        record.spec.name().as_str().into(),
        record.spec.kind(),
        record.metadata.clone(),
        Vec::new(),
    );
    let mut stray = sample::kernel();
    stray.id = NonZeroU32::new(43).expect("unmanaged id");
    let pairs = |key: &str, value: &str| BTreeMap::from([(key.into(), value.into())]);
    for (metadata, application, raw, expected) in [
        (pairs("owner", "acme"), None, "owner in (acme,other)", true),
        (pairs("owner", "other"), None, "owner=acme", false),
        (pairs("arbitrary key", "value=with spaces"), None, "", true),
        (pairs("empty", ""), None, "empty=", true),
        (pairs("absent", ""), None, "!absent", false),
        (BTreeMap::new(), None, "!absent", true),
        (BTreeMap::new(), None, "owner!=acme", false),
        (
            pairs("bpfman.io/application", "other"),
            Some("demo"),
            "",
            true,
        ),
        (
            pairs("bpfman.io/application", "other"),
            Some("demo"),
            "bpfman.io/application=other",
            false,
        ),
        (pairs("bpfman.io/application", "other"), Some(""), "", false),
    ] {
        let filter = ProgramFilter {
            metadata,
            application: application.map(Into::into),
            selector: raw.parse().expect("selector"),
            ..Default::default()
        };
        assert_eq!(
            list_programs(vec![summary.clone()], &filter).len(),
            usize::from(expected)
        );
        assert_eq!(
            select_records(vec![record.clone()], &filter).len(),
            usize::from(expected)
        );
        let rows = list_program_entries(vec![record.clone()], vec![stray.clone()], &filter);
        assert_eq!(rows.len(), usize::from(expected));
        assert!(
            rows.iter()
                .all(|row| matches!(row, ProgramListEntry::Managed(_)))
        );
    }

    // An empty selector remains unrestricted, but negative/existence requirements
    // never match unmanaged programs, even if they would match an empty map.
    for raw in [
        "",
        "  ",
        "!missing",
        "missing!=value",
        "missing notin (value)",
    ] {
        let filter = ProgramFilter {
            selector: raw.parse().expect("selector"),
            ..Default::default()
        };
        assert_eq!(
            list_program_entries(Vec::new(), vec![stray.clone()], &filter).len(),
            usize::from(raw.trim().is_empty())
        );
    }
}

#[test]
fn attachment_filters_require_confirmed_ownership_or_absence() {
    use bpfman_core::{AttachmentFilter, AttachmentState};

    let program = sample::record().id;
    let foreign = NonZeroU32::new(program.get() + 1).expect("foreign program");
    let missing = Ok(None);
    let reused = Ok(Some(foreign));
    let live = Ok(Some(program));
    let denied = Err("denied");

    for (evidence, expected) in [
        (vec![], AttachmentState::Absent),
        (vec![missing, reused], AttachmentState::Absent),
        (
            vec![denied, missing, reused],
            AttachmentState::Unknown("denied"),
        ),
        (
            vec![missing, reused, denied],
            AttachmentState::Unknown("denied"),
        ),
        (vec![denied, live], AttachmentState::Attached),
        (
            vec![live, denied, missing, reused],
            AttachmentState::Attached,
        ),
    ] {
        let mut state = AttachmentState::default();
        for owner in evidence {
            state.observe(program, owner);
        }
        assert_eq!(state, expected);
        assert_eq!(
            state.matches(AttachmentFilter::Attached),
            expected == AttachmentState::Attached
        );
        assert_eq!(
            state.matches(AttachmentFilter::Unattached),
            expected == AttachmentState::Absent
        );
    }
}
