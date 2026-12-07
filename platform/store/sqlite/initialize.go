package sqlite

import (
	"context"
	"database/sql"
	"errors"
	"fmt"
	"log/slog"
	"os"
	"path/filepath"
	"time"
)

// initializeDatabaseFile runs under the runtime writer lock. The staging
// database is checkpointed and closed before publication.
func initializeDatabaseFile(ctx context.Context, path string, busyTimeout time.Duration, logger *slog.Logger, migrate func(context.Context, *sql.DB) error) error {
	parent := filepath.Dir(path)
	stage, err := os.MkdirTemp(parent, ".store-init-")
	if err != nil {
		return fmt.Errorf("stage database: %w", err)
	}
	defer func() {
		if err := os.RemoveAll(stage); err != nil {
			logger.WarnContext(ctx, "remove staged database", "path", stage, "error", err)
		}
	}()

	staged := filepath.Join(stage, "store.db")
	file, err := os.OpenFile(staged, os.O_CREATE|os.O_EXCL|os.O_WRONLY, 0644)
	if err != nil {
		return fmt.Errorf("create staged database: %w", err)
	}
	if err := file.Close(); err != nil {
		return fmt.Errorf("close staged database file: %w", err)
	}
	db, err := openDatabaseFile(staged, initializeStaged, busyTimeout)
	if err != nil {
		return err
	}
	initErr := migrate(ctx, db)
	if initErr == nil {
		var busy, frames, checkpointed int
		checkpoint, err := db.PrepareContext(ctx, sqlCheckpointStagedDatabase)
		initErr = err
		if initErr == nil {
			initErr = errors.Join(checkpoint.QueryRowContext(ctx).Scan(&busy, &frames, &checkpointed), checkpoint.Close())
		}
		if initErr == nil && busy != 0 {
			initErr = fmt.Errorf("staged database checkpoint incomplete (%d of %d frames)", checkpointed, frames)
		}
	}
	if err := errors.Join(initErr, db.Close()); err != nil {
		return fmt.Errorf("initialize staged database: %w", err)
	}

	dir, err := os.Open(parent)
	if err != nil {
		return fmt.Errorf("open database directory: %w", err)
	}
	defer dir.Close()
	if err := ctx.Err(); err != nil {
		return err
	}
	// A hard link publishes the complete database atomically and fails if
	// another file already occupies the final path.
	if err := os.Link(staged, path); err != nil {
		return fmt.Errorf("publish database: %w", err)
	}
	if err := dir.Sync(); err != nil {
		return fmt.Errorf("sync published database directory: %w", err)
	}
	return nil
}
