package manager_test

import (
	"context"
	"errors"
	"fmt"
	"iter"
	"testing"

	"github.com/stretchr/testify/assert"
	"github.com/stretchr/testify/require"
	"golang.org/x/sys/unix"

	"github.com/bpfman/bpfman"
	"github.com/bpfman/bpfman/fs"
	"github.com/bpfman/bpfman/kernel"
	"github.com/bpfman/bpfman/manager"
	"github.com/bpfman/bpfman/platform"
)

// findEntry returns the list entry with the given program ID, or nil.
func findEntry(entries []bpfman.ProgramListEntry, id kernel.ProgramID) *bpfman.ProgramListEntry {
	for i := range entries {
		if entries[i].ProgramID == id {
			return &entries[i]
		}
	}
	return nil
}

// loadManagedTracepoint loads one bpfman-managed tracepoint program
// tagged with the given application and returns its program ID.
func loadManagedTracepoint(t *testing.T, fix *testFixture, ctx context.Context, app string) kernel.ProgramID {
	t.Helper()
	spec, err := bpfman.NewLoadSpec(fix.BytecodeFile("managed.o"), "managed_prog", bpfman.ProgramTypeTracepoint)
	require.NoError(t, err)
	md := map[string]string{}
	if app != "" {
		md[manager.ApplicationMetadataKey] = app
	}
	prog, err := fix.Load(ctx, spec, manager.LoadOpts{UserMetadata: md})
	require.NoError(t, err)
	return prog.Record.ProgramID
}

// TestListProgramEntries_DefaultExcludesUnmanaged verifies that without
// --all the listing carries only bpfman-managed programs, as managed
// entries with their Record and kernel observation.
func TestListProgramEntries_DefaultExcludesUnmanaged(t *testing.T) {
	t.Parallel()

	fix := newTestFixture(t)
	ctx := context.Background()

	managedID := loadManagedTracepoint(t, fix, ctx, "demo")
	fix.Kernel.InjectKernelProgram(900, "stray_xdp", bpfman.ProgramTypeXDP)

	res, err := fix.Manager.ListProgramEntries(ctx)
	require.NoError(t, err)
	require.Len(t, res.Programs, 1, "default listing is managed-only")

	e := res.Programs[0]
	assert.Equal(t, managedID, e.ProgramID)
	assert.True(t, e.Managed)
	require.NotNil(t, e.Record, "managed entry carries its store record")
	assert.NotNil(t, e.Kernel, "managed entry carries kernel observation")
	assert.Equal(t, "tracepoint", e.Type)
	assert.Equal(t, "managed_prog", e.FunctionName)
	assert.Equal(t, "demo", e.Application)
}

// TestListProgramEntries_AllIncludesUnmanaged verifies that --all adds
// kernel-only programs as honest entries: Managed false, no Record, the
// kernel observation present, and the type and function name taken from
// the kernel.
func TestListProgramEntries_AllIncludesUnmanaged(t *testing.T) {
	t.Parallel()

	fix := newTestFixture(t)
	ctx := context.Background()

	managedID := loadManagedTracepoint(t, fix, ctx, "demo")
	fix.Kernel.InjectKernelProgram(900, "stray_xdp", bpfman.ProgramTypeXDP)

	res, err := fix.Manager.ListProgramEntries(ctx, bpfman.WithIncludeUnmanaged())
	require.NoError(t, err)
	require.Len(t, res.Programs, 2)

	require.NotNil(t, findEntry(res.Programs, managedID))

	stray := findEntry(res.Programs, 900)
	require.NotNil(t, stray, "unmanaged program appears under --all")
	assert.False(t, stray.Managed, "unmanaged program is flagged not-managed")
	assert.Nil(t, stray.Record, "kernel-only entry carries no synthetic record")
	require.NotNil(t, stray.Kernel, "kernel-only entry carries the kernel observation")
	assert.Equal(t, "xdp", stray.Type)
	assert.Equal(t, "stray_xdp", stray.FunctionName)
	assert.Equal(t, kernel.ProgramID(900), stray.Kernel.ID)
	assert.NotNil(t, stray.Links, "links is an empty array, not null")
	assert.Empty(t, stray.Links)
	assert.Empty(t, stray.Application)
}

