//! Production adapters for the injectable load orchestration.

use super::{LoadEffects, effects::Inputs};
use crate::{LoadCleanup, load_error::LoadCause};
use bpfman_core::EffectFailure;
use bpfman_fs::{Bytecode, RuntimeWriter};
use bpfman_model::MapPinName;
use bpfman_model::Symbol;
use std::num::NonZeroU32;

fn map_failure<T, E: Into<LoadCause>>(failure: EffectFailure<T, E>) -> EffectFailure<T, LoadCause> {
    EffectFailure {
        cause: failure.cause.into(),
        remaining: failure.remaining,
    }
}

pub(crate) struct Effects<'a, S, K>(pub(crate) &'a S, pub(crate) &'a K);
impl<S: bpfman_store::OpenStore, K: bpfman_kernel::ProgramResources> LoadCleanup
    for Effects<'_, S, K>
{
    type ProgramPin = K::ProgramPin;
    type MapPin = K::MapPin;
    type Bytecode = Bytecode;
    type Error = LoadCause;

    fn remove_bytecode(
        &mut self,
        writer: &RuntimeWriter<'_>,
        receipt: Bytecode,
    ) -> Result<(), EffectFailure<Bytecode, LoadCause>> {
        writer.remove_bytecode(receipt).map_err(map_failure)
    }

    fn remove_program_pin(
        &mut self,
        writer: &RuntimeWriter<'_>,
        receipt: K::ProgramPin,
    ) -> Result<(), EffectFailure<K::ProgramPin, LoadCause>> {
        self.1.remove_program(writer, receipt).map_err(map_failure)
    }

    fn remove_map_pin(
        &mut self,
        writer: &RuntimeWriter<'_>,
        receipt: K::MapPin,
    ) -> Result<(), EffectFailure<K::MapPin, LoadCause>> {
        let remove = self
            .1
            .validate_map(writer, &receipt)
            .map_err(LoadCause::from)
            .and_then(|()| {
                if let Some(name) = K::shared_map(&receipt) {
                    use bpfman_store::ProgramReader;
                    let mut reader =
                        crate::store::open_store(self.0, writer).map_err(LoadCause::Open)?;
                    return Ok(!reader
                        .read_shared_maps()?
                        .get(name)
                        .is_some_and(|users| !users.is_empty()));
                }
                Ok(true)
            });
        match remove {
            Ok(false) => return Ok(()),
            Ok(true) => {}
            Err(cause) => {
                return Err(EffectFailure {
                    remaining: receipt,
                    cause,
                });
            }
        }
        self.1.remove_map(writer, receipt).map_err(map_failure)
    }
}

