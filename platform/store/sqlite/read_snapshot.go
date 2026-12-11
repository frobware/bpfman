package sqlite

import (
	"context"
	"database/sql"
	"fmt"

	"github.com/bpfman/bpfman/platform"
)

type readOnlyStore struct {
	store *sqliteStore
}

func (s *readOnlyStore) Close() error { return s.store.Close() }

func (s *readOnlyStore) ReadSnapshot(ctx context.Context, read func(platform.ObservationReader) error) error {
	return s.store.ReadSnapshot(ctx, read)
}

// ReadSnapshot checks the schema and reads rows from one SQLite snapshot.
func (s *sqliteStore) ReadSnapshot(ctx context.Context, read func(platform.ObservationReader) error) error {
	if _, ok := s.conn.(*sql.Tx); ok {
		return read(s)
	}
	return s.readSnapshot(ctx, read)
}

func (s *sqliteStore) readSnapshot(ctx context.Context, read func(platform.ObservationReader) error) error {
	return s.withReadSnapshot(ctx, func(reader *sqliteStore) error {
		if err := reader.checkSchemaVersion(ctx); err != nil || read == nil {
			return err
		}
		if err := reader.prepareStatements(ctx); err != nil {
			return err
		}
		return read(reader)
	})
}

func (s *sqliteStore) withReadSnapshot(ctx context.Context, read func(*sqliteStore) error) error {
	tx, err := s.reader.BeginTx(ctx, &sql.TxOptions{ReadOnly: true})
	if err != nil {
		return fmt.Errorf("begin read snapshot: %w", err)
	}
	defer tx.Rollback()

	reader := &sqliteStore{db: s.reader, conn: tx, logger: s.logger}
	reader.snapshotStatements = &snapshotStatements{tx: tx, prepared: make(map[string]*sql.Stmt)}
	if err := read(reader); err != nil {
		return err
	}
	return tx.Commit()
}
