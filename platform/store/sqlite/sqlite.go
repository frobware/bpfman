package sqlite

import (
	"context"
	"database/sql"
	"errors"
	"fmt"
	"log/slog"
	"os"
	"path/filepath"
	"strings"
	"time"

	"github.com/bpfman/bpfman/lock"
	"github.com/bpfman/bpfman/platform"
)

// Tuning knob env vars. Both apply to every process that opens
// the store (the bpfman daemon AND every bpfman CLI invocation
// against the same DB), which keeps behaviour symmetric across
// the daemon/CLI split without each having its own config path.
// Set on the daemon's container env in Kubernetes; inherited by
// CLI invocations from inside the same container.
const (
	// envBusyTimeout overrides the SQLite busy_timeout pragma,
	// i.e. the wait budget for BeginTx(IMMEDIATE). Parsed as a
	// Go time.Duration ("5s", "30s", "500ms"). Default is
	// defaultBusyTimeout.
	envBusyTimeout = "BPFMAN_SQLITE_BUSY_TIMEOUT"
	// envTxRetryBackoffs overrides the Go-level retry schedule
	// applied on top of busy_timeout. Comma-separated durations,
	// e.g. "50ms,200ms,800ms". An empty value (the env var is
	// set but has no value) disables retry entirely. Unset uses
	// defaultTxRetryBackoffs.
	envTxRetryBackoffs = "BPFMAN_SQLITE_TX_RETRY_BACKOFFS"

	defaultBusyTimeout = 5 * time.Second
)

// defaultTxRetryBackoffs is the bounded exponential-backoff
// schedule applied on top of SQLite's own busy_timeout. Three
// extra attempts after the initial try, ~1.05s of sleep across
// the three pauses; combined with busy_timeout the worst-case
// per-tx latency is roughly busy_timeout * 4 + 1.05s.
var defaultTxRetryBackoffs = []time.Duration{
	50 * time.Millisecond,
	200 * time.Millisecond,
	800 * time.Millisecond,
}

// resolveTuning consults the env vars and returns the effective
// busy_timeout / retry backoffs for one store. Invalid values
// are logged at WARN and the default is used instead -- starting
// with degraded settings beats refusing to open the store.
func resolveTuning(logger *slog.Logger) (time.Duration, []time.Duration) {
	busy := defaultBusyTimeout
	if s, ok := os.LookupEnv(envBusyTimeout); ok {
		if d, err := time.ParseDuration(s); err == nil && d > 0 {
			busy = d
		} else {
			logger.Warn("invalid env, using default", "env", envBusyTimeout, "value", s, "default", defaultBusyTimeout)
		}
	}

	backoffs := defaultTxRetryBackoffs
	if s, ok := os.LookupEnv(envTxRetryBackoffs); ok {
		parsed, err := parseDurationList(s)
		if err != nil {
			logger.Warn("invalid env, using default", "env", envTxRetryBackoffs, "value", s, "error", err, "default", defaultTxRetryBackoffs)
		} else {
			backoffs = parsed
		}
	}
	return busy, backoffs
}

// parseDurationList parses a comma-separated list of Go
// durations. An empty (but set) string returns an empty
// (non-nil) slice, which the retry loop treats as "disabled".
// Whitespace around each entry is tolerated so the env value
// reads cleanly in YAML, where "50ms, 200ms" is more natural
// than the no-space form.
func parseDurationList(s string) ([]time.Duration, error) {
	s = strings.TrimSpace(s)
	if s == "" {
		return []time.Duration{}, nil
	}
	parts := strings.Split(s, ",")
	out := make([]time.Duration, len(parts))
	for i, p := range parts {
		d, err := time.ParseDuration(strings.TrimSpace(p))
		if err != nil {
			return nil, fmt.Errorf("entry %d %q: %w", i, p, err)
		}
		if d < 0 {
			return nil, fmt.Errorf("entry %d %q: negative duration", i, p)
		}
		out[i] = d
	}
	return out, nil
}

