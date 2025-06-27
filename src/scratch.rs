// src/scratch.rs
// Reused scratch buffer so convolution/resize skip a per-frame allocation.

use std::cell::RefCell;

thread_local! {
    static SCRATCH: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

// Hand out a `len`-byte scratch region, bounded and cleared.
// The clear is the fix: a smaller frame reuses a buffer sized for a larger prior
// frame, so stale bytes in [..len] would bleed through as ghosting. Zero the
// handed-out region and slice to exactly `len` so nothing past the current frame
// is reachable.
pub fn with_scratch<R>(len: usize, f: impl FnOnce(&mut [u8]) -> R) -> R {
    SCRATCH.with(|s| {
        let mut v = s.borrow_mut();
        if v.len() < len {
            v.resize(len, 0);
        }
        let region = &mut v[..len];
        region.fill(0); // no previous-frame pixels leak into this call
        f(region)
    })
}
