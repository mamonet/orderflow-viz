// src/ops/brightness.rs
// Brightness (additive) + contrast (scale about mid-gray). Alpha untouched.

use crate::image::ImageBuf;
use crate::ops::Op;

pub struct BrightnessContrast {
    pub brightness: f32, // -255..255
    pub contrast: f32,   // 1.0 = identity
}

impl Op for BrightnessContrast {
    fn apply(&self, img: &mut ImageBuf) {
        let (b, c) = (self.brightness, self.contrast);
        for px in img.data.chunks_exact_mut(4) {
            for ch in px.iter_mut().take(3) {
                let v = (*ch as f32 - 128.0) * c + 128.0 + b;
                *ch = v.round().clamp(0.0, 255.0) as u8;
            }
        }
    }
}
