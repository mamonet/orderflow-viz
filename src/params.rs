// src/params.rs
// Op parameters decoded from the flat f32 slice JS passes alongside the op code.
// Layout is per-op and positional; missing entries fall back to defaults.

pub struct Params {
    pub op: u32,
    pub brightness: f32,
    pub contrast: f32,
    pub kernel_size: usize,
    pub sigma: f32,
    pub amount: f32,
    pub target_w: u32,
    pub target_h: u32,
    pub bilinear: bool,
    pub extract: i32, // <0 => swap R/B, >=0 => extract channel
}

impl Default for Params {
    fn default() -> Self {
        Params {
            op: 0,
            brightness: 0.0,
            contrast: 1.0,
            kernel_size: 3,
            sigma: 0.0,
            amount: 1.0,
            target_w: 0,
            target_h: 0,
            bilinear: true,
            extract: -1,
        }
    }
}

impl Params {
    #[inline]
    fn get(p: &[f32], i: usize) -> Option<f32> {
        p.get(i).copied()
    }

    // Decode positional params by op code. See ops/mod.rs for codes.
    pub fn decode(op: u32, p: &[f32]) -> Params {
        let mut out = Params { op, ..Default::default() };
        match op {
            // brightness: [brightness, contrast]
            1 => {
                if let Some(v) = Self::get(p, 0) { out.brightness = v; }
                if let Some(v) = Self::get(p, 1) { out.contrast = v; }
            }
            // blur: [kernel_size, sigma]
            2 => {
                if let Some(v) = Self::get(p, 0) { out.kernel_size = v.max(1.0) as usize; }
                if let Some(v) = Self::get(p, 1) { out.sigma = v; }
            }
            // sharpen: [amount]
            3 => {
                if let Some(v) = Self::get(p, 0) { out.amount = v; }
            }
            // resize: [target_w, target_h, mode(0=nearest,1=bilinear)]
            4 => {
                if let Some(v) = Self::get(p, 0) { out.target_w = v.max(1.0) as u32; }
                if let Some(v) = Self::get(p, 1) { out.target_h = v.max(1.0) as u32; }
                if let Some(v) = Self::get(p, 2) { out.bilinear = v != 0.0; }
            }
            // channels: [mode(0=swap,1=extract), channel]
            5 => {
                let mode = Self::get(p, 0).unwrap_or(0.0);
                if mode != 0.0 {
                    out.extract = Self::get(p, 1).unwrap_or(0.0) as i32;
                }
            }
            _ => {}
        }
        out
    }
}
