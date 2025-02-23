// src/ops/grayscale.rs
// Luminance grayscale (Rec. 601 weights). Alpha untouched.

use crate::image::ImageBuf;
use crate::ops::Op;

pub struct Grayscale;

impl Op for Grayscale {
    fn apply(&self, img: &mut ImageBuf) {
        for px in img.data.chunks_exact_mut(4) {
            let y = 0.299 * px[0] as f32 + 0.587 * px[1] as f32 + 0.114 * px[2] as f32;
            let g = y.round().clamp(0.0, 255.0) as u8;
            px[0] = g;
            px[1] = g;
            px[2] = g;
        }
    }
}