impl<S: bpfman_store::OpenStore + bpfman_store::CommitLoad, K: bpfman_kernel::ProgramLoad>
    LoadEffects for Effects<'_, S, K>
{
    type Store = S::Reader;
    type Prepared = K::Prepared;
    type Kernel = K::Loaded;

    fn cancelled(&self) -> LoadCause {
        LoadCause::Cancelled
    }

    fn batch_aborted(&self) -> LoadCause {
        LoadCause::BatchAborted
    }

    fn open_store(&mut self, writer: &RuntimeWriter<'_>) -> Result<Self::Store, LoadCause> {
        crate::store::open_store(self.0, writer).map_err(LoadCause::Open)
    }

    fn admit_maps(
        &mut self,
        writer: &RuntimeWriter<'_>,
        input: &Inputs<'_>,
    ) -> Result<(), LoadCause> {
        use bpfman_store::ProgramReader;
        if input.map_owner.is_none() && input.object.shared_maps.is_empty() {
            return Ok(());
        }
        let mut reader = crate::store::open_store(self.0, writer).map_err(LoadCause::Open)?;
        reader.validate_map_sharing()?;
        if let Some(owner) = input.map_owner {
            if !reader.read_map_sets()?.contains(&owner) {
                return Err(LoadCause::MapOwnerNotFound(owner));
            }
        } else {
            // A missing or replaced canonical pin is inconsistent with existing
            // durable users. Do not create a new identity under their name and
            // later mistake those users for adoption of the replacement.
            let shared = reader.read_shared_maps()?;
            let requested: Vec<_> = input
                .object
                .shared_maps
                .iter()
                .filter_map(|name| shared.get(name).map(|users| (name, users)))
                .collect();
            if !requested.is_empty() {
                let records = reader.read_records()?;
                let mut observed = std::collections::BTreeMap::new();
                for (name, users) in requested {
                    for user in users {
                        let record = records
                            .iter()
                            .find(|record| record.id == *user)
                            .ok_or_else(|| {
                                LoadCause::Invalid("shared-map user has no program record".into())
                            })?;
                        let names = match observed.entry(record.map_set) {
                            std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
                            std::collections::btree_map::Entry::Vacant(entry) => {
                                entry.insert(self.1.shared_map_names(writer, record.map_set)?)
                            }
                        };
                        if !names.contains(name) {
                            return Err(LoadCause::Invalid(format!(
                                "shared map {name} no longer matches durable user {user}"
                            )));
                        }
                    }
                }
            }
        }
        Ok(())
    }

    fn prepare_maps(
        &mut self,
        writer: &RuntimeWriter<'_>,
        prepared: &K::Prepared,
        input: &Inputs<'_>,
        names: &[MapPinName],
    ) -> Result<Vec<K::MapPin>, EffectFailure<Vec<K::MapPin>, LoadCause>> {
        self.1
            .prepare_maps(
                writer,
                prepared,
                &input.object.bytes,
                names,
                input.map_owner,
            )
            .map_err(map_failure)
    }

    fn prepare(&mut self, writer: &RuntimeWriter<'_>) -> Result<Self::Prepared, LoadCause> {
        self.1.prepare_load(writer).map_err(LoadCause::from)
    }

    fn load_kernel(
        &mut self,
        writer: &RuntimeWriter<'_>,
        input: &Inputs<'_>,
        new_shared: &[K::MapPin],
    ) -> Result<Self::Kernel, LoadCause> {
        self.1
            .load_program_with_maps(
                writer,
                &input.object.bytes,
                &input.object.maps,
                &input.object.globals,
                input.spec,
                input.map_owner,
                &input.object.shared_maps,
                new_shared,
            )
            .map_err(Into::into)
    }

    fn pin_program(
        &mut self,
        writer: &RuntimeWriter<'_>,
        prepared: &K::Prepared,
        kernel: &mut Self::Kernel,
        name: &Symbol,
    ) -> Result<K::ProgramPin, EffectFailure<Option<K::ProgramPin>, LoadCause>> {
        self.1
            .pin_program(writer, prepared, kernel, name)
            .map_err(map_failure)
    }

    fn program_id(pin: &K::ProgramPin) -> NonZeroU32 {
        K::program_id(pin)
    }

    fn map_names(kernel: &Self::Kernel) -> &[MapPinName] {
        K::map_names(kernel)
    }

    fn create_map_directory(
        &mut self,
        writer: &RuntimeWriter<'_>,
        prepared: &K::Prepared,
        id: NonZeroU32,
    ) -> Result<K::MapDirectory, EffectFailure<Option<K::MapDirectory>, LoadCause>> {
        self.1
            .create_map_directory(writer, prepared, id)
            .map_err(map_failure)
    }

    fn pin_map(
        &mut self,
        writer: &RuntimeWriter<'_>,
        kernel: &Self::Kernel,
        directory: &K::MapDirectory,
        name: &MapPinName,
    ) -> Result<K::MapPin, EffectFailure<Option<K::MapPin>, LoadCause>> {
        self.1
            .pin_map(writer, kernel, directory, name)
            .map_err(map_failure)
    }

    fn publish(
        &mut self,
        writer: &RuntimeWriter<'_>,
        kernel: &Self::Kernel,
        id: NonZeroU32,
        input: &Inputs<'_>,
    ) -> Result<Bytecode, EffectFailure<Vec<Bytecode>, LoadCause>> {
        let inventory = self
            .1
            .map_inventory(writer, kernel, input.map_owner)
            .map_err(|cause| EffectFailure {
                cause: cause.into(),
                remaining: Vec::new(),
            })?;
        let (source_kind, source, image_source) = match input.source {
            bpfman_model::ProgramSource::File(path) => ("file", path.as_deref(), None),
            bpfman_model::ProgramSource::Image {
                url,
                digest,
                pull_policy,
            } => {
                let policy = match pull_policy {
                    bpfman_model::ImagePullPolicy::Always => "Always",
                    bpfman_model::ImagePullPolicy::IfNotPresent => "IfNotPresent",
                    bpfman_model::ImagePullPolicy::Never => "Never",
                };
                (
                    "image",
                    Some(url.as_str()),
                    Some(serde_json::json!({
                        "url": url, "digest": digest, "pull_policy": policy,
                    })),
                )
            }
        };
        let provenance = serde_json::to_vec_pretty(&serde_json::json!({
            "map_set": input.map_owner.unwrap_or(id).get(), "map_inventory": inventory,
            "version": 1, "program_id": id.get(), "program_name": input.spec.name().as_str(),
            "source": source, "source_kind": source_kind,
            "image_source": image_source, "loaded_at": input.created_at,
        }))
        .map_err(|cause| EffectFailure {
            cause: LoadCause::Json(cause),
            remaining: Vec::new(),
        })?;
        writer
            .publish_bytecode(id, &input.object.bytes, &provenance)
            .map_err(map_failure)
    }

    fn persist(
        &mut self,
        writer: &RuntimeWriter<'_>,
        inputs: &[(NonZeroU32, &Inputs<'_>)],
    ) -> Result<(), LoadCause> {
        let shared = inputs
            .iter()
            .map(|(id, input)| {
                if input.map_owner.is_none() && input.object.shared_maps.is_empty() {
                    return Ok(Vec::new());
                }
                self.1
                    .shared_map_names(writer, input.map_owner.unwrap_or(*id))
                    .map_err(LoadCause::from)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let records: Vec<_> = inputs
            .iter()
            .zip(&shared)
            .map(|((id, input), shared)| bpfman_store::LoadRecord {
                owner: input.owner,
                map_owner: input.map_owner,
                shared_maps: shared,
                id: *id,
                spec: input.spec,
                source: input.source,
                license: &input.object.license,
                created_at: input.created_at,
                metadata: input.metadata,
                globals: &input.object.globals,
            })
            .collect();
        self.0
            .commit_programs(writer, &records)
            .map_err(LoadCause::from)
    }
}

impl<S: bpfman_store::OpenStore, K: bpfman_kernel::ProgramResources> super::CleanupEffects
    for Effects<'_, S, K>
{
    type MapDirectory = K::MapDirectory;

    fn remove_map_directory(
        &mut self,
        writer: &RuntimeWriter<'_>,
        receipt: K::MapDirectory,
    ) -> Result<(), EffectFailure<K::MapDirectory, LoadCause>> {
        self.1
            .remove_map_directory(writer, receipt)
            .map_err(map_failure)
    }
}
