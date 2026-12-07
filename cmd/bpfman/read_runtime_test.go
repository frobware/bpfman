package main

import (
	"bytes"
	"context"
	"os"
	"path/filepath"
	"testing"

	"github.com/stretchr/testify/require"

	"github.com/bpfman/bpfman/cmd/bpfman/cliformat"
	"github.com/bpfman/bpfman/cmd/internal/cli"
	"github.com/bpfman/bpfman/cmd/internal/runtime"
	"github.com/bpfman/bpfman/inspect"
	"github.com/bpfman/bpfman/platform"
)

func TestReadCommandsDoNotInitializeRuntime(t *testing.T) {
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
	_, err := os.Stat(root)
	require.ErrorIs(t, err, os.ErrNotExist)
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
