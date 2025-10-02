// src/bench.rs
// Timing hooks to compare the copy path against the shared-memory path.
// Wall clock from performance.now(); the caller diffs start/stop.

use wasm_bindgen::prelude::*;

fn now() -> f64 {
    web_sys::window()
        .and_then(|w| w.performance())
        .map(|p| p.now())
        .unwrap_or(0.0)
}

pub struct Timer {
    start: f64,
    pub label: &'static str,
}

impl Timer {
    pub fn start(label: &'static str) -> Self {
        Timer { start: now(), label }
    }

    // Elapsed ms since start.
    pub fn stop(self) -> f64 {
        now() - self.start
    }
}

// Exposed so JS can bracket a call and log copy-vs-shared timings itself.
#[wasm_bindgen]
pub fn bench_now() -> f64 {
    now()
}