// msec formats a duration as milliseconds with 3 decimal places.
func msec(d time.Duration) string {
	return fmt.Sprintf("%.3f", float64(d.Microseconds())/1000)
}

// dbConn abstracts *sql.DB and *sql.Tx for query execution.
type dbConn interface {
	PrepareContext(context.Context, string) (*sql.Stmt, error)
}

// sqliteStore implements platform.Store using SQLite.
type sqliteStore struct {
	snapshotStatements *snapshotStatements
	db                 *sql.DB // original connection, used for BeginTx
	conn               dbConn  // active connection (db or tx)
	reader             *sql.DB // deferred transactions, shared with db for read-only and in-memory stores
	logger             *slog.Logger

	// txRetryBackoffs is the Go-level retry schedule for
	// SQLITE_BUSY surfaced past SQLite's own busy_timeout. Pinned
	// to the store at New time (resolved from
	// BPFMAN_SQLITE_TX_RETRY_BACKOFFS or the package default) so
	// every transaction shares one consistent schedule and a
	// per-process override does not race a package-level var.
	txRetryBackoffs []time.Duration

	// Prepared statements for program operations
	stmtGetProgram       statement
	stmtSaveProgram      statement
	stmtDeleteProgram    statement
	stmtListPrograms     statement
	stmtProgramExists    statement
	stmtInsertMapSet     statement
	stmtCountMapSets     statement
	stmtCountMapSetUsers statement
	stmtListMapSetUsers  statement
	stmtMapSetExists     statement
	stmtDeleteMapSet     statement

	// Prepared statements for link registry operations
	stmtDeleteLink          statement
	stmtGetLinkRegistry     statement
	stmtListLinks           statement
	stmtListLinksByProgram  statement
	stmtListAttachmentLinks statement
	stmtInsertLinkRegistry  statement
	stmtSetLinkPinPath      statement
	stmtFinaliseLink        statement

	// Prepared statements for TCX link queries
	stmtListTCXLinksByInterface statement

	// Prepared statements for link detail queries
	stmtGetTracepointDetails statement
	stmtGetKprobeDetails     statement
	stmtGetUprobeDetails     statement
	stmtGetFentryDetails     statement
	stmtGetFexitDetails      statement
	stmtGetLsmDetails        statement
	stmtGetXDPDetails        statement
	stmtGetTCDetails         statement
	stmtGetTCXDetails        statement

	// Prepared statements for link detail inserts
	stmtSaveTracepointDetails statement
	stmtSaveKprobeDetails     statement
	stmtSaveUprobeDetails     statement
	stmtSaveFentryDetails     statement
	stmtSaveFexitDetails      statement
	stmtSaveLsmDetails        statement
	stmtSaveXDPDetails        statement
	stmtSaveTCDetails         statement
	stmtSaveTCXDetails        statement

	// Prepared statements for batch link detail queries (used by ListLinks)
	stmtListAllTracepointDetails statement
	stmtListAllKprobeDetails     statement
	stmtListAllUprobeDetails     statement
	stmtListAllFentryDetails     statement
	stmtListAllFexitDetails      statement
	stmtListAllLsmDetails        statement
	stmtListAllXDPDetails        statement
	stmtListAllTCDetails         statement
	stmtListAllTCXDetails        statement

	// Prepared statements for shared map pin operations
	stmtSaveSharedMapPin         statement
	stmtDeleteSharedMapPins      statement
	stmtListSharedMapsByProgram  statement
	stmtCountSharedMapRefs       statement
	stmtListReferencedSharedMaps statement

	// Prepared statements for dispatcher operations
	stmtGetDispatcher           statement
	stmtGetXDPMembers           statement
	stmtGetTCMembers            statement
	stmtListDispatcherSummaries statement
	stmtDeleteXDPExtLinks       statement
	stmtDeleteTCExtLinks        statement
	stmtUpsertDispatcher        statement
	stmtInsertExtLink           statement
	stmtInsertExtLinkWithID     statement
	stmtInsertXDPDetail         statement
	stmtInsertTCDetail          statement
	stmtDeleteDispatcher        statement
}

