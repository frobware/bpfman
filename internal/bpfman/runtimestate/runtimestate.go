// Package runtimestate opens bpfman's runtime filesystem, store, and
// kernel adapters.
package runtimestate

import (
	"context"
	"errors"
	"fmt"
	"log/slog"
	"os"
	"time"

	"github.com/bpfman/bpfman/fs"
	fsruntime "github.com/bpfman/bpfman/fs/runtime"
	"github.com/bpfman/bpfman/inspect"
	"github.com/bpfman/bpfman/lock"
	"github.com/bpfman/bpfman/platform"
	"github.com/bpfman/bpfman/platform/ebpf"
	"github.com/bpfman/bpfman/platform/store/sqlite"
)

// Runtime contains the adapters for an opened bpfman runtime.
type Runtime struct {
	// FS is the ensured runtime filesystem, including the bpffs mount.
	FS fs.Runtime

	// Store is the opened SQLite-backed program and link store.
	Store platform.Store

	// Kernel is the cilium/ebpf-backed adapter used to load, attach,
	// and unload programs.
	Kernel platform.KernelOperations

	// Validator checks requested program names against a BPF object
	// file.
	Validator platform.ProgramValidator

	// Logger is the structured logger shared by the runtime adapters.
	Logger *slog.Logger
}

// SnapshotReader reads a snapshot of bpfman's runtime state. It
// exposes observations, not store mutation.
type SnapshotReader struct {
	fs     fs.Runtime
	store  platform.ReadStore
	kernel inspect.KernelLister
	close  func() error
}

// OpenMutable opens runtime state for callers that are allowed to
// create, migrate, or recreate the store while holding the writer lock.
func OpenMutable(ctx context.Context, layout fs.Layout, logger *slog.Logger, lockTimeout time.Duration) (*Runtime, error) {
	if !layout.Valid() {
		return nil, errors.New("invalid runtime layout")
	}
	logger = defaultLogger(logger)

	var store platform.Store
	err := lock.RunWithTimeout(ctx, layout.LockPath(), logger, lockTimeout, func(ctx context.Context, writeLock lock.WriterScope) error {
		var err error
		store, err = sqlite.New(ctx, layout.DBPath(), logger, writeLock)
		return err
	})
	if err != nil {
		return nil, err
	}

	opened, err := finishOpen(layout, logger, store)
	if err != nil {
		store.Close()
		return nil, err
	}
	return opened, nil
}

// ErrUninitialized indicates that no database was present on admission.
var ErrUninitialized = errors.New("runtime database does not exist")

// ReadRuntime contains the adapters used by runtime read commands.
type ReadRuntime struct {
	FS     fs.Runtime
	Store  platform.ReadStore
	Kernel platform.KernelSource
}

func (r *ReadRuntime) Close() error { return r.Store.Close() }

// OpenExisting opens runtime state for read commands without initializing the store.
func OpenExisting(ctx context.Context, layout fs.Layout, logger *slog.Logger, lockTimeout time.Duration) (*ReadRuntime, error) {
	if !layout.Valid() {
		return nil, errors.New("invalid runtime layout")
	}
	if err := ctx.Err(); err != nil {
		return nil, err
	}
	if _, err := os.Lstat(layout.DBPath()); errors.Is(err, os.ErrNotExist) {
		return nil, ErrUninitialized
	} else if err != nil {
		return nil, fmt.Errorf("inspect runtime database: %w", err)
	}

	logger = defaultLogger(logger)
	store, err := openStoreForRead(ctx, layout, logger, lockTimeout)
	if err != nil {
		return nil, err
	}
	ensuredFS, err := ensureFS(layout, logger)
	if err != nil {
		store.Close()
		return nil, err
	}
	return &ReadRuntime{
		FS:     ensuredFS,
		Store:  &readStore{ReadStore: store, layout: layout, logger: logger, timeout: lockTimeout},
		Kernel: ebpf.New(ebpf.WithLogger(logger)),
	}, nil
}

