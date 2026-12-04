const HEADER = 4;
const encoder = new TextEncoder();
const decoder = new TextDecoder();

/**
 * Instantiate the kernel.
 *
 * @param {BufferSource} bytes compiled kernel module bytes
 * @returns {Promise<{ runJson(text: string): string, run(request: object): object }>}
 */
export async function instantiateKernel(bytes) {
  const { instance } = await WebAssembly.instantiate(bytes, {});
  const { memory, kernel_alloc, kernel_run_json, kernel_free_result } = instance.exports;

  function runJson(text) {
    const request = encoder.encode(text);
    const ptr = kernel_alloc(request.length);
    new Uint8Array(memory.buffer, ptr, request.length).set(request);
    const out = kernel_run_json(ptr, request.length);
    // The buffer may have grown during the call; take fresh views.
    const length = new DataView(memory.buffer).getUint32(out, true);
    const body = new Uint8Array(memory.buffer, out + HEADER, length).slice();
    kernel_free_result(out);
    return decoder.decode(body);
  }

  return {
    runJson,
    run(request) {
      return JSON.parse(runJson(JSON.stringify(request)));
    },
  };
}
