package sqlite

import (
	"context"
	"database/sql"
	"sync"
)

// snapshotStatements caches statements for one transaction. Commit and
// rollback close the statements prepared through the transaction.
type snapshotStatements struct {
	tx       *sql.Tx
	mu       sync.Mutex
	prepared map[string]*sql.Stmt
}

// statement holds a reusable store statement or SQL to prepare on first use
// in a read snapshot.
type statement struct {
	prepared *sql.Stmt
	snapshot *snapshotStatements
	query    string
}

func (s *sqliteStore) prepareStatement(ctx context.Context, query string) (statement, error) {
	if s.snapshotStatements != nil {
		return statement{snapshot: s.snapshotStatements, query: query}, nil
	}
	prepared, err := s.conn.PrepareContext(ctx, query)
	if err != nil {
		return statement{}, err
	}
	return statement{prepared: prepared}, nil
}

func (s statement) bind(ctx context.Context, tx *sql.Tx) statement {
	return statement{prepared: tx.StmtContext(ctx, s.prepared)}
}

func (s statement) prepare(ctx context.Context) (*sql.Stmt, error) {
	if s.prepared != nil {
		return s.prepared, nil
	}
	s.snapshot.mu.Lock()
	defer s.snapshot.mu.Unlock()
	if prepared := s.snapshot.prepared[s.query]; prepared != nil {
		return prepared, nil
	}
	prepared, err := s.snapshot.tx.PrepareContext(ctx, s.query)
	if err != nil {
		return nil, err
	}
	s.snapshot.prepared[s.query] = prepared
	return prepared, nil
}

func (s statement) QueryContext(ctx context.Context, args ...any) (*sql.Rows, error) {
	prepared, err := s.prepare(ctx)
	if err != nil {
		return nil, err
	}
	return prepared.QueryContext(ctx, args...)
}

type rowScanner interface {
	Scan(...any) error
}

type failedRow struct{ err error }

func (r failedRow) Scan(...any) error { return r.err }

func (s statement) QueryRowContext(ctx context.Context, args ...any) rowScanner {
	prepared, err := s.prepare(ctx)
	if err != nil {
		return failedRow{err}
	}
	return prepared.QueryRowContext(ctx, args...)
}

func (s statement) ExecContext(ctx context.Context, args ...any) (sql.Result, error) {
	prepared, err := s.prepare(ctx)
	if err != nil {
		return nil, err
	}
	return prepared.ExecContext(ctx, args...)
}

func (s statement) Close() error {
	if s.prepared != nil {
		return s.prepared.Close()
	}
	return nil
}
