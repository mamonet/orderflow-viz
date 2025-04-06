// src/ops/convolution.rs
// v1: generic square-kernel apply over RGB (alpha copied through).

use crate::image::ImageBuf;

// kernel is ksize*ksize, row-major. Weights assumed pre-normalized by the caller.
pub fn convolve(img: &mut ImageBuf, kernel: &[f32], ksize: usize) {
    let (w, h) = (img.width as i32, img.height as i32);
    let r = (ksize / 2) as i32;
    let stride = img.stride();
    let src = img.data.clone(); // v1: full clone per call

    for y in 0..h {
        for x in 0..w {
            let mut acc = [0f32; 3];
            for ky in 0..ksize as i32 {
                for kx in 0..ksize as i32 {
                    let sx = x + kx - r;
                    let sy = y + ky - r;
                    // v1: out-of-range taps skipped. Loses weight at borders ->
                    // darkened / haloed edges. Fixed in final via edge clamp.
                    if sx < 0 || sy < 0 || sx >= w || sy >= h {
                        continue;
                    }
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
}
