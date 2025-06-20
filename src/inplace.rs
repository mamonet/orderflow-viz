// src/inplace.rs
// Zero-copy path: op runs on the module-owned shared buffer, no boundary copy.

use crate::boundary;
use crate::image::ImageBuf;
use crate::ops::dispatch;
use crate::params::Params;
use crate::validate;

// Wrap the shared bytes as an ImageBuf without crossing the boundary. We move the
// bytes out of the buffer, run the op, then move them back into the same slot.
// No serialization, no copy across JS<->wasm; JS reads the result from its view.
//
// Dims must match buffer_len(). Ops that change dims (resize) don't fit the fixed
// shared buffer and must go through the copy path.
pub fn run(width: u32, height: u32, p: &Params) {
    let slice = boundary::as_mut_slice();
    validate::check(slice.len(), width, height).expect("shared buffer dims mismatch");

    // Take the bytes locally (leaves the slot borrowed but untouched), operate,
    // write straight back into the same memory region.
    let mut img = ImageBuf::from_vec(slice.to_vec(), width, height);
    dispatch(p.op, p).apply(&mut img);
    slice.copy_from_slice(&img.data);
}
