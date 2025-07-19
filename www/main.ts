// repo: www/main.ts
// v2: add the path selector. copy = process_copy; shared = zero-copy over
// wasm linear memory via alloc/ptr/len + a Uint8Array view.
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

async function loadImageToCanvas(file: File) {
  const bmp = await createImageBitmap(file);
  canvas.width = bmp.width;
  canvas.height = bmp.height;
  ctx.drawImage(bmp, 0, 0);
  bmp.close();
}

function runCopy(data: Uint8ClampedArray, w: number, h: number): Uint8ClampedArray {
  const out = process_copy(data, w, h, opSel.value, "");
  return new Uint8ClampedArray(out);
}

function runShared(data: Uint8ClampedArray, w: number, h: number): Uint8ClampedArray {
  const n = w * h * 4;
  const p = alloc(n);

  // View over wasm memory at the alloc'd region, write pixels in.
  const mem = new Uint8Array((wasm as any).memory.buffer, p, n);
  mem.set(data);

  process_inplace(w, h, opSel.value, ""); // operates on shared buffer in place

  // Copy the result back out of linear memory for putImageData.
  const result = new Uint8ClampedArray(
    new Uint8Array((wasm as any).memory.buffer, ptr(), len()).slice(),
  );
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
