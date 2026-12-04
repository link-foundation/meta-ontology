import { instantiateKernel } from './runtime.mjs';

/** Load the packaged kernel in a browser, or instantiate caller-supplied bytes. */
export async function loadKernel(source = new URL('../kernel.wasm', import.meta.url)) {
  if (typeof source !== 'string' && !(source instanceof URL)) return instantiateKernel(source);
  const response = await fetch(source);
  if (!response.ok) throw new Error(`Could not load kernel WebAssembly (${response.status})`);
  return instantiateKernel(await response.arrayBuffer());
}
