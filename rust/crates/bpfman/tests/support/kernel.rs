//! Stateful kernel substitute. Bytecode and persistence still use real adapters.
use bpfman_core::EffectFailure;
use bpfman_fs::{RuntimeDirectory, RuntimeIdentity, RuntimeWriter};
use bpfman_kernel::*;
use bpfman_model::MapPinName;
use bpfman_model::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    num::{NonZeroU32, NonZeroU64},
    sync::{Arc, Mutex},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(super) enum Point {
    Prepare,
    PrepareMaps,
    PinSharedMap,
    Load,
    PinProgram,
    Directory,
    PinMap,
    ObserveProgram,
    ObserveUnload,
    RemoveProgram,
    RemoveMap,
    RemoveDirectory,
    PrepareLink,
    Attach,
    PinLink,
    Release,
    RemoveLink,
    PrepareXdp,
    LoadDispatcher,
    Revision,
    PinDispatcher,
    Extension,
    Outer,
    ObserveXdp,
    Switch,
    Restore,
    RemoveOuter,
    RemoveExtension,
    RemoveDispatcher,
    RemoveRevision,
    PrepareTc,
    StageTc,
    FilterTc,
    ObserveTc,
    SwitchTc,
    RestoreTc,
    RemoveTcFilter,
    RemoveTcStage,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Phase {
    Before,
    After,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
enum Resource {
    Program(NonZeroU32),
    Map(NonZeroU32, u32),
    SharedMap(u32),
    Directory(NonZeroU32),
    Link(NonZeroU32),
    Revision(XdpKey, NonZeroU32),
    Dispatcher(NonZeroU32),
    Extension(NonZeroU32),
    Outer(NonZeroU32),
    LiveOuter(NonZeroU32),
    TcStage(TcKey, NonZeroU32, NonZeroU32),
    TcFilter(TcKey, NonZeroU32, NonZeroU32),
}

struct Program {
    observation: KernelProgram,
    handles: usize,
}

struct Link {
    observation: KernelLink,
    handles: usize,
    attached: bool,
}

struct State {
    next: u32,
    generation: u64,
    programs: BTreeMap<NonZeroU32, Program>,
    maps: BTreeMap<u32, KernelMap>,
    links: BTreeMap<NonZeroU32, Link>,
    resources: BTreeMap<Resource, u64>,
    map_names: BTreeMap<(NonZeroU32, String), u32>,
    shared_names: BTreeMap<String, u32>,
    tracepoint_pins: BTreeMap<NonZeroU64, NonZeroU32>,
    tcx_pins: BTreeMap<(TcKey, NonZeroU32), NonZeroU32>,
    tcx_chains: BTreeMap<TcKey, Vec<NonZeroU32>>,
    extensions: BTreeMap<(XdpKey, NonZeroU32, XdpSlot), NonZeroU32>,
    dispatchers: BTreeMap<(XdpKey, NonZeroU32), NonZeroU32>,
    outers: BTreeMap<XdpKey, NonZeroU32>,
    fault: BTreeMap<Point, Phase>,
    fault_at: BTreeMap<Point, usize>,
    cancellation: Option<(Point, bpfman_runtime::Cancellation)>,
    events: Vec<Point>,
    missing_tc_namespaces: BTreeSet<NonZeroU64>,
}

#[derive(Clone)]
pub(super) struct FakeKernel {
    root: RuntimeIdentity,
    state: Arc<Mutex<State>>,
}

pub(super) struct Receipt {
    root: RuntimeIdentity,
    state: Arc<Mutex<State>>,
    resource: Resource,
    generation: u64,
    shared_name: Option<String>,
}

pub(super) struct Loaded {
    root: RuntimeIdentity,
    state: Arc<Mutex<State>>,
    id: NonZeroU32,
    maps: Vec<MapPinName>,
}

pub(super) struct Live {
    receipt: Receipt,
}

pub(super) struct PreparedXdp {
    extension: Loaded,
    key: XdpKey,
}

pub(super) struct PreparedTc {
    extension: Loaded,
    key: TcKey,
}

fn error(kind: ErrorKind, message: &'static str) -> Error {
    Error::new(kind, message, std::io::Error::other(message))
}

impl State {
    fn id(&mut self) -> NonZeroU32 {
        self.next += 1;
        NonZeroU32::new(self.next).expect("fake ID")
    }

    fn collect(&mut self) {
        self.links.retain(|id, link| link.handles > 0 || self.resources.keys().any(|r| matches!(r, Resource::Link(n) | Resource::Extension(n) | Resource::Outer(n) | Resource::TcStage(_, _, n) if n == id)));
        self.programs.retain(|id, program| program.handles > 0
            || self.resources.contains_key(&Resource::Program(*id)) || self.resources.contains_key(&Resource::Dispatcher(*id))
            || self.resources.keys().any(|r| matches!(r, Resource::TcStage(_, n, _) | Resource::TcFilter(_, n, _) if n == id))
            || self.links.values().any(|l| l.observation.program_id == *id || matches!(l.observation.details, KernelLinkDetails::Tracing { target_obj_id, .. } if target_obj_id == id.get())));
        self.maps.retain(|id, _| {
            self.resources
                .keys()
                .any(|r| matches!(r, Resource::Map(_, n) | Resource::SharedMap(n) if n == id))
                || self.programs.values().any(|p| {
                    p.observation
                        .map_ids
                        .as_ref()
                        .is_some_and(|ids| ids.contains(id))
                })
        });
        self.shared_names
            .retain(|_, map| self.resources.contains_key(&Resource::SharedMap(*map)));
        self.map_names.retain(|(program, _), map| {
            self.programs.contains_key(program) || self.maps.contains_key(map)
        });
        self.tcx_pins
            .retain(|_, id| self.resources.contains_key(&Resource::Link(*id)));
        for chain in self.tcx_chains.values_mut() {
            chain.retain(|id| self.links.contains_key(id));
        }
        self.tcx_chains.retain(|_, chain| !chain.is_empty());
        self.tracepoint_pins
            .retain(|_, id| self.resources.contains_key(&Resource::Link(*id)));
        self.extensions
            .retain(|_, id| self.resources.contains_key(&Resource::Extension(*id)));
        self.dispatchers
            .retain(|_, id| self.resources.contains_key(&Resource::Dispatcher(*id)));
        self.outers
            .retain(|_, id| self.links.get(id).is_some_and(|l| l.attached));
    }
}

// A partial outer acquisition owns a live handle, not a persistent pin.
impl Drop for Receipt {
    fn drop(&mut self) {
        if let Resource::LiveOuter(id) = self.resource {
            let mut s = self.state.lock().expect("state");
            s.resources.remove(&self.resource);
            if let Some(link) = s.links.get_mut(&id) {
                link.handles -= 1;
            }
            s.collect();
        }
    }
}

pub(super) struct HeldOuter {
    state: Arc<Mutex<State>>,
    id: NonZeroU32,
}

impl HeldOuter {
    pub(super) fn attached(&self) -> bool {
        self.state.lock().expect("state").links[&self.id].attached
    }
}

impl Drop for HeldOuter {
    fn drop(&mut self) {
        let mut s = self.state.lock().expect("state");
        s.links.get_mut(&self.id).expect("held link").handles -= 1;
        s.collect();
    }
}

impl Drop for Loaded {
    fn drop(&mut self) {
        let mut s = self.state.lock().expect("state");
        if let Some(p) = s.programs.get_mut(&self.id) {
            p.handles -= 1;
        }
        s.collect();
    }
}

impl Drop for Live {
    fn drop(&mut self) {
        let mut s = self.receipt.state.lock().expect("state");
        let Resource::Link(id) = self.receipt.resource else {
            unreachable!("live link")
        };
        if let Some(link) = s.links.get_mut(&id) {
            link.handles -= 1;
        }
        s.collect();
    }
}

impl FakeKernel {
    pub(super) fn new(runtime: &RuntimeDirectory) -> Self {
        Self {
            root: runtime.identity().expect("root"),
            state: Arc::new(Mutex::new(State {
                next: 1000,
                generation: 0,
                programs: BTreeMap::new(),
                maps: BTreeMap::new(),
                links: BTreeMap::new(),
                resources: BTreeMap::new(),
                map_names: BTreeMap::new(),
                shared_names: BTreeMap::new(),
                tracepoint_pins: BTreeMap::new(),
                tcx_pins: BTreeMap::new(),
                tcx_chains: BTreeMap::new(),
                extensions: BTreeMap::new(),
                dispatchers: BTreeMap::new(),
                outers: BTreeMap::new(),
                fault: BTreeMap::new(),
                fault_at: BTreeMap::new(),
                cancellation: None,
                events: Vec::new(),
                missing_tc_namespaces: BTreeSet::new(),
            })),
        }
    }

    pub(super) fn fail(&self, point: Point, phase: Phase) {
        self.state.lock().expect("state").fault.insert(point, phase);
    }

    pub(super) fn fail_after(&self, point: Point, phase: Phase, successes: usize) {
        let mut s = self.state.lock().expect("state");
        let target = s.events.iter().filter(|p| **p == point).count() + successes + 1;
        s.fault.insert(point, phase);
        s.fault_at.insert(point, target);
    }

    pub(super) fn clear(&self) {
        let mut s = self.state.lock().expect("state");
        s.fault.clear();
        s.fault_at.clear();
        s.cancellation = None;
    }

    pub(super) fn set_tc_namespace_present(&self, nsid: NonZeroU64, present: bool) {
        let mut s = self.state.lock().expect("state");
        if present {
            s.missing_tc_namespaces.remove(&nsid);
        } else {
            s.missing_tc_namespaces.insert(nsid);
            s.resources
                .retain(|r, _| !matches!(r, Resource::TcFilter(k, _, _) if k.nsid == nsid));
            s.collect();
        }
    }

    pub(super) fn cancel_at(&self, point: Point, token: &bpfman_runtime::Cancellation) {
        self.state.lock().expect("state").cancellation = Some((point, token.clone()));
    }

    pub(super) fn events(&self) -> Vec<Point> {
        self.state.lock().expect("state").events.clone()
    }

    pub(super) fn assert_empty(&self) {
        let s = self.state.lock().expect("state");
        assert!(s.resources.is_empty(), "residue: {:?}", s.resources);
        assert!(s.links.is_empty(), "live links");
        assert!(s.programs.is_empty(), "live programs");
        assert!(s.maps.is_empty(), "live maps");
    }

    pub(super) fn hold_outer(&self) -> HeldOuter {
        let mut s = self.state.lock().expect("state");
        let id = *s.outers.values().next().expect("attached outer");
        s.links.get_mut(&id).expect("outer").handles += 1;
        HeldOuter {
            state: self.state.clone(),
            id,
        }
    }

    fn check_root(&self, root: RuntimeIdentity) -> Result<(), Error> {
        if root != self.root {
            return Err(error(ErrorKind::InvalidData, "foreign runtime"));
        }
        Ok(())
    }

    fn writer(&self, w: &RuntimeWriter<'_>) -> Result<(), Error> {
        self.check_root(w.identity().expect("root"))
    }

    fn enter(&self, p: Point) -> Result<(), Error> {
        let mut s = self.state.lock().expect("state");
        s.events.push(p);
        if let Some((at, token)) = &s.cancellation {
            if *at == p {
                token.cancel();
            }
        }
        if s.fault.get(&p) == Some(&Phase::Before)
            && s.events.iter().filter(|point| **point == p).count()
                >= *s.fault_at.get(&p).unwrap_or(&0)
        {
            return Err(error(
                ErrorKind::Unavailable,
                "injected before kernel effect",
            ));
        }
        Ok(())
    }

    fn after<T>(&self, p: Point, receipt: T) -> Acquisition<T> {
        let s = self.state.lock().expect("state");
        let failed = s.fault.get(&p) == Some(&Phase::After)
            && s.events.iter().filter(|point| **point == p).count()
                >= *s.fault_at.get(&p).unwrap_or(&0);
        drop(s);
        if failed {
            Err(EffectFailure {
                cause: error(ErrorKind::Unavailable, "injected after kernel acquisition"),
                remaining: Some(receipt),
            })
        } else {
            Ok(receipt)
        }
    }

    fn acquire(&self, w: &RuntimeWriter<'_>, p: Point, resource: Resource) -> Acquisition<Receipt> {
        let fail = |cause| EffectFailure {
            cause,
            remaining: None,
        };
        self.writer(w).map_err(fail)?;
        self.enter(p).map_err(fail)?;
        let receipt = self.insert(resource).map_err(fail)?;
        self.after(p, receipt)
    }

    fn insert(&self, resource: Resource) -> Result<Receipt, Error> {
        let mut s = self.state.lock().expect("state");
        if s.resources.contains_key(&resource) {
            return Err(error(ErrorKind::InvalidData, "resource already pinned"));
        }
        s.generation += 1;
        let generation = s.generation;
        s.resources.insert(resource, generation);
        Ok(Receipt {
            root: self.root,
            state: self.state.clone(),
            resource,
            generation,
            shared_name: if let Resource::SharedMap(id) = resource {
                s.shared_names
                    .iter()
                    .find(|(_, n)| **n == id)
                    .map(|(name, _)| name.clone())
            } else {
                None
            },
        })
    }

    fn observed(&self, resource: Resource) -> Option<Receipt> {
        let s = self.state.lock().expect("state");
        s.resources.get(&resource).map(|generation| Receipt {
            root: self.root,
            state: self.state.clone(),
            resource,
            generation: *generation,
            shared_name: if let Resource::SharedMap(id) = resource {
                s.shared_names
                    .iter()
                    .find(|(_, n)| **n == id)
                    .map(|(name, _)| name.clone())
            } else {
                None
            },
        })
    }

    fn validate(&self, w: &RuntimeWriter<'_>, r: &Receipt) -> Result<(), Error> {
        self.writer(w)?;
        if r.root != self.root
            || !Arc::ptr_eq(&r.state, &self.state)
            || self.state.lock().expect("state").resources.get(&r.resource) != Some(&r.generation)
        {
            return Err(error(
                ErrorKind::InvalidData,
                "foreign or stale kernel receipt",
            ));
        }
        Ok(())
    }

    fn loaded(&self, w: &RuntimeWriter<'_>, l: &Loaded) -> Result<(), Error> {
        self.writer(w)?;
        if l.root != self.root || !Arc::ptr_eq(&l.state, &self.state) {
            return Err(error(ErrorKind::InvalidData, "foreign live program"));
        }
        Ok(())
    }

    fn remove(&self, w: &RuntimeWriter<'_>, p: Point, r: Receipt) -> Removal<Receipt> {
        let result = (|| {
            self.validate(w, &r)?;
            self.enter(p)?;
            let mut s = self.state.lock().expect("state");
            match r.resource {
                Resource::Directory(id)
                    if s.map_names.iter().any(|((owner, _), map)| {
                        *owner == id && s.resources.contains_key(&Resource::Map(id, *map))
                    }) =>
                {
                    return Err(error(ErrorKind::InvalidData, "map directory is not empty"));
                }
                Resource::Revision(key, revision)
                    if s.extensions
                        .keys()
                        .any(|(k, r, _)| *k == key && *r == revision)
                        || s.dispatchers.contains_key(&(key, revision)) =>
                {
                    return Err(error(ErrorKind::InvalidData, "revision is not empty"));
                }
                Resource::Outer(id) | Resource::LiveOuter(id) => {
                    if let Some(l) = s.links.get_mut(&id) {
                        l.attached = false;
                    }
                }
                _ => {}
            }
            s.resources.remove(&r.resource);
            s.collect();
            Ok(())
        })();
        result.map_err(|cause| EffectFailure {
            cause,
            remaining: r,
        })
    }

    fn new_program(&self, name: &str, kind: &str, maps: &[MapPinName]) -> Loaded {
        self.new_program_with_maps(name, kind, maps, &BTreeMap::new())
    }

    fn new_program_with_maps(
        &self,
        name: &str,
        kind: &str,
        maps: &[MapPinName],
        reused: &BTreeMap<String, u32>,
    ) -> Loaded {
        let mut s = self.state.lock().expect("state");
        let id = s.id();
        let mut ids = Vec::new();
        for name in maps {
            let map = reused
                .get(name.as_str())
                .copied()
                .unwrap_or_else(|| s.id().get());
            s.maps.entry(map).or_insert(KernelMap {
                id: map,
                name: name.as_str().to_owned(),
                kind: "array".into(),
                key_size: 4,
                value_size: 8,
                max_entries: 1,
                flags: 0,
                btf_id: None,
                map_extra: None,
                memlock: None,
                frozen: false,
            });
            s.map_names.insert((id, name.as_str().to_owned()), map);
            ids.push(map);
        }
        s.programs.insert(
            id,
            Program {
                handles: 1,
                observation: KernelProgram {
                    id,
                    name: name.into(),
                    kind: kind.into(),
                    tag: "0000000000000000".into(),
                    loaded_at: None,
                    uid: None,
                    btf_id: None,
                    map_ids: Some(ids),
                    jited_size: 0,
                    xlated_size: 0,
                    verified_insns: 0,
                    memlock: None,
                    restricted: false,
                },
            },
        );
        Loaded {
            root: self.root,
            state: self.state.clone(),
            id,
            maps: maps.to_vec(),
        }
    }

    fn adopt(&self, w: &RuntimeWriter<'_>, id: NonZeroU32, kind: &str) -> Result<Loaded, Error> {
        self.writer(w)?;
        let mut s = self.state.lock().expect("state");
        if !s.resources.contains_key(&Resource::Program(id)) {
            return Err(error(ErrorKind::Missing, "program pin missing"));
        }
        let p = s
            .programs
            .get_mut(&id)
            .ok_or_else(|| error(ErrorKind::Missing, "program missing"))?;
        if p.observation.kind != kind {
            return Err(error(ErrorKind::InvalidData, "wrong program type"));
        }
        p.handles += 1;
        Ok(Loaded {
            root: self.root,
            state: self.state.clone(),
            id,
            maps: Vec::new(),
        })
    }
}

impl ObjectLoader for FakeKernel {
    fn validate_object(&self, bytes: &[u8], _spec: &ProgramSpec) -> Result<ObjectInfo, Error> {
        if bytes != b"fake object" && bytes != b"fake shared object" && bytes != b"fake shared pair"
        {
            return Err(error(ErrorKind::InvalidInput, "invalid fake object"));
        }
        Ok(ObjectInfo {
            license: "GPL".into(),
            maps: if bytes == b"fake shared pair" {
                vec![
                    "counter".parse().expect("map name"),
                    "second".parse().expect("map name"),
                ]
            } else {
                vec!["counter".parse().expect("map name")]
            },
            shared_maps: if bytes == b"fake shared pair" {
                vec![
                    "counter".parse().expect("map name"),
                    "second".parse().expect("map name"),
                ]
            } else if bytes == b"fake shared object" {
                vec!["counter".parse().expect("map name")]
            } else {
                Vec::new()
            },
        })
    }

    fn validate_globals(
        &self,
        _bytes: &[u8],
        _globals: &BTreeMap<String, Vec<u8>>,
    ) -> Result<(), Error> {
        Ok(())
    }
}

impl ProgramLoad for FakeKernel {
    type Prepared = RuntimeIdentity;
    type Loaded = Loaded;

    fn prepare_load(&self, w: &RuntimeWriter<'_>) -> Result<RuntimeIdentity, Error> {
        self.writer(w)?;
        self.enter(Point::Prepare)?;
        Ok(self.root)
    }

    fn load_program(
        &self,
        w: &RuntimeWriter<'_>,
        _bytes: &[u8],
        maps: &[MapPinName],
        _globals: &BTreeMap<String, Vec<u8>>,
        spec: &ProgramSpec,
    ) -> Result<Loaded, Error> {
        self.writer(w)?;
        self.enter(Point::Load)?;
        let kind = match spec {
            ProgramSpec::Tracepoint(_) => "tracepoint",
            ProgramSpec::Tcx(_) => "schedcls",
            ProgramSpec::Fentry { .. } | ProgramSpec::Fexit { .. } => "tracing",
            ProgramSpec::Lsm { .. } => "lsm",
            ProgramSpec::Kprobe(_)
            | ProgramSpec::Kretprobe(_)
            | ProgramSpec::Uprobe(_)
            | ProgramSpec::Uretprobe(_) => "kprobe",
            ProgramSpec::Xdp(_) | ProgramSpec::Tc(_) => "extension",
        };
        Ok(self.new_program(spec.name().as_str(), kind, maps))
    }

    fn prepare_maps(
        &self,
        w: &RuntimeWriter<'_>,
        _prepared: &RuntimeIdentity,
        _bytes: &[u8],
        shared: &[MapPinName],
        owner: Option<NonZeroU32>,
    ) -> Result<Vec<Receipt>, EffectFailure<Vec<Receipt>, Error>> {
        if shared.is_empty() || owner.is_some() {
            return Ok(Vec::new());
        }
        self.writer(w)
            .and_then(|()| self.enter(Point::PrepareMaps))
            .map_err(|cause| EffectFailure {
                cause,
                remaining: Vec::new(),
            })?;
        let mut acquired = Vec::new();
        for name in shared {
            if self
                .state
                .lock()
                .expect("state")
                .shared_names
                .contains_key(name.as_str())
            {
                continue;
            }
            let map = {
                let mut s = self.state.lock().expect("state");
                let id = s.id().get();
                s.maps.insert(
                    id,
                    KernelMap {
                        id,
                        name: name.as_str().to_owned(),
                        kind: "array".into(),
                        key_size: 4,
                        value_size: 8,
                        max_entries: 1,
                        flags: 0,
                        btf_id: None,
                        map_extra: None,
                        memlock: None,
                        frozen: false,
                    },
                );
                s.shared_names.insert(name.as_str().to_owned(), id);
                id
            };
            match self.acquire(w, Point::PinSharedMap, Resource::SharedMap(map)) {
                Ok(receipt) => acquired.push(receipt),
                Err(failure) => {
                    acquired.extend(failure.remaining);
                    self.state.lock().expect("state").collect();
                    return Err(EffectFailure {
                        cause: failure.cause,
                        remaining: acquired,
                    });
                }
            }
        }
        Ok(acquired)
    }

    #[allow(clippy::too_many_arguments)]
    fn load_program_with_maps(
        &self,
        w: &RuntimeWriter<'_>,
        bytes: &[u8],
        maps: &[MapPinName],
        globals: &BTreeMap<String, Vec<u8>>,
        spec: &ProgramSpec,
        owner: Option<NonZeroU32>,
        shared: &[MapPinName],
        _new_shared: &[Self::MapPin],
    ) -> Result<Loaded, Error> {
        if owner.is_none() && shared.is_empty() {
            return self.load_program(w, bytes, maps, globals, spec);
        }
        self.writer(w)?;
        self.enter(Point::Load)?;
        let reused = {
            let s = self.state.lock().expect("state");
            maps.iter()
                .filter(|name| owner.is_some() || shared.contains(name))
                .map(|name| {
                    let id = match owner {
                        Some(owner) => s.map_names.get(&(owner, name.as_str().to_owned())),
                        None => s.shared_names.get(name.as_str()),
                    }
                    .copied()
                    .ok_or_else(|| error(ErrorKind::Missing, "missing reused map"))?;
                    Ok((name.as_str().to_owned(), id))
                })
                .collect::<Result<BTreeMap<_, _>, Error>>()?
        };
        let kind = match spec {
            ProgramSpec::Kprobe(_)
            | ProgramSpec::Kretprobe(_)
            | ProgramSpec::Uprobe(_)
            | ProgramSpec::Uretprobe(_) => "kprobe",
            ProgramSpec::Tracepoint(_) => "tracepoint",
            ProgramSpec::Tcx(_) => "schedcls",
            ProgramSpec::Fentry { .. } | ProgramSpec::Fexit { .. } => "tracing",
            ProgramSpec::Lsm { .. } => "lsm",
            _ => "extension",
        };
        Ok(self.new_program_with_maps(spec.name().as_str(), kind, maps, &reused))
    }

    fn shared_map_names(
        &self,
        w: &RuntimeWriter<'_>,
        set: NonZeroU32,
    ) -> Result<Vec<MapPinName>, Error> {
        self.writer(w)?;
        let s = self.state.lock().expect("state");
        Ok(s.shared_names
            .iter()
            .filter(|(name, id)| s.map_names.get(&(set, (*name).clone())) == Some(*id))
            .map(|(name, _)| name.parse().expect("map name"))
            .collect())
    }

    fn map_names(l: &Loaded) -> &[MapPinName] {
        &l.maps
    }

    fn pin_program(
        &self,
        w: &RuntimeWriter<'_>,
        p: &RuntimeIdentity,
        l: &mut Loaded,
        _name: &Symbol,
    ) -> Acquisition<Receipt> {
        self.check_root(*p)
            .and_then(|()| self.loaded(w, l))
            .map_err(|cause| EffectFailure {
                cause,
                remaining: None,
            })?;
        self.acquire(w, Point::PinProgram, Resource::Program(l.id))
    }

    fn create_map_directory(
        &self,
        w: &RuntimeWriter<'_>,
        p: &RuntimeIdentity,
        id: NonZeroU32,
    ) -> Acquisition<Receipt> {
        self.check_root(*p).map_err(|cause| EffectFailure {
            cause,
            remaining: None,
        })?;
        self.acquire(w, Point::Directory, Resource::Directory(id))
    }

    fn pin_map(
        &self,
        w: &RuntimeWriter<'_>,
        l: &Loaded,
        d: &Receipt,
        name: &MapPinName,
    ) -> Acquisition<Receipt> {
        self.loaded(w, l)
            .and_then(|()| self.validate(w, d))
            .map_err(|cause| EffectFailure {
                cause,
                remaining: None,
            })?;
        assert_eq!(d.resource, Resource::Directory(l.id));
        let id = self.state.lock().expect("state").map_names[&(l.id, name.as_str().into())];
        self.acquire(w, Point::PinMap, Resource::Map(l.id, id))
    }
}

impl ProgramResources for FakeKernel {
    fn map_set(pin: &Receipt) -> Option<NonZeroU32> {
        if let Resource::Map(set, _) = pin.resource {
            Some(set)
        } else {
            None
        }
    }
    fn shared_map(pin: &Receipt) -> Option<&str> {
        pin.shared_name.as_deref()
    }
    fn directory_map_set(pin: &Receipt) -> Option<NonZeroU32> {
        if let Resource::Directory(set) = pin.resource {
            Some(set)
        } else {
            None
        }
    }
    fn observe_map_unload(
        &self,
        w: &RuntimeWriter<'_>,
        id: NonZeroU32,
        set: NonZeroU32,
        remove_maps: bool,
        shared: &[MapPinName],
    ) -> Result<UnloadArtifacts<Self>, Error> {
        self.writer(w)?;
        self.enter(Point::ObserveUnload)?;
        let (maps, shared_ids) = {
            let s = self.state.lock().expect("state");
            (
                s.map_names
                    .iter()
                    .filter(|((p, _), _)| *p == set)
                    .map(|(_, m)| *m)
                    .collect::<Vec<_>>(),
                shared
                    .iter()
                    .filter_map(|name| s.shared_names.get(name.as_str()).copied())
                    .collect::<Vec<_>>(),
            )
        };
        let mut pins: Vec<_> = if remove_maps {
            maps.into_iter()
                .filter_map(|map| self.observed(Resource::Map(set, map)))
                .collect()
        } else {
            Vec::new()
        };
        pins.extend(
            shared_ids
                .into_iter()
                .filter_map(|map| self.observed(Resource::SharedMap(map))),
        );
        Ok(UnloadArtifacts {
            program: self.observed(Resource::Program(id)),
            maps: pins,
            directory: if remove_maps {
                self.observed(Resource::Directory(set))
            } else {
                None
            },
            bytecode: w
                .observe_bytecode(id)
                .map_err(|e| Error::new(ErrorKind::Unavailable, "observe bytecode", e))?,
        })
    }

    fn validate_map(&self, w: &RuntimeWriter<'_>, pin: &Receipt) -> Result<(), Error> {
        self.validate(w, pin)
    }
    fn validate_map_directory(
        &self,
        w: &RuntimeWriter<'_>,
        directory: &Receipt,
    ) -> Result<(), Error> {
        self.validate(w, directory)
    }

    type ProgramPin = Receipt;
    type MapPin = Receipt;
    type MapDirectory = Receipt;
    fn program_id(p: &Receipt) -> NonZeroU32 {
        let Resource::Program(id) = p.resource else {
            unreachable!("program receipt")
        };
        id
    }

    fn remove_program(&self, w: &RuntimeWriter<'_>, r: Receipt) -> Removal<Receipt> {
        self.remove(w, Point::RemoveProgram, r)
    }

    fn remove_map(&self, w: &RuntimeWriter<'_>, r: Receipt) -> Removal<Receipt> {
        self.remove(w, Point::RemoveMap, r)
    }

    fn remove_map_directory(&self, w: &RuntimeWriter<'_>, r: Receipt) -> Removal<Receipt> {
        self.remove(w, Point::RemoveDirectory, r)
    }

    fn observe_unload(
        &self,
        w: &RuntimeWriter<'_>,
        id: NonZeroU32,
    ) -> Result<UnloadArtifacts<Self>, Error> {
        self.writer(w)?;
        self.enter(Point::ObserveUnload)?;
        let maps: Vec<_> = self
            .state
            .lock()
            .expect("state")
            .map_names
            .iter()
            .filter(|((p, _), _)| *p == id)
            .map(|(_, m)| *m)
            .collect();
        Ok(UnloadArtifacts {
            program: self.observed(Resource::Program(id)),
            maps: maps
                .into_iter()
                .filter_map(|map| self.observed(Resource::Map(id, map)))
                .collect(),
            directory: self.observed(Resource::Directory(id)),
            bytecode: w
                .observe_bytecode(id)
                .map_err(|e| Error::new(ErrorKind::Unavailable, "observe bytecode", e))?,
        })
    }
}

impl TracepointLinks for FakeKernel {
    type PreparedTracepoint = Loaded;
    type LiveTracepoint = Live;
    type LinkPin = Receipt;

    fn prepare_tracepoint(&self, w: &RuntimeWriter<'_>, id: NonZeroU32) -> Result<Loaded, Error> {
        self.enter(Point::PrepareLink)?;
        self.adopt(w, id, "tracepoint")
    }

    fn attach_tracepoint(
        &self,
        w: &RuntimeWriter<'_>,
        p: Loaded,
        _target: &Tracepoint,
    ) -> Result<Live, Error> {
        self.loaded(w, &p)?;
        self.enter(Point::Attach)?;
        let mut s = self.state.lock().expect("state");
        let id = s.id();
        s.links.insert(
            id,
            Link {
                observation: KernelLink {
                    id,
                    program_id: p.id,
                    details: KernelLinkDetails::PerfEvent,
                },
                handles: 1,
                attached: true,
            },
        );
        drop(s);
        Ok(Live {
            receipt: Receipt {
                root: self.root,
                state: self.state.clone(),
                resource: Resource::Link(id),
                generation: 0,
                shared_name: None,
            },
        })
    }

    fn pin_tracepoint(
        &self,
        w: &RuntimeWriter<'_>,
        live: Live,
        id: NonZeroU64,
    ) -> Acquisition<Receipt> {
        if live.receipt.root != self.root || !Arc::ptr_eq(&live.receipt.state, &self.state) {
            return Err(EffectFailure {
                cause: error(ErrorKind::InvalidData, "foreign live link"),
                remaining: None,
            });
        }
        let Resource::Link(kernel) = live.receipt.resource else {
            unreachable!("link")
        };
        let result = self.acquire(w, Point::PinLink, Resource::Link(kernel));
        if result.is_ok() || result.as_ref().err().is_some_and(|e| e.remaining.is_some()) {
            let mut state = self.state.lock().expect("state");
            if matches!(
                state.links[&kernel].observation.details,
                KernelLinkDetails::Tcx { .. }
            ) {
                let key = *state
                    .tcx_chains
                    .iter()
                    .find(|(_, chain)| chain.contains(&kernel))
                    .expect("TCX attach point")
                    .0;
                let program = state.links[&kernel].observation.program_id;
                state.tcx_pins.insert((key, program), kernel);
            } else {
                state.tracepoint_pins.insert(id, kernel);
            }
        }
        result
    }

    fn link_id(p: &Receipt) -> NonZeroU32 {
        let Resource::Link(id) = p.resource else {
            unreachable!("link receipt")
        };
        id
    }

    fn observe_tcx_pin(
        &self,
        w: &RuntimeWriter<'_>,
        target: &TcxLink,
        program: NonZeroU32,
        kernel: Option<NonZeroU32>,
    ) -> Result<Option<Receipt>, Error> {
        self.writer(w)?;
        let s = self.state.lock().expect("state");
        let Some(found) = s.tcx_pins.get(&(target.key, program)).copied() else {
            return Ok(None);
        };
        if kernel.is_some_and(|k| k != found) || s.links[&found].observation.program_id != program {
            return Err(error(ErrorKind::InvalidData, "TCX pin mismatch"));
        }
        drop(s);
        Ok(self.observed(Resource::Link(found)))
    }

    fn observe_tracing_pin(
        &self,
        w: &RuntimeWriter<'_>,
        id: NonZeroU64,
        program: NonZeroU32,
        kernel: Option<NonZeroU32>,
        kind: TracingKind,
    ) -> Result<Option<Receipt>, Error> {
        self.adopt_standalone_pin(w, id, program, kernel, Some(kind))
    }

    fn observe_link_pin(
        &self,
        w: &RuntimeWriter<'_>,
        id: NonZeroU64,
        program: NonZeroU32,
        kernel: Option<NonZeroU32>,
    ) -> Result<Option<Receipt>, Error> {
        self.adopt_standalone_pin(w, id, program, kernel, None)
    }

    fn release_tracepoint(&self, w: &RuntimeWriter<'_>, live: Live) -> Removal<Live> {
        let result = self.writer(w).and_then(|()| {
            if !Arc::ptr_eq(&self.state, &live.receipt.state) {
                return Err(error(ErrorKind::InvalidData, "foreign live link"));
            }
            self.enter(Point::Release)
        });
        result.map_err(|cause| EffectFailure {
            cause,
            remaining: live,
        })
    }

    fn remove_link(&self, w: &RuntimeWriter<'_>, r: Receipt) -> Removal<Receipt> {
        self.remove(w, Point::RemoveLink, r)
    }
}

impl ProgramObservations for FakeKernel {
    fn program(&self, id: NonZeroU32) -> Result<(KernelProgram, Option<ProgramStats>), Error> {
        self.enter(Point::ObserveProgram)?;
        self.state
            .lock()
            .expect("state")
            .programs
            .get(&id)
            .map(|p| (p.observation.clone(), None))
            .ok_or_else(|| error(ErrorKind::Missing, "missing program"))
    }

    fn map(&self, id: u32) -> Result<KernelMap, Error> {
        self.state
            .lock()
            .expect("state")
            .maps
            .get(&id)
            .cloned()
            .ok_or_else(|| error(ErrorKind::Missing, "missing map"))
    }

    fn map_pins(
        &self,
        runtime: &RuntimeDirectory,
        id: NonZeroU32,
    ) -> Result<Vec<bpfman_fs::ObservedMapPin>, Error> {
        self.check_root(runtime.identity().expect("root"))?;
        let s = self.state.lock().expect("state");
        Ok(s.map_names
            .iter()
            .filter(|((p, _), m)| *p == id && s.resources.contains_key(&Resource::Map(id, **m)))
            .map(|((_, name), id)| bpfman_fs::ObservedMapPin {
                name: name.parse().expect("map name"),
                id: *id,
            })
            .collect())
    }
}

impl LinkObservations for FakeKernel {
    fn link_owner(&self, id: NonZeroU32) -> Result<Option<NonZeroU32>, Error> {
        self.tracepoint_link(id).map(|link| Some(link.program_id))
    }

    fn tcx_link(&self, id: NonZeroU32) -> Result<KernelLink, Error> {
        self.tracepoint_link(id)
    }

    fn tcx_pin(
        &self,
        runtime: &RuntimeDirectory,
        target: &TcxLink,
        program: NonZeroU32,
    ) -> Result<Option<KernelLink>, Error> {
        self.check_root(runtime.identity().expect("root"))?;
        let state = self.state.lock().expect("state");
        Ok(state
            .tcx_pins
            .get(&(target.key, program))
            .map(|id| state.links[id].observation.clone()))
    }

    fn tracepoint_link(&self, id: NonZeroU32) -> Result<KernelLink, Error> {
        self.state
            .lock()
            .expect("state")
            .links
            .get(&id)
            .map(|l| l.observation.clone())
            .ok_or_else(|| error(ErrorKind::Missing, "missing link"))
    }

    fn extension_link(&self, id: NonZeroU32) -> Result<KernelLink, Error> {
        self.tracepoint_link(id)
    }

    fn tracing_pin(
        &self,
        runtime: &RuntimeDirectory,
        id: NonZeroU64,
        _kind: TracingKind,
    ) -> Result<Option<KernelLink>, Error> {
        self.tracepoint_pin(runtime, id)
    }

    fn tracepoint_pin(
        &self,
        runtime: &RuntimeDirectory,
        id: NonZeroU64,
    ) -> Result<Option<KernelLink>, Error> {
        self.check_root(runtime.identity().expect("root"))?;
        let s = self.state.lock().expect("state");
        Ok(s.tracepoint_pins
            .get(&id)
            .map(|id| s.links[id].observation.clone()))
    }

    fn tc_pin(
        &self,
        runtime: &RuntimeDirectory,
        details: &TcLink,
    ) -> Result<Option<KernelLink>, Error> {
        self.check_root(runtime.identity().expect("root"))?;
        let s = self.state.lock().expect("state");
        Ok(s.resources
            .keys()
            .filter_map(|r| match r {
                Resource::TcStage(key, dispatcher, link)
                    if *key == details.key && *dispatcher == details.dispatcher_id =>
                {
                    s.links.get(link).map(|l| l.observation.clone())
                }
                _ => None,
            })
            .nth(details.slot.index()))
    }

    fn extension_pin(
        &self,
        runtime: &RuntimeDirectory,
        link: &XdpLink,
    ) -> Result<Option<KernelLink>, Error> {
        self.check_root(runtime.identity().expect("root"))?;
        let s = self.state.lock().expect("state");
        Ok(s.extensions
            .get(&(link.key, link.revision, link.slot))
            .map(|id| s.links[id].observation.clone()))
    }
}

impl XdpLifecycle for FakeKernel {
    type PreparedXdp = PreparedXdp;
    type Dispatcher = Loaded;
    type Outer = Receipt;
    type Extension = Receipt;
    type DispatcherPin = Receipt;
    type Revision = Receipt;

    fn prepare_xdp(
        &self,
        w: &RuntimeWriter<'_>,
        program: NonZeroU32,
        interface: &InterfaceName,
        netns: &bpfman_model::NetworkNamespace,
    ) -> Result<(XdpKey, PreparedXdp), Error> {
        self.enter(Point::PrepareXdp)?;
        let nsid = match netns.as_str() {
            "" => NonZeroU64::MIN,
            "/fake/netns/a" => NonZeroU64::new(2).expect("namespace"),
            "/fake/netns/b" => NonZeroU64::new(3).expect("namespace"),
            _ => return Err(error(ErrorKind::Missing, "missing namespace")),
        };
        let ifindex = match interface.as_str() {
            "fake0" => NonZeroU32::MIN,
            "fake1" => NonZeroU32::new(2).expect("interface index"),
            _ => return Err(error(ErrorKind::Missing, "missing interface")),
        };
        let extension = self.adopt(w, program, "extension")?;
        let key = XdpKey { nsid, ifindex };
        Ok((key, PreparedXdp { extension, key }))
    }

    fn xdp_frags(&self, _: &RuntimeWriter<'_>, _: NonZeroU32, _: &Symbol) -> Result<bool, Error> {
        Ok(false)
    }

    fn load_dispatcher(&self, _config: &XdpConfig) -> Result<Loaded, Error> {
        self.enter(Point::LoadDispatcher)?;
        Ok(self.new_program("xdp_dispatcher", "xdp", &[]))
    }

    fn create_revision(&self, w: &RuntimeWriter<'_>, p: &PreparedXdp) -> Acquisition<Receipt> {
        self.create_revision_at(w, p, NonZeroU32::MIN)
    }

    fn pin_dispatcher(
        &self,
        w: &RuntimeWriter<'_>,
        r: &Receipt,
        d: &mut Loaded,
    ) -> Acquisition<Receipt> {
        self.loaded(w, d)
            .and_then(|()| self.validate(w, r))
            .map_err(|cause| EffectFailure {
                cause,
                remaining: None,
            })?;
        let Resource::Revision(key, revision) = r.resource else {
            unreachable!("revision");
        };
        let result = self.acquire(w, Point::PinDispatcher, Resource::Dispatcher(d.id));
        if result.is_ok() || result.as_ref().is_err_and(|f| f.remaining.is_some()) {
            self.state
                .lock()
                .expect("state")
                .dispatchers
                .insert((key, revision), d.id);
        }
        result
    }

    fn pin_extension(
        &self,
        w: &RuntimeWriter<'_>,
        p: &mut PreparedXdp,
        r: &Receipt,
        d: &Loaded,
    ) -> Acquisition<Receipt> {
        self.pin_extension_at(w, p, r, d, XdpSlot::FIRST)
    }

    fn pin_outer(
        &self,
        w: &RuntimeWriter<'_>,
        p: &PreparedXdp,
        d: &Loaded,
        _mode: bpfman_model::XdpMode,
    ) -> Acquisition<Receipt> {
        let fail = |cause| EffectFailure {
            cause,
            remaining: None,
        };
        self.loaded(w, &p.extension)
            .and_then(|()| self.loaded(w, d))
            .map_err(fail)?;
        self.enter(Point::Outer).map_err(fail)?;
        let mut s = self.state.lock().expect("state");
        if s.outers.contains_key(&p.key) {
            return Err(fail(error(ErrorKind::InvalidData, "occupied interface")));
        }
        let id = s.id();
        // The outer's membership and synchronous detach are modeled separately
        // from its diagnostic link kind (public views expose member links only).
        s.links.insert(
            id,
            Link {
                observation: KernelLink {
                    id,
                    program_id: d.id,
                    details: KernelLinkDetails::PerfEvent,
                },
                handles: 0,
                attached: true,
            },
        );
        s.outers.insert(p.key, id);
        drop(s);
        if self.state.lock().expect("state").fault.get(&Point::Outer) == Some(&Phase::After) {
            self.state
                .lock()
                .expect("state")
                .links
                .get_mut(&id)
                .expect("outer")
                .handles = 1;
            let receipt = self.insert(Resource::LiveOuter(id)).map_err(fail)?;
            self.after(Point::Outer, receipt)
        } else {
            self.insert(Resource::Outer(id)).map_err(fail)
        }
    }

    fn dispatcher_id(r: &Receipt) -> NonZeroU32 {
        let Resource::Dispatcher(id) = r.resource else {
            unreachable!("dispatcher")
        };
        id
    }

    fn extension_id(r: &Receipt) -> NonZeroU32 {
        let Resource::Extension(id) = r.resource else {
            unreachable!("extension")
        };
        id
    }

    fn outer_id(r: &Receipt) -> Result<NonZeroU32, Error> {
        let Resource::Outer(id) = r.resource else {
            return Err(error(ErrorKind::InvalidData, "outer"));
        };
        Ok(id)
    }

    fn observe_xdp(
        &self,
        w: &RuntimeWriter<'_>,
        snapshot: &XdpSnapshot,
    ) -> Result<XdpArtifacts<Self>, Error> {
        self.writer(w)?;
        self.enter(Point::ObserveXdp)?;
        let LinkState::Attached { kernel_id } = snapshot.member.state else {
            return Err(error(ErrorKind::InvalidData, "uncommitted XDP link"));
        };
        let s = self.state.lock().expect("state");
        if let Some(link) = s.links.get(&kernel_id) {
            if link.observation.program_id != snapshot.member.program_id
                || !matches!(link.observation.details,KernelLinkDetails::Tracing { target_obj_id,.. } if target_obj_id==snapshot.details.dispatcher_id.get())
            {
                return Err(error(ErrorKind::InvalidData, "extension target changed"));
            }
        }
        if let Some(link) = s.links.get(&snapshot.outer_link_id) {
            if link.observation.program_id != snapshot.details.dispatcher_id {
                return Err(error(ErrorKind::InvalidData, "outer target changed"));
            }
        }
        drop(s);
        Ok(XdpArtifacts {
            outer: self.observed(Resource::Outer(snapshot.outer_link_id)),
            extension: self.observed(Resource::Extension(kernel_id)),
            program: self.observed(Resource::Dispatcher(snapshot.details.dispatcher_id)),
            directory: self.observed(Resource::Revision(
                snapshot.details.key,
                snapshot.details.revision,
            )),
        })
    }

    fn remove_outer(&self, w: &RuntimeWriter<'_>, r: Receipt) -> Removal<Receipt> {
        self.remove(w, Point::RemoveOuter, r)
    }

    fn remove_extension(&self, w: &RuntimeWriter<'_>, r: Receipt) -> Removal<Receipt> {
        self.remove(w, Point::RemoveExtension, r)
    }

    fn remove_dispatcher(&self, w: &RuntimeWriter<'_>, r: Receipt) -> Removal<Receipt> {
        self.remove(w, Point::RemoveDispatcher, r)
    }

    fn remove_revision(&self, w: &RuntimeWriter<'_>, r: Receipt) -> Removal<Receipt> {
        self.remove(w, Point::RemoveRevision, r)
    }
}

pub(super) struct Switch {
    root: RuntimeIdentity,
    state: Arc<Mutex<State>>,
    outer: NonZeroU32,
    generation: u64,
    old: Loaded,
    new: Loaded,
}

impl XdpReplacement for FakeKernel {
    type Switch = Switch;

    fn validate_prepared_xdp(&self, w: &RuntimeWriter<'_>, p: &PreparedXdp) -> Result<(), Error> {
        self.loaded(w, &p.extension)
    }

    fn load_revision(&self, _config: &XdpConfig) -> Result<Loaded, Error> {
        self.load_dispatcher(&XdpConfig::single(XdpProceedOn::default()))
    }

    fn create_revision_at(
        &self,
        w: &RuntimeWriter<'_>,
        p: &PreparedXdp,
        revision: NonZeroU32,
    ) -> Acquisition<Receipt> {
        self.loaded(w, &p.extension)
            .map_err(|cause| EffectFailure {
                cause,
                remaining: None,
            })?;
        self.acquire(w, Point::Revision, Resource::Revision(p.key, revision))
    }

    fn pin_extension_at(
        &self,
        w: &RuntimeWriter<'_>,
        p: &mut PreparedXdp,
        r: &Receipt,
        d: &Loaded,
        slot: XdpSlot,
    ) -> Acquisition<Receipt> {
        let fail = |cause| EffectFailure {
            cause,
            remaining: None,
        };
        self.loaded(w, &p.extension)
            .and_then(|()| self.loaded(w, d))
            .and_then(|()| self.validate(w, r))
            .map_err(fail)?;
        self.enter(Point::Extension).map_err(fail)?;
        let mut s = self.state.lock().expect("state");
        let id = s.id();
        s.links.insert(
            id,
            Link {
                observation: KernelLink {
                    id,
                    program_id: p.extension.id,
                    details: KernelLinkDetails::Tracing {
                        attach_type: 0,
                        target_obj_id: d.id.get(),
                        target_btf_id: slot.index() as u32 + 1,
                    },
                },
                handles: 0,
                attached: true,
            },
        );
        let Resource::Revision(key, revision) = r.resource else {
            unreachable!("revision");
        };
        if key != p.key || s.extensions.contains_key(&(key, revision, slot)) {
            return Err(fail(error(
                ErrorKind::InvalidData,
                "occupied extension slot",
            )));
        }
        s.extensions.insert((key, revision, slot), id);
        drop(s);
        let receipt = self.insert(Resource::Extension(id)).map_err(fail)?;
        self.after(Point::Extension, receipt)
    }

    fn observe_dispatcher(
        &self,
        w: &RuntimeWriter<'_>,
        snapshot: &XdpDispatcherSnapshot,
    ) -> Result<XdpDispatcherArtifacts<Self>, Error> {
        let mut members = snapshot.members().iter();
        let first = self.observe_xdp(w, members.next().expect("nonempty snapshot"))?;
        let mut extensions: Vec<_> = first.extension.into_iter().collect();
        for member in members {
            extensions.extend(self.observe_xdp(w, member)?.extension);
        }
        Ok(XdpDispatcherArtifacts {
            outer: first.outer,
            extensions,
            program: first.program,
            directory: first.directory,
        })
    }

    fn switch_dispatcher(
        &self,
        w: &RuntimeWriter<'_>,
        outer: &Receipt,
        old: &Receipt,
        new: &Receipt,
    ) -> Acquisition<Switch> {
        let fail = |cause| EffectFailure {
            cause,
            remaining: None,
        };
        self.validate(w, outer)
            .and_then(|()| self.validate(w, old))
            .and_then(|()| self.validate(w, new))
            .map_err(fail)?;
        self.enter(Point::Switch).map_err(fail)?;
        let id = Self::outer_id(outer).map_err(fail)?;
        let old_id = Self::dispatcher_id(old);
        let new_id = Self::dispatcher_id(new);
        let mut s = self.state.lock().expect("state");
        let link = s.links.get_mut(&id).expect("outer");
        if !link.attached || link.observation.program_id != old_id {
            return Err(fail(error(
                ErrorKind::InvalidData,
                "unexpected live target",
            )));
        }
        link.observation.program_id = new_id;
        for id in [old_id, new_id] {
            s.programs.get_mut(&id).expect("target").handles += 1;
        }
        drop(s);
        let loaded = |id| Loaded {
            root: self.root,
            state: self.state.clone(),
            id,
            maps: Vec::new(),
        };
        self.after(
            Point::Switch,
            Switch {
                root: self.root,
                state: self.state.clone(),
                outer: id,
                generation: outer.generation,
                old: loaded(old_id),
                new: loaded(new_id),
            },
        )
    }

    fn restore_dispatcher(&self, w: &RuntimeWriter<'_>, r: Switch) -> Removal<Switch> {
        let result = (|| {
            self.writer(w)?;
            self.enter(Point::Restore)?;
            let mut s = self.state.lock().expect("state");
            if r.root != self.root
                || !Arc::ptr_eq(&r.state, &self.state)
                || s.resources.get(&Resource::Outer(r.outer)) != Some(&r.generation)
            {
                return Err(error(ErrorKind::InvalidData, "foreign switch evidence"));
            }
            let link = s.links.get_mut(&r.outer).expect("outer");
            if !link.attached || ![r.old.id, r.new.id].contains(&link.observation.program_id) {
                return Err(error(ErrorKind::InvalidData, "unexpected live target"));
            }
            link.observation.program_id = r.old.id;
            if s.fault.get(&Point::Restore) == Some(&Phase::After) {
                return Err(error(ErrorKind::Unavailable, "post-restore observation"));
            }
            Ok(())
        })();
        result.map_err(|cause| EffectFailure {
            cause,
            remaining: r,
        })
    }
}

pub(super) struct TcSwitch {
    old: Receipt,
    current: Receipt,
}

// The fake models owned TC stage/filter generations and EXT target lifetimes.
// Qdisc and netlink identity guarantees remain real-kernel acceptance tests.
impl TcLifecycle for FakeKernel {
    type Prepared = PreparedTc;
    type Stage = Vec<Receipt>;
    type Orphan = (NonZeroU64, Vec<Receipt>);
    type Filter = Receipt;
    type Switch = TcSwitch;

    fn prepare_tc(
        &self,
        w: &RuntimeWriter<'_>,
        program: NonZeroU32,
        interface: &InterfaceName,
        netns: &NetworkNamespace,
        direction: TcDirection,
    ) -> Result<(TcKey, PreparedTc), Error> {
        self.enter(Point::PrepareTc)?;
        let (key, prepared) = self.prepare_xdp(w, program, interface, netns)?;
        let key = TcKey::new(key, direction);
        Ok((
            key,
            PreparedTc {
                key,
                extension: prepared.extension,
            },
        ))
    }

    fn stage_tc_revision(
        &self,
        w: &RuntimeWriter<'_>,
        prepared: Vec<PreparedTc>,
        _: NonZeroU32,
        actions: &[TcProceedOn],
        _: bool,
    ) -> Acquisition<Vec<Receipt>> {
        let fail = |cause| EffectFailure {
            cause,
            remaining: None,
        };
        if prepared.len() != actions.len() || prepared.is_empty() || prepared.len() > 10 {
            return Err(fail(error(ErrorKind::InvalidData, "TC member count")));
        }
        for p in &prepared {
            self.loaded(w, &p.extension).map_err(fail)?;
        }
        self.enter(Point::StageTc).map_err(fail)?;
        let dispatcher = self.new_program("tc_dispatcher", "sched_cls", &[]);
        let key = prepared[0].key;
        let mut result = Vec::new();
        for p in prepared {
            assert_eq!(p.key, key);
            let mut s = self.state.lock().expect("state");
            let link_id = s.id();
            s.links.insert(
                link_id,
                Link {
                    observation: KernelLink {
                        id: link_id,
                        program_id: p.extension.id,
                        details: KernelLinkDetails::Tracing {
                            attach_type: 0,
                            target_obj_id: dispatcher.id.get(),
                            target_btf_id: 1,
                        },
                    },
                    handles: 0,
                    attached: true,
                },
            );
            drop(s);
            result.push(
                self.insert(Resource::TcStage(key, dispatcher.id, link_id))
                    .map_err(fail)?,
            );
        }
        self.after(Point::StageTc, result)
    }

    fn tc_revision_ids(stage: &Vec<Receipt>) -> Result<(NonZeroU32, Vec<NonZeroU32>), Error> {
        let (id, _) = Self::tc_ids(stage)?;
        let links = stage
            .iter()
            .map(|r| match r.resource {
                Resource::TcStage(_, _, link) => Ok(link),
                _ => Err(error(ErrorKind::InvalidData, "TC stage")),
            })
            .collect::<Result<_, _>>()?;
        Ok((id, links))
    }

    fn tc_clsact_owned(&self, w: &RuntimeWriter<'_>, stage: &Vec<Receipt>) -> Result<bool, Error> {
        for r in stage {
            self.validate(w, r)?;
        }
        Ok(true)
    }

    fn attach_tc_filter(
        &self,
        w: &RuntimeWriter<'_>,
        stage: &Vec<Receipt>,
    ) -> Acquisition<Receipt> {
        let stage = stage.first().expect("stage");
        let fail = |cause| EffectFailure {
            cause,
            remaining: None,
        };
        self.validate(w, stage).map_err(fail)?;
        let Resource::TcStage(key, dispatcher, _) = stage.resource else {
            unreachable!("TC stage");
        };
        if self
            .state
            .lock()
            .expect("state")
            .resources
            .keys()
            .any(|r| matches!(r, Resource::TcFilter(k, _, _) if *k == key))
        {
            return Err(fail(error(ErrorKind::InvalidData, "occupied TC filter")));
        }
        let handle = self.state.lock().expect("state").id();
        self.acquire(
            w,
            Point::FilterTc,
            Resource::TcFilter(key, dispatcher, handle),
        )
    }

    fn tc_ids(stage: &Vec<Receipt>) -> Result<(NonZeroU32, NonZeroU32), Error> {
        let stage = stage
            .first()
            .ok_or_else(|| error(ErrorKind::InvalidData, "empty TC stage"))?;
        let Resource::TcStage(_, dispatcher, link) = stage.resource else {
            return Err(error(ErrorKind::InvalidData, "TC stage"));
        };
        Ok((dispatcher, link))
    }

    fn tc_filter(filter: &Receipt) -> Result<(u16, NonZeroU32), Error> {
        let Resource::TcFilter(_, _, handle) = filter.resource else {
            return Err(error(ErrorKind::InvalidData, "TC filter"));
        };
        Ok((50, handle))
    }

    fn observe_tc(
        &self,
        w: &RuntimeWriter<'_>,
        snapshot: &TcSnapshot,
    ) -> Result<(Vec<Receipt>, Receipt), Error> {
        self.observe_tc_dispatcher(
            w,
            &TcDispatcherSnapshot::new(vec![snapshot.clone()]).expect("snapshot"),
        )
    }

    fn observe_tc_dispatcher(
        &self,
        w: &RuntimeWriter<'_>,
        snapshot: &TcDispatcherSnapshot,
    ) -> Result<(Vec<Receipt>, Receipt), Error> {
        self.writer(w)?;
        self.enter(Point::ObserveTc)?;
        let d = &snapshot.members()[0].details;
        let filter = self
            .observed(Resource::TcFilter(d.key, d.dispatcher_id, d.filter_handle))
            .ok_or_else(|| error(ErrorKind::Missing, "TC filter missing"))?;
        let mut stage = Vec::new();
        for member in snapshot.members() {
            let LinkState::Attached { kernel_id } = member.member.state else {
                return Err(error(ErrorKind::InvalidData, "pending TC link"));
            };
            stage.push(
                self.observed(Resource::TcStage(d.key, d.dispatcher_id, kernel_id))
                    .ok_or_else(|| error(ErrorKind::Missing, "TC stage missing"))?,
            );
            let s = self.state.lock().expect("state");
            if s.links[&kernel_id].observation.program_id != member.member.program_id {
                return Err(error(ErrorKind::InvalidData, "TC member changed"));
            }
        }
        Ok((stage, filter))
    }

    fn observe_tc_removal(
        &self,
        w: &RuntimeWriter<'_>,
        snapshot: &TcDispatcherSnapshot,
    ) -> Result<TcRemoval<Self>, Error> {
        let d = &snapshot.members()[0].details;
        if !d.netns.as_str().is_empty()
            && self
                .state
                .lock()
                .expect("state")
                .missing_tc_namespaces
                .contains(&d.key.nsid)
        {
            self.writer(w)?;
            self.enter(Point::ObserveTc)?;
            let mut stage = Vec::new();
            for member in snapshot.members() {
                let LinkState::Attached { kernel_id } = member.member.state else {
                    return Err(error(ErrorKind::InvalidData, "pending TC link"));
                };
                stage.push(
                    self.observed(Resource::TcStage(d.key, d.dispatcher_id, kernel_id))
                        .ok_or_else(|| error(ErrorKind::Missing, "TC stage missing"))?,
                );
                if self.state.lock().expect("state").links[&kernel_id]
                    .observation
                    .program_id
                    != member.member.program_id
                {
                    return Err(error(ErrorKind::InvalidData, "TC member changed"));
                }
            }
            Ok(TcRemoval::Orphan((d.key.nsid, stage)))
        } else {
            self.observe_tc_dispatcher(w, snapshot)
                .map(|(s, f)| TcRemoval::Live(s, f))
        }
    }

    fn remove_tc_orphan(
        &self,
        w: &RuntimeWriter<'_>,
        orphan: Self::Orphan,
    ) -> Removal<Self::Orphan> {
        if !self
            .state
            .lock()
            .expect("state")
            .missing_tc_namespaces
            .contains(&orphan.0)
        {
            return Err(EffectFailure {
                cause: error(ErrorKind::InvalidData, "TC namespace selector reappeared"),
                remaining: orphan,
            });
        }
        self.remove_tc_stage(w, orphan.1)
            .map_err(|f| EffectFailure {
                cause: f.cause,
                remaining: (orphan.0, f.remaining),
            })
    }

    fn switch_tc(
        &self,
        w: &RuntimeWriter<'_>,
        filter: &Receipt,
        old: &Vec<Receipt>,
        new: &Vec<Receipt>,
    ) -> Acquisition<TcSwitch> {
        let fail = |cause| EffectFailure {
            cause,
            remaining: None,
        };
        self.validate(w, filter).map_err(fail)?;
        for r in old.iter().chain(new) {
            self.validate(w, r).map_err(fail)?;
        }
        self.enter(Point::SwitchTc).map_err(fail)?;
        let Resource::TcFilter(key, _, handle) = filter.resource else {
            unreachable!("filter");
        };
        let old = self.observed(filter.resource).expect("old filter");
        self.state
            .lock()
            .expect("state")
            .resources
            .remove(&old.resource);
        let current = self
            .insert(Resource::TcFilter(
                key,
                Self::tc_ids(new).map_err(fail)?.0,
                handle,
            ))
            .map_err(fail)?;
        self.after(Point::SwitchTc, TcSwitch { old, current })
    }

    fn restore_tc(&self, w: &RuntimeWriter<'_>, receipt: TcSwitch) -> Removal<TcSwitch> {
        let result = (|| {
            self.validate(w, &receipt.current)?;
            self.enter(Point::RestoreTc)?;
            let mut s = self.state.lock().expect("state");
            s.resources.remove(&receipt.current.resource);
            s.resources
                .insert(receipt.old.resource, receipt.old.generation);
            Ok(())
        })();
        result.map_err(|cause| EffectFailure {
            cause,
            remaining: receipt,
        })
    }

    fn remove_tc_filter(&self, w: &RuntimeWriter<'_>, filter: Receipt) -> Removal<Receipt> {
        self.remove(w, Point::RemoveTcFilter, filter)
    }

    fn remove_tc_stage(
        &self,
        w: &RuntimeWriter<'_>,
        mut stage: Vec<Receipt>,
    ) -> Removal<Vec<Receipt>> {
        let result = (|| {
            for r in &stage {
                self.validate(w, r)?;
            }
            for r in &stage {
                if let Resource::TcStage(key, dispatcher, _) = r.resource {
                    if self.state.lock().expect("state").resources.keys().any(|r| matches!(r,Resource::TcFilter(k,id,_) if *k == key && *id == dispatcher)) { return Err(error(ErrorKind::InvalidData,"TC dispatcher still active")); }
                }
            }
            self.enter(Point::RemoveTcStage)?;
            for r in stage.drain(..) {
                self.state
                    .lock()
                    .expect("state")
                    .resources
                    .remove(&r.resource);
            }
            self.state.lock().expect("state").collect();
            Ok(())
        })();
        result.map_err(|cause| EffectFailure {
            cause,
            remaining: stage,
        })
    }
}

pub(super) struct PreparedTcx {
    program: Loaded,
    target: TcxLink,
}

impl FakeKernel {
    pub(super) fn tcx_programs(&self, key: TcKey) -> Vec<NonZeroU32> {
        let state = self.state.lock().expect("state");
        state
            .tcx_chains
            .get(&key)
            .into_iter()
            .flatten()
            .map(|id| state.links[id].observation.program_id)
            .collect()
    }
}

impl TcxLinks for FakeKernel {
    type PreparedTcx = PreparedTcx;

    fn prepare_tcx(
        &self,
        w: &RuntimeWriter<'_>,
        program: NonZeroU32,
        interface: &InterfaceName,
        netns: &NetworkNamespace,
        direction: TcDirection,
        priority: u32,
    ) -> Result<(TcxLink, PreparedTcx), Error> {
        self.enter(Point::PrepareLink)?;
        let nsid = match netns.as_str() {
            "" => NonZeroU64::MIN,
            "/fake/netns/a" => NonZeroU64::new(2).expect("namespace"),
            "/fake/netns/b" => NonZeroU64::new(3).expect("namespace"),
            _ => return Err(error(ErrorKind::Missing, "namespace")),
        };
        let ifindex = match interface.as_str() {
            "fake0" => NonZeroU32::MIN,
            "fake1" => NonZeroU32::new(2).expect("interface"),
            _ => return Err(error(ErrorKind::Missing, "interface")),
        };
        let target = TcxLink {
            key: TcKey {
                nsid,
                ifindex,
                direction,
            },
            interface: interface.clone(),
            netns: netns.clone(),
            priority,
            position: 0,
        };
        Ok((
            target.clone(),
            PreparedTcx {
                program: self.adopt(w, program, "schedcls")?,
                target,
            },
        ))
    }

    fn attach_tcx(
        &self,
        w: &RuntimeWriter<'_>,
        prepared: PreparedTcx,
        order: TcxOrder,
    ) -> Result<Live, Error> {
        self.loaded(w, &prepared.program)?;
        self.enter(Point::Attach)?;
        let mut state = self.state.lock().expect("state");
        let ids = state
            .tcx_chains
            .get(&prepared.target.key)
            .cloned()
            .unwrap_or_default();
        if ids
            .iter()
            .any(|id| state.links[id].observation.program_id == prepared.program.id)
        {
            return Err(error(ErrorKind::InvalidData, "duplicate TCX attachment"));
        }
        let position = match order {
            TcxOrder::First => 0,
            TcxOrder::Before(anchor) | TcxOrder::After(anchor) => {
                let pos = ids
                    .iter()
                    .position(|id| state.links[id].observation.program_id == anchor)
                    .ok_or_else(|| error(ErrorKind::Missing, "TCX anchor"))?;
                pos + usize::from(matches!(order, TcxOrder::After(_)))
            }
        };
        let id = state.id();
        state.links.insert(
            id,
            Link {
                observation: KernelLink {
                    id,
                    program_id: prepared.program.id,
                    details: KernelLinkDetails::Tcx {
                        ifindex: prepared.target.key.ifindex.get(),
                        direction: prepared.target.key.direction,
                    },
                },
                handles: 1,
                attached: true,
            },
        );
        state
            .tcx_chains
            .entry(prepared.target.key)
            .or_default()
            .insert(position, id);
        drop(state);
        Ok(Live {
            receipt: Receipt {
                root: self.root,
                state: self.state.clone(),
                resource: Resource::Link(id),
                generation: 0,
                shared_name: None,
            },
        })
    }
}

impl KprobeLinks for FakeKernel {
    type PreparedKprobe = Loaded;

    fn prepare_kprobe(
        &self,
        w: &RuntimeWriter<'_>,
        id: NonZeroU32,
        _target: &KprobeLink,
    ) -> Result<Loaded, Error> {
        self.enter(Point::PrepareLink)?;
        self.adopt(w, id, "kprobe")
    }

    fn attach_kprobe(
        &self,
        w: &RuntimeWriter<'_>,
        p: Loaded,
        _target: &KprobeLink,
    ) -> Result<Live, Error> {
        self.attach_tracepoint(w, p, &"fake/event".parse().expect("tracepoint"))
    }
}

impl UprobeLinks for FakeKernel {
    type PreparedUprobe = Loaded;

    fn prepare_uprobe(
        &self,
        w: &RuntimeWriter<'_>,
        id: NonZeroU32,
        _target: &UprobeLink,
    ) -> Result<Loaded, Error> {
        self.enter(Point::PrepareLink)?;
        self.adopt(w, id, "kprobe")
    }

    fn attach_uprobe(
        &self,
        w: &RuntimeWriter<'_>,
        p: Loaded,
        _target: &UprobeLink,
    ) -> Result<Live, Error> {
        self.attach_tracepoint(w, p, &"fake/event".parse().expect("tracepoint"))
    }
}

impl TracingLinks for FakeKernel {
    type PreparedTracing = Loaded;
    fn prepare_tracing(
        &self,
        w: &RuntimeWriter<'_>,
        id: NonZeroU32,
        target: &TracingLink,
    ) -> Result<Loaded, Error> {
        self.enter(Point::PrepareLink)?;
        self.adopt(
            w,
            id,
            if target.kind == TracingKind::Lsm {
                "lsm"
            } else {
                "tracing"
            },
        )
    }
    fn attach_tracing(
        &self,
        w: &RuntimeWriter<'_>,
        program: Loaded,
        target: &TracingLink,
    ) -> Result<Live, Error> {
        if self
            .state
            .lock()
            .expect("state")
            .links
            .values()
            .any(|link| link.attached && link.observation.program_id == program.id)
        {
            return Err(error(
                ErrorKind::Unavailable,
                "tracing program already attached",
            ));
        }
        let live = self.attach_tracepoint(w, program, &"fake/event".parse().expect("target"))?;
        let Resource::Link(id) = live.receipt.resource else {
            unreachable!()
        };
        self.state
            .lock()
            .expect("state")
            .links
            .get_mut(&id)
            .expect("link")
            .observation
            .details = KernelLinkDetails::Tracing {
            attach_type: match target.kind {
                TracingKind::Fentry => 24,
                TracingKind::Fexit => 25,
                TracingKind::Lsm => 27,
            },
            target_obj_id: 0,
            target_btf_id: 123,
        };
        Ok(live)
    }
}

impl FakeKernel {
    fn adopt_standalone_pin(
        &self,
        w: &RuntimeWriter<'_>,
        id: NonZeroU64,
        program: NonZeroU32,
        kernel: Option<NonZeroU32>,
        kind: Option<TracingKind>,
    ) -> Result<Option<Receipt>, Error> {
        self.writer(w)?;
        let s = self.state.lock().expect("state");
        let Some(found) = s.tracepoint_pins.get(&id).copied() else {
            return Ok(None);
        };
        if s.links[&found].observation.program_id != program || kernel.is_some_and(|k| k != found) {
            return Err(error(ErrorKind::InvalidData, "link mismatch"));
        }
        let matches_kind = match kind {
            None => s.links[&found].observation.details == KernelLinkDetails::PerfEvent,
            Some(kind) => {
                matches!(s.links[&found].observation.details, KernelLinkDetails::Tracing { attach_type, .. } if attach_type == match kind { TracingKind::Fentry => 24, TracingKind::Fexit => 25, TracingKind::Lsm => 27 })
            }
        };
        if !matches_kind {
            return Err(error(
                ErrorKind::InvalidData,
                "standalone link family mismatch",
            ));
        }
        drop(s);
        Ok(self.observed(Resource::Link(found)))
    }
}