// New creates a new SQLite store at the given path. The writer lock
// scope proves the caller has serialised open/migrate/init against
// other runtime processes before entering SQLite. The schema is brought
// up to date by applying any pending migrations; an out-of-date
// database is migrated forward in place, never deleted.
func New(ctx context.Context, dbPath string, logger *slog.Logger, writeLock lock.WriterScope) (platform.Store, error) {
	store, err := newStore(ctx, dbPath, logger, writeLock, true)
	if err != nil {
		return nil, err
	}
	return store, nil
}

func newStore(ctx context.Context, dbPath string, logger *slog.Logger, writeLock lock.WriterScope, writable bool) (*sqliteStore, error) {
	if writeLock == nil {
		return nil, fmt.Errorf("writer lock required")
	}
	if logger == nil {
		logger = slog.Default()
	}
	logger = logger.With("component", "store", "db", dbPath)

	dir := filepath.Dir(dbPath)
	if err := os.MkdirAll(dir, 0755); err != nil {
		return nil, fmt.Errorf("failed to create database directory: %w", err)
	}

	// _txlock=immediate makes BeginTx acquire the writer lock at
	// transaction start. Without it (the database/sql default of
	// BEGIN DEFERRED) two transactions that both read then write
	// can deadlock at the read-to-write upgrade; sqlite breaks the
	// deadlock by returning SQLITE_BUSY_SNAPSHOT immediately,
	// bypassing busy_timeout. With IMMEDIATE the wait happens at
	// BeginTx where busy_timeout applies cleanly.
	//
	// busy_timeout gives sqlite's internal busy handler a wait
	// budget per BeginTx before it surfaces SQLITE_BUSY to the
	// caller. RunInTransaction wraps each call in a Go-level
	// retry loop (see txRetryBackoffs on the store) that catches
	// any SQLITE_BUSY the inner budget could not absorb. Both
	// knobs are tunable through BPFMAN_SQLITE_BUSY_TIMEOUT and
	// BPFMAN_SQLITE_TX_RETRY_BACKOFFS; the worst-case latency
	// for a single transaction is bounded by busy_timeout *
	// (len(txRetryBackoffs)+1) plus the sum of the outer pauses.
	//
	// The two layers stack rather than compete: the inner
	// budget handles short bursts where the writer lock is
	// released within a few seconds; the outer retry handles
	// the long-tail outlier where a single slow flock holder
	// in the bpfman daemon pins the writer for longer.
	busyTimeout, txRetryBackoffs := resolveTuning(logger)
	return retryOpen(ctx, logger, txRetryBackoffs, func() (*sqliteStore, error) {
		return newFileStoreAttempt(ctx, dbPath, logger, busyTimeout, txRetryBackoffs, writable)
	})
}

// OpenExistingStore opens an existing SQLite store for read-oriented callers
// that must not initialise, migrate, or recreate the database. The schema
// version must already match the current code.
func OpenExistingStore(ctx context.Context, dbPath string, logger *slog.Logger) (platform.ReadStore, error) {
	if logger == nil {
		logger = slog.Default()
	}
	logger = logger.With("component", "store", "db", dbPath)

	busyTimeout, txRetryBackoffs := resolveTuning(logger)
	db, err := openDatabaseFile(dbPath, readExisting, busyTimeout)
	if err != nil {
		return nil, err
	}

	s := &sqliteStore{db: db, conn: db, reader: db, logger: logger, txRetryBackoffs: txRetryBackoffs}
	if err := s.readSnapshot(ctx, nil); err != nil {
		db.Close()
		return nil, err
	}

	logger.Info("opened existing database", "path", dbPath, "busy_timeout", busyTimeout, "tx_retry_backoffs", txRetryBackoffs)
	return &readOnlyStore{store: s}, nil
}

