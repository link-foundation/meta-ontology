import { instantiate } from './wasm.mjs';

/** Instantiate the kernel from bytes or a URL relative to the application. */
export async function loadKernel(source = new URL('../kernel.wasm', import.meta.url)) {
  if (typeof source === 'string' || source instanceof URL) {
    const response = await fetch(source);
    if (!response.ok) throw new Error(`Kernel download failed (HTTP ${response.status})`);
    source = await response.arrayBuffer();
  }
  return instantiate(source);
}
