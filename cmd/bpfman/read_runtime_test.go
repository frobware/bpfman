package main

import (
	"bytes"
	"context"
	"database/sql"
	"encoding/json"
	"os"
	"path/filepath"
	"testing"

	"github.com/stretchr/testify/require"

	"github.com/bpfman/bpfman/cmd/bpfman/cliformat"
	"github.com/bpfman/bpfman/cmd/internal/cli"
	"github.com/bpfman/bpfman/cmd/internal/runtime"
	"github.com/bpfman/bpfman/inspect"
	"github.com/bpfman/bpfman/internal/bpfman/runtimestate"
	"github.com/bpfman/bpfman/platform"
)

func TestReadCommandsInitializeRuntime(t *testing.T) {
	t.Parallel()
	ctx := context.Background()
	root := filepath.Join(t.TempDir(), "fresh")
	var out bytes.Buffer
	env := &runtime.CLI{RuntimeDir: root, CLI: cli.CLI{Out: &out}}
	jsonOutput := cliformat.OutputFlags{Output: "json"}

	for _, tc := range []struct {
		run  func(*runtime.CLI, context.Context) error
		want string
	}{
		{(&ListProgramsCmd{OutputFlags: jsonOutput}).Run, `{"programs":[]}`},
		{(&ListLinksCmd{OutputFlags: jsonOutput}).Run, `{"links":[]}`},
		{(&ListDispatchersCmd{OutputFlags: jsonOutput}).Run, `{"dispatchers":[]}`},
	} {
		out.Reset()
		require.NoError(t, tc.run(env, ctx))
		require.JSONEq(t, tc.want, out.String())
	}
	require.ErrorIs(t, (&GetProgramCmd{ProgramID: 7, OutputFlags: jsonOutput}).Run(env, ctx), platform.ErrRecordNotFound)
	require.ErrorIs(t, (&GetLinkCmd{LinkID: 7, OutputFlags: jsonOutput}).Run(env, ctx), inspect.ErrNotFound)
	layout, err := env.Layout()
	require.NoError(t, err)
	require.FileExists(t, layout.DBPath())
}

func TestProgramListReportsInvalidExistingDatabase(t *testing.T) {
	t.Parallel()
	ctx := context.Background()
	root := t.TempDir()
	var out bytes.Buffer
	env := &runtime.CLI{RuntimeDir: root, CLI: cli.CLI{Out: &out}}
	layout, err := env.Layout()
	require.NoError(t, err)
	require.NoError(t, os.MkdirAll(filepath.Dir(layout.DBPath()), 0755))
	invalid := []byte("invalid SQLite database")
	require.NoError(t, os.WriteFile(layout.DBPath(), invalid, 0600))

	cmd := ListProgramsCmd{OutputFlags: cliformat.OutputFlags{Output: "json"}}
	require.Error(t, cmd.Run(env, ctx))
	require.Empty(t, out.String())
	preserved, err := os.ReadFile(layout.DBPath())
	require.NoError(t, err)
	require.Equal(t, invalid, preserved)
	_, err = os.Stat(layout.LockPath())
	require.ErrorIs(t, err, os.ErrNotExist)
}

func TestLinkGetIgnoresPinOnRegularFilesystem(t *testing.T) {
	ctx := context.Background()
	var out bytes.Buffer
	env := &runtime.CLI{RuntimeDir: t.TempDir(), CLI: cli.CLI{Out: &out}}
	layout, err := env.Layout()
	require.NoError(t, err)
	store, err := runtimestate.OpenStore(ctx, layout, env.Logger(), env.LockTimeout)
	require.NoError(t, err)
	require.NoError(t, store.Close())

	pin := filepath.Join(layout.BPFFSMountPoint(), "links", "1")
	require.NoError(t, os.MkdirAll(filepath.Dir(pin), 0755))
	require.NoError(t, os.WriteFile(pin, []byte("not a BPF pin"), 0600))
	db, err := sql.Open("sqlite3", layout.DBPath())
	require.NoError(t, err)
	_, err = db.Exec(`
		INSERT INTO map_sets (id, pin_path, created_at) VALUES (7, '/maps/7', '2026-07-07T12:00:00Z');
		INSERT INTO managed_programs (program_id, program_name, program_type, object_path, pin_path, created_at, map_set_id)
		VALUES (7, 'trace', 'tracepoint', '/trace.o', '/prog_7', '2026-07-07T12:00:00Z', 7);
		INSERT INTO links (id, kind, kernel_prog_id, pin_path, created_at)
		VALUES (1, 'tracepoint', 7, ?, '2026-07-07T12:00:00Z');
		INSERT INTO link_tracepoint_details (id, tp_group, tp_name)
		VALUES (1, 'sched', 'sched_switch');
	`, pin)
	require.NoError(t, err)
	require.NoError(t, db.Close())

	cmd := GetLinkCmd{LinkID: 1, OutputFlags: cliformat.OutputFlags{Output: "json"}}
	require.NoError(t, cmd.Run(env, ctx))
	var result struct {
		Status struct {
			PinPresent bool `json:"pin_present"`
		} `json:"status"`
	}
	require.NoError(t, json.Unmarshal(out.Bytes(), &result))
	require.False(t, result.Status.PinPresent)
	require.FileExists(t, pin)
}