// TestListProgramEntries_AllRespectsTypeFilter verifies that the
// program-type filter applies to kernel-only rows against their kernel
// type.
func TestListProgramEntries_AllRespectsTypeFilter(t *testing.T) {
	t.Parallel()

	fix := newTestFixture(t)
	ctx := context.Background()

	loadManagedTracepoint(t, fix, ctx, "demo") // tracepoint
	fix.Kernel.InjectKernelProgram(900, "stray_xdp", bpfman.ProgramTypeXDP)

	// --all --type xdp: the managed tracepoint is filtered out, the
	// unmanaged xdp remains.
	res, err := fix.Manager.ListProgramEntries(ctx, bpfman.WithIncludeUnmanaged(), bpfman.WithTypes(bpfman.ProgramTypeXDP))
	require.NoError(t, err)
	require.Len(t, res.Programs, 1)
	assert.Equal(t, kernel.ProgramID(900), res.Programs[0].ProgramID)
	assert.False(t, res.Programs[0].Managed)

	// --all --type kprobe: neither matches.
	res, err = fix.Manager.ListProgramEntries(ctx, bpfman.WithIncludeUnmanaged(), bpfman.WithTypes(bpfman.ProgramTypeKprobe))
	require.NoError(t, err)
	assert.Empty(t, res.Programs)
}

// TestListProgramEntries_AllSelectorExcludesUnmanaged verifies that a
// metadata selector excludes kernel-only rows (they carry no bpfman
// metadata) while still matching managed programs.
func TestListProgramEntries_AllSelectorExcludesUnmanaged(t *testing.T) {
	t.Parallel()

	fix := newTestFixture(t)
	ctx := context.Background()

	managedID := loadManagedTracepoint(t, fix, ctx, "demo")
	fix.Kernel.InjectKernelProgram(900, "stray_xdp", bpfman.ProgramTypeXDP)

	res, err := fix.Manager.ListProgramEntries(ctx, bpfman.WithIncludeUnmanaged(), bpfman.MatchingLabels(map[string]string{manager.ApplicationMetadataKey: "demo"}))
	require.NoError(t, err)
	require.Len(t, res.Programs, 1, "selector excludes the unmanaged program")
	assert.Equal(t, managedID, res.Programs[0].ProgramID)
}

type attachmentLookupKernel struct {
	platform.KernelOperations
	lookups      []kernel.LinkID
	linkErrors   map[kernel.LinkID]error
	programError error
}

func (k *attachmentLookupKernel) Links(context.Context) iter.Seq2[kernel.Link, error] {
	return func(yield func(kernel.Link, error) bool) {
		yield(kernel.Link{}, errors.New("global link enumeration failed"))
	}
}

func (k *attachmentLookupKernel) GetLinkByID(ctx context.Context, id kernel.LinkID) (kernel.Link, error) {
	k.lookups = append(k.lookups, id)
	if err := k.linkErrors[id]; err != nil {
		return kernel.Link{}, fmt.Errorf("link %d: %w", id, err)
	}
	return k.KernelOperations.GetLinkByID(ctx, id)
}

func (k *attachmentLookupKernel) GetProgramByID(ctx context.Context, id kernel.ProgramID) (kernel.Program, error) {
	if k.programError != nil {
		return kernel.Program{}, k.programError
	}
	return k.KernelOperations.GetProgramByID(ctx, id)
}

