// Pack the package the way `npm publish` would, unpack the tarball somewhere
// else and ask the kernel inside it a question. This is what tells a
// published package from a checkout: nothing outside the tarball is there.

import { execFileSync } from 'node:child_process';
import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { fileURLToPath, pathToFileURL } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const out = await mkdtemp(path.join(tmpdir(), 'meta-ontology-kernel-'));
const npm = process.platform === 'win32' ? 'npm.cmd' : 'npm';

try {
  const packed = JSON.parse(
    execFileSync(npm, ['pack', '--json', '--pack-destination', out], {
      cwd: here,
      encoding: 'utf8',
      stdio: ['ignore', 'pipe', 'inherit'],
      shell: process.platform === 'win32',
    }),
  );
  const [{ filename, files }] = packed;
  const names = files.map((f) => f.path).sort();
  const wanted = [
    'README.md',
    'catalog.json',
    'kernel.mjs',
    'kernel.wasm',
    'networks.mjs',
    'package.json',
    'src/browser.mjs',
    'src/catalog.mjs',
    'src/cli.mjs',
    'src/networks.mjs',
    'src/node.mjs',
    'src/runtime.mjs',
    'src/service.mjs',
  ];
  if (JSON.stringify(names) !== JSON.stringify(wanted)) {
    throw new Error(`the package holds ${names.join(', ')}; expected ${wanted.join(', ')}`);
  }
  execFileSync('tar', ['-xzf', path.join(out, filename), '-C', out]);

  const root = path.join(out, 'package');
  const { loadKernel, BUNDLED_WASM, DEFAULT_WASM } = await import(
    pathToFileURL(path.join(root, 'kernel.mjs')).href
  );
  if (DEFAULT_WASM !== BUNDLED_WASM) {
    throw new Error(`the packed loader would read ${DEFAULT_WASM}, not its own module`);
  }
  const kernel = await loadKernel();
  const version = kernel.run({ command: 'version' });
  const proof = kernel.run({
    command: 'prove',
    network: 'type: type type\nclass: type class',
    goal: 'class: type class',
  });
  if (!version.ok || !proof.ok || proof.verdict !== 'proven') {
    throw new Error(`unexpected answers: ${JSON.stringify({ version, proof })}`);
  }
  const concept = JSON.parse(
    execFileSync(process.execPath, ['src/cli.mjs', 'show', 'thing'], {
      cwd: root,
      encoding: 'utf8',
    }),
  );
  if (concept.name !== 'thing') throw new Error(`unexpected packed concept: ${concept.name}`);
  console.log(
    `${filename}: ${names.length} files, kernel ${version.kernel}, api ${version.api}, proof ${proof.verdict}`,
  );
} finally {
  await rm(out, { recursive: true, force: true });
}
