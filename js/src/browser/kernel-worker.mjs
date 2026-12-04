import { loadKernel } from '../browser-kernel.mjs';

let kernel;
self.onmessage = async ({ data: request }) => {
  try {
    kernel ??= await loadKernel();
    self.postMessage(kernel.run(request));
  } catch (error) {
    self.postMessage({ ok: false, error: error.message });
  }
};
