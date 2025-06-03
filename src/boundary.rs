// src/boundary.rs
// Shared-memory boundary: alloc + ptr/len + view management.
//
// DETACHMENT HAZARD (the whole point of this file):
// A JS Uint8Array is a view onto wasm `memory.buffer`. When Rust allocates and the
// allocation grows linear memory, WebAssembly `memory.grow` swaps in a NEW backing
// ArrayBuffer and DETACHES the old one. Every Uint8Array built over the old buffer
// now has byteLength 0 and reads/writes silently do nothing (or throw).
//
// Contract for JS:
//   1. call alloc(len)  -> may grow memory, detaching any prior view
//   2. read buffer_ptr() / buffer_len() AFTER that alloc
//   3. build the Uint8Array THEN, and rebuild it after any later alloc
//   4. compare mem_generation() to the value cached with the view; if it changed,
//      the view is stale, re-fetch ptr/len and rebuild before touching pixels.

use std::cell::RefCell;
use wasm_bindgen::prelude::*;

thread_local! {
    static CUR: RefCell<(usize, usize)> = const { RefCell::new((0, 0)) };
    // Bumped on every alloc/free. Any memory.grow is covered because grow only
    // happens inside an allocation. JS guards its view against this counter.
    static GEN: RefCell<u32> = const { RefCell::new(0) };
}

fn bump_gen() {
    GEN.with(|g| *g.borrow_mut() = g.borrow().wrapping_add(1));
}

#[wasm_bindgen]
pub fn alloc(len: usize) -> *mut u8 {
    let mut v = vec![0u8; len];
    let ptr = v.as_mut_ptr();
    std::mem::forget(v);
    CUR.with(|c| *c.borrow_mut() = (ptr as usize, len));
    bump_gen(); // signal JS that any existing view may be detached now
    ptr
}

#[wasm_bindgen]
pub fn free(ptr: *mut u8, len: usize) {
    unsafe {
        drop(Vec::from_raw_parts(ptr, len, len));
    }
    CUR.with(|c| *c.borrow_mut() = (0, 0));
    bump_gen();
}

#[wasm_bindgen]
pub fn buffer_ptr() -> *const u8 {
    CUR.with(|c| c.borrow().0 as *const u8)
}

#[wasm_bindgen]
pub fn buffer_len() -> usize {
    CUR.with(|c| c.borrow().1)
}

// JS caches this alongside its view; a change means the view is stale.
#[wasm_bindgen]
pub fn mem_generation() -> u32 {
    GEN.with(|g| *g.borrow())
}

// Internal mutable view for the in-place op path. Valid only until the next alloc.
pub(crate) fn as_mut_slice() -> &'static mut [u8] {
    let (ptr, len) = CUR.with(|c| *c.borrow());
    unsafe { std::slice::from_raw_parts_mut(ptr as *mut u8, len) }
}
