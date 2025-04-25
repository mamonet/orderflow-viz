// src/ops/sharpen.rs
// Unsharp-style 3x3 sharpen. amount scales the high-pass center.

use crate::image::ImageBuf;
use crate::ops::convolution::convolve;
use crate::ops::Op;

pub struct Sharpen {
    pub amount: f32, // 0 = identity, 1 = standard
}

impl Op for Sharpen {
    fn apply(&self, img: &mut ImageBuf) {
        let a = self.amount;
        // Center 1 + 4a, orthogonal neighbors -a. Sum stays 1 (brightness held).
        #[rustfmt::skip]
        let kernel = [
            0.0, -a,        0.0,
            -a,  1.0 + 4.0 * a, -a,
            0.0, -a,        0.0,
        ];
        convolve(img, &kernel, 3);
    }
}
