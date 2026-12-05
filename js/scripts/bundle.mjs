// Bundle the kernel and reproducible data exports for npm, containers, and Pages.
import { execFileSync } from 'node:child_process';
import { copyFile, cp, rm, writeFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

import { BUILT_WASM, BUNDLED_WASM } from '../src/kernel.mjs';
import { loadSpecs } from '../src/networks.mjs';

const root = fileURLToPath(new URL('../..', import.meta.url));
const packageDir = path.join(root, 'js');
const native = process.env.META_ONTOLOGY_BIN;

function exportNative(command) {
  const args = native
    ? [command]
    : ['run', '--quiet', '--locked', '--bin', 'meta-ontology', '--', command];
  return execFileSync(native ?? 'cargo', args, {
    cwd: root,
    encoding: 'utf8',
    maxBuffer: 8 * 1024 * 1024,
  });
}

function exportNetworks() {
  const entries = [];
  for (const dir of ['data', 'networks']) {
    for (const entry of loadSpecs([`${dir}=${path.join(root, dir)}`])) {
      const prefix = dir === 'networks' ? '' : 'data.';
      entries.push({ ...entry, name: prefix + entry.name.slice(dir.length + 1), group: dir });
    }
  }
  return JSON.stringify(entries);
}

if (!process.argv.includes('--catalog-only')) await copyFile(BUILT_WASM, BUNDLED_WASM);
await copyFile(path.join(root, 'LICENSE'), path.join(packageDir, 'LICENSE'));
await writeFile(path.join(packageDir, 'catalog.json'), exportNative('export-json'));
await writeFile(path.join(packageDir, 'schema.json'), exportNative('json-schema'));
await writeFile(path.join(packageDir, 'networks.json'), exportNetworks());
const networks = path.join(packageDir, 'networks');
await rm(networks, { recursive: true, force: true });
await cp(path.join(root, 'networks'), networks, { recursive: true });
