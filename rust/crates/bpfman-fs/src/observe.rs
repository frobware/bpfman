//! Adoption for committed-state teardown. This does not create or mount objects.

use crate::{
    Bytecode, Error, MapDirectory, MapPin, ProgramPin, RuntimeDirectory, RuntimeWriter,
    UnloadArtifacts,
    artifacts::{BPF_SUPER_MAGIC, Entry, entry, identity, proc_path},
    directory::{BENEATH, CONFINED, DIRECTORY},
    error::{Failure, io},
    removal::open_owned,
};
use bpfman_model::MapPinName;
use rustix::fs::{FileType, Mode, OFlags, ResolveFlags, fstat, fstatfs, openat2};
use std::{num::NonZeroU32, os::fd::OwnedFd};

pub(super) fn optional_dir(
    parent: &OwnedFd,
    name: &str,
    flags: ResolveFlags,
) -> Result<Option<OwnedFd>, Error> {
    match openat2(parent, name, DIRECTORY, Mode::empty(), flags) {
        Ok(fd) => Ok(Some(fd)),
        Err(rustix::io::Errno::NOENT) => Ok(None),
        Err(error) => Err(io("observe artifact directory", error)),
    }
}

pub(super) fn observe(
    writer: &RuntimeWriter<'_>,
    parent: &OwnedFd,
    path: &str,
    name: &str,
    directory: bool,
) -> Result<Option<Entry>, Error> {
    let fd = match openat2(
        parent,
        name,
        OFlags::PATH | OFlags::CLOEXEC,
        Mode::empty(),
        CONFINED,
    ) {
        Ok(fd) => fd,
        Err(rustix::io::Errno::NOENT) => return Ok(None),
        Err(error) => return Err(io("observe stored artifact", error)),
    };
    let mut receipt = entry(writer, parent, path.into(), name.into(), directory)?;
    receipt.identity = Some(identity(&fd)?);
    open_owned(&receipt)?; // verifies type, link count, and the observed inode
    Ok(Some(receipt))
}

fn names(fd: &OwnedFd) -> Result<Vec<String>, Error> {
    let mut names = std::fs::read_dir(proc_path(fd))
        .map_err(|e| io("enumerate owned directory", e))?
        .map(|item| {
            let item = item.map_err(|e| io("read owned directory entry", e))?;
            item.file_name()
                .into_string()
                .map_err(|_| Failure::Unsafe("non-UTF-8 artifact name").into())
        })
        .collect::<Result<Vec<_>, Error>>()?;
    names.sort();

    Ok(names)
}

fn map_names(fd: &OwnedFd) -> Result<Vec<MapPinName>, Error> {
    names(fd)?
        .iter()
        .map(|name| {
            name.parse()
                .map_err(|_| Failure::Unsafe("invalid map pin name").into())
        })
        .collect()
}

