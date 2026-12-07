package sqlite

import (
	"context"
	"database/sql"
	"fmt"
	"io"
	"io/fs"
	"log/slog"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"

	sqlite3 "github.com/mattn/go-sqlite3"
	"github.com/pressly/goose/v3"
	"github.com/pressly/goose/v3/database"
	"github.com/stretchr/testify/require"

	"github.com/bpfman/bpfman/lock"
)

// addNotesMigration is a synthetic second migration used to prove that
// a real schema change applied on top of the baseline preserves data.
const addNotesMigration = `-- +goose Up
ALTER TABLE map_sets ADD COLUMN notes TEXT;

-- +goose Down
ALTER TABLE map_sets DROP COLUMN notes;
`

func discardLogger() *slog.Logger {
	return slog.New(slog.NewTextHandler(io.Discard, nil))
}

// openStore opens (creating and migrating) a file store at dbPath under
// the writer lock and closes it, returning any error from New.
func openStore(ctx context.Context, dbPath, lockPath string) error {
	return lock.Run(ctx, lockPath, func(ctx context.Context, wl lock.WriterScope) error {
		store, err := New(ctx, dbPath, discardLogger(), wl)
		if err != nil {
			return err
		}
		return store.Close()
	})
}

// openRaw opens a bare connection to dbPath for test probes and
// closes it on cleanup.
func openRaw(t *testing.T, dbPath string) *sql.DB {
	t.Helper()
	db, err := sql.Open(driverName, dbPath)
	require.NoError(t, err)
	t.Cleanup(func() { db.Close() })
	return db
}

// latestKnownVersion is the highest version among the embedded
// migrations, i.e. the version a freshly opened store lands at.
func latestKnownVersion(t *testing.T, db *sql.DB) int64 {
	t.Helper()
	sub, err := fs.Sub(migrationsFS, "migrations")
	require.NoError(t, err)
	provider, err := goose.NewProvider(goose.DialectSQLite3, db, sub, goose.WithLogger(goose.NopLogger()))
	require.NoError(t, err)
	return latestMigrationVersion(provider)
}

// recordedVersion reads the version goose has recorded for the
// database, without writing.
func recordedVersion(t *testing.T, ctx context.Context, db *sql.DB) int64 {
	t.Helper()
	store, err := database.NewStore(goose.DialectSQLite3, goose.DefaultTablename)
	require.NoError(t, err)
	v, err := store.GetLatestVersion(ctx, db)
	require.NoError(t, err)
	return v
}

func tableExists(t *testing.T, ctx context.Context, db *sql.DB, name string) bool {
	t.Helper()
	var n int
	require.NoError(t, db.QueryRowContext(ctx, "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = ?", name).Scan(&n))
	return n == 1
}

func countRows(t *testing.T, ctx context.Context, db *sql.DB, table string) int {
	t.Helper()
	var n int
	require.NoError(t, db.QueryRowContext(ctx, fmt.Sprintf("SELECT count(*) FROM %s", table)).Scan(&n))
	return n
}

// TestMigrateFreshDatabaseLandsAtLatest proves a brand-new database is
// migrated up to the latest schema version and carries the schema.
func TestMigrateFreshDatabaseLandsAtLatest(t *testing.T) {
	t.Parallel()

	ctx := context.Background()
	dir := t.TempDir()
	dbPath := filepath.Join(dir, "store.db")
	lockPath := filepath.Join(dir, ".lock")

	require.NoError(t, openStore(ctx, dbPath, lockPath))

	db := openRaw(t, dbPath)
	require.Equal(t, latestKnownVersion(t, db), recordedVersion(t, ctx, db))
	require.True(t, tableExists(t, ctx, db, "managed_programs"), "schema should be present")
}

