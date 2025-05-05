// src/ops/resize.rs
// Nearest + bilinear resample. Replaces the buffer (dims change).

use crate::image::ImageBuf;
use crate::ops::Op;

pub struct Resize {
    pub target_w: u32,
    pub target_h: u32,
    pub bilinear: bool,
}

impl Op for Resize {
    fn apply(&self, img: &mut ImageBuf) {
        *img = if self.bilinear {
            bilinear(img, self.target_w, self.target_h)
        } else {
            nearest(img, self.target_w, self.target_h)
        };
    }
}

// Map a dest pixel center to a source coordinate. v1 used dst*scale, which
// samples the pixel corner and skews downscales toward the top-left, clipping
// the last row/column. Center sampling ((dst + 0.5) * scale - 0.5) keeps the
// mapping symmetric so a 2x downscale averages the right pixels.
#[inline]
fn src_coord(d: u32, scale: f32) -> f32 {
    (d as f32 + 0.5) * scale - 0.5
}

fn nearest(src: &ImageBuf, tw: u32, th: u32) -> ImageBuf {
    let mut dst = ImageBuf::new(tw, th);
    let sx = src.width as f32 / tw as f32;
    let sy = src.height as f32 / th as f32;
    for y in 0..th {
        for x in 0..tw {
            let px = src_coord(x, sx).round().clamp(0.0, src.width as f32 - 1.0) as u32;
            let py = src_coord(y, sy).round().clamp(0.0, src.height as f32 - 1.0) as u32;
            dst.set_pixel(x, y, src.get_pixel(px, py));
        }
    }
    dst
}

fn bilinear(src: &ImageBuf, tw: u32, th: u32) -> ImageBuf {
    let mut dst = ImageBuf::new(tw, th);
    let sx = src.width as f32 / tw as f32;
    let sy = src.height as f32 / th as f32;
    for y in 0..th {
        for x in 0..tw {
            dst.set_pixel(x, y, sample_bilinear(src, src_coord(x, sx), src_coord(y, sy)));
        }
    }
    dst
}

fn sample_bilinear(src: &ImageBuf, fx: f32, fy: f32) -> [u8; 4] {
    let x0 = fx.floor() as i32;
    let y0 = fy.floor() as i32;
    let (dx, dy) = (fx - x0 as f32, fy - y0 as f32);
    let cx = |v: i32| v.clamp(0, src.width as i32 - 1) as u32;
    let cy = |v: i32| v.clamp(0, src.height as i32 - 1) as u32;
    let p00 = src.get_pixel(cx(x0), cy(y0));
    let p10 = src.get_pixel(cx(x0 + 1), cy(y0));
    let p01 = src.get_pixel(cx(x0), cy(y0 + 1));
    let p11 = src.get_pixel(cx(x0 + 1), cy(y0 + 1));
    let mut out = [0u8; 4];
    for c in 0..4 {
        let top = p00[c] as f32 * (1.0 - dx) + p10[c] as f32 * dx;
        let bot = p01[c] as f32 * (1.0 - dx) + p11[c] as f32 * dx;
        out[c] = (top * (1.0 - dy) + bot * dy).round().clamp(0.0, 255.0) as u8;
    }
    out
}
