# wasm-image-pipeline

A Rust-to-WebAssembly image processing module. Pixel buffers are handed from
JavaScript into Rust/Wasm, transformed (filters, resize, convolution, colour
operations), and handed back, with the whole thing built around moving large buffers
across the JS-Wasm boundary efficiently and predictably. The interesting part is not
the filters; it is the boundary: what crosses it, what gets copied, what is shared,
and where the costs and footguns are.

Built as a focused study of the Rust-to-Wasm memory model and marshalling, where the
buffers are big enough that how you move them actually matters.

## What it does

- Takes image pixel data (RGBA `Uint8ClampedArray` / `ArrayBuffer`) from JS.
- Runs it through Rust/Wasm operations: grayscale, brightness/contrast, blur and
  sharpen (convolution kernels), resize, channel ops.
- Returns the processed buffer to JS for drawing to a canvas.
- Exposes a clean `wasm-bindgen` API, with both a copying path and a
  shared-linear-memory path so the trade-offs are explicit.

## The boundary is the whole point

Moving a multi-megabyte pixel buffer between JS and Wasm can be done several ways, and
they are not equivalent:

- **Copy in / copy out.** JS passes a typed array; `wasm-bindgen` copies the bytes into
  Wasm linear memory; Rust works on the copy; the result is copied back. Simple and
  safe, but two copies per frame - it shows up immediately at video rates.
- **Operate on shared linear memory.** Wasm allocates a buffer in its own linear memory,
  exposes the pointer/length, and JS creates a view (`Uint8Array` over the Wasm memory
  `ArrayBuffer`) at that offset, so JS writes the input and reads the output in place
  with no copy. Faster, but JS now reads/writes directly into Wasm memory, and you have
  to get lifetime and aliasing right.
- **Ownership and lifetime.** Who owns the buffer, when it is freed, and what happens to
  a JS view after Wasm memory grows: a `memory.grow` detaches and replaces the
  underlying `ArrayBuffer`, invalidating every existing view.

## Boundary hazards it makes concrete

- **Stale views after `memory.grow`.** A view taken before an allocation can point into
  a detached buffer afterward. The API re-fetches views after any call that may grow memory.
- **Buffer reuse.** Reusing a scratch buffer without clearing/bounding it leaks
  previous-frame pixels (ghosting). Reuse is explicit and bounded.
- **Off-by-one marshalling.** Passing width/height/stride wrong corrupts rows subtly
  (fine on a square test image, wrong on a non-square one). Dimensions are validated in Rust.
- **Ownership across the boundary.** Freeing on one side while the other holds a view;
  the API makes ownership one-directional and documents it.
- **Silent copies.** Triggering a copy where you meant zero-copy (or vice versa), which
  only shows as a performance cliff. Both paths are labeled and benchmarked.

## Stack

Rust -> WebAssembly via wasm-bindgen / wasm-pack; web-sys / js-sys for interop (typed
arrays, canvas); a small JS/TS harness (canvas in, canvas out); an optional Web Worker
path for off-main-thread processing; benchmarks for copy vs shared-memory and
binary-size notes.

## Structure

```
wasm-image-pipeline/
├── src/
│   ├── lib.rs        wasm-bindgen entry, exported API
│   ├── boundary.rs   buffer alloc, pointer/length, view management
│   ├── ops/          grayscale, blur, sharpen, resize, channels
│   └── bench.rs      timing hooks
├── www/              JS/TS harness (canvas in, canvas out)
├── worker/           optional Web Worker path
├── Cargo.toml
└── package.json      wasm-pack build + dev server
```

## Build & run

```
wasm-pack build --target web
cd www && npm install && npm run dev
```

Load an image in the page; the copy path and the shared-memory path are both
selectable, with timings shown.

## What it demonstrates

- **JS-Wasm boundary fluency** - moving large buffers both ways, copy vs shared linear
  memory, and knowing which to reach for.
- **The memory model in practice** - linear memory as an `ArrayBuffer`, views,
  `memory.grow` detachment, ownership and lifetime across the boundary.
- **Reading for the non-obvious bug** - marshalling, buffer-reuse, and view-invalidation
  errors that pass a happy-path test but are wrong.
- **Performance awareness** - where the copies are, what a growth event costs, binary
  size, and moving work to a Worker.

## Notes

- A focused study of the Rust-to-Wasm boundary and memory model, using image buffers
  because their size makes the trade-offs concrete; not an image-editing product.
- Both data paths (copy and shared) are kept on purpose, so the differences can be
  measured rather than asserted.

MIT licensed.
