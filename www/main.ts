// repo: www/main.ts
// final: track loaded state; show an empty-state prompt instead of processing a
// blank/garbage canvas or throwing on a zero-size getImageData. Keeps the v3
// stale-view fix on the shared path.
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

let hasImage = false; // no pixels until a file is decoded

const memBytes = (at: number, n: number) =>
  new Uint8Array((wasm as any).memory.buffer, at, n); // always from the live buffer

function drawEmptyState() {
  ctx.clearRect(0, 0, canvas.width, canvas.height);
  ctx.fillStyle = "#888";
  ctx.font = "16px system-ui, sans-serif";
  ctx.textAlign = "center";
  ctx.fillText("no image loaded", canvas.width / 2, canvas.height / 2);
}

async function loadImageToCanvas(file: File) {
  const bmp = await createImageBitmap(file);
  canvas.width = bmp.width;
  canvas.height = bmp.height;
  ctx.drawImage(bmp, 0, 0);
  bmp.close();
  hasImage = true;
}

function runCopy(data: Uint8ClampedArray, w: number, h: number): Uint8ClampedArray {
  return new Uint8ClampedArray(process_copy(data, w, h, opSel.value, ""));
}

function runShared(data: Uint8ClampedArray, w: number, h: number): Uint8ClampedArray {
  const n = w * h * 4;
  const p = alloc(n); // may grow memory: fetch write view AFTER
  memBytes(p, n).set(data);

  process_inplace(w, h, opSel.value, ""); // may grow: re-fetch view below
  const result = new Uint8ClampedArray(memBytes(ptr(), len()).slice());
  free(p, n);
  return result;
}

function run() {
  if (!hasImage) {
    timings.textContent = "load an image first.";
    drawEmptyState();
    return;
  }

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
  drawEmptyState();
  fileInput.addEventListener("change", async () => {
    const f = fileInput.files?.[0];
    if (!f) return;
    await loadImageToCanvas(f);
    timings.textContent = `loaded ${canvas.width}x${canvas.height}, ready.`;
  });
  runBtn.addEventListener("click", run);
}

main();