func newFileStoreAttempt(
	ctx context.Context,
	dbPath string,
	logger *slog.Logger,
	busyTimeout time.Duration,
	txRetryBackoffs []time.Duration,
	writable bool,
) (*sqliteStore, error) {
	_, err := os.Lstat(dbPath)
	fresh := errors.Is(err, os.ErrNotExist)
	if fresh {
		if err := initializeDatabaseFile(ctx, dbPath, busyTimeout, logger, func(ctx context.Context, db *sql.DB) error {
			return (&sqliteStore{db: db, logger: logger}).migrate(ctx)
		}); err != nil {
			return nil, err
		}
	} else if err != nil {
		return nil, fmt.Errorf("inspect database file: %w", err)
	}

	if fresh && !writable {
		return openCurrentStore(ctx, dbPath, logger, busyTimeout, txRetryBackoffs, false)
	}

	db, err := openDatabaseFile(dbPath, writeExisting, busyTimeout)
	if err != nil {
		return nil, err
	}
	if !fresh {
		// Use the writer pool for recovery, admission and migration.
		probe := &sqliteStore{reader: db, logger: logger}
		if err := probe.readSnapshot(ctx, nil); err != nil && !errors.Is(err, ErrSchemaUpgradeRequired) {
			return nil, fmt.Errorf("admit existing database schema: %w", errors.Join(err, db.Close()))
		}
		if err := enableWAL(ctx, db); err != nil {
			return nil, fmt.Errorf("enable WAL: %w", errors.Join(err, db.Close()))
		}
	}

	s := &sqliteStore{db: db, conn: db, logger: logger, txRetryBackoffs: txRetryBackoffs}
	if !fresh {
		if err := s.migrate(ctx); err != nil {
			return nil, fmt.Errorf("open existing database schema: %w", errors.Join(err, s.Close()))
		}
	}

	if !writable {
		reader, err := openCurrentStore(ctx, dbPath, logger, busyTimeout, txRetryBackoffs, false)
		if closeErr := s.Close(); closeErr != nil {
			if err == nil {
				err = reader.Close()
			}
			return nil, errors.Join(err, closeErr)
		}
		return reader, err
	}

	reader, err := openDatabaseFile(dbPath, readExisting, busyTimeout)
	if err != nil {
		return nil, errors.Join(err, s.Close())
	}
	s.reader = reader

	if err := s.prepareStatements(ctx); err != nil {
		s.Close()
		return nil, fmt.Errorf("failed to prepare statements for %s: %w", dbPath, err)
	}

	logger.Info("opened database", "path", dbPath, "busy_timeout", busyTimeout, "tx_retry_backoffs", txRetryBackoffs)
	return s, nil
}

// NewInMemory creates an in-memory SQLite store for testing.
func NewInMemory(ctx context.Context, logger *slog.Logger) (platform.Store, error) {
	if logger == nil {
		logger = slog.Default()
	}
	logger = logger.With("component", "store", "db", ":memory:")

	db, err := sql.Open(driverName, ":memory:?_foreign_keys=1")
	if err != nil {
		return nil, fmt.Errorf("failed to open in-memory database: %w", err)
	}

	// In-memory stores don't observe writer contention from
	// other processes (no shared file) but still honour the
	// env-driven retry budget so tests can exercise the retry
	// code path under the same configuration shape.
	_, txRetryBackoffs := resolveTuning(logger)
	s := &sqliteStore{db: db, conn: db, reader: db, logger: logger, txRetryBackoffs: txRetryBackoffs}
	if err := s.migrate(ctx); err != nil {
		db.Close()
		return nil, fmt.Errorf("failed to migrate database: %w", err)
	}
	if err := s.prepareStatements(ctx); err != nil {
		db.Close()
		return nil, fmt.Errorf("failed to prepare statements: %w", err)
	}

	logger.Info("opened in-memory database")
	return s, nil
}