func TestListProgramEntriesAttachmentObservation(t *testing.T) {
	t.Parallel()

	fix := newTestFixture(t)
	ctx := context.Background()
	programID := loadManagedTracepoint(t, fix, ctx, "selected")
	first, second := kernel.LinkID(201), kernel.LinkID(202)
	for _, id := range []kernel.LinkID{first, second} {
		fix.Kernel.InjectKernelLink(id, bpfman.LinkKindTracepoint, programID)
		_, err := fix.Store.CreateLink(ctx, bpfman.NewEphemeralLinkSpec(programID, &id,
			bpfman.TracepointDetails{Group: "syscalls", Name: "sys_enter_kill"}))
		require.NoError(t, err)
	}
	rt := fs.NewFixtureRuntime(fix.Layout)

	t.Run("unsettled link", func(t *testing.T) {
		k := &attachmentLookupKernel{KernelOperations: fix.Kernel, linkErrors: map[kernel.LinkID]error{first: unix.EAGAIN}}
		mgr, err := manager.New(rt, nil, fix.Store, k, fix.Validator, testLogger())
		require.NoError(t, err)

		result, err := mgr.ListProgramEntries(ctx, bpfman.WithAttached())
		require.NoError(t, err)
		require.Len(t, result.Programs, 1)
		require.Equal(t, programID, result.Programs[0].ProgramID)
		require.Equal(t, []kernel.LinkID{first, first, second}, k.lookups)
	})

	t.Run("failed link followed by a live link", func(t *testing.T) {
		k := &attachmentLookupKernel{KernelOperations: fix.Kernel, linkErrors: map[kernel.LinkID]error{first: unix.EPERM}}
		mgr := manager.NewObservations(rt.Layout(), fix.Store, k, testLogger())

		result, err := mgr.ListProgramEntries(ctx, bpfman.WithAttached())
		require.NoError(t, err)
		require.Len(t, result.Programs, 1)
		require.Equal(t, programID, result.Programs[0].ProgramID)
		require.Equal(t, []kernel.LinkID{first, second}, k.lookups)
	})

	t.Run("unknown attachment is excluded from both filters", func(t *testing.T) {
		unattachedID := loadManagedTracepoint(t, fix, ctx, "unattached")
		for _, problem := range []error{unix.EPERM, unix.EAGAIN} {
			t.Run(problem.Error(), func(t *testing.T) {
				k := &attachmentLookupKernel{KernelOperations: fix.Kernel, linkErrors: map[kernel.LinkID]error{
					first: problem, second: unix.ENOENT,
				}}
				mgr := manager.NewObservations(rt.Layout(), fix.Store, k, testLogger())

				result, err := mgr.ListProgramEntries(ctx, bpfman.WithUnattached())
				require.NoError(t, err)
				require.Len(t, result.Programs, 1)
				require.Equal(t, unattachedID, result.Programs[0].ProgramID)

				result, err = mgr.ListProgramEntries(ctx, bpfman.WithAttached())
				require.NoError(t, err)
				require.Empty(t, result.Programs)
			})
		}
	})

	t.Run("a reused link ID belongs to another program", func(t *testing.T) {
		fix.Kernel.InjectKernelLink(first, bpfman.LinkKindTracepoint, programID+1)
		t.Cleanup(func() { fix.Kernel.InjectKernelLink(first, bpfman.LinkKindTracepoint, programID) })
		k := &attachmentLookupKernel{KernelOperations: fix.Kernel, linkErrors: map[kernel.LinkID]error{second: unix.ENOENT}}
		mgr := manager.NewObservations(rt.Layout(), fix.Store, k, testLogger())

		result, err := mgr.ListProgramEntries(ctx, bpfman.WithAttached())
		require.NoError(t, err)
		require.Empty(t, result.Programs)
	})

	t.Run("unavailable program details", func(t *testing.T) {
		k := &attachmentLookupKernel{KernelOperations: fix.Kernel, programError: unix.EPERM}
		mgr, err := manager.New(rt, nil, fix.Store, k, fix.Validator, testLogger())
		require.NoError(t, err)

		result, err := mgr.ListProgramEntries(ctx, bpfman.WithAttached())
		require.NoError(t, err)
		require.Len(t, result.Programs, 1)
		require.Equal(t, programID, result.Programs[0].ProgramID)
		require.NotNil(t, result.Programs[0].Record)
		require.Nil(t, result.Programs[0].Kernel)
	})
}

func TestListProgramEntriesObservesOnlySelectedLinks(t *testing.T) {
	t.Parallel()

	fix := newTestFixture(t)
	ctx := context.Background()
	selected := loadManagedTracepoint(t, fix, ctx, "selected")
	unrelated := loadManagedTracepoint(t, fix, ctx, "unrelated")

	for prog, id := range map[kernel.ProgramID]kernel.LinkID{selected: 201, unrelated: 202} {
		fix.Kernel.InjectKernelLink(id, bpfman.LinkKindTracepoint, prog)
		_, err := fix.Store.CreateLink(ctx, bpfman.NewEphemeralLinkSpec(prog, &id,
			bpfman.TracepointDetails{Group: "syscalls", Name: "sys_enter_kill"}))
		require.NoError(t, err)
	}

	rt := fs.NewFixtureRuntime(fix.Layout)
	k := &attachmentLookupKernel{KernelOperations: fix.Kernel}
	mgr, err := manager.New(rt, nil, fix.Store, k, fix.Validator, testLogger())
	require.NoError(t, err)

	result, err := mgr.ListProgramEntries(ctx, bpfman.WithAttached(),
		bpfman.WithIncludeUnmanaged(), bpfman.MatchingLabels(map[string]string{manager.ApplicationMetadataKey: "selected"}))

	require.NoError(t, err)
	require.Len(t, result.Programs, 1)
	require.Equal(t, selected, result.Programs[0].ProgramID)
	require.Len(t, result.Programs[0].Links, 1)
	require.Equal(t, []kernel.LinkID{201}, k.lookups)
}

type cancellingInventory struct {
	platform.KernelOperations
	cancel context.CancelFunc
}

func (k cancellingInventory) Programs(context.Context) iter.Seq2[kernel.Program, error] {
	return func(yield func(kernel.Program, error) bool) {
		k.cancel()
		yield(kernel.Program{ID: 900}, nil)
	}
}

func TestListProgramEntriesReportsCancellationDuringInventory(t *testing.T) {
	fixture := newTestFixture(t)
	ctx, cancel := context.WithCancel(context.Background())
	defer cancel()
	kernel := cancellingInventory{KernelOperations: fixture.Kernel, cancel: cancel}
	observations := manager.NewObservations(fixture.Manager.Layout(), fixture.Store, kernel, testLogger())

	_, err := observations.ListProgramEntries(ctx, bpfman.WithIncludeUnmanaged())
	require.ErrorIs(t, err, context.Canceled)
}
