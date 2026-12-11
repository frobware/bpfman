package runtimestate

import (
	"context"
	"database/sql"
	"errors"
	"io"
	"log/slog"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
	"time"

	"github.com/stretchr/testify/require"

	"github.com/bpfman/bpfman/fs"
	"github.com/bpfman/bpfman/lock"
	"github.com/bpfman/bpfman/platform"
	"github.com/bpfman/bpfman/platform/store/sqlite"
)

func TestOpenStoreWaitsForRuntimeWriterLock(t *testing.T) {
	t.Parallel()

	dir := t.TempDir()
	logger := slog.New(slog.NewTextHandler(io.Discard, nil))
	layout, err := fs.New(dir)
	require.NoError(t, err)

	lockPath := filepath.Join(dir, ".lock")
	readyPath := filepath.Join(dir, "holder.ready")
	holder := exec.Command("flock", lockPath, "sh", "-c", `touch "$0"; sleep 1`, readyPath)
	holder.Stdout = os.Stdout
	holder.Stderr = os.Stderr
	require.NoError(t, holder.Start())
	t.Cleanup(func() {
		_ = holder.Process.Kill()
		_ = holder.Wait()
	})
	require.Eventually(t, func() bool {
		_, err := os.Stat(readyPath)
		return err == nil
	}, time.Second, time.Millisecond)
	require.Eventually(t, func() bool {
		opened, err := OpenStore(context.Background(), layout, logger, 10*time.Millisecond)
		if opened != nil {
			_ = opened.Close()
		}
		return err != nil && strings.Contains(err.Error(), "timed out waiting for lock")
	}, time.Second, time.Millisecond)
	_, err = os.Stat(filepath.Join(dir, "store.db"))
	require.True(t, os.IsNotExist(err), "database was created while runtime lock was held")
}

func createSchemaFixture(t *testing.T, version int) (fs.Layout, *slog.Logger) {
	t.Helper()
	ctx := context.Background()
	layout, err := fs.New(t.TempDir())
	require.NoError(t, err)
	logger := slog.New(slog.DiscardHandler)
	require.NoError(t, lock.Run(ctx, layout.LockPath(), func(ctx context.Context, scope lock.WriterScope) error {
		store, err := sqlite.New(ctx, layout.DBPath(), logger, scope)
		if err != nil {
			return err
		}
		return store.Close()
	}))
	db, err := sql.Open("sqlite3", layout.DBPath())
	require.NoError(t, err)
	defer db.Close()
	switch version {
	case 2:
		// Roll back the index migration so the real upgrader can apply it.
		_, err = db.Exec(`DROP INDEX idx_link_tcx_by_hook_priority;
			DROP INDEX idx_managed_programs_map_set;
			DELETE FROM goose_db_version WHERE version_id = 3`)
	case 0:
		_, err = db.Exec(`DROP INDEX idx_link_tcx_by_hook_priority;
			DROP INDEX idx_managed_programs_map_set;
			DROP TABLE link_lsm_details;
			DROP TABLE goose_db_version;
			PRAGMA user_version = 16`)
	case 4:
		_, err = db.Exec(`INSERT INTO goose_db_version (version_id, is_applied) VALUES (4, 1)`)
	}
	require.NoError(t, err)
	return layout, logger
}

type schemaWaitLogger struct {
	slog.Handler
	waiting chan<- struct{}
}

func (h schemaWaitLogger) Enabled(context.Context, slog.Level) bool { return true }

func (h schemaWaitLogger) Handle(_ context.Context, record slog.Record) error {
	if record.Message == "waiting to prepare database" {
		h.waiting <- struct{}{}
	}
	return nil
}

func TestReadStoreWaitsForUpgrade(t *testing.T) {
	t.Parallel()

	t.Run("versioned", func(t *testing.T) { testReadStoreWaitsForUpgrade(t, 2) })
	t.Run("legacy", func(t *testing.T) { testReadStoreWaitsForUpgrade(t, 0) })
}

