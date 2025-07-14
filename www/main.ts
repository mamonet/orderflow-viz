// repo: www/main.ts
// v1: load wasm, read the canvas image, run the copy path, draw the result.
import init, { process_copy } from "../pkg/wasm_image_pipeline";

const canvas = document.getElementById("canvas") as HTMLCanvasElement;
const ctx = canvas.getContext("2d", { willReadFrequently: true })!;
const fileInput = document.getElementById("file") as HTMLInputElement;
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

function run() {
  const { width, height } = canvas;
  const img = ctx.getImageData(0, 0, width, height); // RGBA, stride = width*4

  const t0 = performance.now();
  // wasm-bindgen copies the &[u8] in and copies the Vec<u8> out (2 copies).
  const out = process_copy(img.data, width, height, opSel.value, "");
  const t1 = performance.now();

  ctx.putImageData(new ImageData(new Uint8ClampedArray(out), width, height), 0, 0);
  timings.textContent = `copy  ${opSel.value}  ${(t1 - t0).toFixed(2)} ms`;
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
