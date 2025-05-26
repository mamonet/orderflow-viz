// src/boundary.rs
// v1: raw alloc/free for the shared-memory path. Classic leak + from_raw_parts.

use std::cell::RefCell;
use wasm_bindgen::prelude::*;

thread_local! {
    // (ptr, len) of the current shared buffer, 0 when none.
    static CUR: RefCell<(usize, usize)> = const { RefCell::new((0, 0)) };
}

// Allocate `len` bytes in wasm linear memory and hand back a stable pointer.
// Ownership stays on the Rust side; JS only borrows a view over it.
#[wasm_bindgen]
pub fn alloc(len: usize) -> *mut u8 {
    let mut v = vec![0u8; len];
    let ptr = v.as_mut_ptr();
    std::mem::forget(v);
    CUR.with(|c| *c.borrow_mut() = (ptr as usize, len));
    ptr
}

// Reclaim a buffer previously returned by alloc.
#[wasm_bindgen]
pub fn free(ptr: *mut u8, len: usize) {
    unsafe {
        drop(Vec::from_raw_parts(ptr, len, len));
    }
    CUR.with(|c| *c.borrow_mut() = (0, 0));
}
