// src/lib.rs
// wasm-bindgen entry, v1: module wiring + process_copy stub.

mod boundary;
mod copy;
mod image;
mod inplace;
mod ops;
mod params;
mod scratch;
mod validate;

use wasm_bindgen::prelude::*;

// copy path stub: echo input until ops are wired.
#[wasm_bindgen]
pub fn process_copy(bytes: &[u8], width: u32, height: u32, op: u32, params: &[f32]) -> Vec<u8> {
    let _ = (width, height, op, params);
    bytes.to_vec()
}
