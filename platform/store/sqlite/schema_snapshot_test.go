package sqlite_test

import (
	"context"
	"database/sql"
	"errors"
	"fmt"
	"path/filepath"
	"sync"
	"sync/atomic"
	"testing"
	"time"

	"github.com/stretchr/testify/require"

	"github.com/bpfman/bpfman/lock"
	"github.com/bpfman/bpfman/platform"
	"github.com/bpfman/bpfman/platform/store/sqlite"
)

func TestReadSnapshotDuringSchemaChanges(t *testing.T) {
	ctx, cancel := context.WithTimeout(context.Background(), 20*time.Second)
	defer cancel()
	dir := t.TempDir()
	path := filepath.Join(dir, "store.db")
	lockPath := filepath.Join(dir, ".lock")
	require.NoError(t, lock.Run(ctx, lockPath, func(ctx context.Context, scope lock.WriterScope) error {
		store, err := sqlite.New(ctx, path, testLogger(), scope)
		if err != nil {
			return err
		}
		return store.Close()
	}))
	store, err := sqlite.OpenExistingStore(ctx, path, testLogger())
	require.NoError(t, err)
	defer store.Close()
	writer, err := sql.Open("sqlite3", path+"?_txlock=immediate&_busy_timeout=5000")
	require.NoError(t, err)
	defer writer.Close()
	change := func(up bool) error {
		return lock.Run(ctx, lockPath, func(ctx context.Context, _ lock.WriterScope) error {
			tx, err := writer.BeginTx(ctx, nil)
			if err != nil {
				return err
			}
			defer tx.Rollback()
			ddl := "ALTER TABLE managed_programs RENAME COLUMN alternate_name TO program_name"
			version := "DELETE FROM goose_db_version WHERE version_id = 4"
			if up {
				ddl = "ALTER TABLE managed_programs RENAME COLUMN program_name TO alternate_name"
				version = "INSERT INTO goose_db_version (version_id, is_applied) VALUES (4, 1)"
			}
			if _, err := tx.ExecContext(ctx, ddl); err != nil {
				return err
			}
			if _, err := tx.ExecContext(ctx, version); err != nil {
				return err
			}
			return tx.Commit()
		})
	}
	read := func(reader platform.ObservationReader) error {
		_, err := reader.List(ctx)
		return err
	}

	// Commit an incompatible schema change after validation, before any data query.
	err = store.ReadSnapshot(ctx, func(reader platform.ObservationReader) error {
		if err := change(true); err != nil {
			return err
		}
		return read(reader)
	})
	require.NoError(t, err)
	require.ErrorContains(t, store.ReadSnapshot(ctx, read), "have 4, want 3")
	require.NoError(t, change(false))

	// Keep readers running while the writer alternates between schemas.
	var successful, rejected atomic.Int64
	stop := make(chan struct{})
	failures := make(chan error, 8)
	var readers sync.WaitGroup
	for range 8 {
		readers.Go(func() {
			for {
				select {
				case <-stop:
					return
				default:
				}
				called := false
				fresh, err := sqlite.OpenExistingStore(ctx, path, testLogger())
				if err == nil {
					err = fresh.ReadSnapshot(ctx, func(reader platform.ObservationReader) error {
						called = true
						if err := read(reader); err != nil {
							return err
						}
						return read(reader)
					})
					err = errors.Join(err, fresh.Close())
				}
				switch {
				case err == nil:
					successful.Add(1)
				case !called && errors.Is(err, sqlite.ErrSchemaVersionMismatch):
					rejected.Add(1)
				default:
					failures <- fmt.Errorf("unexpected snapshot outcome: %w", err)
					return
				}
			}
		})
	}
	var writerErr error
	for range 50 {
		if writerErr = change(true); writerErr != nil {
			break
		}
		if writerErr = change(false); writerErr != nil {
			break
		}
	}
	close(stop)
	readers.Wait()
	close(failures)
	require.NoError(t, writerErr)
	for err := range failures {
		require.NoError(t, err)
	}
	require.Positive(t, successful.Load())
	require.Positive(t, rejected.Load())
	t.Logf("100 migrations, %d consistent reads, %d version rejections", successful.Load(), rejected.Load())
}

func TestReadSnapshotCompilesOnlyUsedQueries(t *testing.T) {
	ctx := context.Background()
	dir := t.TempDir()
	path := filepath.Join(dir, "store.db")
	require.NoError(t, lock.Run(ctx, filepath.Join(dir, ".lock"), func(ctx context.Context, scope lock.WriterScope) error {
		store, err := sqlite.New(ctx, path, testLogger(), scope)
		if err != nil {
			return err
		}
		return store.Close()
	}))
	db, err := sql.Open("sqlite3", path)
	require.NoError(t, err)
	_, err = db.ExecContext(ctx, "DROP TABLE link_lsm_details")
	require.NoError(t, err)
	require.NoError(t, db.Close())

	store, err := sqlite.OpenExistingStore(ctx, path, testLogger())
	require.NoError(t, err)
	t.Cleanup(func() { require.NoError(t, store.Close()) })

	err = store.ReadSnapshot(ctx, func(reader platform.ObservationReader) error {
		_, err := reader.ListDispatcherSummaries(ctx)
		return err
	})
	require.NoError(t, err, "dispatcher query must not compile SQL for LSM details")
}
