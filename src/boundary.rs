// src/boundary.rs
// v2: add ptr()/len() accessors so JS can build a Uint8Array view over the buffer.

use std::cell::RefCell;
use wasm_bindgen::prelude::*;

thread_local! {
    static CUR: RefCell<(usize, usize)> = const { RefCell::new((0, 0)) };
}

#[wasm_bindgen]
pub fn alloc(len: usize) -> *mut u8 {
    let mut v = vec![0u8; len];
    let ptr = v.as_mut_ptr();
    std::mem::forget(v);
    CUR.with(|c| *c.borrow_mut() = (ptr as usize, len));
    ptr
}

#[wasm_bindgen]
pub fn free(ptr: *mut u8, len: usize) {
    unsafe {
        drop(Vec::from_raw_parts(ptr, len, len));
    }
    CUR.with(|c| *c.borrow_mut() = (0, 0));
}

// JS reads these, then does `new Uint8Array(wasm.memory.buffer, buffer_ptr(), buffer_len())`.
#[wasm_bindgen]
pub fn buffer_ptr() -> *const u8 {
    CUR.with(|c| c.borrow().0 as *const u8)
}

#[wasm_bindgen]
pub fn buffer_len() -> usize {
    CUR.with(|c| c.borrow().1)
}

// Internal mutable view for the in-place op path.
pub(crate) fn as_mut_slice() -> &'static mut [u8] {
    let (ptr, len) = CUR.with(|c| *c.borrow());
    unsafe { std::slice::from_raw_parts_mut(ptr as *mut u8, len) }
}
