// Copy the freshly built kernel module beside the loader, where the packed
// package carries it. Run by `npm pack` (the `prepack` script); the copy is
// not committed.

import { copyFile, cp, rm, stat } from 'node:fs/promises';
import { BUILT_WASM, BUNDLED_WASM } from './kernel.mjs';

try {
  const { size } = await stat(BUILT_WASM);
  await copyFile(BUILT_WASM, BUNDLED_WASM);
  console.error(`bundled ${BUNDLED_WASM} (${size} bytes)`);
} catch (error) {
  console.error(
    `no kernel module at ${BUILT_WASM}: run \`npm run build\` first (${error.message})`,
  );
  process.exit(1);
}

// Replace the data as a unit so removed source networks cannot survive a rebuild.
const networks = new URL('./networks/', import.meta.url);
await rm(networks, { recursive: true, force: true });
await cp(new URL('../networks/', import.meta.url), networks, { recursive: true });
