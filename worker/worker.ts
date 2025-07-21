// repo: worker/worker.ts
// final: transfer the ArrayBuffer both ways so the pixel bytes are moved, not
// structured-cloned (copied). Caller neuters its buffer on send; we neuter ours
// on reply. Ownership is one-directional at every hop.
import init, { process_copy } from "../pkg/wasm_image_pipeline";

let ready: Promise<unknown> | null = null;

interface Req {
  buffer: ArrayBuffer; // RGBA bytes, transferred in (caller's copy is detached)
  width: number;
  height: number;
  op: string;
}

self.onmessage = async (e: MessageEvent<Req>) => {
  ready ??= init();
  await ready;

  const { buffer, width, height, op } = e.data;
  const bytes = new Uint8Array(buffer);

  const t0 = performance.now();
  // wasm-bindgen copies these bytes into linear memory; the returned Vec<u8> is
  // a fresh JS-owned buffer we can transfer without aliasing wasm memory.
  const out = process_copy(bytes, width, height, op, "");
  const t1 = performance.now();

  const result = new Uint8Array(out);
  // Transfer the result buffer back (2nd arg = transfer list) => zero-copy hop.
  (self as unknown as Worker).postMessage(
    { buffer: result.buffer, width, height, ms: t1 - t0 },
    [result.buffer],
  );
};
