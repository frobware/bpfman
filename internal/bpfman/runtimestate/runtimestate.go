// Package runtimestate opens bpfman's runtime filesystem, store, and
// kernel adapters.
package runtimestate

import (
	"context"
	"errors"
	"fmt"
	"log/slog"
	"time"

	"github.com/bpfman/bpfman/fs"
	fsruntime "github.com/bpfman/bpfman/fs/runtime"
	"github.com/bpfman/bpfman/inspect"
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

// OpenStore opens a database ready for commands to use.
func OpenStore(ctx context.Context, layout fs.Layout, logger *slog.Logger, lockTimeout time.Duration) (platform.Store, error) {
	if !layout.Valid() {
		return nil, errors.New("invalid runtime layout")
	}
	return sqlite.OpenStore(ctx, layout.DBPath(), layout.LockPath(), defaultLogger(logger), lockTimeout)
}

// OpenReadStore prepares the database and returns its read-only view.
func OpenReadStore(ctx context.Context, layout fs.Layout, logger *slog.Logger, lockTimeout time.Duration) (platform.ReadStore, error) {
	if !layout.Valid() {
		return nil, errors.New("invalid runtime layout")
	}
	return sqlite.OpenReadStore(ctx, layout.DBPath(), layout.LockPath(), defaultLogger(logger), lockTimeout)
}

// OpenRuntime prepares the filesystem and kernel adapters for mutations.
func OpenRuntime(ctx context.Context, layout fs.Layout, logger *slog.Logger, lockTimeout time.Duration) (*Runtime, error) {
	logger = defaultLogger(logger)
	store, err := OpenStore(ctx, layout, logger, lockTimeout)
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
	scanner, err := r.fs.OpenScanner()
	if err != nil {
		return nil, err
	}
	defer scanner.Close()
	return inspect.Observe(ctx, records, r.kernel, scanner), nil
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
