package sqlite

import (
	"context"
	"fmt"

	"github.com/pressly/goose/v3"
)

const (
	sqlReadSchemaVersion      = "SELECT MAX(version_id) FROM " + goose.DefaultTablename
	sqlReadMigrationHistory   = "SELECT version_id FROM " + goose.DefaultTablename
	sqlReadLegacySchemaMarker = `
		SELECT user_version, EXISTS (SELECT 1 FROM sqlite_schema WHERE name = ?)
		FROM pragma_user_version`
	sqlCheckLegacyBaseline = `
		WITH programs AS (` + sqlListPrograms + `)
		SELECT programs.*, links.id, links.kernel_prog_id, links.kernel_link_id
		FROM programs CROSS JOIN links LIMIT 0`
	sqlReadJournalMode          = "PRAGMA journal_mode"
	sqlEnableWAL                = "PRAGMA journal_mode = WAL"
	sqlCheckpointStagedDatabase = "PRAGMA wal_checkpoint(TRUNCATE)"

	sqlSaveSharedMapPin         = `INSERT OR IGNORE INTO shared_map_pins (map_name, program_id) VALUES (?, ?)`
	sqlDeleteSharedMapPins      = `DELETE FROM shared_map_pins WHERE program_id = ?`
	sqlListSharedMapsByProgram  = `SELECT map_name FROM shared_map_pins WHERE program_id = ?`
	sqlCountSharedMapRefs       = `SELECT COUNT(*) FROM shared_map_pins WHERE map_name = ?`
	sqlListReferencedSharedMaps = `SELECT DISTINCT map_name FROM shared_map_pins`
)

const sqlListPrograms = `
		SELECT m.program_id, m.program_name, m.program_type, m.object_path, m.source_path, m.pin_path, m.attach_func,
		       m.global_data, m.map_set_id, ms.pin_path, m.image_source, m.owner, m.description,
		       m.license, m.gpl_compatible, m.created_at, m.updated_at, m.metadata_json
		FROM managed_programs m
		JOIN map_sets ms ON ms.id = m.map_set_id`

