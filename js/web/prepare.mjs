import { execFileSync } from 'node:child_process';
import { copyFile, mkdir, writeFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { BUILT_WASM } from '../kernel.mjs';
import { loadSpec } from '../networks.mjs';

const repository = fileURLToPath(new URL('../..', import.meta.url));
const binary =
  process.env.META_ONTOLOGY_BIN ??
  fileURLToPath(
    new URL(
      `../../target/debug/meta-ontology${process.platform === 'win32' ? '.exe' : ''}`,
      import.meta.url,
    ),
  );
const assets = new URL('./public/assets/', import.meta.url);
const catalog = execFileSync(binary, ['--data', 'data', 'export-json'], {
  cwd: repository,
  maxBuffer: 8 * 1024 * 1024,
});
const network = loadSpec(`${repository}/data/concepts`);
const lexicon = loadSpec(`${repository}/networks/lexicon`);
await mkdir(assets, { recursive: true });
await Promise.all([
  writeFile(new URL('catalog.json', assets), catalog),
  writeFile(new URL('network.json', assets), JSON.stringify({ network, lexicon })),
  copyFile(process.env.META_ONTOLOGY_WASM ?? BUILT_WASM, new URL('kernel.wasm', assets)),
]);
