package sqlite

import (
	"context"
	"database/sql"
	"embed"
	"errors"
	"fmt"
	"io/fs"

	sqlite3 "github.com/mattn/go-sqlite3"
	"github.com/pressly/goose/v3"
)

// migrationsFS holds the ordered SQL migrations applied to the store.
// Each file is named NNNNN_description.sql and carries goose Up/Down
// annotations; the numeric prefix is the schema version the file
// advances the database to. The lowest is 00001_baseline.sql, the
// initial schema. Add a new file with the next number to evolve the
// schema.
//
//go:embed migrations/*.sql
var migrationsFS embed.FS

// ErrSchemaVersionMismatch reports that the on-disk schema version is
// not the version this build expects. The database is never deleted to
// resolve a mismatch: doing so would orphan the BPF programs, pins, and
// links the database is the only record of. A mismatch is surfaced to
// the caller, not silently repaired by wiping live state.
var ErrSchemaVersionMismatch = errors.New("schema version mismatch")

// ErrSchemaUpgradeRequired signals a readable schema older than this build.
var ErrSchemaUpgradeRequired = errors.New("schema upgrade required")

// migrationProvider builds a goose provider over the embedded
// migrations bound to the store's database handle. goose is silenced so
// migration activity is reported through the store's own slog records
// rather than goose's stdlib logger. Constructing a provider performs
// no database I/O; it only parses the embedded files.
func (s *sqliteStore) migrationProvider() (*goose.Provider, error) {
	sub, err := fs.Sub(migrationsFS, "migrations")
	if err != nil {
		return nil, fmt.Errorf("locate embedded migrations: %w", err)
	}

	provider, err := goose.NewProvider(goose.DialectSQLite3, s.db, sub, goose.WithLogger(goose.NopLogger()))
	if err != nil {
		return nil, fmt.Errorf("create migration provider: %w", err)
	}
	return provider, nil
}

// migrate brings the database up to the latest schema version by
// applying every pending migration in order, each in its own
// transaction. A database already at the latest version is left
// untouched. A database newer than this build understands is refused,
// not downgraded and not wiped.
func (s *sqliteStore) migrate(ctx context.Context) error {
	provider, err := s.migrationProvider()
	if err != nil {
		return err
	}

	target := latestMigrationVersion(provider)

	// GetDBVersion creates the goose version table on a fresh
	// database and reports 0; it returns the recorded version on an
	// existing one. Reading it before Up lets us refuse a
	// from-the-future database rather than no-op past it.
	current, err := provider.GetDBVersion(ctx)
	if err != nil {
		return fmt.Errorf("read schema version: %w", err)
	}

	if current > target {
		return fmt.Errorf("%w: database is at version %d, newer than this build supports (%d); refusing to open", ErrSchemaVersionMismatch, current, target)
	}

	results, err := provider.Up(ctx)
	if err != nil {
		return fmt.Errorf("apply migrations: %w", err)
	}

	if len(results) > 0 {
		s.logger.InfoContext(ctx, "applied schema migrations", "count", len(results), "from", current, "to", target)
	}

	return nil
}

// checkSchemaVersion verifies, without writing, that the database is at
// the schema version this build expects. Read-oriented callers open the
// store without the writer lock, so this path must not create the goose
// version table or apply migrations: it only reads the recorded version
// and compares it against the latest embedded migration.
func (s *sqliteStore) checkSchemaVersion(ctx context.Context) error {
	provider, err := s.migrationProvider()
	if err != nil {
		return err
	}

	target := latestMigrationVersion(provider)

	// Read the same version as Goose's SQLite dialect without initializing
	// its ledger or leaving the transaction that owns the snapshot.
	stmt, err := s.prepareStatement(ctx, sqlReadSchemaVersion)
	if err != nil {
		return s.schemaReadError(ctx, target, err)
	}
	defer stmt.Close()
	var version sql.NullInt64
	err = stmt.QueryRowContext(ctx).Scan(&version)
	if err != nil {
		return s.schemaReadError(ctx, target, err)
	}
	if !version.Valid {
		return fmt.Errorf("%w: migration ledger contains no version", ErrSchemaVersionMismatch)
	}
	current := version.Int64

	if current < target {
		return fmt.Errorf("%w: %w: have %d, want %d", ErrSchemaVersionMismatch, ErrSchemaUpgradeRequired, current, target)
	}
	if current > target {
		return fmt.Errorf("%w: have %d, want %d", ErrSchemaVersionMismatch, current, target)
	}
	return nil
}

func (s *sqliteStore) checkMigrationHistory(ctx context.Context) error {
	provider, err := s.migrationProvider()
	if err != nil {
		return err
	}
	stmt, err := s.prepareStatement(ctx, sqlReadMigrationHistory)
	if err != nil {
		return err
	}
	defer stmt.Close()
	rows, err := stmt.QueryContext(ctx)
	if err != nil {
		return err
	}
	defer rows.Close()
	versions := make(map[int64]bool)
	for rows.Next() {
		var version int64
		if err := rows.Scan(&version); err != nil {
			return err
		}
		versions[version] = true
	}
	if err := rows.Err(); err != nil {
		return err
	}
	for _, source := range provider.ListSources() {
		if !versions[source.Version] {
			return fmt.Errorf("%w: migration %d is missing from the ledger", ErrSchemaVersionMismatch, source.Version)
		}
	}
	return nil
}

func (s *sqliteStore) schemaReadError(ctx context.Context, target int64, err error) error {
	var sqliteErr sqlite3.Error
	if errors.As(err, &sqliteErr) && sqliteErr.Code == sqlite3.ErrError {
		legacy, probeErr := s.isLegacySchema(ctx)
		if probeErr != nil {
			return fmt.Errorf("%w: inspect unversioned schema: %w", ErrSchemaVersionMismatch, probeErr)
		}
		if legacy {
			return fmt.Errorf("%w: %w: legacy schema, want %d", ErrSchemaVersionMismatch, ErrSchemaUpgradeRequired, target)
		}
	}
	return fmt.Errorf("%w: cannot read schema version (database not initialised?): %w", ErrSchemaVersionMismatch, err)
}

// The last pre-Goose schema stamped user_version 16 and had the baseline
// program and link tables. Check both the marker and those tables before
// treating a missing migration ledger as an older schema.
func (s *sqliteStore) isLegacySchema(ctx context.Context) (bool, error) {
	const legacyVersion = 16
	var version int
	var hasLedger bool
	stmt, err := s.prepareStatement(ctx, sqlReadLegacySchemaMarker)
	if err != nil {
		return false, err
	}
	defer stmt.Close()
	err = stmt.QueryRowContext(ctx, goose.DefaultTablename).Scan(&version, &hasLedger)
	if err != nil || hasLedger || version != legacyVersion {
		return false, err
	}

	baseline, err := s.conn.PrepareContext(ctx, sqlCheckLegacyBaseline)
	if err != nil {
		return false, err
	}
	return true, baseline.Close()
}

// latestMigrationVersion returns the highest version among the embedded
// migrations, i.e. the schema version this build targets.
func latestMigrationVersion(provider *goose.Provider) int64 {
	var latest int64
	for _, src := range provider.ListSources() {
		if src.Version > latest {
			latest = src.Version
		}
	}
	return latest
}
