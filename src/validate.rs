// src/validate.rs
// Dimension / marshalling checks. Reject bad buffers before any op touches memory.

// Returns Ok(()) when the byte length matches an RGBA image of width x height.
// Guards against bad marshalling across the JS boundary: truncated buffers,
// zero dims, and stride mismatches all surface here instead of as OOB later.
pub fn check(len: usize, width: u32, height: u32) -> Result<(), String> {
    if width == 0 || height == 0 {
        return Err(format!("zero dimension: {width}x{height}"));
    }
    let stride = (width as usize)
        .checked_mul(4)
        .ok_or("stride overflow")?;
    let expected = stride
        .checked_mul(height as usize)
        .ok_or("size overflow")?;
    if len != expected {
        return Err(format!(
            "dim mismatch: {width}x{height} needs {expected} bytes (stride {stride}), got {len}"
        ));
    }
    Ok(())
}
