package sqlite

import (
	"context"
	"database/sql"
	"errors"
	"fmt"
	"net/url"
	"path/filepath"
	"strconv"
	"time"

	sqlite3 "github.com/mattn/go-sqlite3"
)

// driverName is the database/sql driver registered by
// github.com/mattn/go-sqlite3, the only SQLite driver this package
// uses. The store links the SQLite C library through cgo, which the
// project requires anyway: the bpfman-ns transport uses a C
// constructor, so CGO_ENABLED=1 is mandatory.
const driverName = "sqlite3"

type databaseAccess uint8

const (
	readExisting databaseAccess = iota
	writeExisting
	initializeStaged
)

// openDatabaseFile configures pooled connections to an existing database.
// Read transactions stay deferred. Writers reserve their slot at BEGIN.
func openDatabaseFile(path string, access databaseAccess, busyTimeout time.Duration) (*sql.DB, error) {
	absolute, err := filepath.Abs(path)
	if err != nil {
		return nil, fmt.Errorf("resolve database path: %w", err)
	}
	params := url.Values{
		"mode":          {"ro"},
		"_busy_timeout": {strconv.FormatInt(busyTimeout.Milliseconds(), 10)},
		"_foreign_keys": {"1"},
	}
	if access != readExisting {
		params.Set("mode", "rw")
		params.Set("_txlock", "immediate")
		params.Set("_synchronous", "FULL")
	}
	if access == initializeStaged {
		params.Set("_journal_mode", "WAL")
	}
	location := url.URL{Scheme: "file", Path: absolute, RawQuery: params.Encode()}
	db, err := sql.Open(driverName, location.String())
	if err != nil {
		return nil, fmt.Errorf("open database: %w", err)
	}
	return db, nil
}

// enableWAL switches the admitted database to persistent WAL mode.
func enableWAL(ctx context.Context, db *sql.DB) error {
	stmt, err := db.PrepareContext(ctx, sqlEnableWAL)
	if err != nil {
		return err
	}
	defer stmt.Close()

	var mode string
	if err := stmt.QueryRowContext(ctx).Scan(&mode); err != nil {
		return err
	}
	if mode != "wal" {
		return fmt.Errorf("SQLite returned journal mode %q", mode)
	}
	return nil
}

// isBusyError reports whether err carries a SQLite SQLITE_BUSY
// condition (any primary or extended code that shares the
// SQLITE_BUSY primary). mattn's Error.Code is the primary code,
// so a direct comparison covers SQLITE_BUSY_RECOVERY and
// SQLITE_BUSY_SNAPSHOT too. The retry layer in RunInTransaction
// treats all of these as transient.
func isBusyError(err error) bool {
	var sqliteErr sqlite3.Error
	if !errors.As(err, &sqliteErr) {
		return false
	}
	return sqliteErr.Code == sqlite3.ErrBusy
}