func TestMigrateSchemaTwoToThreeIndexesExistingRows(t *testing.T) {
	t.Parallel()

	ctx := context.Background()
	dir := t.TempDir()
	dbPath := filepath.Join(dir, "store.db")
	lockPath := filepath.Join(dir, ".lock")
	db := openRaw(t, dbPath)
	sub, err := fs.Sub(migrationsFS, "migrations")
	require.NoError(t, err)
	provider, err := goose.NewProvider(goose.DialectSQLite3, db, sub, goose.WithLogger(goose.NopLogger()))
	require.NoError(t, err)
	_, err = provider.UpTo(ctx, 2)
	require.NoError(t, err)
	_, err = db.ExecContext(ctx, `
		INSERT INTO map_sets(id, pin_path, created_at) VALUES (1, '/maps/1', 'now');
	`)
	require.NoError(t, err)
	_, err = db.ExecContext(ctx, `
		INSERT INTO managed_programs(program_id, program_name, program_type, object_path, pin_path, map_set_id, created_at)
		VALUES (42, 'tcx', 'tcx', '/tcx.o', '/prog/42', 1, 'now')
	`)
	require.NoError(t, err)
	_, err = db.ExecContext(ctx, `
		INSERT INTO links(id, kind, kernel_prog_id, created_at) VALUES (7, 'tcx', 42, 'now')
	`)
	require.NoError(t, err)
	_, err = db.ExecContext(ctx, `
		INSERT INTO link_tcx_details(id, interface, ifindex, direction, priority, nsid)
		VALUES (7, 'eth0', 2, 'ingress', 100, 1)
	`)
	require.NoError(t, err)

	require.NoError(t, db.Close())
	require.NoError(t, openStore(ctx, dbPath, lockPath))
	db = openRaw(t, dbPath)
	require.Equal(t, int64(3), recordedVersion(t, ctx, db))
	require.Equal(t, 1, countRows(t, ctx, db, "managed_programs"))
	require.Equal(t, 1, countRows(t, ctx, db, "link_tcx_details"))

	for _, tc := range []struct {
		query string
		args  []any
		want  string
	}{
		{"SELECT program_id FROM managed_programs WHERE map_set_id = ? ORDER BY program_id", []any{1}, "USING COVERING INDEX idx_managed_programs_map_set"},
		{"SELECT peer.id FROM link_tcx_details target JOIN link_tcx_details peer ON peer.nsid = target.nsid AND peer.ifindex = target.ifindex AND peer.direction = target.direction WHERE target.id = ?", []any{7}, "USING COVERING INDEX idx_link_tcx_by_hook_priority"},
		{"SELECT l.id FROM links l JOIN link_tcx_details td ON l.id = td.id WHERE td.nsid = ? AND td.ifindex = ? AND td.direction = ? ORDER BY td.priority, td.id", []any{1, 2, "ingress"}, "USING COVERING INDEX idx_link_tcx_by_hook_priority"},
	} {
		rows, err := db.QueryContext(ctx, "EXPLAIN QUERY PLAN "+tc.query, tc.args...)
		require.NoError(t, err)
		var details []string
		for rows.Next() {
			var id, parent, unused int
			var detail string
			require.NoError(t, rows.Scan(&id, &parent, &unused, &detail))
			details = append(details, detail)
		}
		require.NoError(t, rows.Err())
		require.NoError(t, rows.Close())
		require.Contains(t, strings.Join(details, "\n"), tc.want)
		require.NotContains(t, strings.Join(details, "\n"), "USE TEMP B-TREE")
	}
}

