# wasm-image-pipeline

A Rust-to-WebAssembly image processing module. Early scaffold.

Pixel buffers are handed from JavaScript into Rust/Wasm, transformed (filters,
resize, convolution, colour ops), and handed back - the whole thing built around
moving large buffers across the JS-Wasm boundary efficiently and predictably. The
interesting part is the boundary: what crosses it, what gets copied, what is shared,
and where the costs and footguns are.

```
wasm-pack build --target web
cd www && npm install && npm run dev
```

Rust + wasm-bindgen/wasm-pack, web-sys/js-sys, a JS/TS canvas harness.
