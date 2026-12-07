use crate::{ActiveStore, Bpfman};
use std::time::Duration;

impl<S: bpfman_store::OpenStore, K> Bpfman<S, K> {
    /// Bind operations to this active store and its already-adopted runtime.
    /// Construction performs no I/O. The timeout applies to writer-lock
    /// acquisition, including when an older schema requires a read to recheck.
    pub fn new(store: ActiveStore<S>, kernel: K, lock_timeout: Duration) -> Self {
        Self {
            store,
            kernel,
            lock_timeout,
        }
    }
}