// TestMigrateAdoptsExistingDatabaseWithoutWipe is the headline of this
// change: reopening a database that already carries the schema but has
// no goose bookkeeping (the shape every pre-goose database has on disk)
// adopts it in place. The data survives -- it is no longer deleted on a
// version change -- and goose takes over version tracking.
func TestMigrateAdoptsExistingDatabaseWithoutWipe(t *testing.T) {
	t.Parallel()

	ctx := context.Background()
	dir := t.TempDir()
	dbPath := filepath.Join(dir, "store.db")
	lockPath := filepath.Join(dir, ".lock")

	// Create a baseline-schema database and write a row. A pre-goose
	// database carries the baseline shape only -- later migrations did
	// not exist when it was written -- so seed with UpTo(1), not a full
	// open, which would bake in every later migration and make adoption
	// re-apply them onto a schema that already has their changes.
	seed := openRaw(t, dbPath)
	sub, err := fs.Sub(migrationsFS, "migrations")
	require.NoError(t, err)
	seedProvider, err := goose.NewProvider(goose.DialectSQLite3, seed, sub, goose.WithLogger(goose.NopLogger()))
	require.NoError(t, err)
	_, err = seedProvider.UpTo(ctx, 1)
	require.NoError(t, err)
	_, err = seed.ExecContext(ctx, "INSERT INTO map_sets(id, pin_path, created_at) VALUES (1, '/pin', 'now')")
	require.NoError(t, err)

	// Strip goose's bookkeeping and stamp the legacy PRAGMA
	// user_version to mimic a database written by the pre-goose build.
	_, err = seed.ExecContext(ctx, "DROP TABLE goose_db_version")
	require.NoError(t, err)
	_, err = seed.ExecContext(ctx, "PRAGMA user_version = 16")
	require.NoError(t, err)
	require.NoError(t, seed.Close())

	// Reopening must adopt the existing schema rather than wipe it,
	// then migrate it forward to the latest version.
	require.NoError(t, openStore(ctx, dbPath, lockPath))

	db := openRaw(t, dbPath)
	require.Equal(t, 1, countRows(t, ctx, db, "map_sets"), "row must survive reopen")
	require.Equal(t, latestKnownVersion(t, db), recordedVersion(t, ctx, db))
}

// TestMigrateRefusesNewerDatabaseWithoutWipe proves a database recorded
// at a version newer than this build understands is refused, not
// downgraded and not deleted.
func TestMigrateRefusesNewerDatabaseWithoutWipe(t *testing.T) {
	t.Parallel()

	ctx := context.Background()
	dir := t.TempDir()
	dbPath := filepath.Join(dir, "store.db")
	lockPath := filepath.Join(dir, ".lock")

	require.NoError(t, openStore(ctx, dbPath, lockPath))
	seed := openRaw(t, dbPath)
	_, err := seed.ExecContext(ctx, "INSERT INTO map_sets(id, pin_path, created_at) VALUES (1, '/pin', 'now')")
	require.NoError(t, err)

	// Record a version far beyond any embedded migration.
	_, err = seed.ExecContext(ctx, "INSERT INTO goose_db_version(version_id, is_applied) VALUES (9999, 1)")
	require.NoError(t, err)
	require.NoError(t, seed.Close())

	err = openStore(ctx, dbPath, lockPath)
	require.Error(t, err)
	require.ErrorIs(t, err, ErrSchemaVersionMismatch)

	db := openRaw(t, dbPath)
	require.Equal(t, 1, countRows(t, ctx, db, "map_sets"), "data must be left intact on refusal")
}

// TestForwardMigrationPreservesData proves the framework supports real
// future migrations: a schema change applied on top of the baseline
// advances the version and leaves existing rows in place.
func TestForwardMigrationPreservesData(t *testing.T) {
	t.Parallel()

	ctx := context.Background()
	dir := t.TempDir()

	// Assemble a migrations directory: the real baseline plus a
	// synthetic follow-up that adds a column.
	migDir := filepath.Join(dir, "migrations")
	require.NoError(t, os.MkdirAll(migDir, 0o755))
	baseline, err := migrationsFS.ReadFile("migrations/00001_baseline.sql")
	require.NoError(t, err)
	require.NoError(t, os.WriteFile(filepath.Join(migDir, "00001_baseline.sql"), baseline, 0o644))
	require.NoError(t, os.WriteFile(filepath.Join(migDir, "00002_add_notes.sql"), []byte(addNotesMigration), 0o644))

	dbPath := filepath.Join(dir, "store.db")
	db, err := sql.Open(driverName, dbPath)
	require.NoError(t, err)
	defer db.Close()

	provider, err := goose.NewProvider(goose.DialectSQLite3, db, os.DirFS(migDir), goose.WithLogger(goose.NopLogger()))
	require.NoError(t, err)

	// Apply only the baseline, then write a row.
	_, err = provider.UpTo(ctx, 1)
	require.NoError(t, err)
	_, err = db.ExecContext(ctx, "INSERT INTO map_sets(id, pin_path, created_at) VALUES (1, '/pin', 'now')")
	require.NoError(t, err)

	// Apply the follow-up migration.
	_, err = provider.Up(ctx)
	require.NoError(t, err)

	version, err := provider.GetDBVersion(ctx)
	require.NoError(t, err)
	require.Equal(t, int64(2), version)

	require.Equal(t, 1, countRows(t, ctx, db, "map_sets"), "row must survive the migration")

	// The new column must exist and be writable.
	_, err = db.ExecContext(ctx, "UPDATE map_sets SET notes = 'hello' WHERE id = 1")
	require.NoError(t, err)
}

