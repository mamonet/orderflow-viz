// repo: www/main.ts
// v3: fix the stale-view bug on the shared path.
//
// BUG (v2): `const mem = new Uint8Array(memory.buffer, p, n)` was taken once.
// If a later wasm call grows linear memory (memory.grow), the old ArrayBuffer
// is DETACHED and every view over it becomes zero-length/unusable. Any alloc
// that triggers growth invalidates views made before it.
// FIX: re-fetch the view (new Uint8Array(wasm.memory.buffer, ...)) AFTER the
// last call that could grow memory, and never hold a view across such a call.
import init, {
  process_copy,
  process_inplace,
  alloc,
  free,
  ptr,
  len,
} from "../pkg/wasm_image_pipeline";
import * as wasm from "../pkg/wasm_image_pipeline_bg.wasm";

const canvas = document.getElementById("canvas") as HTMLCanvasElement;
const ctx = canvas.getContext("2d", { willReadFrequently: true })!;
const fileInput = document.getElementById("file") as HTMLInputElement;
const pathSel = document.getElementById("path") as HTMLSelectElement;
const opSel = document.getElementById("op") as HTMLSelectElement;
const runBtn = document.getElementById("run") as HTMLButtonElement;
const timings = document.getElementById("timings") as HTMLDivElement;

const memBytes = (at: number, n: number) =>
  new Uint8Array((wasm as any).memory.buffer, at, n); // always from the live buffer

async function loadImageToCanvas(file: File) {
  const bmp = await createImageBitmap(file);
  canvas.width = bmp.width;
  canvas.height = bmp.height;
  ctx.drawImage(bmp, 0, 0);
  bmp.close();
}

function runCopy(data: Uint8ClampedArray, w: number, h: number): Uint8ClampedArray {
  return new Uint8ClampedArray(process_copy(data, w, h, opSel.value, ""));
}

function runShared(data: Uint8ClampedArray, w: number, h: number): Uint8ClampedArray {
  const n = w * h * 4;

  // alloc may grow memory: fetch the write view AFTER it, not before.
  const p = alloc(n);
  memBytes(p, n).set(data);

  // process_inplace can also grow (scratch buffers). Do NOT reuse any view
  // captured before this call; re-fetch below.
  process_inplace(w, h, opSel.value, "");

  // Fresh view over the (possibly new) buffer for read-back.
  const result = new Uint8ClampedArray(memBytes(ptr(), len()).slice());
  free(p, n);
  return result;
}

function run() {
  const { width, height } = canvas;
  const img = ctx.getImageData(0, 0, width, height);
  const path = pathSel.value;

  const t0 = performance.now();
  const out = path === "shared"
    ? runShared(img.data, width, height)
    : runCopy(img.data, width, height);
  const t1 = performance.now();

  ctx.putImageData(new ImageData(out, width, height), 0, 0);
  timings.textContent = `${path}  ${opSel.value}  ${(t1 - t0).toFixed(2)} ms`;
}

async function main() {
  await init();
  fileInput.addEventListener("change", async () => {
    const f = fileInput.files?.[0];
    if (f) await loadImageToCanvas(f);
  });
  runBtn.addEventListener("click", run);
}

main();
