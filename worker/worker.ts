// repo: worker/worker.ts
// v1: run processing off the main thread. Main posts {buffer,width,height,op},
// worker runs the copy path and posts the result back.
import init, { process_copy } from "../pkg/wasm_image_pipeline";

let ready: Promise<unknown> | null = null;

interface Req {
  buffer: ArrayBuffer; // RGBA bytes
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
  const out = process_copy(bytes, width, height, op, "");
  const t1 = performance.now();

  // out is a fresh Vec<u8> copied out of wasm; hand its buffer back.
  const result = new Uint8Array(out);
  (self as unknown as Worker).postMessage(
    { buffer: result.buffer, width, height, ms: t1 - t0 },
  );
};