// A reader only coordinates with writers after seeing an older schema.
func openStoreForRead(ctx context.Context, layout fs.Layout, logger *slog.Logger, lockTimeout time.Duration) (platform.ReadStore, error) {
	store, err := sqlite.OpenExistingStore(ctx, layout.DBPath(), logger)
	if !errors.Is(err, sqlite.ErrSchemaUpgradeRequired) {
		return store, err
	}

	logger.DebugContext(ctx, "waiting to recheck database schema", "error", err)
	err = lock.RunWithTimeout(ctx, layout.LockPath(), logger, lockTimeout, func(ctx context.Context, _ lock.WriterScope) error {
		var err error
		store, err = sqlite.OpenExistingStore(ctx, layout.DBPath(), logger)
		return err
	})
	return store, err
}

type readStore struct {
	platform.ReadStore
	layout  fs.Layout
	logger  *slog.Logger
	timeout time.Duration
}

func (r *readStore) ReadSnapshot(ctx context.Context, read func(platform.ObservationReader) error) error {
	err := r.ReadStore.ReadSnapshot(ctx, read)
	if !errors.Is(err, sqlite.ErrSchemaUpgradeRequired) {
		return err
	}
	return lock.RunWithTimeout(ctx, r.layout.LockPath(), r.logger, r.timeout, func(ctx context.Context, _ lock.WriterScope) error {
		return r.ReadStore.ReadSnapshot(ctx, read)
	})
}

// OpenSnapshotReader opens existing runtime state for inspection. It
// does not create, migrate, or recreate the store. It still ensures the
// runtime filesystem and bpffs mount are present so filesystem-backed
// observations can run.
func OpenSnapshotReader(ctx context.Context, layout fs.Layout, logger *slog.Logger) (*SnapshotReader, error) {
	if !layout.Valid() {
		return nil, errors.New("invalid runtime layout")
	}
	logger = defaultLogger(logger)

	store, err := sqlite.OpenExistingStore(ctx, layout.DBPath(), logger)
	if err != nil {
		return nil, err
	}
	reader, err := finishSnapshotReaderOpen(layout, logger, store)
	if err != nil {
		store.Close()
		return nil, err
	}
	return reader, nil
}

// Close releases runtime resources.
func (r *Runtime) Close() error {
	if r == nil || r.Store == nil {
		return nil
	}
	return r.Store.Close()
}

// Close releases runtime resources.
func (r *SnapshotReader) Close() error {
	if r == nil || r.close == nil {
		return nil
	}
	return r.close()
}

// Snapshot returns a correlated view of store, kernel, and bpffs state.
func (r *SnapshotReader) Snapshot(ctx context.Context) (*inspect.Observation, error) {
	var records inspect.StoreRecords
	err := r.store.ReadSnapshot(ctx, func(reader platform.ObservationReader) error {
		var err error
		records, err = inspect.ReadStoreRecords(ctx, reader)
		return err
	})
	if err != nil {
		return nil, err
	}
	return inspect.Observe(ctx, records, r.kernel, r.fs.BPFFS().Scanner()), nil
}

func finishOpen(layout fs.Layout, logger *slog.Logger, store platform.Store) (*Runtime, error) {
	ensuredFS, err := ensureFS(layout, logger)
	if err != nil {
		return nil, err
	}

	return &Runtime{
		FS:        ensuredFS,
		Store:     store,
		Kernel:    ebpf.New(ebpf.WithLogger(logger)),
		Validator: ebpf.NewProgramValidator(),
		Logger:    logger,
	}, nil
}

func finishSnapshotReaderOpen(layout fs.Layout, logger *slog.Logger, store platform.ReadStore) (*SnapshotReader, error) {
	ensuredFS, err := ensureFS(layout, logger)
	if err != nil {
		return nil, err
	}

	return &SnapshotReader{
		fs:     ensuredFS,
		store:  store,
		kernel: ebpf.New(ebpf.WithLogger(logger)),
		close:  store.Close,
	}, nil
}

func ensureFS(layout fs.Layout, logger *slog.Logger) (fs.Runtime, error) {
	ensuredFS, err := fsruntime.New(layout, fsruntime.RealMounter{}, logger)
	if err != nil {
		return fs.Runtime{}, fmt.Errorf("ensure runtime: %w", err)
	}
	return ensuredFS, nil
}

func defaultLogger(logger *slog.Logger) *slog.Logger {
	if logger != nil {
		return logger
	}
	return slog.Default()
}
