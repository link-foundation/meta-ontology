// Node entry point for the WebAssembly kernel.
//
// The kernel exposes one entry point, the JSON command API, through a
// minimal pointer ABI, so this loader needs nothing but the WebAssembly
// object: no binding generator, no npm dependencies.

import { existsSync } from 'node:fs';
import { readFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

import { instantiate } from './wasm.mjs';

const here = path.dirname(fileURLToPath(import.meta.url));

/** The module as the published package carries it (copied by `npm pack`). */
export const BUNDLED_WASM = path.join(here, '..', 'kernel.wasm');

/** Location of the wasm artefact built by `npm run build` in a checkout. */
export const BUILT_WASM = path.join(
  here,
  '..',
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

/** Instantiate the kernel from a file, file URL, or bytes. */
export async function loadKernel(source = DEFAULT_WASM) {
  return instantiate(
    typeof source === 'string' || source instanceof URL ? await readFile(source) : source,
  );
}
