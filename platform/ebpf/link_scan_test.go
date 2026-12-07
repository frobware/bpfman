package ebpf

import (
	"fmt"
	"testing"

	"github.com/bpfman/bpfman/kernel"
	"github.com/stretchr/testify/require"
	"golang.org/x/sys/unix"
)

func TestScanLinksContinuesPastUnsettledAndRemovedLinks(t *testing.T) {
	next := func(after kernel.LinkID) (kernel.LinkID, error) {
		if after == 4 {
			return 0, unix.ENOENT
		}
		return after + 1, nil
	}
	lookup := func(id kernel.LinkID) (kernel.Link, error) {
		switch id {
		case 2:
			return kernel.Link{}, fmt.Errorf("open link: %w", unix.EAGAIN)
		case 3:
			return kernel.Link{}, fmt.Errorf("open link: %w", unix.ENOENT)
		default:
			return kernel.Link{ID: id}, nil
		}
	}

	var ids []kernel.LinkID
	for observed, err := range scanLinks(next, lookup) {
		require.NoError(t, err)
		ids = append(ids, observed.ID)
	}

	require.Equal(t, []kernel.LinkID{1, 4}, ids)
}
