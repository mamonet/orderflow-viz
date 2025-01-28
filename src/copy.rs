// src/copy.rs
// copy path: &[u8] in (wasm-bindgen copied), Vec<u8> out (copied). Two copies, safe.

use crate::image::ImageBuf;

pub fn copy_in(bytes: &[u8], width: u32, height: u32) -> ImageBuf {
    ImageBuf::from_vec(bytes.to_vec(), width, height)
}

pub fn copy_out(img: ImageBuf) -> Vec<u8> {
    img.data
}