func testReadStoreWaitsForUpgrade(t *testing.T, version int) {
	t.Helper()
	layout, logger := createSchemaFixture(t, version)
	ctx, cancel := context.WithTimeout(context.Background(), 15*time.Second)
	defer cancel()
	const readers = 8
	results := make(chan error, readers)
	waiting := make(chan struct{}, readers)
	readerLogger := slog.New(schemaWaitLogger{Handler: slog.DiscardHandler, waiting: waiting})
	require.NoError(t, lock.Run(ctx, layout.LockPath(), func(writerCtx context.Context, scope lock.WriterScope) error {
		// An old schema takes the slow path and waits on the held lock.
		_, err := sqlite.OpenStore(ctx, layout.DBPath(), layout.LockPath(), logger, 10*time.Millisecond)
		var timeout *lock.TimeoutError
		require.ErrorAs(t, err, &timeout)

		for range readers {
			go func() {
				store, err := sqlite.OpenStore(ctx, layout.DBPath(), layout.LockPath(), readerLogger, 10*time.Second)
				if err == nil {
					err = store.ReadSnapshot(ctx, func(reader platform.ObservationReader) error {
						_, err := reader.List(ctx)
						return err
					})
					err = errors.Join(err, store.Close())
				}
				results <- err
			}()
		}
		for range readers {
			select {
			case <-waiting:
			case <-ctx.Done():
				return ctx.Err()
			}
		}
		store, err := sqlite.New(writerCtx, layout.DBPath(), logger, scope)
		if err != nil {
			return err
		}
		return store.Close()
	}))
	for range readers {
		require.NoError(t, <-results)
	}
}

func TestOpenStoreUpgradesWithoutAnotherWriter(t *testing.T) {
	t.Parallel()
	ctx := context.Background()
	layout, logger := createSchemaFixture(t, 2)
	store, err := sqlite.OpenStore(ctx, layout.DBPath(), layout.LockPath(), logger, time.Second)
	require.NoError(t, err)
	require.NoError(t, store.Close())
	current, err := sqlite.OpenExistingStore(ctx, layout.DBPath(), logger)
	require.NoError(t, err)
	require.NoError(t, current.Close())
}

func TestReadStoreSchemaPathsWhileWriterLockIsHeld(t *testing.T) {
	t.Parallel()

	for _, version := range []int{2, 3, 4} {
		layout, logger := createSchemaFixture(t, version)
		ctx := context.Background()
		require.NoError(t, lock.Run(ctx, layout.LockPath(), func(_ context.Context, _ lock.WriterScope) error {
			if version == 2 {
				deadline, cancel := context.WithTimeout(ctx, 10*time.Millisecond)
				defer cancel()
				_, err := sqlite.OpenStore(deadline, layout.DBPath(), layout.LockPath(), logger, time.Second)
				require.ErrorIs(t, err, context.DeadlineExceeded)
				return nil
			}
			store, err := sqlite.OpenStore(ctx, layout.DBPath(), layout.LockPath(), logger, 10*time.Millisecond)
			if version == 3 {
				require.NoError(t, err)
				require.NoError(t, store.Close())
			} else {
				require.ErrorContains(t, err, "have 4, want 3")
				require.NotErrorIs(t, err, sqlite.ErrSchemaUpgradeRequired)
			}
			return nil
		}))
	}
}

func TestReadStoreReportsSchemaErrorAfterFailedUpgrade(t *testing.T) {
	t.Parallel()
	ctx := context.Background()
	layout, logger := createSchemaFixture(t, 2)
	db, err := sql.Open("sqlite3", layout.DBPath())
	require.NoError(t, err)
	_, err = db.ExecContext(ctx, "CREATE INDEX idx_link_tcx_by_hook_priority ON link_tcx_details(nsid)")
	require.NoError(t, err)
	require.NoError(t, db.Close())

	store, err := sqlite.OpenStore(ctx, layout.DBPath(), layout.LockPath(), logger, time.Second)
	require.Nil(t, store)
	require.ErrorContains(t, err, "idx_link_tcx_by_hook_priority already exists")
	current, openErr := sqlite.OpenExistingStore(ctx, layout.DBPath(), logger)
	require.Nil(t, current)
	require.ErrorIs(t, openErr, sqlite.ErrSchemaUpgradeRequired)
}

func TestOpenStoreRejectsMigrationLedgerGap(t *testing.T) {
	layout, logger := createSchemaFixture(t, 3)
	db, err := sql.Open("sqlite3", layout.DBPath())
	require.NoError(t, err)
	_, err = db.Exec("DELETE FROM goose_db_version WHERE version_id = 2")
	require.NoError(t, err)
	require.NoError(t, db.Close())

	store, err := OpenStore(context.Background(), layout, logger, time.Second)
	if store != nil {
		defer store.Close()
	}
	require.ErrorIs(t, err, sqlite.ErrSchemaVersionMismatch)
	require.ErrorContains(t, err, "migration 2")
}
