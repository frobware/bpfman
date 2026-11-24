use std::{num::NonZeroU32, path::Path};

use bpfman_kernel::{Error, ErrorKind};
use bpfman_kernel_aya::ProgramIdentitySource;
use bpfman_shell_runtime::{Argument, CommandResponse, Value};

pub(super) fn proginfo(arguments: &[Argument]) -> Result<CommandResponse, String> {
    let [mode, argument] = arguments else {
        return Err("proginfo: usage: proginfo id N | proginfo pinned PATH".to_owned());
    };
    let argument = super::argument(argument)?;
    let source = match super::argument(mode)?.as_str() {
        "id" => ProgramIdentitySource::Id(
            argument
                .parse()
                .map_err(|error| format!("proginfo: id {argument:?}: {error}"))?,
        ),
        "pinned" => ProgramIdentitySource::Pin(Path::new(&argument)),
        other => return Err(format!("proginfo: unknown subcommand {other:?}")),
    };
    observation_response(
        "proginfo",
        bpfman_kernel_aya::program_identity(source),
        |identity| {
            super::bpfman::project(serde_json::json!({
                "id": identity.id.get(),
                "type": program_type_name(identity.type_code),
                "name": identity.name,
                "tag": identity.tag,
            }))
        },
    )
}

fn observation_response<T>(
    command: &str,
    observation: Result<T, Error>,
    project: impl FnOnce(T) -> Result<Value, String>,
) -> Result<CommandResponse, String> {
    match observation {
        Ok(identity) => project(identity).map(CommandResponse::success),
        Err(error) if error.kind() == ErrorKind::Missing => Ok(CommandResponse {
            exit_code: 1,
            stderr: format!("{command}: {error}"),
            ..CommandResponse::success(Value::Absent)
        }),
        Err(error) => Err(format!("{command}: {error}")),
    }
}

fn program_type_name(kind: u32) -> String {
    const NAMES: &[&str] = &[
        "UnspecifiedProgram",
        "SocketFilter",
        "Kprobe",
        "SchedCLS",
        "SchedACT",
        "TracePoint",
        "XDP",
        "PerfEvent",
        "CGroupSKB",
        "CGroupSock",
        "LWTIn",
        "LWTOut",
        "LWTXmit",
        "SockOps",
        "SkSKB",
        "CGroupDevice",
        "SkMsg",
        "RawTracepoint",
        "CGroupSockAddr",
        "LWTSeg6Local",
        "LircMode2",
        "SkReuseport",
        "FlowDissector",
        "CGroupSysctl",
        "RawTracepointWritable",
        "CGroupSockopt",
        "Tracing",
        "StructOps",
        "Extension",
        "LSM",
        "SkLookup",
        "Syscall",
        "Netfilter",
    ];
    NAMES
        .get(kind as usize)
        .map_or_else(|| format!("ProgramType({kind})"), |name| (*name).to_owned())
}

pub(super) fn linkinfo(arguments: &[Argument]) -> Result<CommandResponse, String> {
    let [mode, id] = arguments else {
        return Err("linkinfo: usage: linkinfo id N".to_owned());
    };
    if super::argument(mode)? != "id" {
        return Err("linkinfo: usage: linkinfo id N".to_owned());
    }
    let raw = super::argument(id)?;
    let id = raw
        .parse::<NonZeroU32>()
        .map_err(|error| format!("linkinfo: id {raw:?}: {error}"))?;
    observation_response(
        "linkinfo",
        bpfman_kernel_aya::link_identity(id),
        project_link,
    )
}

fn project_link(identity: bpfman_kernel_aya::KernelLinkIdentity) -> Result<Value, String> {
    let kind = match identity.type_code {
        0 => "unspec",
        1 => "raw_tracepoint",
        2 => "tracing",
        3 => "cgroup",
        4 => "iter",
        5 => "netns",
        6 => "xdp",
        7 => "perf_event",
        8 => "kprobe_multi",
        9 => "struct_ops",
        10 => "netfilter",
        11 => "tcx",
        12 => "uprobe_multi",
        13 => "netkit",
        unknown => return link_value(identity, unknown.to_string()),
    };
    link_value(identity, kind.to_owned())
}

fn link_value(
    identity: bpfman_kernel_aya::KernelLinkIdentity,
    kind: String,
) -> Result<Value, String> {
    super::bpfman::project(serde_json::json!({
        "id": identity.id.get(),
        "prog_id": identity.program_id,
        "type": kind,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;

    #[test]
    fn only_absence_is_a_failed_lookup_outcome() -> Result<(), String> {
        let observe_error = |kind, source: io::Error| {
            observation_response(
                "linkinfo",
                Err(Error::new(kind, "observe link", source)),
                Ok,
            )
        };

        let absent = observe_error(ErrorKind::Missing, io::ErrorKind::NotFound.into())?;
        assert_eq!(absent.exit_code, 1);
        assert_eq!(absent.stderr, "linkinfo: observe link");

        let denied = observe_error(
            ErrorKind::Unavailable,
            io::ErrorKind::PermissionDenied.into(),
        );
        assert_eq!(denied.err().as_deref(), Some("linkinfo: observe link"));
        Ok(())
    }
}
