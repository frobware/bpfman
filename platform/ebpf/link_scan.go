package ebpf

import (
	"context"
	"errors"
	"fmt"
	"iter"
	"unsafe"

	"github.com/bpfman/bpfman/kernel"
	"golang.org/x/sys/unix"
)

// Links returns an iterator over kernel BPF links.
func (k *kernelAdapter) Links(ctx context.Context) iter.Seq2[kernel.Link, error] {
	return scanLinks(nextLinkID, func(id kernel.LinkID) (kernel.Link, error) {
		return k.GetLinkByID(ctx, id)
	})
}

func scanLinks(
	next func(kernel.LinkID) (kernel.LinkID, error),
	lookup func(kernel.LinkID) (kernel.Link, error),
) iter.Seq2[kernel.Link, error] {
	return func(yield func(kernel.Link, error) bool) {
		var id kernel.LinkID
		for {
			nextID, err := next(id)
			if errors.Is(err, unix.ENOENT) {
				return
			}
			if err != nil {
				yield(kernel.Link{}, fmt.Errorf("get next link ID after %d: %w", id, err))
				return
			}
			id = nextID

			observed, err := lookup(id)
			// A link can disappear after enumeration or still be settling.
			// In either case the cursor has advanced past that ID.
			if errors.Is(err, unix.ENOENT) || errors.Is(err, unix.EAGAIN) {
				continue
			}
			if !yield(observed, err) {
				return
			}
		}
	}
}

func nextLinkID(after kernel.LinkID) (kernel.LinkID, error) {
	// The BPF_LINK_GET_NEXT_ID member of union bpf_attr contains three u32s.
	// The kernel reads start_id and writes next_id synchronously.
	attr := struct {
		startID   uint32
		nextID    uint32
		openFlags uint32
	}{startID: uint32(after)}
	_, _, errno := unix.Syscall(unix.SYS_BPF, unix.BPF_LINK_GET_NEXT_ID,
		uintptr(unsafe.Pointer(&attr)), unsafe.Sizeof(attr))
	if errno != 0 {
		return 0, errno
	}
	return kernel.LinkID(attr.nextID), nil
}