// prepareProgramStatements prepares all program-related SQL statements.
func (s *sqliteStore) prepareProgramStatements(ctx context.Context) error {
	var err error

	const sqlGetProgram = `
		SELECT m.program_name, m.program_type, m.object_path, m.source_path, m.pin_path, m.attach_func,
		       m.global_data, m.map_set_id, ms.pin_path, m.image_source, m.owner, m.description,
		       m.license, m.gpl_compatible, m.created_at, m.updated_at, m.metadata_json
		FROM managed_programs m
		JOIN map_sets ms ON ms.id = m.map_set_id
		WHERE m.program_id = ?`
	if s.stmtGetProgram, err = s.prepareStatement(ctx, sqlGetProgram); err != nil {
		return fmt.Errorf("prepare GetProgram: %w", err)
	}

	// Save uses upsert semantics: insert a new row, or overwrite an
	// existing row that has the same program_id. This is necessary
	// because the kernel can reuse program IDs aggressively after
	// unload, so a program_id collision does not necessarily indicate
	// a bug -- it may simply mean the ID was recycled. The store
	// treats Save as "last write wins" and the DB as a cache of
	// currently managed kernel objects.
	//
	// On conflict, created_at is deliberately preserved from the
	// original row so it records when the program_id first appeared
	// in the store. updated_at is set to the caller-supplied
	// timestamp so that created_at != updated_at serves as a clear
	// signal that a program_id was reused and the row was overwritten.
	const sqlSaveProgram = `
		INSERT INTO managed_programs
		(program_id, program_name, program_type, object_path, source_path, pin_path, attach_func,
		 global_data, map_set_id, image_source, owner, description, license, gpl_compatible, metadata_json, created_at, updated_at)
		VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
		ON CONFLICT(program_id) DO UPDATE SET
		  program_name = excluded.program_name,
		  program_type = excluded.program_type,
		  object_path = excluded.object_path,
		  source_path = excluded.source_path,
		  pin_path = excluded.pin_path,
		  attach_func = excluded.attach_func,
		  global_data = excluded.global_data,
		  map_set_id = excluded.map_set_id,
		  image_source = excluded.image_source,
		  owner = excluded.owner,
		  description = excluded.description,
		  license = excluded.license,
		  gpl_compatible = excluded.gpl_compatible,
		  metadata_json = excluded.metadata_json,
		  updated_at = excluded.updated_at`
	if s.stmtSaveProgram, err = s.prepareStatement(ctx, sqlSaveProgram); err != nil {
		return fmt.Errorf("prepare SaveProgram: %w", err)
	}

	const sqlDeleteProgram = "DELETE FROM managed_programs WHERE program_id = ?"
	if s.stmtDeleteProgram, err = s.prepareStatement(ctx, sqlDeleteProgram); err != nil {
		return fmt.Errorf("prepare DeleteProgram: %w", err)
	}

	if s.stmtListPrograms, err = s.prepareStatement(ctx, sqlListPrograms); err != nil {
		return fmt.Errorf("prepare ListPrograms: %w", err)
	}

	const sqlProgramExists = "SELECT EXISTS(SELECT 1 FROM managed_programs WHERE program_id = ?)"
	if s.stmtProgramExists, err = s.prepareStatement(ctx, sqlProgramExists); err != nil {
		return fmt.Errorf("prepare ProgramExists: %w", err)
	}

	const sqlInsertMapSet = "INSERT INTO map_sets (id, pin_path, created_at) VALUES (?, ?, ?)"
	if s.stmtInsertMapSet, err = s.prepareStatement(ctx, sqlInsertMapSet); err != nil {
		return fmt.Errorf("prepare InsertMapSet: %w", err)
	}

	const sqlCountMapSets = "SELECT COUNT(*) FROM map_sets"
	if s.stmtCountMapSets, err = s.prepareStatement(ctx, sqlCountMapSets); err != nil {
		return fmt.Errorf("prepare CountMapSets: %w", err)
	}

	const sqlCountMapSetUsers = "SELECT COUNT(*) FROM managed_programs WHERE map_set_id = ?"
	if s.stmtCountMapSetUsers, err = s.prepareStatement(ctx, sqlCountMapSetUsers); err != nil {
		return fmt.Errorf("prepare CountMapSetUsers: %w", err)
	}

	const sqlListMapSetUsers = "SELECT program_id FROM managed_programs WHERE map_set_id = ? ORDER BY program_id"
	if s.stmtListMapSetUsers, err = s.prepareStatement(ctx, sqlListMapSetUsers); err != nil {
		return fmt.Errorf("prepare ListMapSetUsers: %w", err)
	}

	const sqlMapSetExists = "SELECT EXISTS(SELECT 1 FROM map_sets WHERE id = ?)"
	if s.stmtMapSetExists, err = s.prepareStatement(ctx, sqlMapSetExists); err != nil {
		return fmt.Errorf("prepare MapSetExists: %w", err)
	}

	const sqlDeleteMapSet = "DELETE FROM map_sets WHERE id = ?"
	if s.stmtDeleteMapSet, err = s.prepareStatement(ctx, sqlDeleteMapSet); err != nil {
		return fmt.Errorf("prepare DeleteMapSet: %w", err)
	}

	return nil
}

