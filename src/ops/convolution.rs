// src/ops/convolution.rs
// Generic square-kernel apply over RGB (alpha copied through).

use crate::image::ImageBuf;
use crate::scratch;

// kernel is ksize*ksize, row-major, pre-normalized by the caller.
pub fn convolve(img: &mut ImageBuf, kernel: &[f32], ksize: usize) {
    let (w, h) = (img.width as i32, img.height as i32);
    let r = (ksize / 2) as i32;
    let stride = img.stride();

    // Source copy in the bounded scratch buffer (no per-frame alloc, no ghosting).
    let len = img.data.len();
    scratch::with_scratch(len, |src| {
        src.copy_from_slice(&img.data);

        for y in 0..h {
            for x in 0..w {
                let mut acc = [0f32; 3];
                for ky in 0..ksize as i32 {
                    for kx in 0..ksize as i32 {
                        // Clamp sample to the edge instead of dropping the tap.
                        // Keeps full kernel weight at borders (no dark halo).
                        let sx = (x + kx - r).clamp(0, w - 1);
                        let sy = (y + ky - r).clamp(0, h - 1);
                        let k = kernel[(ky * ksize as i32 + kx) as usize];
                        let idx = sy as usize * stride + sx as usize * 4;
                        for c in 0..3 {
                            acc[c] += src[idx + c] as f32 * k;
                        }
                    }
                }
                let idx = y as usize * stride + x as usize * 4;
                for c in 0..3 {
                    img.data[idx + c] = acc[c].round().clamp(0.0, 255.0) as u8;
                }
            }
        }
    });
}
