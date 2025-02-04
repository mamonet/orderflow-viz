// src/copy.rs
// copy path: &[u8] in (wasm-bindgen copied), Vec<u8> out (copied). Two copies, safe.

use crate::image::ImageBuf;

// Copy in row by row indexed on width*4. Earlier code sized rows off height and
// broke on non-square images (w != h shifted every row). Stride is width*4, full
// stop; height only counts rows.
pub fn copy_in(bytes: &[u8], width: u32, height: u32) -> ImageBuf {
    let stride = width as usize * 4;
    let rows = height as usize;
    let mut data = vec![0u8; stride * rows];
    for y in 0..rows {
        let s = y * stride;
        data[s..s + stride].copy_from_slice(&bytes[s..s + stride]);
    }
    ImageBuf::from_vec(data, width, height)
}

pub fn copy_out(img: ImageBuf) -> Vec<u8> {
    img.data
}
