package sqlite

import (
	"context"
	"database/sql"
	"errors"
	"log/slog"
	"os"
	"path/filepath"
	"testing"
	"time"

	"github.com/bpfman/bpfman/platform"
	"github.com/stretchr/testify/require"
)

func TestInitializeDatabasePublishesOnlyCompletedSchema(t *testing.T) {
	t.Parallel()

	ctx := context.Background()
	dir := t.TempDir()
	path := filepath.Join(dir, "store.db")
	logger := slog.New(slog.DiscardHandler)

	err := initializeDatabaseFile(ctx, path, time.Second, logger, func(ctx context.Context, db *sql.DB) error {
		_, err := os.Stat(path)
		require.ErrorIs(t, err, os.ErrNotExist)

		return (&sqliteStore{db: db, logger: logger}).migrate(ctx)
	})
	require.NoError(t, err)

	store, err := OpenExistingStore(ctx, path, logger)
	require.NoError(t, err)
	t.Cleanup(func() { require.NoError(t, store.Close()) })
	require.NoError(t, store.ReadSnapshot(ctx, func(reader platform.ObservationReader) error {
		programs, err := reader.List(ctx)
		require.Empty(t, programs)
		return err
	}))
}

func TestInitializeDatabaseFailureLeavesNoPublishedFile(t *testing.T) {
	t.Parallel()

	ctx := context.Background()
	dir := t.TempDir()
	path := filepath.Join(dir, "store.db")
	logger := slog.New(slog.DiscardHandler)
	migrationFailure := errors.New("injected migration failure")

	err := initializeDatabaseFile(ctx, path, time.Second, logger, func(ctx context.Context, db *sql.DB) error {
		_, err := db.ExecContext(ctx, "CREATE TABLE incomplete (id INTEGER PRIMARY KEY)")
		require.NoError(t, err)
		return migrationFailure
	})

	require.ErrorIs(t, err, migrationFailure)
	entries, err := os.ReadDir(dir)
	require.NoError(t, err)
	require.Empty(t, entries)
}

func TestInitializeDatabasePreservesExistingFileAtPublication(t *testing.T) {
	t.Parallel()

	ctx := context.Background()
	dir := t.TempDir()
	path := filepath.Join(dir, "store.db")
	logger := slog.New(slog.DiscardHandler)
	existing := []byte("existing file")

	err := initializeDatabaseFile(ctx, path, time.Second, logger, func(ctx context.Context, db *sql.DB) error {
		if err := (&sqliteStore{db: db, logger: logger}).migrate(ctx); err != nil {
			return err
		}
		return os.WriteFile(path, existing, 0644)
	})

	require.ErrorIs(t, err, os.ErrExist)
	contents, err := os.ReadFile(path)
	require.NoError(t, err)
	require.Equal(t, existing, contents)
	entries, err := os.ReadDir(dir)
	require.NoError(t, err)
	require.Len(t, entries, 1)
}
