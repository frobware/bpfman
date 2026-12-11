package sqlite

import (
	"context"
	"log/slog"
	"path/filepath"
	"testing"
	"time"

	"github.com/bpfman/bpfman/platform"
	"github.com/stretchr/testify/require"
)

type startupRetryLogger struct {
	slog.Handler
	retried chan<- struct{}
}

func (h startupRetryLogger) Enabled(context.Context, slog.Level) bool { return true }

func (h startupRetryLogger) Handle(_ context.Context, record slog.Record) error {
	if record.Message == "database open busy, retrying" {
		select {
		case h.retried <- struct{}{}:
		default:
		}
	}
	return nil
}

func TestOpenStoreRetriesBusyProbe(t *testing.T) {
	t.Setenv(envBusyTimeout, "1ms")
	t.Setenv(envTxRetryBackoffs, "50ms,200ms,800ms")
	ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
	defer cancel()
	dir := t.TempDir()
	path := filepath.Join(dir, "store.db")
	lockPath := filepath.Join(dir, ".lock")
	require.NoError(t, openStore(ctx, path, lockPath))

	db := openRaw(t, path)
	conn, err := db.Conn(ctx)
	require.NoError(t, err)
	defer conn.Close()
	var mode string
	require.NoError(t, conn.QueryRowContext(ctx, "PRAGMA journal_mode = DELETE").Scan(&mode))
	require.Equal(t, "delete", mode)
	_, err = conn.ExecContext(ctx, "BEGIN EXCLUSIVE")
	require.NoError(t, err)

	retried := make(chan struct{}, 1)
	result := make(chan error, 1)
	logger := slog.New(startupRetryLogger{Handler: slog.DiscardHandler, retried: retried})
	go func() {
		store, err := OpenStore(ctx, path, lockPath, logger, time.Second)
		if err == nil {
			err = store.Close()
		}
		result <- err
	}()
	select {
	case <-retried:
	case err := <-result:
		t.Fatalf("startup returned before retrying: %v", err)
	case <-ctx.Done():
		t.Fatal(ctx.Err())
	}
	_, err = conn.ExecContext(ctx, "ROLLBACK")
	require.NoError(t, err)
	require.NoError(t, <-result)
}

func TestOpenReadStoreReturnsOnlyReaderAfterSetup(t *testing.T) {
	ctx := context.Background()
	path := filepath.Join(t.TempDir(), "store.db")
	lockPath := filepath.Join(filepath.Dir(path), ".lock")
	logger := discardLogger()

	for _, phase := range []string{"create", "reopen", "upgrade"} {
		t.Run(phase, func(t *testing.T) {
			if phase == "upgrade" {
				db := openRaw(t, path)
				_, err := db.ExecContext(ctx, `
					DROP INDEX idx_link_tcx_by_hook_priority;
					DROP INDEX idx_managed_programs_map_set;
					DELETE FROM goose_db_version WHERE version_id = 3;
				`)
				require.NoError(t, err)
				require.NoError(t, db.Close())
			}

			handle, err := OpenReadStore(ctx, path, lockPath, logger, time.Second)
			require.NoError(t, err)
			t.Cleanup(func() { require.NoError(t, handle.Close()) })
			store := handle.(*readOnlyStore).store
			require.Same(t, store.reader, store.db)
			require.Nil(t, store.stmtSaveProgram.prepared)

			require.NoError(t, handle.ReadSnapshot(ctx, func(reader platform.ObservationReader) error {
				programs, err := reader.List(ctx)
				require.Empty(t, programs)
				return err
			}))
			_, err = store.db.ExecContext(ctx, "CREATE TABLE unexpected_write (id INTEGER)")
			require.ErrorContains(t, err, "readonly database")
		})
	}
}