// prepareLinkRegistryStatements prepares all link registry SQL statements.
func (s *sqliteStore) prepareLinkRegistryStatements(ctx context.Context) error {
	var err error

	const sqlDeleteLink = "DELETE FROM links WHERE id = ?"
	if s.stmtDeleteLink, err = s.prepareStatement(ctx, sqlDeleteLink); err != nil {
		return fmt.Errorf("prepare DeleteLink: %w", err)
	}

	const sqlGetLinkRegistry = `
		SELECT id, kind, kernel_prog_id, kernel_link_id, pin_path, metadata_json, created_at
		FROM links WHERE id = ?`
	if s.stmtGetLinkRegistry, err = s.prepareStatement(ctx, sqlGetLinkRegistry); err != nil {
		return fmt.Errorf("prepare GetLinkRegistry: %w", err)
	}

	const sqlListLinks = `
		SELECT id, kind, kernel_prog_id, kernel_link_id, pin_path, metadata_json, created_at
		FROM links`
	if s.stmtListLinks, err = s.prepareStatement(ctx, sqlListLinks); err != nil {
		return fmt.Errorf("prepare ListLinks: %w", err)
	}

	const sqlListLinksByProgram = `
		SELECT id, kind, kernel_prog_id, kernel_link_id, pin_path, metadata_json, created_at
		FROM links WHERE kernel_prog_id = ?`
	if s.stmtListLinksByProgram, err = s.prepareStatement(ctx, sqlListLinksByProgram); err != nil {
		return fmt.Errorf("prepare ListLinksByProgram: %w", err)
	}

	const sqlListAttachmentLinks = `
		SELECT id, kernel_prog_id, COALESCE(kernel_link_id, 0)
		FROM links
		WHERE kernel_prog_id IN (SELECT value FROM json_each(?))
		ORDER BY id`
	if s.stmtListAttachmentLinks, err = s.prepareStatement(ctx, sqlListAttachmentLinks); err != nil {
		return fmt.Errorf("prepare ListAttachmentLinks: %w", err)
	}

	const sqlInsertLinkRegistry = `
		INSERT INTO links (kind, kernel_prog_id, kernel_link_id, pin_path, metadata_json, created_at)
		VALUES (?, ?, ?, ?, ?, ?)
		RETURNING id, kind, kernel_prog_id, kernel_link_id, pin_path, metadata_json, created_at`
	if s.stmtInsertLinkRegistry, err = s.prepareStatement(ctx, sqlInsertLinkRegistry); err != nil {
		return fmt.Errorf("prepare InsertLinkRegistry: %w", err)
	}

	const sqlSetLinkPinPath = `
		UPDATE links SET pin_path = ?
		WHERE id = ?
		RETURNING id, kind, kernel_prog_id, kernel_link_id, pin_path, metadata_json, created_at`
	if s.stmtSetLinkPinPath, err = s.prepareStatement(ctx, sqlSetLinkPinPath); err != nil {
		return fmt.Errorf("prepare SetLinkPinPath: %w", err)
	}

	const sqlFinaliseLink = `
		UPDATE links SET kernel_link_id = ?
		WHERE id = ?
		RETURNING id, kind, kernel_prog_id, kernel_link_id, pin_path, metadata_json, created_at`
	if s.stmtFinaliseLink, err = s.prepareStatement(ctx, sqlFinaliseLink); err != nil {
		return fmt.Errorf("prepare FinaliseLink: %w", err)
	}

	const sqlListTCXLinksByInterface = `
		SELECT l.id, l.kernel_link_id, l.kernel_prog_id, td.priority
		FROM links l
		JOIN link_tcx_details td ON l.id = td.id
		WHERE td.nsid = ? AND td.ifindex = ? AND td.direction = ?
		ORDER BY td.priority ASC, td.id ASC`
	if s.stmtListTCXLinksByInterface, err = s.prepareStatement(ctx, sqlListTCXLinksByInterface); err != nil {
		return fmt.Errorf("prepare ListTCXLinksByInterface: %w", err)
	}

	return nil
}

