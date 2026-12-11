package fs

import (
	"context"
	"os"
	"path/filepath"
	"testing"

	"github.com/stretchr/testify/require"
)

func TestScannerConfinement(t *testing.T) {
	layout, err := New(t.TempDir())
	require.NoError(t, err)
	bpffs := layout.BPFFS()
	mount := bpffs.MountPoint()
	require.NoError(t, os.Mkdir(mount, 0700))
	local := filepath.Join(mount, "local")
	require.NoError(t, os.WriteFile(local, []byte("local"), 0600))
	foreign := filepath.Join(t.TempDir(), "foreign")
	require.NoError(t, os.WriteFile(foreign, []byte("foreign"), 0600))
	require.NoError(t, os.Symlink(foreign, filepath.Join(mount, "symlink")))
	require.NoError(t, os.Symlink(filepath.Dir(foreign), bpffs.Maps()))

	// Test descendant resolution independently of the bpffs type check.
	root, err := os.Open(mount)
	require.NoError(t, err)
	scanner := &Scanner{b: bpffs, confined: true, root: root}
	t.Cleanup(func() { require.NoError(t, scanner.Close()) })

	require.True(t, scanner.PathExists(local))
	require.False(t, scanner.PathExists(foreign))
	require.False(t, scanner.PathExists(filepath.Join(mount, "symlink")))
	_, err = scanner.readDir(bpffs.Maps())
	require.ErrorIs(t, err, os.ErrNotExist)

	// Replace the pathname and verify that descendants still resolve on the
	// adopted descriptor. The name used for display is never opened again.
	require.NoError(t, os.Rename(mount, mount+".original"))
	require.NoError(t, os.Mkdir(mount, 0700))
	require.NoError(t, os.WriteFile(local, []byte("replacement"), 0600))
	var visited []string
	require.NoError(t, scanner.WalkPinFiles(context.Background(), func(path, openPath string) error {
		data, err := os.ReadFile(openPath)
		require.NoError(t, err)
		require.Equal(t, "local", string(data))
		visited = append(visited, path)
		return nil
	}))
	require.Equal(t, []string{local}, visited)
}

func TestMapPinNamesAreSingleComponents(t *testing.T) {
	for _, invalid := range []string{"", ".", "..", "nested/map", "/map", "map\\alias", "map\x00name"} {
		_, err := ParseMapPinName(invalid)
		require.Error(t, err, "%q", invalid)
	}
	name, err := ParseMapPinName("map_42")
	require.NoError(t, err)
	layout, err := New(t.TempDir())
	require.NoError(t, err)
	bpffs := layout.BPFFS()
	require.Equal(t, filepath.Join(bpffs.SharedMapPinDir(), "map_42"), bpffs.SharedMapPin(name).String())
	require.Equal(t, filepath.Join(bpffs.MapPinDir(7).String(), "map_42"), bpffs.MapPinPath(7, name).String())
}
