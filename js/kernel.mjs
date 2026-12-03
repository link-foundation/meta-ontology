// Loader for the frozen trust kernel WASM build (see wasm/src/lib.rs).
//
// The kernel exposes one entry point, the JSON command API, through a
// minimal pointer ABI, so this loader needs nothing but the WebAssembly
// object: no binding generator, no npm dependencies.

import { existsSync } from 'node:fs';
import { readFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));

/** The module as the published package carries it (copied by `npm pack`). */
export const BUNDLED_WASM = path.join(here, 'kernel.wasm');

/** Location of the wasm artefact built by `npm run build` in a checkout. */
export const BUILT_WASM = path.join(
  here,
  '..',
  'target',
  'wasm32-unknown-unknown',
  'release',
  'meta_ontology_kernel_wasm.wasm',
);

/**
 * Default module: the one a fresh build of the checkout produced when there
 * is one, so that tests never run a stale copy; the bundled one otherwise.
 */
export const DEFAULT_WASM = existsSync(BUILT_WASM) ? BUILT_WASM : BUNDLED_WASM;

const HEADER = 4;
const encoder = new TextEncoder();
const decoder = new TextDecoder();

/**
 * Instantiate the kernel.
 *
 * @param {string | Uint8Array} source path to the `.wasm` file or its bytes
 * @returns {Promise<{ runJson(text: string): string, run(request: object): object }>}
 */
export async function loadKernel(source = DEFAULT_WASM) {
  const bytes = typeof source === 'string' ? await readFile(source) : source;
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
