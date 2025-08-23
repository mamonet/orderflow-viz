<!-- repo: www/example.md -->
# Dev page usage

## Loading an image
1. `npm run dev` and open the printed localhost URL.
2. Click the **image** file picker and choose any PNG/JPEG. The bitmap is
   decoded with `createImageBitmap` and drawn to the canvas, which sets the
   canvas to the image's native pixel size (stride = width * 4, RGBA).
3. Pick a **path**:
   - `copy` - bytes are copied into wasm and the result copied back out
     (`process_copy`, 2 copies). Simple and always safe.
   - `shared` - bytes are written into wasm linear memory through a
     `Uint8Array` view (`alloc` -> `ptr`/`len`), processed in place, then read
     back. Views are re-fetched after any allocating call because `memory.grow`
     detaches the old `ArrayBuffer`.
4. Pick an **op** and click **run**. The timing for the last run is shown under
   the canvas.

## Sample image
The dev page ships no bundled asset; load your own file. For the numbers in the
README/benchmarks we use a 2048x1365 RGBA photo (~11.2 MB of pixel data),
processed 50x per op and averaged. That size makes the copy-vs-shared delta and
occasional `memory.grow` events visible; small thumbnails hide both because the
per-call fixed cost dominates. Swap in any similar-resolution image to compare.