// Close closes all prepared statements and the database connection.
func (s *sqliteStore) Close() error {
	s.closeStatements()
	if s.reader != nil && s.reader != s.db {
		return errors.Join(s.reader.Close(), s.db.Close())
	}
	return s.db.Close()
}

// closeStatements closes all prepared statements. Each close error
// is silently ignored because the database is about to be closed.
func (s *sqliteStore) closeStatements() {
	stmts := []statement{
		s.stmtGetProgram,
		s.stmtSaveProgram,
		s.stmtDeleteProgram,
		s.stmtListPrograms,
		s.stmtProgramExists,
		s.stmtInsertMapSet,
		s.stmtCountMapSets,
		s.stmtCountMapSetUsers,
		s.stmtListMapSetUsers,
		s.stmtMapSetExists,
		s.stmtDeleteMapSet,
		s.stmtDeleteLink,
		s.stmtGetLinkRegistry,
		s.stmtListLinks,
		s.stmtListLinksByProgram,
		s.stmtListAttachmentLinks,
		s.stmtInsertLinkRegistry,
		s.stmtSetLinkPinPath,
		s.stmtFinaliseLink,
		s.stmtListTCXLinksByInterface,
		s.stmtGetTracepointDetails,
		s.stmtGetKprobeDetails,
		s.stmtGetUprobeDetails,
		s.stmtGetFentryDetails,
		s.stmtGetFexitDetails,
		s.stmtGetLsmDetails,
		s.stmtGetXDPDetails,
		s.stmtGetTCDetails,
		s.stmtGetTCXDetails,
		s.stmtSaveTracepointDetails,
		s.stmtSaveKprobeDetails,
		s.stmtSaveUprobeDetails,
		s.stmtSaveFentryDetails,
		s.stmtSaveFexitDetails,
		s.stmtSaveLsmDetails,
		s.stmtSaveXDPDetails,
		s.stmtSaveTCDetails,
		s.stmtSaveTCXDetails,
		s.stmtListAllTracepointDetails,
		s.stmtListAllKprobeDetails,
		s.stmtListAllUprobeDetails,
		s.stmtListAllFentryDetails,
		s.stmtListAllFexitDetails,
		s.stmtListAllLsmDetails,
		s.stmtListAllXDPDetails,
		s.stmtListAllTCDetails,
		s.stmtListAllTCXDetails,
		s.stmtSaveSharedMapPin,
		s.stmtDeleteSharedMapPins,
		s.stmtListSharedMapsByProgram,
		s.stmtCountSharedMapRefs,
		s.stmtListReferencedSharedMaps,
		s.stmtGetDispatcher,
		s.stmtGetXDPMembers,
		s.stmtGetTCMembers,
		s.stmtListDispatcherSummaries,
		s.stmtDeleteXDPExtLinks,
		s.stmtDeleteTCExtLinks,
		s.stmtUpsertDispatcher,
		s.stmtInsertExtLink,
		s.stmtInsertExtLinkWithID,
		s.stmtInsertXDPDetail,
		s.stmtInsertTCDetail,
		s.stmtDeleteDispatcher,
	}
	for _, stmt := range stmts {
		stmt.Close()
	}
}

// prepareStatements prepares all SQL statements for reuse.
func (s *sqliteStore) prepareStatements(ctx context.Context) error {
	if err := s.prepareProgramStatements(ctx); err != nil {
		return err
	}
	if err := s.prepareLinkRegistryStatements(ctx); err != nil {
		return err
	}
	if err := s.prepareLinkDetailStatements(ctx); err != nil {
		return err
	}
	if err := s.prepareSharedMapPinStatements(ctx); err != nil {
		return err
	}
	return s.prepareDispatcherStatements(ctx)
}

