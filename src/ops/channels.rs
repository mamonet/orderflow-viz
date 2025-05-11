// src/ops/channels.rs
// Channel ops: swap R<->B, or extract one channel to all RGB (mask view).

use crate::image::ImageBuf;
use crate::ops::Op;

pub enum ChannelOp {
    SwapRb,
    Extract(usize), // 0=R 1=G 2=B 3=A -> broadcast to RGB
}

impl Op for ChannelOp {
    fn apply(&self, img: &mut ImageBuf) {
        match *self {
            ChannelOp::SwapRb => {
                for px in img.data.chunks_exact_mut(4) {
                    px.swap(0, 2);
                }
            }
            ChannelOp::Extract(c) => {
                let c = c.min(3);
                for px in img.data.chunks_exact_mut(4) {
                    let v = px[c];
                    px[0] = v;
                    px[1] = v;
                    px[2] = v;
                }
            }
        }
    }
}
