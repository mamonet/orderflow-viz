// tests/ops.rs
// Op correctness + stride on a non-square image + dimension validation.

use wasm_image_pipeline::image::ImageBuf;
use wasm_image_pipeline::ops::{blur::Blur, grayscale::Grayscale, resize::Resize, Op};
use wasm_image_pipeline::validate;

// Solid RGBA fill.
fn solid(w: u32, h: u32, px: [u8; 4]) -> ImageBuf {
    let mut img = ImageBuf::new(w, h);
    for p in img.data.chunks_exact_mut(4) {
        p.copy_from_slice(&px);
    }
    img
}

#[test]
fn grayscale_sets_equal_channels() {
    let mut img = solid(2, 2, [200, 100, 50, 255]);
    Grayscale.apply(&mut img);
    for p in img.data.chunks_exact(4) {
        assert_eq!(p[0], p[1]);
        assert_eq!(p[1], p[2]);
        assert_eq!(p[3], 255); // alpha preserved
    }
}

#[test]
fn blur_of_uniform_is_uniform() {
    // Convolution over a flat field must not change it (kernel sums to 1, edges clamp).
    let mut img = solid(5, 5, [120, 120, 120, 255]);
    Blur { size: 3, sigma: 0.0 }.apply(&mut img);
    for p in img.data.chunks_exact(4) {
        assert_eq!(p[0], 120);
        assert_eq!(p[1], 120);
        assert_eq!(p[2], 120);
    }
}

#[test]
fn stride_holds_on_non_square_image() {
    // 3x2: width != height. A width/height stride swap would corrupt row 2.
    let mut img = solid(3, 2, [10, 20, 30, 255]);
    // Distinct last pixel so a stride bug would misplace it.
    img.set_pixel(2, 1, [7, 8, 9, 255]);
    Grayscale.apply(&mut img);

    assert_eq!(img.stride(), 12);
    assert_eq!(img.data.len(), 3 * 2 * 4);
    let last = img.get_pixel(2, 1);
    assert_eq!(last[0], last[1]);
    assert_eq!(last[1], last[2]);
}

#[test]
fn resize_produces_target_dims() {
    let src = solid(4, 2, [90, 90, 90, 255]);
    let mut img = src;
    Resize { target_w: 2, target_h: 1, bilinear: true }.apply(&mut img);
    assert_eq!(img.width, 2);
    assert_eq!(img.height, 1);
    assert_eq!(img.data.len(), 2 * 1 * 4);
}

#[test]
fn validation_rejects_bad_len() {
    assert!(validate::check(3 * 2 * 4, 3, 2).is_ok());
    assert!(validate::check(10, 3, 2).is_err()); // wrong length
    assert!(validate::check(0, 0, 2).is_err()); // zero dim
}
