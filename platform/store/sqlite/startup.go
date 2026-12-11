package sqlite

import (
	"context"
	"errors"
	"log/slog"
	"os"
	"time"

	"github.com/bpfman/bpfman/lock"
	"github.com/bpfman/bpfman/platform"
	sqlite3 "github.com/mattn/go-sqlite3"
)

// OpenStore prepares the database and returns a handle for a command that can mutate it.
func OpenStore(ctx context.Context, dbPath, lockPath string, logger *slog.Logger, timeout time.Duration) (platform.Store, error) {
	store, err := openReadyStore(ctx, dbPath, lockPath, logger, timeout, true)
	if err != nil {
		return nil, err
	}
	return store, nil
}

// OpenReadStore prepares the same database and returns a read-only handle.
func OpenReadStore(ctx context.Context, dbPath, lockPath string, logger *slog.Logger, timeout time.Duration) (platform.ReadStore, error) {
	store, err := openReadyStore(ctx, dbPath, lockPath, logger, timeout, false)
	if err != nil {
		return nil, err
	}
	return &readOnlyStore{store: store}, nil
}

func openReadyStore(ctx context.Context, dbPath, lockPath string, logger *slog.Logger, timeout time.Duration, writable bool) (*sqliteStore, error) {
	if err := ctx.Err(); err != nil {
		return nil, err
	}
	if logger == nil {
		logger = slog.Default()
	}
	busyTimeout, backoffs := resolveTuning(logger)
	probe := func() (*sqliteStore, error) {
		return retryOpen(ctx, logger, backoffs, func() (*sqliteStore, error) {
			return openCurrentStore(ctx, dbPath, logger, busyTimeout, backoffs, writable)
		})
	}
	store, err := probe()
	if err == nil {
		return store, nil
	}
	if !needsStoreSetup(err) {
		return nil, err
	}
	logger.DebugContext(ctx, "waiting to prepare database", "error", err)
	err = lock.RunWithTimeout(ctx, lockPath, logger, timeout, func(ctx context.Context, writer lock.WriterScope) error {
		store, err = probe()
		if needsStoreSetup(err) {
			store, err = newStore(ctx, dbPath, logger, writer, writable)
		}
		return err
	})
	return store, err
}

var errWALRequired = errors.New("store requires WAL setup")

func needsStoreSetup(err error) bool {
	var sqliteErr sqlite3.Error
	return errors.Is(err, os.ErrNotExist) ||
		errors.Is(err, ErrSchemaUpgradeRequired) ||
		errors.Is(err, errWALRequired) ||
		errors.As(err, &sqliteErr) && sqliteErr.ExtendedCode == sqlite3.ErrReadonlyRollback
}

func openCurrentStore(ctx context.Context, dbPath string, logger *slog.Logger, busyTimeout time.Duration, backoffs []time.Duration, writable bool) (*sqliteStore, error) {
	if _, err := os.Lstat(dbPath); err != nil {
		return nil, err
	}

	logger = logger.With("component", "store", "db", dbPath)
	reader, err := openDatabaseFile(dbPath, readExisting, busyTimeout)
	if err != nil {
		return nil, err
	}
	store := &sqliteStore{db: reader, conn: reader, reader: reader, logger: logger}
	if err := store.withReadSnapshot(ctx, func(snapshot *sqliteStore) error {
		if err := snapshot.checkSchemaVersion(ctx); err != nil {
			return err
		}
		if err := snapshot.checkMigrationHistory(ctx); err != nil {
			return err
		}
		stmt, err := snapshot.prepareStatement(ctx, sqlReadJournalMode)
		if err != nil {
			return err
		}
		defer stmt.Close()
		var mode string
		if err := stmt.QueryRowContext(ctx).Scan(&mode); err != nil {
			return err
		}
		if mode != "wal" {
			return errWALRequired
		}
		return nil
	}); err != nil {
		return nil, errors.Join(err, store.Close())
	}
	if !writable {
		return store, nil
	}
	db, err := openDatabaseFile(dbPath, writeExisting, busyTimeout)
	if err != nil {
		return nil, errors.Join(err, store.Close())
	}
	store.db, store.conn = db, db
	store.txRetryBackoffs = backoffs
	if err := store.prepareStatements(ctx); err != nil {
		return nil, errors.Join(err, store.Close())
	}
	return store, nil
}

func retryOpen(ctx context.Context, logger *slog.Logger, txRetryBackoffs []time.Duration, open func() (*sqliteStore, error)) (*sqliteStore, error) {
	for attempt := 0; ; attempt++ {
		if err := ctx.Err(); err != nil {
			return nil, err
		}
		s, err := open()
		if err == nil {
			if attempt > 0 {
				logger.InfoContext(ctx, "database opened after retry", "attempts", attempt+1)
			}
			return s, nil
		}
		if !isBusyError(err) || attempt >= len(txRetryBackoffs) {
			return nil, err
		}

		wait := txRetryBackoffs[attempt]
		logger.WarnContext(ctx, "database open busy, retrying", "attempt", attempt+1, "max_attempts", len(txRetryBackoffs)+1, "backoff_ms", wait.Milliseconds(), "error", err)
		select {
		case <-ctx.Done():
			return nil, ctx.Err()
		case <-time.After(wait):
		}
	}
}