// prepareLinkDetailStatements prepares all link detail SQL statements.
func (s *sqliteStore) prepareLinkDetailStatements(ctx context.Context) error {
	var err error

	// Get statements
	const sqlGetTracepointDetails = "SELECT tp_group, tp_name FROM link_tracepoint_details WHERE id = ?"
	if s.stmtGetTracepointDetails, err = s.prepareStatement(ctx, sqlGetTracepointDetails); err != nil {
		return fmt.Errorf("prepare GetTracepointDetails: %w", err)
	}

	const sqlGetKprobeDetails = "SELECT fn_name, offset, retprobe FROM link_kprobe_details WHERE id = ?"
	if s.stmtGetKprobeDetails, err = s.prepareStatement(ctx, sqlGetKprobeDetails); err != nil {
		return fmt.Errorf("prepare GetKprobeDetails: %w", err)
	}

	const sqlGetUprobeDetails = "SELECT target, fn_name, offset, pid, container_pid, retprobe FROM link_uprobe_details WHERE id = ?"
	if s.stmtGetUprobeDetails, err = s.prepareStatement(ctx, sqlGetUprobeDetails); err != nil {
		return fmt.Errorf("prepare GetUprobeDetails: %w", err)
	}

	const sqlGetFentryDetails = "SELECT fn_name FROM link_fentry_details WHERE id = ?"
	if s.stmtGetFentryDetails, err = s.prepareStatement(ctx, sqlGetFentryDetails); err != nil {
		return fmt.Errorf("prepare GetFentryDetails: %w", err)
	}

	const sqlGetFexitDetails = "SELECT fn_name FROM link_fexit_details WHERE id = ?"
	if s.stmtGetFexitDetails, err = s.prepareStatement(ctx, sqlGetFexitDetails); err != nil {
		return fmt.Errorf("prepare GetFexitDetails: %w", err)
	}

	const sqlGetLsmDetails = "SELECT hook_name FROM link_lsm_details WHERE id = ?"
	if s.stmtGetLsmDetails, err = s.prepareStatement(ctx, sqlGetLsmDetails); err != nil {
		return fmt.Errorf("prepare GetLsmDetails: %w", err)
	}

	const sqlGetXDPDetails = `
		SELECT d.interface, d.ifindex, d.priority, d.position, d.proceed_on, d.netns, d.nsid, d.dispatcher_program_id, disp.revision
		FROM link_xdp_details d
		JOIN dispatchers disp ON d.dispatcher_program_id = disp.program_id
		WHERE d.id = ?`
	if s.stmtGetXDPDetails, err = s.prepareStatement(ctx, sqlGetXDPDetails); err != nil {
		return fmt.Errorf("prepare GetXDPDetails: %w", err)
	}

	const sqlGetTCDetails = `
		SELECT d.interface, d.ifindex, d.direction, d.priority, d.position, d.proceed_on, d.netns, d.nsid, d.dispatcher_program_id, disp.revision
		FROM link_tc_details d
		JOIN dispatchers disp ON d.dispatcher_program_id = disp.program_id
		WHERE d.id = ?`
	if s.stmtGetTCDetails, err = s.prepareStatement(ctx, sqlGetTCDetails); err != nil {
		return fmt.Errorf("prepare GetTCDetails: %w", err)
	}

	const sqlGetTCXDetails = `
		SELECT interface, ifindex, direction, priority, netns, nsid,
			(SELECT COUNT(*) FROM link_tcx_details t2
			 WHERE t2.nsid = link_tcx_details.nsid
			 AND t2.ifindex = link_tcx_details.ifindex
			 AND t2.direction = link_tcx_details.direction
			 AND (t2.priority < link_tcx_details.priority
			      OR (t2.priority = link_tcx_details.priority AND t2.id < link_tcx_details.id))
			) AS position
		FROM link_tcx_details WHERE id = ?`
	if s.stmtGetTCXDetails, err = s.prepareStatement(ctx, sqlGetTCXDetails); err != nil {
		return fmt.Errorf("prepare GetTCXDetails: %w", err)
	}

	// Save statements
	const sqlSaveTracepointDetails = `
		INSERT INTO link_tracepoint_details (id, tp_group, tp_name)
		VALUES (?, ?, ?)`
	if s.stmtSaveTracepointDetails, err = s.prepareStatement(ctx, sqlSaveTracepointDetails); err != nil {
		return fmt.Errorf("prepare SaveTracepointDetails: %w", err)
	}

	const sqlSaveKprobeDetails = `
		INSERT INTO link_kprobe_details (id, fn_name, offset, retprobe)
		VALUES (?, ?, ?, ?)`
	if s.stmtSaveKprobeDetails, err = s.prepareStatement(ctx, sqlSaveKprobeDetails); err != nil {
		return fmt.Errorf("prepare SaveKprobeDetails: %w", err)
	}

	const sqlSaveUprobeDetails = `
		INSERT INTO link_uprobe_details (id, target, fn_name, offset, pid, container_pid, retprobe)
		VALUES (?, ?, ?, ?, ?, ?, ?)`
	if s.stmtSaveUprobeDetails, err = s.prepareStatement(ctx, sqlSaveUprobeDetails); err != nil {
		return fmt.Errorf("prepare SaveUprobeDetails: %w", err)
	}

	const sqlSaveFentryDetails = `
		INSERT INTO link_fentry_details (id, fn_name)
		VALUES (?, ?)`
	if s.stmtSaveFentryDetails, err = s.prepareStatement(ctx, sqlSaveFentryDetails); err != nil {
		return fmt.Errorf("prepare SaveFentryDetails: %w", err)
	}

	const sqlSaveFexitDetails = `
		INSERT INTO link_fexit_details (id, fn_name)
		VALUES (?, ?)`
	if s.stmtSaveFexitDetails, err = s.prepareStatement(ctx, sqlSaveFexitDetails); err != nil {
		return fmt.Errorf("prepare SaveFexitDetails: %w", err)
	}

	const sqlSaveLsmDetails = `
		INSERT INTO link_lsm_details (id, hook_name)
		VALUES (?, ?)`
	if s.stmtSaveLsmDetails, err = s.prepareStatement(ctx, sqlSaveLsmDetails); err != nil {
		return fmt.Errorf("prepare SaveLsmDetails: %w", err)
	}

	const sqlSaveXDPDetails = `
		INSERT INTO link_xdp_details (id, interface, ifindex, priority, position, proceed_on, netns, nsid, dispatcher_program_id)
		VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)`
	if s.stmtSaveXDPDetails, err = s.prepareStatement(ctx, sqlSaveXDPDetails); err != nil {
		return fmt.Errorf("prepare SaveXDPDetails: %w", err)
	}

	const sqlSaveTCDetails = `
		INSERT INTO link_tc_details (id, interface, ifindex, direction, priority, position, proceed_on, netns, nsid, dispatcher_program_id)
		VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)`
	if s.stmtSaveTCDetails, err = s.prepareStatement(ctx, sqlSaveTCDetails); err != nil {
		return fmt.Errorf("prepare SaveTCDetails: %w", err)
	}

	const sqlSaveTCXDetails = `
		INSERT INTO link_tcx_details (id, interface, ifindex, direction, priority, netns, nsid)
		VALUES (?, ?, ?, ?, ?, ?, ?)`
	if s.stmtSaveTCXDetails, err = s.prepareStatement(ctx, sqlSaveTCXDetails); err != nil {
		return fmt.Errorf("prepare SaveTCXDetails: %w", err)
	}

	// Batch list statements for populating link details in ListLinks
	const sqlListAllTracepointDetails = "SELECT id, tp_group, tp_name FROM link_tracepoint_details"
	if s.stmtListAllTracepointDetails, err = s.prepareStatement(ctx, sqlListAllTracepointDetails); err != nil {
		return fmt.Errorf("prepare ListAllTracepointDetails: %w", err)
	}

	const sqlListAllKprobeDetails = "SELECT id, fn_name, offset, retprobe FROM link_kprobe_details"
	if s.stmtListAllKprobeDetails, err = s.prepareStatement(ctx, sqlListAllKprobeDetails); err != nil {
		return fmt.Errorf("prepare ListAllKprobeDetails: %w", err)
	}

	const sqlListAllUprobeDetails = "SELECT id, target, fn_name, offset, pid, container_pid, retprobe FROM link_uprobe_details"
	if s.stmtListAllUprobeDetails, err = s.prepareStatement(ctx, sqlListAllUprobeDetails); err != nil {
		return fmt.Errorf("prepare ListAllUprobeDetails: %w", err)
	}

	const sqlListAllFentryDetails = "SELECT id, fn_name FROM link_fentry_details"
	if s.stmtListAllFentryDetails, err = s.prepareStatement(ctx, sqlListAllFentryDetails); err != nil {
		return fmt.Errorf("prepare ListAllFentryDetails: %w", err)
	}

	const sqlListAllFexitDetails = "SELECT id, fn_name FROM link_fexit_details"
	if s.stmtListAllFexitDetails, err = s.prepareStatement(ctx, sqlListAllFexitDetails); err != nil {
		return fmt.Errorf("prepare ListAllFexitDetails: %w", err)
	}

	const sqlListAllLsmDetails = "SELECT id, hook_name FROM link_lsm_details"
	if s.stmtListAllLsmDetails, err = s.prepareStatement(ctx, sqlListAllLsmDetails); err != nil {
		return fmt.Errorf("prepare ListAllLsmDetails: %w", err)
	}

	const sqlListAllXDPDetails = `
		SELECT d.id, d.interface, d.ifindex, d.priority, d.position, d.proceed_on, d.netns, d.nsid, d.dispatcher_program_id, disp.revision
		FROM link_xdp_details d
		JOIN dispatchers disp ON d.dispatcher_program_id = disp.program_id`
	if s.stmtListAllXDPDetails, err = s.prepareStatement(ctx, sqlListAllXDPDetails); err != nil {
		return fmt.Errorf("prepare ListAllXDPDetails: %w", err)
	}

	const sqlListAllTCDetails = `
		SELECT d.id, d.interface, d.ifindex, d.direction, d.priority, d.position, d.proceed_on, d.netns, d.nsid, d.dispatcher_program_id, disp.revision
		FROM link_tc_details d
		JOIN dispatchers disp ON d.dispatcher_program_id = disp.program_id`
	if s.stmtListAllTCDetails, err = s.prepareStatement(ctx, sqlListAllTCDetails); err != nil {
		return fmt.Errorf("prepare ListAllTCDetails: %w", err)
	}

	const sqlListAllTCXDetails = `
		SELECT id, interface, ifindex, direction, priority, netns, nsid,
			(SELECT COUNT(*) FROM link_tcx_details t2
			 WHERE t2.nsid = link_tcx_details.nsid
			 AND t2.ifindex = link_tcx_details.ifindex
			 AND t2.direction = link_tcx_details.direction
			 AND (t2.priority < link_tcx_details.priority
			      OR (t2.priority = link_tcx_details.priority AND t2.id < link_tcx_details.id))
			) AS position
		FROM link_tcx_details`
	if s.stmtListAllTCXDetails, err = s.prepareStatement(ctx, sqlListAllTCXDetails); err != nil {
		return fmt.Errorf("prepare ListAllTCXDetails: %w", err)
	}

	return nil
}
