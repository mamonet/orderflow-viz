// src/scratch.rs
// v1: reused scratch buffer so convolution/resize skip a per-frame allocation.

use std::cell::RefCell;

thread_local! {
    static SCRATCH: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

// Hand out a `len`-byte scratch region. Grows on demand, never shrinks.
pub fn with_scratch<R>(len: usize, f: impl FnOnce(&mut [u8]) -> R) -> R {
    SCRATCH.with(|s| {
        let mut v = s.borrow_mut();
        if v.len() < len {
            v.resize(len, 0);
        }
        // v1: hands back the region as-is. Previous-frame bytes still sit here;
        // any op that reads before fully writing leaks them (ghosting).
        f(&mut v[..len])
    })
}
