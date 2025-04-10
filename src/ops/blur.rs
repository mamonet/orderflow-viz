// src/ops/blur.rs
// Box or Gaussian blur via the shared convolution kernel apply.

use crate::image::ImageBuf;
use crate::ops::convolution::convolve;
use crate::ops::Op;

pub struct Blur {
    pub size: usize, // odd kernel size
    pub sigma: f32,  // <= 0 => box blur
}

impl Blur {
    fn kernel(&self) -> Vec<f32> {
        let n = self.size;
        if self.sigma <= 0.0 {
            let w = 1.0 / (n * n) as f32;
            return vec![w; n * n];
        }
        let r = (n / 2) as i32;
        let s2 = 2.0 * self.sigma * self.sigma;
        let mut k = vec![0f32; n * n];
        let mut sum = 0.0;
        for y in 0..n as i32 {
            for x in 0..n as i32 {
                let (dx, dy) = ((x - r) as f32, (y - r) as f32);
                let v = (-(dx * dx + dy * dy) / s2).exp();
                k[(y * n as i32 + x) as usize] = v;
                sum += v;
            }
        }
        for v in &mut k {
            *v /= sum; // normalize so brightness is preserved
        }
        k
    }
}

impl Op for Blur {
    fn apply(&self, img: &mut ImageBuf) {
        let n = self.size.max(1) | 1; // force odd
        let blur = Blur { size: n, sigma: self.sigma };
        convolve(img, &blur.kernel(), n);
    }
}
