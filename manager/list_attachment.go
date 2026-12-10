package manager

import (
	"cmp"
	"context"
	"errors"
	"fmt"
	"os"
	"slices"

	"golang.org/x/sys/unix"

	"github.com/bpfman/bpfman"
	"github.com/bpfman/bpfman/kernel"
	"github.com/bpfman/bpfman/platform"
)

func (m *Observations) listProgramEntriesByAttachment(ctx context.Context, selectProgram func(bpfman.ProgramRecord) bool, attached bool) (bpfman.ProgramListResult, error) {
	var programs []bpfman.ProgramRecord
	var links []platform.AttachmentCandidate
	err := m.store.ReadSnapshot(ctx, func(reader platform.ObservationReader) error {
		var err error
		programs, links, err = reader.ListAttachmentCandidates(ctx, selectProgram)
		return err
	})
	if err != nil {
		return bpfman.ProgramListResult{}, fmt.Errorf("read attachment candidates: %w", err)
	}

	type attachmentState struct {
		active  bool
		unknown error
		links   []bpfman.LinkID
	}
	states := make(map[kernel.ProgramID]attachmentState, len(programs))
	for _, link := range links {
		if err := ctx.Err(); err != nil {
			return bpfman.ProgramListResult{}, err
		}
		state := states[link.ProgramID]
		state.links = append(state.links, link.ID)
		if !state.active && link.KernelLinkID != 0 {
			observed, err := m.kernel.GetLinkByID(ctx, link.KernelLinkID)
			if errors.Is(err, unix.EAGAIN) {
				if err := ctx.Err(); err != nil {
					return bpfman.ProgramListResult{}, err
				}
				observed, err = m.kernel.GetLinkByID(ctx, link.KernelLinkID)
			}
			if err != nil && !errors.Is(err, os.ErrNotExist) {
				state.unknown = fmt.Errorf("observe kernel link %d: %w", link.KernelLinkID, err)
			}
			state.active = err == nil && observed.ProgramID == link.ProgramID
		}
		states[link.ProgramID] = state
	}

	entries := make([]bpfman.ProgramListEntry, 0, len(programs))
	for _, record := range programs {
		if err := ctx.Err(); err != nil {
			return bpfman.ProgramListResult{}, err
		}
		state := states[record.ProgramID]
		if !state.active && state.unknown != nil {
			m.logger.WarnContext(ctx, "attachment state unknown", "program_id", record.ProgramID, "error", state.unknown)
			continue
		}
		if state.active != attached {
			continue
		}
		prog := bpfman.Program{Record: record}
		observed, err := m.kernel.GetProgramByID(ctx, record.ProgramID)
		if err := ctx.Err(); err != nil {
			return bpfman.ProgramListResult{}, err
		}
		if err == nil {
			prog.Status.Kernel = &observed
		} else {
			m.logger.DebugContext(ctx, "kernel program details unavailable", "program_id", record.ProgramID, "error", err)
		}
		entry := managedProgramEntry(prog)
		if len(state.links) != 0 {
			entry.Links = state.links
		}
		entries = append(entries, entry)
	}
	slices.SortFunc(entries, func(a, b bpfman.ProgramListEntry) int {
		return cmp.Compare(a.ProgramID, b.ProgramID)
	})
	return bpfman.ProgramListResult{Programs: entries}, nil
}
