# Rust reimplementation using the Go design

## Status

The 10 November map-of-maps continuation supports sparse ELF `.values`
initializers on private and newly owned named array/hash outer maps. Reused
outers are observation-only: initializer entries must already reference the exact
expected inner-map IDs. Conflicting or missing entries fail without writes;
matching explicit-owner and PinByName replay succeeds. New shared-pin receipts
authorize fresh initialization and retain normal consuming compensation. This
preservation policy deliberately differs from Go's overwrite-on-replay behaviour.
See the latest checkpoint below for the policy and evidence.

Resumed on 9 November 2026 from `d4ecceaee` (19 October). The completed
capability checkpoints include non-server CLI compatibility, synchronous gRPC,
production `serve`, operator/CSI startup, and shared array/hash map-of-maps.
The current continuation retains the full shared non-external script corpus in
the normal Rust gate with both file and local OCI bytecode. Use
`direnv exec . make rust-test-bytecode-corpus` for that focused matrix.

Cutover remains pending. The current broad Go file/local-image comparison passes
after fixing the `TestTC_RejectsAttachOverForeignIngressQdisc` residue failure.
Go still skips the clsact-reclamation contract by production policy, while Rust
runs it; that behavior is an explicit difference rather than a shared pass. The 10 November
remote-image audit proves strict signed-release acceptance against both binaries.
The subsequent OCI-referrers/Sigstore v0.3 implementation passes all ten unchanged
current-example scripts against Rust with unsigned images forbidden; Go still
fails all ten because it discovers only legacy `.sig` tags. The appended
OCI-referrers checkpoint records this capability difference and its evidence.
Broader shared-store validation now passes three complete file/local-OCI passes:
138 files in the four-slot shared phase plus nine standalone inventory controls,
with empty final inventories/pins and normal unmount. Single-node KIND deployment
now passes the existing tracepoint/TC/TCX/XDP workloads and repeated strict CSI
container-restart checks, with explicit operator mount-configuration fixes. Rust
image targets remain opt-in. Production packaging and entry-point cutover still
need a separate decision. Physical-NIC/offload execution
and the documented Aya/kernel XDP boundaries also remain outside the completed
evidence. Historical "next" notes
below describe their checkpoint dates; this status and the latest appended
checkpoint identify the current continuation.

The bpfman.v1 gRPC API is a temporary compatibility frontend and is intended to
be removed. CSI Identity and Node services are permanent; they retain their own
gRPC protocol and may retain the shared transport. Removing the bpfman API must
leave CSI, direct CLI operations, runtime behavior, kernel adapters and persistence
intact. `bpfman csi` now starts CSI independently; `serve --csi-support` retains
the combined compatibility launcher. The default `management-api` Cargo feature
controls the management handlers, startup and message generation. Building only
the `bpfman` package without default features retains CSI and the direct CLI.
The two services share frontend crates, so retirement is not deletion of those
entire crates.
Keep their handlers and wire conversion separate, with application operations in
`Bpfman` and `MapVolumes` rather than either protocol frontend.

The Go `bpfman-shell` is still the script harness for this daemon/CLI migration.
Its own Rust replacement is specified separately in
[rust-shell-reimplementation.md](rust-shell-reimplementation.md), preserving the
language phases and tests. Shell acceptance must run both Go and Rust shells
against both Go and Rust `bpfman` binaries; a same-language pair alone cannot
establish either side's compatibility.

SQLite is now the only Rust persistence adapter and is implicit in the CLI;
`--store` and the `BPFMAN_STORE` binding are removed. The experimental JSON adapter
and its dedicated snapshot publisher are retired. Store traits, consuming receipts,
generic application/scenarios and dependency guards remain the boundary for future
implementations. JSON output and tracing are unaffected. Historical checkpoints
below record validation performed when both adapters existed; they do not describe
current backend availability. Go's backends are unchanged.

Implementation is in progress in the independent `rust/` workspace. The latest
capability checkpoint adds private ELF map-of-maps initialization. The preceding
checkpoint adds shared array/hash map-of-maps to explicit map-owner
joins and PinByName sharing, with independent map-set/name-pin/inner-map lifetimes
and consuming recovery through the implicit SQLite adapter.
Native kprobe/kretprobe loading and standalone attachment, compensation and
attached unload remain supported. Native TCX provides
ordered ingress/egress links alongside legacy TC ingress/egress dispatchers.
For legacy TC, one to ten EXT members are rebuilt in priority order around a
native dispatcher, using the same exact legacy filter handle. Publication failures restore the old
chain before staged cleanup; restoration and retirement failures retain consuming
receipts for explicit retries. Attached-program unload rebuilds surviving members,
including repeated attachments of the same program. Direction is part of dispatcher,
store, pin and exact-filter identity. Both hooks retain shared clsact ownership
through either attach/drain order.
The preceding XDP checkpoint added native DEVMAP_HASH egress PASS/DROP for ordinary and genuine
multi-buffer frames in driver and generic SKB modes on both SQLite and JSON stores,
building on hash/array unicast, broadcast, and ingress exclusion acceptance.
At the egress checkpoint (`e64d4ccb2`), Rust's managed XDP surface has gone beyond
the current Go implementation: Rust can load and execute native DEVMAP egress
programs, while Go's loader converts all managed XDP selections into dispatcher
extensions. The comparison below also records mode and fragment-dispatch differences.
All-fragment-aware chains select an `xdp.frags` dispatcher; mixed chains select
a linear dispatcher. Published ELF declarations are read beneath the retained
runtime descriptor without changing the Go-compatible persistence schema.
Driver and SKB veth acceptance proves multi-buffer lengths and cross-buffer
helper reads using 8 KB ICMP payloads with IP fragmentation prohibited, including
replacement, publication rollback, mixed membership, and either survivor. The unchanged
normal-MTU fragments script also passes on both stores.
Configurable modes were committed and pushed as `d072f207d`; hardware-request
fallback is verified but actual offload remains unverified. Namespace descriptors
and consuming recovery transitions remain in use. Marked-frame captures now
prove TX return to the sender and direct REDIRECT delivery to a separate receiver,
proceed-on stopping/continuation, replacement, publication rollback, and either
survivor. DEVMAP tests additionally prove live target updates, PASS/DROP lookup
fallback, stable map identity/contents across replacement and restoration, and
eventual kernel reclamation after unload. Four additional suites repeat the direct
and map-backed forwarding lifecycle with 8 KB Ethernet payloads, exact full-payload
capture, and independent multi-buffer evidence in each executing member and
receiving peer. Eight broadcast suites additionally prove ordinary-sized fan-out,
ingress exclusion, ignored lookup keys, empty/sparse map behavior, and preservation
through replacement and restoration. On Linux 6.18.54, multi-buffer broadcast with
multiple eligible targets reports `EOPNOTSUPP`; tests require that exact rejection
and retain successful single-target jumbo delivery. DEVMAP egress tests additionally
prove correct ingress/output interface context, live program replacement, rollback,
and map-held program lifetime after managed unpinning. Fragment-capable egress
loads correctly, but array DEVMAP multi-buffer egress pairing remains blocked by
Aya 0.14's extension flag handling; tests require that exact map-update rejection
and prove
jumbo unicast without an egress program remains intact. Aya is unchanged.
DEVMAP_HASH acceptance uses two sparse keys beyond the map's capacity value,
checks the exact key set and unused target through replacement/restoration, and
proves capacity rejection without modifying existing entries. Live updates,
PASS/DROP missing-key fallback, either survivor, and eventual map reclamation
reuse the same forwarding lifecycle as DEVMAP. Genuine multi-buffer counters and
full 8014-byte payload capture remain required. No production changes were needed.
Eight additional broadcast suites reuse the complete fan-out lifecycle with a
three-entry DEVMAP_HASH keyed by `7`, `0x80000001`, and `0xffffffff`. Exact key sets
and values, including deletions and repopulation, remain stable through replacement,
publication restoration, and either survivor. Broadcast ignores missing lookup key
99 and PASS fallback; ingress exclusion prevents return to the sender. Ordinary
frames fan out successfully. Genuine multi-buffer frames retain successful
single-target delivery and require the same exact `EOPNOTSUPP` rejection with no
copies for multiple eligible targets on Linux 6.18.54. No production changes were
needed. Eight hash-backed egress suites additionally prove PASS/DROP delivery,
exact native-egress execution and interface context, live program changes at full
capacity, extension and fragment-compatibility rejection, replacement/restoration,
and map-held program lifetime through managed unpinning and unload retry. Sparse
keys `0x80000001` and `0xffffffff` retain the complete key set and unrelated target.
All four jumbo suites require full 8014-byte payload capture and fragment/tail/
boundary reads in executing ingress, egress, and receiving programs. No production
behavior, persistence, dependency, or Aya changes were needed.
Unlike array DEVMAP, Linux 6.18.54 omits DEVMAP_HASH from the load-time owner check;
the first native egress update initializes hash ownership with its fragment flag.
This permits genuine jumbo egress through the existing public API. Later egress
updates still require compatible flags. Array DEVMAP's Aya boundary remains.
Script parity now has an in-corpus manifest: passing scripts carry
`#pragma labels={"rust":"ok"}`. Run that selection through the existing Go runner,
using its interface pool and scheduling machinery, once per store. Grow this set
before expanding Rust-specific packet scenarios; corpus failures should drive
subsequent implementation. TC egress traffic and ingress/egress independence now
pass on both stores. Compare performance
on the same scripts after behavior matches.
Full behavioural parity remains unfinished.

The 14 October tmpfs reassessment fixes tracepoint detach/reattach ordering by
retaining a validated live link FD across unpinning and closing it afterward.
XDP and TC cleanup now applies the same ordering to freplace links, with immediate
program-ID assertions when no additional holders remain. Physical kernel
reclamation and map-held native egress references remain asynchronous. Fake and
real kernel suites now prefer owned
tmpfs fixture scopes while preserving synchronization and explicit disk comparison
lanes. See the [release investigation](#reassessing-real-kernel-tmpfs-release-failures-14-october-2026).

The runtime uses pure membership planning and consuming ownership transitions to
stage a complete revision, conditionally switch the durable outer link, and
atomically publish every member. Failed publication restores the previous target
before staged cleanup. Failed restoration retains both revisions and evidence
for an explicit retry. Successful publication permits only old-revision
retirement; retirement errors expose the committed snapshot and retain cleanup
ownership. Surviving managed link IDs and operator fields remain stable.

| Surface | Implemented checkpoint | Remaining boundary |
| --- | --- | --- |
| Local program load | Atomic tracepoint/XDP/TC/TCX/kprobe/kretprobe/uprobe/uretprobe/fentry/fexit/LSM batches, private/shared maps including array/hash map-of-maps, named selection, compensation | Other program families |
| OCI bytecode | Bare/tag/digest references, Linux platform selection, anonymous bearer auth, digest/size validation, bounded in-memory extraction, atomic cache, load provenance, existing program lifecycle; native single/multi-architecture build/push and build-argument generation; explicit private credentials, ambient credential files, configured helpers and identity-token exchange; legacy Cosign signature/identity policy, synchronous production TUF trust refresh, explicit local trust roots and trust-bound cache revalidation; bounded OCI-referrers discovery, tag fallback and Sigstore v0.3 DSSE verification; strict signed-release and current-example acceptance | Cache eviction deferred outside Go parity |
| Kernel and user-space probe links | Entry/return selection from the loaded program; function and offset intent; host/container file or library-name targets through maps/cache lookup and the mount-namespace helper; pending attachment, observations, compensation, cancellation, detach and attached unload with SQLite | General reconciliation and lost-report recovery |
| Function tracing links | Native fentry/fexit; load-time vmlinux/module BTF resolution and ELF family validation; pinned standalone lifecycle, observations, cancellation, compensation and reopened cleanup with SQLite | Other tracing families |
| LSM hooks | Load-bound vmlinux BTF hook resolution, ELF validation, native pinned lifecycle, hook observations, cancellation, compensation and reopened detach/attached unload with SQLite | Other LSM attachment modes |
| Tracepoint links | Pending intent, attach/detach, observations, attached-program unload | Broader attachment families |
| XDP links | One to ten members per interface, current or explicit namespace, configurable drv/skb/hw requests with non-SKB fallback, replacement, last detach, attached-program unload | Actual hardware offload, physical NIC packet execution |
| XDP replacement | Pure ordering/configuration; complete store publication; owned kernel switching/restoration; runtime recovery and explicit retries; fill/drain, chain-execution, driver/SKB multi-buffer, TX/direct-REDIRECT, DEVMAP and DEVMAP_HASH unicast, broadcast, and ingress exclusion acceptance; ordinary-frame DEVMAP egress and ordinary/multi-buffer DEVMAP_HASH egress PASS/DROP | Array DEVMAP multi-buffer egress blocked by Aya extension flags; kernel multi-buffer fan-out limitation |
| XDP observations | Program/link get and list; dispatcher get/list with text and JSON output, default listing and key filters | Cutover validation and general reconciliation |
| TC ingress/egress | One to ten members per interface/namespace/direction; complete revision replacement; stable managed link IDs and exact filter handle; signed continuation; borrowed/owned clsact; atomic publication, restoration, retirement, explicit retries, attached-program unload, missing-namespace dispatcher cleanup, dispatcher get/list | Outer-filter status and general orphan repair |
| TCX | Native SCHED_CLS loading; pinned ingress/egress links; ascending priority with attachment-order ties; duplicate refusal, namespace attachment, observations, compensation and attached unload | Foreign chain reconciliation and recovery after losing in-memory reports |
| Persistence | Implicit SQLite with Go-compatible schema 3; backend-neutral contracts, consuming receipts and generic lifecycle tests retained | Rust does not implicitly upgrade existing state |
| Daemon and gRPC | Synchronous stock-protobuf service, production `serve`, socket ownership, independent reads, cancellation and restart persistence | Deployment and cutover evidence |
| CSI | Operator startup, Identity/Node services, confined map volumes, fsGroup/read-only handling, consuming cleanup and restart idempotence; single-node KIND workloads and repeated strict container restarts | Multi-node/OpenShift deployment untested; operator mount configuration required |
| Program and link inventory | Managed listing, `program list --all` with unmanaged kernel rows, active-link `--attached`/`--unattached` filtering, exact metadata pairs and Kubernetes label selectors, exact managed/coarse kernel type filtering; link identity/kind and owning-program type/metadata filters; text/quiet/JSON output, cancellation and lock-free reads | Cutover validation |
| Kernel boundary | One injected backend across reads and lifecycle; real adapters and stateful fake use the same runtime interpreter | Additional attachment families |

Attached XDP unload holds one writer scope and defers program teardown until every
dispatcher prerequisite succeeds. Failed restoration or revision retirement
retains ownership for an explicit retry; earlier successful detachments remain
complete. Foreign occupied attach points and unsupported commands/flags fail
clearly. See
[the XDP checkpoint](../../rust/README.md#xdp-attachment-and-replacement) and
[TC ingress lifecycle](../../rust/README.md#tc-ingress-attachment-and-unload) for the
supported command surface.

The TC ingress replacement checkpoint passed `direnv exec . make rust-check`:
formatting, Clippy, all userspace and compile-fail contracts, documentation, 60
shared fake-kernel lifecycle tests, and all 168 real-kernel tests, with none ignored.
The serial kernel run completed in 1834.78 seconds.
`make rust-test-tc-ingress` passed two shared store contracts and 36
kernel/CLI/script checks. Makefile lint and the Go runner's clsact capability
unit check also passed. The normal gate runs all userspace contracts
before the complete serial kernel binary; CLI test targets are discovered
automatically. Existing unicast, broadcast, and all sixteen array/hash egress suites
remain in that gate, including the four array-map jumbo rejection tests. Aya and
Go's SQLite schema remain unchanged.

Before the testing migration, the label-selected Go runner passed all 42 shared
`rust=ok` scripts in parallel
against Rust on each store: approximately 52 seconds for SQLite and 52 seconds
for JSON, with backend batches run sequentially. Both final inventories and all
managed artifact collections were empty. Script changes add only header labels;
the assertions and existing scheduling pragmas are preserved.

The testing migration checkpoint also passed `direnv exec . make rust-check`:
formatting, Clippy, all userspace and compile-fail contracts, documentation, and
98 real-kernel tests, with none failed or ignored. Individual script wrappers
were replaced by two backend-wide batches, each checking all 50 admitted scripts
and empty final inventories/artifact collections. The serial kernel suite took
1420.39 seconds (23m40s), compared with 1834.78 seconds (30m35s) before migration.
These are local checkpoint timings, not a controlled benchmark. The fast unit
target separately passed 92 tests in 0.60 seconds of aggregate test execution.
See the [migration audit](#testing-migration-audit-8-october-2026) for completed
work and the remaining behavioural tests to move into scripts.

The CLI load/unload and TX/direct REDIRECT migration follow-up passed the complete
`direnv exec . make rust-check` gate: formatting, Clippy, all userspace and
compile-fail contracts, documentation, and 98 real-kernel tests with none failed
or ignored. Each backend batch verified all 62 admitted scripts and empty final
inventories/artifact collections. The kernel stage took 1358.95 seconds (22m39s),
compared with 1420.39 seconds (23m40s) at the preceding migration checkpoint.
These remain local checkpoint timings, not a controlled benchmark. Makefile lint
and canonical formatting of the new scripts/shared helper also passed.

The ordinary DEVMAP broadcast migration passed the complete
`direnv exec . make rust-check` gate: formatting, Clippy, userspace and compile-fail
contracts, documentation, and all 98 real-kernel tests with none failed or ignored.
Both backend batches verified every one of the 66 admitted scripts and empty final
inventories/artifact collections. The kernel stage took 1180.41 s (19m40s), compared
with 1358.95 s (22m39s) at the CLI/delivery checkpoint. These are local timings,
not a controlled benchmark. Makefile lint and canonical DSL formatting also passed.
See the [broadcast follow-up](#ordinary-devmap-broadcast-follow-up) for coverage
and the Go comparison.

The jumbo DEVMAP broadcast migration passed the complete
`direnv exec . make rust-check` gate: formatting, Clippy, userspace and compile-fail
contracts, Rustdoc and all 98 real-kernel tests, with none failed or ignored.
Both backend batches verified all 70 admitted scripts and empty final inventories
and artifact collections. The kernel stage took 1124.80 s (18m45s), compared with
1180.41 s (19m40s) at the ordinary broadcast checkpoint. These are local run
measurements, not a controlled benchmark. Makefile lint and canonical DSL
formatting also passed.
See the [jumbo broadcast follow-up](#jumbo-devmap-broadcast-follow-up) for the
coverage mapping and Go comparison.

The egress testing migration passed the complete `direnv exec . make rust-check`
gate: formatting, Clippy, userspace/compile-fail contracts, Rustdoc and all 98
real-kernel tests, with none failed or ignored. Both backend batches verified
all 78 admitted scripts and empty final inventories/artifact collections. All
sixteen retained egress contracts passed. The kernel stage took 986.98 s
(16m27s), compared with 1124.80 s (18m45s) at the jumbo broadcast checkpoint.
These are local run measurements, not a controlled benchmark. Makefile lint and
canonical DSL formatting also passed.
See the [egress follow-up](#native-egress-testing-follow-up) for the coverage
mapping and Go comparison.

The jumbo PASS/mixed-fragment migration passed the complete
`direnv exec . make rust-check` gate: formatting, Clippy, userspace/compile-fail
contracts, Rustdoc and all 98 kernel tests, with none failed or ignored.
Both backend batches verified all 80 admitted scripts and empty final inventories
and artifacts. The four retained PASS restoration/ABI contracts passed.
The kernel stage took 978.34 s (16m18s), compared with 986.98 s (16m27s) at the
egress checkpoint. These are local measurements, not a controlled benchmark.
Makefile lint and canonical DSL formatting also passed. See the
[PASS follow-up](#jumbo-pass-and-mixed-fragment-testing-follow-up).

The ordinary lifecycle/timing follow-up passed the full
`direnv exec . env BPFMAN_KERNEL_TIMINGS=1 make rust-check lint-make` gate:
formatting, Clippy, userspace/compile-fail contracts, Rustdoc, Makefile lint and
all 96 kernel tests, none failed or ignored. Each backend batch checked all 84
admitted scripts and empty final inventories/artifacts. The kernel stage took
782.36 s (13m02s), versus this session's fresh 1138.08 s (18m58s) baseline.
Serial contract time fell from 751.592 s to 472.738 s; script-batch variation
is reported separately. These are local samples, not a controlled benchmark.
See the [coverage and timing follow-up](#ordinary-lifecycle-and-timing-follow-up).

The contention/isolation follow-up passed the complete timed `rust-check
lint-make` gate: all 96 kernel tests, userspace/compile-fail contracts, formatting,
Clippy, Rustdoc and Makefile lint. Every backend executed all 84 admitted scripts
in isolated runtimes plus four concurrent shared-runtime scripts, with empty
inventories/artifacts. Kernel time fell from 782.36 s (13m02s) to 540.19 s
(9m00s). Acceptance time fell from 309.472 s to 126.418 s; retained serial
contracts fell from 472.738 s to 413.631 s, including broadcast's 130.351 s to
82.874 s. These are local samples, not a controlled benchmark. See the
[contention and fixture-reuse follow-up](#script-contention-isolation-and-broadcast-fixture-reuse-9-october-2026).

The TX/direct REDIRECT and DEVMAP unicast fixture-reuse follow-up passed the same
complete gate, including all 96 kernel tests and both backend script batches.
Both survivor choices share loaded programs and networks while preserving
continuation masks, restoration assertions and 300 ms packet capture windows.
Kernel time fell from 540.19 s (9m00s) to 467.88 s (7m48s); the 20 affected
contracts fell from 216.462 s to 144.647 s. Separate packet-observation and
fixture-teardown phases identify the remaining cost. See the
[forwarding fixture-reuse follow-up](#txdirect-redirect-and-devmap-unicast-fixture-reuse-9-october-2026).

The bounded-parallelism follow-up passed the complete gate with the same 96
kernel tests and both script batches. Two synchronous workers run independent
retained forwarding and broadcast fixtures, while top-level kernel tests and
backend batches stay sequential. Kernel time fell from 467.88 s (7m48s) to
368.81 s (6m09s); the 36 affected contracts fell from 227.230 s to 122.383 s.
Assertions and 300 ms capture windows are unchanged. See the
[concurrency audit and timing evidence](#bounded-parallel-forwarding-fault-fixtures-9-october-2026).

The subsequent concurrent-stage and named-case follow-up passed the full gate:
all 96 kernel tests ran exactly once, backend stages remained sequential, and
both stores passed the complete 84-file corpus with 32 named DEVMAP cases plus
four shared-runtime scripts. Kernel time fell from 368.81 s (6m09s) to 213.75 s
(3m34s), approximately 42%. Retained contracts took 96.87 s and script acceptance
116.83 s. Assertions, fault matrices and capture windows remain intact. See the
[runner abstractions and final evidence](#concurrent-kernel-stages-and-named-script-cases-9-october-2026).

The expanded packet-case follow-up passed the full gate in 193.25 s (3m13s),
with all 96 kernel tests, 84 admitted files and 64 named cases per store.
Isolated acceptance uses 32 Go-runner slots; shared-runtime coverage uses four. The
10 October follow-up overlaps these cohorts in one runner per backend, with shared
execution still capped at four. All 96 kernel tests passed in 163.20 s (2m43s);
acceptance fell to 67.36 s, and explicit cleanup outcomes now accompany process
telemetry. See the [cohort follow-up](#overlapping-script-cohorts-10-october-2026).
The 11 October follow-up adds paired per-test start/end timestamps and raises
independent retained contracts to eight workers. The full gate passed all 96
kernel tests in 150.41 s (2m30s), with retained stages taking 68.96 s versus
104.45 s in the repeated four-worker baseline. Script acceptance took 81.40 s
in this sample. See the [worker timing follow-up](#eight-worker-retained-contracts-11-october-2026).
The subsequent jumbo split passed all 100 kernel tests in 139.55 s (2m20s),
with the same fault matrix. Matching contract-only samples took 60.32 s before
and 60.48 s after: smaller jobs reduced idle worker capacity but did not establish
a wall-time saving. This slice also fixes a pre-bind capture race exposed by
the unchanged baseline. See the
[jumbo scheduling follow-up](#separately-scheduled-jumbo-forwarding-contracts-11-october-2026).
Normal bpffs release waits within a bounded deadline for busy references;
persistent-holder rejection is tested. Assertions and capture windows remain
unchanged. See the
[throughput measurements and cleanup evidence](#expanded-packet-cases-and-script-throughput-9-october-2026).

The replacement fault matrix covers attach and
non-last detach, partial acquisition at either extension slot, rejected and
post-mutation switch failures, publication, restoration, cleanup, cancellation,
foreign-runtime retries, and post-commit retirement. Real packet tests prove
both-member execution, proceed-on stopping the second slot, either survivor,
stable outer identity, and restoration after failed attach/detach publication.
Unload tests cover multiple links per program, either survivor, last-member
detach, blocked program teardown, failed publication/deletion, and retained
program-pin identity. Shared fake tests additionally cover multiple interfaces,
foreign kernel instances, cancellation, and links added during retained recovery.

Both stores run unchanged Go DSL scripts for XDP link round-trip, last detach,
priority ordering, ten-slot capacity refusal, slot reuse, configuration after
detach, default proceed-on rebuilding, and attached-program survivor rebuilding.
Twelve more unchanged scripts run individually on each backend: ten-slot chain
execution, four fill/drain/refill peaks, exact weighted packet counts with
staggered detach, default/custom proceed-on continuation and stopping, mask
encoding, priority-zero/name ordering, independent interfaces, and normal-MTU
`xdp.frags` traffic. The shared
DSL harness checks empty program/link/dispatcher inventories and no owned XDP
revision artifacts after cleanup. These scripts required no production changes.
See the [corpus matrix](../../rust/README.md#xdp-attachment-and-replacement).
Direct adapter tests additionally cover moved pins/parents, undeclared slots,
and recovery after successful updates whose observations fail. Four additional
TX/direct-REDIRECT delivery tests cover both stores and explicit driver/SKB modes.
Each exercises both actions, default stopping or explicit continuation into DROP,
and either survivor. Capture sockets open before transmission and reject outgoing
copies and duplicate frames; exact per-member counters independently prove chain
execution. Exhausting a chain whose last action permits continuation returns PASS,
matching the shared dispatcher used by Go and legacy Rust. No production behavior
changes were needed. See
[packet-delivery acceptance](../../rust/README.md#xdp-tx-and-redirect-packet-delivery).
Four DEVMAP suites additionally exercise live target changes, missing-entry
PASS/DROP fallback, REDIRECT continuation, either survivor, and preservation of
the original pinned map through successful replacement and failed attach/detach
publication. Map updates run inside the target namespace; final reclamation is
observed with a bounded wait for kernel-deferred program/map release. See
[DEVMAP acceptance](../../rust/README.md#xdp-devmap-forwarding).

Four combined multi-buffer forwarding suites run the same direct-delivery and
DEVMAP scenarios on both stores and ingress modes. All interfaces use MTU 9000;
fragment-aware receive dispatchers enable native veth transmission. The raw helper
sends three 8014-byte frames with an offset-dependent payload pattern and checks
all received payload bytes. Exact BPF counters prove total length exceeds linear
length, successful final-byte reads, and correct reads across the linear/fragment
boundary at each executing member and receiving peer. The same proof is required
after successful replacement, failed attach/detach publication restoration,
either survivor, and live DEVMAP changes. No production changes were required.
See [multi-buffer forwarding](../../rust/README.md#xdp-multi-buffer-forwarding).

Eight broadcast suites add a third veth pair and capture both outputs plus the
sender and local ingress. A three-entry DEVMAP uses deliberately out-of-range
lookup key 99, proving broadcast ignores key lookup and PASS fallback. Tests cover
both ingress-exclusion choices, exact per-receiver copies and payloads, sparse maps,
live destination changes, continuation into DROP, either survivor, stable outer
identity, successful replacement, failed attach/detach publication restoration,
and complete cleanup. Ordinary-sized frames fan out successfully. Multi-buffer
frames with one eligible destination still pass full payload/fragment checks;
multiple eligible destinations must report `EOPNOTSUPP` for all three frames and
produce no copies. A managed, map/ifindex-filtered `xdp_redirect_err` observer
verifies the exact errno and refuses other redirect failures, with its field layout
checked against tracefs. The restriction is explicit in the
[Linux 6.18.54 clone paths](https://github.com/gregkh/linux/blob/v6.18.54/kernel/bpf/devmap.c).
No production changes or skipped tests were needed. See
[broadcast acceptance](../../rust/README.md#xdp-devmap-broadcast-and-ingress-exclusion).
The hash-backed suites repeat this lifecycle using three arbitrary keys beyond
capacity three, checking the exact populated key set rather than array slots.
`make rust-test-xdp-broadcast` runs both map types; the eight hash-only suites are
available through `make rust-test-xdp-broadcast-hash`.

Twelve positive egress suites exercise `xdp/devmap` or `xdp.frags/devmap` PASS/DROP
programs through real traffic (four ordinary array-map suites and eight ordinary/
genuine multi-buffer hash-map suites),
live entry updates, successful dispatcher replacement, failed attach/detach
publication restoration, survivor rebuilding, and last detach. The loader keeps
ordinary interface XDP as EXT but loads `xdp/devmap` and `xdp.frags/devmap` as native
XDP with the section's expected attach type. Egress programs cannot join interface
dispatchers, including after store reopen; CPUMAP sections fail preparation before
runtime effects. Native XDP uses the existing load compensation and unload/retry
ownership paths. Removing a program's owned pins/record leaves map-held kernel
references alive; deleting the entry or releasing the final map reference releases
the program. The tests verify both orders and eventual kernel reclamation.

Four additional array-map suites record the multi-buffer egress boundary on both
stores and ingress modes. Aya 0.14 preserves `BPF_F_XDP_HAS_FRAGS` for native XDP but drops it
when overriding a program as an extension. Linux records a linear array DEVMAP owner
and rejects a fragment-capable egress program with `EINVAL`. Rejected updates must
preserve empty/populated entries, dispatcher identity, and successful full-payload
jumbo unicast; the rejected program must never execute. Review of Aya's public API
found no extension flag setter or XDP-to-extension conversion. Keep upstream Aya
unchanged; code TODOs identify the flag preservation needed before adding positive
array DEVMAP multi-buffer egress execution tests. See
[egress acceptance](../../rust/README.md#xdp-devmap-egress-programs).

Hash-backed jumbo egress uses the same public loader and lifecycle. On Linux
6.18.54, [`map_type_contains_progs`](https://github.com/gregkh/linux/blob/v6.18.54/include/linux/bpf.h#L2151)
omits DEVMAP_HASH, so loading the ingress extension does not initialize hash
ownership. The first native egress insertion initializes compatible ownership;
[`bpf_prog_map_compatible`](https://github.com/gregkh/linux/blob/v6.18.54/kernel/bpf/core.c#L2308)
still rejects later programs with mismatched fragment flags. Positive tests prove
both ordinary and genuine multi-buffer PASS/DROP, exact context and helper reads,
live updates at capacity two, failed updates preserving both sparse entries,
replacement/restoration, and map-held lifetime through managed unload and retry.
Closing the retained map releases the final DROP program. This is acceptance of
existing behavior on the tested kernel, not a repair of Aya's extension flags or
a claim that array DEVMAP supports jumbo egress.

The full gate uses the shared Go/Rust kernel-build helper outside the sandbox,
allowing Nix to discover and realize the matching development output; see the
`KERNEL_DEV` and NixOS guidance in `rust/AGENTS.md`.

`Bpfman<S, K>` uses one kernel backend throughout. Aya and BPF syscalls remain in
`bpfman-kernel-aya`; descriptor-confined filesystem authority stays in
`bpfman-fs`. Persistence, bytecode publication, and runtime locking remain real
in fake-kernel tests. Namespace acceptance includes the unchanged namespace
round-trip/rebuild scripts, path replacement and disappearance, identical
interface indices across namespaces, publication failure and retained unload,
and caller-namespace isolation.

### Where Rust goes beyond Go

The new Rust implementation now provides additional managed XDP behavior beyond
Go. The clearest addition in `e64d4ccb2` is native DEVMAP egress support:

- **DEVMAP egress programs:** Rust distinguishes interface programs from
  `xdp/devmap` and `xdp.frags/devmap` selections. Interface programs load as EXT;
  egress programs load as native XDP with `BPF_XDP_DEVMAP`. Go's
  [loader](../../platform/ebpf/load.go) sets every managed XDP selection to EXT
  and clears its attach type, so it cannot load the native egress role. Rust
  proves ordinary-frame PASS/DROP forwarding, ingress/output interface context,
  rollback, and map-held program lifetime through managed unload on both stores
  and driver/SKB ingress. Cilium/ebpf and Linux support the underlying mechanism;
  this difference is in the managers' load and lifecycle paths.
- **Configured attachment modes:** Rust exposes driver, generic SKB, and hardware
  requests with the established fallback behavior, following the legacy Rust
  implementation. Go's [attachment path](../../platform/ebpf/attach_xdp.go)
  supplies no mode flag to `link.AttachXDP`, relying on default attachment
  behavior without per-interface mode configuration. Actual hardware offload
  remains unverified.
- **Fragment-aware dispatcher chains:** Rust applies libxdp's all-members fragment
  policy, selecting a fragment-aware dispatcher only when every member declares
  support. Real native/SKB jumbo tests verify helper reads, forwarding, replacement,
  and recovery. Go's [dispatcher configuration](../../dispatcher/dispatcher.go)
  currently leaves its fragment flag zero; successful loading of an `xdp.frags`
  selection does not establish this packet-path behavior.

The TX, redirect, and DEVMAP/DEVMAP_HASH unicast and broadcast work expanded
packet and lifecycle acceptance for existing Rust behavior. Egress adds a
production loader capability. DEVMAP entry updates still use a test helper;
there is no production map-editing API or shared-map protocol in this slice.
Array DEVMAP multi-buffer egress pairing awaits upstream Aya extension flag
preservation,
and Linux 6.18.54 rejects
multi-buffer fan-out. These boundaries are covered by explicit rejection tests.

Go remains broader overall, including other program families, OCI,
and gRPC, and remains the behavioural authority for the existing shared surface.
Rust's XDP additions do not complete overall feature parity or establish physical
NIC execution and hardware-offload support.

The multi-buffer checkpoint (`d5c4652ae`) also passed Go `test-all`: package tests,
lint, script acceptance, kernel tests, and gRPC concurrency. This includes the unchanged
`TestLoad_XDPFragsProgram` script. The Nix development shell required
`GOFLAGS=-ldflags=-linkmode=external`; existing image, policy, and shared-runtime
skips remain. This validates the existing Go test surface; new multi-buffer,
direct-delivery, DEVMAP, multi-buffer forwarding, and broadcast assertions run
separately against Rust.

## Summary

This document proposes a new Rust implementation of bpfman based on the
architecture and behaviour of the current Go implementation.

The repository already contains two valuable bodies of work:

- the current Go implementation, whose domain model, lifecycle ordering,
  persistence model, and external behaviour are the specification for the new
  implementation; and
- the legacy Rust implementation, which contains useful knowledge about Aya,
  eBPF program loading and attachment, dispatchers, netlink, namespaces, OCI
  images, packaging, and integration with the rest of the project.

The new implementation will be developed beside both of them. It will not
compile, link, or otherwise depend on the legacy Rust crates. The legacy source
will remain in the tree as reference material. This permits a clean design
without losing access to either the working Go behaviour or the accumulated
low-level Rust knowledge.

The design follows a SANS-I/O model similar to that used by `rty`: difficult
lifecycle decisions live in pure Rust crates, while small interpreters at the
edges perform kernel, database, filesystem, image-registry, and network I/O.
The crate dependency graph will enforce this separation.

## Goals

- Reimplement the current Go behaviour in Rust without reviving the legacy
  Rust architecture.
- Keep the Go and legacy Rust sources available throughout development.
- Preserve compatibility with the current public API, SQLite schema, bpffs
  layout, dispatcher ABI, image format, and operational behaviour.
- Put lifecycle decisions, rollback policy, and dispatcher planning in pure,
  deterministic code.
- Use Rust's type system and ownership model to make invalid states and invalid
  resource operations difficult or impossible to express.
- Make failure at every I/O boundary straightforward to simulate and test.
- Enforce crate layering and SANS-I/O dependency closure mechanically.
- Keep public APIs small and introduce abstractions only at real boundaries.

## Non-goals

- Translating the Go source file by file.
- Translating every Go interface into a Rust trait.
- Building, linking, or incrementally refactoring the legacy Rust crates.
- Restoring sled as bpfman's persistent store.
- Changing public behaviour merely to make the initial Rust implementation
  easier.
- Replacing proven external formats or protocols during the initial parity
  effort.
- Introducing a durable operation journal before behavioural parity. The
  architecture should permit one later, but it is not a prerequisite for the
  first replacement implementation.

## Source-tree coexistence

The three implementations have deliberately different roles:

| Source | Role | Built by the new workspace |
| --- | --- | --- |
| Go implementation | Behavioural specification and production reference | No |
| Legacy Rust implementation | Source of low-level mechanisms and historical knowledge | No |
| New Rust implementation | Replacement implementation | Yes |

The new implementation will use an independent nested workspace rooted at
`rust/`:

```text
Cargo.toml                 legacy Rust workspace; retained unchanged
bpfman/                    legacy Rust implementation
platform/, manager/, ...   current Go implementation
rust/
  Cargo.toml               new Rust workspace
  crates/                  new implementation crates
```

All new Rust build, test, lint, and metadata commands must identify
`rust/Cargo.toml` explicitly. New CI and Make targets must do the same. A plain
Cargo command at the repository root addresses the legacy workspace and must
not be part of the new implementation's workflow.

The new workspace must have no path dependency on a legacy Rust crate. Code may
be studied and mechanisms may be rewritten, but the resulting implementation
must enter through the new crate boundaries. Assets or fixtures that genuinely
need to be shared should be moved or copied into an explicitly neutral location
with their provenance recorded; they must not be obtained by compiling a
legacy crate.

A workspace-structure test will assert that:

- every new workspace member is under `rust/`;
- no normal, development, or build path dependency reaches a legacy crate;
- every workspace crate is assigned a dependency tier; and
- every dependency edge points in the permitted direction.

Removal of the legacy Rust source is explicitly outside this project.

## Existing designs used as input

### Go implementation

The Go implementation establishes the desired high-level design:

- [`platform/interfaces.go`](https://github.com/bpfman/bpfman/blob/main/platform/interfaces.go)
  defines the I/O boundaries.
- [`manager/doc.go`](https://github.com/bpfman/bpfman/blob/main/manager/doc.go)
  describes fetch, compute, and execute, including compensating rollback.
- [`manager/action/`](https://github.com/bpfman/bpfman/tree/main/manager/action)
  represents effects as data and interprets them in one place.
- [`manager/attach_simple.go`](https://github.com/bpfman/bpfman/blob/main/manager/attach_simple.go)
  records a pending link before creating its bpffs pin and finalises it after
  attachment.
- [`manager/executor_dispatcher.go`](https://github.com/bpfman/bpfman/blob/main/manager/executor_dispatcher.go)
  stages dispatcher revisions, swaps live attachments, persists complete
  snapshots, and rolls back failed replacements.
- [`platform/store/sqlite/`](https://github.com/bpfman/bpfman/tree/main/platform/store/sqlite)
  makes exported store methods atomic domain operations and uses larger
  transactions only to compose those operations.
- [`cmd/bpfman-shell/`](https://github.com/bpfman/bpfman/tree/main/cmd/bpfman-shell)
  and the scripts under
  [`e2e/scripts/`](https://github.com/bpfman/bpfman/tree/main/e2e/scripts)
  provide an implementation-neutral, outside-in behavioural contract through
  the `bpfman` CLI.

The new implementation should preserve these semantics, not necessarily these
exact abstractions.

### Legacy Rust implementation

The legacy Rust implementation is particularly useful for:

- Aya APIs and conversions;
- eBPF program loading and pinning;
- XDP and TC dispatcher bytecode and ABI layouts;
- netlink and network-namespace mechanics;
- OCI authentication and signature verification;
- the namespace helper, protobuf history, packaging, and integration tests.

It is not the architectural base. Persistent storage is embedded directly in
domain objects, and dispatcher code combines sled, Aya objects, filesystem
mutation, and lifecycle decisions. For example, `ProgramData` wraps a
`sled::Tree` in
[`bpfman/src/types.rs`](https://github.com/bpfman/bpfman/blob/main/bpfman/src/types.rs),
while the dispatcher implementation combines database and kernel state in
[`bpfman/src/multiprog/`](https://github.com/bpfman/bpfman/tree/main/bpfman/src/multiprog).

The rule for reuse is:

> Reuse syscall knowledge and tested algorithms; rewrite ownership and
> orchestration.

## Architectural principles

### Pure decisions, effectful interpreters

The core decides what must happen but cannot perform I/O. It receives events or
complete observations and emits commands describing effects. The interpreter
executes those commands and returns classified results.

The pure dependency closure must contain no kernel bindings, SQL driver,
filesystem access, network client, async runtime, clock, process API, or global
configuration.

### Use state machines where state is the problem

Bpfman operations are finite workflows, not all long-lived machines. SANS-I/O
must not become ceremony.

Use operation-specific state machines for workflows in which later actions
depend on earlier I/O results or in which rollback state accumulates, including:

- program load and batch publication;
- standalone attach and detach;
- program unload and shared-map cleanup;
- XDP and TC dispatcher rebuild and removal; and
- reconciliation of store, kernel, and bpffs observations.

Use ordinary pure functions when all required observations are already
available, including:

- request validation and refinement;
- dispatcher member ordering and configuration;
- attach compatibility checks;
- map-ownership decisions; and
- list filtering and view construction.

### Closed vocabularies are enums

Program kinds, attach specifications, dispatcher bindings, lifecycle states,
effects, and effect results are closed vocabularies. They should be enums with
exhaustive matches rather than trait-object hierarchies or parallel optional
fields.

### Parse, do not validate

External requests are transport data. They must be converted at the boundary
into domain values whose constructors establish their invariants. The core must
not repeatedly check whether an interface name is empty, a priority is
negative, a dispatcher slot is out of range, or an attach specification is
missing a required field.

### Traits belong at genuine substitution boundaries

The Go package defines many useful narrow interfaces and then composes them
into `Store` and `KernelOperations`. The new implementation must not reproduce
those aggregate interfaces as large Rust traits.

Most core testability comes from pure effect values, not mocked traits. Where
multiple interpreters are genuinely useful, define a small trait near the
consumer and prefer static dispatch. Dynamic dispatch should normally appear
only at a composition root or an explicitly pluggable policy boundary.

### Atomic store verbs, not a general transaction interface

The store adapter should expose domain operations whose names carry their
atomicity, such as:

- `commit_load_batch`;
- `create_pending_link`;
- `finalise_link`;
- `replace_dispatcher_snapshot`;
- `delete_dispatcher_snapshot`; and
- `remove_program_and_map_references`.

The SQLite adapter owns the statements, transaction, busy handling, and retry.
The core must not pass an arbitrary callback into a transaction or have its
decision logic rerun implicitly by the database layer.

### Replaceable persistence backend

Persistence is selected at the binary composition root. `bpfman-store` owns
backend-independent `OpenStore`, `ProgramReader`, `CommitLoad`, `UnloadStore`,
`LinkReader`, `LinkStore`, `XdpReader`, and `XdpStore` contracts. Runtime operations
are generic over the capabilities they consume;
they neither import a backend nor know its storage format or version.
`bpfman-store-sqlite` implements the contracts and owns all SQL, schema checks,
transactions, and concrete receipt evidence. SQLite is implicit at the CLI
composition root; there is no store selector. The adapter and runtime are peers
in the dependency tiers, depending on the contracts below them. The experimental
JSON adapter demonstrated this separation and has now been retired.

This boundary supports a serialized JSON file without changing lifecycle
orchestration. Each implementation must still provide atomic visibility, writer
coordination, ownership revalidation, classified failures, and an unambiguous
commit result. A successful commit must never subsequently be returned as a
pre-commit error authorizing compensation. A backend must resolve that outcome
inside its operation rather than leaving runtime to infer it from an I/O error.

Unload uses associated, non-cloneable program and map-set receipts. Failures
return those receipts with their causes. An explicit retry supplies the same
backend and runtime authority; the backend validates evidence again before
mutation. No generic transaction callback, SQL row, or file-format payload
appears in the contracts. Shared scenarios remain generic and exercise real SQLite.
A future adapter must run those same scenarios, changing only composition setup.
Normal dependency-closure guards prevent concrete persistence dependencies from
reaching the runtime or contract crates.
Failure decorators may intercept individual store operations, but never implement
storage, atomicity,
or receipt validation themselves. No fake store is needed; SQLite remains the
default selection for Go interoperability.

### Ownership within an adapter, compensation across adapters

Use RAII for local handles inside an adapter operation. Persistent pins and
filesystem artifacts require explicit, fallible cleanup: dropping a temporary
directory or a pinned handle is not proof that its cleanup succeeded.

Rollback across kernel, bpffs, SQLite, and the bytecode store must remain
explicit. `Drop` cannot communicate a cleanup error and must not hide a failed
cross-subsystem compensation. The operation machine records acquired resources
and emits rollback effects in the required order.

For single-program loading, keep forward dependencies in consuming typed
continuations and use a small compensation instruction set: remove owned
bytecode, remove an owned program pin, and remove one owned map pin. This is
VM-like routing of domain effects, not a bytecode VM, register file, or generic
transaction framework. Raw unlink/rmdir operations remain private to
`bpfman-fs`; atomic store operations remain inside the SQLite adapter.

Instructions carry non-cloneable ownership receipts, not merely paths or IDs.
The adapter consumes a receipt on successful removal and returns unresolved
ownership with its error on failure. Partial forward failures likewise return
unresolved acquisitions. Borrowed/shared resources do not confer deletion
authority. Removing a pin does not imply destruction of the kernel object.

The runtime drives a narrow `LoadCleanup` trait, injected for tests, under
`RuntimeWriter` authority. Both the driver and each mutating method require the
writer. A real implementation must delegate managed-object I/O to `bpfman-fs`
and verify receipt/root identity. The fake exercises the same driver; it does
not replace confinement or real-kernel testing. The local tracepoint slice now
has real pin/bytecode receipts and removal. Map-directory cleanup remains
separate dependent work: it is attempted only after all map-pin instructions
have succeeded, with blocked ownership retained for explicit retry.

Every independent compensation is attempted once per pass. Failure records its
error and unresolved receipt, then continues; it does not propagate early or
retry inline. The terminal report retains the primary failure, all attempt
history, and unresolved instructions with stable per-operation identities.
Explicit retries run only unresolved work and preserve earlier error history.
Successful receipts cannot re-enter the retry set through the report.

Do not add dependent cleanup, such as removing a containing directory or
releasing shared ownership, to this independent instruction set without
modelling its prerequisites and blocked work. Cancellation budgets, process
termination and crash reconciliation remain interpreter/recovery concerns;
type-level sequencing alone cannot guarantee cleanup eventually succeeds.

## Proposed crate structure

The initial structure should remain small enough that every boundary is
meaningful:

| Crate | Purity | Responsibility |
| --- | --- | --- |
| `bpfman-model` | Pure | IDs, validated requests, records, snapshots, paths, domain errors, and public views |
| `bpfman-core` | Pure | Lifecycle machines, effect vocabulary, dispatcher planning, reconciliation, and rollback policy |
| `bpfman-fs` | Effectful | Runtime layout, bpffs paths and scanning, bytecode publication, and readiness capabilities |
| `bpfman-lock` | Effectful | Go-compatible writer locking, borrowed write permits, and inherited descriptor ownership |
| `bpfman-store` | Boundary | Backend-independent read, atomic commit, and conditional teardown contracts |
| `bpfman-store-sqlite` | Effectful | SQLite schema, migrations, queries, and atomic persistence operations |
| `bpfman-kernel` | Boundary | Backend-independent kernel capabilities, observations, errors, and opaque ownership contracts |
| `bpfman-kernel-aya` | Effectful | Concrete Aya/Linux implementation; owns Aya types and BPF syscall details |
| `bpfman-image-oci` | Effectful | OCI pull, cache, authentication, and signature-policy adapters |
| `bpfman-runtime` | Interpreter | Drives core machines, routes effects, retains effect error sources, and exposes the `Bpfman` application API |
| `bpfman-proto` | Boundary | Generated protobuf vocabulary only; not the domain model |
| `bpfman-api` | Front end | gRPC request conversion, status mapping, and server implementation |
| `bpfman-csi` | Front end | CSI integration using narrow runtime capabilities |
| `bpfman` | Composition root | CLI, daemon mode, namespace-helper mode, configuration, logging, and dependency construction |

The kernel split is implemented for the currently supported operations.
`bpfman-kernel` defines portable observations and lifecycle capabilities;
`bpfman-kernel-aya` owns ELF parsing, loading, concrete handles, and BPF syscalls.
Runtime and filesystem normal dependency closures cannot reach Aya or aya-obj.

This is a starting point, not a target crate count. A crate should be split when
doing so enforces a dependency rule, isolates a portability constraint, or
creates a reusable boundary. Shared process fixtures may later justify a
`bpfman-test-common` crate.

The generated protobuf vocabulary must not leak into `bpfman-model`. The API
crate converts protobuf requests into validated domain requests and converts
domain results back to protobuf responses.

## Dependency rules

The intended direction is:

```text
bpfman-model
      ^
      |
bpfman-core                 bpfman-proto
      ^                           ^
      |                           |
effect adapters ---------------  |
      ^                           |
      |                           |
bpfman-runtime ------------------+
      ^
      |
front ends
      ^
      |
bpfman binary
```

More concretely:

- `bpfman-model` depends only on vetted pure libraries.
- `bpfman-core` depends on `bpfman-model` and vetted pure libraries.
- Effect adapters may depend on `bpfman-model` and the effect vocabulary
  exposed by `bpfman-core`.
- Effect adapters must not depend on one another.
- `bpfman-runtime` composes effects through narrow contracts. Persistence and
  kernel implementations are selected by the binary and must not enter runtime's
  normal dependency closure.
- Aya and aya-obj belong to the concrete kernel adapter's normal dependency closure.
  Model, core, runtime, store contracts, and filesystem capability contracts must
  not import their types or expose them in signatures.
- Front ends depend on runtime and boundary-specific types, never on Aya or
  SQLite.
- The binary is the only general composition root.

As in `rty`, tests will inspect Cargo metadata to enforce tiers and will
allow-list the complete normal-dependency closure of every SANS-I/O crate.

## Domain model

Rust should encode distinctions that the Go implementation currently enforces
by convention.

Candidate types include:

- `KernelProgramId`, `KernelLinkId`, `KernelMapId`, and `ManagedLinkId`;
- `ProgramPin`, `LinkPin`, `MapPin`, and `MapDirectory`;
- `DispatcherRevision` and bounded `DispatcherSlot`;
- `ProgramName`, `InterfaceName`, and a resolved `NetworkInterface`;
- `PendingLink` and `AttachedLink`;
- `DispatcherBinding::Xdp { link_id }` and
  `DispatcherBinding::Tc { priority, handle }`; and
- `ProgramSource::File` and `ProgramSource::Image`.

Fields should be private unless callers can change them without violating an
invariant. Constructors and `TryFrom` implementations refine transport or
storage data into domain data.

Persisted rows, protobuf messages, and kernel observations are different
representations and must not be collapsed into one universal structure.

## Effect model

The exact API should be proven with a vertical slice before it is generalised.
Conceptually, an operation receives an event and returns a transition:

```rust
enum Transition<O, E> {
    Effects(Vec<E>),
    Complete(O),
    Failed(OperationFailure),
}
```

Each complex operation should use its own state and effect vocabulary. A
standalone attach might use effects corresponding to:

1. read the managed program;
2. create a pending link record and allocate its durable ID;
3. attach and pin the kernel link at the recorded path;
4. finalise the record with the observed kernel link ID;
5. detach and unpin during rollback; and
6. delete the pending record during rollback.

The state variant contains only the information valid at that point. A pending
record cannot be mistaken for a finalised record, and a rollback cannot try to
release a resource that was never acquired.

Effects and their successful observations should be serialisable where useful.
This permits deterministic event traces and turns field failures into replayable
core tests. Backend error objects themselves remain at the runtime edge; the
core receives only the classifications on which it can legitimately decide.

Independent effects may be returned as a batch. Effects with data dependencies
remain sequential. The design must not build a generic workflow framework
before two or more operations demonstrate the same abstraction.

## Kernel and bpffs adapter

### Injectable kernel boundary

`Bpfman<S, K>` receives one kernel backend alongside the real store. The public
application drives the existing production interpreters for both concrete and
fake kernels. Small capabilities separate program/map/link observations, local
object validation, program loading and resources, tracepoint links, and XDP
lifecycle operations. Each operation composes only the traits it needs.

`PreparedProgram::new(&kernel, ...)` captures input and validates it before
runtime initialization. Globals and additional selections use the same local
validation capability. Prepared inputs contain captured bytes and domain values;
they carry neither a runtime selection nor live Aya objects.

Aya, aya-obj, concrete program/map/link handles, and BPF syscalls live exclusively
in `bpfman-kernel-aya`. Runtime uses classified kernel errors with private concrete
causes in diagnostic source chains. Associated types carry opaque live handles
and non-cloneable ownership receipts through partial failures and explicit retries.

`bpfman-fs` retains runtime-root verification, descriptor-relative traversal,
pin-path authority, and managed-object removal. Its narrow kernel bridge lends
non-forgeable `PinTarget` and `PinSource` values to opaque handles, preserving
filesystem authority without exposing Aya types or arbitrary path-plus-permit
mutations. The concrete kernel adapter implements this bridge; runtime calls only
the higher-level lifecycle contracts. The filesystem crate forbids unsafe code.

The shared fake in `tests/support/kernel.rs` tracks IDs, live handles, program/map
and link pins, dispatcher targets, resource generations, and runtime/backend
identity. `tests/kernel_lifecycle.rs` exercises public lifecycle and failure
scenarios with SQLite and JSON, real runtime locking and bytecode publication,
and the forwarding store fault decorator. Tests cover partial acquisitions,
synchronous outer detach with a retained handle, blocked dependent cleanup,
cancellation, post-commit failure, and foreign-instance retries. No fake store is
needed. Run the focused suite with `direnv exec . make rust-test-kernel-fake`.

Workspace dependency laws prevent Aya/aya-obj from re-entering runtime or
filesystem APIs. The full `rust-check` gate retains operation-level fault tests,
filesystem confinement checks, real-kernel tests, and unchanged admitted DSL
scripts on both stores. A fake cannot establish verifier, syscall, confinement,
or actual kernel-lifetime guarantees. CLI behaviour and persistence formats
remain unchanged.

### Rust generics at the backend boundary

Use generics to express the store and kernel dependencies, conceptually
`Bpfman<S, K>`. Each operation should require only the capability traits it uses.
The application uses this generic shape for observations, loading, attachment,
and cleanup, including explicit retries.

Associated types on the relevant capabilities keep backend-owned resources opaque:
for example, `K::Loaded` and `K::LinkPin`. The concrete adapter owns Aya objects;
the fake owns simulated resources. Runtime orchestration uses the same contracts
for both. These types must encapsulate implementation details rather than expose
Aya through public aliases or accessors.

Ownership is part of those contracts. Operations consume owned handles or receipts,
and failures return unresolved ownership with their causes. Non-`Copy`,
non-`Clone` receipts and consuming continuations let the compiler reject reuse
after consumption. Preserve this across the generic boundary, including partial
acquisition and explicit cleanup retries.

Keep small capability traits and operation-specific effect interfaces. Introduce
type parameters where they express substitution or a useful type relationship;
avoid propagating long lists of receipt parameters through application APIs.
Associated types and private aliases should keep those relationships local and
readable. Test the same public application orchestration with both stores and a
shared fake kernel.

Generic parameters distinguish backend types; they do not distinguish two
instances of the same backend or two runtime roots. Opaque receipts must still
carry the identity evidence needed to reject a different runtime, backend
instance where relevant, or changed resource. Compile-time ownership checks do
not replace runtime revalidation or prove that a kernel object has disappeared.

### Adapter operation shape

The kernel adapter should expose complete, resource-safe operations rather than
individual low-level syscalls. Examples include:

- load and pin one selected program and its maps;
- attach and pin a standalone link;
- load and pin a configured dispatcher revision;
- attach and pin all freplace extensions for a revision;
- atomically update an XDP dispatcher link;
- create or remove a precisely identified TC filter; and
- inspect programs, links, maps, pins, and tracepoints.

Aya objects and file descriptors must not cross into the pure core. The adapter
returns stable observations: IDs, typed pin paths, handles, priorities, and
diagnostics.

Operations that create several kernel resources should use ownership guards so
failure before return does not leak a partially created resource set. Once a
successful observation has crossed the adapter boundary, the core owns the
decision to retain or compensate it.

Any necessary `unsafe` code must be isolated in the smallest possible adapter
crate or module, documented with its safety invariant, and forbidden throughout
the rest of the workspace.

## Store adapter

The implementation uses SQLite behind backend-neutral store contracts. SQLite
retains Go schema version 2 and its migration history. Existing state is never
implicitly migrated, repaired or replaced. JSON persistence has been retired;
existing JSON stores are refused unchanged. The implementation does not use sled.

The store has two classes of operation:

- observations, which return complete domain snapshots suitable for a decision;
  and
- atomic mutations, which preserve their named invariant for every caller.

The adapter is responsible for WAL configuration, foreign keys, prepared
statements, transaction mode, busy timeout, bounded retry, and migration
validation. A retry repeats only an adapter-owned atomic operation, never an
arbitrary core callback.

Where several reads must describe one point in time, expose a cohesive snapshot
query or execute those reads in an adapter-owned read transaction.

## Dispatcher lifecycle

### Implemented: XDP first attach and last detach

The model owns validated interface names, proceed-on masks, the namespace/interface
key, and one-slot dispatcher configuration. A private runtime interpreter performs
forward acquisitions; the pure core owns cleanup ordering and consuming
continuations. Aya objects and filesystem/store receipts remain outside the model.

First attach resolves the interface in the selected network namespace and adopts
the managed EXT program. Under one writer lock it checks that the attach point is
vacant, loads a configured revision, pins the dispatcher and extension link, and
creates and pins the outer interface link. It then publishes the complete snapshot
atomically. SQLite commits the dispatcher header, managed link, and XDP details in
one transaction; JSON publishes one complete file. No pending standalone-link
record is used for this operation. A successful commit ends compensation, including
when cancellation arrives during that commit.

Last detach observes the complete stored snapshot and validates every present
artifact before mutation. It synchronously detaches the outer BPF link before
removing its pin, so an observer retaining another descriptor cannot keep the
interface attachment active. Extension-link and dispatcher-program cleanup are
independent once traffic has stopped. Revision-directory deletion waits for both;
conditional snapshot deletion waits for all owned artifacts. A missing outer pin
is accepted only when its kernel link is absent or proven detached. Mismatched
pins, unexpected revision children, and changed store evidence are refused.

Forward failures retain the original error, unresolved ownership, and every cleanup
attempt. Each pass attempts independent work once, retains blocked dependents, and
never retries inline. `retry_xdp_cleanup` performs one explicit pass over retained
receipts under the same runtime authority. Cancellation can stop admission or
forward attachment before commit; admitted cleanup runs to completion. The CLI
reports one pass and does not persist a recovery queue.

`bpfman-fs` owns descriptor-confined XDP artifact operations and typed removal
receipts. Private `syscall.rs` and `pin_syscall.rs` modules in `bpfman-kernel-aya`
contain the narrowly reviewed unsafe boundary for observation, link creation,
fd-preserving pinning, and synchronous detach. Workspace-law tests preserve all
other lint gates; the filesystem crate inherits the workspace unsafe prohibition.

### XDP dispatcher replacement checkpoint

The implemented milestone attaches a second program to an existing managed XDP
dispatcher, removes either member while the survivor remains active, and finally
detaches the last member. Each nonempty membership change stages a complete new
revision and updates the existing durable outer link. Foreign attachments remain
refused. Current and explicitly selected network namespaces accept `skb`, `drv`,
and `hw` requests. A failed non-SKB first attach retries in SKB mode;
replacement reuses the existing pinned outer link. Driver/SKB traffic and hardware
request fallback are verified on veth; actual offload is unverified.
Attached-program unload uses the same protocol.

Dispatcher replacement exercises the architecture across three adapters. The core owns:

- the attach-point key;
- ordering by priority and deterministic tie-breaker;
- slot allocation and the maximum-program invariant;
- proceed-on mask construction;
- revision selection;
- the complete desired snapshot; and
- the rollback decision for each failure point.

The kernel adapter owns how a revision is loaded, pinned, attached, swapped, and
removed. The store adapter owns atomic replacement of the dispatcher snapshot
and member records.

Replacement must preserve the Go ordering:

1. observe the existing snapshot;
2. compute the complete desired member set and next revision;
3. load and pin the new dispatcher;
4. attach and pin every extension to it;
5. update the existing live XDP link to target the staged dispatcher;
6. atomically persist the complete new snapshot;
7. restore the old live attachment if persistence fails;
8. remove the new resources only after proving they are no longer the live
   target; and
9. remove the old revision after successful persistence.

The store snapshot and live kernel target cannot change atomically together.
Retain the old revision until publication succeeds. The switch capability must
distinguish rejection before mutation from failure after changing the target,
returning ownership and evidence for restoration in the latter case. A rejected
switch leaves the old snapshot and attachment authoritative. If publication fails
after switching, restore the previous target before cleaning the staged revision. If restoration
fails, retain the ownership and evidence required to retry safely; do not discard
resources that may still serve traffic. Preserve the original error and every
cleanup attempt. After successful publication, old-revision cleanup failures must
retain retryable ownership without rolling back the committed membership.

Cancellation before publication follows the same compensation path, including
restoration after a successful switch. An in-flight store commit determines its
own outcome. Cleanup and restoration must finish their admitted pass even when
the forward token is cancelled; retries remain explicit and caller-budgeted.

Implementation and validation checkpoints:

1. Implemented: pure planning and transition tests for deterministic ordering,
   bounded slots, proceed-on configuration, revision selection, and rollback
   dependencies. `plan_xdp_membership` preserves Go's stable ordering by priority,
   unattached before attached, and program name. `XdpReplacement` distinguishes
   rejected switches from failures after mutation and gates staged cleanup on
   successful restoration. `XdpCleanup` distinguishes individual member cleanup
   attempts by stable instruction IDs. Run `direnv exec . make rust-test-xdp-core`.
2. Store portion implemented: `XdpDispatcherSnapshot` validates complete membership
   in contiguous slot order. `XdpReplacementStore` observes and atomically replaces
   an unchanged snapshot under runtime writer authority, retaining receipts on
   failure. Surviving links preserve managed IDs, programs, metadata, timestamps,
   priorities, and proceed-on masks; their slots, kernel extension links, and
   revision change together. SQLite uses schema 2 transactions; new JSON stores
   use format 8; format 7 retains singleton TC; format 6 retains namespace-aware XDP; format 5 retains current-namespace replacement support, with no
   implicit upgrade of older stores. Run
   `direnv exec . make rust-test-xdp-store` for shared contracts and backend faults.
   Kernel portion implemented: `bpfman_kernel::XdpReplacement` loads the complete
   configuration, stages any validated slot/revision, adopts all declared members,
   and conditionally updates the existing outer link using `BPF_F_REPLACE`.
   Rejection returns no switch receipt; post-mutation failure retains both target
   descriptors for restoration. Restoration validates runtime, pin, link, and
   live target, accepts already-restored state on explicit retry, and refuses
   unrelated targets. Run `direnv exec . make rust-test-xdp-switch` for the real
   adapter contracts on both stores. These tests call the adapters directly;
   runtime coverage is listed separately below.
3. Implemented: the public one → two → one → zero lifecycle uses the shared
   stateful fake and both real stores. The fault matrix crosses staging failures
   with cleanup failures for attach and non-last detach, including partial
   acquisitions at either staged extension slot. It checks restoration before
   cleanup, repeated and foreign-runtime retries, cancelled admission, original
   causes and attempt history, and commit winning late cancellation.
4. Implemented: runtime-driven real-kernel traffic tests prove both-member
   execution, proceed-on stopping the second slot, either survivor, durable
   outer identity, and failed attach/detach publication restoring the old chain.
   Direct adapter traffic and identity/failure tests remain separate coverage.
5. Implemented: unchanged Go priority-ordering, slot-reuse, ten-slot capacity,
   configuration-after-detach, and default-proceed-on rebuild scripts run on
   both stores in `rust-check`. The batched `rust-test-scripts` gate
   also admits fill/drain/refill, ten-slot traffic, exact counters, proceed-on
   chains and encoding, priority-zero/name ordering, independent interfaces, and normal-MTU
`xdp.frags` traffic.

Use the forwarding store fault decorator for publication and deletion failures;
no fake store is needed. SQLite `:memory:` remains suitable for adapter tests;
use temporary files for the shared lifecycle's reopening, locking, and receipt
identity checks. Fake-kernel tests establish orchestration and simulated resource
ownership; real-kernel traffic and lifetime tests establish execution behaviour.

TC replacement now persists and reuses the exact kernel-assigned filter handle.
Its signed 84-byte CONFIG remains separate from XDP configuration.

## Filesystem and locking capabilities

Runtime layout is configuration, not a package global. `bpfman-fs` owns an
immutable `RuntimeLayout`, constructed through `TryFrom<PathBuf>` with private
fields and no invalid default value. It validates an absolute, nonempty root
and refuses filesystem-root aliases, then normalises it lexically like Go's
`Layout`, without filesystem access or
symlink resolution. Native non-UTF-8 paths remain supported.

Clap constructs this type at the input boundary. Application operations accept
`&RuntimeLayout`; they obtain the writer lock and database paths through
`lock_path()` and `database_path()`, never by spelling out `.lock` or
`db/store.db` themselves. The default root is defined alongside the layout.
Add further accessors when their consumers exist.

A layout describes where files belong, not whether they exist.
`RuntimeDirectory::open_or_create` refines it into an opened root capability,
without acquiring a lock. This is not `ReadyRuntime`: it proves neither bpffs
mount readiness nor managed-object existence. Future readiness types should
express those additional observations separately.

Mutation entry points requiring serialisation borrow `&RuntimeWriter<'_>` or
are methods on that writer, rather than accepting a target path and an unrelated
lock. `RuntimeDirectory::with_writer` acquires the runtime's lock, rechecks its
inode identity, prepares the database directory, and only then lends the writer
to a callback. It cannot be constructed or cloned by a caller, or escape that
callback. The writer contains both the opened runtime and its low-level
`WritePermit`; the target cannot be substituted. Nested operations borrow the
same writer, rather than acquiring another lock. For example, database creation
is `create_if_missing(&RuntimeWriter)`, not `create_if_missing(path, permit)`.

Opening/creating the root and lock file are necessarily lockless bootstrap
operations. Database-directory preparation requires a writer internally; no
public generic mkdir/delete API is exposed. Raw implementation helpers remain
private. Compile-fail tests exercise authority construction, cloning, escape,
unlocked calls, and the obsolete arbitrary-path-plus-permit combination.

`bpfman-lock` still provides the lower-level `with_write_lock`,
`with_write_lock_file`, and `InheritedWriteLock::with_permit` operations.
Their `WritePermit` proves ownership of one file lock, not authority for any
particular runtime. The filesystem capability acquires via an already opened
descriptor; its diagnostic pathname is never reopened by the lock adapter.

Acquisition uses the same `<runtime>/.lock` and exclusive `flock` protocol as
Go. Timeout and cooperative cancellation govern acquisition only, not work
already running under the lock. Same-thread re-entry fails fast. Helpers own a
duplicated descriptor rather than reopening the path. Closing descriptors,
without an explicit unlock, preserves the lock until the last inherited copy
is closed. The helper launcher will explicitly map its close-on-exec duplicate
and set the existing `BPFMAN_WRITER_LOCK_FD` protocol variable.

The composition root validates input, then opens a runtime-bound `ActiveStore`
and moves it into `Bpfman`. The instance holds private dependencies and exposes
load, unload, get, and list methods; each operation uses the already-adopted
runtime. Shared behavioural tests construct the same instance in setup.
Read methods have no lock argument. Mutations and explicit cleanup retries
acquire writer authority internally, retaining receipts on admission failure. Existing stores open without the giant lock; only absence acquires the
writer and rechecks before initialization. Inside the SQLite adapter, the pure
`plan_store_open` function receives a
`StoreObservation<T>` and the supported schema version, and returns a
`StoreOpenPlan<T>`: create, use existing, or reject incompatible state. Existing
observations carry the version and opaque interpreter-owned evidence. The
interpreter supplies its opened store as that evidence; `UseExisting(store)`
returns it directly, rather than consulting a separate optional handle.
There is no representable "use existing, but no store" combination and no
runtime fallback error for it. Rejection also returns the evidence so any
resource cleanup remains in the interpreter, not pure policy. The core knows
nothing about the evidence's representation and neither clones nor drops it.
Failed observations are errors, never absence. The SQLite adapter applies the
decision within the same lock scope. This is a small explicit sequence, not a
general startup state machine or a separate effect for every mkdir and SQL
statement. The adapter's `create_if_missing` requires the runtime writer, embeds the
authoritative Go migration SQL,
and publishes a complete database without overwriting existing state. Existing
databases are not implicitly repaired or migrated. Startup releases initialization
authority before dispatch. The active store binds the backend to the adopted root
and retains the opened reader handle instead of discarding it after validation.
Cloning that handle performs no I/O and does not retain an old snapshot. SQLite
owns reuse of one idle connection and opens independent connections for overlapping
reads; no mutex is held while queries execute. Mutation preflight explicitly
revalidates a retained handle. The active store never recreates missing state
during an operation. Ordinary
snapshot queries remain read-only and recheck the schema within their own
transaction, with SQLite WAL permitting concurrent readers and a writer.
All read-only commands, including combined store/kernel observations, bypass
the writer lock. The store snapshot and subsequent kernel/filesystem reads are
not one atomic observation: concurrent unload may remove an object between
them. Report that absence without diagnosing inconsistency from it alone.
For XDP network namespaces, the kernel adapter opens a validated namespace fd
and performs interface lookup and outer-link creation on disposable threads.
Each thread enters once and exits; the calling thread never changes namespace.
The synchronous join keeps the writer lock in scope, while acquired link fds
return to the caller for pinning and publication. Retained unload evidence
revalidates namespace-path identity before further effects. Go's XDP path also
uses scoped OS-thread namespace switching; its subprocess helper serves a
different purpose, described below. See the
[implemented namespace contract](../../rust/README.md#explicit-xdp-network-namespaces).

### Mount-namespace helper for uprobes

The implementation uses a hidden subcommand of the same `bpfman` executable,
`bpfman __ns-helper open-uprobe-target ...`. This is a separate child process,
not a separately installed `bpfman-ns` binary. The subcommand selects the mode
explicitly and gives it typed argument parsing, without an inherited environment
variable changing normal CLI behaviour. Hidden means omitted from normal help;
the helper must still validate its arguments and inherited descriptors.

Dispatch this mode at the start of `main`, before ordinary signal handling,
store construction, or any other initialization that starts threads. The child
calls `setns()` directly from synchronous Rust while still single-threaded; it
does not need Go's pre-runtime C constructor. Keep helper dispatch and execution
in a private binary module, with process launching behind an injected effect
boundary so the reusable `Bpfman` API does not expose CLI mechanics.

Preserve the current Go helper's division of responsibility:

1. The parent launches the same executable with the target mount namespace and
   target lookup arguments, an inherited Unix socket, and a duplicate writer-lock
   descriptor using the existing `BPFMAN_WRITER_LOCK_FD` protocol.
2. The child enters the target mount namespace, resolves and opens the target
   binary, and sends its file descriptor to the parent through the socket using
   `SCM_RIGHTS`. It performs no BPF attachment and exits without switching back.
3. The parent attaches through `/proc/self/fd/<received-fd>` and pins the link in
   its own namespace. Attachment ownership, receipts, and compensation remain
   with the parent. Helper errors propagate as operation failures; the parent
   closes transferred descriptors and reaps the child on every outcome.

The legacy Rust helper instead attached inside the target mount namespace and
switched back to pin the link. Retaining Go's file-descriptor handoff keeps BPF
effects and their cleanup in the parent while isolating target filesystem lookup
in the child. File and bare library-name lookup are implemented. For a positive
process filter, the parent reads maps through the proc root that opened the namespace.
The child resolves remaining library names from the target namespace cache.

### Object creation and deletion boundary

The invariant is confinement to the supplied runtime root, not merely a blacklist
of dangerous paths. Every managed-object lookup, creation, rename, and removal
must remain within the directory authority adopted for that runtime. A prepared
runtime must hold an opened, verified root directory and resolve descendants
relative to it, with no absolute-path override, parent traversal, symlink escape,
or unintended mount crossing. Per-operation subtrees further narrow authority.
Checking path strings and then reopening by absolute path is not sufficient.
`RuntimeLayout` remains configuration only. `RuntimeDirectory` now holds an
opened root and performs directory/lock operations through Linux `openat2`,
with no symlinks or unintended descendant mount crossings. Root adoption may
cross mount points such as `/run`; unsupported kernels fail closed. The lock
must be a singly linked regular file, and replacement during acquisition is
rejected before lending authority. Tests also cover symlinked roots/ancestors,
root-path replacement, lock/database-directory replacement, and interoperation
with the Go-compatible pathname flock protocol in another process.

The filesystem capability adopts directory identity, not a permanently fixed
pathname. This is cooperative locking, not a sandbox against other processes
with authority to replace directories or lock inodes. Participants must keep
the lock inode stable during operations; the acquisition recheck does not
prevent arbitrary later external replacement.

SQLite is intentionally a separate boundary. `bpfman-store-sqlite` uses ordinary
rusqlite operations; SQLite owns database, journal, WAL, and shared-memory access.
We do not implement a custom VFS or manually route those auxiliary files through
managed-object cleanup. `RuntimeWriter::database_path` is an explicit pathname
handoff, not descriptor-relative confinement against external replacement.
Runtime directory authority and the SQLite adapter must not claim otherwise.
WAL interoperability with Go remains required and tested.

`bpfman-fs` owns the filesystem representation of runtime objects: both where
they live and how they are created or removed. Prepared load operations pin
programs and maps, publish bytecode, and remove only owned artifacts, using typed
receipts and `&RuntimeWriter`. Future link operations follow the same boundary. The core emits object-level intent; the runtime routes it to
that capability. Callers must not join path fragments or pass arbitrary paths
for deletion. A layout change then remains local to the filesystem adapter.

One private removal module is the only workspace-owned home for unlink/rmdir
primitives. Clippy permits raw unlinkat only within that module, rather than
its entire crate. No recursive deletion is implemented.
Third-party temporary-file and SQLite cleanup remains dependency-owned and is
not a way to delete managed objects. Current cleanup revalidates parent and
artifact identity and refuses symlinks and unexpected children. Like the writer
lock, this is cooperative: it does not sandbox privileged processes replacing
entries between a check and its syscall.

The removal boundary must refuse `/`, the configured runtime root, bpffs mount
root, and collection roots, including equivalent spellings. Every object target
must be a strict owned descendant with the expected identity and object kind.
Root refusal is a backend invariant as well as input validation; it must not
depend solely on callers using the constructors correctly. The lock inode must
never be unlinked as part of object cleanup.

Preserve the tests in Go's `fs/safe_test.go` and `fs/bpffs_ops_test.go`: traversal
outside the hierarchy, mount-root removal, malformed object names, and sibling
preservation. Strengthen actual string-prefix coverage with `programs` versus
`programsX`. Add filesystem-root aliases, symlinked ancestors/targets,
unexpected file types, and replacement-race cases. Lexical checks or a
canonicalise-then-delete sequence cannot by themselves prevent symlink races;
the implementation must use anchored directory descriptors and constrained
traversal, and must not cross unintended mount points. Refusal tests for host
roots use pure validation or an instrumented syscall boundary, never a real
destructive call. Actual deletion tests are confined to owned temporary trees.

Program, link, map, dispatcher, and bytecode paths must be distinct types.
Conversion back to a general path should occur only at the filesystem or kernel
edge.

## Synchronous concurrency

The domain and core crates are synchronous and runtime-independent. They contain
no futures, executor handles, mutexes, or async traits.

The new workspace stays synchronous throughout, including adapters and front
ends. Do not introduce async/await, Tokio, other async runtimes, or synchronous
wrappers around async libraries. Kernel operations and rusqlite run directly
on operation threads. Concurrent callers use ordinary threads and scoped
locking. Future server transports must respect this constraint.

SQLite access remains on rusqlite. Connection reuse and any future synchronous
pooling belong inside the backend adapter, without changing the `Bpfman` API.

The existing cross-process writer-lock and SQLite WAL model remain part of the
compatibility contract:

- mutating operations serialise where required;
- read operations proceed without the writer lock; and
- conditional load locking for shared maps remains explicit and testable.

## Error model

Errors have three layers:

1. domain errors, such as an incompatible attach type, missing map owner,
   dispatcher capacity, or unmanaged program;
2. classified effect failures on which the core may act, such as not found,
   conflict, unsupported, permission denied, interrupted, or backend failure;
   and
3. concrete adapter errors retaining the Aya, SQL, I/O, registry, or protocol
   source chain for diagnostics.

Library crates should use typed errors. The binary composition layer may use a
general report type. Error strings are context, not identity; gRPC status and
CLI exit mapping must use structured variants.

An operation failure should preserve its primary error and separately record
rollback failures in the returned report, not just in logs. A rollback failure
must not replace the error that caused rollback or skip unrelated cleanup.
Clean compensation and unresolved residue must be distinguishable. After a
successful commit, a reporting failure is not permission to compensate the
committed operation.

### Signals and cooperative cancellation

The normal CLI path, after excluding namespace-helper mode, installs `SIGINT`
and `SIGTERM` handling before preparing the request or opening the store.
The first signal requests cancellation through a caller-owned
`Cancellation`. Signal-safe handlers record/wake only; an ordinary signal thread
translates delivery into the library request. A second signal forces immediate
exit (130 for INT, 143 for TERM), explicitly abandoning graceful cleanup. The
signal implementation is confined to the binary; libraries install no handlers.

`Bpfman` remains reusable across independent callers. Each operation has an
explicit `*_with_cancellation` entry point; convenience methods use an independent
uncancelled token. Cloning a token shares one request; creating another token
keeps cancellation independent. Tokens have no reset operation. Startup and ELF
preparation also accept cancellation. Existing-store reads still bypass the
writer lock. Lock waiting checks cancellation with a maximum 25 ms backoff when
a token is supplied, and checks again after acquisition before admitting work.
This is a polling interval, not a bound on scheduling or filesystem latency.

Cancellation is observed at safe boundaries, not by interrupting arbitrary
adapter calls:

- Preparation and read operations check before and after blocking observations;
  full views also check between kernel queries. A single query or syscall may
  still take time to return.
- Missing-store initialization can cancel admission. Once initialization starts,
  its atomic publication finishes; cancellation may leave an empty valid store.
- Loading checks before each forward effect. Before commit, cancellation becomes
  the primary failure and uses the same receipt-bearing compensation interpreter
  as adapter failures. The writer lock remains held through cleanup.
- Once the commit effect starts, its actual success or failure wins over a later
  request. Successful commit ends compensation authority. Result observation
  and output still describe the committed program; late cancellation cannot
  turn success into a claim that no program was loaded.
- Unload checks during preflight and immediately before teardown. After admission
  to destructive work, finish the full pass, respecting dependencies and retaining
  both successful attempts and failures. Removing an existing pin cannot generally
  be undone.
- Compensation attempts each independent instruction once even if cancellation
  arrives during cleanup. It preserves the original failure and unresolved
  receipts. Explicit retry may cancel lock admission without losing those
  receipts, but an admitted pass runs to completion. No automatic retries follow
  a signal.

An operation that stops for a signal reports cancellation and exits 130 or 143
after unwinding and flushing telemetry. A completed mutation retains its real
success or failure status even if the token was set concurrently. Cleanup errors
and unresolved work remain visible. Retained receipts are in-process evidence,
not persisted recovery jobs; they do not survive process exit. No crash, power
loss, or forced-termination recovery guarantee is added.

Tests inject cancellation at production effect boundaries, cross cancellation
with cleanup failures, retain history across explicit retries, and exercise the
same lifecycle against SQLite and JSON. Separate subprocess tests send real
signals during startup and mutation lock contention, check trace flushing, and
prove that a second signal terminates an unresponsive operation.

## Compatibility contract

Until an intentional compatibility change is approved, the Go implementation
defines expected behaviour for:

- protobuf services and messages;
- CLI syntax, JSON shapes, and exit behaviour;
- program and link identifiers;
- SQLite schema, migrations, and stored semantics;
- bpffs, bytecode, dispatcher, and image-cache layout;
- cross-process locking;
- supported program and attach types;
- dispatcher ordering, proceed-on encoding, and embedded C ABI;
- XDP, TC, and TCX attachment semantics;
- map ownership and shared pin cleanup;
- OCI pull policies, authentication, signature policy, and cache admission;
- namespace behaviour;
- error classification exposed to callers; and
- inspection and residue reporting.

The Rust implementation may improve internal diagnostics and type safety while
remaining compatible at these boundaries.

The Go and new Rust processes must never mutate one runtime concurrently. Tests
may run them sequentially against copied state or isolated runtime roots.

### `bpfman-shell` as the parity harness

The existing test DSL is a major part of the migration strategy, not merely a
test suite to run at the end. The corpus contains 132 shared `.bpfman`
end-to-end scripts plus eight Rust-only DEVMAP scripts covering program and link lifecycles, dispatcher rebuilds,
ordering and proceed-on behaviour, map sharing, namespaces, OCI images, CLI
errors, persistence, traffic, and cleanup.

`bpfman-shell` is especially valuable because its `bpfman` builtin executes a
CLI subprocess. It does not call the manager to perform the operation. The
subprocess is selected by `BPFMAN_BIN`, defaulting to `bpfman` on `PATH`, and
the builtin automatically requests JSON where the command supports it. The Go
shell then decodes that JSON into the current Go result types and exposes typed
values to the DSL. Existing scripts can consequently run unchanged against a
Rust binary while retaining the mature Go runner, fixtures, assertions,
process cancellation, and cleanup machinery.

This gives the parity suite several independent checks:

- the Rust CLI must accept the same arguments and return compatible exit
  statuses and stderr diagnostics;
- structured stdout must decode into the existing Go result vocabulary;
- DSL assertions check the fields and relationships on which callers rely;
- setup and stimulus builtins create namespaces, interfaces, traffic, and
  process targets independently of the implementation under test; and
- traffic and kernel observations demonstrate real behaviour rather than only
  self-consistent stored state.

Successful Go decoding proves structural compatibility for decoded and
asserted fields, but it is not a byte-for-byte JSON check: Go decoding permits
unknown and omitted fields. Focused golden tests remain necessary where exact
field presence, ordering, text output, stderr, or exit codes are public
contracts.

There are two CLI execution paths in the corpus and both must select Rust:

1. the typed `bpfman` builtin uses the absolute path in `BPFMAN_BIN`; and
2. scripts that deliberately use `exec bpfman`, including commands nested in a
   namespace shell, resolve `bpfman` through `PATH`.

The parity runner must therefore set `BPFMAN_BIN` to the absolute Rust binary
and put that binary's directory before the directory containing the Go-built
`bpfman-shell` on `PATH`. Setting only `BPFMAN_BIN` silently leaves raw
`exec bpfman` calls testing the Go binary. The `run-e2e-scripts` Make target now
accepts `BPFMAN_UNDER_TEST`, defaulting to `$(BIN_DIR)/bpfman`, and sets both
paths consistently inside `sudo`. The selected executable must be named
`bpfman`. Unprivileged process-fixture tests exercise the selection paths;
behavioural parity still requires the real CLI and kernel-backed corpus.

The Go shell and script runner remain test infrastructure throughout the
rewrite. They are intentionally outside the new Rust workspace and are allowed
to build Go code; the rule against building existing Rust code remains
unchanged. Shell language tests under `cmd/bpfman-shell/testdata/` validate the
runner itself, while the scripts under `e2e/scripts/` validate bpfman behaviour.
Only the latter form the implementation-parity corpus.

Parity runs obey these rules:

- run the Go and Rust implementations sequentially, with the suite-wide lock
  held and residue removed between them;
- begin with the same bytecode mode, configuration, fixtures, kernel, and
  script selection;
- use the existing script labels and exact-test selection to grow an explicit
  per-feature parity manifest;
- treat a script as implemented only when the unchanged script passes against
  Rust; do not maintain a weakened Rust-specific copy;
- retain serial and exclusive scheduling annotations and exercise the parallel
  and stress lanes once a feature reaches basic parity; and
- run both file-bytecode and image-bytecode modes before declaring the related
  capability complete.

The primary differential result is semantic: the same script passes against
each implementation. Normalized Go/Rust output comparison is an additional
tool for stable read-only commands, not a prerequisite for every script because
kernel IDs, pin paths, timing, and diagnostics may contain run-specific data.

## Testing strategy

### Pure core tests

The core should carry most behavioural coverage:

- table-driven transition tests;
- exhaustive small-state exploration where practical;
- property tests for ordering, bounded slots, uniqueness, and idempotence;
- failure injection at every emitted effect;
- rollback-order tests;
- event-trace replay; and
- crash-cut models describing the observable state after interruption between
  any two effects.

These tests require no root privileges, bpffs, SQLite, network, or async
runtime.

### Adapter contract tests

Each effect adapter should have a contract suite covering both success and
partial failure. SQLite tests use temporary databases and the real schema.
Kernel tests use the smallest available test boundary first and reserve a real
kernel for behaviour that cannot be simulated meaningfully.

Generic outside-in lifecycle scenarios inject failures through store operations,
not through SQL or serialized-file edits. The privileged Rust integration tests
use the public runtime API, real kernel/filesystem effects, and a `Faults<S>`
store decorator. CLI and DSL acceptance inspect public output and artifacts.
Backend-specific adapter tests retain SQL triggers and direct state inspection
where they test SQLite's own guarantees. A second store backend must run the
same generic scenarios in addition to its own persistence-format tests. SQLite
and JSON now run the same lifecycle, CLI, and unchanged tracepoint and admitted
XDP DSL scenarios, with backend selection confined to setup. The runtime and pure
crates did not need backend-specific branches.

The JSON adapter publishes versioned whole-file snapshots through descriptor-
relative filesystem operations under the runtime writer. Program and private
map-set membership commit together. Deletion receipts bind the runtime, store
identity, and record generation; failed deletion retains the receipt. Publication
errors precede the atomic rename and therefore authorize compensation safely.
Interrupted staging can be reused without changing published state. Runtime state
lives under `/run`; power-loss durability is outside this contract. XDP deletion
receipts additionally bind the complete dispatcher/member snapshot, so a retry
cannot delete a replacement snapshot.

The CLI selects `sqlite` (default) or `json` with `--store` / `BPFMAN_STORE`.
Both occupy the same runtime store slot, so a format mismatch is rejected rather
than opening an independent inventory. Existing state is never converted implicitly.

Preserve the value of Go's stateful fake kernel (`manager/fake_kernel_test.go`).
An in-memory effect interpreter should track IDs, programs, links, pins, and
dispatcher revisions, enforce resource invariants, and support deterministic
failure injection. This complements pure transition tests with full runtime
tests for rollback ordering, resource lifetime, and residue. Real-kernel tests
still establish verifier, syscall, namespace, and traffic guarantees.

SQLite uses explicit SQL through `rusqlite`, following the successful Go store
design. Tests embed the existing Go migration SQL with `include_str!`; there is
one schema authority. An ORM and a second schema representation are unnecessary
for this migration.

### Compatibility and differential tests

Prioritize binary behavior against the unchanged `.bpfman` corpus before expanding
Rust-specific packet scenarios or tuning execution speed. There are 167 scripts:
50 shared scripts and 30 Rust-only scripts carry `rust=ok`, admitting
80 scripts against Rust on each store. The remaining 87 are unselected, not
established failures. Add `rust=ok` only after the script passes against Rust with
both SQLite and JSON in file-bytecode mode. Preserve existing assertions and
scheduling labels.

Rust-only scripts additionally carry `#pragma labels={"rust-only":"true"}`.
`BPFMAN_E2E_IMPLEMENTATION=rust` admits them; the default `go` skips them regardless
of selector. The explicit implementation setting is independent of binary path
selection via `BPFMAN_UNDER_TEST`. Shared parity is selected with
`rust=ok,!rust-only,!external`; all admitted Rust acceptance uses
`rust=ok,!external`. Rust-only scripts cover already implemented Rust behaviour;
they do not establish Go parity or, by their label alone, show that Go cannot
support the same scenario.

The normal gate now runs one parallel Go-runner batch per backend, replacing the
individual script launches in serial Rust wrappers. Backend batches remain
sequential because separate runners hold the shared suite lock. Each batch
checks a nonempty manifest, a PASS for every selected script, empty final
inventories and no managed artifacts. The existing interface pool, scheduler,
serial/exclusive pragmas, cleanup and failure reporting remain authoritative.

### Testing migration audit (8 October 2026)

Externally observable behaviour belongs in `.bpfman` scripts. Existing corpus
coverage comes first; new scripts fill gaps in implemented functionality. Reuse
existing syntax and helpers before adding specific runner support. Unit tests
remain valuable for small internal decisions and must be quick. Integration
contracts that perform I/O or need internal failure injection remain distinct
from unit tests, even when they run without root.

The test-target inventory across the new workspace has been reviewed by family:

| Existing tests | Destination and current status |
| --- | --- |
| Model validation, XDP/TC ABI, core transitions, CLI parsing and output formatting | Keep fast Rust unit tests. `rust-test-unit` runs library/binary unit targets; 92 tests reported 0.60 s aggregate execution, excluding build/startup. |
| Workspace laws and compile-fail ownership/confinement examples | Keep Rust architecture/type contracts; separate from the fast unit target. |
| Runtime load, compensation, store, link, XDP and unload unit modules; `kernel_lifecycle` and `tests/lifecycle/*` | Keep internal failure-injection and ownership contracts. Real store/file effects make these integration contracts where applicable; do not duplicate their ordinary external outcomes as packet matrices. |
| Filesystem layout/directory/artifacts/unload/snapshot and flock tests | Keep adapter contracts for descriptor confinement, replacement races and process locks. Filesystem/process timing is not unit-test execution. |
| SQLite/JSON adapter tests and shared store/link/XDP/TC/concurrent-store contracts | Keep atomicity, version, receipt and persistence-format integration contracts. Shared CLI behaviour belongs in scripts. |
| Existing tracepoint/XDP/TC DSL wrappers and XDP/TC corpus modules | Migrated to two backend-wide parallel script batches; obsolete wrappers removed. All 42 existing script bodies are unchanged. |
| DEVMAP/DEVMAP_HASH unicast packet scenarios | Forwarding, fallback, continuation, live updates, both survivors, payload/fragment evidence and map identity moved to eight parallel Rust-only scripts. Rust retains publication-failure restoration and adapter-lifetime checks. Both stores passed. |
| Process-signal policy formerly under the CLI unit module | Moved to `tests/signal_policy.rs`; still runs in the normal userspace integration gate. Deterministic in-flight/second-signal mechanics need internal access. |
| `cli`, `load`, `unload` integration targets | Reviewed assertion groups against the corpus below. Retain process parsing, no-effects preflight, unsupported-surface, persistence and captured-input contracts. Public load/global-data/unload outcomes run in scripts. |
| `signals`, `telemetry`, `cancellation`, `kernel_observations`, `sqlite_compatibility`, `e2e_selection` integration targets | Retain internal/process, cross-implementation persistence and wiring contracts separately; remaining public-scenario extraction is pending. |
| Real-kernel CLI helper | Ordinary file capture, record/get/list/quiet-list and unload assertions moved to shared scripts. Retain provenance ownership, input-before-effects, foreign pin/map refusal and output failure after commit. |
| Real-kernel TC CLI and ordinary XDP/TC replacement paths | Four parallel lifecycle scripts cover XDP modes/fallback, stopping/continuation and either survivor, plus TC signed continuation, stop, detach, attached unload and CLI output. Two duplicate TC CLI kernel wrappers are removed. Kernel publication, retirement, ownership, cancellation, foreign-filter coexistence and retry contracts remain. |
| Real-kernel batch CLI and remaining normal lifecycle paths mixed with faults | Reuse the admitted corpus first, extract any missing public assertions, then remove duplicates. Keep injected failures, cancellation and retained receipts. Remaining extraction is pending. |
| TX/direct REDIRECT, ordinary and jumbo frames | Eight parallel scripts cover modes, continuation, both survivors and full payload/fragment evidence. Rust retains two post-failure captures per scenario, snapshot restoration, ownership and cleanup checks. Both stores passed. |
| Ordinary/jumbo DEVMAP/DEVMAP_HASH broadcast | Eight parallel scripts cover driver/SKB forwarding, ingress exclusion, empty/sparse maps, live updates, continuation and both survivors. Jumbo cases retain full payload/fragment counters and exact filtered `EOPNOTSUPP` rejection of cloning. Rust retains post-publication-failure traffic, exact map contents, ownership and lifetime checks. Both stores passed. |
| Native DEVMAP/DEVMAP_HASH egress | Eight parallel scripts cover ordinary PASS/DROP, hash jumbo PASS/DROP, array jumbo rejection, exact context/fragment counters, live updates, replacement/survival and forwarding after managed unload. Rust keeps publication/teardown failures, restoration and map-held lifetime checks. Both stores passed. |
| Jumbo PASS and mixed-fragment membership | Two parallel driver/SKB scripts cover single/two-member execution, stopping, normal-MTU mixed membership, restored jumbo operation, both survivors and native jumbo rejection. Rust retains post-publication-failure traffic and internal dispatcher ABI flags. Both stores passed. |
| XDP attach/switch/unload/netns and TC unload modules | Remaining packet/lifecycle migration candidates. Separate ordinary externally observable scenarios from real-kernel recovery evidence. Do not remove coverage or label migration complete until equivalent scripts pass on both stores. |

These are incremental migration slices, not a claim that all Rust behavioural
tests have moved. Next: migrate remaining ordinary lifecycle/CLI scenarios using
the same runner. No new
bpfman functionality is needed for that migration.

A representative pre-migration DEVMAP test took 40.83 s and performed 88 captures.
Its 300 ms observation windows alone accounted for 26.4 s. The shared helper sends
three marked frames per wave, checks source/local/redirected delivery, detects
duplicates and payload damage, and checks fragment reads through BPF counters.
The new scripts share the setup for both survivor choices; Rust retains just the
two post-failure packet checks per scenario. Observation windows have not been
shortened. The eight scripts passed together in about 40 s per backend.

#### CLI load/unload and TX/direct REDIRECT follow-up

At the CLI/delivery checkpoint the corpus had 149 scripts, with 62 admitted
against Rust: 48 shared Go/Rust scripts and 14 Rust-only scripts. The three
newly admitted existing scripts passed unchanged on both SQLite and JSON; only `rust=ok` header labels
were added:

- `TestLoadWithMetadataAndGlobalData`: metadata/global-data load, get and list.
- `TestLoadGlobalData_UnknownKeyRejected`: real globals round-trip; unknown names fail.
- `TestLinkMetadata_DispatcherRebuildPreservation`: independent link metadata
  survives rebuilding an XDP dispatcher.

The new shared `TestProgram_FileLifecycle` fills the remaining ordinary CLI gap:
exact captured ELF bytes in file mode, complete record equality after get/list,
quiet-list membership, unload and disappearance of the program pin/bytecode.
It passed against Go (SQLite), and Rust with both stores. The existing exhaustive
`TestTracepoint_LoadAndGet` and `TestXDP_LoadAndGet` cover load/get kernel status,
map observation shapes, license and source/name fields. Duplicate assertions
were removed from Rust's real-kernel CLI helper only after these scripts passed.

The nonprivileged CLI assertions were reviewed as follows. A shared error outcome
does not replace a check that invalid input caused no source/runtime effects.

| Rust assertion group | Script coverage or reason to retain |
| --- | --- |
| `cli`: invalid flags, timeout, runtime roots, IDs, link requests and XDP config | Retain process-boundary checks, including stdout/exit classification and runtime noncreation. They do not require packet tests. |
| `cli`: help, version, absent/unimplemented commands | Retain executable identity, experimental scope and unsupported-command contracts. |
| `cli`: selected store reopens/refuses another format | Retain backend selection and persistence-format refusal; shared scripts select the backend rather than reinterpret another backend's files. |
| `load`: malformed programs/options and unsupported program families/tracepoint options | Retain rejection before any source access or runtime setup. The mismatch corpus also needs unsupported probe/TCX families. |
| `load`: registry credentials and native non-UTF-8 paths | Retain redaction and native-path process contracts; no network/kernel load is needed. |
| `load`: unknown/wrong-size globals, malformed/missing local ELF | Unknown-key outcome is shared with `TestLoadGlobalData_UnknownKeyRejected`; retain no-runtime-effects checks and wrong-size cases. |
| `load`: batch captured ELF and duplicate/missing selections | Retain `PreparedProgram` ownership: replacing the source after preparation must not change the captured batch. This is an API/input-lifetime contract. |
| `unload`: malformed/unsupported operands | Retain parsing before runtime setup, including explicit rejection of unsupported `--ignore-missing`. |
| `unload`: missing ID initializes an empty store without bpffs objects | Retain nonprivileged startup/effect-boundary evidence. Successful ordinary unload is covered by the file-lifecycle and existing load/get scripts. |
| `unload`: unsupported persisted state unchanged | Retain the backend-specific fixture and byte-for-byte preservation check. |
| Real-kernel CLI: provenance, foreign live program/map pins, `/dev/full` after load/attach | Retain private ownership receipts and post-commit output-failure contracts; ordinary success is now scripted. |

Three additional existing scripts were executed unchanged against both Rust
stores and remain **untagged**, with the same incompatibilities on each store:

| Script | Observed gap |
| --- | --- |
| `TestUnload_IgnoreMissingIsIdempotent` | Rust says `managed program … not found` instead of `does not exist`, and rejects `--ignore-missing`. |
| `TestLoad_RejectsSectionTypeMismatch` | Probe/TCX families are unsupported; the supported XDP mismatch says `selected ELF program is not XDP` rather than the expected `program type mismatch`. |
| `TestLoad_SurfacesVerifierLog` | The fixture selects a kprobe, rejected as unsupported before verifier execution. This does not establish a verifier-log failure for supported Rust program types. |

No flags, diagnostics or program families were implemented merely to admit those
scripts, and their assertions were not changed.

Eight new `TestXDP_TX_*` / `TestXDP_Redirect_*` scripts reuse
`e2e/xdp-delivery.bpfman`: driver/SKB modes times 64/8014-byte frames times TX/direct
REDIRECT. Each checks terminal versus continued action, a DROP tail, both survivor
choices, stable outer link identity, and ordinary local delivery after last detach.
Jumbo counters independently prove multi-buffer input plus tail and cross-buffer
reads for every executing member and receiving observer. Captures retain exact
delivery counts, duplicate detection, full payload checks and the 300 ms window.
The eight ran concurrently alongside the file-lifecycle script in about 18 s per
Rust backend. Final program/link/dispatcher inventories were empty.

Unlike the earlier DEVMAP admission labels, these new delivery scripts were also
compared with Go before choosing their labels. Ordinary driver TX and REDIRECT
passed and are shared. The six SKB/jumbo cases are Rust-only: Go attached in driver
mode despite the SKB configuration, and all jumbo cases failed to attach the
fragment observer on the MTU-9000 receiving peer (`numerical result out of range`).
This demonstrates Rust acceptance beyond the tested Go paths, without claiming
Go cannot support other SKB or jumbo topologies. A final Go run passed the three
shared new scripts and skipped all six Rust-only scripts.

Rust's direct-delivery matrix still injects failed attach and non-last detach
publication for both actions, continuation settings and survivor choices on each
mode/store/frame size. Only the two post-failure packet waves remain there:
48 to 16 captures per matrix invocation. No fault, restoration, ownership or
cleanup assertion was removed. The full workspace/kernel gate is the final
checkpoint validation; its result is recorded with the current checkpoint above.

#### Ordinary DEVMAP broadcast follow-up

At this checkpoint the corpus had 153 scripts, with 66 admitted against Rust:
50 shared Go/Rust scripts and 16 Rust-only scripts. Four new `TestXDP_{Devmap,DevmapHash}_Broadcast_`
wrappers cover ordinary driver/SKB broadcast through the existing Go runner.
Each script owns a pooled private namespace with three veth pairs; scripts run
in parallel without serial/exclusive labels. The existing delivery probe already
supports the fourth capture interface, so no runner or probe changes were needed.

Both ingress-exclusion settings cover empty maps, ignored lookup key 99 and PASS
fallback, ingress-only targets, complete fan-out, deletion/repopulation and live
retargeting, stable dispatcher revision during map updates, ordered replacement,
both survivor choices, last detach and eventual pin cleanup. Explicit REDIRECT
continuation suppresses copies and reaches DROP; exhausting the chain returns
PASS. Packet waves check exact counts at sender, local ingress and both sinks,
complete payloads, duplicate detection and executing-member counters. Map ID and
complete entry snapshots remain stable across replacement and both survivors.
The array uses keys 0/1/2; hash keys 7/0x80000001/0xffffffff exceed its capacity
value. Both survivors share the forwarding preamble rather than repeating it.
Initial four-script batches passed on both Rust backends, with empty final
program/link/dispatcher inventories. The final helper also retains zero redirect
errors per wave through the existing tracepoint fixture, filtered by map ID and
ingress ifindex; it checks the running tracefs field layout before attaching.
These filters isolate error evidence from other parallel scripts.

Go comparison passed both ordinary driver scripts on SQLite and JSON. Its two
requested SKB cases
completed the packet assertions but attached in driver mode (1 rather than 2),
despite the supplied per-interface SKB configuration. Those two wrappers are
Rust-only; the driver wrappers are shared. This records the tested mode-selection
gap without claiming Go cannot support another SKB topology. The final Go run
with zero-error observation passed both shared scripts and skipped both Rust-only
scripts on each store, with empty program/link/dispatcher inventories. No
production functionality, persistence, dependency or Aya change was needed.

Only after script acceptance on both stores were ordinary success captures
removed from Rust's broadcast matrix: 72 to 8 packet waves per ordinary matrix
invocation (two after injected publication failures in each of four scenarios).
Exact map keys/values, snapshot restoration, stable outer identity, either
survivor, map-held lifetime, final reclamation and empty inventories remain.
The separate successful continuation lifecycle now runs in scripts for ordinary
frames. Jumbo broadcast remains unchanged, including fragment/tail/boundary
reads, single-target forwarding, filtered redirect-error observation and exact
`EOPNOTSUPP` rejection of cloning on Linux 6.18.54. The next follow-up migrates
jumbo broadcast; egress remains pending.

#### Jumbo DEVMAP broadcast follow-up

At the jumbo broadcast checkpoint the corpus had 157 scripts, with 70 admitted
against Rust: 50 shared Go/Rust and 20 Rust-only. Four new
`TestXDP_{Devmap,DevmapHash}_Broadcast_{Drv,Skb}_MultiBuffer`
wrappers extend the same helper to 8014-byte frames and MTU 9000. No runner,
probe, production, persistence, dependency or Aya changes were needed. Each script
uses a pooled private namespace; both survivor choices share their setup and all
scripts remain parallel without serial/exclusive labels.

The jumbo wrappers repeat the ordinary lifecycle: both ingress-exclusion flags,
empty and ingress-only maps, ignored lookup key 99 and PASS fallback, full maps,
delete/retarget/repopulate, unchanged revision during updates, ordered replacement,
both survivors, last detach and explicit REDIRECT continuation. Single eligible
targets receive complete payloads without duplicates. Every executing member and
receiving observer independently proves genuine fragments, intact tail bytes and
reads across the linear/fragment boundary. Local PASS and DROP-tail stopping remain
explicit assertions rather than inferred from missing sink traffic.

Linux 6.18.54 rejects multi-buffer cloning when more than one destination is
eligible. Those waves require zero copies at all four capture points and exactly
three filtered redirect errors, all `EOPNOTSUPP`; every other wave requires zero
errors. The existing tracepoint fixture filters by the original map ID and ingress
ifindex, with its field layout validated against tracefs, so other parallel scripts
cannot satisfy or contaminate the evidence. Continuation cancels REDIRECT before
execution and therefore requires no redirect errors, even with a full map.

The initial eight-script ordinary/jumbo batches passed against Rust JSON and
SQLite in 35.96 s and 38.63 s respectively, with empty program/link/dispatcher
inventories. Go comparison on both stores passed the two ordinary driver scripts
and failed all four jumbo scripts while attaching the receiving fragment-aware
observer at MTU 9000: `numerical result out of range` (`ERANGE`). Jumbo wrappers
therefore carry `rust-only=true`. This establishes the observed receiving-topology
boundary; it does not establish whether Go could support jumbo broadcast with a
different setup. The already Rust-only ordinary SKB wrappers were skipped in this
comparison. No assertion was relaxed to admit Go. With final admission labels,
both Go backend runs passed the two shared ordinary driver scripts and skipped
the six Rust-only broadcast cases, with empty final inventories (20.86 s SQLite,
21.56 s JSON).

After both Rust stores passed, duplicate jumbo success captures and the separate
successful continuation lifecycle were removed from Rust. Each jumbo matrix now
uses eight packet waves instead of 72: two after injected attach/detach publication
failures in each of four exclusion/survivor combinations. Across eight jumbo matrix
invocations, that removes 512 serial captures (153.6 s of observation windows).
The retained waves still require fragment evidence and exact cloning errors after
restoration. Exact snapshots, restoration attempts, map keys/values and ID, ordered
membership, stable outer identity, both survivors, map-held ownership, eventual
reclamation and empty final inventories/artifacts remain Rust integration checks.

The jumbo DEVMAP broadcast migration passed the complete
`direnv exec . make rust-check` gate: formatting, Clippy, userspace and compile-fail
contracts, Rustdoc and all 98 real-kernel tests, with none failed or ignored.
Both backend batches verified all 70 admitted scripts and empty final inventories
and artifact collections. The kernel stage took 1124.80 s (18m45s), compared with
1180.41 s (19m40s) at the ordinary broadcast checkpoint. These are local run
measurements, not a controlled benchmark. Makefile lint and canonical DSL
formatting also passed.

### Native egress testing follow-up

At the egress checkpoint the corpus had 165 scripts, with 78 admitted against Rust: 50 shared Go/Rust
and 28 Rust-only. Eight new
`TestXDP_{Devmap,DevmapHash}_Egress_{Drv,Skb}_{Linear,MultiBuffer}`
wrappers use the existing pooled namespace, scheduler, DSL and `devmap-egress`
packet-probe command. No runner, probe, production, persistence, dependency or
Aya changes were needed. Backend batches remain sequential; these scripts run
in parallel without serial/exclusive pragmas.

Six positive scenarios cover ordinary native egress on both map types and genuine
8014-byte DEVMAP_HASH egress. They require native XDP program IDs, no managed
interface links, rejection of interface attachment after CLI/store reopening,
empty-map fallback, PASS delivery, DROP consumption, live PASS/DROP replacement,
and unchanged dispatcher revision during map updates. Invalid extension and
fragment-incompatible updates must return `EINVAL` and leave the complete map
unchanged. Hash maps retain their unrelated `0xffffffff` entry at full capacity;
lookups return the exact output ifindex and program ID rather than the update FD.
Ordered dispatcher replacement and surviving redirect retain outer-link identity
and all map entries. Last detach restores local PASS.

Every wave validates complete payloads without duplicates and exact ingress,
tail and egress execution counts. Egress counters also prove input/output
interface context. Jumbo receiving/executing counters independently require genuine fragments,
intact tail bytes and successful reads across the linear/fragment boundary.
Managed PASS/DROP unload removes program pins and records while map-held egress
continues executing. Temporary pins retain only counter maps for observation;
they do not retain program FDs and are removed before map-owner cleanup.

Two array-map jumbo scenarios preserve the current Aya extension-flag boundary:
fragment-aware egress insertion returns `EINVAL` in empty and populated maps,
with unchanged entries/revision and zero egress execution. Complete jumbo unicast
without egress remains successful. These are rejection tests, not evidence of
array jumbo egress execution.

The initial eight-script batch passed on Rust JSON and SQLite in 11.95 s and
11.85 s, with empty final program/link/dispatcher inventories. Actual Go runs on
both stores failed native egress loading: the verifier rejects the egress-ifindex
context read (`invalid bpf_context access off=20 size=4`). This agrees with Go's
managed XDP loader forcing extension type and clearing expected attach type.
All eight wrappers therefore carry `rust-only=true`; no assertion was weakened
for Go. This is an observed native-egress capability difference, distinct from
Go's broader support elsewhere. Final admission runs passed all eight scripts
on Rust JSON/SQLite (12.53 s / 12.35 s), with empty inventories. Go correctly
skipped all eight Rust-only scripts on each store, with empty inventories.

After both Rust stores passed, positive Rust suites were reduced from fourteen
packet waves to five: two after attach/detach publication restoration and three
around failed record deletion, explicit unload retry and map-held DROP lifetime.
Array-jumbo boundary suites retain native role/map compatibility, exact entries,
unchanged dispatcher identity and eventual reclamation, while their three
ordinary unicast waves and unused receiving/tail setup moved to scripts.
Across twelve positive and four boundary invocations, 120 serial captures were
removed (36 s of observation windows). Exact snapshots, restoration attempts,
unresolved ownership, unload retries, retained map descriptors, bounded kernel
program/map reclamation and empty inventories/artifacts remain Rust contracts.

The egress testing migration passed the complete `direnv exec . make rust-check`
gate: formatting, Clippy, userspace/compile-fail contracts, Rustdoc and all 98
real-kernel tests, with none failed or ignored. Both backend batches verified
all 78 admitted scripts and empty final inventories/artifact collections. All
sixteen retained egress contracts passed. The kernel stage took 986.98 s
(16m27s), compared with 1124.80 s (18m45s) at the jumbo broadcast checkpoint.
These are local run measurements, not a controlled benchmark. Makefile lint and
canonical DSL formatting also passed.

### Jumbo PASS and mixed-fragment testing follow-up

At the jumbo PASS checkpoint the corpus had 167 scripts, with 80 admitted against Rust: 50 shared Go/Rust
and 30 Rust-only. `TestXDP_PASS_{Drv,Skb}_MultiBuffer` uses the existing pooled
namespaces, parallel scheduler, delivery probe and fragment-aware PASS fixture.
The shared `xdp-frags.bpfman` helper adds assertions, without runner, probe,
fixture, production, persistence, dependency or Aya changes.

Both scripts verify the actual requested attachment mode, single-member PASS,
equal-priority incoming-member ordering, stopping when PASS is excluded from
proceed-on, and two-member execution. Every jumbo wave requires three intact
8014-byte frames locally, no duplicates or unexpected TX/redirected delivery,
and exact execution, non-linear-buffer, tail-byte and boundary-read counters
for each active member. Inactive members must remain unchanged. At MTU 1500,
an ordinary counter program joins ahead of the two fragment-aware members;
all three execute on ordinary frames, with no fragment-read increments.
Removing the ordinary member and restoring MTU 9000 proves jumbo operation
again. Both survivor choices preserve outer-link identity, and last detach
restores local delivery with no managed-program execution.

Driver mode also rejects adding the ordinary member at jumbo MTU. The complete
dispatcher snapshot remains unchanged, the rejected program has no links, and
the existing fragment-aware chain still delivers intact jumbo frames. This is
a native-veth restriction, not a requirement for SKB mode.

Before admission labels, the two-script batches passed on Rust JSON and SQLite
in 5.76 s and 5.53 s, with empty final inventories. Actual Go comparison failed
the first jumbo attachment in both modes and both stores with `ERANGE`
(`numerical result out of range`). Both scripts therefore carry
`rust-only=true`; the comparison does not establish which later transitions
Go could perform if the initial attachment succeeded. Final labelled batches
passed on Rust JSON/SQLite in 5.34 s / 5.42 s, while Go correctly skipped both
scripts on each store. All final inventories were empty.

Rust retains two jumbo traffic waves per survivor scenario: after failed attach
publication restores the single member and after failed detach publication
restores both members. Exact snapshots, successful restoration attempts,
unresolved-ownership counts, actual attachment mode, native jumbo rejection,
mixed-dispatcher ABI flags, stable outer identity and residue-free teardown
remain integration contracts. Across both stores/modes and survivor choices,
44 duplicate jumbo ping waves and eight ordinary ping waves were removed.
These used ICMP rather than the delivery probe's 300 ms capture windows; no
fixed-window time reduction is claimed for this slice.

The complete `direnv exec . make rust-check` gate passed: formatting, Clippy,
userspace/compile-fail contracts, Rustdoc and all 98 kernel tests, none failed or
ignored. Each backend batch checked all 80 admitted scripts and empty final
inventories/artifacts. All four retained PASS restoration/ABI contracts passed.
The kernel stage took 978.34 s (16m18s), compared with 986.98 s (16m27s) at the
egress checkpoint. These are local run measurements, not a controlled benchmark.
Makefile lint and canonical DSL formatting passed too.

### Ordinary lifecycle and timing follow-up

Per-test timing is opt-in with `BPFMAN_KERNEL_TIMINGS=1` through the normal
`direnv exec . make rust-test` or `make rust-check` gate. Each complete test body,
including setup and teardown, reports monotonic elapsed seconds. The timer writes
TSV to stderr independently of libtest capture and reports unwinding failures.
This separates each backend-wide parallel script batch from the retained serial
contracts without adding a dependency or changing scheduling. The corpus also
emits the Go runner's per-script result/duration rows, prefixed with the backend;
parallel script durations overlap and must not be added as batch wall time.

Three `TestXDP_Lifecycle_{Drv,Skb,Hw}` scripts cover actual driver/SKB mode and
hardware-request fallback on private veths, same-priority incoming ordering,
PASS stopping/continuation, both survivor choices, stable outer-link identity,
and last-detach delivery with inactive counters unchanged. Default continuation
already has unchanged shared-corpus coverage. The stopping script excludes PASS;
the previous runtime test used a literal zero mask, whose representation remains
covered by the internal configuration/validation tests.

`TestTC_IngressLifecycle` covers signed UNSPEC continuation into SHOT, higher
priority OK stopping, attached unload restoring two members, non-last detach,
explicit SHOT continuation, link metadata/status/proceed-on output and last
attached-program unload. Exact counters and intact local/drop packet delivery
replace duplicate TC CLI acceptance. The admitted clsact-reclamation script
covers Rust's reclaim policy separately. Kernel TC tests retain publication
rollback, cancellation, malformed/foreign identity refusal, reopened owned or
borrowed qdiscs, independent retirement and cleanup retries. Traffic alongside
foreign filters remains a distinct coexistence contract.

The delivery probe gains `stimulus SENDER RECEIVER`: it sends three marked
64-byte Ethernet frames on a private veth and returns after observing all three
intact frames at the receiver, bounded by one second on failure. The ordinary
Rust XDP traffic helper uses this positive delivery evidence instead of configuring
addresses, flushing neighbours and waiting for unanswered ping. Its active
members must count at least three frames; inactive counters remain unchanged.
All existing forwarding captures retain their full 300 ms silence window.

The DEVMAP restoration matrix no longer repeats DROP/PASS missing-key fallback.
Every retained restoration wave has a populated target, so that choice cannot
change the observed path. Four scenarios still cross both REDIRECT continuation
choices with both removed members for every backend, map kind, mode and frame
shape. Scripts keep both fallback actions on empty maps. This removes 64 complete
setup/teardown scenarios and 128 captures across the sixteen matrix invocations.
TX/direct REDIRECT action choices, continuation choices, broadcast ingress
exclusion, both removal choices and native egress lifetime remain distinct
kernel contracts and are retained.

The corpus now has 171 scripts, with 84 admitted against Rust: 52 shared Go/Rust
and 32 Rust-only; the 87 remaining scripts are unselected, not established
failures. Initial actual four-script runs passed all four on Rust JSON/SQLite
in 5.84 s / 5.81 s, with empty inventories. Go passed TC and driver XDP on both
stores. Requested SKB and hardware-request fallback cases failed actual-mode
assertions because Go attached in driver mode (1 rather than 2). Those two
wrappers therefore carry `rust-only=true`; the driver and TC wrappers are shared.
No Go assertion was relaxed.

The timed baseline passed all 98 kernel tests in 1138.08 s (18m58s). The prior
checkpoint's 978.34 s (16m18s) was a separate local run; this variation is why
before/after samples need the same measurement method. The two baseline script
batches took 169.316 s (JSON) and 217.026 s (SQLite), 386.342 s combined.
The final changed gate passed all 96 kernel tests in 782.36 s (13m02s), with no
failures or ignored tests. Formatting, Clippy, userspace/compile-fail contracts,
Rustdoc and Makefile lint passed. Both batches required all 84 selected scripts
to pass and final inventories/artifacts to be empty. All 96 per-test timing
records completed. Canonical formatting of the new DSL sources passed too.

| Test group | Baseline seconds | Changed seconds |
| --- | ---: | ---: |
| Parallel script batches | 386.342 | 309.472 |
| Standalone DEVMAP unicast (ordinary array, ordinary/jumbo hash) | 184.834 | 84.238 |
| Broadcast restoration/lifetime | 136.538 | 130.351 |
| Jumbo TX/REDIRECT + array DEVMAP | 131.238 | 84.858 |
| Ordinary XDP runtime restoration | 73.469 | 9.802 |
| Ordinary TX/REDIRECT | 62.770 | 55.327 |
| Other kernel contracts | 46.823 | 28.396 |
| TC contracts | 46.061 | 36.207 |
| Native egress | 42.304 | 39.768 |
| Ordinary XDP switch/restoration | 27.555 | 3.791 |

Serial contract time sums to 751.592 s before and 472.738 s after; whole-test
records sum to 1137.934 s and 782.210 s, with the small remainder belonging to
harness overhead. Timers include setup, traffic and teardown; they do not isolate
backend CPU or sync costs. The two deleted TC CLI wrappers moved to script
acceptance; 36 ordinary XDP traffic waves and 24 TC captures were removed. The
shared stimulus also accelerates retained XDP switch and unload contracts.
The DEVMAP matrix removes a further 128 captures, as described above.
These local before/after runs are not a controlled benchmark. Improvements in
unchanged groups and script batches must not be attributed wholly to the edits.

SQLite and JSON did not show a uniform performance ordering. The full SQLite
script batch was slower, while representative retained SQLite forwarding tests
were faster (28.440 s versus JSON's 37.301 s for driver jumbo forwarding).
The SQLite reader caches an idle connection inside an opened process; scripts
start fresh CLI processes. JSON decodes and validates whole snapshots, while
SQLite opens connections and validates schema. These are plausible workload
explanations, not a measured causal breakdown.

An alternating JSON/SQLite/SQLite/JSON run of the unchanged
`TestXDP_DispatcherFillDrainRefill` used the same Rust debug binary and fresh
runtimes. All four passed and left empty inventories. Go-reported script durations
were 14.18 / 14.61 / 14.47 / 14.10 s respectively (Make wall times 14.24 / 14.67 /
14.53 / 14.17 s). This small isolated gap does not account for the full-batch
difference. Concurrent workload, writer serialization and run variation need
separate profiling before assigning the difference to a backend mechanism.
These are local samples, not a controlled performance benchmark.

Final labelled four-script batches passed on Rust JSON/SQLite in 6.18 s / 7.00 s;
Go passed driver XDP and TC and correctly skipped SKB/hardware-request fallback
on each store, with empty inventories. The focused ordinary runtime restoration
tests passed in 4.503 s (JSON) / 5.002 s (SQLite), versus baseline 37.947 s /
35.522 s; switch/restoration passed in 1.794 s / 1.918 s, versus 14.064 s /
13.491 s. In the final full gate, runtime restoration took 4.660 s / 5.142 s,
and switch/restoration took 1.802 s / 1.989 s.

Final batch timings were 159.025 s (JSON) and 150.447 s (SQLite), reversing the
baseline ordering. Per-script elapsed time exposes the concurrent workload:
fill/drain/refill took 127.39 s / 133.34 s inside those batches, versus roughly
14 s alone. Jumbo driver DEVMAP took 108.39 s in the JSON batch, and jumbo SKB
DEVMAP took 87.74 s in SQLite. These overlapping script durations are not added
to kernel totals. Shared runtime writer serialization, larger concurrent
inventories and host CPU scheduling are candidates for the next timing profile;
these measurements alone do not assign each its share.

Evidence: `/tmp/bpfman-kernel-timing-{before,after}.log`,
`/tmp/bpfman-lifecycle-{probe,admission}-summary.log`,
`/tmp/bpfman-lifecycle-focused.log` and `/tmp/bpfman-store-comparison-summary.log`.
The measurements and coverage decisions above are recorded here so the checkpoint
does not depend on retaining those temporary logs.

Next: remaining ordinary batch, attach/switch/unload and namespace lifecycle
scenarios, keeping genuine kernel recovery and ownership evidence.

A matching XDP fill/drain/refill script took 10.95 s with Go, 14.26 s with Rust
debug and 9.02 s with Rust release. These are single samples, not a benchmark;
compare optimized binaries before attributing debug-suite time to the language.

Golden fixtures should cover:

- protobuf and JSON output;
- SQLite rows and migrations;
- dispatcher configuration bytes;
- bpffs path derivation;
- image metadata and cache policy; and
- error-to-status mapping.

Where possible, the same normalized request and observation fixture should run
through the Go decision logic and the Rust core, comparing semantic results
rather than implementation-specific command names.

The outside-in test ladder is:

1. run pure Rust core and adapter contract tests;
2. build the Go `bpfman-shell` runner and the Rust `bpfman` CLI;
3. run the selected, unchanged `.bpfman` parity scripts against Rust;
4. run the same selection against Go on a clean runtime and compare the
   semantic outcome; and
5. use the existing nested-VM, stress, residue, gRPC, and operator suites for
   boundaries not fully exercised through the CLI.

The shell suite should be the acceptance gate for each vertical slice. It must
not wait for all adapters or public surfaces to be complete. Outside-in runs
execute each implementation independently and may additionally compare
normalized store, kernel, and filesystem observations.

### Script contention, isolation and broadcast fixture reuse (9 October 2026)

The parallel runner was sharing one runtime/store across every admitted script.
The first profile enabled the existing `bpfman_lock=trace` spans: ordinary debug
tracing does not include them. Completed CLI processes spent most of the batch
waiting behind unrelated mutations. These waits overlap and are not suite wall
time. The actual runner settings were `-test.parallel=16`, `GOMAXPROCS=16`.

All 84 admitted scripts passed in each profiled run, with unchanged assertions:

| Store/runtime scope | Make wall seconds | Accumulated lock-wait seconds | Longest lock wait seconds | XDP fill/drain/refill seconds |
| --- | ---: | ---: | ---: | ---: |
| JSON shared | 162.28 | 1817.112 | 9.264 | 126.47 |
| JSON isolated | 67.41 | 0.202 | 0.002 | 26.00 |
| SQLite shared | 157.85 | 1677.301 | 10.166 | 123.46 |
| SQLite isolated | 58.55 | 0.206 | 0.003 | 24.81 |

Shared lock-ownership spans totalled 154.048 s (JSON) and 146.159 s (SQLite),
close to each batch's wall time. Isolated ownership spans overlap across stores
and totalled approximately 209/211 s; they must not be interpreted as serial
wall time. Make's aggregate user/system CPU increased from 190.95/73.07 s to
281.84/112.05 s for JSON, and 183.50/75.09 s to 268.94/108.55 s for SQLite.
Isolation therefore improves parallel elapsed time; it is not a demonstrated
CPU reduction. Profiling used fresh runtimes, a temporary per-command Python
wrapper collecting the existing structured stderr spans and child CPU usage,
and debug binaries. Wrapper/logging overhead and sequential local-run variation
are present; this is not a controlled performance benchmark. The new telemetry
was added during this investigation. The measurements establish the severe
cross-script writer contention; they do not apportion every remaining cost.

`BPFMAN_E2E_ISOLATED_RUNTIME=1` now works in the existing Go script runner.
Each script receives its own runtime, store and bpffs mount, while pooled
interfaces and parallel scheduling remain unchanged. Cleanup explicitly checks
empty program/link/dispatcher inventories and artifact collections, even on
failure, then unmounts before temporary-directory removal. The Rust acceptance
gate uses this lane for all 84 scripts on each backend. It additionally runs
four scripts concurrently on a shared runtime per backend: file lifecycle,
XDP fill/drain/refill, XDP lifecycle and TC lifecycle. The shared lane retains
cross-script writer/store/dispatcher coverage. Go Make runs remain shared by
default; leaving isolation unset still exercises the complete corpus on one
store. Backend runners remain sequential under the existing suite lock.

The same isolated runner passed the Go shared selection on both stores:
51 scripts each, with the existing `requires-clsact-reclaim` capability skip
for `TestTC_ClsactReclaimedOnLastDetach`. No Go assertion or admission label
changed. Make wall times were 20.80 s (JSON) and 24.16 s (SQLite). Runner
implementation admission, capability override, interrupt cleanup and the new
telemetry failure/output-privacy contract also passed.

Optional `BPFMAN_E2E_SCRIPT_TIMELINE` JSONL now records configured parallelism,
queue/start/end markers, shell-process wall/user/system CPU milliseconds,
output byte count and exit code. End markers include residue checks and
unmounting. `BPFMAN_E2E_SCRIPT_NAME` identifies child commands for external
profilers. `BPFMAN_KERNEL_TIMINGS=1` also records runner-batch runtime scope and
implementation, preventing shared/isolated and Go/Rust timing confusion.
JSON spans separate read/decode/state validation/encoding, exposing byte lengths
and record counts without contents; SQLite dispatcher/link/unload writer
connections have a separate opening span. Existing lock and kernel spans remain
available through `RUST_LOG`, which is now forwarded through privileged runners.
No subscriber, clock or logging dependency was added to pure crates.

Broadcast fault tests reuse one loaded network/map fixture for both survivor
choices at each ingress-exclusion value. Failed attach restoration runs once,
then both failed-detach restorations and successful survivor transitions run
against the retained map and stable outer link. Reattaching the removed redirect
member reconstructs the ordered two-member chain between choices. This halves
network/program setup and removes duplicate attach-failure captures, retaining
both detach choices, exact map updates/identity, fragment reads, filtered
`EOPNOTSUPP` evidence and map-held kernel lifetime on final unload. All 300 ms
packet observation windows remain. The eight focused DEVMAP_HASH contracts
passed in 42.61 s. Opt-in `kernel-phase-timing` records setup, attach restoration,
each detach-restoration/survivor choice and managed teardown; these are portions
of the whole-test time, not additional test duration.

The complete timed `direnv exec . make rust-check lint-make` passed with 96
kernel tests, none failed or ignored, plus formatting, Clippy, all
userspace/compile-fail contracts, Rustdoc and Makefile lint. Each backend ran
84 isolated scripts and four concurrent shared-runtime scripts. Every selected
script passed and each isolated runtime plus the shared runtimes had empty
inventories/artifacts. No scripts were newly admitted or relabelled.

| Group | Previous checkpoint seconds | This full gate seconds |
| --- | ---: | ---: |
| Acceptance (both stores, including shared subset) | 309.472 | 126.418 |
| Broadcast restoration/lifetime | 130.351 | 82.874 |
| Other retained serial contracts | 342.387 | 330.757 |
| Complete kernel stage | 782.36 | 540.19 |

The full gate's ordinary JSON/SQLite batches took 46.384/47.890 s; their shared
subsets took 15.677/16.398 s. Complete backend tests took 62.097/64.321 s.
The broadcast phase totals were setup 24.005 s, attach restoration 14.546 s,
detach-restoration/survivors 37.083 s and managed teardown 4.776 s. Unmeasured
transitions and outer unmount/directory cleanup account for the remainder.
The whole kernel stage is approximately four minutes (31%) shorter than the
previous checkpoint. Unchanged groups also vary between runs; not every second
of the difference is attributed to the edits.

Post-gate focused checks rebuilt the runner/kernel suite after small phase-timer
and cleanup fail-fast corrections. Both backends again passed all 84 isolated
scripts and four shared scripts; eight DEVMAP_HASH contracts passed in 42.41 s.
The corrected output contained exactly ten whole-test timing records and 80
broadcast phase records, without duplicate zero-duration timers. Formatting,
Clippy, Makefile lint and the four runner admission/cancellation/telemetry
contracts passed. Evidence is in `/tmp/bpfman-contention-focused.log` and
`/tmp/bpfman-contention-runner-contracts.log`.

Evidence: `/tmp/bpfman-batch-{shared,isolated}-{json,sqlite}-summary.log`,
the corresponding `/tmp/bpfman-batch-profile.*` process records,
`/tmp/bpfman-go-isolation-summary.log`, `/tmp/bpfman-broadcast-reuse.log` and
`/tmp/bpfman-contention-rust-check.log`.

### TX/direct REDIRECT and DEVMAP unicast fixture reuse (9 October 2026)

The retained forwarding fault contracts now share one network and set of loaded
programs across both survivor choices. TX/direct REDIRECT still crosses both
actions and both continuation masks; DEVMAP/DEVMAP_HASH still crosses both masks
and map kinds. Every backend, requested ingress mode and frame shape remains in
the matrix. Each fixture first proves failed attach publication restores the
complete singleton snapshot and packet path. It then proves failed detach
publication restores each removal choice and its packet path. After the first
successful removal, reattaching the action/redirect member with its original
priority and mask reconstructs the chain for the second choice. The surviving
tail's managed link ID and the outer link remain stable.

DEVMAP checks retain exact map ID, entries and descriptor observations throughout
reconstruction, restoration and both survivors. Hash cases retain their sparse
key set, unused target and full-capacity rejection. Final unload still consumes
the retained map descriptor and waits for actual kernel reclamation. The existing
300 ms capture windows, exact frame/payload counts, counter deltas and genuine
fragment/helper-read evidence are unchanged. Shared setup removes the duplicate
attach-failure probe; both detach-failure probes remain. Each fixture performs
three post-failure packet observations. External successful forwarding and
survivor traffic remain in the unchanged parallel `.bpfman` scripts.

Opt-in `BPFMAN_KERNEL_TIMINGS=1` records non-overlapping successful-run phases
under `delivery.*` and `devmap.*`: setup, attach restoration, packet observation,
chain reconstruction, detach restoration, survivor transition, managed teardown
and fixture teardown. Packet observation includes counter reads and captures;
restoration timings exclude packet observation. Fixture teardown explicitly drops
the application, deletes the network namespace and unmounts/removes the temporary
runtime. All phases belong to the enclosing whole-test duration; they are not
additional wall time.

Formatting, Clippy and all 20 focused kernel contracts passed. The focused
timing output contained 832 completed forwarding phase records: 32 fixtures each
for direct and map-backed forwarding, with one attach-failure and two
detach-failure observations per fixture. A local analysis checked the expected
per-test phase counts and that phase totals fit within each whole-test duration.

| Affected group | Previous full gate seconds | Focused run seconds |
| --- | ---: | ---: |
| Ordinary TX/direct REDIRECT | 53.561 | 36.062 |
| Jumbo TX/direct REDIRECT and array DEVMAP | 81.768 | 53.861 |
| Ordinary array DEVMAP | 26.968 | 18.443 |
| Ordinary/jumbo DEVMAP_HASH unicast | 54.165 | 36.216 |
| All 20 affected contracts | 216.462 | 144.582 |

These local samples indicate approximately 72 seconds (33%) less elapsed time
in the affected contracts; they are not a controlled benchmark. The focused
phases attribute 69.725 s to packet observation, 36.980 s to fixture setup,
and only 0.190 s to outer fixture teardown. Managed teardown took 6.688 s,
including kernel map reclamation. Remaining phase time covers restoration,
reconstruction and survivor transitions. The capture windows remain the largest
measured cost after setup reuse; no shorter windows or skipped combinations were
introduced. No production behaviour, dependencies, Aya code, script assertions
or admission labels changed.

Focused evidence: `/tmp/bpfman-forwarding-fixtures-focused.log` and
`/tmp/bpfman-forwarding-fixtures-focused-summary.json`.

The final complete timed `direnv exec . make rust-check lint-make` exited
successfully: formatting, Clippy, userspace/compile-fail contracts, Rustdoc and
Makefile lint passed, alongside all 96 kernel tests with none failed or ignored.
Each backend passed all 84 isolated scripts and its four concurrent shared-runtime
scripts, retaining empty final inventories/artifacts. The final log contains
exactly 96 whole-test timing records and the same 832 completed forwarding phases
with the expected per-test counts.

| Group | Previous full gate seconds | Final full gate seconds |
| --- | ---: | ---: |
| Ordinary TX/direct REDIRECT | 53.561 | 35.763 |
| Jumbo TX/direct REDIRECT and array DEVMAP | 81.768 | 54.599 |
| Ordinary array DEVMAP | 26.968 | 18.061 |
| Ordinary/jumbo DEVMAP_HASH unicast | 54.165 | 36.224 |
| All 20 affected contracts | 216.462 | 144.647 |
| Acceptance (both stores, including shared subset) | 126.418 | 125.531 |
| Other retained contracts | 197.169 | 197.554 |
| Complete kernel stage | 540.19 | 467.88 |

The complete kernel stage is approximately 72 seconds (13%) shorter; the affected
contracts are approximately 33% shorter. Acceptance and other retained contracts
are nearly unchanged in this local comparison. Final forwarding phases total
69.806 s for packet observation, 36.931 s for setup, 6.619 s for managed teardown
and 0.187 s for outer fixture teardown. The remaining phase time covers
restoration, reconstruction and survivor transitions. Evidence:
`/tmp/bpfman-forwarding-fixtures-rust-check.log`,
`/tmp/bpfman-forwarding-fixtures-gate-summary.json` and
`/tmp/bpfman-forwarding-fixtures-gate-timeline.jsonl`.

### Workspace-law tests

Tests modelled on `rty` will enforce:

- strict crate dependency tiers;
- an allow-listed dependency closure for every pure crate;
- no undeclared feature that can introduce I/O into a pure closure;
- no legacy path dependency;
- no unsafe code outside explicitly reviewed locations; and
- documentation of every workspace crate when it is added.

## Rust coding conventions

The working guidelines are recorded in `rust/AGENTS.md`, adapted from `rty`.
`lib.rs` and `mod.rs` remain thin facades for types, exported symbols, and API
documentation; implementations live in private modules. `unreachable_pub` is
part of the normal lint gate. Adapter-specific errors remain opaque and are
translated to backend-independent application categories; library code uses
`thiserror` in adapters, while the binary uses `anyhow` to render retained cause
chains. Pure validation errors implement core traits directly and retain an
empty external dependency closure; Aya enables thiserror's std feature in the
application graph.

The new workspace begins with these conventions:

- Rust 2024 edition and a workspace-wide minimum supported Rust version;
- workspace-owned dependency versions and lints;
- `unsafe_code` forbidden by default;
- no `unwrap`, `expect`, or `panic` in production paths;
- typed library errors and source-preserving error chains;
- private fields and modules by default;
- minimal public APIs;
- no global runtime layout or mutable singleton state;
- no generated wire type used as a domain type; and
- formatter, linter, test, dependency-tier, and documentation gates driven by
  repository Make targets that explicitly select `rust/Cargo.toml`.

## Futures

Use Rust's type system to make important lifecycle mistakes harder to express,
without adding abstractions for their own sake. As operation flows settle,
consider typestate for transitions such as XDP staging, switching, publication,
restoration, and retirement. A type should encode a real precondition or
ownership change; operation-specific state machines remain clearer than a
generic workflow framework.

Represent supported choices, including XDP attachment modes and fallback
behavior, as explicit enums. Exhaustive matches should make new modes and
combinations visible at the points that must handle them. Parse external strings
at the boundary and persist only fields required for Go compatibility.

Prefer borrowing when an operation only needs temporary access to state or
authority. Continue using owned, non-cloneable receipts and descriptors where
ownership must survive an error or explicit retry. This keeps copies down while
making resource lifetime visible in function signatures.

Keep outcomes and errors structured around operation stage and recovery state.
Callers should distinguish, for example, an operation with no acquired resource
from a committed operation with cleanup still pending, without parsing messages.
Use exhaustive matches to make newly introduced outcomes receive deliberate
handling.

The implementation remains synchronous. Do not introduce async/await, an async
runtime, or synchronous wrappers around async libraries. Scoped threads are
appropriate where required for namespace-sensitive kernel operations.

Prioritize the existing Go runner for packet acceptance. Admitted scripts now run
in one batch per backend with pooled interfaces, per-script runtime isolation and
an overlapping shared-runtime cohort. Independent retained contracts use eight
workers; global inventories and immediate lifetime controls run serially to avoid
transient BPF descriptors inherited by concurrently forked children. Keep backend
batches sequential, classify every discovered test and preserve cleanup assertions.
Future scheduling changes must measure wall time without reducing coverage.

## Delivery sequence

### Phase 0: contracts and workspace

- Create the independent `rust/` workspace.
- Add workspace dependency, lint, tier, purity, and no-legacy-dependency gates.
- Write the compatibility matrix against the Go implementation.
- Capture initial golden fixtures before implementation choices can influence
  them.
- Record the `.bpfman` corpus as the outside-in behavioural baseline.
- Add one runner knob that selects an absolute bpfman binary and consistently
  configures both `BPFMAN_BIN` and `PATH`.
- Establish the per-feature parity manifest and demonstrate that the harness
  can run a small unchanged script selection against the Go binary through the
  new knob.

### Phase 1: model and observation

- Implement invariant-rich domain types.
- Read the existing SQLite schema without mutation.
- Model store, kernel, and bpffs observations.
- Implement read-only get, list, and inspect views.
- Run the corresponding CLI-only and read-only `.bpfman` scripts against Rust.

### Phase 2: first mutating vertical slice

- Load selected programs from a local ELF file.
- Publish a batch atomically to SQLite.
- Attach and detach a standalone tracepoint using the pending-link protocol.
- Unload the program and verify residue-free cleanup.
- Exercise every failure boundary with pure-machine and adapter tests.
- Admit the unchanged tracepoint lifecycle scripts to the Rust parity lane.

Phase 2 checkpoint: the tracepoint slice now includes batch selection and one
atomic commit, private per-program maps, pending-link attachment, detach, and
unload. The gate exercises both stores, failure compensation and explicit retry,
cancellation, real-kernel lifecycle tests, and the unchanged single- and
multi-program tracepoint DSL scripts. The batch implementation pins only maps
referenced by each loaded program so unload can verify their ownership.
XDP extension load/get/unload provides the entry to Phase 3, using Go's unpinned
one-slot verification dispatcher. Both stores pass unchanged XDP load/get and
named-selection DSL scripts.

### Phase 3: dispatcher proof — in progress

Completed checkpoint:

- Native TCX ingress/egress loading, ordered attachment, confined native-link
  teardown and attached unload, including both stores and unchanged acceptance.
- Independent legacy TC ingress/egress chains, shared clsact ownership and
  missing-explicit-namespace cleanup with complete-snapshot consuming receipts.
- Singleton legacy TC ingress loading/attachment with its native dispatcher,
  exact kernel-assigned filter handles, atomic publication, durable clsact ownership,
  malformed/foreign identity refusal, cancellation, compensation, and explicit
  cleanup retries on both stores. Attached-program unload adopts every attachment
  before effects, defers program teardown until all TC prerequisites finish, and
  retains nested cleanup history across explicit retries.
- Explicit XDP namespaces with retained descriptors, isolated worker threads,
  persisted paths, namespace identity refusal/retry, and unchanged namespace DSL
  scripts on both stores. Namespace-aware JSON snapshots use format 6.
- Twelve additional unchanged XDP scripts per backend covering ten-slot and
  fill/drain traffic, exact counters, proceed-on chains, ordering, and independent
  interfaces; shared DSL assertions also require empty inventories and XDP pins.
- Attached XDP program unload with retained dispatcher prerequisites, explicit
  recovery, surviving-member traffic, and the unchanged survivor-rebuild script.
- Read-only dispatcher listing from one validated store snapshot, with JSON output
  and namespace/interface filters, without the writer lock.
- Runtime multi-member attach/detach, restoration-aware error/retry ownership,
  committed-snapshot reporting after retirement failures, and shared fault tests.
- Real runtime packet acceptance and unchanged multi-member CLI scripts on both stores.
- Complete kernel revision staging, conditional outer-link switching, retained
  restoration evidence, and real adapter traffic/failure tests on both stores.
- Atomic conditional multi-member snapshot replacement in both stores, bounded
  slot observations, and retained complete-snapshot receipts on failure.
- Pure replacement planning, multi-member ABI encoding, consuming switch/publication/
  restoration transitions, and stable per-instruction cleanup retry history.
- Pure one-slot XDP configuration and dependency-aware cleanup policy.
- First attach and last detach in current or explicit namespaces with configurable
  driver/SKB/hardware requests and non-SKB fallback; actual offload is unverified.
- Atomic dispatcher/member publication and conditional deletion on both stores.
- Cancellation before commit, retained compensation receipts, and explicit retry.
- Unchanged XDP link round-trip and last-detach dispatcher scripts on both stores.
- Real-kernel refusal of foreign attachments and mismatched pins, synchronous detach
  with a retained descriptor, failed commit/deletion, and reattachment without residue.
- Store contracts for stale/foreign receipts, plus SQLite rollback, ignored-deletion,
  malformed-snapshot, and JSON format-compatibility checks.

The kernel-boundary refactor is complete for this supported surface; see
[Kernel and bpffs adapter](#injectable-kernel-boundary).
The [one → two → one → zero milestone](#xdp-dispatcher-replacement-checkpoint)
is implemented, including failed publication, failed restoration, explicit
retries, runtime traffic acceptance, attached XDP program unload, and broader
fill/drain and chain-execution acceptance using unchanged Go scripts. Explicit
namespaces and their round-trip/rebuild scripts are also implemented. Selectable
XDP modes follow the legacy Rust per-interface `xdp_mode` configuration, driver
default, and non-SKB fallback. Current Go has no interface-mode configuration;
its existing driver-mode behavior remains the default. Modes use the existing
consuming resource transitions; no additional typestate is needed for this
data-free choice. Native and generic SKB multi-buffer execution are implemented:
ELF-declared support drives the pure per-slot ABI configuration and dispatcher selection,
with all-member support required to enable fragments. Both stores run the
unchanged normal-MTU fragments script and jumbo driver/SKB veth lifecycle
acceptance; see [the verified packet boundary](../../rust/README.md#xdp-multi-buffer-packets).
Native and explicit SKB TX/direct-REDIRECT packet delivery are now covered on
both stores, including proceed-on continuation, replacement, failed attach/detach
publication restoration, either survivor, and last detach. The tests use a
Go raw-Ethernet fixture solely to send and capture packets, keeping packet syscalls
and unsafe code out of the Rust workspace. No production changes were required.
DEVMAP forwarding is also verified on both stores and modes, with live map target
updates, PASS/DROP fallback, proceed-on behavior, stable map identity and contents
through replacement/rollback/survivor rebuilding, and eventual reclamation after
unload. The test fixture updates maps inside the private network namespace and
supports Aya's four/eight-byte DEVMAP value layouts. No production changes were
needed. The same direct and DEVMAP lifecycle scenarios now also forward genuine
multi-buffer frames in native and SKB modes on both stores. Exact fragment/tail/
boundary counters at ingress and receiving peers supplement full 8014-byte frame
captures with an offset-dependent payload pattern. Broadcast and ingress exclusion
are also verified in both modes/stores with ordinary-sized frames. Multi-buffer
broadcast preserves single-target forwarding but Linux 6.18.54 rejects cloning
for multiple eligible targets with `EOPNOTSUPP`; an error tracepoint observer
proves this kernel boundary through replacement and rollback. DEVMAP egress now
loads as native XDP and proves ordinary-frame PASS/DROP on both stores and ingress
modes, including map-held program lifetime through managed unload. Multi-buffer
array-map egress awaits upstream Aya extension fragment flags; explicit rejection tests
retain successful jumbo unicast without egress. DEVMAP_HASH now repeats ordinary
and genuine multi-buffer unicast on both stores/modes, with sparse-key semantics,
capacity rejection, exact contents including an unused entry, live target updates,
PASS/DROP fallback, replacement/restoration, and reclamation. No production changes
were needed. DEVMAP_HASH broadcast now repeats ingress exclusion, empty/sparse map
behavior, live updates, continuation into DROP, replacement/restoration, either
survivor, and reclamation, with exact sparse key-set checks throughout. Both modes
and stores retain successful ordinary-frame fan-out and genuine single-target
jumbo delivery; multiple-target jumbo rejection is observed explicitly. Hash-backed
egress now proves ordinary and genuine multi-buffer PASS/DROP, interface context,
fragment helper reads, sparse-key preservation, compatible program updates,
replacement/restoration, and map-held lifetime through managed unload and retry.
Its first native egress update initializes compatible hash ownership on Linux
6.18.54; the array-map Aya boundary remains unchanged. Physical NIC packet
execution and actual hardware offload remain unverified. TC ingress now has a
complete one-to-ten-member ingress replacement lifecycle with attached-program
unload. Batched Go-runner acceptance is now the normal binary-behavior gate. The testing
audit tracks remaining behavioural migration; corpus gaps determine capability work.


TC ingress uses Go's 84-byte `CONFIG` ABI and a separate unpinned native TC verifier
target. Managed classifier selections load as EXT; the traffic dispatcher loads as
SCHED_CLS. The explicit `TcAttachOptions::Netlink` public API prevents Aya's default
TCX selection on modern kernels. Aya supplies the assigned filter handle; cleanup
validates that exact handle, priority 50, interface, ETH_P_ALL protocol, chain zero,
and dispatcher program ID.
As in legacy Rust, taking and forgetting Aya's descriptor-free netlink link
transfers detach responsibility; the new implementation retains it in a consuming
receipt that survives failed cleanup and lock admission.

Aya remains unpatched. Safe `rustix::net` sockets supply qdisc/filter inspection
and exact deletion, which Aya's public API lacks. The dependency law permits
route-netlink in the concrete kernel adapter; managed filesystem operations still
belong in `bpfman-fs`, and runtime/pure crates remain free of syscall dependencies.

Clsact ownership is separate from operator metadata and Go's SQLite schema.
`bpfman-fs` creates a confined, singly linked one-byte file at
`<runtime>/tc/dispatcher_<nsid>_<ifindex>_<revision>`: zero means borrowed, one means created.
Each staged replacement copies that evidence into its fresh revision; retiring or
compensating a revision removes only its own evidence.
The receipt is written before publication and retained with the revision's pins.
Reopened detach preserves a borrowed empty clsact; a created clsact is reclaimed
only after both ingress and egress filter dumps are empty. Foreign filters cause
ownership to be relinquished while preserving the qdisc. A classic ingress qdisc
is refused. Missing/malformed evidence or a foreign program at the stored filter
handle refuses teardown before effects. These netlink inspections and deletions
are separate requests; they do not provide a compare-and-swap against concurrent
privileged tools changing the same qdisc/filter outside bpfman's writer lock.

SQLite still uses Go schema 2, including its existing `priority` and `filter_handle`
dispatcher columns. TC teardown across Go and Rust is not yet supported: Go-created
attachments lack Rust's clsact ownership receipt. New JSON stores use format 8;
format 7 retains singleton TC and refuses replacement. Formats 1–6 retain their
previous operations without implicit upgrade. Shared store
contracts prove atomic publication,
signed proceed-on actions, vacant-point refusal, stale-receipt refusal, and
wrong-runtime retry ownership. Real veth tests prove exact marked-packet drops and
explicit continuation into final OK, preserved foreign ingress/egress filters at
the same priority, reopened borrowed/owned clsact behavior, replaced-filter refusal,
malformed ownership evidence, publication/cleanup faults, explicit retry, and
pre-admission/late-commit cancellation. `make rust-test-tc-ingress` also selects the
unchanged `TestTC_LoadAndGet` and `TestTC_LinkRoundTrip` corpus on both stores.

Attached TC unload shares one writer scope with program teardown. Admission adopts
all exact filter, namespace, dispatcher-pin, clsact-ownership and conditional store
receipts before removing anything. The existing TC cleanup interpreter consumes
filter → stage → record ownership; a failure retains blocked dependencies and
prevents program/map/bytecode removal. Independent attachments each receive one
pass. `UnloadReport::tc_attempts()` exposes each link's nested cleanup history;
`retry_unload` resumes only unresolved ownership, including after reopening the
application. Cancelled lock admission retains all receipts; cancellation after
teardown starts does not abandon the pass. A foreign runtime is refused. New links
attached by a later writer block retained program teardown until explicitly handled.
Program cleanup retries never repeat completed TC detaches. Reconstructing a lost
in-memory cleanup report after process failure remains separate recovery work.

The shared fake tests cover multiple interfaces, preflight failure on a later
attachment, filter/stage/store failures, blocked program effects, history across
repeated failures, cancellation, foreign-runtime/kernel retries, new attachments
between passes, and program cleanup failures. Real veth acceptance exercises two
namespaces per managed program, malformed later ownership before any detach,
reopened cleanup and retry, exact packet counts, borrowed/owned clsact, preserved
foreign ingress/egress filters, conditional deletion and program-record faults,
new-attachment refusal, and final kernel reclamation. CLI acceptance now unloads
an attached TC program as well as exercising explicit detach.

TC replacement stages every desired member in fresh revision/slot pins before
switching traffic. It reuses the pure consuming replacement/publication protocol:
failed restoration hides both revisions from cleanup, and successful publication
allows only retirement of the old revision. `TcError` and `TcReport` expose actual
restoration history and committed snapshots when retirement requires a retry.
Opaque cleanup receipts remain bound to their original runtime and kernel.
Retirement attempts every independent old extension pin once, collecting all
failures; native dispatcher, ownership evidence and revision-directory removal
wait for those extension removals. Real fault acceptance replaces two old pin
entries and proves a later independent pin is removed while the native pin remains,
then repairs only the injected entries and retries the retained ownership.

Aya's public `SchedClassifierLink::attached` and `SchedClassifier::attach_to_link`
replace the program at the existing filter tuple without changing Aya. Retained
native program handles support restoration after a failed store publication.
Safe route-netlink checks verify the exact program identity before switching or
restoring; they are separate requests, not an expected-program CAS against an
external privileged writer. Member IDs, metadata, creation times and requested
priorities remain stable while native/EXT IDs, slots and revision change together.
`dispatcher get tc-ingress` and dispatcher listing expose complete stored membership.

The shared replacement tests exercise capacity, ordering, repeated-program unload,
pre/post-switch faults, failed restoration, retirement, cancellation and foreign
retry authority on both stores. Real veth tests prove UNSPEC continuation into SHOT,
higher-priority OK stopping, exact per-program counters, rollback to the old chain,
reopened survivor unload and non-last detach, with owned/borrowed clsact and foreign
filters. Twelve unchanged Go scripts cover chain stop/continue, ten-slot execution,
priority zero/name ordering, fill/drain/refill, signed encoding, namespace rebuild,
survivor unload and clsact reclamation on both stores. The script runner's explicit
`BPFMAN_E2E_CLSACT_RECLAIM=true` capability setting runs the unchanged reclaim script
against Rust; Go's production reclaim policy remains unchanged.

This TC slice follows capabilities already present in Go, including replacement
and attached-program unload; the XDP advantages recorded earlier remain. Subsequent
checkpoints completed TC egress, missing-explicit-namespace cleanup and native TCX
ordering. Outer-filter observations and general orphan reconciliation remain open.
The uprobe mount-namespace helper belongs to the later attachment-family work.
Unsupported operations continue to fail clearly.

This phase validates the architecture. If the effect or state-machine model is
wrong, change it here before broadening feature coverage.

### Phase 4: remaining capabilities

- Explicit map-owner sharing and PinByName coordination are implemented, including
  shared array/hash map-of-maps definitions and independent inner-map lifetimes.
  Private and newly owned named outers support sparse ELF `.values` initializers.
  Reused outers require matching inner identities and never replay writes.
- Kprobe/kretprobe, host/container uprobe/uretprobe, native fentry/fexit and
  LSM lifecycle are implemented; other attachment types remain pending.
- OCI pull/cache, native image build/push, anonymous bearer authentication and
  explicit private-registry credentials, Cosign signature/identity policy and
  synchronous production TUF trust-root refresh, ambient credential-file
  discovery, configured credential helpers and identity-token exchange are
  implemented. Explicit local Sigstore trust roots are implemented. Cache eviction
  is deferred to separate design work: Go has no eviction implementation or
  acceptance tests to port, so it is not a prerequisite for parity. Automatic
  pruning and abandoned-stage recovery also require an explicit design rather
  than being inferred from this port.
- The uprobe mount-namespace helper and synchronous CSI integration are implemented.
- Grow the parity manifest to the full applicable `.bpfman` corpus, including
  file-bytecode, image-bytecode, parallel, and stress lanes. The full shared
  non-external corpus now has separate file/image cases in the normal gate;
  existing admitted and family-specific selections retain their labels and
  scheduling. Strict remote verification passes the pinned legacy signed release
  against both binaries and all ten current-example scripts against Rust through
  OCI-referrers/Sigstore v0.3 verification. Go still lacks the newer format.
  Broader shared-store validation now passes three complete file/local-OCI passes
  using the existing runner, with nine inventory-sensitive contracts standalone
  and the other 138 files in the four-slot phase. See the latest checkpoint.

### Phase 5: public surfaces and cutover

- gRPC, CLI, production `serve` and operator/CSI startup are implemented.
  Hidden program/link cascading delete
  commands support shared-map dependant ordering, recursive expansion and program
  `--all` selection under one writer scope. Link delete unloads its owner only
  after its last link disappears. Outcomes retain original teardown progress and
  consuming cleanup receipts. Hidden dispatcher deletion atomically removes only
  dispatcher/member records through a separate generic administrative contract;
  running attachments, pins, programs and map relationships survive.
  Program unload accepts multiple IDs and
  `--ignore-missing`, with ordered attempts under one writer scope and per-ID
  failures reported after release. Link detach likewise accepts multiple IDs and
  `--ignore-missing`, selecting each attachment family and observing the latest
  dispatcher revision under the batch writer. Bare `program` lists with the same
  filters and output flags as `program list`; program detail attachment summaries and
  sorted, blank-line-separated batch-load text follow Go's presentation.
  Program inventory (`program list --all`)
  and active-link `--attached`/`--unattached` filtering, exact metadata pairs and
  Kubernetes label selectors are implemented. Link-list identity/kind and
  owning-program type, application and exact metadata filtering are implemented,
  including quiet output. Bare `link` lists with the same filters; link text
  lists join owner names/application labels and get/attach expose typed
  Spec/Status sections. Dispatcher get/list supports text and JSON output,
  defaults to text, and bare `dispatcher` lists with the same key filters.
  All non-server Go command leaves and documented flags now have Rust entry
  points, including `version`, hidden verb-noun get aliases, implicit file
  loads, `-n`, global logging and the accepted numeric/enum/boolean vocabulary.
  Command/flag discovery and shared behavior are covered independently; see the
  CLI compatibility checkpoint below for evidence and explicit boundaries.
  The subsequent daemon and CSI checkpoints complete `serve` and the operator
  `--csi-support` startup form, including socket ownership, cancellation,
  restart persistence and the shared stock Go clients. Single-node KIND deployment
  now passes existing workloads and repeated strict CSI container-restart checks;
  see the latest checkpoint for required operator mount configuration.
- Run the full Go and Rust outside-in suites independently and compare their
  semantic results.
- Switch packaging and production entry points only after the compatibility
  matrix and residue tests pass.

The Go implementation remains available until cutover is complete. The legacy
Rust source remains available after cutover unless a separate decision removes
it.

## Initial vertical-slice questions

The first implementation work should settle these points with code and tests:

- whether operation-specific effect enums are preferable to one workspace-wide
  effect enum;
- whether the runtime needs interpreter traits at all, or concrete adapters and
  exhaustive routing are sufficient;
- how effect error sources are retained while the pure core sees only stable
  classifications;
- whether independent effects need batch execution in the first version;
- how much dispatcher state belongs in `bpfman-model` versus `bpfman-core`;
  and
- whether compatibility requires byte-for-byte preservation of every current
  JSON and diagnostic field or only documented public output.

These questions should be answered by the local-load plus standalone-attach
slice and then revisited during the dispatcher proof. They should not be hidden
behind a generic framework designed in advance.


### Bounded parallel forwarding fault fixtures (9 October 2026)

Retained TX/direct REDIRECT, DEVMAP/DEVMAP_HASH unicast and broadcast contracts
now distribute their independent fixtures across two synchronous scoped workers.
Direct forwarding gives each worker two action/mask combinations; map unicast
splits the continuation masks, and broadcast splits ingress exclusion. Every
worker constructs and tears down its own application and fixture. The enclosing
kernel tests still run with `--test-threads=1`; backend script batches remain
sequential, with the existing Go runner's internal parallel scheduling.

The concurrency audit checked the remaining shared process/kernel boundaries:

- Namespace names use a process ID and atomic sequence; fixed interface names
  and packet markers are confined to each private network namespace. Commands
  select namespaces explicitly. Aya namespace entry uses disposable threads and
  does not change the fixture worker's network namespace.
- Runtime roots, bpffs mounts, stores, writer-lock inodes, fault decorators and
  counters are fixture-local. Workers share the runner's private mount namespace,
  but mount/unmount only their own temporary roots. They do not mutate process
  environment or install global subscribers.
- Broadcast tracepoints are global observations filtered by both the fixture's
  exact DEVMAP ID and input interface. Map lifetime checks observe the exact
  retained map ID, rather than global inventory counts. Tracefs format reads and
  bytecode fixture reads are read-only.
- All scoped workers are joined before forwarding a panic to libtest, so sibling
  fixture cleanup finishes before the next test or backend starts. Adapter
  namespace helpers remain scoped within each fixture operation.

No fault combinations, restoration/ownership assertions, survivor choices,
map identity/lifetime checks or 300 ms packet observation windows were removed.
No production code, dependencies, Aya code or script admission labels changed.
The worker limit bounds fixture concurrency; the adapter can additionally create
short-lived namespace threads and helper subprocesses.

`BPFMAN_KERNEL_TIMINGS=1` retains whole-test timings and parent-test attribution
for phase records. New `forwarding.worker` phases cover each complete worker,
including fixture cleanup. Existing phases overlap across workers, though direct
and unicast phases remain non-overlapping within each successful fixture.
Summed phase durations measure accumulated worker time, not test wall time;
worker records also contain the nested fixture phases and cannot be added to them.

Formatting and Clippy passed, followed by all 36 focused kernel contracts on both
stores. Telemetry contained all 832 forwarding fixture phases and 160 broadcast
fixture phases, plus 80 completed worker records. Per-test phase counts matched
the original fixture matrix. Worker totals fit within twice the enclosing test's
wall time, and fixture phase totals fit within their worker totals.

| Group | Previous full gate seconds | Two-worker focused seconds |
| --- | ---: | ---: |
| Ordinary TX/direct REDIRECT | 35.763 | 20.236 |
| Jumbo TX/direct REDIRECT and array DEVMAP | 54.599 | 29.740 |
| Ordinary array DEVMAP | 18.061 | 9.647 |
| Ordinary/jumbo DEVMAP_HASH unicast | 36.224 | 19.688 |
| Broadcast | 82.583 | 47.392 |
| All 36 affected contracts | 227.230 | 126.703 |

The focused run reduced elapsed time by approximately 100.5 seconds (44%). JSON
contributed 61.859 seconds and SQLite 64.844 seconds. Accumulated worker time was
252.403 seconds, illustrating the overlap; this change reduces elapsed time,
not total work. Existing capture windows remained intact. These are local
before/after samples, not a controlled benchmark.

Focused evidence: `/tmp/bpfman-forwarding-parallel-focused.log` and
`/tmp/bpfman-forwarding-parallel-focused-summary.json`.


The complete timed `direnv exec . make rust-check lint-make` exited successfully:
formatting, Clippy, userspace/compile-fail contracts, Rustdoc with warnings denied
and Makefile lint passed. All 96 kernel tests passed, with none failed or ignored.
Both stores passed all 84 isolated scripts and their four concurrent shared-runtime
scripts, including final inventory/artifact checks. The final output again
contained all 1,072 expected completed phase records and 96 whole-test records.

| Group | Previous full gate seconds | Two-worker full gate seconds |
| --- | ---: | ---: |
| Ordinary TX/direct REDIRECT | 35.763 | 18.839 |
| Jumbo TX/direct REDIRECT and array DEVMAP | 54.599 | 29.011 |
| Ordinary array DEVMAP | 18.061 | 9.762 |
| Ordinary/jumbo DEVMAP_HASH unicast | 36.224 | 19.480 |
| Broadcast | 82.583 | 45.291 |
| All 36 affected contracts | 227.230 | 122.383 |
| Both backend acceptance batches | 125.531 | 131.890 |
| Other retained kernel tests | 114.971 | 114.458 |
| Complete kernel stage | 467.88 | 368.81 |

The affected contracts saved 104.847 seconds (46%); the complete kernel stage
saved 99.07 seconds (21%), finishing in 6m09s. The unchanged script acceptance
batches varied upward by approximately six seconds; other retained tests were
nearly unchanged. JSON's affected contracts took 59.872 seconds and SQLite's
62.511 seconds. Summed worker time was 243.373 seconds, so phase totals must
continue to be interpreted as overlapping work rather than wall time.

Final evidence: `/tmp/bpfman-forwarding-parallel-rust-check.log`,
`/tmp/bpfman-forwarding-parallel-gate-summary.json` and
`/tmp/bpfman-forwarding-parallel-gate-timeline.jsonl`.


### Concurrent kernel stages and named script cases (9 October 2026)

The complete Rust gate now separates script acceptance from retained kernel
contracts. `rust/test-kernel.sh` discovers the complete libtest manifest, rejects
unclassified names and selects each case exactly once. Corpus and legacy Go
runner stages run serially. JSON contracts finish before SQLite contracts start.
Independent contracts use four top-level test threads by default; one and two
are available through `BPFMAN_KERNEL_TEST_THREADS`. With concurrent outer tests,
forwarding has one fixture worker rather than two, so nested scheduling does not
multiply the fixture concurrency. Focused targets keep their existing serial
outer runner and two forwarding workers.

All in-process network fixtures now share an atomic identity allocator. Short
hexadecimal interface names stay within Linux's 15-byte limit. The ordinary XDP
traffic helper receives its fixture's sender/receiver handle instead of
reconstructing names from the process ID. Fragment and namespace-replacement
fixtures also receive unique names. Network namespace entry still happens in
disposable adapter threads; runtime directories, mounts, fault state, descriptors
and counters remain fixture-owned. External commands inherit per-command
environment; concurrent tests do not mutate process environment or subscribers.
Tracepoint tests retain exact kernel IDs and private maps. Broadcast errors
remain filtered by exact map ID and interface.

The first four-thread run found a genuine shared observation: XDP loading checks
the global set of `xdp_dispatcher` programs to prove its temporary verification
target is released. It could mistake another test's live dispatcher for a leak.
That test now runs in a serial global-inventory stage per backend, with the
original assertion and reclamation deadline unchanged. The same exploratory run
reported one duplicate stimulus frame. Its cause was not confirmed. Packet
failures now include capture interface, sequence, kernel interface index, packet
type and actual/expected MAC addresses. The subsequent complete four-thread
contracts run passed, and three repetitions of concurrent switch/runtime/unload
contracts per store passed all 18 tests without another duplicate. Retain these
diagnostics rather than treating one unreproduced report as an established cause.

| Retained-contract scheduling | Passed cases | Stage seconds |
| --- | ---: | ---: |
| Previous serial outer runner, two forwarding workers | 94 | 236.841 |
| Two outer threads, one forwarding worker | 94 | 182.65 |
| Four outer threads, serial global-inventory stages | 94 | 95.46 |

These are local samples, not a controlled benchmark; the two-thread sample
preceded the explicit global-inventory separation. No assertions, fault cases,
survivor choices or 300 ms capture windows were removed. The serial load checks
are scheduled separately, not skipped. Fast shell runner contracts exercise
complete selection, exact filters, backend ordering, serial global stages,
invalid admission and stop-on-failure. They run in the userspace gate without
sudo or kernel resources.

The script bottleneck also contained an avoidable serial dimension: each DEVMAP
file ran its four fallback/proceed-on combinations one after another. The Go
runner now supports reusable `#pragma cases` metadata with named, typed JSON
input objects. Each case is a normal child subtest with the existing scheduler,
pooled network allocator, deadline, cancellation, defers and residue checks.
Isolation creates a fresh store and bpffs per case. Serial/exclusive labels and
repeat policy still apply; labels select files, and test-name filters can select
individual cases. Parent file subtests preserve existing selection/admission
checks. Malformed, duplicate or empty cases fail admission.

Eight existing DEVMAP/DEVMAP_HASH files declare `drop-stop`, `drop-continue`,
`pass-stop` and `pass-continue`. Their existing scenario body and assertions are
unchanged. The runner supplies only `BPFMAN_E2E_CASE` JSON, preventing parameter
keys from overriding runtime/binary settings; plain scripts have inherited case
input cleared. Standalone shell execution defaults to the complete four-case
matrix. There remain 84 admitted files (52 shared, 32 Rust-only), but isolated
acceptance now executes 108 script processes per backend: 76 plain files and
32 cases from eight parameterized files. All eight files retain their existing
Rust-only labels; this scheduling change makes no new Go parity claim.

Metadata validation, typed environment isolation and the complete Go shell test
suite passed, along with repository Go lint and runner admission/cancellation/
telemetry contracts. The runner guide documents case syntax and focused
selection. Suite/stage timers read Linux uptime to report elapsed time independent
of wall-clock adjustments; whole-test and phase totals overlap under concurrency
and must not be summed as wall time.

Evidence before the final gate: `/tmp/bpfman-kernel-parallel-two.log`,
`/tmp/bpfman-kernel-parallel-four.log` (exploratory failures),
`/tmp/bpfman-kernel-parallel-four-isolated.log`,
`/tmp/bpfman-stimulus-concurrency.log`, `/tmp/bpfman-script-cases-unit.log`,
`/tmp/bpfman-script-cases-runner-contracts.log` and
`/tmp/bpfman-script-cases-go-lint.log`.


The first full acceptance attempt caught a script-input comparison error:
structured objects cannot be compared directly with `null` in the DSL. The
helper now uses jq to produce a scalar Boolean, as other structured comparisons
do. The full gate was rerun after this correction; no scripts or cases were
removed or relabelled to make it pass.

Final `direnv exec . make rust-check lint-make` exited successfully. Formatting,
Clippy, all userspace/compile-fail contracts, the fast runner scheduling contracts,
Rustdoc with warnings denied and Makefile lint passed. All 96 discovered kernel
tests passed exactly once, with none ignored. Per-test phase counts matched the
unchanged forwarding/broadcast matrix: 832 forwarding phases, 160 broadcast
phases and 40 worker records (one per helper invocation under four-thread
execution), all completed. The reduction from 80 to 40 worker records reflects
removing nested two-worker scheduling; it removes no fixture or observation.

| Complete gate component | Previous kernel stage seconds | Final seconds |
| --- | ---: | ---: |
| Both backend script batches | 131.890 | 116.83 |
| Retained kernel contracts | 236.841 | 96.87 |
| Complete kernel stage | 368.81 | 213.75 |

The final stage breakdown was corpus 116.83 s, JSON global inventory 0.80 s,
JSON independent contracts 45.83 s, SQLite global inventory 0.85 s,
SQLite independent contracts 48.91 s and legacy Go 0.48 s. Suite elapsed time
includes discovery and process-launch overhead, so it differs slightly from the
sum of stages. The kernel stage saved 155.06 s (42%), finishing in 3m34s.
These are local samples, not a controlled benchmark or full build-duration claim.

Each backend passed all 84 admitted parent files, every named case from the eight
DEVMAP files, and its four concurrent shared-runtime scripts. The final timeline
contained 225 successful process/start/end records: 108 isolated cases per store,
four shared cases per store and one legacy Go script. All 64 named DEVMAP cases
across both stores completed cleanup; inventory/artifact checks precede their end
markers. JSON's isolated/shared batches took 41.434/15.511 s and SQLite's took
43.543/16.211 s. Named DEVMAP cases typically took around six seconds; other long
scripts still determine the batch completion time. The unexplained exploratory
duplicate-frame report did not recur in the stress run or complete final gate;
keep its diagnostic note and enriched probe output for future investigation.

Final evidence: `/tmp/bpfman-kernel-stages-final-rust-check.log`,
`/tmp/bpfman-kernel-stages-final-summary.json`,
`/tmp/bpfman-kernel-stages-final-phase-matrix.json` and
`/tmp/bpfman-kernel-stages-final-gate-timeline.jsonl`.


### Expanded packet cases and script throughput (9 October 2026)

The saved timeline identified the next corpus bottleneck: broadcast files took
20–23 seconds each, running independent ingress-inclusion and ingress-exclusion
fixtures serially. Eight broadcast files now declare `include-ingress` and
`exclude-ingress` cases. Eight TX/direct REDIRECT files declare `stop` and
`continue` cases for their independent proceed-on masks. They use the existing
Go runner's case metadata, scheduler and pooled networks; no additional runner
syntax or DSL builtin was needed. The packet scenario bodies, survivor checks,
fragment/error evidence and 300 ms capture windows remain unchanged.

A shared `delivery_case` helper reads typed JSON input using existing `exec` and
jq commands. Each family validates its supported parameters before creating a
fixture. With input absent, direct shell execution still runs the complete
matrix; an unprivileged shell check also verified the helper's null default.
Case parameters select only the independent dimension: they cannot replace the
script's object, mode, frame size, action or expected delivery assertions.

There remain 84 admitted files: 52 shared and 32 Rust-only. Twenty-four files now
expand to 64 named cases, while 60 plain files still execute once. Isolated
acceptance therefore runs 124 script processes per backend. Existing labels are
unchanged. Go passed all eight cases from the four shared ordinary-driver
TX/REDIRECT and array/hash broadcast scripts, including final inventory/artifact
checks. That comparison does not promote any Rust-only scenario to shared parity.

Splitting these cases alone passed the complete gate in 210.99 s (3m31s), versus
213.75 s (3m34s): only a small improvement. All 96 kernel tests ran exactly once,
and every file/case passed on both stores. The isolated JSON/SQLite batches took
40.999/41.303 s including invocation overhead; shared coverage took
15.858/16.207 s. The process timeline still showed work queued behind the Go
runner's 16 slots. Shortening individual scripts did not remove the throughput
limit.

A separate measurement used the runner's existing `PARALLEL=32` setting, with
backends sequential, isolated runtimes and private mount namespaces:

| Isolated process timeline | 16 slots, seconds | 32 slots, seconds |
| --- | ---: | ---: |
| JSON | 40.929 | 33.397 |
| SQLite | 41.227 | 36.666 |

Both 32-slot batches passed every one of their 124 processes and cleanup checks.
Timeline start/end pairs confirmed a maximum of 32 active cases and no unresolved
case at the end. These are local samples, not a controlled benchmark; the table
uses process/start/end markers rather than mixing them with invocation totals.
More concurrency raises some individual process times while reducing batch wall
time.

Rust's isolated acceptance now requests 32 slots from the existing Go runner;
the explicit shared-runtime subset requests four. The normal Make `PARALLEL`
override survives sudo and chooses the script limit independently of retained
kernel-test threads. A focused `PARALLEL=2` run verified the actual timeline limit
and completed its tracepoint script. Backend order, suite locks, admission,
timeouts, defers and residue assertions are unchanged.

Evidence: `/tmp/bpfman-expanded-cases-rust-check.log`,
`/tmp/bpfman-expanded-cases-summary.json`,
`/tmp/bpfman-expanded-cases-phase-matrix.json`,
`/tmp/bpfman-expanded-cases-gate-timeline.jsonl`,
`/tmp/bpfman-case-concurrency-32.log`,
`/tmp/bpfman-case-concurrency-32-summary.json`,
`/tmp/bpfman-case-concurrency-32-timeline.jsonl`,
`/tmp/bpfman-expanded-cases-go.log`,
`/tmp/bpfman-expanded-cases-go-timeline.jsonl` and
`/tmp/bpfman-script-parallel-override-timeline.jsonl`.

The first full gate after selecting 32 slots found a cleanup failure on JSON's
`TestMultiProgTracepoint_LoadAttachDetachUnload`: the script process exited zero
and inventory/artifact checks succeeded, but normal bpffs unmount returned
`EBUSY`. Thirty-one other cases were active. SQLite completed its acceptance;
the corpus stage failed and stopped subsequent stages. The mount holder was not
identified, so higher concurrency is an observed trigger rather than an
established root cause. A process's zero exit code alone is not proof that its
runner cleanup passed; inspect the suite outcome as well as timeline pairs.

Isolated-runtime cleanup now waits up to five seconds only for `EBUSY` references
to drain, polling every 10 ms before attempting normal unmount again. Successful
cleanup still requires the mount to release; no lazy/forced detach is used, no
inventory/pin assertion changes, and persistent holders or other errors fail.
Polling occurs only on busy mounts, and the runner logs its poll count. Two fast
real-kernel contracts hold an opened bpffs directory: one releases it and proves
normal unmount succeeds; the other retains it through a short deadline, verifies
`EBUSY` and deadline causes, proves the mount remains attached, then explicitly
releases it. Twenty repetitions passed both contracts. Repository Go lint passed.

Failure/contract evidence: `/tmp/bpfman-expanded-cases-final-rust-check.log`,
`/tmp/bpfman-expanded-cases-final-gate-timeline.jsonl`,
`/tmp/bpfman-bpffs-drain-contracts.log` and
`/tmp/bpfman-bpffs-drain-go-lint.log`.

The final timed `direnv exec . make rust-check lint-make` exited successfully
with bounded normal-unmount cleanup and the 32/four-slot defaults. Formatting,
Clippy, userspace/compile-fail and shell scheduling contracts, Rustdoc with
warnings denied and Makefile lint passed. All 96 discovered kernel tests ran
exactly once with none failed or ignored. Repository Go lint and explicit
e2e-tagged runner lint also passed. Required serial top-level runner tests retain
their scheduling, with narrow lint explanations; case-input imports are formatted.

| Complete gate component | First concurrent-stage gate, seconds | Expanded cases at 16 slots, seconds | Final 32-slot gate, seconds |
| --- | ---: | ---: | ---: |
| Both backend script batches | 116.83 | 114.52 | 95.26 |
| Retained kernel contracts | 96.87 | 96.43 | 97.97 |
| Complete kernel stage | 213.75 | 210.99 | 193.25 |

The final kernel stage took 3m13s: 20.50 s (10%) less than the first concurrent-stage
checkpoint, and 175.56 s (48%) less than the preceding committed 368.81 s (6m09s)
checkpoint. Retained contracts varied upward slightly; the improvement came from
script acceptance. These are local samples rather than a controlled benchmark
or a full build-time measurement.

Final stages were corpus 95.26 s, JSON global inventory 0.80 s, JSON independent
contracts 46.12 s, SQLite global inventory 0.87 s, SQLite independent contracts
49.72 s and legacy Go 0.46 s. Each store passed all 84 admitted files, all 64
named cases and all four concurrent shared-runtime scripts. The final timeline
contained 257 successful script processes with matching start/end markers:
124 isolated processes and four shared processes per backend, plus legacy Go.
Actual isolated/shared runner limits were 32/four, with observed maxima of
32/four active scripts. Process/start/end wall times were JSON 30.444/15.831 s
and SQLite 32.436/16.113 s; invocation totals were 30.518/15.904 s and
32.507/16.186 s respectively. Cleanup checks and normal unmount precede end
markers; the full suite outcome also confirms cleanup succeeded.

Per-test phase counts again matched the unchanged fault/survivor matrix:
832 forwarding phases, 160 broadcast phases and 40 worker records, all completed.
The retained exploratory duplicate-frame note remains; no duplicate report
occurred in the final gate. The busy-mount holder from the failed gate remains
unidentified; bounded normal release and persistent-holder rejection are the
verified contract, rather than a claim about that holder's origin.

The next obvious scheduling cost is the explicit shared-runtime cohort: it still
adds about 16 seconds per backend after isolated acceptance finishes. A future
runner change could overlap those cohorts in one backend invocation while
retaining separate runtime scopes, shared-store concurrency and cohort-wide
cleanup checks. That needs explicit scoped runner support; simply dropping the
shared cohort or running competing suite-lock holders would lose coverage.
Retained contracts now contribute about 98 seconds and should continue to use
phase evidence before changing concurrency or fixture boundaries.

Final evidence: `/tmp/bpfman-bpffs-drain-final-rust-check.log`,
`/tmp/bpfman-bpffs-drain-final-summary.json`,
`/tmp/bpfman-bpffs-drain-final-phase-matrix.json`,
`/tmp/bpfman-bpffs-drain-final-gate-timeline.jsonl` and
`/tmp/bpfman-bpffs-drain-runner-lint.log`.


### Overlapping script cohorts (10 October 2026)

The Rust corpus now uses one Go-runner invocation per backend. Two named cohorts
enter the existing parallel queue together: all admitted files/cases retain their
isolated runtimes, and four lifecycle scripts additionally share one owned
runtime. JSON and SQLite still run sequentially, and the system-wide suite lock
is unchanged. The shared cohort is capped at four executing scripts within the
same 32-slot runner; the Make `PARALLEL` override remains independent of retained
Rust kernel threads. No packet assertions or observation windows changed.

`BPFMAN_E2E_SHARED_SCRIPTS` names comma-separated script basenames for the
additional shared pass. It requires isolation and cannot bypass selector or
implementation admission. Invalid, duplicate, missing or unadmitted names fail
before execution; admitted exclusive scripts also prohibit overlapping cohorts.
Normal Go runs and existing test names remain unchanged when the setting is
absent. Mixed tests use `/isolated/scripts/` and `/shared/scripts/`, and Rust checks
both cohorts' expected PASS rows so a filter cannot silently omit acceptance.

Each isolated case still checks empty program/link/dispatcher inventories and
artifact collections before normal bpffs unmount. The shared cohort now owns its
runtime inside the Go runner and applies those same checks after all shared
scripts finish, then normally unmounts it. The existing bounded busy-reference
release remains; persistent holders still fail. Configuration and case parameters
never mutate the process environment while scripts run concurrently.

Telemetry separates script exit from cleanup: all script markers carry
`RuntimeScope`; `script_end` carries a test outcome; `runtime_cleanup` reports
verification/unmount success or failure independently of body exit; and
`cohort_end` follows all children and owned-runtime cleanup. A shared script's
successful end does not imply successful cohort cleanup. No captured output,
arguments, metadata or store contents are added to telemetry.

Temporary negative fixtures deliberately left an artifact after a successful
script exit. All three script processes exited zero, while both affected owned
runtimes reported failed cleanup, the isolated test failed, and the shared cohort
failed after its script had passed. Six admission checks rejected invalid,
duplicate, missing, unselected, non-isolated or exclusive configurations before
any cohort/script execution. A two-slot repeat check ran 16 processes: eight
isolated repetitions each used a distinct runtime, eight shared repetitions used
one common runtime, the scopes never shared paths, and all nine runtimes were
cleaned and removed. Fast runner admission, case input, cancellation, process
telemetry and real bpffs release contracts passed; e2e-tagged runner lint passed.

| Kernel stage component | Previous checkpoint, seconds | Overlapping cohorts, seconds |
| --- | ---: | ---: |
| Both backend script batches | 95.26 | 67.36 |
| Retained kernel contracts | 97.97 | 95.81 |
| Complete kernel stage | 193.25 | 163.20 |

The kernel stage fell by 30.05 s (16%), from 3m13s to 2m43s. Acceptance accounts
for 27.90 s of that improvement; retained contracts also varied slightly. These
are local samples, not a controlled benchmark or the full build/gate duration.
Shared scripts took longer individually while overlapping the other work:
JSON/SQLite shared process windows were 29.099/31.498 s, versus roughly 16 s in
the previous separate batches. The isolated windows were 31.704/35.392 s, and
the complete combined invocations took 31.778/35.470 s. Overlap eliminates the
serial tail despite this contention; it does not make each script faster.

All 96 discovered kernel tests ran exactly once, with none failed or ignored.
Each store passed all 84 admitted files, all 64 named cases and the four additional
shared scripts: 124 isolated plus four shared processes per store, and one legacy
Go process, for 257 total. Admission remains 52 shared and 32 Rust-only files;
labels and scenario matrices are unchanged. The timeline proved both cohorts
had scripts active simultaneously, total activity never exceeded 32 and shared
activity never exceeded four. All 250 owned-runtime cleanup outcomes and four
cohort end outcomes passed. The full per-test phase matrix matched the previous
checkpoint: 292 test/phase pairs and 1032 completed records, comprising 832
forwarding phases, 160 broadcast phases and 40 worker records.

Formatting, Clippy, userspace/compile-fail and shell scheduling contracts, kernel
acceptance and warnings-denied Rustdoc all passed through `rust-check`. The
combined command subsequently failed Make's undefined-variable probe because the
new optional setting lacked an empty Make default. Adding that default and
rerunning `rust-fmt lint-make` passed; no kernel behaviour changed. Go comparison
also passed all eight ordinary driver TX/REDIRECT and array/hash broadcast cases,
including isolated cleanup and final test outcomes.

Evidence: `/tmp/bpfman-overlap-rust-check.log`,
`/tmp/bpfman-overlap-gate-timeline.jsonl`, `/tmp/bpfman-overlap-summary.json`,
`/tmp/bpfman-overlap-phase-matrix.json`,
`/tmp/bpfman-overlap-runner-contracts.log`,
`/tmp/bpfman-overlap-runner-lint-final.log`,
`/tmp/bpfman-overlap-make-final.log`,
`/tmp/bpfman-overlap-negative-check.log`,
`/tmp/bpfman-overlap-negative-summary.json`,
`/tmp/bpfman-overlap-go-final.log` and
`/tmp/bpfman-overlap-go-final-timeline.jsonl`.

Retained Rust contracts now account for about 96 seconds of the 163-second kernel
stage. Further reductions should start with their per-test and phase evidence,
while preserving fault matrices, ownership proofs and packet observation windows.

### Eight-worker retained contracts (11 October 2026)

The existing `kernel-timing` records already covered every kernel test. New opt-in
`kernel-test-start` and `kernel-test-end` records make their overlap measurable:
process ID, test name and monotonic seconds from that process's clock origin,
plus the outcome on end records. Pair by process ID and test name; each backend
invocation has its own origin. End records include body and teardown, and the
old elapsed/phase records remain available unchanged. No command arguments,
runtime paths or store contents enter these new records. Missing end records or
a failed runner exit still invalidate a run.

The concurrency audit retained these boundaries:

- Runtime roots, mounts, stores, lock files and fault state belong to each fixture.
- The atomic fixture allocator supplies unique namespace and host-veth names;
  fixed names such as `in0` are confined to each private network namespace.
- Namespace entry runs on fresh disposable adapter threads and never changes
  another worker's namespace or process-wide environment.
- Redirect-error observation filters by the fixture's map ID; program, map and
  link reclamation checks target owned IDs. TC filters and clsact evidence remain
  confined to their namespace and exact attachment identities.
- The two XDP load tests compare global dispatcher inventories and remain in
  separate serial stages. Corpus, legacy Go and backend boundaries also remain
  sequential. Script concurrency is unchanged.

Independent retained tests now default to eight outer workers. Forwarding keeps
one inner fixture worker under concurrent outer execution, so nesting cannot
turn eight into sixteen. Focused serial targets still use two fixture workers,
joining all workers before propagating a panic. `BPFMAN_KERNEL_TEST_THREADS`
accepts 1, 2, 4 or 8; fast scheduler contracts verify every setting, the default,
serial global stages, backend order and rejection before effects. The local
measurement host exposes 16 CPUs; lower limits remain available for other hosts.

The four-worker repeat kept all four slots occupied for 47.762 of the JSON
stage's 49.12 seconds and 50.183 of SQLite's 52.79 seconds. Unused capacity
between the first test start and last end was only 2.194/4.633 slot-seconds.
Reordering the same work at four workers therefore has little headroom. Packet
observation remains the largest forwarding phase group, while setup includes
fresh program loads for distinct action, continuation, map and fragment cases.
Existing fixtures already reuse networks/programs across both survivor choices;
this slice preserves that structure and changes scheduling without sharing new
ownership across independent cases. All restoration assertions, fault matrices,
fragment reads, redirect-error evidence and 300 ms observation windows remain.

Validation used the normal Make targets, sequentially, with the runner file
unchanged while each shell process executed it:

```sh
direnv exec . env BPFMAN_KERNEL_TIMINGS=1 BPFMAN_KERNEL_TEST_THREADS=4 \
  make rust-test-kernel-load > /tmp/bpfman-contract-workers-4-repeat.log 2>&1
direnv exec . env BPFMAN_KERNEL_TIMINGS=1 \
  BPFMAN_E2E_SCRIPT_TIMELINE=/tmp/bpfman-contract-workers-gate-timeline.jsonl \
  make rust-check lint-make > /tmp/bpfman-contract-workers-gate.log 2>&1
```

| Stage, seconds | First four-worker sample | Repeated four-worker sample | Eight-worker full gate |
| --- | ---: | ---: | ---: |
| JSON independent contracts | 62.31 | 49.12 | 32.37 |
| SQLite independent contracts | 52.91 | 52.79 | 34.15 |
| Both serial global checks | 2.13 | 1.96 | 1.88 |
| Legacy Go contract | 0.58 | 0.58 | 0.56 |
| Retained stage subtotal | 117.93 | 104.45 | 68.96 |
| Script acceptance | — | — | 81.40 |
| Complete kernel stage | — | — | 150.41 |

Both contract-only four-worker runs exited zero and ran all 94 retained tests;
their wrapper totals were 117.98 and 104.50 seconds. The repeated baseline
avoids treating the first sample's slower JSON execution as an eight-worker
speedup. Against the repeated subtotal, retained work fell by 35.49 seconds
(34%). These are local samples, not a controlled benchmark. Script time also
varied: it was 67.36 seconds at the prior checkpoint and 81.40 here, despite
unchanged scheduling. The overall kernel stage improved from 163.20 to 150.41
seconds; this does not measure builds, userspace tests or total gate duration.

An initial eight-worker measurement passed all 94 retained tests but its shell
wrapper exited 127 before final counters: editing the runner's default while it
was still executing changed the file beneath the shell's read offset. That run
is not a successful gate. The subsequent full gate used a stable runner, exited
zero and supersedes it. No kernel failure or weakened assertion was involved.

The successful full gate ran all 96 discovered tests exactly once, with no
failures or ignored tests. Start/end records paired for every test, agreed with
the existing elapsed records and proved peak outer activity of eight for each
independent backend stage and one for serial stages. Every per-test phase count
matched both four-worker baselines and the prior checkpoint: 292 test/phase
pairs, 832 forwarding phases, 160 broadcast phases and 40 fixture-worker records.
Both stores passed all 84 admitted script files, all 64 named cases and the four
additional shared scripts. All 257 script processes, 250 owned-runtime cleanup
outcomes and four cohort completions passed; script scope overlap and its 32/four
limits remain intact. Formatting, Clippy, userspace/compile-fail tests, scheduler
contracts, real-kernel acceptance, warnings-denied Rustdoc and Make lint passed.

Eight workers expose a new scheduling tail: JSON/SQLite had 48.946/46.949 unused
slot-seconds between their first start and last end, compared with only
2.194/4.633 at four workers. Jumbo forwarding tests remain the longest, at
16.16–17.85 seconds. A next slice can split their already independent delivery
and DEVMAP groups into separately scheduled contracts, preserving each fixture
and fault matrix while letting idle workers take smaller jobs. Idle slot-seconds
are overlapping capacity, not wall time or a guaranteed saving.

Evidence: `/tmp/bpfman-contract-workers-4.log`,
`/tmp/bpfman-contract-workers-4-repeat.log`,
`/tmp/bpfman-contract-workers-gate.log`,
`/tmp/bpfman-contract-workers-gate-timeline.jsonl`,
`/tmp/bpfman-contract-workers-comparison.txt`,
`/tmp/bpfman-contract-workers-gate.log.summary.json`,
`/tmp/bpfman-contract-workers-acceptance-summary.json` and
`/tmp/bpfman-contract-workers-acceptance-phase-matrix.json`.

### Separately scheduled jumbo forwarding contracts (11 October 2026)

Four combined multi-buffer tests now become eight independently scheduled
contracts: TX/direct REDIRECT delivery and array DEVMAP, each on JSON/SQLite
and driver/SKB ingress. Their helpers already construct independent networks,
runtimes, programs and fault state; the split changes only their test entry
points and timing names. All names retain `xdp_multibuffer_forwarding`, so the
existing focused Make target selects every split contract. The complete runner
still uses eight outer workers, one inner fixture worker, serial inventory
checks and sequential backend stages. No scheduler or production API changes
were needed.

The fresh unchanged baseline exposed a capture isolation bug before reaching
SQLite. `json_xdp_unload_lifecycle` expected PASS counts `[0, 3]` but received
`[2, 3]`: all three frames arrived at the receiver, while the sender socket also
counted two frames. The shared Go packet helper created AF_PACKET sockets with
an active protocol before binding their interface. That gap permits other
fixtures' frames in the same network namespace to queue; binding afterward
does not discard them. Unique interface names therefore did not provide full
capture isolation.

A deterministic probe in a disposable network namespace sent a foreign frame
between socket creation and bind. The old socket retained that frame after bind;
protocol zero at creation received only the later frame on its selected interface.
The helper now enables reception in the interface-specific bind. No frame is
discarded to mask this failure, and assertions, exact payload/sequence checks,
300 ms full-capture windows and the PASS stimulus deadline remain unchanged.
The rule is recorded in `rust/AGENTS.md`. The failed initial baseline is not
used as passing evidence; both timing comparison runs use the corrected helper.

Validation used the existing Make targets:

```sh
direnv exec . env BPFMAN_KERNEL_TIMINGS=1 make rust-test-kernel-load \
  > /tmp/bpfman-jumbo-split-baseline-fixed.log 2>&1
# After splitting the four combined test entry points:
direnv exec . env BPFMAN_KERNEL_TIMINGS=1 \
  BPFMAN_E2E_SCRIPT_TIMELINE=/tmp/bpfman-jumbo-split-gate-timeline.jsonl \
  make rust-check lint-make > /tmp/bpfman-jumbo-split-gate.log 2>&1
direnv exec . env BPFMAN_KERNEL_TIMINGS=1 make rust-test-kernel-load \
  > /tmp/bpfman-jumbo-split-contracts.log 2>&1
```

| Stage, seconds | Combined, contract-only baseline | Split, full gate | Split, contract-only repeat |
| --- | ---: | ---: | ---: |
| JSON independent contracts | 28.51 | 33.98 | 28.09 |
| SQLite independent contracts | 29.60 | 31.62 | 30.16 |
| Both serial global checks | 1.70 | 2.68 | 1.70 |
| Legacy Go contract | 0.49 | 0.48 | 0.48 |
| Retained stage subtotal | 60.30 | 68.76 | 60.43 |
| Script acceptance | — | 70.74 | — |
| Complete kernel stage | — | 139.55 | — |

All three runs exited zero. Contract-only wrapper totals were 60.32/60.48 s;
the baseline selected 94 of 96 discovered tests, and the split selected 98 of
100. The full gate selected all 100 exactly once, with none failed or ignored.
Start/end records pair for every test and prove peak outer concurrency of eight
in independent stages and one in serial stages. Mapping split names back to
their former combined parents preserves every per-test phase count: 292
normalized test/phase pairs and 1032 records, including 832 forwarding, 160
broadcast and 40 fixture-worker phases. No fault cases, continuation masks,
survivor choices, fragment reads, ownership proofs or capture windows were removed.

Idle capacity between first start and last end fell from 46.351/43.934 to
28.297/29.873 JSON/SQLite slot-seconds in the matching contract-only samples.
These overlap across workers and are not elapsed-time savings. Retained wall
time is effectively unchanged; the full gate's improvement from 150.41 to
139.55 s mostly reflects script acceptance varying from 81.40 to 70.74 s.
The split must not be credited with that corpus-time change. Longer per-test
durations after script acceptance also justify the contract-only repeat rather
than comparing its 68.76 s directly to the earlier 60.30 s baseline. These are
local samples, not a controlled benchmark.

Both stores passed all 84 admitted files, 64 named cases and four additional
shared scripts. All 257 script processes, 250 owned-runtime cleanup outcomes
and four cohort completions passed, with the 32/four script limits and scope
overlap preserved. Formatting, Clippy, userspace/compile-fail tests, scheduler
contracts, real-kernel acceptance, warnings-denied Rustdoc and Make lint passed.
Go lint reported zero issues. The existing file lifecycle, XDP lifecycle,
fill/drain/refill and TC ingress lifecycle scripts also passed against the Go
binary with isolated SQLite runtimes and the corrected shared helper.

The longest matching-run tests now contain ordinary or jumbo TX/direct REDIRECT
delivery, at 10.36–11.17 s. Each still bundles four independent action/mask
fixtures. A next slice can separately schedule TX and direct REDIRECT for both
frame shapes, preserving fixture reuse within each survivor pair, then measure
whether that reduces the remaining tail. More useful scheduling granularity
does not itself guarantee lower elapsed time.

Evidence: `/tmp/bpfman-jumbo-split-baseline.log` (failed original baseline),
`/tmp/bpfman-packet-bind-regression.py`,
`/tmp/bpfman-jumbo-split-baseline-fixed.log`,
`/tmp/bpfman-jumbo-split-gate.log`,
`/tmp/bpfman-jumbo-split-contracts.log`, their `.summary.json` reports,
`/tmp/bpfman-jumbo-split-comparison.json`,
`/tmp/bpfman-jumbo-split-gate-timeline.jsonl`,
`/tmp/bpfman-jumbo-split-acceptance-summary.json`,
`/tmp/bpfman-jumbo-split-acceptance-phase-matrix.json`,
`/tmp/bpfman-jumbo-split-lint-go.log` and
`/tmp/bpfman-jumbo-split-go-shared.log`.

### CLI cost under parallel acceptance (11 October 2026)

A fresh measurement of the committed code passed `make rust-test`: all 100
kernel tests executed, with 64.06 s in script acceptance and 59.47 s in retained
contracts, for 123.56 s total. Userspace targets reported another 40.56 s of test
execution, including 22.15 s in the fake-kernel lifecycle integration target;
these sums exclude compilation and prerequisite setup. The difference from the
earlier 139.55 s kernel sample is run-to-run variation, not a code improvement.
All 257 script processes, 250 owned-runtime cleanups and four cohort completions
passed. Whole-test timing pairs were intact; one DEVMAP setup phase interleaved
with libtest stdout, so this sample does not prove a completely parsed phase
matrix. The eight delivery contracts' phase records were intact: packet
observation accounted for 38.6% and setup for 30.0% of their summed sequential
phase durations. These durations overlap across tests and are not elapsed time.

Additional measurements used temporary executable wrappers named `bpfman` and
the CLI's existing `--trace-file`, with
`RUST_LOG=debug,bpfman_lock=trace,bpfman_fs=trace`. Only XDP/TC fill/drain/refill
commands were profiled. Each store ran the two scripts alone with one runner
slot, then the normal 32-slot corpus with its four-slot shared cohort. The Rust
binary, scripts, kernel and cleanup assertions stayed unchanged. Instrumented
standalone scripts measured about 15 s versus the earlier approximately 14 s
samples; this includes profiling overhead and run variation. The following
comparisons use equally instrumented runs.

| Mean CLI command duration, ms | JSON alone | JSON corpus, isolated | SQLite alone | SQLite corpus, isolated |
| --- | ---: | ---: | ---: | ---: |
| Program load, XDP script | 140.9 | 273.7 | 141.7 | 312.2 |
| XDP attach | 80.2 | 172.8 | 79.8 | 220.1 |
| Link detach, XDP script | 80.0 | 193.0 | 78.5 | 177.6 |
| Program unload, XDP script | 21.7 | 26.4 | 20.0 | 25.4 |

Each script performs 31 loads, 31 attaches, 31 detaches and 31 unloads. TC shows
the same pattern: standalone load/attach/detach means were approximately
142–145/77–78/75–77 ms, increasing to 263–318/194–227/129–175 ms in the corpus.
The profiled isolated scripts took 15.1–15.2 s alone and 26.1–31.1 s in the
corpus. Isolated writer-lock waits summed to only 10.5–25.3 ms per corpus script;
the shared XDP script instead waited 4.34 s on JSON and 5.41 s on SQLite. JSON
snapshot publication summed to roughly 0.3–0.6 s per command category in the
corpus. Store publication and lock acquisition therefore do not explain most
of the isolated command cost. Successful execution and cleanup markers were
validated for both corpora and all focused runs; 1334 command timelines parsed
with balanced span starts and ends.

An additional isolated XDP script sampled the first load, attach and detach
using `perf record -e cycles:u -F 999 --call-graph dwarf`. The script and its
cleanup passed. The three profiles contained 137/89/82 samples, with none lost.
Inclusive sampled cycles in `EbpfLoader::new` / kernel BTF loading were
83.66%/74.56%/72.45%. These are small diagnostic CPU samples, not wall-time
percentages or a measured optimization. They identify repeated kernel BTF
reading/parsing as the principal userspace hotspot in the unoptimized build.
Aya 0.14's constructor eagerly calls `Btf::from_sys_fs()`; an ordinary program
load constructs loaders for both the user object and its verification target,
while dispatcher replacement constructs another loader. Calling `.btf(None)`
or supplying cached BTF after `new()` does not avoid that constructor work.

The next bounded experiment should optimize compilation of the `aya-obj`
dependency in the development/test profile, then compare matched script and
retained-contract timings and run the full gate. This can target the measured
parser cost without modifying Aya source, changing program semantics or
weakening acceptance. Any proposal to reduce loader constructions must separately
preserve CO-RE, verifier targets, fragment flags and object ownership. More test
splitting has limited scheduling headroom and should follow measured reductions
in per-command CPU cost.

Evidence: `/tmp/bpfman-measure-current-report.txt`,
`/tmp/bpfman-measure-current.log`,
`/tmp/bpfman-measure-current-focused-comparison.json`, and
`/tmp/bpfman-cli-profile/` containing the four runner logs/timelines,
`analysis.json`, `summary.txt`, per-command Chrome traces and the three CPU
profiles with compact reports. Temporary wrappers and profiling files are not
repository dependencies; no production or test implementation changed.

### Optimized BTF parser and loader-use audit (11 October 2026)

The next measurement compiles only `aya-obj` at optimization level two using
`[profile.dev.package.aya-obj]`; test builds inherit this setting. Workspace code
keeps its normal debug profile, and dependency debug symbols remain available.
The build log confirms `rustc --crate-name aya_obj -C opt-level=2`; its overall
`unoptimized` summary still describes the workspace profile. The initial build
took 10.34 s. No Aya source, dependency version, application operation, fixture,
assertion, capture window or concurrency limit changed. The override is retained
after the following successful measurements and full gate; optimized dependency
locals can be harder to inspect in a debugger.

The previous CLI-profiling binary was archived before rebuilding. Matching
temporary wrappers captured the same two standalone scripts per store and the
same normal mixed corpus per store. All 1334 per-command timelines parsed with
balanced spans, and every per-script command-category count matched the baseline.

| Profiled script, seconds | Before | Optimized `aya-obj` |
| --- | ---: | ---: |
| JSON XDP, alone | 15.247 | 10.290 |
| JSON TC, alone | 15.087 | 10.175 |
| SQLite XDP, alone | 15.186 | 10.372 |
| SQLite TC, alone | 15.240 | 10.212 |
| JSON XDP, isolated in corpus | 27.856 | 19.065 |
| JSON TC, isolated in corpus | 26.083 | 19.849 |
| SQLite XDP, isolated in corpus | 30.746 | 18.176 |
| SQLite TC, isolated in corpus | 31.140 | 19.809 |

Standalone XDP load means fell from 140.9/141.7 to 57.6/59.1 ms on JSON/SQLite;
attach means fell from 80.2/79.8 to 41.7/43.2 ms. The shared XDP scripts also
improved, from 30.968/33.007 to 21.753/21.634 s. These are local samples with
profiling overhead and scheduling variation, not guaranteed production speedups.
All four runner invocations passed, including 256 corpus processes, 250 corpus
owned-runtime cleanups, four cohort completions and the four focused processes
and cleanups. Both corpora preserved peak concurrency of 32 globally and four
in the shared scope, with scope overlap.

The complete `direnv exec . env BPFMAN_KERNEL_TIMINGS=1
BPFMAN_E2E_SCRIPT_TIMELINE=/tmp/bpfman-aya-build-measure/gate-timeline.jsonl
make rust-check lint-make` gate then exited zero:

| Kernel stage, seconds | Earlier unchanged-code measurement | Optimized parser gate |
| --- | ---: | ---: |
| Script acceptance, both stores | 64.06 | 54.78 |
| Retained contracts, including serial stages | 59.47 | 46.61 |
| Complete kernel stage | 123.56 | 101.45 |

The observed complete-kernel reduction is 17.9%, with 21.6% in retained contracts.
All 100 tests ran exactly once; all 1032 retained phase counts match the prior
complete baseline, including every fault/lifetime combination. Both stores
passed their 84 admitted files, 64 named cases and four extra shared scripts;
all 257 process exits, 250 owned-runtime cleanups and four cohort outcomes passed.
Formatting, Clippy, userspace/compile-fail and scheduler contracts, Rustdoc and
Make lint passed. Raw gate stdout/stderr were saved separately to avoid libtest
stdout interleaving with timing records; the analysis log groups unchanged timing
records by the runner's existing stages and retains the raw evidence.

The loader-use audit found ordinary public-API use rather than an accidental
reload of members during replacement. Aya's `EbpfLoader::new()` eagerly loads
kernel BTF even before the caller can select `.btf(None)` or supply cached BTF.
Its mutable `.load()` supports reuse, but global overrides and extension names
remain in the builder and have no public reset. Blindly sharing one builder
between user objects and differently configured verification dispatchers would
therefore risk changing load semantics. Go also uses a separate verification
dispatcher for XDP/TC, then reuses pinned members during replacement.

An isolated syscall probe of the first XDP load, attach and detach observed
two/one/one opens of `/sys/kernel/btf/vmlinux` in Rust. The same existing XDP
script passed against Go on SQLite, including normal cleanup, and its matching
commands opened kernel BTF zero times. The vendored cilium/ebpf relocation path
returns before loading kernel types when there are no CO-RE relocations, and its
kernel BTF reader caches decoded types within the process when needed. This
explains a real efficiency difference in the library defaults. It does not
justify dropping required verification targets or disabling CO-RE. An upstream
lazy or explicitly supplied BTF constructor remains a useful future option;
calling `.btf(None)` after Aya's current constructor would not fix the measured
work. Further experiments can profile the remaining optimized-build cost before
changing loader ownership or scheduling.

Evidence: `/tmp/bpfman-aya-build-measure/` contains `optimized-build.log`, the
archived `baseline/bpfman`, four profiled runner logs/timelines, `analysis.json`,
`comparison.json`, the raw `gate.stdout.log` / `gate.stderr.log`, derived
`gate.log` / `gate.log.summary.json`, `gate-acceptance-summary.json` and the
Rust/Go syscall diagnostic logs. Wrappers and analysis scripts remain temporary
measurement tooling, not repository dependencies.


### Further dependency profiling and fake-kernel storage costs (11 October 2026)

CPU sampling was repeated with the retained `aya-obj` level-two override. The
same isolated XDP fill/drain/refill script and normal runtime cleanup passed.
The first load/attach/detach profiles contained 57/44/45 samples with none lost.
Inclusive sampled cycles in `EbpfLoader::new` / kernel BTF parsing were
46.37%/29.97%/28.11%, compared with 83.66%/74.56%/72.45% before parser
optimization. Remaining `EbpfLoader::load` work accounted for
10.56%/3.54%/7.66%. These small samples include diagnostic tracing overhead;
ancestral stack percentages overlap and must not be added or read as wall time.

A reversible experiment also compiled `aya` at optimization level two. Both
binaries were archived before comparison, and the build log confirmed the Aya
compiler override. Eight sequential runner invocations exercised the unchanged
XDP and TC fill/drain/refill scripts: two samples per binary per store, with
baseline/candidate/candidate/baseline ordering on JSON and the reverse on
SQLite. These timing controls did not enable CLI tracing or CPU sampling.

| Mean script process time, seconds | `aya-obj` optimized | Both Aya crates optimized |
| --- | ---: | ---: |
| JSON XDP | 9.347 | 9.257 |
| JSON TC | 9.060 | 9.014 |
| SQLite XDP | 9.621 | 9.590 |
| SQLite TC | 9.521 | 9.443 |

All 16 script processes and owned-runtime cleanups passed. The observed
0.33–0.96% differences do not justify another dependency override; the additional
Aya setting was removed. The committed `aya-obj` override remains, with workspace
code in its ordinary debug profile. No loader construction, verifier target,
CO-RE behavior, assertion, fixture or concurrency limit changed.

The 60-test fake-kernel lifecycle suite was then timed using a temporary stdout
observer with one libtest worker, without changing test bodies. All tests passed
in 45.30 s. Its two XDP replacement failure matrices dominated: 8.55 s on JSON
and 15.16 s on SQLite. These are serial diagnostic timings, not the ordinary
parallel suite duration. Each matrix preserves all 88 combinations of attach or
detach, forward failure, failure phase and cleanup failure, including explicit
retry and residue assertions. The fake kernel still uses the real filesystem
and the two production store backends.

Separate syscall-summary runs of those two matrices passed on the normal
Btrfs-backed `/tmp`. JSON spent 7.815 s in 1224 `fsync` calls during a 9.45 s
instrumented test; SQLite spent 13.204 s in 2888 calls during a 16.02 s test.
The SQLite matrix therefore performs about 2.36 times as many synchronization
calls, although its mean call latency was lower. This identifies a backend
storage cost; the aggregate probe does not assign each call to bytecode,
snapshot publication or SQLite WAL/checkpoint work. `strace -f -w -c` also
counts the harness thread's `futex` join wait, which overlaps the worker and
must not be added to its elapsed time.

The complete, unchanged 60-test suite was then run with normal libtest
parallelism through `make rust-test-kernel-fake` on each filesystem:

| Fixture filesystem | Tests passed | Suite seconds |
| --- | ---: | ---: |
| Btrfs (`/tmp`) | 60 | 21.97 |
| tmpfs (owned temporary directory under `/dev/shm`) | 60 | 2.22 |

Only the second invocation's `TMPDIR` changed. Both production stores, actual
files, reopening, locks, publication, cleanup and every failure combination
remained active. The temporary tmpfs parent was empty after the tests and
removed normally. Matching syscall probes on tmpfs retained exactly
1224/2888 `fsync` calls, taking 0.0036/0.0112 s; both matrices passed. This is
an observed 89.9% reduction for this fake-kernel suite, not a reduction in the
real-kernel stage or proof of physical storage durability.

The next bounded implementation should give this fake-kernel suite an explicit,
owned memory-backed fixture scope with a portable disk-backed fallback. Keep
actual synchronization operations enabled and retain separate real-filesystem
persistence/durability contracts. Scope any temporary-directory selection to
this target rather than changing every workspace test or real-kernel fixture.
No persistent test-runner change was made during these measurements.

Evidence: `/tmp/bpfman-aya-next-measure/` contains archived baseline and candidate
binaries, the optimized-parser CPU samples/reports, `candidate-build.log`, eight
script logs/timelines and `benchmark-summary.json`, `fake-serial-timing.json`,
`fake-experiments.json`, and Btrfs/tmpfs syscall summaries for both matrices.
Temporary profiling wrappers, the stdout observer and the supplementary Make
file are measurement tooling only.

The normal `direnv exec . env BPFMAN_KERNEL_TIMINGS=1
BPFMAN_E2E_SCRIPT_TIMELINE=/tmp/bpfman-aya-next-measure/gate-timeline.jsonl
make rust-check lint-make` gate subsequently exited zero, with disk-backed fake
fixtures. Formatting, Clippy, all userspace/compile-fail and scheduler contracts,
real-kernel acceptance, Rustdoc and Make lint passed. The normal fake suite took
22.05 s. The complete kernel stage took 100.21 s
(52.92 s scripts and 47.23 s retained stages).
All 100 kernel tests ran exactly once, and all 1032 retained phase counts and
test identities matched the prior complete gate. Both stores passed all 84
admitted files, 64 named cases and four additional shared scripts; all 257
process exits, 250 owned-runtime cleanups and four cohort outcomes passed.
The temporary additional Aya override is absent from the final workspace.
Raw gate stdout/stderr and the corresponding coverage reports are retained
in the same measurement directory. This slice changes only this document.


### Owned tmpfs fixtures for the fake kernel (11 October 2026)

The existing Cargo test runner now selects `test-kernel-fake.sh` only for the
`kernel_lifecycle` binary. Both the focused `rust-test-kernel-fake` target and
the automatic userspace gate supply this runner; automatic target discovery
still includes every nonprivileged integration target. Other targets preserve
their incoming `TMPDIR`, and the privileged kernel runner retains its existing
namespace and concurrency behavior.

The fake runner verifies that `/dev/shm` is tmpfs and creates a private owned
suite directory there when possible. Missing tmpfs or failed directory creation
falls back to an owned directory under the normal `TMPDIR` (or `/tmp`).
`BPFMAN_FAKE_KERNEL_TMPFS=0` explicitly selects that fallback. Only the test
child receives the selected `TMPDIR`. Each fixture still creates its own
subdirectory and uses the same production stores, real files, locks and
synchronization calls. No Rust assertion, failure matrix or fixture body changed;
no dependency, privilege or asynchronous runtime was added.

After the child exits, the runner requires the owned suite directory to be empty
and removes it with `rmdir`. Residue fails cleanup and remains available for
inspection; successful test exit cannot hide failed cleanup. The runner reports
fixture selection and cleanup outcome, preserves a failed child's status, and
forwards termination before waiting for the child and cleaning its scope.
Fast shell contracts cover selection/fallback, arguments, exit status, signal
handling, residue refusal and unchanged temporary-directory scope for unrelated
targets. They run in the normal userspace gate without sudo or kernel state.

The focused suite passed all 60 tests in 2.47 s on tmpfs, including empty-scope
cleanup. Its forced default-filesystem run with `TMPDIR=/tmp` passed the same
60 tests and cleanup in 21.87 s. This retains the measured saving through the
normal Make targets while preserving an explicit disk-backed diagnostic run.
Shell syntax, ShellCheck and the fast runner contracts passed.

The full `direnv exec . env BPFMAN_KERNEL_TIMINGS=1
BPFMAN_E2E_SCRIPT_TIMELINE=/tmp/bpfman-fake-tmpfs-gate/gate-timeline.jsonl
make rust-check lint-make` gate exited zero. The fake-kernel target passed all
60 cases in 2.40 s with a verified tmpfs scope and successful removal. All
58 reported userspace test groups retained their previous counts (367 cases);
the sum of their reported target durations fell from 40.99 to 21.13 s compared
with the preceding complete gate. That sum excludes build and prerequisite
setup, rather than measuring the entire Make invocation.

Formatting, Clippy, userspace/compile-fail and both fast runner contract suites,
real-kernel acceptance, Rustdoc and Make lint passed. The real-kernel stage took
105.53 s (58.77 s scripts and
46.72 s retained stages); this fixture change does not target
that stage. All 100 kernel tests ran exactly once, with the same 1032 phase
counts and test identities as the preceding complete gate. Both stores passed
all 84 admitted files, 64 named cases and four additional shared scripts;
all 257 process exits, 250 owned-runtime cleanups and four cohort outcomes
passed. Evidence includes `/tmp/bpfman-fake-tmpfs-focused.log`,
`/tmp/bpfman-fake-disk-focused.log`, and `/tmp/bpfman-fake-tmpfs-gate/` with
separate raw gate stdout/stderr, the script timeline, coverage summaries and
`userspace-comparison.json`.


### Real-kernel storage and SQLite fixture measurements (11 October 2026)

Temporary supplementary Make targets and a measurement-only Cargo runner compared
owned Btrfs (`/tmp`) and tmpfs (`/dev/shm`) fixture scopes. Only the test child's
`TMPDIR` changed. Production test bodies, file-backed stores, synchronization,
bpffs preparation/mounts, fault cases, packet windows and concurrency remained
unchanged. The retained kernel suite kept eight workers and sequential backend
stages; the committed `aya-obj` optimization remained active. No persistent runner
or fixture change was made in this measurement slice.

The nine SQLite read contracts and five full-record contracts passed in all
four ordinary disk/tmpfs/tmpfs/disk runs:

| SQLite target | Disk mean seconds | Tmpfs mean seconds |
| --- | ---: | ---: |
| `read` (9 tests) | 3.035 | 0.020 |
| `records` (5 tests) | 6.450 | 0.030 |

These are libtest target durations, excluding Cargo/build time. Supplementary
serial observations passed the same 14 tests on each filesystem. The slowest
disk cases were `malformed_full_records_fail_instead_of_being_omitted` (5.848 s),
`rejects_malformed_stored_values` (2.201 s), and
`refuses_old_and_new_schemas_without_migrating` (1.295 s). The malformed
full-record case constructs eight fresh databases rather than timing one read.

Serial syscall-summary runs also passed all cases. `read` performed exactly
1015 `fsync` calls on both filesystems, taking 6.654 s on disk and 0.0032 s on
tmpfs. `records` performed exactly 1308 calls, taking 8.655 s and 0.0044 s.
These are instrumented, serial runs, not the parallel target means above.
Harness `futex` waits overlap test execution and must not be added to wall time.

To separate fixture construction from reads, a throwaway Rust probe linked the
same Cargo-built SQLite adapter dependencies and called the unchanged
`rust/tests/support/mod.rs` fixture. Three fresh databases per invocation used
the real schema, seeding and public `Store` reads. Uninstrumented disk means
were 622 ms for `database()`, 81.8 ms for `seed()`, 0.42 ms for `Store::open`,
0.18 ms for `read_records`, and 0.086 ms for `read_programs`. On tmpfs,
construction and seeding took 2.41 ms and 0.17 ms. Timestamped sync-only probes
assigned every successful sync to a measured phase: construction made 92
`fsync` calls per database, seeding made 12, and both read phases made none.
The fixture executes schema statements and seeds in autocommit mode; fixture
initialization, rather than row decoding or cached reads, dominates this cost.

A separate throwaway copy of that fixture wrapped only schema/version setup in
one transaction. The SQL and physical database files remained the same, and
the probe's seeded public reads still passed. Its uninstrumented disk
construction mean fell to 27.9 ms, with four construction syncs instead of 92.
Seeding remained unchanged at about 81 ms and 12 syncs. This is a measured
fixture experiment, not a change to the checked-in helper or the production
creation path; production creation already uses a transaction. Batching fixture
setup is therefore a useful next slice even for tests that must retain files.

The complete retained real-kernel suite passed all 98 selected tests on disk
in 46.65 s and 46.11 s. One tmpfs run passed the same 98 tests in 40.56 s.
All three passing runs retained identical test identities and all 1032 phase
counts, with no failed phase outcomes. The roughly 5.8-second difference from
the disk mean is indicative only: the tmpfs configuration was not reliable.
An initial tmpfs run failed `json_xdp_unload_lifecycle`; a subsequent run failed
`sqlite_xdp_unload_lifecycle`. An isolated serial tmpfs run failed both, while
its disk comparison passed both. Each failure was the immediate program-ID
absence assertion at `kernel/xdp_unload.rs:111`, after successful unload and
managed-file removal. The first program ID was absent when inspected later,
after fixture cleanup. This is consistent with a deferred kernel release
timing assumption, but those observations do not prove when the final reference
disappeared or whether cleanup accelerated it. The existing extension-link
lifetime helper already uses bounded observation polling. Do not broaden the
committed tmpfs runner to real-kernel tests until the program-release contract
has been investigated and made independent of disk latency.

Serial syscall probes of XDP switch/restoration and TC attached unload on both
stores passed all four tests on each filesystem: 18.10 s on disk and 16.20 s
on tmpfs. Both made 278 sync calls; their aggregate sync time fell from 1.742 s
to 0.00092 s. In the complete passing suites, overlapping phase sums also showed
lower forwarding setup and managed teardown costs while packet observation
remained similar. Phase sums are concurrent/nested work, not a wall-time
partition, and must not be presented as additional elapsed-time savings.

All 34 owned measurement scopes, including those belonging to failed test runs
and an initial measurement-wrapper path error, passed empty-directory cleanup
and were removed. Failed experiment logs remain part of the evidence. The
checked-in runner continues to scope tmpfs only to the fake-kernel suite.

#### Which SQLite tests can use `:memory:`?

Plain `:memory:` is connection-local. The public file-backed store opens its
own reader and writer connections, so changing its pathname to `:memory:` is
not a valid fixture substitution. SQL-only assertions can instead exercise
private connection-based functions from adapter unit modules. No public
in-memory store mode or wider visibility is needed for that approach.

| Existing coverage | Appropriate next form | Coverage to preserve |
| --- | --- | --- |
| `queries::tests::cached_statements_rebind_after_errors_and_keep_record_fields_distinct` | In-memory connection with the actual Go schema | Binding, statement reuse after errors, joins, constraints and affected-row counts; file creation is covered separately. |
| `records::timestamps_match_go_rfc3339nano_without_losing_precision` (currently an integration test) | Pure unit assertions on the private timestamp decoder | Exact fractional precision and timezone normalization; no database is necessary. |
| `malformed_full_records_fail_instead_of_being_omitted` | In-memory adapter unit matrix using the private full-record read function | Real SQL projection plus decoder failures and missing-map-set rejection; retain file-backed opening/read-only contracts. |
| `rejects_malformed_stored_values` | In-memory adapter unit matrix using the private summary read function | Invalid kinds, IDs and metadata plus existing error translation; retain file-backed opening contracts. |
| `reader::tests::sequential_reads_reuse_the_initial_connection_including_after_an_error` | Already uses an in-memory connection | Connection reuse and failed-transaction release without reopening the absent pathname. |

Retain files for the unchanged-database-byte assertions, creation/publication,
missing/corrupt/symlink paths, schema mutation through a second connection,
committed WAL visibility, overlapping readers that open additional connections,
CLI/runtime reopening, and runtime/device/inode-bound cleanup receipts. The
cached full-record integration test also needs independent writer/reader
connections to establish visibility of committed changes. Public link, XDP,
TC and unload publication/receipt contracts must continue using the concrete
file-backed adapter even when individual SQL invariants acquire fast unit tests.
Named shared-memory databases would change the connection and WAL conditions
of these contracts and are not a substitute for their current evidence.

Evidence is in `/tmp/bpfman-storage-followup/`: supplementary Make targets and
runner, raw separate stdout/stderr logs (including failures),
`measurements.json`, serial per-test observations, syscall summaries,
`fixture-probes.json`, timestamped phase/sync traces, and `report.json`.
The phase probe's transactional fixture copy is temporary measurement tooling;
the repository's test helper, production code and test scheduling are unchanged.


### Batched SQLite fixtures and connection-local unit matrices (11 October 2026)

The measured fixture improvement is now implemented. Shared test-only
`rust/tests/support/schema.rs` includes the unchanged Go migrations and owns the
existing schema/version setup and seed rows. Schema initialization and seeding
each run in their own transaction. File fixtures still create an actual
`db/store.db` and perform ordinary SQLite commits; the same helper also initializes
connection-local in-memory databases for adapter unit tests. Production creation,
store opening, connections, receipts and synchronization policy remain unchanged.

The cached-statement binding/reuse unit test now uses an in-memory connection
with the actual Go schema, retaining all its binding, duplicate-insert, constraint,
query, deletion and successful-close assertions. The full-record and summary
malformed-value matrices moved from file-backed integration targets into private
adapter unit modules, calling the same transaction/query/decoder functions and
checking the same public error classification. All seven malformed full-record
updates, three malformed summary updates and missing-map-set rejection remain.
Timestamp precision/timezone assertions moved into a pure decoder unit test.
The duplicate integration cases were removed; there is no public in-memory store
mode, widened production visibility, new dependency or asynchronous code.

File-backed coverage remains for public store opening, unchanged database bytes,
schema changes from another connection, reader/writer visibility, committed WAL,
missing/corrupt/symlink paths, production publication and conditional cleanup
identity. CLI and generic runtime tests continue using the concrete adapters.
The real-kernel runner and program-release assertions were not changed: the
preceding tmpfs experiment exposed a timing-sensitive immediate-absence assertion,
not an in-memory SQLite race. Its precise kernel-release cause remains unproven;
normal real-kernel contracts continue using disk-backed fixtures.

The focused `rust-test-xdp-store` target passed both adapters and shared XDP
snapshot/replacement contracts. The complete `direnv exec . env
BPFMAN_KERNEL_TIMINGS=1
BPFMAN_E2E_SCRIPT_TIMELINE=/tmp/bpfman-sqlite-fixture-gate/gate-timeline.jsonl
make rust-check lint-make` gate exited zero. Formatting, Clippy with warnings
denied, userspace/compile-fail and shell runner contracts, real-kernel acceptance,
Rustdoc with warnings denied and Make lint/undefined-variable probes passed.

All 58 reported userspace groups retain 367 cases, with the same test identities
after accounting for the three relocated module paths. The sum of reported
target durations fell from 21.13 s in the preceding checkpoint to 10.28 s; this
excludes compilation and prerequisites. The SQLite library's eight tests took
0.06 s, the eight remaining file read contracts took 0.17 s, and the three
remaining file full-record contracts took 0.20 s. Before this slice those groups
contained five/nine/five tests and took 0.11/3.01/6.36 s respectively. The
fake-kernel target retained all 60 cases and owned tmpfs cleanup, taking 2.21 s.

A three-fixture probe of the checked-in helper on Btrfs confirmed uninstrumented
means of 30.9 ms for schema construction and 27.1 ms for seeding, compared with
622 ms and 81.8 ms before this slice. Timestamped sync-only traces assign four
syncs to construction and four to seeding, instead of 92 and 12. Both read phases
still perform no syncs, and all probe scopes passed empty-directory cleanup.

The complete kernel stage passed all 100 tests exactly once in 96.46 s
(49.98 s scripts and 46.43 s retained stages), preserving the same 1032 phase
counts and test identities. Both backends passed all 84 admitted files, 64 named
cases and four additional shared scripts. All 257 script process exits, 250
owned-runtime cleanups and four cohort outcomes passed, with scheduler limits and
cohort overlap preserved. This slice targets userspace fixture overhead; the
kernel/corpus timing difference from the previous gate is not an attributed
optimization. Evidence is in `/tmp/bpfman-sqlite-fixture-gate/`, including raw
separate gate logs, the script timeline, coverage reports,
`userspace-comparison.json` and the post-change fixture phase/sync probes.

### Reassessing real-kernel tmpfs release failures (14 October 2026)

The earlier tmpfs failure is reproducible on the current code and is a race
between the test's immediate program observation and queued kernel link release.
It is not evidence that SQLite loses a commit or that application cleanup retains
the program indefinitely. This conclusion combines an unchanged baseline,
observation before fixture teardown, matching kernel sources and live tracing.

Four alternating disk/tmpfs pairs ran the exact JSON and SQLite XDP attached-unload
tests serially, using supplementary Make targets and owned fixture scopes. All
eight disk-backed tests passed; seven of eight tmpfs tests failed at the immediate
program-ID absence assertion. Managed program/map/bytecode absence had already
passed. Both stores failed, and the serial reproductions exclude concurrent test
fixtures as a necessary trigger. These are diagnostic repetitions, not a benchmark.

A temporary observation loop then required absence within five seconds while
keeping the application, completed unload report, interface and mounted runtime
alive. Five alternating pairs produced 20 release observations per filesystem,
covering both survivor choices on each store. All disk observations found the
program absent immediately. On tmpfs, six were immediately absent; fourteen
first observed a live program and found it absent on the next observation after
a one-millisecond sleep. The longest observation interval was 1.221 ms. These
intervals include querying and scheduling; they are upper observations of release,
not exact kernel destruction times. No fixture teardown or additional mutation
was needed to make absence pass. All owned scopes passed empty-directory cleanup.

The running kernel is Linux 6.18.54. The older reference checkout is v6.12, so
the mechanism was checked against matching 6.18.54 sources:

- [bpffs inode eviction](https://github.com/gregkh/linux/blob/v6.18.54/kernel/bpf/inode.c)
  releases a pinned link through `bpf_any_put` and `bpf_link_put`.
- [BPF link release](https://github.com/gregkh/linux/blob/v6.18.54/kernel/bpf/syscall.c)
  queues `bpf_link_put_deferred` when the link reference count reaches zero.
  `bpf_link_free` invokes tracing-link release and drops the link's program
  reference during deallocation. Final program release removes the program ID;
  later RCU memory freeing is a separate step.

Temporary bpftrace probes observed the exact affected program and extension-link
IDs. Three delayed cases showed the last extension link queued from the test
process, then freed by a different kernel worker with link reference count zero
and program reference count one. The same worker subsequently entered
`bpf_prog_put_deferred` with program reference count zero. The queued-link-to-final-
program-release intervals in these traced cases were approximately 0.755, 1.742
and 1.694 ms. Tracing changes scheduling, so those values are mechanism evidence,
not substitutes for the untraced observations. The tracer exited successfully and
removed its probes. This identifies asynchronous link teardown, rather than merely
inferring an unspecified RCU delay from eventual disappearance.

The observations support disk-backed persistence hiding the invalid immediate-
release assumption by adding time between extension unpinning and the final
program observation. The experiments do not apportion every filesystem delay
or guarantee that disk-backed tests cannot also race.

The XDP attached-unload test now retains immediate managed-file absence checks
and requires exact kernel-ID absence within a bounded five-second deadline.
Unexpected observation errors still fail. The application, report, interface
and runtime remain alive throughout this check. One survivor choice additionally
retains a real program descriptor before unload: managed teardown must succeed,
but a 20 ms bounded observation must still find the program alive. After closing
that descriptor, the same absence check must pass. This control ensures waiting
cannot silently accept a genuine retained reference. Production unload,
persistence, synchronization and packet assertions are unchanged by that test
correction. The production tracepoint fix and runner follow-up are described below.

Raw baseline, untraced observation, corrected-test and kernel-trace evidence is
in `/tmp/bpfman-tmpfs-reassessment/`, including `baseline.json`,
`release-summary.json`, `corrected.json`, `trace.log`, separate stdout/stderr
logs, matching kernel source files and the temporary supplementary Make/runner
tools.

Five further alternating pairs passed all 20 corrected XDP unload tests across
both stores and filesystems, including the held-descriptor control. The broader
eight-worker tmpfs contract run then exposed a separate tracepoint reattachment
race: JSON's `tracepoint_attachment_lifecycle` failed at `commit wins` with
`bpf_link_create` returning `EEXIST`. All 46 other independent JSON tests passed,
including the corrected XDP unload test. The runner correctly stopped before the
SQLite stages, and its owned scope passed cleanup; this is a failed experiment,
not a successful complete tmpfs gate.

Ten alternating serial tracepoint pairs reproduced four failures in ten JSON
tmpfs tests, with all ten SQLite tmpfs and all twenty disk tests passing. These
failures were all the same reattachment error. An additional eight traced pairs
reproduced four JSON tmpfs failures, again with SQLite and disk passing. The
kernel trace identifies the affected old link and program: old-link release was
queued, insertion of that same program into the tracepoint array returned
`-EEXIST`, and only afterward did a kernel worker run `bpf_link_free` and
`bpf_perf_link_release` for the old link. The kretprobe prints the 32-bit error
as `4294967279`, which is signed `-17`; it must not be read as success.

[The matching program-array code](https://github.com/gregkh/linux/blob/v6.18.54/kernel/bpf/core.c)
rejects insertion of a program already present. This is a real detach/reattach
ordering gap, distinct from XDP's eventual object-reclamation assertion.
Rust's tracepoint `remove_link` currently delegates to filesystem pin removal
without retaining a live link descriptor across unpinning. The Go
`platform/ebpf/pin.go` implementation already opens a link FD, removes its pin
while retaining that FD, then closes it. With no additional holders, that final
FD close invokes `bpf_link_put_direct` and finishes hook release synchronously.
Perf-event links have no `bpf_link_ops.detach` callback on this kernel, so adding
`BPF_LINK_DETACH` alone would not address them. Any Rust fix must preserve
descriptor confinement, exact identity checks, receipt retention on failure and
the existing policy for other descriptor holders. Do not add sleeps or automatic
attach retries to make this contract pass.

The first broader tmpfs run established this separate implementation gap.
Additional evidence
includes `tmpfs-contracts.*.log`, `tracepoint.json`, `tracepoint-traced.json` and
`tracepoint-trace.log`, with successful tracer exits and owned-scope cleanup.

The production tracepoint removal path now retains a live link descriptor through
a narrow filesystem/kernel bridge. Adoption uses an opened, confined pin and
validates the exact kernel ID and perf-event type before effects. All temporary
O_PATH descriptors close before the retained live FD, including the descriptor
used by the removal boundary: an O_PATH handle can keep the unlinked bpffs inode
and its pin reference alive. Unpin failures retain the original ownership receipt.
With no additional link holders, final FD close invokes direct kernel link release,
matching Go's remove-then-close ordering. This fixes detach/reattach without sleeps
or automatic attach retries. Other holders can still retain kernel objects; this
does not introduce a synchronous kernel detach API for perf-event links.

Ten alternating pairs with this fix passed all forty tracepoint tests on both
stores and filesystems (`tracepoint-fixed.json`). The real-kernel runner now
prefers an owned tmpfs fixture scope as well. Fake and real suites share
`test-fixtures.sh`, preserving actual stores, files, locks and synchronization
calls. It requires an empty owned scope after child termination, fails on residue,
forwards signals and falls back to the normal temporary filesystem if tmpfs is
unavailable. `BPFMAN_FAKE_KERNEL_TMPFS=0` and `BPFMAN_KERNEL_TMPFS=0` retain explicit
disk-backed comparison lanes. Other test targets keep their incoming `TMPDIR`.
Kernel privilege, mount namespace, backend ordering and concurrency limits are
unchanged. Fast shell contracts exercise both scope selections and cleanup.

The next tmpfs run exposed the identical immediate extension-program release
assumption in TC attached unload. Its owned pins and managed files were already
gone, while the EXT program was still observable. TC now uses the same bounded
exact-ID observation helper as XDP, before dropping the report or fixtures;
immediate artifact and filter/clsact assertions remain. The complete normal
`rust-test-kernel-load` target then passed all 98 retained contracts on tmpfs in
38.66 s, with both backend stages completing and successful empty-scope cleanup.
The timing is a local sample, not an attributed optimization or full-gate time.
The script runner also forwards `TMPDIR` through sudo, so its owned case/cohort
fixtures inherit the kernel suite's selected storage scope.

The final normal `direnv exec . env BPFMAN_KERNEL_TIMINGS=1
BPFMAN_E2E_SCRIPT_TIMELINE=/tmp/bpfman-tmpfs-reassessment/final-gate-timeline.jsonl
make rust-check lint-make` exited zero. Formatting, warnings-denied Clippy and
Rustdoc, userspace/compile-fail and runner contracts, real-kernel acceptance and
Make lint/undefined-variable checks passed. ShellCheck passed for the fixture and
Cargo runners. Both fake and real suites reported tmpfs selection and successful
empty-scope cleanup.

All 100 kernel tests ran exactly once in 90.71 s. Both stores passed all 84
admitted files, 64 named cases and four additional shared scripts: all 257 script
process exits, 250 owned-runtime cleanup markers and four cohort outcomes passed.
The 32/four script limits and scope overlap remain intact. The complete per-test
phase matrix is identical to the preceding gate: 1032 completed records, including
832 forwarding, 160 broadcast and 40 worker phases. This confirms retained
coverage, not a controlled speed comparison.

A final trace of one disk/tmpfs pair passed all four tracepoint tests. All twenty
observed links had two references at unpin and were subsequently freed in the
same calling process, confirming the intended direct-close ordering rather than
merely observing that reattachment stopped failing. The tracer exited zero and
removed its probes. Final evidence includes `final-report.json`, separate final
gate logs, the final script timeline, `tracepoint-final-trace.log` and its summary.

### Deterministic owned-link teardown and kernel reclamation (14 October 2026)

The bounded post-unload checks above were an intermediate checkpoint. Rust now
uses retained descriptor ordering for managed XDP and TC freplace links as well
as standalone perf-event links. The filesystem adapter adopts the link through
its verified pin, validates its exact ID and kind, removes the owned pin, closes
all pin O_PATH descriptors, then closes the retained live descriptor. A private
removal helper owns that ordering; runtime and pure lifecycle policy remain
unchanged. TC retains each extension's ID with its individual removal receipt,
so partial retirement and retries cannot shift an ID onto another remaining slot.
Independent removals still get one attempt each and dependent native/evidence/
directory cleanup remains blocked by any failure.

Aya's freplace links have tracing attach type zero: the EXT program type selects
replacement. An initial test run rejected these links because the new removal
check used a wrong nonzero attach type. That exploratory run is retained in the
evidence. The check was corrected against Aya 0.14's actual extension attachment
implementation before the successful complete retained-contract run.

XDP and TC attached-unload tests now query program-ID absence immediately after
successful teardown, while reports, applications, interfaces and mounted runtimes
remain alive. The retained-program control makes one direct presence observation,
closes its FD, then makes one direct absence observation. XDP last-detach likewise
requires immediate extension-link ID absence. Native egress programs which never
acquired a map-held reference also use immediate program observations. The added
`program_absent_within` polling helper and its 20 ms held-reference wait are gone.
The complete retained kernel suite passed all 98 tests on tmpfs in 39.68 s before
the final native-egress assertion follow-up; this is local test time, not a benchmark.

A fresh trace of the immediate XDP unload tests observed 44 managed freplace links:
each had two references at pin release and was freed in the same calling process.
Both stores passed, and the trace and fixture scopes exited/cleaned successfully.
This confirms the release mechanism rather than relying on a delay before querying.

This is a deterministic ownership boundary, not a general kernel reclamation
barrier. Extra descriptors or pins can retain a link or program. Program-ID absence
does not prove all program memory and referenced maps have been freed. Linux's
program destruction releases used maps through deferred work after RCU; DEVMAP
entry removal and map destruction can also defer their egress-program references.
The existing map/native-egress lifetime contracts retain bounded observation of
that genuinely asynchronous kernel work. They remain separate from checking that
Rust finished its owned teardown; no fixed sleep replaces a completion guarantee.
An event-driven reclamation test would require a suitable kernel notification or
explicit synchronization boundary, not merely another descriptor held by Rust.

Evidence is in `/tmp/bpfman-deterministic-release/`: initial failed and corrected
contract logs, the direct-release trace and `direct-extension-release.json`, and
the full gate's separate stdout/stderr and script timeline.

The final `direnv exec . env BPFMAN_KERNEL_TIMINGS=1
BPFMAN_E2E_SCRIPT_TIMELINE=/tmp/bpfman-deterministic-release/gate-timeline.jsonl
make rust-check lint-make` exited zero on tmpfs. All 100 kernel tests passed
exactly once, including the immediate native-egress assertions, along with
formatting, warnings-denied Clippy/Rustdoc, userspace/compile-fail and runner
contracts, and Make lint/undefined-variable checks. Both stores passed all 84
admitted files, 64 named cases and four additional shared scripts. All 257 script
process exits, 250 owned-runtime cleanup outcomes and four cohort outcomes passed.
The complete retained per-test phase matrix is unchanged at 1032 records. Kernel
stage time was 88.10 s; this local sample is not a benchmark or full Make duration.

### TC ingress parity audit and independent egress (14 October 2026)

Three previously unlabelled scripts passed unchanged against Rust on both JSON
and SQLite with owned tmpfs fixtures and successful cleanup:
`TestDispatcher_SlotReusedAfterDetachTC`, `TestTC_DefaultProceedOnRebuild` and
`TestTC_DispatcherChainProceedOn`. Their assertions needed no implementation fixes;
they now carry `rust=ok` parity labels.

TC direction is now a refined `TcDirection` inside `TcKey`. The same complete
revision/consuming recovery interpreter handles either hook. Direction travels
through preparation, staged ownership, exact legacy netlink filters, retained
switch/restoration receipts, store selection and attached unload grouping. Separate
`fs/tc-ingress` and `fs/tc-egress` collections prevent pin collisions. Ingress's
existing ownership evidence names are preserved; egress uses
`tc/egress_dispatcher_<nsid>_<ifindex>_<revision>`. Observation and removal remain
confined. No Aya, dependency, TC CONFIG ABI or Go SQLite schema changes are needed.

A first attachment on the other hook validates the existing managed dispatcher
and copies its established clsact ownership under the writer lock. Each subsequent
revision retains that evidence. Either hook can reclaim the shared owned qdisc
once both filter blocks are empty. Borrowed qdiscs remain borrowed; foreign filters
remain untouched and retain clsact. This avoids losing ownership when the original
creating hook drains before the other hook. Netlink observation/mutation remains
subject to concurrent privileged writers outside bpfman's lock.

The CLI accepts `link attach tc ... ingress|egress` and reports the stored direction.
`dispatcher get tc-egress` and directional list filters now select the matching
complete snapshot. Both unchanged requested egress gates,
`TestTC_EgressTrafficCounting` and `TestTC_IngressEgressIndependence`, passed with
both stores on tmpfs and now carry parity labels.

New JSON stores use format 9. Ingress rows omit the default direction to preserve
older wire representations; egress rows explicitly record it. Formats 7 and 8
retain their operations and reject egress without changing state. Snapshot
validation rejects egress hidden inside an older format. Tests retain the format-7
singleton/replacement boundary and add older-format egress refusal, unchanged bytes
and invalid persisted-direction evidence. The future-version fixture now uses 10.
There are no implicit upgrades or conversions.

Existing shared real-store contracts and stateful fake replacement/unload fault
and cancellation matrices now exercise both hooks. Failed cleanup on one direction
still gives the independent other direction on the same interface its one pass.
Six new real-kernel tests run the existing exact-filter, publication compensation,
restoration, partial retirement and reopened unload contracts for egress as well as
ingress. The immediate post-unload program-ID checks and retained-link ordering
remain intact. `make rust-test-tc` runs both store contracts and all twelve kernel
TC tests; ingress/egress named aliases select that same complete subset.

The marked-frame probe sends on `source0` and receives on `in0`, so the egress
contracts attach on `source0`. The first exploratory run showed ENOBUFS from an
intentional TC_ACT_SHOT at the sender. Linux 6.18.54's
[packet_snd](https://github.com/gregkh/linux/blob/v6.18.54/net/packet/af_packet.c)
translates the transmit drop status through `net_xmit_errno`. An explicit
`packets-egress-drop` mode now requires ENOBUFS for every one of the three sends;
packet absence, exact member counters, capture windows and ordinary modes retain
their existing assertions. The corrected focused target passed all twelve TC
kernel tests and both store contracts, with empty-scope tmpfs cleanup.

`TestTC_BidirectionalClsactOwnership` adds twelve Rust-only cases covering both
attach orders, both drained hooks and owned/borrowed/foreign-filter qdiscs. It
requires unchanged survivor snapshots, correct directional dispatcher listing,
reopened CLI unload, retained foreign filters and immediate clsact postconditions.
Both stores passed before adding its `rust=ok` label. Foreign-filter checks count
actual option-bearing matchall entries, excluding tc's JSON summary entries.
No script runner changes were needed.

Evidence is in `/tmp/bpfman-tc-directions/`: ingress and egress per-store logs,
initial and corrected kernel contract logs, per-store ownership case logs and
userspace/lint logs. Full-gate results follow below.

The final `direnv exec . make rust-check lint-make` completed every Rust gate:
formatting, warnings-denied Clippy/Rustdoc, userspace and compile-fail contracts,
all 60 shared fake-kernel tests (with expanded TC direction matrices), and all 106
real-kernel tests exactly once. Both fake and real owned tmpfs scopes cleaned
successfully. The kernel stage completed in 95.03 s; this is a local sample, not
a controlled performance comparison.

Both stores passed all 90 admitted script files (57 shared Go/Rust parity files
and 33 Rust-only files), including 76 named cases and the four additional
shared-runtime scripts per store. Normal inventory, artifact and unmount checks
remain required. This run did not enable phase/timeline export; it makes no new
phase-count or scheduler-occupancy comparison.

The subsequent Make lint in that composite invocation initially failed because
checkmake parsed a multi-target alias declaration as one target name. Splitting
the aliases into separate declarations left their dependencies unchanged;
`direnv exec . make lint-make` then exited zero, including the undefined-variable
probes. Final logs are `gate.stdout.log`, `gate.stderr.log` and
`make-lint-final.log`; `final-report.json` records the unique kernel-test count
and admitted manifest counts. `git diff --check` is clean.

### TC parity audit and missing-namespace cleanup (14 October 2026)

Eleven existing scripts passed unchanged against Rust with both JSON and SQLite
on owned tmpfs fixtures, including successful runner inventory/artifact checks and
cleanup:

- `TestDispatcher_AttachExceedsMaxProgramsTC`
- `TestDispatcher_LifecycleAfterLastDetachTC`
- `TestDispatcher_MultipleInterfacesIndependentTC`
- `TestTC_NetnsVethPairLinkRoundTrip`
- `TestTC_NetnsDispatcherRebuild`
- `TestTC_MultiPriorityChainWithOKProceedOn`
- `TestTC_MultiPriorityChainDefaultProceedOn`
- `TestTC_ProceedOnUnspecEncoding`
- `TestTC_RejectsAttachOverForeignIngressQdisc`
- `TestTC_DeletedNetnsDetachRemovesDispatcher`
- `TestTC_NetnsVethPairDeletedNetnsDetachRemovesDispatcher`

The capacity script exposed a diagnostic mismatch: Rust rejected the eleventh
member before staging, but combined full membership with exhausted revision space
in one message. TC now translates the pure planner's distinct errors, including
`no free dispatcher slots` for capacity. Neither its assertion nor the planner's
admission ordering changed.

The two deleted-namespace gates required a separate consuming kernel observation.
`TcRemoval` distinguishes a validated live stage/filter from an opaque `TcOrphan`.
Only ENOENT from opening an explicit namespace selector admits Rust orphan cleanup.
Interface absence, permission/inspection errors and changed namespace/interface
identity remain failures. Attachment/replacement still requires live namespace
evidence. Orphan admission validates the complete confined revision, each present
native/EXT pin and durable clsact ownership before effects. The adapter rechecks
selector absence before removing pins through the same held-descriptor teardown
and partial-progress removal as ordinary TC retirement. A reappeared selector or
foreign runtime returns the unconsumed receipt.

Pin cleanup precedes conditional store deletion. JSON and SQLite can now delete
an unchanged complete dispatcher receipt atomically, including every member;
stale and foreign receipts remain invalid. Neither the Go schema nor JSON formats
change. Other programs' member records in that orphan scope disappear, while the
programs themselves remain loaded. Other hooks and namespaces remain untouched by
detach. Attached unload consumes repeated target-program members of a successfully
removed scope once; failed cleanup blocks that scope's later members while other
scopes still get a pass. Record-only retry does not repeat successful pin removal.

An absent name does not prove kernel namespace destruction. Other holders or
another name may keep the original namespace, native filter and qdisc alive.
Rust orphan cleanup removes validated managed pins and intent without inventing
filter/qdisc authority. Its real-kernel contract keeps the original namespace
alive under another name and requires managed program-ID absence immediately
after unload. No post-unload sleep or polling was added. Fake and real contracts
cover repeated members, multiple programs, both hooks, pin/store failures,
reappeared selectors, changed namespace identity, wrong runtime, malformed
ownership before effects, detach isolation and reopened recovery. Shared store
contracts cover complete deletion and stale/foreign receipt rejection.

The new shared `TestTC_DeletedNetnsLifecycle` adds four cases combining both hooks,
repeated attachments, another program's orphan membership and an independent live
namespace. That live attachment uses a separate veth pair: deleting either
endpoint of the orphan pair also destroys its peer. Go initially passed both
detach cases but failed both attached-unload cases on both stores: its first
member removed the complete dispatcher snapshot, then the next member attempted
to rebuild that missing snapshot (`record not found`). Rust passed all four.

Review of the original Rust implementation in `bpfman/src/lib.rs` found historical
precedent for accepting an already-removed dispatcher. That is evidence of intent,
not a correctness specification: the old code uses `Path::exists`, deletes its
dispatcher database tree before filesystem cleanup, ignores namespace-entry
failures and leaves other members' records until individually removed. Its
`test_netns_delete` does not cover repeated attachments; the legacy binary was not
executed during this review.

The Go fix is deliberately limited to unload bookkeeping. The existing rebuild
and removal operations now return a private typed result indicating whether they
rebuilt or removed the dispatcher. Unload records successful removals within its
own writer-locked operation and skips later admitted members only for those keys.
A missing snapshot at the first lookup and a failed removal still fail; arbitrary
`ErrRecordNotFound` results are not suppressed. Its real-SQLite/fake-kernel tests
verify that both failures retain the program and unchanged member records, and
that a repaired retry consumes the removed scope once.

Go's namespace checks, kernel adapter, cleanup ordering, warning/GC policy and
existing fake-kernel behavior remain unchanged. The broader proposed Go namespace
validation and strict orphan cleanup changes were removed after review. Rust
retains its stricter validation and explicit consuming recovery. This slice does
not claim identical failure-reporting or physical reclamation across implementations.

All four new script cases pass with the reduced Go change and with Rust on both
stores, using identical assertions and successful normal tmpfs cleanup. Only the
new shared file gains `rust=ok`; it has no Rust-only label. All 172 pre-existing
scripts, including their labels, remain byte-for-byte unchanged. The eleven older
scripts above remain outside the unchanged manifest and their passes are recorded
separately. The admitted set now has 91 files per store: 58 shared Go/Rust and 33
existing Rust-only files; 26 case files expand to 80 named cases.

Evidence is in `/tmp/bpfman-tc-parity-orphans/`. `final-{json,sqlite}.log` records
the eleven unchanged Rust acceptance passes. `shared-go-{json,sqlite}.log` records
the original Go failure. The final reduced-patch matrix is
`reduced-{go,rust}-{json,sqlite}.log`. `go-reduced.stdout.log` and
`go-reduced.stderr.log` retain the passing complete Go unit suite, vet and build:
`direnv exec . make test bpfman-vet bpfman-compile` with
`EXTRA_GOFLAGS=-ldflags=-linkmode=external`. The override is required for Go's cgo
test binaries in the Nix dynamic shell; the default-link attempt failed at the
linker. Earlier exploratory logs are retained separately, and do not describe the
final reduced Go patch.

The latest full `direnv exec . make rust-check lint-make` exited zero, with all
108 unique real-kernel tests, 64 fake-kernel tests, warnings-denied Clippy/Rustdoc,
userspace/compile-fail checks and successful owned tmpfs cleanup. Both stores
passed all 91 admitted files and the four additional shared-runtime scripts.
`shared-gate.stdout.log` and `shared-gate.stderr.log` retain that run. Its kernel
stage took 106.41 seconds while Go validation was also running, not a controlled
performance comparison. Rust code and script assertions are unchanged by the
subsequent Go reduction; the final targeted matrix verifies the reduced Go binary.

Broader Go acceptance found a separate existing attach-rollback issue:
`TestTC_RejectsAttachOverForeignIngressQdisc` passes its refusal assertions but
leaves empty ingress/egress revision directories. It reproduces on JSON with an
unmodified Go build constructed through a source overlay. See
`baseline-go/overlay.json`, `baseline-go/foreign-qdisc-json.log` and
`contract-go-json.log`. Rust passes this unchanged script. That separate Go issue
is recorded and deferred; it is not fixed or labelled as passing here.

TCX, outer-filter status, general orphan reconciliation and cross-implementation
TC teardown remain outside this slice. Missing a live interface in an otherwise
accessible namespace is not treated as missing-namespace cleanup in Rust.

### Native TCX lifecycle and ordering (14 October 2026)

TCX now loads classifier selections as native SCHED_CLS rather than EXT programs.
It attaches through Aya's explicit `TcAttachOptions::TcxOrder`, without a legacy
TC dispatcher or clsact qdisc. Both stores support program and link observations,
ingress/egress, explicit namespaces, metadata, duplicate refusal, detach and
attached-program unload.

Go's `computeTCXAttachOrder` inserts before the first greater priority, otherwise
after the last existing member. Its detail queries derive position by priority
and managed ID. Original Rust's `sort_tcx_links` and
`add_and_set_tcx_link_positions` likewise use priority and previous position, with
new ties appended. The new pure planner follows ascending priority and attachment
order, including priority zero. Native packet-chain acceptance establishes actual
continuation and stopping independently of the reported managed rank. Historical
implementations remain evidence, not the correctness specification.

Insertion inspects each recorded native link on the selected hook. Confirmed
missing links and detached links do not become anchors; failed inspection or
changed program/hook identity remains an error. Pending intent requires explicit
cleanup. Duplicate program/hook requests identify the surviving managed link and
fail before touching its pin. The adapter validates and retains the anchor program
FD through attachment. The adapter's checked conversion to Aya 0.14's `ProgramId` stays inside the
existing narrow syscall module, after validating the live classifier ID and type.
Aya itself, dependencies and the legacy Rust workspace are unchanged.

TCX uses the same production pending-intent, cancellation, finalisation and
consuming compensation interpreter as tracepoint attachment. Its canonical pins
are `fs/tcx-{direction}/link_{nsid}_{ifindex}_{program}`. Filesystem adoption
validates confined traversal, pin identity, kernel link ID, program and native hook.
Removal retains the actual link FD, explicitly detaches it, removes the owned pin,
then closes the retained FD after the pin descriptors. A genuine external link
holder may preserve the object but cannot preserve execution after successful
detach: the real contract reattaches the same program before closing that holder.
Immediate managed program-ID absence is required after unload without external
holders. The held-program control requires presence until its FD closes, followed
by immediate absence. No post-unload sleeps or polling were added.

Native links provide teardown authority independently of a namespace selector.
A prepared attachment refuses a changed namespace selector before acquiring a
link. Once attached, exact adopted link descriptors allow cleanup when the stored
selector disappears or points elsewhere, with the original namespace still alive.
This differs from legacy TC's namespace-dependent filter removal: TCX needs no
invented netlink authority in an unreachable namespace. Both hooks and independent
namespaces are exercised in the same attached unload.

The native multi-link recovery contract exposed excessive dependency in the Rust
standalone unload planner: failure deleting one link record blocked unrelated
links. It now attempts each independent link once. Failed pin removal blocks only
that link's record; any unresolved link still blocks program teardown. Tracepoint
fault and pending-intent contracts now require this stronger independent progress,
retain exact receipt identities and attempt history, and prove completed pin
removal never repeats. Failed store deletion leaves record-only retry ownership;
reopening the application does not re-adopt completed pins. Go is unchanged.

SQLite retains Go schema 2 and the existing native TCX detail table. New JSON
stores use format 10; formats 1–9 retain their previous operations and refuse TCX
without implicit upgrade. Existing tracepoint target strings retain their encoded
shape; native targets use a typed object. Managed position is derived from one
consistent store snapshot, not stored as mutable teardown authority and not
presented as a live inventory of foreign kernel programs. Shared real-store
contracts cover native pending/finalised intent, duplicate refusal, foreign/stale
receipts, derived positions and preservation of loaded programs after detach.
JSON-specific contracts prove old-format refusal without changing the snapshot.

Eight existing acceptance files run unchanged against Rust on both stores:

- `TestTCX_LoadAndGet`
- `TestTCX_LinkRoundTrip`
- `TestTCX_DuplicateAttachRejected`
- `TestTCX_PriorityOrdering`
- `TestTCX_ZeroPriorityDefaultOrdering`
- `TestTCX_NetnsVethPairLinkRoundTrip`
- `TestMultiProgTCX_AllProceed_DefaultProceedOn`
- `TestMultiProgTCX_ChainStopsAtOK_DefaultProceedOn`

They remain outside the immutable label manifest. Two explicit backend-wide TCX
batches keep them in the normal full gate, alongside the existing 91 admitted
files and shared-runtime cohort. `make rust-test-tcx` selects these batches and
native kernel recovery contracts. Four additional stateful-fake tests run the
same public runtime with real SQLite and JSON stores, covering ordering, scope
isolation, failed acquisitions, publication/cleanup faults, cancellation and
reopened recovery. No existing `.bpfman` assertions or labels changed, and no new
script was introduced.

General stale-pin reconciliation and reconstructing lost in-memory cleanup reports
remain future recovery work. Managed priority does not reconcile arbitrary foreign
chain edits, and attachment does not provide an expected-revision CAS against
external privileged writers outside bpfman's lock. Legacy TC outer-filter status,
shared maps, additional program families and OCI sources remain separate work.

Parallel lifetime investigation found another source of references: the older
tracepoint attached-unload contract enumerated every live kernel program while
polling for its own release. Aya's iterator opens a program FD for each ID, so
that test could briefly hold another fixture's program. Its verification now
queries only its owned program ID and requires immediate absence. This removes
both the global observer and its post-unload polling; the separately classified
XDP global-inventory contract remains serial. The complete parallel contract stage
then passed all 108 non-corpus cases on both stores with owned tmpfs cleanup
(`parallel-contracts.log`, 43.29 seconds locally, not a benchmark).

The eight unchanged TCX scripts also passed against the existing Go binary on
both stores, including successful isolated runtime checks and owned tmpfs cleanup;
see `go-json.log` and `go-sqlite.log` in `/tmp/bpfman-tcx/`.

A later parallel run still caught a retained native link after its explicit
external-holder close. Removing the global enumerator was insufficient to establish
absence of other holders. A deterministic fork/exec control on Linux 6.18.54
confirmed that a child paused before exec retains a CLOEXEC BPF descriptor after
the parent closes it, and that the ID disappears immediately after the child
executes and exits. `fd-control.c`, `fd-control.mk` and `fd-control.log` retain
that standalone experiment; it uses a two-instruction native classifier and pipe
handshakes, without sleeps. The Rust syscall trace independently shows subprocess
`clone3` with `CLONE_VM|CLONE_VFORK` and without `CLONE_FILES`, copying the descriptor
table before exec. This supplies a concrete mechanism for temporary external
references in concurrently spawning fixtures; the trace did not reproduce the
particular failing native-link close. The instrumented diagnostic run passed TCX
but later hit a separate global XDP enumeration ENOENT, so it is not claimed as a
passing full gate (`fd-inheritance.trace`, `trace-contracts.log`).

The two native TCX lifetime contracts therefore run in each backend's existing
serial global stage, separately from concurrently spawning fixtures. Every test
remains selected, all immediate link/program absence assertions remain, and the
ordinary backend contracts retain eight workers. This establishes the no-external-
holder premise of the lifetime assertions without sleeping or changing production
teardown. The native contract explicitly verifies retained link and program holders;
production cannot revoke descriptors inherited by unrelated children.

Final validation: `direnv exec . make rust-check lint-make` exited zero. All
112 discovered kernel cases were selected and passed, as did 68 stateful-fake
cases, userspace/store/CLI and compile-fail contracts, warnings-denied Clippy and
Rustdoc, formatting, and Makefile lint. Both stores passed the 91-file admitted
corpus, four shared-runtime scripts and the eight separately selected TCX files.
All 173 existing `.bpfman` files, including their labels, were verified byte-for-byte
against HEAD. Owned fake and real tmpfs scopes passed normal cleanup. The kernel
stage took 99.84 seconds locally, with eight ordinary contract workers and the
existing development/test `aya-obj` opt-level-two override; this is not a controlled
benchmark. `/tmp/bpfman-tcx/gate.stdout.log`, `gate.stderr.log` and
`final-report.json` retain the final evidence. No Go source, dependency, lockfile
or legacy Rust source changed.

### Native kprobe and kretprobe lifecycle (15 October 2026)

Kernel entry/return probes now extend the standalone lifecycle on both stores.
Local ELF loading accepts kprobe and kretprobe sections as native KPROBE programs.
The stored `ProgramSpec` determines entry versus return attachment when adopting
an already-loaded program; the ELF section does not silently override that intent.
This matches the existing corpus, which loads the same ELF entry in both roles.
Probe attachment uses Aya's public KProbe API without dependency changes.

A validated pure kernel-function type rejects malformed targets. The CLI rejects
negative or unrepresentable offsets before opening state. The kernel decides
symbol/offset validity; the unchanged 1 MiB out-of-symbol rejection test verifies
that failure consumes pending intent and leaves no link or pin. Canonical program
and perf-event link pins use the existing descriptor-confined filesystem adapter.
Native program adoption checks exact identity and type; prepared handles also
refuse changing entry/return selection after admission.

The runtime reuses the production standalone pending-intent, cancellation,
finalisation and compensation interpreter. Shared pin/record operations delegate
to the existing adapter. Attached unload validates every pin before effects,
continues independent links after record failures and blocks program deletion
until every dependency succeeds. Failed cleanup retains consuming receipts and
history for an explicit retry, including after reopening the application. Successful
pin removal never repeats during record-only retries.

SQLite retains Go schema 2 and its existing `link_kprobe_details` table. New JSON
stores use format 11 with typed probe targets; formats 1–10 refuse probe operations
without publication or implicit upgrade. Shared real-store tests cover missing or
mismatched programs, offset range, pending intent, stale/foreign evidence,
finalisation, reopened reads and conditional deletion. JSON-specific tests retain
unchanged older bytes and reject inconsistent or malformed persisted probe intent.

Seven existing scripts are explicitly selected unchanged on each store:

- `TestKprobe_LoadAndGet`
- `TestKretprobe_LoadAndGet`
- `TestKprobe_LinkRoundTrip`
- `TestKretprobe_LinkRoundTrip`
- `TestMultiProgKprobe_LoadAttachDetachUnload`
- `TestMultiProgKretprobe_LoadAttachDetachUnload`
- `TestKprobe_OffsetBeyondSymbolRejected`

`make rust-test-kprobe` runs these batches and native recovery contracts. The normal
full gate also selects them; existing labels remain unchanged. Four new
stateful-fake cases run both roles through the production interpreter with real
stores, covering acquisition/publication/cleanup faults, cancellation and reopened
record-only unload. Native contracts cover swapped-pin refusal before any effects,
failed finalisation, cancellation after pending intent, independent link removal,
reopened retries and immediate owned-object release. A retained program-descriptor
control observes presence until close, then requires immediate absence. These
lifetime contracts use the existing serial global stages, without sleeps or polling.

Uprobes and their mount-namespace helper, shared maps, general reconciliation,
other program families and OCI sources remain subsequent work.


Final validation: `direnv exec . make rust-check lint-make` exited zero, including
formatting, warnings-denied Clippy/Rustdoc, userspace/store/CLI and compile-fail
contracts, 72 stateful-fake cases and all 116 discovered kernel cases. Owned fake
and real tmpfs scopes passed normal cleanup. The existing 91-file admitted corpus,
four shared-runtime scripts, eight separately selected TCX files and seven probe
files passed per store. The seven probe files also passed unchanged against the
existing Go binary with both JSON and SQLite, including isolated runtime residue
checks. All existing `.bpfman` contents and labels remain unchanged.

Evidence: `/tmp/bpfman-kprobe-gate.log` records the successful full gate;
`/tmp/bpfman-kprobe-go-json.log` and `/tmp/bpfman-kprobe-go-sqlite.log` record the
Go comparison. The kernel stage took 103.60 seconds locally on Linux 6.18.54 with
eight ordinary contract workers and the existing development/test `aya-obj`
opt-level-two override; this is not a controlled benchmark. No Go source,
dependency, lockfile or legacy Rust source changed.


### Map sharing and PinByName coordination (15 October 2026)

Local loads now support explicit map-set joins and ordinary PinByName sharing on
both stores. An owner ID must name a map set; a dependent program does not create
one. The original owner program can unload before its dependents, and later loads
can join the surviving map set. Ordinary PIN_NONE loads remain independent.
All public ELF maps are pinned so different selections can join by exact names.
Published provenance retains the entire set's map IDs, including in dependents,
so teardown can validate pins after the original program and bytecode are gone.
Older artifacts without that inventory keep conservative reference validation.

Name-derived pins live under the confined `fs/shared` collection, independently
of per-map-set aliases. Reuse checks type, dimensions, capacity, flags and
map-extra before loading. Shared-map creation preserves BTF through Aya's public
map-create API and a narrow BTF-load operation in the existing private syscall
boundary. All managed filesystem mutation remains in `bpfman-fs`. Aya and
library versions are unchanged; the Aya adapter now uses the existing workspace
serde_json dependency for provenance decoding. Shared map-of-maps definitions are
explicitly refused rather than inferred from incomplete compatibility evidence.

One writer scope covers admission, creation/reuse, load, reference publication and
teardown. New pins have consuming compensation receipts; reused pins do not.
Cancellation is checked between shared-name acquisitions. Failed cleanup retains
every unresolved receipt and attempt. If a later committed user adopts the exact
same pin or map set before retry, revalidated cleanup transfers authority to that
user and preserves the resource. Independent cleanup continues in the same pass.

SQLite retains Go schema 2, using its existing map-set membership and shared-pin
reference tables. New JSON stores use format 12; formats 1–11 refuse sharing
without changing or implicitly upgrading existing state. Generic store contracts
cover atomic reference publication, invalid owners, owner-first deletion,
first-class map-set survival, reopened reads, foreign receipts and last-user
cleanup. Backend-specific JSON contracts cover unchanged older snapshots.

Three existing acceptance files run unchanged and explicitly selected on each
store: `TestKprobe_MapOwnerIDSharedCounter`,
`TestProgramLoad_MapOwnerIDMustNameMapSet`, and `TestTC_PinByNameMapSharing`.
`make rust-test-map-sharing` also runs native identity and recovery contracts.
The normal full gate retains all these cases. Stateful-fake contracts exercise
forward/cleanup failures, per-effect cancellation, owner-first attached unload,
reopening, new users during retry and transfer of unchanged cleanup authority.
Native contracts prove shared map identity and BTF, independent control maps,
verifier-failure cleanup, incompatible definitions, swapped-pin refusal before
effects, new users during record-only retry, different-selection joins and
attached owner-first unload. External map-descriptor lifetime remains explicit.


Final validation: `direnv exec . make rust-fmt-fix rust-check lint-make` exited
zero, including warnings-denied Clippy/Rustdoc, all userspace, store, CLI and
compile-fail contracts, 76 stateful-fake cases and all 120 discovered kernel
cases. The existing admitted corpus and separately selected TCX/probe files
remain passing on both stores; the three additional sharing files pass unchanged
on Rust and the Go reference binary with both JSON and SQLite. Owned tmpfs
fixture scopes passed normal cleanup. Existing script contents and labels are
unchanged. Internal-looking PinByName declarations are rejected before runtime
creation in both userspace CLI and native admission contracts.

Evidence: `/tmp/bpfman-maps-gate.log` records the complete passing gate;
`/tmp/bpfman-maps-go-json.log` and `/tmp/bpfman-maps-go-sqlite.log` record the Go
comparison. The kernel stage took 108.03 seconds locally on Linux 6.18.54, with
eight ordinary contract workers and the existing development/test `aya-obj`
opt-level-two override. This is not a controlled benchmark. No Go source,
existing script, root dependency or legacy Rust source changed. The independent
Rust lockfile only records the Aya adapter's new edge to the already-used
serde_json package; dependency versions are unchanged.


### Host uprobe and uretprobe lifecycle (15 October 2026)

Host file targets now extend the standalone probe lifecycle on both stores.
Local ELF loading accepts uprobe and uretprobe sections as native KPROBE programs;
the stored selection determines entry versus return attachment, including when
one entry is loaded in both roles. Validated pure target intent admits symbol
attachment with a relative offset or a nonzero absolute file offset, plus an
optional positive host PID. PID zero means all processes. CLI admission includes
`-f`/`--fn-name`, rejects invalid ranges and missing locations before runtime
creation, and explicitly refuses bare library names and container selection.

The Aya adapter opens the target nonblocking, requires a regular file and holds
its descriptor while Aya resolves the symbol and attaches through
`/proc/self/fd`. Target failures consume pending intent through the existing
production interpreter. Program/link pins retain descriptor-confined adoption,
identity checks and consuming cleanup receipts. Attached unload continues
independent links after record failures, preserves blocked program teardown and
supports reopened record-only retries without repeating successful pin removal.

SQLite retains Go schema 2 and its existing `link_uprobe_details`. New JSON
stores use format 13; formats 1–12 refuse user-probe publication without modifying
or implicitly upgrading snapshots. Shared real-store contracts cover pending
intent, derived entry/return selection, process filters, absolute offsets,
foreign/stale receipts, finalisation and reopened conditional deletion. JSON
contracts reject malformed persisted targets, ranges and selection relationships.

Nine unchanged scripts are explicitly selected per store: uprobe/uretprobe
load/get, link round trips, both multi-program lifecycles, offset-only traffic,
PID-filtered traffic and dotted Go-symbol traffic. `make rust-test-uprobe` selects
these batches and native recovery; the normal full gate includes every case.
Stateful-fake coverage runs both roles through real SQLite/JSON stores with
acquisition/publication faults, cancellation, failed cleanup and reopened retry.
Native recovery verifies target failures, swapped-pin refusal before effects,
finalisation failure, cancellation after pending intent, independent link cleanup
and immediate object release, with an external program-descriptor control.

Library-name lookup, the planned mount-namespace helper and its SCM_RIGHTS handoff,
container targets, general reconciliation, other program families and OCI remain
subsequent work. The host implementation adds no dependencies or unsafe boundary
and leaves Go, legacy Rust and existing script contents/labels unchanged.

Final validation: `direnv exec . make rust-fmt-fix rust-check lint-make` exited
zero, including formatting, warnings-denied Clippy/Rustdoc, userspace/store/CLI
and compile-fail checks, all 80 stateful-fake cases and all 124 discovered kernel
cases. Owned fake and real tmpfs scopes passed normal cleanup. The established
corpus and separately selected TCX/kernel-probe/sharing files remain passing on
both stores; all nine additional user-probe scripts passed unchanged on Rust and
the Go reference binary with JSON and SQLite. Existing script contents and labels
are unchanged.

Evidence: `/tmp/bpfman-uprobe-gate.log` records the complete passing gate;
`/tmp/bpfman-uprobe-go-json.log` and `/tmp/bpfman-uprobe-go-sqlite.log` record the
Go comparison. The kernel stage took 112.47 seconds locally on Linux 6.18.54,
with eight ordinary contract workers and the existing development/test `aya-obj`
opt-level-two override; this is not a controlled benchmark. No Go source,
dependency, lockfile or legacy Rust source changed.


### Container uprobe descriptor handoff (15 October 2026)

Absolute user-space targets now accept `--container-pid HOST_PID`, independently
of the optional process filter. The same executable exposes a hidden typed
`__ns-helper open-uprobe-target` mode, dispatched before signal handling,
telemetry, stores or thread creation. The parent opens the target mount namespace,
falling back from an absent `/proc/HOST_PID/ns/mnt` to `/host/proc/HOST_PID/ns/mnt`,
and duplicates its held writer lock. An audited post-fork `dup2` boundary maps
CLOEXEC source duplicates into explicit socket/lock/namespace slots; the lock uses
the existing `BPFMAN_WRITER_LOCK_FD` protocol.

The single-threaded child validates distinct inherited descriptors, the lock's
regular-file type/link count and exclusive flock, enters the mount namespace, opens the
absolute target nonblocking, requires a regular file and sends one descriptor
through `SCM_RIGHTS`. It performs no BPF effects and exits without restoration.
The parent validates the message and received file, reaps the child and retains
the target descriptor across symbol resolution and attachment through its own
`/proc/self/fd`. Helper failure, timeout and cancellation close descriptors and
kill/reap the child. Cancellation remains a typed runtime result. Pending intent,
pinning, finalisation and consuming compensation stay under the parent's writer
scope. Host target failures retain their existing pending-intent compensation.

Process launch remains private to the binary and is injected into the Aya backend
through an owned-file target-opening callback. The reusable runtime sees no CLI
or subprocess mechanics. `Kernel::default()` retains host support; configured
backends retain the exact admitted target and refuse changed attachment intent.
The binary has one narrow unsafe descriptor-inheritance module; metadata tests
confine that exception and preserve every other workspace lint gate. Runtime,
filesystem and kernel contracts retain their dependency boundaries.

SQLite retains Go schema 2 and the existing `container_pid` column. New JSON
stores use format 14; format 13 continues to read and publish host probes while
refusing container intent without modifying or upgrading its snapshot. Both
stores preserve container intent through pending/finalised links, observations,
foreign/stale receipts and reopened deletion. JSON rejects malformed container
PIDs, relative container targets and container state in older formats.

The stateful-fake entry/return matrix now runs host and container intent through
acquisition/publication failures, cancellation, independent cleanup and reopened
record-only retries. Process contracts use the production root-bound writer and
launcher with real inherited sockets/locks, covering spawn/exit failures, absent
and malformed SCM_RIGHTS messages, surplus/truncated rights, non-regular targets,
cancellation before/during the helper, FD closure and child reaping. Native
contracts bind a valid ELF over a deliberately invalid host target only inside a
new mount namespace, proving namespace-specific lookup for entry and return
probes on both stores. They also check failed symbol resolution, external-CLI
persistence and teardown after the namespace disappears.

Three unchanged acceptance files join the focused `rust-test-uprobe` target and
the full gate on both stores: `TestContainerUprobe_LinkIDAndTraffic`,
`TestContainerUprobe_ExternalCLIPersistence`, and
`TestContainerUprobe_PidNamespaceTraffic`. All three also pass unchanged against
the Go reference with JSON and SQLite. Bare library-name resolution, including
cache/pod/host-proc acceptance scripts that depend on it, remains a separate
slice. No Go source, legacy Rust or existing script contents/labels changed;
the independent Rust lockfile adds edges to already-used libc and rustix without
changing dependency versions.


Validation: `direnv exec . make rust-fmt-fix rust-check lint-make` exited zero,
including warnings-denied Clippy/Rustdoc, formatting, store/CLI/compile-fail
checks, all 80 fake-kernel cases and all 128 discovered/selected kernel cases.
Owned fake and real tmpfs fixtures passed normal cleanup. A final userspace rerun
also passed the production-writer process fixtures, including spawn failure and
missing descriptor messages. The three container files passed unchanged against
Rust and Go with both JSON and SQLite; existing acceptance labels are untouched.

Evidence: `/tmp/container-gate.log`, `/tmp/container-final-userspace.log`,
`/tmp/container-kernel.log`, `/tmp/bpfman-container-uprobe-go-json.log`, and
`/tmp/bpfman-container-uprobe-go-sqlite.log`. The full kernel stage took 114.43
seconds locally on Linux 6.18.54, using eight ordinary contract workers and the
existing development/test `aya-obj` opt-level-two override; this is local evidence,
not a controlled benchmark.


### Bare library-name uprobe resolution (15 October 2026)

Host and container user-space probes now accept bare names, `.so` forms and exact
sonames, retaining the requested name in stored intent. The Go reference's tier
order is preserved: positive-PID process maps first, then direct file lookup or
new-format glibc `ld.so.cache` lookup for an unresolved name. Maps read failures
are terminal, even if the cache could answer. Host relative file paths retain
their prior direct lookup. Library names preserve their requested spelling;
container file paths remain absolute.

Pure `bpfman-core` functions select the first matching absolute mapped library
and parse/resolve cache bytes. Matching includes the old `libname-VERSION.so`
layout and avoids prefix bleed and plain executable-basename matches. Cache
parsing checks table arithmetic, every string offset/terminator and absolute path
values before returning a first match; malformed later entries cannot hide behind
a valid earlier match. Old standalone cache format remains explicitly unsupported,
as in Go. Parsers return borrowed native path bytes without filesystem access,
new dependencies or library execution.

Host effects read maps/cache and open the selected regular file nonblocking.
Container effects choose `/proc` or `/host/proc` with namespace adoption, read
host PID maps in the parent, and pass any resolved path to the helper. Remaining
bare names resolve against the container cache after setns. The helper accepts
native path arguments, preserving non-UTF-8 resolved file paths. It never reads
host PID maps through the target's differently numbered procfs. The existing
SCM_RIGHTS handoff, inherited writer lock, cancellation, reaping and parent-owned
BPF attachment/compensation remain unchanged. No dlopen or constructors run.

SQLite retains schema 2 and raw requested targets in existing user-probe details.
New JSON stores use format 15; formats 13/14 retain host/container file links and
refuse library-name publication or malformed persisted library state without
modifying or implicitly upgrading snapshots. Generic store and stateful-fake
entry/return matrices now include host/container library intent through pending
publication, foreign/stale receipts, cancellation and independent consuming
cleanup/reopened retries.

Native contracts actively exercise host maps, `.so` and exact soname matches,
synthetic host cache lookup, readable-unmatched maps falling back to cache, and
terminal maps read failures. A namespace-private executable with a library-shaped
basename runs as PID 1 under an empty `/etc`; host PID-filtered entry/return
attachments prove parent-side maps resolution, and omitting that filter proves
failed child cache lookup leaves no pending links. Pins persist across CLI exits.

Five unchanged acceptance files are added to the existing uprobe corpus batch:
`TestUprobe_LibraryNameCacheTraffic`, `TestContainerUprobe_LibraryNameTarget`,
`TestContainerUprobe_SyntheticLdSoCache`, `TestContainerUprobe_PodStyleNamespaces`,
and `TestContainerUprobe_HostProcDaemonView`. They pass against Rust and Go with
both stores. The host-cache file takes its existing no-cache branch locally;
synthetic native host-cache and container traffic fixtures actively prove lookup.
The external app-test image fixture remains outside this slice because it needs
OCI loading. Existing script contents/labels, Go, legacy Rust and dependency
versions are unchanged.

Validation: `direnv exec . make rust-fmt-fix rust-check lint-make` exited zero,
including warnings-denied Clippy/Rustdoc, formatting, userspace/store/CLI and
compile-fail checks, all 80 fake-kernel cases and all 130 discovered/selected
kernel cases. Owned fake and real tmpfs fixtures passed normal cleanup. The
native PID-namespace fixture uses a non-UTF-8 parent directory, actively proving
that native resolved paths survive the helper argument handoff.

A final userspace plus focused `rust-test-uprobe` rerun passed after placing the
helper's target after `--`; a library-shaped operand can never become a helper
option. Process tests include a `--help` operand that must reach descriptor
validation rather than invoke help. All ten focused kernel cases passed, including
all existing host/container/library scripts on both stores.

Evidence: `/tmp/library-final-gate.log`, `/tmp/library-final-lint.log`,
`/tmp/library-handoff-check.log`, `/tmp/bpfman-library-uprobe-go-json.log`, and
`/tmp/bpfman-library-uprobe-go-sqlite.log`. The final full kernel stage took 118.29
seconds locally on Linux 6.18.54, with eight ordinary contract workers and the
existing development/test `aya-obj` opt-level-two override. This is local evidence,
not a controlled benchmark. No dependency, lockfile or unsafe-boundary changes
were needed for this slice.


### Native fentry/fexit lifecycle (15 October 2026)

Native function entry/exit tracing now follows the same standalone pending-intent,
owned attachment, pin, finalisation, observation and consuming teardown protocol
as the earlier attachment families. `fentry:ENTRY:FUNCTION` and
`fexit:ENTRY:FUNCTION` require matching ELF sections. The requested function is
bound at load time and overrides the ELF target. Attach takes a program ID and
metadata; the loaded family and function remain authoritative.

The adapter searches vmlinux first, then kernel module BTF by kernel BTF ID,
excluding userspace objects. A checked native-endian scanner handles complete
record extents, split type numbering and base/module string offsets, and refuses
ambiguous function matches. Vmlinux type counts are computed once per resolution,
then reused for each module. Module BTF descriptors remain owned through load.
Aya's public API handles vmlinux; its private module-attach field requires a narrow
bridge for module loads. Those loads retain Aya-created/reused maps, use aya-obj's
public BTF/map/call relocation and portable BTF sanitization, and issue the final
TRACING load through the existing private syscall boundary. Aya internals and
versions are unchanged; pure crate dependency closures remain empty.

Canonical pin adoption validates program identity, native type and actual BTF
object/function against stored load intent. Link creation enforces the requested
entry/exit attach type. Scoped filesystem APIs remain the only managed pin mutation
boundary. Tracing cleanup receipts preserve the family, retain a live native
link descriptor across unpinning and close every pin descriptor before it. Kernel
trampoline quiescence remains subject to RCU, matching Go; tests preserve the
unchanged acceptance scripts' quiescence checks. A duplicate link for one loaded
tracing program fails in the kernel and compensates its own pending intent;
separately loaded programs can attach to the same function.

SQLite retains Go schema 2 and its existing load-target and tracing-detail columns.
New JSON stores use format 16, with stored load targets and tracing intent. Older
formats refuse tracing publication or persisted tracing state without upgrading
or rewriting snapshots. Both stores reject intent whose function/family differs
from the loaded program. Generic receipt contracts cover pending/finalised state,
foreign/stale receipts, metadata, reopened reads, protection against unload and
conditional deletion. The stateful fake covers both families through acquisition
and publication faults, cancellation, failed compensation and reopened record-only
cleanup retries, including duplicate refusal.

Native contracts exercise vmlinux execution, module entry/exit counters and
requested-target override from slot zero to slot one. They also cover missing BTF
targets, load publication failure, cancelled intent, failed link finalisation,
duplicate compensation, replaced pins, record-only cleanup retries and external
program holders. Their immediate object-lifetime controls join the existing serial
global stages. The six unchanged acceptance files are explicitly selected on both
stores: `TestFentry_LoadAndGet`, `TestFexit_LoadAndGet`,
`TestFentry_LinkRoundTrip`, `TestFexit_LinkRoundTrip`,
`TestMultiProgFentry_LoadAttachDetachUnload`, and
`TestMultiProgFexit_LoadAttachDetachUnload`. These pass against Rust and Go;
existing script contents and labels are untouched. LSM remains a separate slice.


Validation: `direnv exec . make rust-check lint-make` exited zero, including
formatting, warnings-denied Clippy/Rustdoc, all userspace/store/CLI and compile-fail
checks, all 84 stateful-fake cases and all 134 discovered/selected real-kernel
cases. Both owned fixture scopes passed normal cleanup. The focused
`rust-test-function-tracing rust-test-kernel-fake` run also passed, and the six
unchanged scripts passed separately against Go with JSON and SQLite.

Evidence: `/tmp/tracing-final-gate.log`, `/tmp/tracing-focused.log`,
`/tmp/bpfman-function-tracing-go-json.log`, and
`/tmp/bpfman-function-tracing-go-sqlite.log`. The full kernel stage took 120.82
seconds locally on Linux 6.18.54, with eight ordinary contract workers and the
existing development/test aya-obj opt-level-two override. This is local evidence,
not a controlled benchmark. No dependency, lockfile, Go, legacy Rust or acceptance
script changes were needed.


## SQLite-only persistence checkpoint (15 October 2026)

The experimental Rust JSON adapter is retired after establishing that runtime
operations and recovery do not depend on a persistence representation. The CLI
now supplies SQLite implicitly at its composition root. The `--store` flag,
`BPFMAN_STORE` binding, JSON crate, dedicated filesystem snapshot publisher and
JSON-only test invocations are removed. Existing incompatible files are refused
without replacement or implicit migration. Go and the acceptance corpus are
unchanged; the shared Go test runner still selects SQLite for its own harness.
JSON command output, bytecode provenance and telemetry remain supported.

The store traits, generic `ActiveStore`/`Bpfman` orchestration, consuming receipts,
fault decorators and generic store/lifecycle scenarios remain intact. Fake-kernel
scenarios continue using real SQLite. Future adapters must implement those same
contracts and run the same generic scenarios. Dependency guards reject any
`bpfman-store-*` adapter from the runtime/contract normal dependency closure and
from non-composition production consumers; SQL remains private to the adapter.

Telemetry contracts now exercise SQLite creation, read-connection reuse,
independent reads under writer contention, timeout and filtered output. CLI
contracts cover implicit SQLite creation/reopening, ignored legacy selector
variables, rejection of either retired flag value, and byte-preserving refusal
of JSON state. Signal, cancellation, concurrency and consuming recovery coverage
remain in the normal gate.

Validation: `direnv exec . make rust-check lint-make` passes, including formatting,
warnings-denied Clippy/Rustdoc, userspace and compile-fail contracts, all 42
stateful-fake tests with real SQLite, all 68 discovered/selected native kernel
cases and unchanged acceptance cohorts. Native lifetime controls remain serial;
ordinary contracts use eight workers. Both fake and real owned tmpfs scopes pass
normal cleanup. The kernel stage took 63.07 seconds on Linux 6.18.54 with the
existing `aya-obj` optimization override. Evidence: `/tmp/sqlite-only-check.log`.
Final formatting/lint/userspace/Make checks, including the retained JSON-output
contract and final refusal fixture, are in `/tmp/sqlite-only-final-userspace.log`.


## Native LSM lifecycle checkpoint (16 October 2026)

LSM extends the existing BTF-bound attachment path with an explicit
`TracingKind::Lsm` selection. `lsm:ENTRY:HOOK` requires a matching LSM ELF section
and resolves `bpf_lsm_HOOK` in vmlinux BTF at load time. Aya's public LSM loader
binds the requested hook, overriding the ELF hook while retaining sleepable flags.
The native program type is LSM, not TRACING. Attach accepts the program ID and
metadata; no new hook can replace the load-time target.

The same standalone pending-intent interpreter, writer authority, consuming
receipts and confined pin APIs handle attachment, finalisation, observations,
detach and attached-program unload. Pin adoption checks native program type, ID
and BTF target against stored intent. Link observation and cleanup check the LSM
MAC attach type. Live native link descriptors remain owned across unpinning and
close after pin descriptors. The kernel refuses duplicate attachment of one
loaded LSM program; compensation removes that pending intent while preserving
the original link. Separately loaded programs can share a hook.

SQLite keeps Go schema 2, the existing `managed_programs.attach_func` field and
`link_lsm_details.hook_name` table. Hook/family mismatch and missing details fail
without repair. Generic store and runtime interfaces remain storage independent.
All modeled local program families are now supported, so obsolete program-kind
rejection branches are removed; image loading still fails before runtime effects.
Section compatibility remains exhaustively checked before runtime creation.

Shared store contracts cover LSM batch persistence, pending/finalised intent,
foreign/stale receipts, reopened observations and conditional deletion. The
stateful-fake lifecycle/recovery matrix adds LSM through real SQLite, including
forward failures, cancellation, failed compensation and reopened record-only
cleanup. SQLite-only tests inject a failed LSM detail insert and prove atomic
rollback, then reject hook/family mismatch and missing details.

The native contract proves missing-hook and load-publication cleanup, requested
hook override from `file_open` to `file_permission`, exact execution and
post-detach quiescence, wrong native family/target refusal, failed link
finalisation, cancellation after pending intent, duplicate compensation, foreign
pin refusal, reopened record-only cleanup and retained external program holders.
Detach itself reads stored intent while the hook is active; quiescence is measured
from a baseline taken after detach, followed by controlled target reads. Lifetime
controls run in the serial global stage, without sleeps or polling. BPF LSM is
required to be active, so the native contract cannot silently skip execution.

`rust-test-lsm` and the full gate select the unchanged `TestLsm_LoadAndGet` and
`TestLsm_LinkRoundTrip` files. Both also pass against the Go reference binary with
SQLite; the latter observes exactly 50 marked opens and unchanged counts after
detach. Existing scripts and labels, Go, legacy Rust, dependency versions and the
lockfile are unchanged. Evidence: `/tmp/lsm-focused.log`,
`/tmp/lsm-go-acceptance.log` and `/tmp/lsm-full-check.log`.


Validation: `direnv exec . make rust-check lint-make` exited zero, including
formatting, warnings-denied Clippy/Rustdoc, userspace/store/CLI and compile-fail
contracts, all 42 fake-kernel cases (with LSM added to the shared real-SQLite
matrices), and all 70 discovered/selected native kernel cases. Both owned tmpfs
scopes passed normal cleanup. Native lifetime controls remain serial and ordinary
contracts retain eight workers. The full kernel stage took 63.23 seconds on Linux
6.18.54 with the existing development/test `aya-obj` opt-level-two override.
The focused LSM gate passed both native and unchanged-script contracts; the two
unchanged scripts also passed against Go with SQLite. BPF LSM was active locally.


## Public OCI bytecode checkpoint (17 October 2026)

The synchronous `bpfman-image-oci` adapter resolves bare, tagged and SHA256 digest
references through OCI and Docker v2 manifests/indexes. Linux platform selection
matches the current host architecture. Public bearer-token challenges are handled
without credentials or credential-store access. Index children, config and layer
bodies are size-bounded and verified against SHA256 descriptors. Bare names use
an explicit `latest` tag for registry access and cache identity, while stored
program provenance retains the caller's operand and the selected child digest.
`image inspect IMAGE` returns Go-compatible image/index metadata without creating
runtime or cache state.

`program load image` requires explicit `[signing] verify_enabled = false`. The
Go-compatible default requires verification and fails before pulling. Explicit
registry credentials also fail before I/O and are never echoed, persisted or
logged. Signature verification, private-registry authentication, image build/push
and cache eviction are separate slices. IPv6 registry authorities and non-SHA256
content digests are explicitly unsupported in this slice.

The default persistent cache root is `/var/cache/bpfman`, configurable through
`--image-cache-dir`. Rust uses a separate `images-v1` collection and the cache
root's own Go-compatible `.lock`. It does not adopt Go's older multi-file cache
entries. Cache readers bypass writer acquisition. `Always` resolves afresh;
`IfNotPresent` and `Never` consume a validated cached envelope, with `Never`
performing no registry requests. Corrupt entries fail closed for cached policies;
`Always` can replace corrupt content. Publication rechecks `IfNotPresent` under
the cache lock to preserve a concurrently published entry.

Each versioned envelope contains the normalized reference, host platform, resolved
manifest digest, bytecode digest, exact bytecode and explicit verification-disabled
admission policy. Metadata and bytecode are replaced by one atomic rename.
`bpfman-fs` owns all managed mutations: descriptor-confined collection access,
unnamed-file staging, file sync, receipt-bearing named staging, rename and directory
sync. Symlinks, hard links, changed parents and foreign writer roots are refused.
Failed publication or cancellation attempts stage cleanup once; failed cleanup
retains its consuming receipt and diagnostics for explicit retries. A crash after
linking a stage can leave an uncommitted `.stage-*` file; this slice refuses an
existing stage rather than claiming recovery authority over it. Cache entries are
independent reusable artifacts and are retained when a later program load fails.

Layers may contain raw ELF, gzip-compressed ELF, plain tar or gzip-compressed tar.
Extraction stays in memory, refuses escaping paths and non-regular bytecode
entries, and bounds compressed, expanded and ELF sizes. Native BPF ELF header
admission and the caller-supplied kernel adapter validator both precede cache
publication. The adapter performs full ELF, selected-section and global validation
on pulled bytes and cache hits, before program state initialization. Image
bytes then use the same prepared batch, globals, map sharing, writer lock,
pinning, compensation and unload paths as local file inputs.

`LoadRecord` carries the backend-independent `ProgramSource` enum. SQLite retains
Go schema 2 and writes `image_source` with a null original file source, in the same
transaction as program/map relationships. Published provenance also records the
image identity. Generic store contracts cover every pull policy, duplicate-batch
rollback and reopened records. Native local-registry contracts cover loading,
Rust/Go reopened observations, cache-only subsequent loads, commit failure,
cancellation and unload cleanup. Cache contracts cover anonymous tokens, indexes,
reference normalization, corrupt-cache refusal/refresh, failed pulls, immutable
reader generations, unsafe destinations, staged cancellation and retained cleanup
retry. They run without external registry access in the normal gate;
`make rust-test-image` selects the focused cache/native contracts.

The unchanged `TestPublishedImage_XDPExample.bpfman` and
`TestImageReferenceForms_PublishedXDP.bpfman` scripts were explicitly selected with
SQLite and verification disabled and passed against both Go and Rust. XDP packet
counts increased while attached and remained unchanged after detach. Bare, tagged
and digest loads matched inspected platform-child provenance. The scripts and
their labels remain unchanged; external registry tests remain outside the default
network-independent gate.

The final `direnv exec . make rust-check lint-make` gate passed formatting,
Clippy with warnings denied, userspace/store/CLI/compile-fail contracts, all 42
stateful-fake cases, all 72 discovered and selected native contracts, and docs.
The kernel stage completed in 60.66 seconds on Linux 6.18.54, with the retained
`aya-obj` development/test optimization. Fake and real tmpfs fixture cleanup
passed. Makefile lint and undefined-variable probes were clean. A regression
fixture supplies its own signing configuration rather than depending on the
host's potentially unreadable `/etc/bpfman/bpfman.toml`. Inspection layer summaries
use Go's `media_type` wire spelling, and the full-validation regression proves a
truncated ELF leaves neither a new cache entry nor program runtime state.

### Broader image-mode acceptance audit (17 October 2026)

The existing `BPFMAN_E2E_BYTECODE_SOURCE=image` switch brokers DSL file loads
through `bpfman image build` and then `program load image --pull-policy Always`.
A direct run with the Rust binary fails at fixture publishing because Rust's
`image build` command remains unimplemented. To test the image consumer across
the existing corpus, a temporary, logged dispatcher delegated only `image build`
to Go, restricted to the runner-owned `127.0.0.1` registry. All remaining commands
executed Rust. This is fixture preparation, not evidence of Rust image-build
parity. The completed dispatch audit recorded 312 Go fixture-build invocations, 490
Rust image-load calls, zero Rust file-load calls and zero Go program operations.

The Rust selection was the union of the eight currently admitted script cohorts,
with the unchanged `!external` selector: 134 files, expanded to 188 independently
scheduled cases. Of those, 133 files / 187 cases passed. The sole failure was
`TestProgram_FileLifecycle.bpfman`: in image mode the shell comparison evaluator
rejects `if $prog.record.load.image_source == null` because the left side is an
object. This was initially misdiagnosed as a checker failure; the static checker
permits the unknown kind, and evaluation then fails at runtime. The corresponding
Go run selected all 101 shared files (108 cases): 99 files /
106 cases passed, the same file failed with the same shell diagnostic, and one
file/case (`TestTC_ClsactReclaimedOnLastDetach`) was skipped by Go's normal
production-policy guard. Thus 100 shared files / 107 cases actually executed;
the skip was not counted as a pass.
No script, label or assertion was changed, and checking was not disabled. Both
runs used SQLite and isolated runtimes with the runner's normal artifact checks.

Remote pulls were selected separately with
`BPFMAN_E2E_SCRIPT_SELECTOR='external=true,image=true'`, without a filename filter.
All ten matching files executed against Go and Rust, with verification explicitly
disabled. The initial Rust run exposed a genuine shared-map BTF failure loading
`quay.io/bpfman-bytecode/go-app-counter`: unsupported-DATASEC sanitization replaced
its multi-variable read-only section with an undersized struct. The adapter now
preserves DATASEC/VAR and uses Aya's public fixups for ELF section extents and
symbol offsets while lowering optional newer BTF kinds. A padded multi-variable
read-only fixture extends the existing native map-sharing contract; successful
shared-map creation, BTF identity and teardown are required. The focused
map-sharing gate passed, and the previously failing app-image traffic script
passed on the subsequent complete remote-selector run.

After this fix, Go and Rust both passed seven of the ten remote scripts. The
three failures are identical manifest-label expectations in the unchanged
published kprobe/uprobe/uretprobe scripts: they assert `probe`, whereas the current
remote images advertise `kprobe`, `uprobe` and `uretprobe`, respectively. All three
scripts nevertheless completed their traffic and detach-quiescence assertions.
These failures remain reported rather than changing scripts or normalizing away
registry metadata. The seven passing files include the app image, container
app-test uprobes, XDP, TC, TCX, tracepoint, and all reference forms.

After the BTF correction and regression fixture, `direnv exec . make rust-check
lint-make` passed again: all 42 stateful-fake cases, all 72 discovered/selected
native contracts, userspace/CLI/store contracts, formatting, Clippy, docs and Make
checks. Both fake and real tmpfs cleanup passed. The unchanged-script image-mode
and remote-selector runs above retain their nonzero exits for the explicitly
reported shared failures; the green default gate is not presented as a substitute
for those broader results.


### Canonical probe image labels (17 October 2026)

The legacy Rust mapping collapsed Aya's kprobe/kretprobe/uprobe/uretprobe sections
into bpfman's generic `probe` spelling. The current image builder instead infers
bpfman's distinct logical program kinds from ELF sections. This is an image
metadata convention change, not a difference in the metadata returned by the
current Go and Rust inspectors. The public label vocabulary is now documented in
`docs/developer-guide/image-build.md`: it is independent of loading libraries and
kernel program-type names, and inspection continues to report raw published
metadata, including legacy values when present.

The three published probe scripts now assert exactly `kprobe`, `uprobe` and
`uretprobe`, respectively. Their selection labels, load/attach assertions, traffic
checks and cleanup requirements are unchanged. Following these expectation
corrections, all ten files selected by
`BPFMAN_E2E_SCRIPT_SELECTOR='external=true,image=true'` passed against both Go and
Rust, with SQLite, isolated runtimes and explicit verification disablement. The
selection used no filename filter, and the executed pass set was checked against
the selector's complete manifest. The separate brokered image-mode shell comparison
failure is addressed below; the Rust image-build boundary remains outstanding.

### Shell null comparisons in image mode (17 October 2026)

The image-mode lifecycle failure came from the shared shell evaluator, rather
than static checking: it rejected the non-null image-source object before
applying the equality rules for null. The static checker had the same ordering
problem for known record kinds. Both now handle equality with null before
requiring scalar operands. A present object, list or typed record compares
unequal to null in either operand order. Absent values remain errors, null has
no ordering, and ordinary structured-to-structured comparisons remain errors.
Regression tests cover those boundaries, statically known program records, and
the exact nested image-source condition with both file and image provenance.

All shell package tests passed with
`direnv exec . go test -ldflags=-linkmode=external ./cmd/bpfman-shell/...`.
External linking follows the repository's script-test recipe and avoids the
development shell's cgo internal-linker failure.

The same complete brokered selections and fixture-publisher boundary described
in the broader audit were rerun with the rebuilt shell. Rust passed all 134 files
/ 188 cases; Go passed 100 files / 107 cases, with its one existing
`TestTC_ClsactReclaimedOnLastDetach` policy skip. Both runs exited successfully.
The actual file outcomes were checked against both complete selection manifests;
no failed case or missing file was hidden by a selector change. The lifecycle
script is unchanged, static checking stays enabled, and SQLite and isolated
runtimes remain in use. These runs exercise Rust image consumption; Go still
publishes the local fixtures because native Rust `image build` is separate work.

The final `direnv exec . make rust-check` also passed: userspace, store and CLI
contracts, all 42 stateful-fake cases, all 72 discovered/selected native contracts,
formatting, Clippy and docs. Both owned tmpfs cleanup checks passed. The native
stage took 62.11 seconds on Linux 6.18.54 with the existing optimized `aya-obj`
development/test profile. The changed Go files also passed the configured
formatter/import check.

## Native OCI image building checkpoint (17 October 2026)

`image generate-build-args` and `image build` now use Rust directly. The CLI
accepts one host object, explicit `linux/arch=BYTECODE` mappings, or a directory
of cilium/bpf2go objects. The same thirteen architecture/endian slots as Go drive
validation and build-argument names. Project inputs sort by platform; explicit
mappings preserve their order. Mixed sources, duplicate/unknown platforms,
missing paths, malformed ELF and endian mismatches fail before registry effects.
Every object is fully parsed by the kernel adapter and its original bytes are
retained, avoiding a validation/publication file-replacement gap. Labels use
bpfman's canonical program/map names, excluding internal maps, and come from
the first input as in Go. Text and JSON build-argument output match Go's shape.

The synchronous OCI adapter packages one deterministic regular-file tar layer
per platform with mode 0644, root ownership and an epoch-zero timestamp, or the
validated `SOURCE_DATE_EPOCH`. Config records the layer's uncompressed digest.
Bare inputs publish a single host image; explicit platform inputs publish an OCI
index, including a one-platform index. All packaging and digest-destination
validation precede registry I/O. Blob uploads and digest-addressed child manifests
precede the destination manifest. Publication returns `published: REPO@sha256:...`
and never creates the program store, runtime files or image cache.

Anonymous bearer-token requests use repository pull/push scope. Upload response
locations are confined to the destination registry/repository and write requests
refuse redirects. Cancellation and failure abort an acquired upload session once;
a failed abort retains an opaque receipt, redacting signed upload-state URLs,
for a separate explicit retry. Cleanup attempts preserve the primary failure and
retry history. Completed blobs and untagged child manifests remain registry GC
objects. A successful final manifest PUT wins over concurrent cancellation;
transport failure during that PUT can leave its outcome unknown. An interrupted
response read resumes on the existing connection under its original timeout,
without replaying the request. Synchronized real SIGINT/SIGTERM contracts exposed
and now cover that receipt-preservation requirement.

`rust-test-image-build` covers deterministic single/multi-platform packaging,
Go/Rust metadata and index inspection compatibility, invalid-input admission,
registry failure and cancellation, failed abort/retry, upload-location refusal,
real CLI signals and child reaping, plus all six unchanged image-build scripts.
Native interoperability loads and unloads a Rust-published image through both Go
and Rust, preserving image provenance and leaving no managed program/link pins.
These contracts are discovered by the normal userspace and native gates.

Positive cross-endian testing found that Aya 0.3 reads BTF headers in native
byte order. Image metadata inspection therefore uses a private, checked foreign
ELF/BTF decoder in the kernel adapter, with no Aya fork or bytecode rewriting.
It bounds record extents, type/string references, extension-record counts and
qualifier resolution, and reads BTF and legacy map labels in the object's byte
order. A real `bpfeb` fixture matches Go for linux/mips, linux/mips64,
linux/ppc64 and linux/s390x. A mixed amd64/arm64/s390x index is reproducible and
inspectable by both implementations. Truncation, bad references, cycles and
oversized extension counts have focused unit coverage.

The admitted corpus passes with `BPFMAN_E2E_BYTECODE_SOURCE=image` and the real
Rust executable as `BPFMAN_UNDER_TEST`: all 134 files / 188 cases pass, with no
Go publisher dispatcher. The selection matches the previous admitted manifest.
The ten remote-image files selected by `external=true,image=true` pass against
both implementations, and Go separately passes all six files selected by
`area=image-build`. Acceptance scripts and their assertions remain unchanged.
Private-registry credentials, signature verification and cache eviction remain
separate work.

Final validation: `direnv exec . make rust-check lint-make` passed, including all
42 fake-kernel lifecycle cases, all 74 discovered/selected native tests, format,
Clippy with warnings denied, userspace/CLI/store contracts and documentation.
Native kernel stages took 61.93 seconds on Linux 6.18.54 with the retained
`aya-obj` optimized development/test profile; owned fake/native tmpfs scopes were
clean at release. No acceptance script changes or dependency version updates
were needed. The lockfile only records additional uses of existing `chrono` and
`object` dependencies.

## Explicit OCI registry authentication checkpoint (17 October 2026)

`program load image` now uses its existing `--registry-auth` /
`BPFMAN_REGISTRY_AUTH` credentials. `image inspect` and `image build` accept the
same explicit input. Shared CLI admission decodes base64 `username:password`
after Clap parsing, preserving password colons and flag-over-environment
precedence while keeping secret values out of validation errors and help. The
OCI adapter captures bounded credentials with redacted Debug output; credentials
never enter model/runtime/store requests, image provenance or cache envelopes.
No ambient credential-file or helper lookup is performed in this slice.

Registry requests initially carry no authorization. A Basic challenge enables
Basic authorization for that registry; a bearer challenge obtains a token using
the explicit credentials when supplied, or anonymous exchange otherwise. Token
requests use the requested repository's pull or pull/push scope. The token
endpoint must use HTTPS, or same-registry HTTP for the already permitted local
registry transport; userinfo and fragments are refused. Token requests never
follow redirects. Read redirects strip authorization, and authentication
challenges from a different response origin are refused before credential-bearing
requests. Publication and upload cleanup continue to refuse all redirects and
confine upload locations to the original repository.

Failed or cancelled authenticated uploads abort once with independent
cancellation state. A failed abort retains its own in-memory credential copy with
the opaque upload receipt, allowing explicit cleanup retries after the original
caller credentials have gone out of scope. Primary errors and attempt history
remain intact. No authentication failure creates program/runtime state or a new
cache entry. `Never` and cache-hit `IfNotPresent` do not authenticate against the
registry; `Always` requires a successful current pull, and a rejected refresh
preserves the previous validated cache generation.

Trace-level process tests exposed ureq-proto's raw HTTP byte dumps, which bypass
sensitive-header formatting. The CLI now enforces a ceiling below TRACE for
`ureq` and `ureq_proto`, independently of explicit `RUST_LOG` overrides and across
both stderr and timeline sinks. Application trace telemetry remains available.
The adapter installs no subscriber and documents the same collection requirement
for embedding applications. This also prevents ureq's trace-enabled logging of
signed upload Location URLs.

Five local-registry contracts cover Basic and authenticated bearer publishing,
inspection, pull/cache policies, missing/wrong credentials, token-service failure
and cancellation, redirect/realm confinement, and failed authenticated aborts with
explicit retry. CLI contracts check environment/flag precedence, password colons,
pre-I/O validation, secret-free help/errors, and successful trace-level stderr /
timeline output. Synchronized real SIGINT and SIGTERM tests run public, Basic and
bearer upload cleanup and reap every child. Native interoperability publishes
through Rust and loads/unloads through both Go and Rust for all three
authentication modes and all three cache policies, with no managed pin residue.

The six unchanged image-build scripts pass against both binaries. All ten
unchanged remote-image scripts selected by `external=true,image=true` pass against
Go and Rust with SQLite, private test mount namespaces and explicit
`e2e/config/no-signature-verification.toml`. Signature verification, ambient
credentials and cache eviction remain separate work; SQLite stays at schema 2.

Final validation: `direnv exec . make rust-check lint-make` passed format, strict
Clippy, userspace/CLI/store contracts, all 42 fake-kernel lifecycle cases, all 74
discovered native tests, documentation and Make lint. Native stages took 63.42
seconds on Linux 6.18.54 with the retained `aya-obj` optimized profile; owned
fixture cleanup passed. The exact previous admitted image-mode manifest also
passed using Rust directly: 134 files / 188 leaf cases, no failures or skips,
with `BPFMAN_E2E_BYTECODE_SOURCE=image`. Acceptance scripts, dependency versions
and the lockfile remain unchanged.

## OCI signature verification checkpoint (17 October 2026)

Image loading now honors the default signing configuration: verification enabled,
unsigned images allowed. Signed images must pass verification even when unsigned
images are allowed. Disabling unsigned admission requires a valid signature;
explicitly disabling verification bypasses signature checks. Only a structured
missing-signature manifest response or an empty signature set counts as unsigned.
Authentication failures, service errors, malformed evidence, invalid signatures
and identity mismatches fail without creating runtime state or publishing cache
content.

The synchronous OCI adapter uses `sigstore-verify` 0.14.0 with default features
disabled and its embedded Sigstore production trust root. Legacy Cosign `.sig`
manifests and their v0.1 evidence are checked for signature/claim binding,
certificate chain and code-signing usage, SCT, authenticated historical signing
time, Rekor SET and log-entry consistency. When an embedded bundle is absent,
bounded redirect-free lookup at the public Rekor service supplies the entry,
inclusion proof and signed checkpoint. Registry credentials never enter that
request. The normal dependency graph contains no Tokio, reqwest or async runtime,
and declared dependency MSRVs remain within Rust 1.87. Existing locked package
versions are retained; the lockfile adds the verification dependency closure.

`[[signing.trusted_identities]]` matches Go's paired certificate identity / OIDC
issuer rules, exact or anchored regexp forms, ORed alternatives, empty-list
any-signer behavior and mixed-wildcard rejection. `image verify IMAGE` is rootless,
creates no cache/store, forces verification on, supports explicit registry auth
and accepts Go's unsigned/identity/issuer overrides. Image inspection and
publication retain their existing behavior. The runtime, kernel and store
contracts acquire no signing or cryptographic implementation details.

Verification binds the resolved top-level digest before platform selection.
Program provenance still records the selected platform-manifest digest. Atomic
cache envelopes record the original verification digest and a canonical signing
policy identity including verifier/trust-root material. Matching-policy reads
remain lock-free and network-free. A policy change makes `Never` fail without
network access; `IfNotPresent` reverifies the recorded digest outside the cache
writer lock, then compares the captured generation before publishing its new
admission. A concurrent replacement is preserved. Older disabled-verification
entries remain readable under that policy; enabling verification without recorded
digest evidence requires a fresh pull. Cache version 1 is extended compatibly;
SQLite remains at Go schema 2.

Fixed public v0.5.6 release bytes and signing evidence exercise real verification
without external services, including all four published Linux platforms. Local
contracts cover policy tightening, old-cache admission, concurrent replacement,
invalid signature/certificate/SET/time/log ID/body, signed-index substitution,
later-valid signature candidates, unsigned/error classification, real inclusion
proof/checkpoint tampering, private Basic/bearer auth and cancellation. Rootless
Go/Rust comparison uses the real production trust anchors to avoid Go TUF network
refresh in the normal gate. Real SIGINT/SIGTERM cases interrupt authenticated
signature reads for both load and verify, require 130/143, reap children and leave
no cache/runtime state. Native contracts load/unload the signed image under all
three pull policies through the existing lifecycle.

Enabled-verification acceptance exposed a Go digest-operand bug: initial and
cached-policy verification appended a second `@digest`. Both paths now replace
the selector, with an explicit-auth/policy-change regression. Go lint also found
an existing import-grouping defect in an unload test; that formatting is corrected.
The ten unchanged remote-image files selected by `external=true,image=true` pass
with default verification enabled on both binaries. Go runs serially because its
existing TUF cache contends across concurrent CLI processes; Rust passes with 32
runner slots. The exact previous admitted Rust image-mode corpus also passes
with default verification enabled: 134 files / 188 leaf cases, no failures or
skips. A separate live check removes the fixed release's embedded bundles and
successfully verifies through public Rekor lookup.

Automatic TUF trust-root refresh, custom trust-root overrides, ambient registry
credentials, cache eviction and OCI 1.1 signature discovery remain separate work.
Bundled trust roots change through reviewed dependency updates, invalidating
cached policy admission. Go's currently enabled verifier also uses the legacy
Cosign signature discovery path. Acceptance script contents and labels remain
unchanged.

Final validation: `direnv exec . make rust-check lint-make` passed format, strict
Clippy, all userspace/CLI/store and 42 fake-kernel lifecycle cases, all 74 discovered
native tests, rustdoc and Make checks. Native stages took 66.05 seconds on Linux
6.18.54 with the retained `aya-obj` optimized profile; owned fixture cleanup passed.
`direnv exec . make test EXTRA_GOFLAGS=-ldflags=-linkmode=external` passed the full
Go unit suite, and `direnv exec . make lint-go` reported zero issues. The external
linker is required by this Nix development shell. All six unchanged image-build
scripts also pass on both binaries with verification enabled, in addition to the
ten remote-image files and exact 134-file / 188-case Rust image-mode corpus above.


## OCI TUF trust-root refresh checkpoint (17 October 2026)

CLI image load and signature verification now default to production Sigstore TUF
trust refresh. The adapter uses sigstore-tuf 0.14.0's transport-free
TrustedMetadataSet with default features disabled, plus the existing synchronous
ureq transport. No async client, runtime or synchronous wrapper around async code
is used. Only two package versions are added to the lockfile (sigstore-tuf and
its glob dependency); existing locked versions and SQLite schema 2 are unchanged.

A reviewed copy of Sigstore's production root version 15 anchors each session.
Cached root history is authenticated consecutively from that bootstrap; every
rotation needs both the previous authority and the new root's self-threshold.
Timestamp, snapshot and top-level targets signatures, version pins, lengths,
hashes and expiry authorize the bounded trusted_root.json target. The target is
parsed and used to prepare the real Sigstore verifier before admission. Production
trust currently resides in top-level targets; missing or delegated-only trust is
an explicit failure. Downloads refuse redirects, never receive registry credentials,
retain a 30-second per-request deadline, and check cancellation between requests,
reads, verification and publication. Root rotation has per-refresh and history bounds.

Trust state lives in a separate root and atomic sigstore-tuf-v1 envelope, using
bpfman-fs descriptor confinement and typed stage receipts. The same local filesystem
writer authority assumption as the image cache applies: replacing or deleting all
cache contents also removes learned version floors. Fresh readers take no lock
and reauthenticate every generation. Refreshers acquire a single cache writer and
re-read before network effects, avoiding stale concurrent publication; program-store
and bytecode-cache writers are never held during trust I/O. Failed stage cleanup
retains its receipt, primary error and history for explicit retry under the original
root. Authenticated root/timestamp/snapshot progress survives later refresh failure
so replay cannot reset learned floors. Timestamp and snapshot signatures authenticate
floors independently; rotating only timestamp keys preserves snapshot/per-target
floors across failed refresh and reopen. Key-ID reordering does not reset authority.
Expired metadata establishes floors only;
it never authorizes current target use. Incomplete generations fail closed.

The CLI reuses authenticated, unexpired trust metadata for up to 24 hours. Absent,
incomplete, expired or older state refreshes online. Never does no network or trust
cache creation: a missing image still returns the existing cache-miss diagnostic;
a cached image requires valid, unexpired trust state and matching signing admission.
Other pulls reverify the original image digest when selected trust bytes change,
using the existing generation comparison and atomic bytecode-cache publication.
Invalid updates or failed refreshes do not fall back to bundled or expired trust.

--sigstore-cache-dir / BPFMAN_SIGSTORE_CACHE_DIR selects the trust root directory;
the default uses XDG_CACHE_HOME/bpfman/sigstore or HOME/.cache/bpfman/sigstore.
Explicit [signing] trust_source = 'bundled' selects the preceding embedded-root
behavior for reproducible offline verification. It carries no TUF freshness
protection. Library policies likewise retain explicit bundled behavior unless the
caller selects with_trust_cache. Disabled signature verification, inspection and
publication do not touch trust state; image verify still forces verification on.
Offline signed fixtures explicitly select bundled mode, keeping the normal gate
independent of external services. No existing Go tests or acceptance scripts change.

Fixed-time signed test repositories cover old/new root thresholds, valid rotation,
reopened trust, unchanged-key floor preservation, expired and partial-refresh floors,
per-target rollback, tampered metadata/targets, authentic expiry of every role,
rotation/download bounds, HTTP/auth/redirect failures, cancellation, concurrent
refreshers and lock-free readers. Real-filesystem contracts cover atomic generations,
foreign roots, preserved old snapshots, cancellation after staging and explicit
cleanup retries. Image-cache tests prove changed trust bytes require revalidation.
CLI contracts prove default TUF selection, explicit bundled selection, disabled
load/inspection behavior, forced verification and real SIGINT/SIGTERM during trust
writer waits for both image verify and image load, with reaping and no program state.

Final validation: `direnv exec . make rust-check lint-make` passes format, strict
Clippy, all userspace/CLI/store contracts, 18 OCI unit tests, 42 fake-kernel cases,
all 74 discovered/selected native tests, rustdoc and Make checks. Native stages
took 60.72 seconds on Linux 6.18.54 with the retained optimized aya-obj profile;
owned fixture cleanup passed. The normal gate remains independent of external
services and includes the six unchanged Rust image-build acceptance scripts.

A fresh production TUF session verifies the fixed signed v0.5.6 release with
unsigned admission disabled. The ten unchanged remote-image scripts pass with
default verification enabled against Go (serial) and final Rust (32 slots), with
an explicitly selected fresh Rust TUF cache. The exact previously admitted Rust
image-mode manifest also passes against final code: 134 files / 188 leaf cases,
no selected skips or failures, forcing every file load through image loading and
using another fresh production TUF cache. Cache inspection confirms timestamp
version 810 and complete generations without stages. The signing configuration
is empty/default for these external lanes; verification is enabled throughout.
Go sources, Go tests, acceptance assertions and script labels are unchanged.


## OCI ambient credential-file checkpoint (17 October 2026)

Rust image inspect, pull/load, verification and publication now discover inline
Docker/Podman credentials when explicit registry auth is absent. The CLI captures
paths from the current process environment without I/O: REGISTRY_AUTH_FILE,
XDG_RUNTIME_DIR/containers/auth.json, HOME/.config/containers/auth.json, then
DOCKER_CONFIG/config.json or HOME/.docker/config.json. This preserves Go's path
order, HOME condition for Docker paths, deduplication and first-existing-store
selection. Missing registry entries never merge or fall through to later stores.
SUDO_USER and XDG_CONFIG_HOME do not select files. Explicit flags override the
registry-auth environment variable, and either explicit source bypasses file
lookup. Empty explicit auth retains ambient discovery.

The OCI adapter opens files only after a challenge from the original registry;
unchallenged requests and admitted cache hits remain independent of credential-file
errors. Libraries opt in through Credentials::from_environment; None remains
anonymous-only. Captured discovery is bound to its registry. Reads use nonblocking
regular-file descriptors, preserve native path bytes, check caller cancellation,
and enforce a 4 MiB limit. Operator-managed symlinks are allowed. Malformed,
unsupported or inaccessible selected stores fail without fallback. JSON/base64
errors never retain secret-bearing diagnostic sources; file contents, tokens and
credentials are not logged or persisted. No credential files are written.

Exact registry authority keys win, with ports kept distinct. Legacy URL keys and
Docker Hub aliases are recognized; ambiguous aliases fail deterministically.
Base64 auth overrides legacy username/password fields, preserving password colons.
Registry tokens are sent directly to the registry on a bearer challenge, without
token-service exchange. Configured helpers and identity-token exchange fail
explicitly; process-based helper support remains a separate slice. Existing
redirect/authentication confinement and HTTP TRACE ceilings remain in force.
Resolved credentials are retained with upload cleanup receipts, so failed aborts
can retry after the original credential file is deleted. No runtime, kernel,
store contracts or SQLite schema change. The nonblocking regular-file open
belongs to bpfman-fs; the OCI adapter owns bounded reads, cancellation and format
policy. Dependency manifests, the lockfile and architecture laws are unchanged.

Coverage includes native path bytes, process-context/sudo path selection,
first-store selection, authority/port/URL/Docker matching, ambiguous aliases,
legacy/auth precedence, helpers and token boundaries, malformed/oversized/special
files, symlinks, cancellation and redaction. Adapter traffic tests prove direct
registry-token use without token-service requests, cache hits with a subsequently
corrupted file, foreign-challenge refusal before file lookup, and authenticated
abort retries after file deletion. Four new CLI contracts cover all five file
locations with both Basic and bearer exchange, native publication, inspection,
unsigned and real signed verification, load admission, explicit precedence and
empty-auth fallback. Rust's existing registry fixtures clear inherited credential
locations; their assertions remain intact. The shared Rust publisher fixture now
returns a valid OCI MANIFEST_UNKNOWN body for absent manifests. No Go sources,
Go tests, acceptance scripts or script labels change.

Validation: `direnv exec . make rust-check lint-make` passes formatting, strict
Clippy, unchanged architecture laws, all userspace/CLI/store contracts, 26 OCI
unit tests, 42 fake-kernel cases, all 74 discovered/selected native tests, rustdoc
and Make checks. Native stages took 60.86 seconds on Linux 6.18.54 with the
retained optimized aya-obj profile; owned fixture cleanup passed. The normal gate
remains independent of external services. The ten unchanged remote-image scripts
pass with default signature verification enabled against Go (serial) and Rust
(32 slots), selecting external=true,image=true and a fresh Rust production TUF
cache. The exact admitted Rust image-mode corpus also passes: 134 files / 188
leaf cases, 214 script/case PASS records, no selected skips or failures, forcing
every file load through Rust image publication/loading with default verification
enabled and another fresh production TUF cache. These acceptance lanes ran
serially to respect the shared test-runner lock.

## OCI credential-helper checkpoint (17 October 2026)

The selected Docker/Podman credential file now supports configured credential
helpers. Registry-specific `credHelpers` precede global `credsStore`, then inline
credentials, preserving the existing registry/port/legacy-URL/Docker-Hub matching
and ambiguity rules. Empty registry-specific helper names defer to the global
store. Explicit CLI credentials still bypass discovery. Only a challenge from
the original registry can trigger discovery or helper execution; unchallenged
requests, admitted cache hits and Never misses do not execute helpers. Library
discovery remains opt-in. No helper is automatically detected.

The OCI adapter invokes `docker-credential-<suffix> get` through the current
process's PATH, without a shell, sending the registry authority on stdin until
EOF. Suffixes are limited to 128 ASCII letters, digits, dots, underscores and
hyphens; executable paths and shell commands are refused. Input is bounded to
2048 bytes. The synchronous runner uses safe standard-library Unix-stream pairs
as standard-I/O channels: the parent endpoints are nonblocking and the child
endpoints remain blocking. It services stdin/stdout/stderr fairly without reader
threads, unsafe code, new dependencies or architecture-law exceptions. Each
output stream is bounded to 64 KiB, a 30-second deadline bounds execution, and
caller cancellation is checked on every pass. Every direct child is reaped;
failures/cancellation kill a still-running child. Descendant-held output cannot
extend the deadline or leave blocked reader threads behind.

Docker `Username`/`Secret` responses become existing in-memory Basic credentials,
including passwords containing colons. Both Basic registry challenges and bearer
token exchange use them. Responses with neither username nor secret mean no
credentials. Docker's exact standard "credentials not found in native keychain"
stdout message on nonzero exit also means no credentials; surrounding ASCII
whitespace is accepted.
Selected helpers never fall back to inline credentials or another file, even on
not-found results. Missing executables, invalid suffixes, malformed/oversized
responses and other failures return redacted errors. Helper stderr is bounded
and drained without retention or logging. JSON errors never retain offending
values in their source chain. `Username = "<token>"` still fails explicitly:
identity-token exchange remains a separate slice, not a registry access token.

Resolved credentials stay with registry upload receipts. Failed aborts retain
them for explicit cleanup retries, without rerunning a helper or rereading its
configuration. CLI contracts replace both the helper and its file after the
first invocation and prove authenticated abort still completes. Other contracts
cover precedence, all image command paths, signed verification, no-fallback
results, foreign challenges, admitted cache hits, synchronized real SIGINT/SIGTERM
cancellation, deadlines, child reaping and isolated repeated descriptor accounting.
No model, runtime, kernel, persistence schema, dependency manifests, lockfile,
Go source/test, existing acceptance script or script label changes.

Validation: `direnv exec . make rust-check lint-make` passes formatting, strict
Clippy, unchanged architecture laws, all userspace/CLI/store contracts, 34 OCI
unit tests, ten CLI credential contracts, 42 fake-kernel cases, all 74
discovered/selected native tests, rustdoc and Make checks. The native suite took
66.03 seconds on Linux 6.18.54 with the retained optimized aya-obj profile;
owned fixture cleanup passed. The normal gate remains independent of external
services.

All ten unchanged remote-image scripts pass against both Go (serial) and Rust
(32 slots), selecting `external=true,image=true` with default signature
verification enabled and a fresh Rust production TUF cache. The exact admitted
Rust image-mode corpus passes with another fresh TUF cache: 134 files / 188 leaf
cases, 214 script/case PASS records, no selected skips/failures, and every file
load forced through native Rust image publication/loading. Filenames match the
admitted manifest exactly. These acceptance lanes ran serially after the full
gate to respect the shared test-runner lock.

## OCI identity-token checkpoint (17 October 2026)

Docker/Podman file `identitytoken` and helper `Username = "<token>"` responses
now supply OAuth refresh credentials. A bearer challenge from the original
registry triggers the same refresh grant used by Go/ORAS: a form-encoded POST
to the validated realm with `grant_type=refresh_token`, `refresh_token`, service,
client ID `bpfman` and the requested repository/action scope. Opaque spaces and
reserved characters are encoded in the body, never interpolated into a URL or
authorization header. Refresh tokens are nonempty, bounded to 64 KiB of printable
ASCII, and redacted in diagnostics. Successful refresh responses require a usable
`access_token`; a distribution-only `token` is insufficient. Returned refresh
tokens are ignored, matching Go, without rewriting operator inputs.

Explicit flag/environment credentials still override discovery. Helpers keep
their existing precedence, and the first file remains the only selected store.
A direct `registrytoken` still bypasses the token service. File Basic fields can
coexist with an identity token: Basic challenges use complete username/password
credentials, while bearer challenges use the refresh grant. Incomplete Basic
fields do not prevent a refresh grant. Identity-only helper credentials cannot
answer Basic challenges. Failed exchanges never fall back to Basic, an inline
entry or another file. Token endpoints refuse redirects, unsafe realms fail
before credential transmission, and foreign response challenges fail before
discovery. Existing synchronous transport deadlines and caller cancellation apply.

Resolved refresh credentials stay with upload receipts. Compensation and explicit
cleanup retries exchange them for a new access token without rereading a removed
or changed credential file or rerunning a changed helper. Failed aborts and failed
cleanup exchanges retain their receipts for the next explicit pass. Tokens never
enter model/runtime/store requests, cache envelopes or program records. No new
dependencies, public credential constructors, architecture-law exceptions,
persistence/schema changes, Go changes or acceptance-script/label changes.

Five new OCI unit contracts cover token bounds and types, on-wire form encoding,
publication/inspection/cache policies, malformed/failed/oversized responses,
cancellation, unsafe realms/redirects and repeated cleanup after file removal.
Existing file/helper contracts now cover refresh decoding, credential precedence,
optional Basic fields and helper-token cleanup retries. Four new CLI contracts
exercise file/helper tokens across all image paths, explicit overrides, failed
grants without fallback, admitted cache hits after credentials change, redacted
trace output and synchronized SIGINT/SIGTERM during the exchange. Existing real
signature verification and poisoned-helper upload-abort contracts also exercise
identity credentials.

Validation: `direnv exec . make rust-check lint-make` passes formatting, strict
Clippy, unchanged architecture laws, all userspace/store/doc contracts, 39 OCI
unit tests, 14 CLI credential contracts, 42 fake-kernel cases and all 74
discovered/selected native tests. The final native suite took 63.44 seconds on
Linux 6.18.54 with the retained optimized aya-obj profile; owned fixture cleanup
passed. The gate remains independent of external services.

All ten unchanged remote-image scripts pass against both Go (serial) and Rust
(32 slots), selecting `external=true,image=true` with default signature
verification enabled and a fresh Rust production TUF cache. After the final
credential edge-case changes, the rebuilt Rust binary also passes that lane and
the exact forced-image corpus with another fresh TUF cache: 134 files / 188 leaf
cases, 214 script/case PASS records, no selected skips/failures, and every file
load forced through native image publication/loading. Selected filenames match
the admitted manifest exactly. Gate and acceptance lanes ran serially to respect
the shared script-runner lock.


## OCI explicit local trust-root checkpoint (17 October 2026)

The synchronous OCI adapter accepts an operator-selected Sigstore
`trusted_root.json` through
`SigningPolicy::with_trusted_root_file(PathBuf)`. Construction remains free of
I/O. A private payload-bearing selector chooses a deferred local file or the
existing production TUF cache; the last library builder selector wins. The CLI
accepts `[signing] trusted_root = "/path/to/trusted_root.json"`, overriding both
default/explicit TUF and bundled trust without discovering a trust-cache directory.
The setting applies to image verification and load admission; inspection and
publication do not use signing trust. Disabled image loads do not access it, while
`image verify` continues to force verification on.

`bpfman-fs` opens the operator-owned input read-only, nonblocking and CLOEXEC,
requires a regular opened descriptor and permits ordinary symlinks. Missing files,
directories and FIFOs fail without fallback. The adapter reads in bounded chunks,
limits total input to 1 MiB, retries EINTR on the same reader and checks caller
cancellation before and after reads and around validation. UTF-8 and JSON errors
are redacted. The selected v0.1 Sigstore bundle must contain Fulcio, Rekor and CT
material; the existing synchronous verifier validates keys, certificates and
validity windows before registry access. It is a trust-anchor bundle, not a PEM
file or TUF bootstrap. Operator input is never rewritten or imported into a managed
cache. Operator atomic replacement preserves opened descriptors across updates;
in-place concurrent file mutation is not an atomic input publication protocol.

One operation captures and validates its root bytes, then reuses those bytes
through verification and cache publication. Exact bytes, not the input path, bind
the existing policy identity. A formatting-only change therefore rejects `Never`
reuse without registry I/O. `IfNotPresent` verifies the recorded top-level digest
under the selected root before the existing generation-checked atomic update.
Invalid roots and failed signature revalidation preserve previous admission.
Default production TUF refresh and bundled behavior remain unchanged when no file
is selected. Local roots have no TUF metadata refresh or expiry protection; crypto
and historical signing-time checks still apply. Custom TUF mirrors/bootstrap roots,
OCI 1.1 discovery and alternate legacy Rekor lookup endpoints are separate work.

Five OCI contracts cover deferred selection, both builder orders, redacted invalid
material, input bounds and cancellation/EINTR, production versus staging trust,
failed and successful reopened-cache revalidation, equal-byte different-path policy
identity, and root changes after an operation captures its trust. The filesystem
contract rejects special/missing files and proves descriptor retention across
symlink-target replacement. Three CLI contracts use real public signed release
bytes and the already-vendored production trust bundle to exercise configuration
precedence, untrusted CA rejection, invalid-file admission, disabled load/inspection,
forced verification and cache reuse across independent processes. Existing real
SIGINT/SIGTERM signature-read contracts now cover both bundled and local roots,
including authenticated requests, child reaping and absence of runtime/cache state.
No Go source/tests, existing scripts/labels, dependencies, architecture laws,
runtime/kernel/store contracts or SQLite schema are changed.

Validation: `direnv exec . make rust-fmt-fix rust-check lint-make` passes on the
final source/test tree, including strict Clippy, unchanged architecture laws,
44 OCI unit contracts, six CLI trust contracts, four CLI signature contracts,
14 CLI credential contracts, userspace/store/doc checks and all 74 discovered /
selected native tests. The native suite took 62.32 s on Linux 6.18.54, retaining
aya-obj opt-level two, and owned fixture cleanup passed. Make checking and the
undefined-variable probes pass. Focused `rust-test-image` and `rust-lint` also pass.

Both binaries pass the ten unchanged remote-image files / ten leaf cases with
`external=true,image=true`, default signature verification enabled, Go serial and
Rust parallel, with a fresh Rust production TUF cache. The rebuilt Rust binary
also passes the exact admitted forced-image manifest: 134 files / 188 leaf cases,
214 script/case PASS records, no selected skips or failures, and every file load
forced through native Rust image publication/loading. That lane uses default
verification and a separate fresh production TUF cache. The full gate and these
acceptance lanes ran serially to respect the shared runner lock. Validation logs
are `/tmp/bpfman-local-root-rust-check-final.log`,
`/tmp/bpfman-local-root-remote-go.log`, `/tmp/bpfman-local-root-remote-rust.log`
and `/tmp/bpfman-local-root-image-corpus.log`; the orchestrator exited zero after
checking the selected filenames and leaf counts against the admitted manifest.

## Go parity scope and all-program inventory checkpoint (17 October 2026)

Cache eviction is deferred to separate design work. Go has no eviction code or
acceptance tests to port; an eviction command, automatic pruning and abandoned-stage
recovery require explicit policy and ownership decisions. They do not block Go
parity. Historical OCI checkpoints above retain their original pending-work notes;
this decision supersedes scheduling cache eviction as the next porting slice.

The next implemented parity slice is `program list --all` / `-a`. It joins one
complete store snapshot with a read-only kernel program-ID walk, preserving every
stored identity before filtering. Managed rows retain their records and exact
bpfman types, including records whose kernel objects are absent. A filtered managed
row cannot reappear as an unmanaged row. Kernel-only rows have null records, empty
managed links/application, and actual kernel names/types. The pure core projects
TC/TCX filters onto `schedcls`, probe variants onto `kprobe`, and fentry/fexit onto
`tracing` for kernel-only rows. Application filters exclude kernel-only rows;
unfiltered unknown kernel types remain visible. All results sort by program ID.

The model represents managed and kernel-only entries with payload-bearing enum
variants. A separate backend-independent `ProgramInventory` capability exposes
incremental IDs; the Aya adapter reuses the existing private read-only BPF ABI
boundary. Runtime checks cancellation before/after enumeration and observation,
rejects inconsistent identities/order, omits kernel objects disappearing during
the walk, and propagates other errors. It never acquires writer authority. The
combined store/kernel view is not an atomic snapshot. Existing managed summary
listing retains its unprivileged text/quiet behavior. `--all` observes the kernel
for text, quiet and JSON output; quiet takes precedence over JSON as before.
Attachment-state and metadata-selector CLI compatibility remain separate work.

Pure contracts cover identity-preserving joins, missing managed objects, application
selection, every fine-to-coarse type projection, unknown kernel types and ordering.
The stateful observation fake uses real SQLite to cover writer-held reads,
disappearance, denied/invalid observations, cancellation and invalid enumeration.
CLI contracts cover both flag spellings, output variants and nullability. The two
unchanged `TestProgramList_All.bpfman` and
`TestProgramList_AllTypeFilterKernelOnly.bpfman` scripts run against both Go and
Rust with SQLite in a new serial corpus batch in the normal native gate. No Go
source/tests, existing scripts/labels, dependencies, architecture laws or SQLite
schema change.

The userspace run also exposed an existing Rust credential-helper fixture race:
the successful helper could exit before the parent wrote its registry input.
That fixture now consumes input before returning credentials, preserving all
upload-abort/retry assertions and production helper behavior.

Validation: `direnv exec . make rust-fmt-fix rust-check lint-make` exits zero.
Formatting, strict Clippy, unchanged architecture laws, userspace/store/CLI
contracts, warnings-denied Rustdoc and Makefile checks pass. The native suite
discovers and selects all 75 tests, including both unchanged inventory scripts
against each implementation and the established acceptance corpus. It completes
in 65.81 s on Linux 6.18.54 with aya-obj opt-level two and successful owned tmpfs
fixture cleanup. The final gate log is
`/tmp/bpfman-list-all-rust-check-final2.log`. Earlier runs exposed new-test
compile/lint issues and the helper fixture race described above; these were
corrected without skipping or weakening checks.

## Attachment-state listing checkpoint (17 October 2026)

`program list --attached` and `--unattached` now match Go's active-link
selection. A stored kernel link ID is intent, not proof of attachment. A
program is attached when at least one of its stored links is observed in the
kernel; pending intent and stale links remain unattached even with a surviving
pin. A live kernel link still counts without its pin. Both filters exclude
unmanaged programs even with `--all`, combine with exact managed type and
application selection, and preserve program-ID order and text/quiet/JSON output.
Quiet output still takes precedence over JSON. Clap rejects both flags together
before runtime creation. Metadata and Kubernetes-style selectors remain pending.

The pure core owns the attachment selection over complete observations, separately
from metadata-only filtering. The runtime exposes a cancellable managed listing
operation using the existing generic store/link-reader and kernel observation
capabilities. It never acquires writer authority. Program, link and pin reads are
independent snapshots; the result does not promise an atomic view across adapters.
Missing kernel links are inactive, while denied, malformed or inconsistent
observations remain failures. Cancellation is checked before and after each link
and pin observation, including failed reads, and stops before another observation.
Default text/quiet listing remains store-only and unprivileged; either attachment
filter requires kernel observation privileges in every format.

Pure selection tests and the stateful fake with real SQLite cover missing kernel
programs, stale and pending intent, surviving and absent pins, unrelated links,
writer-held reads, disappearing links, observation failures and cancellation.
CLI contracts cover parsing, conflicts and rejection before runtime creation.
Two new shared acceptance files, `TestProgramList_AttachmentState.bpfman` and
`TestProgramList_AttachmentStateNetwork.bpfman`, exercise multiple tracepoint
links, stale intent after external unpinning, unmanaged exclusion, output modes,
combined filters and XDP/TC/TCX lifecycle transitions. They join the two unchanged
inventory files in the serial Go/Rust comparison batch in the normal native gate.
Existing Go source/tests, acceptance scripts/labels, dependencies, store contracts,
SQLite schema and architecture laws are unchanged.

Validation: `direnv exec . make rust-fmt-fix rust-check` exits zero. Formatting,
strict Clippy, unchanged architecture laws, userspace/store/fake/CLI contracts,
doctests, all 75 discovered native tests, owned-fixture cleanup and warnings-denied
Rustdoc pass. The four inventory/attachment-state scripts pass the same assertions
against Go and Rust with SQLite; both new scripts pass the shell checker and
canonical formatter. The native suite takes 65.03 seconds on Linux 6.18.54:
37.62 seconds corpus, 4.99 seconds serial SQLite lifetime tests, 22.03 seconds
parallel SQLite contracts and 0.38 seconds Go comparison. These timings retain the
workspace's existing `aya-obj` dependency optimization at level two. The full gate
log is `/tmp/bpfman-attachment-rust-check-final.log`.

## Program metadata selection checkpoint (17 October 2026)

`program list -m/--metadata-selector KEY=VALUE` and `-l/--selector` now select
stored program metadata with Go's rules. Exact pairs trim keys, preserve arbitrary
values (including empty strings and embedded equals signs), and use the last
value for repeated keys. A nonempty `--application` replaces the corresponding
exact metadata pair; an independent label selector remains conjunctive. An empty
application does not replace an explicit pair.

The pure core parses Kubernetes selector syntax and validates qualified label
keys, values and signed 64-bit numeric operands without new dependencies or I/O.
Equality, inequality, set membership, existence, absence and integer comparisons
follow the vendored Go Kubernetes implementation. Negative comparisons match
missing keys; equality with an empty value requires a present key. Set syntax
preserves empty entries, including `()`. Requirements combine with AND. Exact
metadata pairs deliberately do not impose Kubernetes label validation on arbitrary
stored metadata. Clap rejects malformed inputs before runtime/store creation.

Summary and full-record selection use the same pure metadata policy. A read-only
summary metadata accessor preserves unprivileged text/quiet listing and the
generic store contracts. All filters combine with managed program type and active
attachment selection. Any nonempty metadata selection excludes kernel-only rows
under `--all`, including negative conditions that would match an empty metadata
map. Empty/whitespace-only label selectors remain unrestricted. Results retain
ID ordering and existing text/quiet/JSON output. No writer lock, store schema,
kernel observation contract, external dependency or architecture law changes.

Pure tests cover syntax, validation boundaries, matching and identical selection
across summary, record and inventory views. Process contracts prove malformed
inputs create no runtime. The stateful kernel fake with real SQLite checks
persisted metadata while the writer is held, store-only selection despite kernel
failure, exclusion before kernel/link observation and selected observation errors.
The new shared `TestProgramList_MetadataSelectors.bpfman` joins the existing
inventory/attachment comparison batch, exercising exact pairs, application
precedence, selector operators, unmanaged exclusion, output modes and attachment
combinations against both Go and Rust. Existing Go source/tests and acceptance
scripts/labels remain unchanged. Link-list metadata and owning-program filtering
remain a subsequent slice; cache eviction stays deferred to separate design work.

Validation: `direnv exec . make rust-fmt-fix rust-check` exits zero. Formatting,
strict Clippy, unchanged architecture laws, userspace/store/fake/CLI contracts,
doctests, all 75 discovered native tests, owned-fixture cleanup and warnings-denied
Rustdoc pass. All five inventory/attachment/metadata scripts pass identical
assertions against Go and Rust with SQLite. The new script passes the shell
checker and canonical formatter. The native suite takes 67.81 seconds on Linux
6.18.54: 39.90 seconds corpus, 5.34 seconds serial SQLite lifetime tests, 22.17
seconds parallel SQLite contracts and 0.37 seconds Go comparison, retaining the
existing `aya-obj` dependency optimization at level two. Full gate log:
`/tmp/bpfman-selector-rust-check-complete.log`.


## Link-list selection checkpoint (17 October 2026)

`link list` now accepts `--program-id`, comma-separated or repeated `--kind`,
`-p/--program-type`, `--application`, repeatable `-m/--metadata-selector KEY=VALUE`
and `-q/--quiet`. Attachment kinds and owning-program types each form a union;
different filters combine with AND. Managed attachment kinds are derived from
stored intent, retaining entry/return and TC/TCX distinctions independently of
kernel taxonomy. Program-scoped metadata matches the owning program's load-time
labels, never the link's attach labels. Exact pairs retain raw values, including
empty strings and further equals signs, trim keys, and use the last repeated key.
A nonempty application overrides its exact metadata pair; an empty application
adds no scope. No Kubernetes selector flag is added to link listing because Go
has none.

Pure link selection joins stored summaries only when an owning-program scope is
supplied. An unscoped listing retains orphan intent; a scoped listing excludes
links whose owner is absent. Both pending and finalised records remain eligible,
without claiming kernel presence. Results are sorted by managed link ID, quiet
output takes precedence over JSON, and empty text/quiet output stays empty.
Returned records preserve link metadata and the existing JSON shape.

The generic runtime acquires no writer lock and performs no kernel inspection.
Each program and link read observes its own committed snapshot; the join does
not promise atomicity across them. Cancellation is checked before reads, between
them, after each observation (including failed observations), and after selection.
Read failures remain failures, without retries or empty-list substitution.
Malformed CLI filters are rejected before runtime/store creation. Store contracts,
SQLite schema 2, architecture boundaries and dependencies are unchanged.

Coverage includes pure joins and ordering, exact owner/type/kind composition,
entry/return and tracing kinds, orphan and pending intent, CLI admission, and
real-store fault/cancellation contracts under writer contention. The unchanged
`TestLinkMetadata_PersistAndFilter.bpfman` and new shared
`TestLinkList_Filters.bpfman` are explicitly selected against Go and Rust alongside
the five program-inventory scripts, without changing existing scripts or labels.
Cache eviction remains deferred design work outside parity.

Validation passed with `direnv exec . make rust-fmt-fix rust-check`: formatting,
strict Clippy, unchanged architecture laws, all userspace/core/store/CLI/fake
contracts and doctests, all 75 discovered native functions, and warnings-denied
Rustdoc. The inventory batch passed all seven shared scripts against both Go and
Rust (14 script passes), including both link-list scripts. The existing admitted
corpus and owned kernel-fixture cleanup passed. The new script also passed the
shell checker and canonical formatting check. No existing Go source, tests,
acceptance scripts or labels changed.

On Linux 6.18.54, with the existing `aya-obj` opt-level-two override, the complete
kernel suite took 65.73 seconds, including its script comparisons; all 75 tests
were selected. Remote-image and forced-image lanes were not rerun for this
store-only listing slice.


## Dispatcher CLI presentation checkpoint (17 October 2026)

Dispatcher list/get now supports text and JSON output for XDP, TC ingress and TC
egress. Text is the default, and bare `dispatcher` performs a listing with the
same `--type`, `--nsid`, `--ifindex` and output flags as `dispatcher list`.
List filters retain zero as the unfiltered namespace/interface sentinel.
Malformed types, formats and numeric inputs fail during Clap parsing before
runtime creation. Go has no dispatcher quiet flag; none is introduced.

Text summaries expose type, namespace/interface identity, revision, dispatcher
program ID, XDP kernel link ID or TC priority/hexadecimal filter handle, member
count and namespace path. Detail output exposes runtime identity and members in
execution-slot order, with function names, managed and kernel link IDs, priority
and decoded proceed-on actions. TC decodes bit zero as UNSPEC and bit 31 as
dispatcher-return; XDP uses its own ABI. Empty text listings are empty, while
JSON retains its existing summary wrapper and complete snapshot fields.
Presentation DTOs remain private to the front end, with XDP/TC runtime evidence
in separate enum variants. Validated domain snapshots already supply contiguous
execution order; rendering does not mutate stored membership.

The existing generic, lock-free store reads are reused without kernel
inspection or new writer authority. XDP and TC listings observe independent
committed snapshots, with no atomic join guarantee. Store contracts, SQLite
schema 2, runtime lifecycle, dependencies and architecture laws are unchanged.
The hidden Go dispatcher-delete command remains outside this presentation slice.

New shared `TestDispatcher_OutputAndFilters.bpfman` exercises three coexisting
namespaced dispatchers, zero-priority insertion, exact JSON/text member order,
every proceed-on action name, runtime identities, default/explicit listing,
combined filters and empty/missing results. It is explicitly selected against Go
and Rust alongside the unchanged XDP/TC zero-priority ordering and last-detach
lifecycle scripts in the inventory batch. Process contracts also cover empty
unprivileged reopening and malformed admission without runtime creation.
Existing Go code, tests, acceptance scripts and labels remain unchanged.

Validation: `direnv exec . make rust-fmt-fix rust-check` exits zero. Formatting,
strict Clippy, unchanged architecture laws, all userspace/store/fake/CLI contracts,
doctests, all 75 discovered native functions, owned-fixture cleanup and
warnings-denied Rustdoc pass. The expanded inventory batch passes 12 shared
scripts against each implementation (24 script passes), including the new
presentation script and four unchanged dispatcher ordering/lifecycle scripts.
The new script also passes the shell checker and canonical formatter.

Raw CLI JSON is compared for default versus explicit listing: the shell's typed
summary decoder omits TC priority, so its normalised objects cannot establish
raw-output equality. No shell decoder or existing assertion was changed.

On Linux 6.18.54 with the existing `aya-obj` opt-level-two override, the full
native suite takes 69.37 seconds: 41.83 seconds corpus, 5.16 seconds serial
SQLite lifetime contracts, 22.00 seconds parallel SQLite contracts and 0.35
seconds Go comparison. Gate log: `/tmp/bpfman-dispatcher-check-complete.log`.
Remote-image and forced-image lanes were not rerun for this presentation slice.


## Link CLI presentation checkpoint (18 October 2026)

Bare `link` now defaults to listing, accepting the same identity, kind,
owner-program, metadata, output and quiet flags as `link list`. Text listings
show managed and kernel link IDs, attachment kind, program ID, BPF function name
and a typed attachment summary. An application column appears only when a
visible link's owner has a nonempty application label. Missing owners retain
unscoped link intent and render `<none>` for the function; pending kernel IDs
also render `<none>`. Empty text and quiet listings remain empty.

Link get text now follows Go's Spec/Status layout, with fields ordered by label,
creation time at RFC3339 second precision, sorted metadata and typed family
fields. Network attachments expose namespace, interface, position, priority and
family-specific proceed-on actions; probes expose their entry/return selection,
target, optional PID and nonzero offsets; BTF tracing and LSM expose their
function or hook. Attach shares this renderer without the get-only owner name.
Existing program-detail attachment strings remain unchanged.

The CLI joins generic stored program summaries only for nonempty text listings
and text get. JSON and quiet output retain their existing shapes, precedence and
read paths. Owner-read failures propagate; text get fails when its owner is
absent, matching Go. Store reads bypass the writer lock and perform no added
kernel inspection. Link and owner snapshots remain independent and do not promise
an atomic join. Runtime/store contracts, SQLite schema 2, dependencies and
architecture laws are unchanged. Hidden link deletion remains separate work.

New shared `TestLink_Presentation.bpfman` exercises default/explicit list and get,
application-column visibility, function names, namespace and attachment summaries,
ordered detail labels, metadata, creation time, quiet-over-JSON, and empty output.
Its fixtures cover tracepoints, return kernel probes, named and offset-only user
probes, XDP, TC, TCX, fentry/fexit and LSM. It joins the explicitly selected Go/Rust
inventory batch alongside the unchanged link-filter and metadata scripts.
Process coverage checks malformed default-list admission and unprivileged
reopening while another writer holds the lock. The native CLI effect contract
also proves nonempty list/get text joins under writer contention; an output unit contract covers
pending orphan intent, absent observations and timestamp precision.

The shell's XDP/TC attach decoder omits creation timestamps, so the presentation
script compares creation text against raw get JSON rather than the normalised
attach value. The same assertions pass against both implementations without
changing the shell decoder or any existing acceptance contract.

The expanded process coverage exposed an existing immediate program-lifetime
assertion running concurrently with fork/exec fixtures. The unchanged
`sqlite_attached_unload_failures_and_cancellation` contract now runs in the
existing serial global lifetime stage: forked children can temporarily inherit
another thread's CLOEXEC BPF descriptors before exec. Its immediate absence,
partial-failure, cancellation and retry assertions are preserved; no polling,
sleeps or retries are added. Every discovered native test remains selected.

Validation: `direnv exec . make rust-fmt-fix rust-check` exits zero. Formatting,
strict Clippy, unchanged architecture laws, all userspace/store/fake/CLI contracts,
doctests, all 75 discovered native functions, owned-fixture cleanup and
warnings-denied Rustdoc pass. The inventory batch passes 13 shared scripts against
each implementation (26 script passes), including the new presentation script
and unchanged link-filter/metadata scripts. The new script also passes the shell
checker and canonical formatter; `rust/test-kernel.sh` passes ShellCheck after
quoting its existing exported thread count and naming unused uptime fields.
No existing Go source, tests, acceptance scripts or labels changed.

On Linux 6.18.54 with the existing `aya-obj` opt-level-two override, the full
native suite takes 69.66 seconds: 41.05 seconds corpus, 5.68 seconds serial
SQLite lifetime contracts, 22.54 seconds parallel SQLite contracts and 0.35
seconds Go comparison. Gate log: `/tmp/bpfman-link-check-complete.log`.
Remote-image and forced-image lanes were not rerun for this presentation slice.


## Attached-unload serial-test reassessment (18 October 2026)

Moving `sqlite_attached_unload_failures_and_cancellation` into the serial stage
preserved its assertions, but moved the entire failure/cancellation contract out
of concurrent execution to protect its final immediate program-ID assertion. A
serial pass alone did not establish the cause. The follow-up investigation ran
the unchanged lifetime test five times alone (five passes), alongside
`sqlite_cli_effect_boundaries` in one process (four passes, one failure), and
concurrently in separate processes (five passing pairs). These bounded runs
established a reproducer, rather than proving absence of other lifecycle bugs.

Temporary test-only diagnostics and syscall tracing then captured the actual
retaining process on Linux 6.18.54. In
`/tmp/bpfman-lifetime-holder-stack/attempt-21/`, the lifetime fixture owned program
1714826 and managed link 2 (kernel link 799793). Its thread 3698481 opened a live
link descriptor, FD 12, at timestamp 1792337591.047061. The concurrent CLI thread
3698482 cloned child 3698507 at .047224 while that descriptor was live. The
lifetime thread unlinked the pin and closed FD 12 at .047462; close returned in
four microseconds because the child still held a copy. Its program-ID query at
.056932 succeeded, triggering the unchanged immediate-absence assertion.

At that failure, child 3698507 was executing `timeout` for the other fixture's
program 1714831. Its captured kernel stack was:

```text
__wait_rcu_gp
synchronize_rcu_tasks_generic
perf_event_detach_bpf_prog
bpf_perf_link_release
bpf_link_free
bpf_link_release
__fput
task_work_run
ptrace_notify
bprm_execve
```

The child's successful execve began at .047502 and took 65.308 milliseconds.
CLOEXEC removed the inherited descriptor during exec, but its final release was
still waiting for the tracepoint grace period. This explains why an initial
`/proc/*/fdinfo` scan found no open holder: a descriptor can already be absent
from the table while its kernel file release is still running. The child's
captured stack, descriptor-copy interval and successful program query identify
the specific interference, rather than merely a possible fork mechanism.
The kernel removes the link ID before invoking the release callback, so link
ENOENT does not establish completion of that callback or program reclamation;
see Linux 6.18.54's
[`bpf_link_free`](https://github.com/gregkh/linux/blob/v6.18.54/kernel/bpf/syscall.c).

Go does not establish the same immediate-reclamation contract in the compared
checks. Its native tracepoint lifecycle checks managed inventory and Get failure
at the end of `e2e/e2e_test.go`. The unchanged shared
`TestTracepoint_UnloadAttached.bpfman` explicitly polls program and map absence
for up to two seconds at 50-millisecond intervals after unloading. Its shell
runner also starts a separate `bpfman-shell` process for each script. These are
observable test-contract and process-layout differences, not evidence of a
language-specific exemption from descriptor inheritance. No Go sources, scripts
or assertions were changed during the investigation.

The reproduced failure is explained by another fixture's inherited reference,
not an owned descriptor left in the unloading thread. A strict immediate-lifetime
control needs the no-external-holder premise. Serial execution supplies that
premise, but serializing the whole failure/cancellation contract is coarse. The
preferred follow-up is to retain concurrent lifecycle coverage with separate
fixture processes, or isolate only the strict lifetime control. This investigation
does not implement that harness redesign or weaken an absence assertion.
Temporary diagnostics are removed; raw traces, focused Make recipes and logs
remain under `/tmp/bpfman-lifetime-holder*` and
`/tmp/bpfman-link-lifetime-reassess*` for local review. The reproduced stack run
completed owned-fixture cleanup successfully.

After restoring the uninstrumented test source, `direnv exec . make rust-check`
exited zero: formatting, strict Clippy, architecture laws, all userspace/store/
fake/CLI contracts, doctests, all 75 discovered kernel functions, owned-fixture
cleanup and warnings-denied Rustdoc passed. The complete kernel stages took
67.24 seconds with the existing optimized `aya-obj` profile. Gate log:
`/tmp/bpfman-lifetime-investigation-check.log`. The only retained change from
this investigation is this documentation record; the committed scheduling
change remains in place pending a separately scoped harness correction.


## Native kernel process isolation (18 October 2026)

The complete native runner now executes every exact libtest case in a fresh
process. Its controller and fixed worker shells own only scheduling/logging
resources and never acquire BPF descriptors. Independent lifecycle tests,
including attached-unload failure/cancellation and the previously serial native
probe/TCX/tracing/LSM lifetime controls, return to the parallel pool. This removes
unrelated fixture descriptor inheritance while retaining concurrent execution.
The existing `BPFMAN_KERNEL_TEST_THREADS` environment knob bounds the process
pool to one, two, four or eight workers. Round-robin queues give each worker a
bounded sequence of independent case processes; nested forwarding concurrency
keeps its existing bound.

Only the XDP load/global program-inventory case remains in the serial native
stage: its enumeration opens foreign programs by ID, an interaction that process
isolation cannot prevent. Acceptance batches and the Go comparison also retain
their existing suite-lock serialization. Backend/stage order is unchanged.
Every discovered case must execute exactly once. A successful child must report
one passing test; empty and ignored selections fail, as do ordinary failures,
crashes and missing worker results. All workers in a stage are joined before
failure propagates or the next stage begins. Per-case logs are printed with
actual case PIDs and statuses. Signal handling terminates worker process groups,
reaps their case processes and joins workers before deleting runner-owned files.

This changes test isolation, not lifecycle expectations. No native test bodies,
immediate absence checks, fault/cancellation/retry sequences, explicit external
holder controls, capture windows, or production teardown code are changed. No
Go source, tests, acceptance scripts or labels change. Within-fixture threads and
explicit real-store concurrency contracts remain in place. The no-external-holder
premise of immediate lifetime checks is established by process boundaries rather
than depending on scheduling between unrelated fixture threads.

The rootless runner contracts cover complete exact selection and unique case
PIDs at every worker limit, actual concurrent execution through a handshake,
separate handle ownership, failure/crash/empty/ignored-result propagation,
completion of the current stage before failure, admission errors, and signal
termination/reaping. They run in the normal userspace gate before kernel tests.

Validation: the previously failing lifetime/CLI pair passed ten repetitions
through the new runner with two workers, using the unchanged real native test
functions. Each pair reports two distinct case PIDs, exactly two passes and
successful owned-fixture cleanup; logs are in `/tmp/bpfman-isolation-pair/`.
`direnv exec . make rust-check` exits zero. Formatting, strict Clippy, unchanged
architecture laws, all userspace/store/fake/CLI contracts and doctests, complete
native acceptance and warnings-denied Rustdoc pass. The complete runner reports
75 discovered and selected cases, 75 distinct case PIDs, no duplicate case names
and no failed statuses. All native lifecycle source files and existing acceptance
scripts remain unchanged. The scheduling contracts and ShellCheck also pass.

On Linux 6.18.54 with the existing `aya-obj` opt-level-two override, the complete
kernel stages take 66.37 seconds: corpus 39.44 seconds, global inventory 0.28,
63 isolated native cases on eight workers 26.26, and Go comparison 0.36. The
previous restored gate took 67.24 seconds with threaded/serial lifetime stages;
these are local samples, not a controlled benchmark. Gate log:
`/tmp/bpfman-process-isolation-check.log`. Remote-image and forced-image lanes
were not rerun for this runner-only change.


## Program CLI presentation checkpoint (18 October 2026)

Bare `program` now defaults to listing with the same type, application, metadata,
label selector, attachment-state, all-program and output flags as `program list`.
Both forms dispatch through the existing generic application read methods.
Malformed flags and combinations with explicit subcommands fail during Clap
parsing before runtime creation. Existing text/quiet inventory reads remain
unprivileged and lock-free; JSON, all-program and attachment-state observations
retain their existing kernel requirements. Quiet output retains precedence over
JSON. Runtime/store interfaces, SQLite schema 2 and lifecycle policy are unchanged.

The program text audit corrected attachment summaries inside Status/Links: return
probes use Go's return-probe prefixes, user probes use target/function syntax,
and XDP/TC/TCX include interface indices and positions. These summaries are separate
from the link-list presentation. Offsets remain available in link detail and JSON;
Go's program-detail summary does not include them. Text batch loads sort by
program ID and separate full detail blocks with one blank line. JSON retains its
existing batch order and wire shapes. Load times already come from the kernel
adapter at RFC3339 second precision; no timestamp conversion was needed.

New shared `TestProgram_Presentation.bpfman` checks default/explicit listing,
conditional application columns, complete managed link IDs, combined filters,
quiet-over-JSON and empty output. Program get text is checked against independent
JSON observations for source, metadata, kernel attributes, map fields and stats
availability, including ordered Spec/Status labels. A reverse-name batch checks
ID order, blank-line separation, sorted global bytes and reopened get equality
for Spec and scalar Status. Load and get observe maps at different times: Go get
also correlates stored map declarations, so their map subsections are not assumed
to be identical. Get map fields are checked against its independent JSON output.
Probe and namespaced XDP/TC/TCX fixtures check program-detail attachment summaries. The script is explicitly selected alongside the unchanged
inventory, link-filter/metadata and dispatcher scripts against both Go and Rust.

Process contracts cover unprivileged empty reopening while a writer holds the
lock, malformed default-list admission and conflicting subcommand flags. The
native CLI effect contract also exercises nonempty default/explicit/quiet program
lists and program get text under writer contention. Existing Go source, tests,
acceptance scripts and labels are unchanged.

Validation: `direnv exec . make rust-check` exits zero. Formatting, strict Clippy,
unchanged architecture laws, all userspace/store/fake/CLI contracts and doctests,
all 75 discovered native cases, owned-fixture cleanup and warnings-denied Rustdoc
pass. The inventory batch passes 14 shared scripts against each implementation
(28 script passes), including the new presentation script and unchanged inventory,
link-filter/metadata and dispatcher contracts. The new script passes the shell
checker and canonical formatter. No existing Go tests or acceptance assertions
were modified.

On Linux 6.18.54 with the existing `aya-obj` opt-level-two override, the native
suite takes 67.05 seconds. Every case runs once in its own process and reports
success. Gate log: `/tmp/bpfman-program-check.log`; focused Go/Rust inventory
log: `/tmp/bpfman-program-inventory.log`. Remote-image and forced-image lanes
were not rerun for this presentation slice.


## Program batch-unload checkpoint (18 October 2026)

`program unload` now accepts one or more IDs and `--ignore-missing`, matching
Go's batch mutation policy. All operands are parsed before runtime initialization.
The runtime acquires one writer scope and attempts each ID in input order,
including repeated IDs, while retaining the existing standalone and dispatcher
teardown interpreters. A failed program does not prevent an independent later
program from being attempted. This does not make the batch transactional:
completed destructive effects are not rolled back.

The CLI emits warnings, per-ID failures and the `N of M program(s) failed to
unload` summary only after releasing the writer. Success has no stdout.
Idempotent mode suppresses only a missing managed program record during admission;
missing attachments, invalid ownership evidence, store errors and failed cleanup
remain errors. A typed `is_program_missing` predicate distinguishes this from the
broader error category, which can also describe missing attachment observations.
The missing-program diagnostic includes Go's `does not exist` wording.

The generic `unload_many` and `unload_many_with_cancellation` methods return ordered
`UnloadOutcome` values with the original single-program report/error and consuming
cleanup receipts. Lock admission fails before any program starts. Cancellation
before a program's destructive boundary preserves its state; an admitted
teardown finishes that program's pass and later operands receive cancellation
without starting. The CLI preserves signal exit classification in batch summaries.
No store interfaces, persistence schema or kernel teardown policy change.

New shared `TestUnload_Batch.bpfman` checks malformed trailing operands before
mutation, mixed missing/attached operands, shared XDP dispatcher removal, duplicate
IDs, summary counts, empty successful output and repeated idempotent cleanup.
It and unchanged `TestUnload_IgnoreMissingIsIdempotent.bpfman` join the inventory
selection against both Go and Rust. Existing Go code, tests, script assertions
and labels are unchanged.

Generic real-store/stateful-kernel contracts cover independent progress after an
attached-program failure, retained error and warning receipts, explicit consuming
retries, preflight and destructive-boundary cancellation, writer contention and
cancelled admission. Process contracts cover ordered per-ID diagnostics, invalid
operands before runtime creation, ownership refusal even with `--ignore-missing`,
one continuous writer acquisition through telemetry, and SIGINT/SIGTERM while
waiting for a single-program or batch mutation lock.

Validation: `direnv exec . make rust-check` exits zero. Formatting, strict Clippy,
unchanged architecture laws, all userspace/store/stateful-kernel/CLI contracts,
doctests, all 75 discovered native kernel cases, owned-fixture cleanup and
warnings-denied Rustdoc pass. Each native case runs once in a distinct process.
The 16-script inventory selection passes unchanged assertions against Go and Rust
(32 script passes), including the unchanged idempotent-unload script and new
batch script. The new script passes the shell checker and canonical formatter.

On Linux 6.18.54 with the existing `aya-obj` opt-level-two override, the complete
kernel stages take 69.12 seconds. Gate log:
`/tmp/bpfman-batch-unload-check.log`; focused Go/Rust comparison log:
`/tmp/bpfman-batch-unload-inventory.log`. Remote-image and forced-image lanes were
not rerun for this CLI slice.


## Link batch-detach checkpoint (18 October 2026)

`link detach` accepts one or more IDs and `--ignore-missing`, following Go's
ordered batch mutation policy. Clap parses every operand before runtime setup.
The generic runtime holds one writer scope for all operands, including duplicates,
and selects each attachment family inside that scope. Standalone, XDP and legacy
TC teardown reuse their existing interpreters. Each operand observes the latest
stored intent, including dispatcher revisions published by earlier operands.
A per-ID failure does not prevent later attempts; programs remain loaded.

The CLI renders per-link failures and `N of M link(s) failed to detach` only after
releasing the writer. It completes all teardown before attempting diagnostics,
so a failed stderr destination cannot skip later operands. Idempotent mode
suppresses only an absent managed link at initial selection. The typed missing
link cause is separate from generic missing-program/link observations: read
failures, missing dispatcher evidence, changed pin identity and failed cleanup
remain errors. Successful commands have empty stdout and stderr.

`DetachOutcome` retains typed `DetachReport` or `DetachError` variants for the
original family. Failure variants retain consuming standalone, XDP or TC retry
ownership without flattening receipts into strings. Lock admission errors start
no operand. Cancellation during selection or preflight preserves state; admitted
destructive teardown retains its existing completion/compensation boundaries.
Later operands receive cancellation without starting. Batch summaries retain the
CLI's signal exit classification. No store interface, schema or kernel teardown
policy changes.

New shared `TestDetach_Batch.bpfman` covers malformed trailing operands before
mutation, missing IDs around tracepoint/XDP/TC links, shared dispatcher survivor
and last-member removal, preservation of loaded programs, duplicate operands,
error counts and silent repeated idempotent cleanup. It and unchanged
`TestDetach_IgnoreMissingIsIdempotent.bpfman` join the inventory comparison against
both Go and Rust. Existing Go code, tests, script assertions and labels remain
unchanged.

Generic real-store/stateful-kernel contracts cover read failures that must not be
suppressed, independent progress after standalone and dispatcher failures,
consuming cleanup retries through a reopened application, cancellation before and
after destructive admission, and contended/cancelled writer admission. CLI
contracts cover operand parsing, ordered diagnostics, one writer acquisition,
real SIGINT/SIGTERM lock waits, invalid pin refusal with `--ignore-missing`, and
all cleanup completing before a diagnostic destination fails.

Validation: `direnv exec . make rust-check` exits zero. Formatting, strict Clippy,
unchanged architecture laws, all userspace/store/stateful-kernel/CLI contracts,
doctests, all 75 discovered native kernel cases, owned-fixture cleanup and
warnings-denied Rustdoc pass. Every native case runs once in a distinct process.
The inventory selection checks all 18 shared scripts against both Go and Rust
(36 script passes), including unchanged idempotent detach/unload, link filters,
metadata and presentation scripts. The new batch script passes the shell checker
and canonical formatter.

On Linux 6.18.54 with the existing `aya-obj` opt-level-two override, the complete
kernel stages take 69.88 seconds. Gate log:
`/tmp/bpfman-batch-detach-final-check.log`. Remote-image and forced-image lanes
were not rerun for this CLI slice. No existing acceptance assertion, script label,
architecture law or scheduling isolation was weakened.


## Cascading program/link deletion checkpoint (18 October 2026)

The hidden Go `program delete` and `link delete` commands now have Rust
counterparts. `program delete ID... [-r/--recursive]` detaches each program's
links before unloading it. Selected shared-map dependants run before their owners
regardless of argument order; recursive mode adds unnamed dependants.
`program delete --all` selects every managed program. Non-recursive deletion of
an owner alone preserves unnamed dependants and the durable map set they use.
A pure core function supplies stable explicit-target ordering, including Go's
relationship-dependent deduplication policy.

`link delete ID... [-r/--recursive]` detaches each link and unloads its owner
only when no managed links remain. Recursive orphan deletion includes unnamed
shared-map dependants and their attachments. Successful removals are remembered
within the batch: an explicitly repeated or recursively removed target succeeds
as a later operand. A target absent before the batch remains an error. These
commands intentionally have no `--ignore-missing` flag, matching Go.

Selection, relationship observation, detach, orphan detection and unload share
one cancellable runtime writer scope through generic store interfaces. Even
`--all` selection happens after writer admission, rather than capturing targets
before the lock. There is no store-interface, SQLite schema-2, kernel teardown,
or cache policy change. Hidden dispatcher record deletion remains separate.

`DeleteOutcome` retains completed typed `DeleteProgress` steps and a typed
`DeleteError`, including all work on unnamed dependants. Steps retain original
family-specific detach and unload reports; failures retain their consuming retry
ownership. Callers can use the existing explicit cleanup methods after reopening.
An overlapping failed resource is blocked for the rest of the batch rather than
being retried implicitly while its original receipt remains outstanding. This
extends the established ownership discipline to cascades; independent targets
still get their attempt. Successful unload warnings remain retained reports.
Cancellation prevents the next underlying teardown from starting; an admitted
interpreter finishes its existing destructive pass. Completed effects are not
rolled back. The CLI releases the writer before emitting warnings, per-target
errors and batch summaries, preserving signal exit classification and empty
successful output.

Unchanged `TestProgramDelete_SharedMapOrdering` and
`TestProgramDelete_SharedMapFanOut` join the Go/Rust inventory comparison.
New shared `TestProgramDelete_Batch` covers malformed/conflicting operands before
mutation, missing IDs around attached tracepoint/XDP/TC programs, duplicate
operands and complete dispatcher removal. New shared `TestLinkDelete_Cascade`
covers multi-link owner survival, last-link unload, duplicate and missing
operands, non-recursive map-set survival and recursive removal of attached
unnamed dependants. Existing Go source, tests, acceptance assertions and labels
are unchanged.

Generic real-store/stateful-kernel contracts cover dependency order, unnamed
selection, partial cascades, failed orphan unload, independent progress,
overlapping failures, retained warnings and consuming retries after reopen.
Cancellation tests exercise both commands during observation, detach and program
teardown. Store observation failure and cancelled selection perform no kernel
effects. CLI contracts cover parsing before initialization, hidden help, ordered
missing-target diagnostics, silent empty `--all`, one continuous writer scope
and real SIGINT/SIGTERM waits. Native CLI contracts check that failed stderr
delivery cannot skip a later valid deletion in either command.

The full gate also exposed an existing native LSM fixture collision. Its BPF
program compares only eight comm bytes, while libtest's
`sqlite_lsm_native_link_recovery` and `sqlite_lifecycle_store_failures` threads
share the `sqlite_l` prefix even in different case processes. A parallel peer's
file-permission event could therefore violate the exact `before + 1` assertion.
The LSM case now runs on a standard Rust thread named with its worker PID as
eight hex digits. A synchronized peer using the old colliding prefix is created
before hook attachment and fires a read during the measurement; the counter must
remain unchanged by that peer. A temporary old-prefix control fails at this new
peer-exclusion assertion with exactly one extra count, proving the isolation
boundary. The unique-marker case passes. Original traffic/quiescence assertions,
Go fixtures and scripts, and parallel case scheduling remain unchanged. Control
log: `/tmp/bpfman-delete-lsm-collision-control.log`; focused passing log:
`/tmp/bpfman-delete-lsm-focused.log`.

Validation: `direnv exec . make rust-check` exits zero. Formatting, strict
Clippy, unchanged architecture laws, all userspace/store/stateful-kernel/CLI
contracts, doctests, all 75 native kernel cases, owned-fixture cleanup and
warnings-denied Rustdoc pass. Each native case runs once in a distinct process;
the LSM regression remains in the eight-worker stage. The 22-script inventory
selection passes identical assertions against Go and Rust (44 script passes),
including both unchanged shared-map delete scripts and both new deletion scripts.
The new scripts pass the shell checker and canonical formatter. No existing
acceptance assertion, script label, architecture law or scheduling isolation was
weakened.

On Linux 6.18.54 with the existing `aya-obj` opt-level-two override, the complete
native stages take 71.64 seconds. Final gate log:
`/tmp/bpfman-delete-complete-check.log`; focused Go/Rust comparison log:
`/tmp/bpfman-delete-comparison.log`. Remote-image and forced-image lanes were not
rerun for this CLI slice.


## Administrative dispatcher record deletion checkpoint (18 October 2026)

The hidden Go `dispatcher delete TYPE NSID IFINDEX` command now has a Rust
counterpart for XDP, TC ingress and TC egress. It removes the dispatcher header
and all extension-link records at the complete attachment-point key in one store
transaction. Loaded programs and map relationships survive. Kernel attachments,
filter/qdisc state, managed pins and TC ownership evidence also survive: this
administrative command forgets intent rather than tearing down the attachment.
Ordinary teardown cannot rediscover the forgotten resources from these records.

A payload-bearing `DispatcherKey` selects XDP or directed TC. A narrow generic
`DispatcherStore` contract keeps administrative deletion separate from the
existing conditional lifecycle deletion methods, whose kernel/filesystem
prerequisites remain intact. Runtime deletion holds one cancellable writer scope,
validates the active store, and invokes one atomic mutation. Missing dispatchers
return false to generic callers and an error to the CLI. Absence and failure leave
all records unchanged, including orphan member records without a dispatcher
header. No decoding of kernel/pin observations is required to forget stored intent.
SQLite retains schema 2 and private prepared statements. No adapter dependencies
or SQL escape into the runtime or generic scenarios.

Cancellation before mutation preserves state; an admitted mutation decides its
own outcome even when the cancellation token fires during the store call. There
are no cross-adapter effects, compensation, or new cleanup receipts. Diagnostics
are emitted after writer release. Read commands retain their existing lock-free
store observations.

New shared `TestDispatcher_DeleteRecords` exercises two members per hook, missing
namespace/interface keys, malformed operands before mutation, empty successful
output, repeated missing targets, member absence, independent hook survival,
unchanged native pins and continuing traffic. The script explicitly releases
only its captured fixture pins and empty revision directories during cleanup;
it does not imply cleanup authority in the command. Existing Go source, tests,
acceptance scripts and labels remain unchanged.

Private adapter tests cover the full namespace/interface/hook key, multi-member
atomic deletion, empty headers, orphan members, and rollback after both rejected
and ignored base-link/detail/header deletions. Generic real-store/fake-kernel
contracts cover store failure, cancellation before mutation, an admitted commit
winning over cancellation, persistent absence after reopening, and no kernel
operations. They restore original singleton intent through store contracts solely
to perform ordinary fixture cleanup. Native contracts do the same for XDP and both
TC hooks after proving exact three-packet counter increments, unchanged filters,
native extension identities and managed artifacts before and after CLI deletion.
CLI tests cover typed admission before runtime creation, hidden help, missing
keys, a continuous writer scope, and real SIGINT/SIGTERM lock-wait cancellation.

Validation: `direnv exec . make rust-check` exits zero. Formatting, strict
Clippy, unchanged architecture laws, all userspace/store/CLI/stateful-kernel
contracts, doctests, all 76 native cases, fixture cleanup and warnings-denied
Rustdoc pass. All 76 native cases ran once in 76 distinct processes; the new
traffic case remains in the eight-worker stage. The 23-script inventory selection
passes identical assertions against Go and Rust (46 script passes), including
the new administrative deletion script and unchanged dispatcher presentation,
ordering and lifecycle scripts. The new script passes the shell checker and
canonical formatter. Existing assertions, script labels and scheduling isolation
are unchanged. Remote-image and forced-image lanes were not rerun for this
record-only CLI slice.

On Linux 6.18.54 with the existing `aya-obj` opt-level-two override, native stages
take 73.50 seconds: corpus 46.91, global inventory 0.23, eight-worker SQLite
contracts 25.93 and Go compatibility 0.39. Complete gate log:
`/tmp/bpfman-dispatcher-complete-check.log`; successful Go/Rust comparison log:
`/tmp/bpfman-dispatcher-comparison.log`.


## Non-server CLI compatibility checkpoint (18 October 2026)

The CLI pass covers all 29 current non-server Go command leaves, including hidden
commands, plus root global options. The user explicitly deferred `serve` and the
operator `--csi-support` startup form until after gRPC support. These have no
success-shaped stubs. SQLite remains implicit, generic store/runtime interfaces
remain intact, and the database stays at schema 2.

| Surface | Compatibility and evidence |
| --- | --- |
| Root | Go's config, log, runtime/cache directory and lock-timeout flags and environment bindings; global options accepted at every command depth; help stays Clap-owned |
| `version` | Rootless build metadata with the same Make stamping inputs, truthful Rust compiler/platform, optional image attestation, no runtime/cache/kernel initialization |
| `program load [file] PATH` | Implicit file source, repeated independent selections, repeated scalar options, private-map owner zero, ignored unused non-tracing target components, existing metadata/globals/application and batch text/JSON |
| `program load image IMAGE` | Existing OCI/auth/policy lifecycle; Go's case/whitespace pull-policy vocabulary and shared selection/options |
| `program get`, `get program` | One implementation, existing typed observations and text/JSON presentation, lock-free reads |
| `program list`, bare `program` | Existing unmanaged/attachment/type/application/metadata/selector filters, quiet and JSON, explicit false boolean values |
| `program unload`, hidden `program delete` | Existing ordered batches, ignore-missing/cascading/recursive/all behavior under one writer; boolean-value conflicts validated before configuration or I/O |
| `link attach` | All nine Go attachment verbs; `-n` namespace option; normalized enum/action values; Go numeric option notation; typed mismatch diagnostics name the actual program kind |
| `link get`, `get link` | One implementation, preserved text/JSON details and lock-free observations |
| `link list`, bare `link` | Existing owner/kind/type/application/metadata filters and quiet/JSON behavior; normalized type/kind values |
| `link detach`, hidden `link delete` | Existing ordered batches, ignore-missing, cascading and recursive behavior; explicit boolean values |
| Hidden `dispatcher list/get/delete`, bare `dispatcher` | Existing snapshots/filters/text/JSON and record-only deletion; normalized type and namespace/interface numeric notation |
| Four `image` tools | Existing build, generate-build-args, inspect and verify behavior; all Go options covered by automatic command/flag comparison |

New `cli_compatibility` process contracts discover Go's visible command leaves
from its help, explicitly inventory hidden leaves, and compare every long/short
flag and visible alias. They also check version metadata, logging grammar and
environment precedence, global configuration validation, and global options
between command groups and children. The validation uses Clap's command metadata
and value sources: explicit local parent options still conflict with a child,
while inherited global options do not. Conditional boolean conflicts inspect
actual values, allowing `--all=false` with explicit delete IDs and both attachment
filters explicitly false. These argument-scope and boolean checks run before signals, configuration,
telemetry files or runtime effects.

Global `--log` / `BPFMAN_LOG` accepts Go's base/component grammar and level aliases.
The CLI flag overrides the environment and either overrides the Rust-specific
`RUST_LOG` extension. Component names map to Rust targets. Configuration selects
text/JSON formatting and is validated for every tool command, including version
and image tools. Ordinary instrumented error returns are rendered once by the
front end; explicit telemetry retains nested error events. Existing HTTP TRACE
redaction ceilings remain enforced across stderr and timeline sinks. Nonprivileged
process contracts select an explicit empty configuration fixture rather than
relying on the host's protected `/etc/bpfman` settings; Go tests are unchanged.

The new shared `TestCLI_Compatibility` proves actual implicit loading, repeated
selection identity, zero map-owner behavior, metadata/application precedence,
get-alias text/JSON equivalence, scalar/boolean parsing, normalized filters and
network options, maximum usable priority, TCX reopened rank and cleanup against
both binaries. It remains parallel and uses the normal runner's fixtures.
TCX attach output matches Go's initial zero position; subsequent get/list derive
the final managed rank. This is an output projection, not a store mutation.

An audit control established that Go accepts priorities above `2147483647` at
argument validation but cannot scan them from SQLite's signed-32-bit detail rows;
subsequent get/detach/unload fails. The attempted 64-bit Rust expansion was removed.
Rust retains the usable range and refuses larger values before effects. This pass
also preserves existing typed rejection of zero attachment/get/delete identities
and unrepresentable kernel inputs, implementation-specific diagnostic chains, and Clap help. Therefore
command/flag coverage is complete for the agreed non-server surface; it is not a
claim of byte-identical parser diagnostics or every underlying kernel capability.
Shared map-of-maps and other capability work remain separately tracked in Phase 4.

The complete shared non-external corpus was selected explicitly with
`!external,!rust-only`, without changing existing scripts or labels, and run
through both file and image loading. Remote image acceptance uses the `external`
selector and enables signature verification. Go's verified remote lane is serial
because its TUF cache is shared; Rust retains parallel scheduling. An initial Go
remote run exposed an unrelated host pass/GPG credential-helper failure. Both
implementations subsequently use the same task-owned empty Docker/auth fixture,
without changing operator files, remote scripts or verification policy.


Validation: the final `direnv exec . make rust-check` exits zero. Formatting,
strict Clippy, unchanged architecture laws, all userspace/store/fake/CLI
contracts, doctests, all 76 native cases, owned-fixture cleanup and
warnings-denied Rustdoc pass. Every native case runs once in a distinct process;
independent cases remain in the eight-worker pool. The permanent shared CLI
comparison expands from 23 to 38 scripts: the new compatibility scenario and
14 previously unselected existing scenarios join it, producing 76 identical
Go/Rust script passes. The broader gate's admitted and focused selections are
preserved. The new script passes the shell checker and exact canonical formatter.
No existing Go source, test, acceptance script, label, architecture assertion or
parallel isolation rule is changed. `.envrc` is untouched.

The full shared non-external selector passes all 143 selected scripts against
Rust in both file and forced-image modes, with
`BPFMAN_E2E_CLSACT_RECLAIM=true` explicitly enabling the existing capability guard.
Both implementations also pass all ten selected external scripts with signature
verification enabled and the same task-owned empty credential fixture. Logs:
`/tmp/bpfman-cli-verified-rust-file.log`, `/tmp/bpfman-cli-verified-rust-image.log`,
`/tmp/bpfman-cli-verified-remote-go.log` and
`/tmp/bpfman-cli-verified-remote-rust.log`.

Go's broader file/image runs each report 141 passes, one production-policy skip
(the existing clsact-reclaim guard), and one residue-check failure:
`TestTC_RejectsAttachOverForeignIngressQdisc` leaves empty ingress/egress dispatcher
directories after the expected rejected attaches. Its script assertions complete,
but the unchanged isolated-runtime harness correctly refuses the leftover
artifacts. Rust passes that script, including residue checks. This Go defect is
recorded rather than changing its implementation, weakening cleanup checks,
relabeling the script, or claiming that the broad Go run is green. The new
permanent shared comparison admits the other previously uncovered scripts that
pass both implementations. Go audit logs: `/tmp/bpfman-cli-all-go.log` and
`/tmp/bpfman-cli-go-image.log`.

Final gate log: `/tmp/bpfman-cli-release-check.log`. On Linux 6.18.54 with the
existing `aya-obj` opt-level-two override, the complete native stages take
93.72 seconds. Earlier focused gate and corpus runs remain in
`/tmp/bpfman-cli-rust-check.log` and `/tmp/bpfman-cli-focused-complete.log`;
only the final gate log above is the definitive complete-gate result.


The final boundary audit also aligns Go's zero-ID cleanup sentinel: unload and
detach accept zero operands, report them as absent in input order, and suppress
only those absence failures with `--ignore-missing`. Positive operands still use
the original generic runtime batch operation under one cancellable writer scope.
An all-zero batch also takes that scope, so ignore-missing cannot swallow lock
admission errors or cancellation. A zero `link list --program-id` filter returns an empty result after the
ordinary snapshot read and validation. Nonzero domain identities and all store/kernel
interfaces remain unchanged. Shared Go/Rust acceptance covers zero-only/missing
and zero-before-real teardown; process contracts retain every original missing-ID
assertion while adding zero operands, and real SIGINT/SIGTERM tests cover all-zero
lock waits.


Scalar parsing also follows Go's decimal resource-ID grammar (no leading signs),
base-zero numeric options, and complete boolean vocabulary. Lock timeouts use a
small private parser for Go duration units, fractional precision and signed bounds;
nonpositive values mean unbounded acquisition, matching Go's lock runner. This
covers leading fractions, sub-nanosecond truncation and both microsecond symbols.
Real all-zero lock-wait signal contracts additionally select a negative timeout.
Differential version-command checks validate the duration grammar against Go;
shared lifecycle checks use noncanonical boolean spellings. The unused humantime
dependency is removed via `make rust-lock RUST_LOCK_ARGS='--offline --workspace'`;
no other locked dependency version changes. File source paths trim surrounding
whitespace as Go does, while native non-UTF-8 input remains preserved until the
existing persistence boundary rejects it. Explicit registry-auth decoding accepts
CR/LF inside base64 as Go's decoder does, without relaxing other whitespace,
credential bounds or diagnostic redaction.


## Library gRPC compatibility checkpoint (19 October 2026)

The 10 November operator comparison exposed a load-attribution gap: Go's
management Load records owner `bpfman`, while Rust omitted that column entirely.
The frontend now supplies the same label through a generic runtime load owner
and the existing schema-2 owner column. CLI loads retain Go's unassigned default;
no existing rows are rewritten. File/image batch regressions reproduced the empty
owner before the fix and verify persistence through reopened stores. The native
wire comparison also checks Go and Rust CLI views of both servers' attribution.

The seven existing bpfman.v1 RPCs are implemented in `bpfman-api`, with prost
messages generated from the unchanged shared protobuf in `bpfman-proto`.
Runtime operations and stores remain generic; frontend normal dependencies
cannot reach Aya, SQLite or an async runtime. The composition root supplies
image policy and ELF inspection. All nine attachment oneof variants dispatch
through existing native lifecycle operations. Operator actual-type metadata
preserves entry/return probe selection despite the older wire enum.

The synchronous grpcuds 0.1.0 transport uses bundled nghttp2, separate mutation
and read queues, bounded operation workers, per-call cancellation and joined
shutdown. Reserved readers remain available with every mutation worker waiting
on the flock. No Tokio, async/await or synchronous wrapper around an async
library is introduced. For Go's deadline-only writer wait semantics the host
constructs `Bpfman` with a zero lock budget. The pinned transport observes client
reset/disconnect lazily after a queued operation bounces; the monitor probes
with the unchanged queue policy every 20 ms, without emitting a message, and
also checks the captured client deadline. Cancellation contracts wait for the
server's actual writer descriptor to close before releasing the external lock.
Fresh socket binding in a private fixture directory is the current host scope;
production socket ownership/permissions/replacement is part of `serve`.

Go response projection is preserved rather than inferred from protobuf comments.
List returns live managed records, ignores `bpfman_programs_only` and omits
links/GPL. Get supplies links/GPL; both omit the JIT flag, memlock and verified
instruction count that Load populates, while retaining translated/JIT byte sizes. Load echoes its bytecode source and omits map-owner ID even for a genuine
map join; Get/List expose the durable handle. The shared client checks the
actual map membership and Get's owner in addition to Load's omission. The Go
service ignores attachment metadata/position and the kprobe container selector;
this frontend does likewise. Request validation, cancellation and typed runtime
causes map to gRPC statuses. Map-owner absence and attachment-family mismatches
are explicit runtime identities, never parsed diagnostic text. Concrete kernel
adapters classify absent tracepoints/interfaces before their causes are erased
by the confined filesystem boundary.

RPC failures retain outstanding compensation/unload ownership inside the
service; explicit retry performs one pass and retains admission failures.
Userspace fault tests cross forward failure with cleanup failure, cancelled
retry admission and successful retry, using the stateful kernel and real SQLite.
The service also preserves warning-only unload cleanup receipts.

The new stock Go protobuf client runs unchanged against the Rust library test
host and the Go daemon. It exercises Load/Unload/Attach/Detach/List/Get/
PullBytecode, all native families and return probes, explicit map sharing,
local registry pulls and cached image loads, concurrent callers, saturated
writers, independent reads, deadline/reset cancellation, and request/response
status contracts. A real retained-link descriptor validates the /proc FD matcher
before trusting the daemon's empty FD table; native link absence is checked
immediately at Detach return. Rust additionally stops and reconstructs its host
before reading and unloading a pinned attachment. The native case remains in
the parallel, process-isolated suite. The shared registry fixture gained valid
manifest media types, digest headers and HEAD responses; no existing Go test or
`.bpfman` acceptance contract is modified.

`make rust-test-grpc` is the focused native gate and `make rust-check` retains
all architecture, userspace, shared script, kernel, lint and documentation gates.
The new transport needs CMake/libclang; the Nix shell supplies CMake and the
bindgen setup hook without editing `.envrc`. The new lockfile adds the transport
and protobuf closures without changing existing locked package versions.

Next: wire the public `serve` command and its configuration/helper/signal/socket
policy, then run the unchanged `e2e/grpc` lifecycle/concurrency launcher suite.
CSI and operator `--csi-support` follow after that. Full daemon readiness and
packaging/cutover are not claimed by this library-only checkpoint.

Final validation: `direnv exec . make rust-check` exits zero. All 77 native
cases and residue checks pass, including `sqlite_grpc_wire_contract` in the
existing eight-process parallel pool; no test placement, scheduler, assertions
or acceptance labels change. The native stages take 93.23 seconds on Linux
6.18.54 with the existing aya-obj opt-level-two override. The focused shared
Go/Rust client also passes, including its descriptor self-control and immediate
link-release assertions. New-client golangci-lint reports zero issues, and
`make lint-make` passes. Definitive gate log: `/tmp/bpfman-grpc-check2.log`;
focused log: `/tmp/bpfman-grpc-test9.log`.

## Daemon serve composition (19 October 2026)

The hidden `serve` command now composes the generic synchronous gRPC frontend
with the production Aya adapter, implicit SQLite backend, OCI/signing policy,
configuration and the single-threaded namespace helper. `--socket-path` and
`BPFMAN_SOCKET_PATH` use Go's default `/run/bpfman-sock/bpfman.sock`; an explicitly
empty override selects `<runtime>/sock/bpfman.sock`. XDP mode is resolved from
configuration for each requested interface. The helper receives the operation's
cancellation flag as well as daemon shutdown, preserving parent writer ownership,
descriptor handoff and child reaping. Cancelling one RPC never cancels the daemon.

Startup and image/cache operations retain the configured lock budget. RPC program
mutations wait for the caller's deadline/cancellation rather than inheriting that
startup budget. SIGINT/SIGTERM stop acceptance, cancel outstanding requests and
join operation workers through their compensation/destructive boundaries. Durable
programs and links survive shutdown. Unresolved lifecycle and image cleanup stays
owned during serving and is reported as shutdown failure; there is no automatic
retry or persistent recovery queue.

Endpoint authority uses a separate lifetime lock in a private `0700` staging
directory beside the requested socket, owned by the daemon user and independent
of the program writer lock.
The transport binds through an opened staging descriptor; publication chmods the
captured socket inode to `0660` and atomically renames it to the endpoint. Its
underlying listener's unconditional unlink-on-drop only addresses the private
staging name. Typed, descriptor-relative cleanup removes only the captured
published inode. A stale socket is reclaimed only after ECONNREFUSED; live
listeners, files, directories, symlinks, inaccessible entries and replaced
endpoints are preserved. Private directories and lock inodes remain for reuse.
As elsewhere, opened-directory confinement and cooperative locks do not sandbox
privileged processes replacing directory entries. Endpoint parents cannot be
filesystem root or contain symlinks.

The daemon has eight mutation workers, two independent read workers, and bounded
512-entry queues. Teardown is selected before new acquisition work: an admission
FIFO can otherwise put an entire attach burst ahead of the matching detaches and
exhaust the kernel's per-function trampoline capacity. This scheduling policy
changes neither writer authority nor operation results and performs no retries.

`make rust-test-serve` runs process contracts and the production native cases.
The unchanged `e2e/grpc` launcher exercises the real Rust executable at its default
32 goroutines per each of nine program families, four iterations, retaining all
FD self-controls, immediate link-release assertions and quiescence checks. The
shared stock-Go client additionally exercises the production host's seven RPCs,
image/cache policy, cancellation, read progress with saturated writers and durable
attachment cleanup after shutdown/reopen. The stock launcher gets its own mount namespace and owned temporary parent so
its bpffs mounts are reclaimed without changing the Go harness. New native
cases remain in the normal eight-process pool. Existing Go tests, scripts and kernel scheduling are unchanged.

CSI and the operator's `--csi-support` startup form are covered in the following section.

Final validation: `direnv exec . make rust-check` exits zero, including all
79 discovered/selected native cases and both fixture residue checks. The unchanged
gRPC launcher passes at its default load, and production restart, cancellation,
strict unsigned-image refusal and foreign staging-owner refusal pass. Native
stages take 222.86 seconds on Linux 6.18.54 with the existing aya-obj opt-level-two
override, including the added full-load daemon case. `make lint-make` passes.
Definitive gate log: `/tmp/bpfman-serve-check3.log`; Makefile lint log:
`/tmp/bpfman-serve-make-lint.log`. Existing Go tests, acceptance scripts and
kernel-runner placement/assertions remain unchanged.

## CSI daemon integration (19 October 2026)

The daemon now supports `serve --csi-support` and the operator's leading
`--csi-support` invocation, using the existing synchronous transport. The
`bpfman-api` frontend contains CSI Identity and Node wire conversion alongside
bpfman.v1; a separate CSI transport or async runtime is unnecessary. CSI messages
are generated from the shared `proto/csi.proto`, independently of the legacy
Rust workspace.

Identity reports `csi.bpfman.io`, version `0.1.0`, ready, and no controller
capabilities. Node reports the hostname and VOLUME_MOUNT_GROUP. Staging, stats
and expansion return Unimplemented, matching Go. CSI listens at
`<runtime>/csi/csi.sock` beside the primary service, using the same confined
socket publication, lifetime lock, stale-socket and identity-checked cleanup
policy. Either server stopping cancels and joins both services and their workers.

`MapVolumes<S, K>` shares the active generic application with bpfman.v1. It
serializes each volume with nonblocking admission, acquires the existing runtime
writer for mutation, resolves `bpfman.io/ProgramName` against live managed records
in ascending program-ID order, and verifies requested map membership. Program
reads remain lock-free. Map opening and pinning use narrow kernel capabilities;
all mount, permission and removal operations belong to `bpfman-fs`.

Publication mounts hardened per-volume bpffs at `<runtime>/csi/fs/<volume>`,
re-pins the requested maps, applies fsGroup and map mode 0660, and bind-mounts
the target with the requested read-only state. The mounted root uses Go's bpffs
default permissions; its underlying mountpoint directory is a separate inode.
Map lists are trimmed and deduplicated. Repeated publication compares observable
map names and read-only state before looking up the program, so it survives
restart and program unload without an in-memory request cache. Different
arguments return AlreadyExists; concurrent same-volume work returns Aborted.

Forward cancellation compensates acquired mounts once. Cleanup retains consuming
receipts, the primary failure and independent cleanup outcomes. An unresolved
volume blocks new publication until an explicitly admitted recovery pass. A
repeated NodeUnpublishVolume RPC for the same volume and target admits one such
pass; it cannot redirect retained ownership to another target. There are no
automatic cleanup retries. Target and backing cleanup each receive their
pass, even if the other fails. Rollback preserves the CO-owned target directory;
unpublish removes empty directories after normal unmount. Reopened cleanup
adopts existing mounts and tolerates absence. Foreign mounts, symlinks and
replaced identities are refused, and caller directories are never recursively
removed. These are cooperative ownership checks, not a sandbox against privileged
external mount replacement.

Normal unmount must release the operation's own directory descriptor into that
mount first. Cleanup retains the outside parent descriptor and captured identity,
closes the mounted-root descriptor, unmounts the checked child through its parent,
and re-adopts the underlying directory. Failed unmount retains ownership for an
explicit retry; lazy unmount is not used.

The new stock Go CSI client runs unchanged against the production Go and Rust
daemons, including operator startup, Identity/Node responses, request validation,
map identity, fsGroup, read-only publication, duplicate/conflicting arguments,
concurrent publication, stale mounts, repeated cleanup, map lifetime after
program unload and daemon restart. The fixture uses Go's existing default CSI
backing root and Rust's runtime-scoped root; it does not alter Go production code
or existing tests. Native Rust cases cover partial pin failures, cancellation,
descriptor release, blocked cleanup, independent cleanup progress and explicit
retry. Rust CSI cases remain in the existing process-isolated parallel native
test pool. The Go reference case uses the existing Go stage: its metadata lookup
calls `inspect.Snapshot`, which enumerates all kernel programs and temporarily
opens foreign descriptors. Existing cases and scheduling are unchanged.

Make declares shared gRPC/CSI helper prerequisites before the test targets that
consume them, so the normal gate builds missing or stale clients. The dependency
probe forces both client sources out of date and verifies all helper build
commands precede userspace testing. Go lint excludes Cargo's generated dependency
build output under `rust/target`; repository Go source and tests remain checked.

Validation completed on Linux 6.18.54 with the existing development/test
`aya-obj` opt-level-two override:

- `direnv exec . make rust-test-csi rust-check` exited zero. All four focused
  native CSI cases passed, followed by the complete gate: userspace and
  filesystem contracts, architecture laws, strict Clippy, doctests, unchanged
  acceptance corpus, all 83 discovered/selected native cases and Rustdoc. The
  native gate took 240.61 seconds; fake and real fixture residue checks passed.
- The same freshly rebuilt Go CSI client passed against both production
  daemons, including large fsGroup conversion and an explicit unpublish RPC
  retry after a busy mount. Rust's three CSI cases used the existing parallel
  pool; the new Go reference case used the existing Go stage. No existing test
  changed its placement or assertions.
- `direnv exec . make test-e2e TEST='^TestCSIDriver_'` exited zero: all 11
  existing Go CSI e2e cases passed unchanged. Existing CSI unit tests passed
  with `direnv exec . env CGO_ENABLED=0 go test ./csi`.
- `direnv exec . make lint-go lint-make` and an explicit golangci-lint run of
  `./e2e/testdata/csi-contract` exited zero. Make's forced-staleness dependency
  probe scheduled gRPC, daemon-launcher and CSI helper builds before tests.

This evidence covers daemon RPCs, real BPF maps and Linux mounts. Kubernetes
cluster deployment was not exercised.

## Shared array/hash map-of-maps (19 October 2026)

`ARRAY_OF_MAPS` and `HASH_OF_MAPS` now participate in both explicit map-owner
reuse and independent PinByName sharing. The existing generic runtime/store
contracts, writer scope, reference publication and consuming cleanup remain the
interpreter for these maps. SQLite stays at Go schema 2; no new persistence
fields or backend-specific runtime paths are introduced.

Shared creation loads an unpinned inner template through Aya's public map API,
then creates the outer through the existing private BPF syscall boundary with
`inner_map_fd`. Aya's public standalone constructor does not expose that field.
The synchronous syscall borrows the template; both success and failure close its
descriptor without publishing a template pin. Outer maps do not accept key/value
BTF IDs; the ordinary inner map retains its BTF. Aya, dependencies and their
versions are unchanged. Private loads continue through Aya's ordinary loader.

Reuse validates observable outer type, key/value sizes, capacity, flags and
map-extra before passing an existing-only confined source to Aya. Go's
cilium/ebpf replacement compatibility likewise compares outer attributes, not
inner templates. Linux map info does not expose an empty outer's template, so
this checkpoint does not claim a load-time inner-template comparison. The kernel
checks an inserted inner against the actual retained template and refuses an
incompatible update without changing the old entry. Multi-level nesting remains
subject to kernel restrictions.

Two new shared acceptance scripts run identical source against Go and Rust. They
cover both outer families, explicit owners and named sharing, independent
ownerless private controls, exact map identities, capacity mismatch rejection,
real inner-map insertion and exact counter increments through two attached
kprobes. Every CLI operation reopens state. Unloading the original owner preserves
execution and inner references through the survivor; the final user removes its
map-set aliases and named pins. These scenarios also run with file loads forced
through the existing local-registry image build/load broker.

These sharing scenarios populate outer entries from userspace. They do not
establish parity for ELF `.values` initializers.

The new native Rust contract enters production application operations through
store-neutral interfaces and the real kernel. It covers failed outer creation
after template acquisition, verifier rejection, partial shared-pin acquisition,
failed commits for new and reused pins, cancelled admission, late cancellation
with a failed commit, blocked compensation and cancelled/explicit retry. Exact
local descriptor counts return to their warmed baseline after failed operations.
It also proves retained inner BTF, rejected incompatible inner updates, preserved
inner values through failed reuse and reopened teardown, and external outer
references keeping an unpinned inner alive after all managed users disappear.
No polling around managed cleanup is introduced.

The new Go reference case joins the existing Go stage; the native Rust recovery
case joins the existing process-isolated parallel pool. The shared Rust scripts
join the existing focused map-sharing corpus. Existing Go code, tests, script
assertions, labels and scheduling placement are unchanged.

Validation on Linux 6.18.54 with the existing development/test `aya-obj`
opt-level-two override:

- `direnv exec . make rust-check` exited zero: formatting, strict all-target/
  all-feature Clippy, userspace and architecture contracts, doctests, the
  acceptance corpus, all 85 discovered/selected native cases and warnings-denied
  Rustdoc passed. The native stages took 222.86 seconds. Both fake and real
  fixture residue checks passed. Definitive gate log:
  `/tmp/bpfman-mom-rust-check.log`.
- `direnv exec . make rust-test-map-sharing` exited zero for all four focused
  cases, including the Go reference contract and the new native recovery case.
  The focused Rust corpus includes the three existing map-sharing scripts plus
  the two new scripts. Log: `/tmp/bpfman-mom-rust-focused-final.log`.
- Both new scripts passed against both implementations with ordinary file loads
  and with `BPFMAN_E2E_BYTECODE_SOURCE=image`. The final forced-image comparison
  logs are `/tmp/bpfman-mom-go-image-final.log` and
  `/tmp/bpfman-mom-rust-image.log`. The OCI lane uses the unchanged local-registry
  broker and existing no-signature-verification fixture configuration.
- `direnv exec . make lint-go lint-make` exited zero, including the probe for
  undefined Make variables. All three new `.bpfman` files passed the shell checker and
  exact canonical-format comparison. Log: `/tmp/bpfman-mom-lint.log`.

One initial forced-image invocation overlapped another command's shared kernel
module build and failed while a generated header was being replaced. The
sequential rerun and final full gate passed; no test or build assertion was
changed to accommodate that setup failure. `.envrc` remains untouched.

## Full shared file/image corpus continuation (9 November 2026)

Work resumes from `d4ecceaee`, the shared map-of-maps checkpoint. The preceding
CLI, library gRPC, production daemon and CSI checkpoints are implemented; older
notes deferring them are historical. The immediate continuation makes the broad
file/image audit repeatable in the normal gate.

Two native cases, `sqlite_file_bytecode_script_corpus` and
`sqlite_image_bytecode_script_corpus`, discover the complete
`!external,!rust-only` selection through the existing shell. There are currently
145 shared non-external files, including both map-of-maps scripts. Each case
requires every selected filename to report a real pass and requires the runner
and final inventory/artifact checks to succeed. Image mode routes file loads
through the existing local OCI broker and its explicit unsigned-fixture policy;
this is independent of the signed external-registry lane.

Both cases join the existing serial corpus stage, preserving all previously
discovered cases and the independent eight-process native stage. The existing
admitted corpus still overlaps its additional shared-runtime cohort. The new
full shared batches use per-script isolated runtimes, unchanged script pragmas,
pooled networks and normal bpffs unmount/residue checks. No existing Go code,
script assertions, labels, dependency versions or persistence formats change.
`make rust-test-scripts` includes the new cases; the focused command is:

```sh
direnv exec . make rust-test-bytecode-corpus
```

The first timed gate exposed a pre-existing runner bug: direct stderr telemetry
interrupted libtest's partial stdout status line, so strict pass validation
rejected successful cases. Workers now capture stdout and stderr separately,
validate the original exact stdout witness and one-pass summary, then append all
diagnostics to the case log. Scheduling, process isolation and failure joining
are unchanged. Runner regressions cover telemetry between the name and status,
retained diagnostics, and refusal of a forged pass marker on stderr, alongside
the existing crash, empty-selection, ignored-case and signal contracts.

These cases exercise Rust against shared contracts. They do not turn the broad
Go audit green: its recorded foreign-ingress-qdisc residue failure and
clsact-reclamation policy skip remain explicit. Remaining cutover work includes
renewed broad Go/Rust comparison, verified external image acceptance,
shared-store stress beyond the retained cohort, and deployment evidence. ELF
map-of-maps `.values` initialization remains unproven by the userspace-populated
outer-map scenarios. Actual offload and the documented Aya/kernel XDP limits
remain separate boundaries.

Validation on Linux 6.18.54, with the existing development/test `aya-obj`
opt-level-two override:

- The initial `direnv exec . make rust-check` exited zero with all 85 baseline
  native cases and successful fake/real fixture cleanup.
- The final `direnv exec . env BPFMAN_KERNEL_TIMINGS=1 make rust-check lint-make`
  exited zero: formatting, strict Clippy, userspace/architecture/runner/fake
  contracts, doctests, all 87 discovered/selected native cases, warnings-denied
  Rustdoc and Makefile lint passed. Each full bytecode batch reported passes for
  all 145 selected script files. Native stages took 255.97 seconds; fake and real
  fixture residue checks passed. Definitive log:
  `/tmp/bpfman-rust-resume-final-check2.log`.
- Focused runner regressions, ShellCheck for both changed runner scripts, and
  the focused Make recipe's undefined-variable probe passed. The initial timed
  failure remains in `/tmp/bpfman-rust-resume-final-check.log`; no script assertion,
  exact-case pass requirement or cleanup check was removed to resolve it.

## Private map-of-maps ELF initializers (10 November 2026)

Fresh private `ARRAY_OF_MAPS` and `HASH_OF_MAPS` now populate sparse `.values`
references from the original ELF. Aya 0.14 parses inner templates and creates the
outer maps but does not apply these data relocations. The adapter uses the
existing checked ELF/BTF reader to obtain member offsets, validates each
`R_BPF_64_ABS64` relocation against the containing map symbol and eight-byte slot,
requires an exact inner-map symbol, and rejects malformed/duplicate/out-of-range
references and nonzero definition bytes before runtime creation. It uses Aya's
public array/hash map APIs to insert references before program verification.
Empty array slots remain empty; hash indices are keys, independent of capacity.
ELF/provenance bytes, Aya, dependency versions, architecture laws and Go schema 2
are unchanged. No new unsafe boundary or program family is introduced.

Named and reused outer initialization is explicitly unsupported. Named
declarations fail during object admission; explicit owner replay is refused
before entering the filesystem replacement-source bridge, preserving a typed
unsupported error. Go's `populateDeferredMaps` applies `MapSpec.Contents` even
to replacement maps, which can overwrite live entries. This slice does not copy
that mutation into Rust without corresponding ownership and compensation policy.
The native control deliberately changes an existing outer entry, attempts owner
replay and proves the operator's replacement and the other map's entries survive.
Ordinary userspace-populated outer-map sharing remains supported.

`TestMapOfMaps_Initializers` is a new shared acceptance script. Both implementations
load its sparse array/hash references, execute exact counters through a leased
kprobe function, reopen state at every CLI call, establish independent private
map identities, and remove all managed pins on unload. Go runs it with both file
and local OCI bytecode in the existing serial reference stage. Rust runs it in
the focused map-sharing corpus and both complete shared file/image batches.
Existing Go source/tests, script assertions, labels and scheduling are unchanged.

The new native case enters production application operations over generic store
contracts and real SQLite. It covers incompatible inner insertion after partial
population, verifier failure, failed commits, early/late cancellation, blocked
cleanup, cancelled and explicit consuming retry, exact descriptor release,
preserved live entries on refused reuse, sparse holes, hash keys beyond capacity,
exact inner identities and reopened teardown. Admission integration tests mutate
relocation alignment, extent, kind, target, data and duplicate offsets; a CLI
contract proves named declarations fail before runtime creation. The native case
joins the existing eight-process stage and the focused command remains:

```sh
direnv exec . make rust-test-map-sharing
```

The first full parallel gate passed the new initializer case but exposed an
immediate-unload failure in the existing map-sharing native fixture. That fixture
attached to slot zero while the concurrent function-tracing contract explicitly
fired slot zero. Its final probe lifecycle now leases a slot from 2 through 127
using the same `/run/bpfman-kfunc-pool/NN.lock` flock convention as the Go shell.
The lease outlives its probes and excludes the tracing contract's hard-coded
slots zero and one. No immediate-release assertion, cleanup check, scheduling
placement or worker count is changed; no polling or inline retry is added.

Validation on Linux 6.18.54 with the existing development/test `aya-obj`
opt-level-two override:

- `direnv exec . env BPFMAN_KERNEL_TIMINGS=1 make rust-check lint-make` exited
  zero: formatting, strict Clippy, userspace/architecture/admission contracts,
  doctests, all 88 discovered/selected native cases, warnings-denied Rustdoc and
  Makefile lint passed. Both complete shared bytecode batches passed all 146
  selected script files. Native stages took 254.11 seconds, with successful fake
  and real fixture residue checks. Definitive log:
  `/tmp/bpfman-mom-initializers-check2.log`.
- `direnv exec . make rust-fmt-fix rust-test-map-sharing` exited zero for all
  five focused cases, including the unchanged sharing recovery contract, the new
  initializer recovery case and Go's new file/image comparison. Log:
  `/tmp/bpfman-mom-initializers-focused3.log`.
- The new script passed static checking and exact canonical-format comparison.
  Earlier fixture/admission issues and the parallel shared-target failure were
  corrected without removing an assertion or changing existing Go code/tests.
  The first full gate's failure remains recorded in
  `/tmp/bpfman-mom-initializers-check.log`.


## Shared map-of-maps initializer policy (10 November 2026)

This checkpoint supersedes the previous shared-initializer refusal. Initialization
now follows ownership: fresh private outers and fresh PinByName outers receive
sparse ELF entries, while reused outers are observation-only. For each reused
initializer slot, the live entry must reference the exact inner map selected by
the current load. A missing slot or a different inner ID yields `InvalidInput`.
Every reused slot is checked before populating any fresh outer. Non-initializer
slots are neither checked nor modified. There is no implicit repair or force flag.

Explicit map-owner replay succeeds when the original map set still matches its
initializer references. Independent PinByName loads succeed when referenced
inner maps also retain shared identities. A fresh named outer may refer to private
inners, but a subsequent independent load creates different inners and therefore
fails intact; joining the original explicit map set remains supported.

The runtime lends its newly acquired shared-pin receipts to the kernel load
operation. The filesystem adapter checks their original writer/root/parent/inode
evidence against the actual opened sources before identifying them as fresh.

Admission also correlates requested shared names with every durable user's map-set
aliases. Missing canonical pins and compatible-but-different map identities fail
before new acquisitions. A mixed-acquisition test exposed the existing name-only
cleanup adoption guard: after external canonical-pin removal, it could preserve a
fresh replacement simply because an older user retained the name. Refusing that
inconsistent state before creation avoids inventing repair/adoption authority;
the original aliased maps remain intact. External pins without durable users can
still be borrowed after ordinary compatibility checks.

Neither an empty borrowed outer nor a new pin inode for the same kernel map grants
initialization authority. This avoids inferring mutation permission from emptiness,
map shape, shared names, or kernel IDs alone. Kernel errors are returned as a
nested callback result through the confined filesystem bridge, retaining their
backend-neutral classification without downcasting.

Only newly owned outers are mutated, so existing consuming pin compensation covers
partial population, verifier failure, cancellation and store failure. Reused maps
acquire no cleanup receipts. Failed cleanup retains existing explicit retry
semantics, primary errors and attempt history. This policy avoids retaining and
replaying previous live values after commit failure: BPF map updates offer no
compare-and-swap on the previous inner identity, and restoration could overwrite
an external writer. The managed writer lock coordinates managed operations only;
matching observations do not freeze later external entry changes.

A durable Go-only real-kernel characterization records the differences:

- Fresh PinByName outer creation fails while resolving ELF string references in
  standalone `NewMap`; no shared outer pin is published by that failed fixture.
- Explicit-owner collection loading succeeds and replays `.values` on replacements,
  overwriting operator changes in both outer families.
- Verifier failure precedes deferred population and preserves those changes.
- Pre-existing named outers bypass standalone creation; successful loading replaces
  their entries with the new load's private inner-map identities.

Rust deliberately supports fresh named graphs and rejects conflicting replay.
The new `TestMapOfMaps_InitializerOwner` compares matching owner replay, sparse
array/hash counter execution and owner-first teardown against Go and Rust with
file and local OCI sources. Existing acceptance scripts and labels remain unchanged.
Native scenarios remain generic over the real store backend, selected as SQLite
at the test composition root. They cover fresh named graphs, idempotent named and
owner reuse, conflicting/missing slots, extra operator slots, mixed fresh/borrowed
acquisition, missing/replaced durable shared pins, inode replacement, partial insertion, verifier rejection, failed
commit, cancellation, blocked/cancelled/explicit cleanup retries, descriptor
release and reopened unload. SQLite remains schema 2; no dependency or Aya fork
is introduced.


Validation on Linux `6.18.54` (the existing `aya-obj` dev/test profile override
remains `opt-level = 2`):

- `direnv exec . make rust-fmt-fix rust-test-map-sharing rust-check lint-make`
  exited successfully after the seven focused map-sharing cases and the complete
  gate. The kernel
  runner selected all 90 discovered cases and checked residue after the pass.
  The shared non-external corpus passed all 147 scripts in file mode and all
  147 in local OCI mode. The kernel suite completed in 289.09 seconds. Userspace,
  architecture, admission, doctest, strict Clippy and Rustdoc checks passed.
  Full output: `/tmp/bpfman-mom-shared-check6.log`.
- `TestMapOfMaps_InitializerOwner` passed identical assertions against Go in
  file and OCI modes and against Rust in both full shared-corpus modes. Its
  static shell check and canonical-format comparison also passed.
- Descriptor accounting warms both shared and private unload paths before
  measurement. Diagnostic snapshots identified one retained SQLite descriptor
  when the private control was first introduced; BPF descriptor counts were
  unchanged. The final scenarios retain strict total-descriptor equality after
  failures and cleanup, without polling, allowances for extra descriptors, or
  weakened lifetime assertions.

## Verified remote-image acceptance audit (10 November 2026)

The current-example lane is not green under signature enforcement. All ten
unchanged files selected by `external=true,image=true` at the start of this audit
fail against both Go and Rust with this explicit policy:

```toml
[signing]
verify_enabled = true
allow_unsigned = false
```

Earlier remote passes used enabled verification with unsigned admission allowed.
They prove the policy accepted the images, not that signatures were verified.
This checkpoint supersedes those passes as evidence for strict current-image
acceptance. It does not change the default production policy or weaken scripts.

The audit rebuilds both CLIs and the shared shell/runner, selects every expected
filename explicitly, and requires a real per-file pass plus a successful runner
and residue check. An empty selection cannot pass the audit. Go runs with one
slot and Rust with 32, sequentially across implementations. Each script uses an
isolated SQLite runtime. Per-implementation wrappers select fresh bytecode and
production trust caches and an empty Docker credential configuration. The first
Go run exposed workstation Docker-helper discovery under sudo; the definitive
comparison isolates public-registry credentials rather than modifying the
workstation's credential store.

All nine current image indexes return 404 for
`/v2/bpfman-bytecode/<image>/manifests/sha256-<index-digest>.sig`.
Their OCI `/referrers/<index-digest>` endpoints instead return indexes advertising
three `application/vnd.dev.sigstore.bundle.v0.3+json` artifacts each, annotated
`dsse-envelope` with predicate type `https://sigstore.dev/cosign/sign/v1` and
creation times on 9 November 2026. Both existing loaders look for legacy Cosign
`.sig` tags and report no signatures. The referrer descriptors are discovery
evidence, not verification of those bundles' cryptography or signer identities.
Implementing bounded OCI-referrers discovery and Sigstore v0.3 bundle verification
is the next concrete capability gap. Go's matching failure does not make the
current-image Rust lane complete; accepting these as unsigned would conceal it.

Observed `quay.io/bpfman-bytecode` top-level digests:

| Image | Index digest |
| --- | --- |
| `app-test` | `sha256:f36bc3aa9a17c112be83197da95566e7bb9aa856fac7c71d37e886457071fa1a` |
| `go-app-counter` | `sha256:e9d97128b9b697fde8abae31a56cb53efa2aa208ecf2ecff6c3f308f532b9973` |
| `go-kprobe-counter` | `sha256:a5e689b59e092ad3bc174418746d02f635cd04f4006034047d9cb1bbcadc8c92` |
| `go-tc-counter` | `sha256:fef9d8da930b19540ef2b95694ce1cccfe8b8043af68daf15101e88f0d6ab2a0` |
| `go-tcx-counter` | `sha256:c2560e6808fe9be8d356851ab8538be7c2342d4eafd1cbfd740a0406b3992c40` |
| `go-tracepoint-counter` | `sha256:2772de162aa2be478d7ad0f44208ab2ca2a1f0dd5bf3babb28dc66f501cfb778` |
| `go-uprobe-counter` | `sha256:e9aae3a8fc54480ef88202b880498da723887317e721cd1b2bc12c23304538fa` |
| `go-uretprobe-counter` | `sha256:17012d74893ce5dc55af46984d7aaaf998aa794c7455f1676214d60e1055ce78` |
| `go-xdp-counter` | `sha256:1c363a6bf1455f6a642dc7d8becb3b8b06888f338b848ef70de841a844d6d9fd` |

The new shared `TestPublishedImage_SignedRelease.bpfman` makes actual signed
remote acceptance repeatable without depending on mutable example signatures.
It uses `quay.io/bpfman-bytecode/xdp_pass` pinned to
`sha256:89728a806e0cccfaf6491e560a2624dc8f4b070547196fd9e9ce64c44afdf01b`,
the same public v0.5.6 release already captured by the offline signature fixtures.
It requires the exact certificate identity
`https://github.com/bpfman/bpfman/.github/workflows/image-build.yml@refs/tags/v0.5.6`
and issuer `https://token.actions.githubusercontent.com`, with verification on
and unsigned admission forbidden. Fresh per-run trust and image paths and empty
credential files keep this independent of workstation caches/helpers. Explicit
configs apply to every verify/load call, including when the outer runner uses
the unsigned-fixture policy.

The contract checks the positive `signature verified` witness, wrong-signer
verification and fresh-load rejection, absence of cache entries after rejection,
verified load provenance, native XDP attachment and five successful pings. It
rejects wrong-signer `Never` and `IfNotPresent` reuse, then succeeds with both
policies under the original identity, demonstrating preserved cache admission.
Normal defers and runner inventory/artifact checks prove teardown. The schema,
dependencies and production code are unchanged. Existing scripts/labels remain
unchanged; there are now eleven external-image files, with `signed=true`
selecting the new contract alone.

Build the tools, then run the new shared contract against Rust:

```sh
direnv exec . make rust-build build-e2e-scripts
direnv exec . make run-e2e-scripts \
  BPFMAN_UNDER_TEST="$PWD/rust/target/debug/bpfman" \
  BPFMAN_E2E_IMPLEMENTATION=rust BPFMAN_E2E_ISOLATED_RUNTIME=1 \
  BPFMAN_E2E_SCRIPT_SELECTOR='external=true,image=true,signed=true' \
  BPFMAN_E2E_SCRIPT_REPEATS=1 STRESS_COUNT=1 PARALLEL=32
```

For Go, select `$PWD/bin/bpfman`, `BPFMAN_E2E_IMPLEMENTATION=go` and `PARALLEL=1`.
The new contract remains external; the normal gate retains its offline signature
fixtures and full shared file/local-OCI corpus without internet dependencies.

Definitive current-example logs and registry discovery evidence are under
`/tmp/bpfman-remote-acceptance-ybcvx8i5/`: `go/scripts.log`, `rust/scripts.log`,
the exact selection/image `manifest.json`, `summary.json` and `discovery.json`.
Both runners fail on every selected current-example file without residue errors.

Validation on Linux `6.18.54`, retaining the existing `aya-obj` dev/test
`opt-level = 2` override:

- The final self-contained signed-release contract passes directly against Go
  (one slot, 9.54 seconds including runner startup) and Rust (32 available slots,
  7.60 seconds). Each runner reports exactly one selected file passed, no skips
  or failures, and successful inventory/artifact cleanup. Evidence:
  `/tmp/bpfman-remote-acceptance-h_5kqi9j/{go,rust}/scripts.log` and
  `summary.json`; orchestration output: `/tmp/bpfman-signed-release-final.log`.
- `direnv exec . make rust-check lint-make` exits zero. Formatting, strict Clippy,
  userspace/architecture/offline-signature/TUF/signal contracts, doctests and
  warnings-denied Rustdoc pass. The complete kernel runner selects and passes
  all 90 discovered cases in 260.51 seconds, including all 147 shared scripts
  with file sources and all 147 with local OCI sources. Owned fixture residue
  checks and Make lint/undefined-variable probes pass. Log:
  `/tmp/bpfman-remote-rust-check.log`.
- The new script's static check, canonical-format comparison and
  `git diff --check` pass. No internet-dependent test enters the normal gate.

Strict acceptance of current published examples remains incomplete until
OCI-referrers/Sigstore v0.3 bundle support exists; shared-store stress and
Kubernetes deployment remain separate cutover work.

## OCI-referrers and Sigstore v0.3 acceptance (10 November 2026)

Strict current-example acceptance now passes against Rust. All ten unchanged
files selected by `external=true,image=true,!signed` pass with
`verify_enabled = true` and `allow_unsigned = false`, fresh production TUF trust,
empty registry credential files, isolated SQLite runtimes and 32 available runner
slots. The same comparison still fails all ten against Go, run serially: its
legacy `.sig` discovery does not find these signatures. This closes the Rust
format gap identified by the preceding audit without redefining Go's behaviour
or treating permissive unsigned admission as signature verification.

`bpfman-image-oci` retains legacy Cosign verification first. A valid legacy
signature admits without requiring the newer discovery API. Otherwise the
synchronous registry client lists OCI referrers for the resolved top-level digest;
an initial API 404 uses the standard `sha256-<digest>` index-tag fallback. Only
recognized absence or a complete empty signature selection can count as unsigned.
Authentication/transport failures, malformed responses, missing later pages and
invalid recognized bundles fail admission even when `allow_unsigned` is true.
Discovery is bounded to 16 pages, 64 descriptors, 4 MiB response bodies and 8 KiB
Link headers per page. Next-page links must remain at the same registry,
repository and subject endpoint; cycles and ambiguous links fail closed.

For each v0.3 bundle candidate, independently check the referring manifest's
size/hash/media type, its image subject, and the bundle layer's size/hash/media
type. Require a DSSE in-toto v1 statement with predicate type
`https://sigstore.dev/cosign/sign/v1` and the exact resolved index SHA256 digest.
The existing synchronous verifier receives a typed precomputed image digest,
checks DSSE cryptography, the certificate/code-signing usage/SCT, trusted signing
time and transparency evidence, then applies the configured identity/issuer
rules. Optional referrer annotations cannot authorize an image. Other attached
provenance does not replace the Cosign signing statement. Platform selection
still happens after index admission; program provenance retains the selected
platform manifest. No dependencies, asynchronous code, Go behaviour or store
schema changed.

The canonical verifier policy identity advances for the new admission semantics.
`Never` therefore refuses entries admitted by the preceding verifier without
network access. `IfNotPresent` reverifies the recorded top-level digest before
updating admission, rather than resolving a mutable tag. The existing atomic
cache publication, concurrent-generation checks and preservation after failed
revalidation remain in place.

The public `signed-xdp-v0.3.json` fixture captures the current `go-xdp-counter`
index, all children/configs/bytecode, three referrer manifests and their original
bundle blobs. Its digest matches the preceding audit's XDP index. Exact main
workflow identity/issuer checks pass against production trust without external
network access. The six new adapter contracts cover:

- Real DSSE/index verification, no-network cache reuse, and wrong-signer
  revalidation preserving the previous admitted generation.
- Tampered DSSE signatures/payloads, certificates, integrated times, Rekor
  bodies/proofs/checkpoints, statement types/predicates/subjects, bundle versions
  and manifest/layer types. Descriptors are recomputed where needed to reach
  cryptographic verification. Both strict and unsigned-permitting policies reject.
- A later valid candidate after an invalid one; untrusted annotation hints;
  changed index digests with identical platform bytecode and relabelled referring
  manifests still failing the signed subject check.
- Referrer pagination and unsupported-API tag fallback using the same original
  signing evidence.
- Authentication/server errors, malformed/oversized indexes, excessive
  descriptors/pages, foreign pagination targets, cycles and missing pages.
- Caller cancellation during referrer, referring-manifest and bundle reads,
  with no bytecode-cache creation.

The existing real INT/TERM CLI contract now also pauses authenticated modern
referrer and bundle reads, for both `image verify` and image load, with bundled
and explicit-file trust. It preserves the original legacy cases, checks exit
codes 130/143, reaps each process, checks credential redaction under trace
logging, and requires absent runtime/cache state.

Live evidence is under `/tmp/bpfman-referrers-acceptance-wsqvkbsh/`:
`manifest.json` records the exact ten-file/nine-image selection,
`{go,rust}/command.txt` records the commands, `{go,rust}/scripts.log` records the
runner and cleanup results, and `summary.json` requires exactly one pass for
every selected filename plus runner success. Rust passes all ten in 13.71
seconds; Go fails all ten in 36.28 seconds with the unsupported signature format.
The strict policy retains the default empty trusted-identity list for these
existing examples; the modern offline fixture separately requires the exact
main workflow identity and GitHub issuer.

The pinned legacy `signed=true` release contract also passes again directly
against both binaries with its exact v0.5.6 identity, fresh trust, rejection,
cache reuse, XDP traffic and clean teardown: Go in 9.97 seconds, Rust in 8.96
seconds. Evidence is under `/tmp/bpfman-referrers-acceptance-hxt6hor9/`. These
remain external lanes; the normal gate uses captured signing evidence and local
registries only. No existing `.bpfman` file or label changed.

To select the current examples, use `make run-e2e-scripts` with
`BPFMAN_E2E_SCRIPT_SELECTOR='external=true,image=true,!signed'`,
`BPFMAN_E2E_BYTECODE_SOURCE=`, `BPFMAN_E2E_ISOLATED_RUNTIME=1`, repeats and
`STRESS_COUNT` set to one, and an explicit `BPFMAN_CONFIG` containing the strict
policy above. Select the Rust binary/implementation and `PARALLEL=32`, or Go and
`PARALLEL=1`. For reproducible fresh public-registry admission, the recorded
wrapper commands supply empty `DOCKER_CONFIG`/`REGISTRY_AUTH_FILE` configuration
and per-implementation image/TUF paths, clearing ambient registry credentials.
The signed-release selector remains self-contained as documented above.

Validation on Linux `6.18.54`, retaining the existing `aya-obj` dev/test
`opt-level = 2` override:

- `direnv exec . make rust-check` exits zero. Formatting, all-target/all-feature
  Clippy with warnings denied, all userspace/architecture/signature/TUF/process
  contracts, doctests and warnings-denied Rustdoc pass. The kernel controller
  discovers/selects/passes all 90 cases in 260.90 seconds: corpus 96.51 seconds,
  global inventory 0.28, 73 SQLite cases on eight workers 154.38, and four Go
  comparison cases 9.71. The unchanged corpus retains all 147 shared files in
  both file and local-OCI modes. Owned fixture and residue cleanup passes. Log:
  `/tmp/bpfman-referrers-check.log`.
- The focused `direnv exec . make rust-test-image` also exits zero, including all
  six new modern-bundle adapter contracts and five selected real-kernel image
  cases. Log: `/tmp/bpfman-referrers-image.log`. The final full gate includes the
  expanded modern INT/TERM cases added after that focused run.
- Both external acceptance runners and their exact per-file pass checks complete
  as recorded above. Fixture capture hashes and `git diff --check` pass.

Next cutover evidence is broader shared-store stress, then fresh Kubernetes /
operator / CSI deployment acceptance and the remaining broad Go comparison
boundaries. Physical-NIC/offload and previously documented Aya/kernel XDP limits
remain separate. Completing this signature format does not authorize packaging
or entry-point cutover by itself.

## Broader shared-store validation (10 November 2026)

This continuation uses the existing Go script runner, concurrency controls,
`STRESS_COUNT`, local OCI broker and immutable `.bpfman` corpus. It adds no new
runner, scheduling mechanism or production code. The normal Rust gate already
runs scripts concurrently in isolated runtimes and overlaps four selected
shared-runtime scripts. The additional evidence here concerns the broader
shared Go/Rust corpus against one Rust SQLite runtime, not concurrency support
in general.

The shell's authoritative `!external,!rust-only` manifest selects 147 files /
154 expanded cases. An initial file-source run put all of them in one fresh
runtime at `PARALLEL=4`, retaining existing `serial` and `exclusive` pragmas.
Seven scripts failed global inventory assertions while unrelated programs,
links and dispatchers were present. Their expected counts cannot hold during
unrelated concurrent mutations; suppressing those real objects would make the
public API incorrect. This failed audit is retained under
`/tmp/bpfman-shared-stress-kqkum5rs/`, including its exact selection/commands,
per-script timeline, failure logs and final cleanup results. All 154 cases ran,
four script processes overlapped, and final program/link/dispatcher inventories,
owned pin/artifact checks and normal bpffs unmount passed despite the assertions.
It is not a passing full-corpus stress result.

The next three-pass file audit ran those seven contracts separately and the
remaining 140 through the existing four-slot scheduler. Its global controls
passed; the concurrent phase failed one `TestLink_Presentation` invocation
because unscoped JSON snapshots changed between two independent CLI calls.
Final cleanup again passed. This failed runner remains explicit under
`/tmp/bpfman-shared-stress-ixmvexzb/`; individual successful cases from that failed
runner are not substituted for a successful complete run. Review also identified
`TestProgram_Presentation`'s application-column assertions as requiring a stable
inventory, even though it did not fail in those observations.

The final selection accounts for every original file, with these nine unchanged
contracts run one at a time at `PARALLEL=1`:

| Script | Why the shared inventory must remain stable |
| --- | --- |
| `TestProgramList_MetadataSelectors` | Negative/unscoped metadata selections assert complete managed counts and IDs |
| `TestProgramDelete_Batch` | Requires an empty global dispatcher inventory after its own deletion |
| `TestLinkList_Filters` | Requires exact global link counts and IDs, including unscoped selections |
| `TestDispatcher_OutputAndFilters` | Requires exact global counts and equal whole-inventory snapshots |
| `TestDispatcher_DeleteRecords` | Requires exact global dispatcher/link counts during record removal |
| `TestUnload_Batch` | Requires an empty global dispatcher inventory after its own unload |
| `TestDetach_Batch` | Requires an empty global dispatcher inventory after its own detach |
| `TestLink_Presentation` | Compares unscoped snapshots and application-column visibility |
| `TestProgram_Presentation` | Requires application-column visibility without unrelated application owners |

The remaining 138 files / 145 expanded cases use `PARALLEL=4` in the same
runtime. Their existing scheduling rules remain active: the two already marked
`exclusive=true` do not overlap parallel work, and `serial=true` retains its
existing mutex. No labels, scripts, assertions or API semantics change, and none
of the nine stable-inventory contracts is omitted or counted as concurrent.

Each source lane uses one fresh owned runtime, one SQLite store and one mounted
bpffs across its standalone and concurrent phases. The existing `STRESS_COUNT=3`
repeats each complete runner selection three times; `BPFMAN_E2E_SCRIPT_REPEATS=1`
avoids overlapping separate copies of a script with fixed metadata or map names.
This means all serial/exclusive contracts also execute three times. Each source
therefore requires 462 real script-process completions: 27 standalone and 435
in the broader shared-store phase. File and local-OCI lanes run sequentially,
with separate fresh runtime/image-cache roots. The local registry uses the
existing unsigned-fixture configuration; production signed-image acceptance
remains the separate preceding checkpoint.

Temporary audit orchestration enters a private mount namespace, supplies the
owned runtime/cache paths to normal `make run-e2e-scripts`, and records the exact
Make arguments and expected case multiset. It checks matching start/process/end
markers for every expected case, successful process and runner exits, shared
runtime scope and observed overlap. After both runner phases finish, public
program/link/dispatcher JSON inventories must be empty; all owned map/link/
dispatcher/shared-map/program/staging collections and program pins must be empty
before normal bpffs unmount. Unmount never uses lazy or forced release. Audit
cleanup runs even after a failing runner, and a cleanup failure fails the audit.
These final checks supply shared-runtime ownership evidence that leaving
`BPFMAN_E2E_ISOLATED_RUNTIME` unset alone does not provide.


Final accepted evidence, on Linux `6.18.54` at `dadf2c531`, with the existing
`aya-obj` development/test optimization-level-two override:

| Source | Files | Expanded case executions | Complete passes | Maximum active scripts | Seconds | Result |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| File | 147 | 462 | 3 | 4 | 243.19 | Both runner phases and final cleanup pass |
| Local OCI | 147 | 462 | 3 | 4 | 250.87 | Both runner phases and final cleanup pass |

The file evidence is under `/tmp/bpfman-shared-stress-iiohyl4z/`; local OCI is
under `/tmp/bpfman-shared-stress-l8yt8jrq/`. Each contains `spec.json` with the
complete original manifest, phase membership/reasons, exact commands and
expected case multiset; `command.txt`; `inventory-controls.log` and
`concurrent.log`; `timeline.jsonl`; the three final public inventories;
`cleanup.json`; and `summary.json`. Both summaries require all expected case
starts/processes/ends, zero failures/skips, successful complete runner exits,
shared runtime scope and clean final ownership checks. The authoritative shell
manifest agrees with the complete 147-file selection. All 924 case executions
pass; no script, label, scheduling rule or production source changed.

The existing Make settings for this audit are:

```text
BPFMAN_E2E_IMPLEMENTATION=rust
BPFMAN_STORE=sqlite
BPFMAN_E2E_SCRIPT_SELECTOR=!external,!rust-only
BPFMAN_E2E_ISOLATED_RUNTIME=0
BPFMAN_E2E_SHARED_SCRIPTS=
BPFMAN_E2E_SCRIPT_REPEATS=1
STRESS_COUNT=3
BPFMAN_E2E_CLSACT_RECLAIM=true
BPFMAN_E2E_SCRIPT_TIMEOUT=5m
```

Use a fresh owned `BPFMAN_RUNTIME_DIR` per source and a `bpfman` wrapper selecting
`rust/target/debug/bpfman` with its own `--image-cache-dir`. Set `BPFMAN_CONFIG`
to `e2e/config/no-signature-verification.toml` for the local unsigned fixtures.
Select `BPFMAN_E2E_BYTECODE_SOURCE=file` or `image`. Run the nine-file filter
above at `PARALLEL=1`, then its exact complement at `PARALLEL=4`, retaining the
same runtime across phases. The evidence's `command.txt` contains both complete
filename filters, including Make-escaped dollar anchors; these are explicit
filename selections, not changes to the scripts' labels or admission. Retain
final cleanup verification around these commands: the ordinary shared runner
does not own an externally supplied runtime on the caller's behalf.

`direnv exec . make rust-build build-e2e-scripts` passes before these runs;
log: `/tmp/bpfman-shared-stress-build.log`. The final file/image orchestration
exits zero; log: `/tmp/bpfman-shared-stress-final.log`. Only the plan, README and
Rust instructions change, so no new implementation tests or concurrency
framework are introduced. `git diff --check` passes.

This is bounded shared-store validation at four script slots, with explicit
stable-inventory controls, not evidence that every unchanged acceptance contract
can overlap arbitrary writers. The normal gate's isolated acceptance and small
shared cohort remain unchanged. No fresh broad Go stress comparison is claimed;
its previously recorded qdisc residue and policy-skip boundaries remain open.
Next is Kubernetes/operator/CSI deployment acceptance and the remaining Go
comparison before packaging or entry-point cutover.

## KIND deployment and Rust images (10 November 2026)

The independent workspace now has two opt-in native-architecture image targets:

```sh
direnv exec . make build-image-rust BPFMAN_IMG=bpfman:rust-dev
direnv exec . make build-image-rust-dev BPFMAN_IMG=bpfman:rust-dev
```

`Dockerfile.bpfman.rust` builds the shared dispatchers and the locked
`rust/Cargo.toml` workspace in Fedora, using `rust-build RUST_BUILD_PROFILE=release`.
The context includes only the new workspace, shared protobufs, schema migrations,
Makefile and dispatcher sources. It excludes the legacy workspace and host
outputs. The runtime contains the release binary at `/bpfman` on Fedora Minimal;
CSI uses the existing `--csi-support` entry point. Cargo registry/target cache
mounts retain incremental builds. The bundled transport's native build needs
CMake and a C++ compiler, both included in the builder.

`Dockerfile.bpfman.rust.dev` packages the current host build, with no compilation
inside the image. Its Make target depends on `rust-build`, defaults to
`rust/target/debug/bpfman`, and also supports `RUST_BUILD_PROFILE=release`.
A preparation stage changes only the copied binary's ELF interpreter to the
runtime's loader and removes host RPATHs. This lets this host's Nix-built binary
use Fedora's glibc/libgcc without shipping its Nix closure. `--version` during
packaging rejects an incompatible architecture/libc. The host binary remains
unchanged. These targets leave Go's default image pipeline intact. This is native
Linux/amd64 evidence, not a multi-architecture release qualification.

Deployment uses the existing operator checkout at
`~/src/github.com/bpfman/bpfman-operator/worktrees/go-bpfman`, revision `1e5dc2ba`,
with its local Make/deployment changes retained. Builds and manifest patching run
in `/tmp/bpfman-rust-kind-xw2mfi2h/operator`, a temporary copy excluding the user's
`.envrc` and `.direnv`. Operator and agent images are built from that same source.
The operator's existing `setup-kind`, `build-images`, `load-images-kind`, `deploy`
and `test-integration-local` targets supply the workflow. The dedicated
`bpfman-rust-acceptance` cluster uses Kubernetes 1.35.0 and the host's Linux
6.18.54 with BTF. Every Kubernetes command uses the evidence directory's separate
kubeconfig; the user's current OpenShift context is untouched.

Actual deployment uncovered three gaps:

- The operator separately bind-mounts kubelet's plugin directory at
  `<runtime>/csi`. The filesystem adapter refused that boundary with EXDEV before
  reaching the per-volume backing directory. It now admits exactly `csi` using
  beneath/no-symlink resolution, retains no-cross-mount confinement at `csi/fs`,
  and preserves per-volume identities and consuming cleanup receipts.
- The operator did not provide a stable host-mounted runtime bpffs.
  SQLite survived a container restart while the runtime bpffs and kernel program
  pins disappeared. Simply making the daemon's entire runtime bidirectional
  preserved pins but also propagated its nested CSI mount back into the runtime;
  a repeated client after container restart detected overlapping mount layers.
  The final operator manifest instead uses its existing init helper to mount both
  `/sys/fs/bpf` and `/run/bpfman/fs`, with bidirectional runtime propagation only
  in the init container. The daemon receives the runtime using `HostToContainer`.
  Its existing CSI and kubelet-pod mounts remain bidirectional. This preserves
  pins without exporting the daemon's nested CSI mount. Only
  `config/bpfman-deployment/daemonset.yaml` changes in the operator checkout;
  unrelated local edits remain intact. The operator fix is committed separately
  as `ba6ae8e1` (`Preserve runtime bpffs across daemon container restarts`).
- Remounting only the published target read-only after binding did not update
  propagated mount peers. A restart then observed a writable target and correctly
  rejected a read-only replay as AlreadyExists. Publication now marks the backing
  mount read-only before binding, preserving nosuid/nodev/noexec, so the bind and
  its peers inherit the requested flags at creation. Existing consuming normal
  unmount handles rollback and teardown without a new cleanup path.

The existing Rust native CSI wire contract now mounts a separate registration
volume and a shared target-parent peer. It runs the unchanged stock Go protobuf
client, observes the peer's read-only flag, and asserts that observation after
normal lifecycle/restart cleanup. It also refuses a foreign mount at `csi/fs`
without changing its sentinel and requires an empty backing collection. No shared
Go client assertions, script contracts, scheduling or admission rules change.
The stock client gains an optional `-target-root`, retaining its existing default
of `<runtime>/targets`. Deployed restart checks select a directory under the
daemon pod's kubelet-visible pod directory, so their targets survive container
restart through the actual kubelet mount. A private runtime target is not a valid
substitute for that deployment test. Focused Go/Rust CSI contracts also pass
after the client extension, with the default behavior unchanged.
The original CSI-boundary regression fails with EXDEV before the fix and passes
after it. The mount-peer regression fails before the publication-order fix and
passes after it; the accepted failing control finishes normal cleanup before its
assertion. `rust-test-csi` then passes all four native contracts, including the Go
reference, plus CSI wire validation and daemon contracts.

Evidence lives under `/tmp/bpfman-rust-kind-xw2mfi2h/`. Diagnostic failures are
retained separately: `integration-tracepoint.log` records the original mount
failure and a failed test exit; `csi-regression-before.log` reproduces EXDEV;
`csi-readonly-before-clean.log` records the read-only peer failure with successful
cleanup. An earlier version of that negative test asserted before cleanup and
left ordinary fixture files; its log remains `csi-readonly-before.log`. After
confirming no mounts remained, only that exact owned fixture was removed. The
accepted regression observes first, cleans normally, and asserts last.

Before the final fresh-cluster run, the unchanged operator tests
`TestTracepointGoCounter`, `TestTcGoCounter`, `TestTcxGoCounter` and
`TestXdpGoCounter` passed against the development image, with their actual counter
assertions. Logs: `integration-tracepoint-fixed.log` and `integration-network.log`.
The stock CSI client's deployed lifecycle lane also passed. With the operator
propagation fix, an actual kubelet-created tracepoint workload retained exact
program/map/link state across a Rust container restart, kept increasing its
counter, and accepted a replacement workload pod before deletion; see
`workload-restart.log`. That run preceded the
read-only publication-order fix and is not strict read-only restart evidence.
Earlier diagnostic volumes were retained across repeated image/propagation
changes; subsequent map-identity conflicts are not accepted rerun evidence.
`fresh-restart-check.log` passed once with a bidirectional daemon runtime, but
`fresh-restart-check-repeat.log` then caught the overlapping mount layers; that
configuration is not accepted. The dedicated cluster was replaced again before
final acceptance, keeping all prior logs and using init-mounted bpffs from initial
deployment. `final-restart-check.log` and `final-restart-check-repeat.log` both
pass: the unchanged lifecycle assertions, strict read-only duplicate publication,
real Rust container restart, exact program/map identity and empty final program
inventory. `propagated-before.json`, `propagated-after.json` and
`propagated-restart.json` retain the last successful restart's observations.

Final accepted deployment uses `bpfman:rust-kind-final`,
`bpfman-operator:rust-kind-pins-fixed`, and
`bpfman-agent:rust-kind-acceptance`. The final cluster is created by the existing
`destroy-kind setup-kind` targets, with an unused task-specific registry name
so cleanup cannot remove a user's registry. `final-kind.log` and
`final-deploy.log` record setup, image loading and deployment. The final operator
mount layout is in place before its first daemon starts. Both strict restart
runs pass with the client target parent under
`/var/lib/kubelet/pods/<daemon-pod-uid>/bpfman-contract`; the native client retains
its original default target parent. The logs are `final-restart-check.log` and
`final-restart-check-repeat.log`.

The existing operator integration target then exits zero with all four unchanged
workload tests and their counter assertions:

| Existing test | Result | Test duration |
| --- | --- | --- |
| `TestTcGoCounter` | pass | 52.01 s |
| `TestTcxGoCounter` | pass | 36.40 s |
| `TestTracepointGoCounter` | pass | 23.25 s |
| `TestXdpGoCounter` | pass | 38.97 s |

The whole Go integration invocation takes 175.077 seconds, including setup and
cleanup. It uses the existing Make recipe, with the regex quoted for its shell
and dollar-escaped for Make:

```sh
export KUBECONFIG=/tmp/bpfman-rust-kind-xw2mfi2h/kubeconfig
direnv exec . make -C /tmp/bpfman-rust-kind-xw2mfi2h/operator \
  test-integration-local KIND=/home/aim/.nix-profile/bin/kind \
  BPFMAN_IMG=bpfman:rust-kind-final \
  BPFMAN_OPERATOR_IMG=bpfman-operator:rust-kind-pins-fixed \
  BPFMAN_AGENT_IMG=bpfman-agent:rust-kind-acceptance \
  'TEST="^Test(Tracepoint|Xdp|Tc|Tcx)GoCounter$$"'
```

`final-workload-restart.log` records a further successful check using the actual
local tracepoint example manifests: an existing kubelet CSI consumer stays alive
across a Rust container restart, its counter continues increasing, and the exact
program/map/link inventory remains unchanged. A replacement consumer pod then
publishes its own CSI volume successfully against those same objects. The
workload and application are deleted normally. `workload-restart-result.json`,
`workload-before-restart.json`, `workload-after-restart.json` and
`workload-counter.log` retain the final observations.

`final-audit.json` and `final-audit.log` record empty managed program/link/dispatcher
inventories, all owned pin/artifact collections, CSI backing directories and
application/state resources. No per-volume CSI bpffs mounts remain. The daemon
is ready and `csi.bpfman.io` remains registered with kubelet. Its empty host runtime
bpffs intentionally remains mounted for this running deployment; this is not a
claim that the cluster was undeployed. All CSI test volume teardown uses normal
unmount through the driver. The cluster is left running for inspection, with the
separate kubeconfig above. `final-cluster.json` captures its final resources.

Final verification:

- Both opt-in image builds exit zero and their version commands pass. Logs:
  `build-image-dev-final.log`, `build-image-source-final.log`,
  `final-dev-version.txt`, `final-source-version.txt`. KIND acceptance uses the
  development image; the source-built release image is build/smoke evidence.
- `direnv exec . make rust-check lint-make lint-dockerfile` exits zero:
  `rust-check-final.log`. All 90 discovered native cases run, the unchanged
  file/local-OCI acceptance corpus passes, and normal real-kernel fixture cleanup
  passes. Native wall time is 266.83 seconds. The gate includes the existing
  aya-obj development/test optimization override at level two.
- After extending the test client's target-parent selection, the focused CSI
  target exits zero again with unchanged default client behavior against both
  Go and Rust: `csi-target-root.log`. Its explicit Go lint reports zero issues:
  `csi-client-lint.log`. No production Rust source changes after the full gate.
- Both repository diffs pass `git diff --check`. Only the operator DaemonSet
  manifest is changed by this task in that checkout; its pre-existing Make,
  deployment image and environment changes are preserved.

This is bounded single-node KIND acceptance, not a multi-node/OpenShift or
physical-NIC/offload qualification. The operator's default signing configuration
verifies signatures but permits unsigned images; the earlier strict remote-image
checkpoint remains the evidence for forbidding unsigned admission. No Go daemon
Kubernetes comparison is claimed here. The remaining broad Go semantic/residue
comparison and those deployment boundaries remain cutover work. Default Go
packaging and production entry points are unchanged.

## Development image runtime decision (10 November 2026)

Retain Fedora Minimal with patchelf for `build-image-rust-dev`. The host binary
needs compatible glibc/libgcc ABIs, not identical Nix store paths or library
versions. The inspected host executable requires glibc symbols through
`GLIBC_2.39`; the tested Fedora runtime provides glibc 2.42. Only the image's copy
has its interpreter changed and host RPATH removed. The host executable remains
unchanged, and packaging does not compile Rust again. The binary remains
dynamically linked; patchelf does not make an incompatible ABI compatible.

A Nix runtime experiment used the same locked nixpkgs as the development shell.
It preserved the executable byte for byte and passed the full Rust gate and KIND
CSI restart/cleanup acceptance. Evidence remains under
`/tmp/bpfman-rust-nix-dev-j7850v3u/`; its full gate selected all 90 native cases,
completed the native suite in 264.62 seconds and passed normal fixture cleanup,
with the existing aya-obj development/test optimization override at level two.
That base supported the repository's pinned shell, not arbitrary prebuilt Nix
binaries. It added a separate image build/load without a demonstrated need for
an exact dependency closure in this local development workflow. Its uncommitted
Dockerfile, Make and flake changes are removed; no Nix Rust runtime package or
additional runtime target is retained.

Keep the Fedora runtime configurable through `DEV_RUNTIME_IMAGE` and execute
`--version` during packaging. That startup check catches missing loader/library
requirements but does not qualify every runtime path; the deployed CSI and
workload acceptance above remain the behavior evidence for the tested image.

The retained Fedora path is rebuilt as `bpfman:rust-fedora-dev` and requalified
in the existing single-node KIND cluster. Evidence is under
`/tmp/bpfman-rust-fedora-dev-oel0f68s/`. `build-and-lint.log` records successful
packaging, Make lint and Dockerfile lint. `binary-check.json` and
`runtime-check.log` confirm the host keeps its Nix loader, the container uses
`/lib64/ld-linux-x86-64.so.2` and Fedora libraries, and the container executable
has no RPATH/RUNPATH or Nix runtime dependency. The operator's existing image-load
workflow and supported Config select this image; `restart-check.log` records
unchanged CSI lifecycle/read-only duplicate-publication assertions, a real daemon
container restart, retained exact program/map identity and normal cleanup.
No Rust implementation changes follow the successful full gate recorded above.
`final-audit.log` confirms empty managed inventories, pins, artifacts, CSI volumes
and application states, with the Fedora daemon ready and CSI registered.

## Independent CSI and management-removal rehearsal (10 November 2026)

`bpfman csi` starts the permanent CSI Identity/Node endpoint independently. Shared
application construction is in `src/daemon.rs`; CSI composition, volume-error
projection, socket ownership and cleanup reporting are in `src/csi.rs`.
`src/serve.rs` retains the temporary management adapter and compatibility
composition for `serve --csi-support`, sharing the same active application with
CSI. Either combined-daemon service stopping still cancels its peer and joins
both services. CSI does not call the management API. Core runtime, kernel and
persistence implementations are unchanged by this separation.

The shared transport no longer imports management service types or registers
management methods itself. That registration and its `Handler` implementation
belong to the management adapter. The default `management-api` feature in the
CLI, frontend and protobuf crates retains existing behavior. Without that
feature, the management handlers/converters, `serve` module/command and bpfman.v1
message generation are absent; CSI messages and transport remain. Workspace
dependencies disable implicit frontend defaults, and the CLI forwards its feature
explicitly. The removal build selects only `-p bpfman`, avoiding workspace-wide
feature unification. An architecture contract prevents application crates from
reaching either protocol frontend or the gRPC transport dependency.

The CSI-only process test occupies the management socket, makes image/trust
cache paths unusable and supplies an invalid unused signing identity regexp.
CSI must still pass the stock Identity/Node client, preserve the foreign socket
and cache sentinel, and clean its own socket across SIGTERM/SIGINT and reopening.
The first control found that telemetry startup called general configuration
validation, admitting signing policy before CSI ran. Configuration now separates
logging parsing from image-policy admission; ordinary CLI/management commands
retain full policy validation. The failed control is retained as
`csi-only-before-logging-fix.log`.

`make rust-test-csi-only` builds without default features and runs the CSI wire
validation, process contracts and native standalone CSI lifecycle. The existing
stock Go client's optional `-bpfman`/`-bpfman-config` selects direct CLI
load/list/unload instead of management RPCs. Its existing CSI assertions are
unchanged, including fsGroup, read-only duplicate publication, concurrent calls,
foreign mounts, busy cleanup/retry, map lifetime through unload and restart.
The native fixture additionally requires a live persisted program and identical
kernel program/map observations across restart, propagated read-only flags,
empty inventories/artifacts and normal unmount. This standalone case also joins
the regular default-feature native gate; existing management/combined-daemon and
Go reference cases remain there.

Evidence is under `/tmp/bpfman-csi-separation-fcv59j66/`. A disposable source copy
at `without-management-source/` physically removes the management `service.rs`,
`service/attach.rs`, `convert.rs`, CLI `serve.rs`, and shared `proto/bpfman.proto`.
The CSI-only build and all the focused contracts pass from that copy:
`removed-source.log`. `removed-source.json` records the deleted paths.
`removal-proof.json` checks absence of management route strings, service symbols
and bpfman.v1 message symbols in the resulting executable. The selected Cargo
feature tree has no `management-api` activation. The binary is retained as
`csi-only-bpfman`. This is a build with management disabled and its production
source files absent, not a final workspace deletion patch: the default feature,
Go reference implementation and checked-in Go wire fixtures remain available.

That physical-removal control also exposed test-setup coupling: the broad Rust
fixture prerequisite list tried to regenerate management IDL for Go helpers.
The focused target now builds only its CSI client and tracepoint fixture; the
Go tool owns helper source freshness using the checked-in wire fixtures.
`removed-source-before-fixtures-fix.log` retains the failed control. No original
CSI assertions or `.bpfman` contracts are weakened or skipped in default builds.

The final default `direnv exec . make rust-check lint-make` exits zero:
`rust-check.log`. All userspace, architecture, fault/cancellation and process
contracts, strict all-feature Clippy, doctests and warnings-denied Rustdoc pass.
The native runner discovers/selects/passes all 91 cases in 257.43 seconds, including
the original management gRPC and combined-daemon cases and new standalone CSI
case, with normal real-kernel fixture cleanup. The existing aya-obj development/
test optimization override remains at level two. Explicit Go client lint reports
zero issues (`csi-client-lint.log`). The default build is restored after the
management-free rehearsal; production Rust sources do not change after the full
gate. All code remains in the independent workspace, with no dependency upgrades.

The default binary is packaged through the existing Fedora development target
as `bpfman:rust-csi-separated` (`build-image.log`), loaded with the existing operator
Make workflow and selected through its supported Config. The task-owned KIND
agents are paused for native lifetime acceptance and restored with that image
(`deploy.log`). This deployment retains the management API for the current Go
agent; the removal rehearsal does not claim that the existing agent can operate
without management RPCs. Agent migration and default cutover remain separate work.
`kind-restart.log` records successful deployed lifecycle, strict read-only repeat
publication and actual container restart with exact program/map identity retained.
The existing operator mount layout and stock CSI assertions remain unchanged.
`final-audit.log` confirms empty managed inventories, pins, artifacts, CSI volumes
and application states, with the daemon ready and CSI registered. Its empty
runtime bpffs remains mounted for the running deployment. This is single-node
KIND evidence; the management-free variant is qualified by the native removal
rehearsal, not a management-free deployment of the current Go agent.

## Full operator local integration run (10 November 2026)

The operator's unchanged `test-integration-local` target was run without a test
filter against `bpfman:rust-csi-separated`, containing the production changes
committed as `874cedbd5`. It uses the same temporary operator checkout, dedicated
`bpfman-rust-acceptance` KIND cluster, explicit task kubeconfig, operator image
`bpfman-operator:rust-kind-pins-fixed` and agent image
`bpfman-agent:rust-kind-acceptance` as above. The temporary checkout's test sources
match the user's operator checkout. No image rebuild was necessary after the
commit because the deployed image already contains those source changes.

Ten of eleven tests pass: the kprobe, TC, TCX, tracepoint, uprobe and XDP counters;
all three TC/TCX/XDP link-priority tests; and the same-name application test across
two namespaces. The priority tests execute the existing hidden `bpfman get link`
alias inside the Rust container and parse its text output successfully. Rust
already provides both hidden `get link` and `get program` aliases, routed through
the ordinary noun-first implementations; no compatibility shim is needed.

`TestApplicationGoCounter` fails after 308.51 seconds waiting for its userspace
pod. All six BPF programs load and attach successfully, but CSI rejects
`tracepoint_stats_map` for `app-counter`. The lowest-ID live matching program is
`kprobe_counter`. Its map directory and durable `map_inventory` contain all six
public shared maps, while its kernel `map_ids` reports only the maps used by that
function. `MapVolumes::publish` incorrectly requires every requested public map
to occur in that function's kernel membership. Go selects the same lowest-ID
program but publishes requested pins from its map directory without that
membership restriction. This is a Rust CSI compatibility gap, separate from CLI
alias support. The next fix should admit legitimate published maps while retaining
exact map identity checks and conservative handling of older provenance; it
should preserve lowest-ID selection rather than search other matching programs.

The legacy Rust implementation confirms this map-publication contract.
`bpfman-api/src/bin/rpc/storage.rs` takes the first live program matching
`bpfman.io/ProgramName`, reads its `map_pin_path`, and opens/re-pins each requested
map directly from that directory. It does not check the selected function's
kernel map IDs. The legacy batch loader uses one loaded ELF object for its
programs, and `bpfman/src/lib.rs` pins all eligible object maps for each map owner,
not just maps referenced by the selected function. The new CSI membership
restriction therefore diverges from both Go and legacy Rust. Preserve the new
idempotent publication and consuming cleanup behavior when correcting it; the
legacy CSI handler does not supply those guarantees.

The full Go test invocation takes 591.416 seconds and exits nonzero; this is
diagnostic evidence, not an accepted full-suite result. Production sources and
test assertions remain unchanged. Evidence is under
`/tmp/bpfman-operator-local-hboy_v0m/`: `command.json`, `integration.log`,
`result.json`, `tests.json`, `programs.txt`, `app-state.txt` and
`selected-provenance.json`. Normal suite cleanup completes. `audit.log` and
`final-audit.json` confirm empty program/link/dispatcher inventories, owned pins,
artifacts, CSI volume mounts and application states; the daemon remains ready
and CSI registered. The user's source changes and default kubeconfig are retained.

## CSI public map acceptance and regression coverage (10 November 2026)

The map-publication regression above is corrected in `MapVolumes`. The selected
program's confined load provenance supplies its public map names and exact kernel
IDs, independently of which maps that function uses. Observed source pins must
match those names and identities. Missing or unrecorded names return NotFound;
replaced identities return FailedPrecondition. Invalid provenance remains a backend
error rather than triggering fallback. Older artifacts without a map inventory
retain the previous conservative live-kernel-membership rule. Selection still
uses the lowest-ID live metadata match; later matches never supply missing maps.
The Aya adapter reuses its existing provenance decoder through an optional kernel
observation capability. No persistence format, load semantics, mount interpreter,
CSI idempotency, cleanup/retry policy or frontend dependency changes are needed.

Coverage previously missed the composition: `.bpfman` scripts exercise map
loading/sharing without CSI publication; the CSI frontend test uses a backend
stub; and the shared wire and native admission tests use a one-function,
one-map tracepoint fixture. Loading that fixture twice checks metadata selection
without distinguishing public maps from per-function use. Earlier operator
acceptance explicitly selected four individual counter tests and omitted the
combined application. Those passes did not establish combined-application CSI
compatibility.

The new local `csi_public_maps.bpf.c` fixture contains two functions and two public
PinByName maps. Each function uses exactly one map, while both maps are published
with each selected program. New tests explicitly establish that difference
before testing CSI, so a future fixture change cannot erase the regression:

- Five runtime unit tests cover public-map admission, unavailable kernel map
  membership with valid inventory, replacement, missing/unrecorded names, an
  authoritative empty inventory and conservative legacy evidence.
- `sqlite_csi_published_map_identity` uses real SQLite, provenance, maps, pins
  and mounts. It covers both exact published identities, no selection fallback,
  missing/replaced/injected aliases, malformed or mismatched provenance, and
  artifacts with either old provenance or no provenance. Test-injected aliases
  are removed and original evidence restored before assertions; normal unpublish
  and unload prove empty owned artifacts.
- The shared Go wire client exercises the same publication and duplicate-mount
  assertions against Go, combined Rust and standalone Rust CSI. CLI fixture
  management now accepts a batch of file-backed tracepoints. Cleanup runs before
  returning a failed assertion, including the pre-fix control.
- Go's own e2e suite adds
  `TestCSIDriver_PublishesObjectMapsUnusedBySelectedFunction` using the same ELF.
  It verifies lowest-ID selection, distinct per-function membership, both exact
  published IDs, duplicate publication and normal mount/directory cleanup.

The shared regression passes against Go and fails against both Rust daemon forms
before the fix (`before-fix.log`). The accepted focused run passes all six CSI
native cases and normal fixture cleanup (`focused-final.log`), and all 12 Go CSI
e2e tests pass (`go-csi.log`). No existing `.bpfman` assertions or labels change.
Evidence is under `/tmp/bpfman-csi-public-maps-rg3eyqm6/`, with command/result JSON
beside each log. Intermediate compiler/lint failures are diagnostic only.
Go lint of the changed sources reports zero issues (`go-lint-changes.log`). The
initial full e2e package lint found a pre-existing missing `t.Parallel()` in
`TestDebug_DetachDeferral_Kretprobe` (`go-lint.log`). That diagnostic now declares
parallel execution: it reserves a private kernel-module slot and uses scope-local
runtime assertions. Full e2e/shared-client lint reports zero issues
(`go-lint-final.log`). All 14 selected CSI, detach-diagnostic and kprobe lifecycle
tests pass three repetitions with four parallel slots and the race detector
(`go-parallel.log`). The diagnostic's timing observations and assertions are retained.

Final `direnv exec . make rust-test-csi-only rust-check lint-make` exits zero
(`full-check.log`). The management-free build and shared CSI regression pass;
the subsequent default build passes all userspace/architecture/fault/process
contracts, strict all-feature Clippy, formatting, warnings-denied documentation,
and all 92 discovered/selected native cases. The native suite takes 274.30 seconds
with the existing aya-obj development/test optimization at level two, and both
owned fixture cleanup checks pass. Production code remains unchanged after this
gate.

The normal Fedora development image target packages the corrected host build as
`bpfman:rust-csi-public-maps` (`image.log`), image ID
`sha256:302ba95321e778a860f1eab3bb7fc08fce402917b5b3a72e76b68c217b6814aa`.
The existing operator image-loading target and supported Config select it in the
dedicated KIND cluster, restoring the paused operator/daemon (`deploy.log`).
`image.json` and `deployed-pod.json` record matching local and deployed image IDs.
The operator's unchanged `test-integration-local` target then passes all eleven
tests without a filter in 307.124 seconds (`operator-integration.log`,
`operator-tests.json`). The formerly failing combined application passes in
25.53 seconds with actual nonzero kprobe, TC, TCX, tracepoint, uprobe and XDP
counter assertions. All three priority tests retain their hidden `get link`
checks.

`kind-restart.log` additionally passes the shared CSI client, including the new
public-map fixture, strict read-only duplicate publication and an actual Rust
container restart with exact program/map identity retained. The task-owned
cluster remains deployed with the corrected image. The separate kubeconfig and
the user's unrelated operator source edits remain untouched.
`final-audit.log` confirms empty managed program/link/dispatcher inventories,
owned pins/artifacts, CSI volume mounts and application states, with the daemon
ready and CSI registered. Its empty runtime bpffs remains mounted for the live
deployment. This is bounded single-node KIND acceptance.

## Request-correlated RPC telemetry (10 November 2026)

The shared synchronous transport now owns request correlation for both temporary
management RPCs and permanent CSI. It assigns a process-wide monotonic request ID,
method and execution-class span at admission, and carries the span and the
embedding caller's tracing dispatcher into operation workers and the cancellation
monitor. Downstream runtime/store/kernel/lock spans inherit that request. No
correlation fields enter domain requests, persistence or protobufs. Subscriber
ownership stays in the CLI; CSI gains no async runtime or management dependency.

Successful mutations and teardown log at INFO; reads/probes, admission/rejection,
expected statuses and deduplicated cancellation reasons log at DEBUG. Unexpected
Internal/Unknown/DataLoss completions log at ERROR, as does unresolved management
cleanup ownership with its recovery kind. Completion events retain explicit
method/request IDs when DEBUG read spans are filtered. Program and link IDs and
validated CSI volume IDs connect related calls. New transport/adapter telemetry
does not render request bodies, metadata/context, target paths, credentials or
free-form status messages. The CLI's existing HTTP TRACE ceiling is unchanged.

Completion events separate queue delay, execution and total server time, preserve
the handler's actual status when cancellation races success, and record whether
the local response/status enqueue succeeded. Enqueue success does not prove
client receipt. Cancellation reasons reflect the transport's first observation:
deadline, client disconnect or shutdown. IDs reset on process restart; distributed
trace propagation is outside this slice. `--log=info,server=debug,manager=debug,lock=trace`
selects these events through the existing CLI policy; `server` maps to
`bpfman_api`, including CSI and shared transport.

Six real Unix-socket tests cover overlapping worker ancestry and distinct IDs,
queue saturation with independent reads, size rejection, unexpected and expected
error levels, payload/status redaction, deadlines, shutdown, disconnected clients,
filtered read errors and CSI volume identity/context/secret redaction. The tests
bind under a local subscriber and serve on an uninstrumented thread, so they
detect missing dispatcher propagation that a global test subscriber would hide.

`direnv exec . make rust-check` exits zero in 326.294 seconds, including strict
all-target/all-feature Clippy, formatting, userspace/architecture/fault/process
contracts, warnings-denied documentation and all 92 native cases. Native execution
takes 257.09 seconds with the existing aya-obj optimization at level two, and
normal fixture cleanup passes. `make rust-test-csi-only` also exits zero, including
native standalone CSI lifecycle/restart and normal cleanup without management
support. The deliberately blocked teardown in that CSI contract now produces a
correlated Internal completion; it remains an expected test scenario.

Evidence is under `/tmp/bpfman-rpc-telemetry/`, with commands, logs and result JSON.
The initial gate stopped on two test-only Clippy findings, corrected before the
successful full gate. The Fedora development image packages the default-feature
host build as `bpfman:rust-rpc-telemetry`, image ID
`sha256:6404db89412ef63e8a8e5c17ea40baa8724c3d80ae4ba6307337d626af46845e`.

The dedicated KIND cluster repeats the unchanged complete operator suite using
the preceding Go comparison image, then that Rust image; the operator and agent
images remain the same. Both images pass all eleven tests and subsequent audits
for empty program/link/dispatcher inventories, owned pins/artifacts, CSI volume
mounts and application states. The daemon remains ready with CSI registered.
`kind/{go,rust}/deployed-pod.json` and `image.json` record matching local/deployed
image IDs. The separate kubeconfig and user's operator source edits are preserved.
Rust enables `info,bpfman_api=debug,bpfman_runtime=debug,bpfman_lock=trace` for the
diagnostic capture; Go retains INFO. This is deployment acceptance and diagnostic
evidence, not a controlled performance benchmark.

Package times are Go 544.367 seconds and Rust 581.853 seconds (6.9% longer).
Test bodies total 429.15 and 456.74 seconds; setup/global cleanup account for
the remaining 115.217 and 125.113 seconds. The preceding comparison measured
392.243/507.377 seconds; even the Go baseline changes substantially between these
single sequential runs. A stable performance ratio or attribution to the Rust
server is not established by these suite timings.

`kind/rpc-summary.json` verifies 1,808 admissions, execution starts and completions
with consistent method/request ancestry. Statuses are 1,784 OK, 21 expected
NotFound observations and three cleanup-time Internal Attach failures. Both Go
and Rust observe those three uprobe attach retries after the userspace target
disappears during global cleanup; Rust correlates the runtime failures with the
completion/program IDs and reports zero unresolved cleanup effects. All local
response enqueues succeed; this workload does not trigger cancellation or queue
rejection. Those branches remain covered by the six socket regressions.

Summed handler execution is 18.729 seconds, including 14.320 seconds in 24 Loads
and 2.872 seconds in 1,600 Gets. The longest handler is a Load at 2.626 seconds.
Timestamp-derived handler intervals overlap, with a peak of two in this workload;
the overlapping-worker socket test independently verifies concurrency with an
explicit synchronized release. Queue maxima are 1.088 ms for Load, 1.988 ms for Get and
0.273 ms for Attach. Unload reaches 19.730 ms and CSI unpublish 19.678 ms,
consistent with the existing 20 ms queue polling. Workers release the receiver
mutex before calling handlers; runtime mutations still serialize under writer
authority, while reads bypass it. Most suite wall time lies outside handler
execution, and observed queue delay is small. Queue scheduling is unchanged.
Correlated downstream captures include 9,745 runtime and 670 lock events, plus
program/link/volume identity fields.

The new live inventory confirms owner `bpfman` for all six application functions
through both images, closing the deployment check for the preceding attribution
fix. All six OCI digests, kernel tags and translated sizes match. Matched initial
60-second deltas are Go/Rust: kprobe 704,059/712,646, TC/TCX/XDP packets
1,278/1,533 per hook, SIGUSR1 59/60 and uprobe 60/60. Within each run all three
network-hook deltas agree; all application counters are monotonic and advancing.
Userspace image digests match across all eight workload namespaces, and captured
counter logs contain no map-read errors. Full logs retain later cumulative/shared
map counters; those are not exact equality assertions. Observation races before
pod startup or after deletion are retained separately (four Go, five Rust).
`kind/comparison-verification.json`, `reported-owner-comparison.json`,
`application-bytecode-comparison.json`, counter/test/RPC summaries and both final
audits provide the machine-checked evidence.

### Go timing diagnostic (10 November 2026)

The follow-up adds a small shared unary timing interceptor in
`internal/rpctelemetry`, wired into both Go management and CSI. It emits a
process-wide request ID, method, status, fractional-millisecond execution time and
observed context cancellation on every completion at INFO. Existing management
operation IDs and status/error behavior remain intact; request/response bodies and
free-form errors are absent from the new records. Go has no application worker
queue at this boundary, so no queue/delivery observation is fabricated. The
original comparison left the Go changes uncommitted; they are now retained in a separate
commit from the Rust work. The original patch is captured in
`/tmp/bpfman-go-rpc-timing/go-instrumentation.patch`.

Race-enabled focused tests, the full ordinary `make test RACE=1` target and lint
of all changed Go packages pass. Deterministic clock tests verify duration,
concurrent execution and distinct IDs across listener instances, redaction, and
preservation of both successful and failed results when cancellation races them.
The standard static Fedora source build produces `bpfman:go-rpc-timing`, image ID
`sha256:ddc125687710203c29b53f6cfaad1dc9c999b5b62465439e7b18c38c58e53fab`,
from a tracked-source snapshot plus only the Go timing patch. The Rust image
remains the same `6404db89412e...` build above, with no Rust implementation changes.

A fresh paired KIND run passes all eleven operator tests for both images, their
normal teardown audits, matching userspace/bytecode image identities and kernel
tags, owner attribution and advancing counter checks. Successful management work
matches exactly: 24 Loads, 27 Attaches, 30 Unloads and one Detach. Additional
cleanup-time uprobe attach retries differ (two Go, one Rust), with target absence
in both cases and no final residue. The logs account for contiguous request IDs
on all 1,875 Go and 2,001 Rust completions. Go observes 1,857 OK, 16 CSI NotFound
retries and two Internal Attach outcomes; Rust observes 1,979 OK, 21 CSI NotFound
retries and one Internal Attach outcome. Neither lane observes cancellation in
this deployment workload; Rust accepts every local response enqueue.

| Metric | Go | Rust |
| --- | ---: | ---: |
| Suite package time | 307.713 s | 298.496 s |
| Completed RPCs | 1,875 | 2,001 |
| Summed handler execution | 13.501 s | 20.150 s |
| Get calls | 1,691 | 1,803 |
| Get median / p95 | 0.739 / 1.100 ms | 2.514 / 3.554 ms |
| Load median / sum | 26.073 ms / 10.803 s | 42.325 ms / 13.716 s |
| Successful Attach median | 7.516 ms | 22.372 ms |
| Unload median execution | 7.914 ms | 29.155 ms |
| Successful CSI publish median | 22.642 ms | 3.342 ms |

The aggregate handler difference is 6.649 seconds: Get contributes 3.248 seconds,
Load 2.913 seconds, with smaller differences elsewhere, including 0.515 seconds
less CSI publish execution in Rust. Get medians for each of the six identical
application functions also differ consistently: 0.705–0.757 ms in Go and
2.371–2.486 ms in Rust. This avoids interpreting a differing program mix as the
entire Get gap. Rust's maximum observed application queue delay is 20.149 ms.
The reversed suite-time ordering, despite more Rust handler time, reinforces that
these operator timings do not establish a stable daemon performance ratio.

Existing Rust spans narrow the Get follow-up: all 1,803 Gets include a
`link.list_records` scope averaging 1.123 ms (2.024 seconds summed). The runtime
reads/decodes all link records and dispatcher groups, then filters by program;
Go queries links by program ID. Both implementations scan program records for map
membership. The link path is a concrete profiling/query-shape candidate, not a
proven explanation for the whole difference. Load stages show 10.227 of Go's
10.803 seconds between correlated image-resolution/pull logs. Rust's runtime load
batch scopes sum to 0.806 seconds; 12.910 seconds lie outside them, including image
preparation/validation and response projection. Those scopes do not isolate
network time from preparation.

These are current-build diagnostic observations. Go's unary interceptor measures
after protobuf decoding and before encoding/sending; Rust includes protobuf
conversion and local response enqueue. Go is optimized; Rust is the development
profile with aya-obj at level two and detailed runtime/lock logging. Rust span
timings also include instrumentation overhead. Release/profile and logging
controls are needed before attributing a latency gap to architecture or selecting
an optimization. Queue scheduling, runtime behavior and Rust implementation are
unchanged by this diagnostic.

Full evidence is under `/tmp/bpfman-go-rpc-timing/`, including commands/results,
source snapshot/patch, `kind/rpc-comparison.json`, per-function Get distributions,
`rust-get-span-summary.json`, `load-stage-summary.json`, both full suite logs and
final inventory/mount audits. The task-owned cluster remains clean and ready on
the same Rust image; the user's separate operator edits and kubeconfig remain
untouched.

### Rust debug/release control (10 November 2026)

A fresh debug control and a release build use identical Rust source, Fedora base
layers, container configuration, operator/agent images and logging:
`info,bpfman_api=debug,bpfman_runtime=debug,bpfman_lock=trace`. The debug image is
the existing `6404db89412e...` binary under a fresh tag to restart its process;
the release image is `bpfman:rust-rpc-release`, ID
`sha256:09b75b145a3529efb405c436658b2c495e57dc593d3ef4e2914f547d69ca966b`.
The normal `build-image-rust-dev RUST_BUILD_PROFILE=release` target builds the
host workspace once with Cargo release defaults, then copies and patches the
binary's loader inside the development Dockerfile. Image build time is 94.067
seconds. The debug profile retains its existing aya-obj opt-level=2 exception.
Source fingerprints and the preceding debug-image patch verify identical Rust
implementation inputs; no implementation changes or commits accompany this run.

Both profiles pass all eleven unchanged operator tests and subsequent cleanup
audits. Successful management work matches: 24 Loads, 27 Attaches, 30 Unloads and
one Detach. All six application OCI digests, kernel tags, translated sizes and
owner fields match, as do userspace image digests in all eight workload namespaces.
All application counters advance monotonically, without captured map-read errors.
Matched initial 60-second deltas are debug/release: kprobe 858,129/820,461,
TC/TCX/XDP packets 1,644/1,545 per hook, SIGUSR1 59/59 and uprobe 60/60.

| Metric | Fresh debug | Release | Previous Go reference |
| --- | ---: | ---: | ---: |
| Suite package time | 286.319 s | 286.989 s | 307.713 s |
| Completed RPCs | 1,905 | 2,040 | 1,875 |
| Summed handler execution | 17.235 s | 15.316 s | 13.501 s |
| Get median / p95 | 1.775 / 2.403 ms | 0.492 / 0.706 ms | 0.739 / 1.100 ms |
| Load median / sum | 32.877 ms / 12.562 s | 26.904 ms / 13.165 s | 26.073 ms / 10.803 s |
| Successful Attach median | 18.358 ms | 12.805 ms | 7.516 ms |
| Unload median execution | 23.527 ms | 16.319 ms | 7.914 ms |
| Successful CSI publish median | 2.338 ms | 1.366 ms | 22.642 ms |

Release reduces median Get execution by about 3.6 times in this paired control.
The improvement holds for each of the six application functions: debug medians
range from 1.652 to 1.828 ms, release from 0.455 to 0.554 ms. Nested
`link.list_records` median span time falls from 0.758 to 0.188 ms; `program.get`
falls from 1.542 to 0.452 ms. The earlier debug-versus-optimized-Go Get gap is
therefore not evidence of a fundamental architecture problem. Go remains a
previous-run reference with a different protobuf/response timing boundary;
these observations do not establish an overall language performance ranking.
Load totals remain variable and dominate aggregate execution. Suite wall time
does not track the substantial improvement in per-call Get execution.

Both fresh Rust logs verify contiguous process-local request IDs, matching
admission/start/completion ancestry, runtime/lock DEBUG/TRACE coverage, successful
local response enqueue and no observed cancellation. Queue maxima are 19.505 ms
in debug and 19.986 ms in release. Debug reports 1,882 OK, 20 CSI NotFound and
three Internal Attach completions; release reports 2,018 OK, 20 CSI NotFound and
two Internal Attach completions. The Attach failures again follow userspace
target disappearance during cleanup, with zero unresolved cleanup effects.
Release also logs one operator finalizer resource-version conflict; subsequent
cleanup removes all application/state resources. Observation startup/deletion
races are retained separately (seven debug, three release). Both final audits
verify empty program/link/dispatcher inventories, owned pins/artifacts and CSI
volumes, with the release daemon ready and CSI registered.

Small-cluster latency does not establish scalability. Rust Get currently reads
all program records for selection/map membership and all link records before
filtering by program, including dispatcher decoding, grouping and sorting. Go's
link selection uses the existing `links(kernel_prog_id)` index, with an expected
lookup shape of O(log L + K) for L stored links and K matches; Go still scans
program records for map membership. Rust's `bpfman_model::tcx_positions` also
computes each TCX rank by scanning the complete TCX list, making that step O(T²)
for T TCX links. This is concrete implementation work to address, even though
release removes the measured Get disadvantage at this inventory size. A follow-up
should measure increasing inventories, derive ranks without repeated scans, and
introduce backend-independent targeted reads. Preserve full dispatcher validation,
same-hook TCX ordering, fresh-snapshot semantics and cancellation; filtering rows
before those checks must not silently weaken observation or recovery contracts.

Evidence is under `/tmp/bpfman-rust-release-timing/`: build commands/results,
362 unchanged Rust source fingerprints, both full suite/counter logs and cleanup
audits, `kind/profile-comparison.json`, per-function and nested-span distributions,
`kind/comparison-verification.json` and `verification.json`. The task-owned cluster
remains clean and ready on the release image. At that checkpoint, Go
instrumentation and Rust telemetry remained uncommitted; the user's operator
edits and kubeconfig remain untouched.

### SQL-scoped program observations (10 November 2026)

The portable store contract now offers `read_record(program_id)` and
`read_links_by_program(program_id)`. Get and load-response observation use the
single-program snapshot; program-scoped link listing uses the targeted link read.
SQL, prepared statements and persistence rows remain private to the SQLite
adapter. No transport-specific optimization or dependency enters the runtime.

The program read selects one primary-key record, its indexed link identities and
its map-set user IDs in one transaction. It decodes only the selected full record,
with compatibility checks on every fresh snapshot. Map-set membership is selected
in SQL rather than by decoding every stored program. Selected corruption remains
an error; unrelated record payloads need not decode. Whole-inventory reads retain
full validation, and all reads continue to bypass the runtime writer lock.

Link selection uses `idx_links_by_prog`. XDP and TC reads obtain and validate all
members of each selected dispatcher before returning program matches, using the
existing attach-point indexes. TCX includes peers on the selected namespace,
interface and direction before deriving ranks, including pending intent. Fixed
statement variants replace nullable-OR predicates for dispatcher-key/link-ID
selection, letting SQLite use its indexes. All values remain bound parameters.
TCX rank calculation uses sorted keys and partition points instead of repeated
linear scans, reducing that step from O(T²) to O(T log T).

Schema 2 remains unchanged. It has no map-set membership index or TCX hook index;
those SQL selections still scan their relevant tables. This change eliminates
whole-inventory payload decoding from single-program observation, not every scan
or every dependency on inventory size. Additional indexes require coordinated
schema work rather than implicit read-time mutation. Complete dispatcher and
same-hook TCX validation still require their relevant context.

Seven new regressions cover actual SQLite query plans, selected-record and
relationship equivalence/freshness, schema rechecking, selected versus unrelated
corruption, complete XDP/TC sibling validation, pending TCX peers, hook isolation,
priority/ID ties and rank stability. Fault decorators forward the new operations
through their existing failure points, retaining post-commit and cancellation
coverage. The complete `make rust-check` gate passes in 337.837 seconds, including
strict Clippy, userspace/fake/process/architecture contracts, all 92 native cases,
normal fixture cleanup and warnings-denied documentation. Native time is 260.14
seconds. Initial attempts caught test-only lint/category mistakes and a corruption
fixture blocked by foreign-key enforcement; these are corrected in the passing
gate, without weakening production validation or existing acceptance contracts.

The standard development Dockerfile packages the release binary as
`bpfman:rust-sql-observation`, image ID
`sha256:c1761c96ff5c0bfcf728bb3cc52ade907f469bf57a986b57e3616d3898da09dc`.
Build/package time is 23.098 seconds. The dedicated KIND deployment verifies that
exact image ID, with the same Fedora base, operator/agent images and detailed
logging as the preceding release control.

The unchanged full operator suite passes all eleven tests in 285.532 seconds;
final audits show empty programs, links, dispatchers, owned pins/artifacts, CSI
volume mounts and application/state resources. The release daemon remains ready
with CSI registered. Six application OCI digests, kernel tags, translated sizes
and owner fields match the preceding release run, as do userspace digests across
all eight workload namespaces. Initial 60-second counter deltas before/after are
kprobe 820,461/826,549, TC/TCX/XDP packets 1,545/1,554 per hook, SIGUSR1 59/59 and
uprobe 60/60. All application counters advance monotonically without captured
map-read errors.

| Metric | Previous release | SQL-scoped release |
| --- | ---: | ---: |
| Suite package time | 286.989 s | 285.532 s |
| Completed RPCs | 2,040 | 1,927 |
| Get calls | 1,847 | 1,726 |
| Get median / p95 | 0.492 / 0.706 ms | 0.309 / 0.491 ms |
| Get maximum | 1.771 ms | 4.074 ms |
| Summed handler execution | 15.316 s | 14.618 s |
| Load median / sum | 26.904 ms / 13.165 s | 27.936 ms / 12.732 s |
| Successful Attach median | 12.805 ms | 14.577 ms |
| Unload median | 16.319 ms | 16.728 ms |
| Successful CSI publish median | 1.366 ms | 1.374 ms |

Get median and p95 decrease in this sequential release comparison. Each of the
six identical application functions also has a lower Get median: before
0.455–0.554 ms, after 0.273–0.346 ms. The larger single Get outlier and varying
request totals reinforce that this is deployment evidence, not a controlled
scaling benchmark or a claim that every operation improved. Image preparation
continues to dominate total handler execution. The more durable result is the
query-plan and decoding-boundary proof, with preserved lifecycle behavior.

The new run verifies all 1,927 request IDs and ancestry, successful local response
enqueue and no observed cancellation. Statuses are 1,903 OK, 21 CSI NotFound and
three cleanup-time Internal uprobe Attach outcomes after target disappearance,
with zero unresolved cleanup effects. There are no other agent error messages.
Queue delay peaks at 19.140 ms. Eight observation startup/deletion races are
retained separately; final cleanup passes normally.

Evidence is under `/tmp/bpfman-sql-observation/`, including source/patch provenance,
all gate attempts and their results, `rust-check-4.log`, image build/deployment
records, the full operator log, counter/image comparisons, RPC/per-function
summaries and final audits. `verification.json` checks all 364 Rust input hashes
remained stable, successful gate/deployment results, matching runtime base/logging
and unchanged Go diagnostic files. No commits were made; the user's operator
edits and kubeconfig remain untouched.

### Schema 3 observation indexes (10 November 2026)

Go migration `00003_index_observations.sql` adds an index on
`managed_programs(map_set_id)` for map-set user reads and an index on
`link_tcx_details(nsid, ifindex, direction, priority)` for same-hook TCX
selection. The latter also orders links by priority and detail-table ID.
Go's TCX interface query now orders by `td.id` after priority; the join
equates it to the previously used `l.id`, so the result order is unchanged.
Neither index changes stored rows or link identity.

Go advances existing databases through Goose. Rust creates schema 3 for new
databases and requires version 3 on every open/read; it does not upgrade an
existing version-2 database. This version boundary is intentional for this
migration.
Tests cover a populated Go version-2 database migrating to version 3,
retained rows, and query plans for map-set, TCX peer and Go TCX ordering;
Rust fixtures use the authoritative Go migrations and check the new indexes.

The complete `make rust-check` gate passes, including all 92 real-kernel cases.
The gate now rebuilds its Go CLI helper so a stale schema-2 binary cannot be
used for cross-implementation cases. The release image
`bpfman:rust-schema3` has ID
`sha256:7c28c9b17de0ce20d8f7e8acafee1433b1ed2df39b4cccbb7c37ac51b59f4f62`.
An isolated KIND cluster runs this exact image and passes all eleven local
operator integration tests. Final audit finds empty managed inventories,
pins, CSI mounts and application resources, with daemon ready and CSI
registered. Logs and audit output are under `/tmp/bpfman-schema3-kind/`.

### Broad Go/Rust script comparison after schema 3 (10 November 2026)

The previous broad Go failure was reproducible only with isolated-runtime
residue auditing: both rejected TC attaches over a foreign classic ingress
qdisc left an empty staged dispatcher revision directory. Go pins the staged
dispatcher before `CreateTCFilter` checks the qdisc. Failed TC rebuilds now
remove the staged dispatcher pin and its revision directory, including when
pinning itself fails. Directory removal requires it to be empty, preserving
any retained extension link pins if their cleanup fails. The existing
`TestTC_RejectsAttachOverForeignIngressQdisc` passes with the unchanged
residue check; a filesystem unit test guards nonempty directory preservation.
The foreign qdisc remains untouched.

The current Go binary passes the full shared `!external,!rust-only` corpus with
isolated runtimes in both file and local-image modes: 146 script files pass and
none fail in each run. The one eligible Go skip is
`TestTC_ClsactReclaimedOnLastDetach`, because Go's production policy leaves
owned clsact reclamation disabled. Rust's focused real-kernel target runs the
same selector and passes both file/image corpus cases, with normal fixture
teardown; Rust enables its existing clsact-reclamation capability. This is a
shared behavioral comparison with one stated policy difference, not a claim
that Go and Rust have identical clsact policy. Remote signed-image acceptance,
KIND deployment and database migration have separate evidence above.

The focused Go script fails before the rollback fix and passes afterward.
`direnv exec . make test RACE=1` and `make lint-go` pass. The first race-suite
attempt was blocked by the session sandbox denying a localhost `httptest`
listener in the unrelated OCI package; the host-access rerun passes. Logs are
under `/tmp/bpfman-schema3-parity/`: `go-file-final.log`, `go-image.log`,
`rust-corpus.log` and `go-test-race.log`.

### Shell error handling checkpoint

Both shell drivers validate fixture-pool provenance while holding the slot lock.
A fresh empty lockfile can be claimed. A corrupt record fails closed and remains
available for diagnosis. The unlocked ordering scan can still use file timestamps
when a concurrent writer makes the record unreadable.

Go reports adapter-file write, close and removal failures, retains cleanup
errors alongside the primary failure, and drains all deferred commands when
output forwarding fails. Rust reports destructor cleanup failures for adapter
files, terminal restoration and owned process or fixture guards. Both drivers
keep error handling at the I/O boundary.

The Go lint configuration checks unchecked errors and blank assignments in
production shell code. The Rust shell binary denies unused must-use values and
Clippy's explicit underscore discard. Intentional best-effort diagnostics
and disconnected channels during teardown are identified at their call sites.

The Go shell packages pass with race detection and the configured linters.
A standalone `make rust-check` passes all 92 selected kernel cases, including
the script corpus, plus userspace tests, formatting, Clippy and documentation.

Privileged Make test targets share a host-wide nonblocking flock at
`/tmp/bpfman-kernel-test-gate.lock`. The full Rust gate takes it before running userspace
checks or preparing the kernel module. The Go end-to-end targets hold it
across setup and execution, and focused Rust kernel tests acquire it through the
Cargo runner when their Make target has not already taken it. Comparison
scripts invoked inside the Rust run reuse the outer guard and still take the Go
test binary's existing lock. An overlapping invocation fails before it can
disturb shared kernel fixtures.

Both shell implementations now require valid interface and namespace IDs
before publishing a veth fixture. Failed identity reads enter the existing
setup rollback. Rust also checks the exit status of endpoint observations
before decoding their JSON. Go reads the isolated namespace inode from the
same handle used for the netlink lookup.

The Go shell tests and lint passed, along with all 92 kernel cases in
`make rust-check`. Fault injection in private network and mount namespaces
verified rollback in both shells for both topology types. Rust rejected
valid-looking link JSON from a command that exited unsuccessfully.

The rebuilt Go shell also passed the shared `!external,!rust-only` corpus
with SQLite and isolated runtimes in both file and local-image modes. Each run
accounted for all 147 files in the selection manifest, with 146 passes and the
existing Go clsact-reclamation policy skip. The Rust shell passed the same
file and local-image corpus cases in the full gate.

### Shell process shutdown checkpoint

Go's default `kill` waits for the reaper even when the process group disappears
during signal delivery. If cancellation interrupts the wait, it returns the
cancellation cause and keeps the job eligible for scope cleanup. Failed signals
leave job metadata intact. Unexpected wait errors appear in captured stderr.

Rust retains the child handle across failed signal or wait operations so the
cleanup guard can retry. Cancellation reports failures observing and reaping
the child. A disconnected signal channel succeeds only when the reaper has
published a completed job outcome without a reaper error.

Regression tests inject signal failure, cancellation before reaping and a
disconnected reaper. The rebuilt Go shell passed the shared corpus in file
and local-image modes with 146 passes and the existing clsact policy skip per
mode. Go shell package tests passed with the race detector and lint was clean.

`make rust-check` passed all 92 kernel cases, including the Rust shell's
file and local-image corpus. The cross-paired file-bytecode runs completed
the shell/CLI matrix using the same 147-file selection. The Go shell with
the Rust CLI passed all 147. The Rust shell with the Go CLI passed 146 with
the existing Go clsact policy skip.

The focused shutdown stress run completed 24,576 jobs per shell with eight
workers and zero failures. Each worker exercised zero-grace termination of a
stopped-and-resumed job and a race with natural exit, then checked that the
process had been reaped. Four Go kill regression tests also passed 500 runs
each with the race detector enabled.

The shared file-bytecode corpus stress target ran at parallelism 16, with four
repetitions for parallel-eligible scripts and one for serial scripts. All 147
selected files were accounted for on each shell. Rust passed all 573 cases.
Go passed 569, with four repetitions of the existing clsact policy skip.

Go's top-level cancellation handling now preserves wrapped and joined errors.
A real SIGINT test replaced the command's adapter file with a nonempty
directory before interrupting it. The previous shell printed only the signal
cause. The rebuilt shell reported both the signal and the removal failure
and preserved exit status 1. Driver regression tests cover cancellation
with and without a joined cleanup error and pass with the race detector.

The shared 147-file corpus passed in file and local-image modes with both
shells. All four shell and CLI combinations passed in file mode. Runs
with the Go CLI retain the existing clsact-reclamation policy skip.

### Shell registry listener failures

Go binds the fixture registry listener before starting HTTP and returns the
binding errors if both loopback families fail. Rust retains fatal accept
errors, refuses to return a dead registry address, and reports an unobserved
listener failure when the script exits. Interrupted accepts and aborted
client connections leave the listener running.

Real descriptor-limit probes reproduced both failures in the previous
binaries. Go previously panicked at startup. Rust previously returned its
dead address and exited successfully after a client connection was refused.
The rebuilt Go shell reports the startup error and exits 1. Rust reports the
accept error once, either at the next lookup or at script exit. Its healthy
local listener serves `/v2/` and shuts down normally. Go race tests and lint
pass, including an occupied-address regression.

The final Rust gate passed all 92 kernel cases. Both shells passed the shared
147-file corpus in file and local-image modes, and all four shell and CLI
pairings passed in file mode. The Go CLI kept its one existing
clsact-reclamation policy skip.

Go's `path-exists` now reports unexpected filesystem lookup errors. A real
symlink loop previously satisfied `require not path-exists` and let the script
continue. The rebuilt shell reports the lookup error and stops. The regression
also confirms that a missing path still satisfies the negated predicate.
Go race tests and lint passed.

Both shells passed the 147-file shared corpus in file and local-image modes.
All four shell and CLI pairings passed in file mode, with the existing
clsact-reclamation policy skip when using the Go CLI.

### Empty script selections

The script runner counts actual shell process launches after parallel subtests
finish. A selected suite with zero launches fails, including an empty label
selection or a selection consisting entirely of capability skips. Make also
requires script execution at the runner boundary so a top-level test filter
that excludes the suite cannot return success.

Real Make invocations verified the nonzero exits for an unmatched top-level
test, an unmatched script name, an empty label selector and a capability-only
selection. A valid one-script selection and an independent harness unit test
passed.

The full Rust gate passed all 92 kernel cases, including both shared corpus
modes. The Go shell passed file and local-image corpus runs, and all four
shell and CLI pairings passed in file mode. Runs with the Go CLI retained
the existing clsact-reclamation policy skip, with all 147 selected files
accounted for. Runner lint passed.

The harness now rejects malformed, nonpositive or overflowing repeat counts
and timeouts before launching scripts. Omitted values retain their defaults.
Real Make probes confirmed that `3x` and `1msx` fail without launching a
script, while a repeat count of three runs the selected script exactly three
times. Parser tests and tagged runner lint passed. Both shells passed file and
local-image shared corpus checks, and all four file-mode shell and CLI pairings
passed with the existing clsact policy skip for the Go CLI.

Go command-status assertions now propagate dispatch and launch errors through
both `ok` and `fail`, including their negated forms. A missing executable and
an executable with a missing interpreter both stopped the rebuilt shell with
status 1. A real nonzero command exit still satisfies a negative assertion.
Go regression and race tests and lint passed. Both shells passed the shared
file and local-image corpus, with all four shell and CLI pairings passing in
file mode and the existing clsact policy skip for the Go CLI.

### Failed cleanup during a helper retry

The shared `.bpfman` regression reproduced both shells running a second
poll attempt and continuing after the poll despite a failed attempt-local
defer. Both interpreters now halt the poll when cleanup during a propagated
retry fails. The fixture requires the remaining attempt cleanup and the
outer cleanup to run, and rejects both the next attempt and the statement
after the poll.

The fixture failed before the fixes and passed with both rebuilt shells.
Go race tests and lint passed. The full Rust gate passed all 92 kernel cases
with `GOMAXPROCS=4` after existing 100 ms CLI fixtures timed out during the
default-parallelism runs. The fixture deadlines were retained. Both shells
passed the shared file and local-image corpus, and all four shell and CLI
pairings passed in file mode with the existing Go clsact policy skip.

### Deterministic polling fixtures

Seven readiness fixtures now assert exact attempt counts in their expected
output. Six reach readiness on the second attempt and the JSON state fixture
does so on the third. Their five-second deadline bounds stalled runs. The
Rust interpreter's injected-clock test continues to assert the retry
interval and the exact timeout boundary, and the dedicated CLI timeout
fixture continues to exercise the real timer.

The Go poll fixtures and Rust CLI fixture suite passed 20 repetitions at the
default test parallelism.

The full Rust gate passed all 92 kernel cases with default test parallelism.
Both shells passed the shared file and local-image corpus, and all four
shell and CLI pairings passed in file mode with the existing Go clsact skip.

### Command lookup and launch diagnostics

Go preserves lookup errors such as permission denied for an explicit path.
Genuinely absent commands retain the existing source-located diagnostic.
Rust distinguishes an absent executable from a launch-time ENOENT when the
target is executable, as with a missing shebang interpreter. The CLI
regression also verifies that a command which runs and exits 7 still
publishes exit code 7 in its result envelope. Go race tests and lint passed.

The full Rust gate passed all 92 kernel cases. Both shells passed the
shared file and local-image corpus, and all four shell and CLI pairings
passed in file mode with the existing Go clsact skip.

### Interrupted job waits

Go propagates the wait context's cancellation cause as an error and leaves
the job available for cleanup. Cancellation takes precedence if the job
has already published an outcome when the canceled wait checks it. A Go
workflow regression cancels at assertion dispatch and verifies that
`assert fail wait` stops the script and runs defers. A Rust CLI regression
checks the same contract with SIGINT. A shared workflow fixture verifies
that a real exit status of 7 still satisfies `assert fail wait` and remains
available to a subsequent wait.

The Go regressions failed against the previous implementation. Both rebuilt
shells reported real SIGINT and SIGTERM, ran defers, and reaped the worker.
Go race tests and lint passed. The Rust gate passed all 92 kernel cases.
Both shells passed the shared file and local-image corpus, and all four
shell and CLI pairings passed in file mode with the existing Go clsact skip.

### Job acknowledgement after reap

Both shells keep an unacknowledged job subject to the scope-exit leak
check after `reap` hides it from `jobs`. The Go registry can discard
entries once they are both hidden and acknowledged. Existing handles can
still acknowledge a hidden job through `wait` or `kill`.

The shared regression synchronizes on `jobs` reporting exit 7, hides the
job, verifies that the listing is empty, and expects one scope-exit leak.

Go race tests and lint passed. The Rust gate passed all 92 kernel cases.
Both shells passed the shared file and local-image corpus, and all four
shell and CLI pairings passed in file mode with the existing Go clsact
skip. The first Go image run saw an empty attached-program list in
`TestProgramList_MetadataSelectors`. The full Go image rerun passed.

### Signal delivery failures in job cleanup

Go propagates signal delivery errors from both the initial `kill` and
SIGKILL escalation, preserving the syscall error and the last signal
actually delivered. Bind dispatch passes the job-control error through to
guards, status assertions, and defers. An error in one defer still allows
the remaining defers to run.

Go tests cover signal failure and escalation with an injected syscall
error, plus guard, assertion, and deferred dispatch. A separate strace
run injected EPERM into SIGCONT in both shells. All three script forms
exited 1, reported the permission error, and still ran deferred SIGTERM.

Go race tests and lint passed. The Rust gate passed all 92 kernel cases.
Both shells passed the shared file and local-image corpus, and all four
shell and CLI pairings passed in file mode with the existing Go clsact
skip.

### Builtin invocation errors in command binds

Go bind dispatch propagates builtin errors unless the builtin explicitly
reports a completed operation with a failed outcome. This keeps malformed
arguments, launch failures, and the missing `bpfman` prefix from satisfying
`assert fail` or being swallowed by a capturing bind. A completed `bpfman`
process preserves its exit status and captured output. A kernel link lookup
that reports the link is absent remains an ordinary failed outcome for
the corpus's post-detach assertions.

Stdin regressions exercise malformed jq and net invocations, a missing
`start` executable, and a missing command prefix. A fake `bpfman` executable
distinguishes a launch error from exit 7 and verifies the captured streams.

The regression tests failed against the previous Go implementation.
Go race tests and lint passed. Both shells passed the shared file and
local-image corpus. Both cross-pairings passed in file mode, with the
existing clsact skip when using the Go CLI.

### Rust kernel lookup outcomes

Rust's `linkinfo` and `proginfo` validate their arguments before observing
the kernel. A kernel error classified as missing produces a failed command
outcome. Permission errors, malformed input, and result-decoding errors
propagate to the script. This preserves the corpus's post-detach assertion
while preventing a malformed lookup from passing it.

A driver regression exercises both lookup forms through `assert fail`.
A unit test injects missing and denied observations without kernel access.

The previous Rust binary passed both malformed assertions. The full
`make rust-check` gate passed all 92 kernel cases. Both shells passed
the shared file and local-image corpora, and both cross-pairings passed
in file mode with the existing Go CLI clsact skip.

### Script corpus timing

On the development host, a standalone shared file corpus took 23.76 s
with the Go shell and CLI and 22.62 s with the Rust shell and CLI.
The full Rust gate spent 260 s in its kernel suite, including 103 s
across 12 sequential script batches and 147 s in the SQLite contracts.
The gRPC launcher stress case accounted for 129.56 s of the SQLite stage.

With Rust, file bytecode, and 32 script slots, the four shared-store
scripts took 12.19 s together versus 11.77 s with isolated stores
(medians of three runs). The XDP dispatcher fill/drain/refill script
took 10–11 s in both configurations. The current mixed batch passed
91 isolated and four shared-store scripts in 30.91 s. A filtered run
passed all 33 Rust-only isolated scripts and the same four shared-store
scripts in 24.96 s. The 58 isolated executions omitted from that trial
are covered by both shared bytecode passes. The mixed and filtered
times are single-run measurements. Test scheduling was unchanged.

The mixed batch now subtracts the shared bytecode manifest from its
isolated Rust selection. The two complete bytecode passes still assert
a pass for every script in that manifest. The mixed batch separately
asserts a pass for every remaining isolated script and the same four
shared-store scripts. The program-inventory comparison still runs
against both CLIs, and the gRPC stress case retains its full workload.
In the next full gate the mixed batch took 28.41 s versus 34.64 s
before the change. The entire script stage took 98.41 s versus 103.02 s.

### List bounds in presence predicates

Rust now propagates an out-of-range list index as a runtime error.
Previously, indexing past the end of a list produced an absent value, so
a presence predicate could select a branch and the script could exit
successfully. Go already reports the bounds error. A runtime regression
exercises literal and variable indices with all four presence predicates.

Both shells rejected all eight cases before evaluating either branch.
`make rust-check` passed all 92 kernel cases, including the file and
local-image corpora. The Go file and local-image corpora passed, with
the usual clsact skip.

### Command outcome contract

Rust `process` and `registry` propagate invocation errors, matching Go.
The shared stdin contract checks that negative status assertions accept
completed nonzero exits, capturing binds preserve exit status, and
missing executables and malformed builtins halt execution. Go shell
race tests and lint passed.

### TCX link reclamation

Go's `program list` uses `inspect.Snapshot`, which opens kernel links
system-wide. During corpus stress, concurrent listings held the final
reference to three TCX links for 31 microseconds to about 1 millisecond
after detach closed its descriptor. A retained reference keeps the ID
openable after the hook is disconnected.

Both TCX round-trips check managed link removal, traffic quiescence,
and kernel ID reclamation. The reclamation poll probes immediately
and retries every 10 ms for up to 2 s. ENOENT completes the check.
Other lookup errors halt execution. A retained reference times out.

On both shells, syscall traces showed retries followed by ENOENT
after an extra pin was removed, a timeout while the pin stayed held,
and immediate failure after one EPERM. Traffic counters stayed
unchanged after detach. All 256 targeted round-trips, three concurrent
Go file corpus repeats, both shells' file and local-image corpora,
and all 92 kernel cases in `make rust-check` passed.

### Dynamic list indices

String indices accept decimal digits, leading zeroes, and an optional sign.
Signed zero selects the first element. Negative, malformed, overflowing, and
out-of-bounds indices fail the lookup. The shared stdin contract exercises
these forms against both shells.

Numeric indices accept whole values written with a decimal point or exponent,
including results from jq. Both runtimes convert decimal text without rounding
and reject values outside the machine-sized integer range before list access.
The shared contract covers fractional values, signed zero, overflow, and defer
execution on index errors.

A jq filter consisting solely of a JSON number preserves its exact value,
including when wrapped in parentheses. For example, the filter
`1.00000000000000000001` yields a fraction, and both shells reject it as a
list index. Explicit rounding with `floor` makes it usable as an index.
Computed jq results follow their embedded engine's numeric semantics.

### Typed numeric comparisons

Go and Rust compare typed numbers by exact decimal value. The shared stdin
contract covers a jq literal just above one, mixed comparisons above the
binary64 integer precision limit, tiny nonzero values, signed zero, and quoted
strings. Both shells previously rounded the narrow differences during numeric
comparison. Quoted strings use lexical order.

The shared contract passed against both shells after the fix. Go shell race
tests and lint passed. `make rust-check` passed all 92 kernel cases, and
the file and local-image script corpora passed for both implementations.

### Positive exponent signs

Both shell lexers keep `+` in a decimal exponent when the exponent ends
at a word boundary. The shared stdin contract covers positive exponents,
adjacent addition, preservation of argv spelling, and argument boundaries
for nonnumeric words such as `1e+2/file`.

### Exact decimal shell arithmetic

Both evaluators use bounded exact decimals for arithmetic. Division requires
a terminating quotient, and `decimal` converts text explicitly. A typed
number renders in canonical decimal notation. Command words retain their text.
The shared stdin tests cover large-number negation, fractional arithmetic,
repeating quotients, numeric bounds, dynamic string operands, rendering, and
whole-value arguments to integer builtins. Go shell race tests and lint,
the full Rust gate, and both implementations' file and local-image corpora
passed.

### Typed matcher values

Both shells compare matcher values by type. Exact decimal equality applies
inside lists and objects as well as at individual matcher rows. A shared
stdin contract covers numbers and booleans paired with their string
spellings, whole-value list and object patterns, and diagnostics that show
the distinction between a string and a number or boolean. The matcher
continues reporting every failing row in an assertion. Strings and object
keys inside structured diagnostics use JSON escapes. An expected
expression that produces no value is a mismatch with a field-path
diagnostic. A null pattern requires a present null value.

The shared contract failed before this change and passed afterward against
both shells. Go shell race tests and lint passed, and the full Rust gate
passed all 92 kernel cases. Both shells passed their file and local-image
script corpora with the existing host and implementation skips.

### Collection literal members

List and record literals reject members whose expressions produce no result.
Go previously exposed an absent list element as null, while Rust exposed it
as missing. Both accepted absent record fields and projected them as JSON
null. The shared stdin contract checks the exact source locations of
absent members in multiline literals. It also covers explicit conversion
through jq, and lookup, matching, and JSON serialization of explicit null
members.

The shared regression failed before the fix and passed afterward on both
shells. Go race tests and lint passed. The full Rust gate passed all 92
kernel cases. Both shells passed the local file and image script corpora.

### Embedded jq number validation

Both shells validate numeric input before evaluating the filter, including
numbers inside arrays and objects and members overwritten by duplicate keys.
Valid duplicate keys keep the last value. Numbers must fit the shell limits.
Decimal and exponent forms also have a finite binary64 range check.
Rust checks the original numeric tokens and projects jq results from
canonical decimal text, so an exponent sign inserted by JSON re-encoding
cannot make a valid token exceed the byte limit.
A non-finite or out-of-range result fails the whole query, discards earlier
results, stops the script body, and runs registered defers.

The shared stdin contract covers overflowing input that the filter would
otherwise ignore, scalar and nested output overflow, NaN, and a failure after
an earlier result. It also checks finite exponent input and exact round-trip
of an integer beyond the binary64 range.

### Embedded jq halt

Both shells support `halt` and `halt_error`, with default statuses of
0 and 5 respectively. Either form accepts an explicit signed 32-bit
integer status. An invalid status produces an ordinary jq error.
A valid halt bypasses jq's `try`, discards earlier filter results,
and becomes a shell query error carrying the status. The shell stops
the script body and runs registered defers. The error message omits
the input to `halt_error`.

The shared stdin contract covers these outcomes alongside ordinary
filter errors, malformed input, and empty result streams.

The shared regressions, Go shell race tests, and Go lint passed.
`make rust-check` passed all 92 kernel cases. Both shells passed the
file and local-image script corpora, with the existing Go clsact skip.

### Empty jq result in a pure call

Both shells bind `(jq empty null)` as missing and `(jq . null)` as
present null. Go preserves the empty result in a pure call and carries
absent bindings to predicates as missing arguments. The shared stdin
contract also checks that `'null' |> jq empty` exposes a successful
command envelope. A missing result reaches jq as JSON null when passed
through either a variable or a nested pure call.

### SQLite open and schema upgrade parity

Go and Rust commands that need the database use one startup operation.
It returns a ready store handle. Go read commands keep a read-only pool and
prepare queries inside their read snapshots. Go mutation commands also open a
writer pool and prepare its statements. A current store opens without the
runtime writer lock. For a missing store or an upgrade, startup takes the lock and rechecks
before creating or migrating. Other commands can read a current store while
a mutation holds the runtime lock. Each observation validates its schema
in the same SQLite transaction as its queries. Both startup paths retry SQLite
contention after SQLite’s own busy timeout. Go uses its configured retry
schedule. Rust uses bounded delays of 50, 200, and 800 ms.

Rust applies the same Go migration SQL, with each change and its
Goose ledger entry committed in one transaction. Both writers refuse unknown
unversioned files and gaps below the recorded version. Initial creation runs
against a sibling database in a directory created with mode `0700`,
checkpoints and closes it, and publishes
the complete file atomically. Only that path can create a database file. Rust
publishes an owner-only store. Both use FULL synchronization for writes.
When the default `/run/bpfman` is on tmpfs, its database is lost on reboot.
FULL provides commit durability when the runtime root is on persistent storage.
Newer versions and migration errors are returned to the caller. Under the
runtime writer lock, both admit existing databases with a writable connection
that can recover hot rollback journals. WAL is enabled after schema admission.
Go retains that pool for migration and subsequent writes. Rust keeps the
connection through migration and opens the read-only store before releasing it. Store queries and connection setup use prepared
statements. Rusqlite prepares each statement in
the embedded migration batch in order.

The shared CLI contract starts Go and Rust listings concurrently against a
missing store and an older store and checks that migration is applied once.
Adapter tests cover populated numbered and legacy
upgrades, rollback of a failed migration, and missing ledger entries.
The Rust contention test covers both newly opened and retained readers.

### Attachment-filtered program listings

Both implementations read selected program records and their attachment
candidates in one schema-validated SQLite snapshot. The transaction ends
before either implementation probes the live kernel. Rust derives candidates
from the same validated link model used by link listing. A live link must belong to the recorded program. An absent link
does not confirm attachment. Both implementations retry a transient EAGAIN
once and treat persistent EAGAIN and other lookup failures as unknown. A live
link resolves earlier unknown observations for its program. Programs that
remain unknown are omitted from either filter with a warning. Other matching
records are returned even when optional kernel program details are unavailable.

### Typed map pin names

Rust parses map pin names at ELF, SQLite, filesystem, and CSI request
boundaries. Pin acquisition and reuse take a `MapPinName`, whose private
representation holds a single bpffs component. SQLite and CLI output retain
their string formats. The filesystem adapter resolves validated components
under opened bpffs directories and passes confined pin descriptors to kernel
lookups.
