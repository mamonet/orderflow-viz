// src/ops/mod.rs
// Op trait + dispatch. Each op mutates an ImageBuf; resize replaces it.

pub mod brightness;
pub mod channels;
pub mod convolution;
pub mod blur;
pub mod grayscale;
pub mod resize;
pub mod sharpen;

use crate::image::ImageBuf;
use crate::params::Params;

use brightness::BrightnessContrast;
use channels::ChannelOp;
use blur::Blur;
use grayscale::Grayscale;
use resize::Resize;
use sharpen::Sharpen;

// One-directional ownership: an Op reads and writes the buffer it's handed, nothing else.
pub trait Op {
    fn apply(&self, img: &mut ImageBuf);
}

// Op codes match params.rs / the JS side.
pub const OP_GRAYSCALE: u32 = 0;
pub const OP_BRIGHTNESS: u32 = 1;
pub const OP_BLUR: u32 = 2;
pub const OP_SHARPEN: u32 = 3;
pub const OP_RESIZE: u32 = 4;
pub const OP_CHANNELS: u32 = 5;

// Build the concrete Op for a code + decoded params.
pub fn dispatch(op: u32, p: &Params) -> Box<dyn Op> {
    match op {
        OP_GRAYSCALE => Box::new(Grayscale),
        OP_BRIGHTNESS => Box::new(BrightnessContrast {
            brightness: p.brightness,
            contrast: p.contrast,
        }),
        OP_BLUR => Box::new(Blur {
            size: p.kernel_size,
            sigma: p.sigma,
        }),
        OP_SHARPEN => Box::new(Sharpen { amount: p.amount }),
        OP_RESIZE => Box::new(Resize {
            target_w: p.target_w,
            target_h: p.target_h,
            bilinear: p.bilinear,
        }),
        OP_CHANNELS => Box::new(if p.extract >= 0 {
            ChannelOp::Extract(p.extract as usize)
        } else {
            ChannelOp::SwapRb
        }),
        _ => Box::new(Grayscale), // unknown op -> harmless default
    }
}