// RunInTransaction executes the callback within a database transaction.
// If the callback returns nil, the transaction commits.
// If the callback returns an error, the transaction rolls back.
//
// # Prepared Statement Handling
//
// The Store holds "master" prepared statements that are compiled once when the
// database is opened and remain valid for the lifetime of the connection. These
// masters live on s.stmtXXX fields, prepared against *sql.DB.
//
// For transactional use, tx.StmtContext creates lightweight transaction-bound
// handles that reference the already-compiled master statements. No SQL parsing
// occurs here - we're just binding existing compiled queries to this transaction.
//
// After commit or rollback, the tx-bound handles become invalid, but that's fine:
// txStore goes out of scope and subsequent RunInTransaction calls create fresh
// handles from the still-valid masters. The masters are never invalidated by
// transaction lifecycle events.
func (s *sqliteStore) RunInTransaction(ctx context.Context, name string, fn func(platform.Store) error) error {
	return s.runInTx(ctx, name, func(tx *sqliteStore) error { return fn(tx) })
}

// runInTx is the package-internal transaction runner behind
// RunInTransaction. Store methods that own their atomicity
// (CreateLink, CreatePendingLink) call it directly: the concrete
// callback type gives them transaction-bound access to unexported
// helpers without downcasting the platform.Store value the public
// interface hands to callbacks, which decorating wrappers are free
// to replace.
func (s *sqliteStore) runInTx(ctx context.Context, name string, fn func(*sqliteStore) error) error {
	// Timing instrumentation mirrors lock.RunWithTiming's shape.
	// wait_ms is how long BeginTx blocked waiting for sqlite's
	// writer lock; with _txlock=immediate the IMMEDIATE acquire
	// happens up-front so this is the queue depth indicator.
	// held_ms is how long the transaction was open from BeginTx
	// to Commit/Rollback, including the caller's fn body.
	// The tx field carries the caller-supplied classifier so log
	// queries can group by transaction kind. Tagged
	// component=store; enable with BPFMAN_LOG=info,store=debug.
	//
	// SQLITE_BUSY handling: the call is retried with bounded
	// exponential backoff up to len(txRetryBackoffs) extra
	// attempts. The caller's fn is re-run from scratch on each
	// attempt, so fn must be idempotent against transactions
	// that succeeded part-way and rolled back -- every
	// RunInTransaction site in this tree is (snapshot-based
	// dispatcher rebuilds, idempotent inserts, deletes).
	//
	// Flatten nesting: when s is already a transaction-bound clone
	// (self-wrapping store methods re-enter here), run fn directly
	// inside the caller's transaction rather than beginning a
	// second one on the shared *sql.DB.
	if _, ok := s.conn.(*sql.Tx); ok {
		return fn(s)
	}

	logger := s.logger.With("component", "store", "tx", name)
	for attempt := 0; ; attempt++ {
		err := s.runTransactionAttempt(ctx, logger, attempt, fn)
		if err == nil {
			if attempt > 0 {
				// We entered the outer retry loop and
				// eventually succeeded. Surface the
				// recovery (and how deep we had to go)
				// at INFO so the operator can correlate
				// it to the WARN "tx busy, retrying"
				// records and gauge how often retries
				// actually save the caller from a
				// surfaced SQLITE_BUSY.
				logger.InfoContext(ctx, "tx recovered after retry", "attempts", attempt+1)
			}
			return nil
		}
		if !isBusyError(err) || attempt >= len(s.txRetryBackoffs) {
			return err
		}

		wait := s.txRetryBackoffs[attempt]
		logger.WarnContext(ctx, "tx busy, retrying", "attempt", attempt+1, "max_attempts", len(s.txRetryBackoffs)+1, "backoff_ms", wait.Milliseconds(), "error", err)
		select {
		case <-ctx.Done():
			return ctx.Err()
		case <-time.After(wait):
		}
	}
}

