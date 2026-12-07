package sqlite

import (
	"context"
	"database/sql"
	"encoding/json"

	"github.com/bpfman/bpfman"
	"github.com/bpfman/bpfman/kernel"
	"github.com/bpfman/bpfman/platform"
)

func (s *sqliteStore) ListAttachmentCandidates(ctx context.Context, selectProgram func(bpfman.ProgramRecord) bool) ([]bpfman.ProgramRecord, []platform.AttachmentCandidate, error) {
	if _, ok := s.conn.(*sql.Tx); !ok {
		var programs []bpfman.ProgramRecord
		var links []platform.AttachmentCandidate
		err := s.ReadSnapshot(ctx, func(reader platform.ObservationReader) error {
			var err error
			programs, links, err = reader.ListAttachmentCandidates(ctx, selectProgram)
			return err
		})
		return programs, links, err
	}

	rows, err := s.stmtListPrograms.QueryContext(ctx)
	if err != nil {
		return nil, nil, err
	}
	defer rows.Close()
	var programs []bpfman.ProgramRecord
	var ids []kernel.ProgramID
	for rows.Next() {
		id, record, err := s.scanProgramFromRows(rows)
		if err != nil {
			return nil, nil, err
		}
		record.ProgramID = id
		if selectProgram(record) {
			programs = append(programs, record)
			ids = append(ids, id)
		}
	}
	if err := rows.Err(); err != nil {
		return nil, nil, err
	}
	if len(ids) == 0 {
		return programs, nil, nil
	}

	selected, err := json.Marshal(ids)
	if err != nil {
		return nil, nil, err
	}
	linkRows, err := s.stmtListAttachmentLinks.QueryContext(ctx, string(selected))
	if err != nil {
		return nil, nil, err
	}
	defer linkRows.Close()
	var links []platform.AttachmentCandidate
	for linkRows.Next() {
		var link platform.AttachmentCandidate
		if err := linkRows.Scan(&link.ID, &link.ProgramID, &link.KernelLinkID); err != nil {
			return nil, nil, err
		}
		links = append(links, link)
	}
	if err := linkRows.Err(); err != nil {
		return nil, nil, err
	}
	return programs, links, nil
}
