// src/lib.rs
// wasm-bindgen entry: exported API over both data paths (copy + shared memory).

pub mod bench;
pub mod boundary;
pub mod copy;
pub mod image;
pub mod inplace;
pub mod ops;
pub mod params;
pub mod scratch;
pub mod validate;

use params::Params;
use wasm_bindgen::prelude::*;

// copy-in/copy-out path. wasm-bindgen copies `bytes` into linear memory on the
// way in and copies the returned Vec<u8> out. Two copies, no shared-view hazards:
// the caller never holds a pointer into wasm memory, so memory.grow can't bite here.
#[wasm_bindgen]
pub fn process_copy(bytes: &[u8], width: u32, height: u32, op: u32, params: &[f32]) -> Vec<u8> {
    validate::check(bytes.len(), width, height).expect("bad dims / marshalling");
    let mut img = copy::copy_in(bytes, width, height);
    let p = Params::decode(op, params);
    ops::dispatch(op, &p).apply(&mut img);
    copy::copy_out(img)
}

// Shared-memory (zero-copy) path. JS calls alloc(), builds a Uint8Array over wasm
// memory at buffer_ptr()/buffer_len(), writes pixels in, then calls this. The op
// mutates the module-owned buffer in place; JS reads the result from the same view.
//
// HAZARD: any allocation (including a prior alloc that triggered memory.grow)
// detaches the JS ArrayBuffer. JS must re-fetch buffer_ptr()/buffer_len() and
// rebuild its view before touching pixels. See boundary.rs.
#[wasm_bindgen]
pub fn process_inplace(width: u32, height: u32, op: u32, params: &[f32]) {
    let p = Params::decode(op, params);
    inplace::run(width, height, &p);
}

// Boundary API re-exported so the generated bindings expose them by name.
pub use boundary::{alloc, buffer_len, buffer_ptr, free, mem_generation};