impl RuntimeWriter<'_> {
    /// Inspect a committed private program's canonical artifact locations.
    /// Call only after validating stored exclusive ownership under this writer.
    /// Refuse symlinks, foreign mounts/types, mismatched program/map identities,
    /// hard links and unknown bytecode children before returning any receipts.
    /// Missing artifacts permit retry after an earlier partial unload.
    pub fn observe_unload(
        &self,
        kernel: &impl crate::ProgramInspection,
        id: NonZeroU32,
    ) -> Result<UnloadArtifacts, Error> {
        self.observe_map_unload(kernel, id, id, true, &[], None)
    }

    /// Adopt exact artifacts for a map-set member. The caller validates durable
    /// membership and supplies the captured map inventory from published provenance.
    /// Shared pins and map-set pins are omitted while other users remain.
    #[allow(clippy::too_many_arguments)]
    pub fn observe_map_unload(
        &self,
        kernel: &impl crate::ProgramInspection,
        id: NonZeroU32,
        map_set: NonZeroU32,
        remove_maps: bool,
        shared: &[MapPinName],
        inventory: Option<&std::collections::BTreeMap<String, u32>>,
    ) -> Result<UnloadArtifacts, Error> {
        let mut result = UnloadArtifacts {
            program: None,
            maps: Vec::new(),
            directory: None,
            bytecode: None,
        };

        if let Some(bpffs) = optional_dir(&self.runtime.root, "fs", BENEATH)? {
            if fstatfs(&bpffs)
                .map_err(|e| io("verify existing bpffs", e))?
                .f_type
                != BPF_SUPER_MAGIC
            {
                return Err(Failure::Unsafe("existing fs is not bpffs").into());
            }

            let mut map_ids = None;

            if let Some(receipt) = observe(self, &bpffs, "fs", &format!("prog_{id}"), false)? {
                let info = kernel
                    .program_at(crate::PinSource(&proc_path(&bpffs).join(&receipt.name)))
                    .map_err(Failure::Kernel)?;

                if info.id != id.get()
                    || !matches!(info.kind,
                        kind if kind == crate::PinProgramKind::Tracepoint
                            || kind == crate::PinProgramKind::Kprobe
                            || kind == crate::PinProgramKind::Tracing
                            || kind == crate::PinProgramKind::Lsm
                            || kind == crate::PinProgramKind::Tc
                            || kind == crate::PinProgramKind::Extension
                            || kind == crate::PinProgramKind::Xdp)
                {
                    return Err(Failure::Unsafe(
                        "program pin has a different kernel identity or type",
                    )
                    .into());
                }

                map_ids = Some(info.map_ids.ok_or(Failure::Unsafe(
                    "kernel does not report program map identities",
                ))?);
                open_owned(&receipt)?;
                result.program = Some(ProgramPin {
                    id,
                    entry: Box::new(receipt),
                });
            }

            if let Some(maps) = optional_dir(&bpffs, "maps", CONFINED)?.filter(|_| remove_maps) {
                if let Some(directory) =
                    observe(self, &maps, "fs/maps", &map_set.to_string(), true)?
                {
                    let dir = open_owned(&directory)?;

                    for name in map_names(&dir)? {
                        let receipt = observe(
                            self,
                            &dir,
                            &format!("fs/maps/{map_set}"),
                            name.as_str(),
                            false,
                        )?
                        .ok_or(Failure::Unsafe("map pin disappeared during observation"))?;
                        let info = kernel
                            .map_at(crate::PinSource(&proc_path(&open_owned(&receipt)?)))
                            .map_err(Failure::Kernel)?;

                        if inventory.map_or_else(
                            || map_ids.as_ref().is_some_and(|ids| !ids.contains(&info)),
                            |ids| ids.get(name.as_str()) != Some(&info),
                        ) {
                            return Err(
                                Failure::Unsafe("map pin does not belong to this program").into()
                            );
                        }

                        open_owned(&receipt)?;
                        result.maps.push(MapPin {
                            entry: Box::new(receipt),
                        });
                    }

                    result.directory = Some(MapDirectory {
                        entry: Box::new(directory),
                    });
                }
            }
            let shared_directory = if shared.is_empty() {
                None
            } else {
                optional_dir(&bpffs, "shared", CONFINED)?
            };
            if let Some(directory) = shared_directory {
                for name in shared {
                    if let Some(receipt) =
                        observe(self, &directory, "fs/shared", name.as_str(), false)?
                    {
                        let fd = open_owned(&receipt)?;
                        let info = kernel
                            .map_at(crate::PinSource(&proc_path(&fd)))
                            .map_err(Failure::Kernel)?;
                        if inventory.map_or_else(
                            || map_ids.as_ref().is_some_and(|ids| !ids.contains(&info)),
                            |ids| ids.get(name.as_str()) != Some(&info),
                        ) {
                            return Err(Failure::Unsafe(
                                "shared pin has a different kernel map identity",
                            )
                            .into());
                        }
                        result.maps.push(MapPin {
                            entry: Box::new(receipt),
                        });
                    }
                }
            }
        }

        result.bytecode = self.observe_bytecode(id)?;

        Ok(result)
    }

    /// Adopt canonical bytecode artifacts for teardown, independently of kernel pins.
    /// Stored ownership must already have been validated under this writer.
    pub fn observe_bytecode(&self, id: NonZeroU32) -> Result<Option<Bytecode>, Error> {
        let Some(programs) = optional_dir(&self.runtime.root, "programs", CONFINED)? else {
            return Ok(None);
        };
        let Some(directory) = observe(self, &programs, "programs", &id.to_string(), true)? else {
            return Ok(None);
        };
        let dir = open_owned(&directory)?;
        let mut files = Vec::new();

        for name in names(&dir)? {
            if !matches!(name.as_str(), "bytecode.o" | "provenance.json") {
                return Err(Failure::Unsafe("unknown child in bytecode directory").into());
            }

            files.push(
                observe(self, &dir, &format!("programs/{id}"), &name, false)?.ok_or(
                    Failure::Unsafe("bytecode file disappeared during observation"),
                )?,
            );
        }

        Ok(Some(Bytecode {
            directory: Box::new(directory),
            files,
        }))
    }
}

impl RuntimeDirectory {
    /// Enumerate map pins below the opened runtime for read-only correlation.
    /// Missing collections are empty; unsafe traversal and inspection failures
    /// are errors. Pins removed during enumeration are omitted. Each opened pin
    /// is inspected by descriptor, without granting any removal authority.
    pub fn read_map_pins(
        &self,
        kernel: &impl crate::ProgramInspection,
        map_set: NonZeroU32,
    ) -> Result<Vec<crate::ObservedMapPin>, Error> {
        let Some(bpffs) = optional_dir(&self.root, "fs", BENEATH)? else {
            return Ok(Vec::new());
        };

        if fstatfs(&bpffs)
            .map_err(|e| io("verify observed bpffs", e))?
            .f_type
            != BPF_SUPER_MAGIC
        {
            return Err(Failure::Unsafe("existing fs is not bpffs").into());
        }

        let Some(maps) = optional_dir(&bpffs, "maps", CONFINED)? else {
            return Ok(Vec::new());
        };
        let Some(directory) = optional_dir(&maps, &map_set.to_string(), CONFINED)? else {
            return Ok(Vec::new());
        };
        let mut result = Vec::new();

        for name in map_names(&directory)? {
            let pin = match openat2(
                &directory,
                name.as_str(),
                OFlags::PATH | OFlags::CLOEXEC,
                Mode::empty(),
                CONFINED,
            ) {
                Ok(pin) => pin,
                Err(rustix::io::Errno::NOENT) => continue,
                Err(error) => return Err(io("open observed map pin", error)),
            };
            let stat = fstat(&pin).map_err(|e| io("inspect observed map pin", e))?;

            // The opened inode remains readable if a concurrent unload unlinks it.
            if FileType::from_raw_mode(stat.st_mode) != FileType::RegularFile || stat.st_nlink > 1 {
                return Err(Failure::Unsafe("map pin has unexpected type or hard links").into());
            }

            let info = kernel
                .map_at(crate::PinSource(&proc_path(&pin)))
                .map_err(Failure::Kernel)?;
            result.push(crate::ObservedMapPin { name, id: info });
        }

        Ok(result)
    }
}