func TestReadStoreRejectsLegacyMarkerWithoutBaseline(t *testing.T) {
	t.Parallel()

	ctx := context.Background()
	path := filepath.Join(t.TempDir(), "store.db")
	db := openRaw(t, path)
	_, err := db.ExecContext(ctx, "PRAGMA user_version = 16")
	require.NoError(t, err)
	require.NoError(t, db.Close())

	store, err := OpenExistingStore(ctx, path, slog.New(slog.DiscardHandler))
	require.Nil(t, store)
	require.ErrorIs(t, err, ErrSchemaVersionMismatch)
	require.NotErrorIs(t, err, ErrSchemaUpgradeRequired)
}

func TestMutableOpenRejectsUnknownUnversionedDatabase(t *testing.T) {
	t.Parallel()

	ctx := context.Background()
	dir := t.TempDir()
	path := filepath.Join(dir, "store.db")
	db := openRaw(t, path)
	_, err := db.ExecContext(ctx, "CREATE TABLE unrelated (id INTEGER PRIMARY KEY); INSERT INTO unrelated VALUES (42)")
	require.NoError(t, err)
	require.NoError(t, db.Close())

	before, err := os.ReadFile(path)
	require.NoError(t, err)
	require.ErrorIs(t, openStore(ctx, path, filepath.Join(dir, ".lock")), ErrSchemaVersionMismatch)
	after, err := os.ReadFile(path)
	require.NoError(t, err)
	require.Equal(t, before, after)
}

func TestMutableOpenRecoversHotRollbackJournal(t *testing.T) {
	ctx := context.Background()
	if path := os.Getenv("BPFMAN_TEST_CRASH_DATABASE"); path != "" {
		db := openRaw(t, path)
		tx, err := db.BeginTx(ctx, nil)
		require.NoError(t, err)
		_, err = tx.ExecContext(ctx, "PRAGMA cache_size = 1; UPDATE map_sets SET pin_path = printf('%01048576d', 1)")
		require.NoError(t, err)
		// Simulate an interrupted writer without running SQLite cleanup.
		os.Exit(0)
	}

	dir := t.TempDir()
	path := filepath.Join(dir, "store.db")
	lockPath := filepath.Join(dir, ".lock")
	require.NoError(t, openStore(ctx, path, lockPath))
	db := openRaw(t, path)
	var mode string
	require.NoError(t, db.QueryRowContext(ctx, "PRAGMA journal_mode = DELETE").Scan(&mode))
	require.Equal(t, "delete", mode)
	_, err := db.ExecContext(ctx, "INSERT INTO map_sets(id, pin_path, created_at) VALUES (1, '/original', 'now')")
	require.NoError(t, err)
	require.NoError(t, db.Close())

	child := exec.Command(os.Args[0], "-test.run=^TestMutableOpenRecoversHotRollbackJournal$")
	child.Env = append(os.Environ(), "BPFMAN_TEST_CRASH_DATABASE="+path)
	output, err := child.CombinedOutput()
	require.NoError(t, err, "%s", output)

	reader, err := OpenExistingStore(ctx, path, discardLogger())
	require.Nil(t, reader)
	var sqliteErr sqlite3.Error
	require.ErrorAs(t, err, &sqliteErr)
	require.Equal(t, sqlite3.ErrReadonlyRollback, sqliteErr.ExtendedCode)

	require.NoError(t, openStore(ctx, path, lockPath))
	restored := openRaw(t, path)
	require.NoError(t, restored.QueryRowContext(ctx, "PRAGMA journal_mode").Scan(&mode))
	require.Equal(t, "wal", mode)
	var pin string
	require.NoError(t, restored.QueryRowContext(ctx, "SELECT pin_path FROM map_sets WHERE id = 1").Scan(&pin))
	require.Equal(t, "/original", pin)
}