func (s *sqliteStore) runTransactionAttempt(ctx context.Context, logger *slog.Logger, attempt int, fn func(*sqliteStore) error) error {
	start := time.Now()
	tx, err := s.db.BeginTx(ctx, nil)
	if err != nil {
		logger.DebugContext(ctx, "tx begin failed", "attempt", attempt, "wait_ms", time.Since(start).Milliseconds(), "error", err)
		return fmt.Errorf("failed to begin transaction: %w", err)
	}

	acquired := time.Now()
	logger.DebugContext(ctx, "tx acquired", "attempt", attempt, "wait_ms", acquired.Sub(start).Milliseconds())
	defer func() {
		logger.DebugContext(ctx, "tx closed", "attempt", attempt, "held_ms", time.Since(acquired).Milliseconds())
	}()
	defer tx.Rollback()

	txStore := s.bindTransaction(ctx, tx)

	if err := fn(txStore); err != nil {
		return err
	}

	return tx.Commit()
}

func (s *sqliteStore) bindTransaction(ctx context.Context, tx *sql.Tx) *sqliteStore {
	return &sqliteStore{
		db:     s.db,
		conn:   tx,
		logger: s.logger,
		// Program statements
		stmtGetProgram:       s.stmtGetProgram.bind(ctx, tx),
		stmtSaveProgram:      s.stmtSaveProgram.bind(ctx, tx),
		stmtDeleteProgram:    s.stmtDeleteProgram.bind(ctx, tx),
		stmtListPrograms:     s.stmtListPrograms.bind(ctx, tx),
		stmtProgramExists:    s.stmtProgramExists.bind(ctx, tx),
		stmtInsertMapSet:     s.stmtInsertMapSet.bind(ctx, tx),
		stmtCountMapSets:     s.stmtCountMapSets.bind(ctx, tx),
		stmtCountMapSetUsers: s.stmtCountMapSetUsers.bind(ctx, tx),
		stmtListMapSetUsers:  s.stmtListMapSetUsers.bind(ctx, tx),
		stmtMapSetExists:     s.stmtMapSetExists.bind(ctx, tx),
		stmtDeleteMapSet:     s.stmtDeleteMapSet.bind(ctx, tx),
		// Link registry statements
		stmtDeleteLink:              s.stmtDeleteLink.bind(ctx, tx),
		stmtGetLinkRegistry:         s.stmtGetLinkRegistry.bind(ctx, tx),
		stmtListLinks:               s.stmtListLinks.bind(ctx, tx),
		stmtListLinksByProgram:      s.stmtListLinksByProgram.bind(ctx, tx),
		stmtListAttachmentLinks:     s.stmtListAttachmentLinks.bind(ctx, tx),
		stmtInsertLinkRegistry:      s.stmtInsertLinkRegistry.bind(ctx, tx),
		stmtSetLinkPinPath:          s.stmtSetLinkPinPath.bind(ctx, tx),
		stmtFinaliseLink:            s.stmtFinaliseLink.bind(ctx, tx),
		stmtListTCXLinksByInterface: s.stmtListTCXLinksByInterface.bind(ctx, tx),
		// Link detail get statements
		stmtGetTracepointDetails: s.stmtGetTracepointDetails.bind(ctx, tx),
		stmtGetKprobeDetails:     s.stmtGetKprobeDetails.bind(ctx, tx),
		stmtGetUprobeDetails:     s.stmtGetUprobeDetails.bind(ctx, tx),
		stmtGetFentryDetails:     s.stmtGetFentryDetails.bind(ctx, tx),
		stmtGetFexitDetails:      s.stmtGetFexitDetails.bind(ctx, tx),
		stmtGetLsmDetails:        s.stmtGetLsmDetails.bind(ctx, tx),
		stmtGetXDPDetails:        s.stmtGetXDPDetails.bind(ctx, tx),
		stmtGetTCDetails:         s.stmtGetTCDetails.bind(ctx, tx),
		stmtGetTCXDetails:        s.stmtGetTCXDetails.bind(ctx, tx),
		// Link detail save statements
		stmtSaveTracepointDetails: s.stmtSaveTracepointDetails.bind(ctx, tx),
		stmtSaveKprobeDetails:     s.stmtSaveKprobeDetails.bind(ctx, tx),
		stmtSaveUprobeDetails:     s.stmtSaveUprobeDetails.bind(ctx, tx),
		stmtSaveFentryDetails:     s.stmtSaveFentryDetails.bind(ctx, tx),
		stmtSaveFexitDetails:      s.stmtSaveFexitDetails.bind(ctx, tx),
		stmtSaveLsmDetails:        s.stmtSaveLsmDetails.bind(ctx, tx),
		stmtSaveXDPDetails:        s.stmtSaveXDPDetails.bind(ctx, tx),
		stmtSaveTCDetails:         s.stmtSaveTCDetails.bind(ctx, tx),
		stmtSaveTCXDetails:        s.stmtSaveTCXDetails.bind(ctx, tx),
		// Batch link detail list statements
		stmtListAllTracepointDetails: s.stmtListAllTracepointDetails.bind(ctx, tx),
		stmtListAllKprobeDetails:     s.stmtListAllKprobeDetails.bind(ctx, tx),
		stmtListAllUprobeDetails:     s.stmtListAllUprobeDetails.bind(ctx, tx),
		stmtListAllFentryDetails:     s.stmtListAllFentryDetails.bind(ctx, tx),
		stmtListAllFexitDetails:      s.stmtListAllFexitDetails.bind(ctx, tx),
		stmtListAllLsmDetails:        s.stmtListAllLsmDetails.bind(ctx, tx),
		stmtListAllXDPDetails:        s.stmtListAllXDPDetails.bind(ctx, tx),
		stmtListAllTCDetails:         s.stmtListAllTCDetails.bind(ctx, tx),
		stmtListAllTCXDetails:        s.stmtListAllTCXDetails.bind(ctx, tx),
		// Shared map pin statements
		stmtSaveSharedMapPin:         s.stmtSaveSharedMapPin.bind(ctx, tx),
		stmtDeleteSharedMapPins:      s.stmtDeleteSharedMapPins.bind(ctx, tx),
		stmtListSharedMapsByProgram:  s.stmtListSharedMapsByProgram.bind(ctx, tx),
		stmtCountSharedMapRefs:       s.stmtCountSharedMapRefs.bind(ctx, tx),
		stmtListReferencedSharedMaps: s.stmtListReferencedSharedMaps.bind(ctx, tx),
		// Dispatcher statements
		stmtGetDispatcher:           s.stmtGetDispatcher.bind(ctx, tx),
		stmtGetXDPMembers:           s.stmtGetXDPMembers.bind(ctx, tx),
		stmtGetTCMembers:            s.stmtGetTCMembers.bind(ctx, tx),
		stmtListDispatcherSummaries: s.stmtListDispatcherSummaries.bind(ctx, tx),
		stmtDeleteXDPExtLinks:       s.stmtDeleteXDPExtLinks.bind(ctx, tx),
		stmtDeleteTCExtLinks:        s.stmtDeleteTCExtLinks.bind(ctx, tx),
		stmtUpsertDispatcher:        s.stmtUpsertDispatcher.bind(ctx, tx),
		stmtInsertExtLink:           s.stmtInsertExtLink.bind(ctx, tx),
		stmtInsertExtLinkWithID:     s.stmtInsertExtLinkWithID.bind(ctx, tx),
		stmtInsertXDPDetail:         s.stmtInsertXDPDetail.bind(ctx, tx),
		stmtInsertTCDetail:          s.stmtInsertTCDetail.bind(ctx, tx),
		stmtDeleteDispatcher:        s.stmtDeleteDispatcher.bind(ctx, tx),
	}

}
