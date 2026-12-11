package inspect

import (
	"context"

	"github.com/cilium/ebpf/link"

	"github.com/bpfman/bpfman/fs"
	"github.com/bpfman/bpfman/kernel"
)

// linkPinIndex maps a kernel link ID to the bpf fs pin path
// backing it. Populated by walking the bpfman bpf fs subtree
// in scanLinkPins and used to set FSPinPath on every LinkRow
// the snapshot returns.
//
// The walk covers the whole subtree because link pins live in
// several places: {fs}/links/{link_id} for standalone links,
// {fs}/{type}/dispatcher_*/link_N for extension links, and
// {fs}/tcx-{direction}/ for TCX links.
type linkPinIndex map[kernel.LinkID]string

// scanLinkPins attempts to open each pin file as a BPF link. Non-link
// pins and stale entries are skipped.
//
// One pin per link ID is recorded. bpfman pins each link in at
// most one location, so duplicate keys do not happen in
// practice; if they ever do, the first walk hit wins, which
// is deterministic enough for diff purposes.
func scanLinkPins(ctx context.Context, scanner *fs.Scanner) (linkPinIndex, error) {
	idx := make(linkPinIndex)
	err := scanner.WalkPinFiles(ctx, func(path, openPath string) error {
		lnk, lerr := link.LoadPinnedLink(openPath, nil)
		if lerr != nil {
			return nil
		}

		info, ierr := lnk.Info()
		lnk.Close()
		if ierr != nil {
			return nil
		}

		id := kernel.LinkID(info.ID)
		if _, seen := idx[id]; !seen {
			idx[id] = path
		}

		return nil
	})
	return idx, err
}
