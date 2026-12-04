// Pack the package the way `npm publish` would, unpack the tarball somewhere
// else and ask the kernel inside it a question. This is what tells a
// published package from a checkout: nothing outside the tarball is there.

import { execFileSync } from 'node:child_process';
import { once } from 'node:events';
import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { fileURLToPath, pathToFileURL } from 'node:url';
import path from 'node:path';

const here = fileURLToPath(new URL('..', import.meta.url));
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
  // npm 12 keys the result by package name; earlier versions return an array.
  const [{ filename, files, size }] = Array.isArray(packed) ? packed : Object.values(packed);
  if (size > 1024 * 1024) throw new Error(`The npm archive exceeds 1 MiB (${size} bytes)`);
  const names = files.map((f) => f.path).sort();
  const wanted = [
    'LICENSE',
    'README.md',
    'catalog.json',
    'kernel.wasm',
    'networks.json',
    'package.json',
    'schema.json',
    'src/browser-kernel.mjs',
    'src/catalog.mjs',
    'src/cli.mjs',
    'src/kernel.mjs',
    'src/networks.mjs',
    'src/node-catalog.mjs',
    'src/service.mjs',
    'src/wasm.mjs',
  ];
  if (JSON.stringify(names) !== JSON.stringify(wanted)) {
    throw new Error(`the package holds ${names.join(', ')}; expected ${wanted.join(', ')}`);
  }
  execFileSync('tar', ['-xzf', path.join(out, filename), '-C', out]);

  const root = path.join(out, 'package');
  execFileSync(npm, ['install', '--omit=dev', '--ignore-scripts', '--no-audit', '--no-fund'], {
    cwd: root,
    stdio: ['ignore', 'pipe', 'inherit'],
    shell: process.platform === 'win32',
  });
  const { loadKernel, BUNDLED_WASM, DEFAULT_WASM } = await import(
    pathToFileURL(path.join(root, 'src', 'kernel.mjs')).href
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
    execFileSync(process.execPath, [path.join(root, 'src', 'cli.mjs'), 'show', 'thing'], {
      cwd: out,
    }),
  );
  if (concept.name !== 'thing')
    throw new Error('The packed CLI could not read its shipped catalog');
  const { createService } = await import(pathToFileURL(path.join(root, 'src', 'service.mjs')));
  const server = await createService();
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  try {
    const response = await fetch(`http://127.0.0.1:${server.address().port}/concepts/thing`, {
      headers: { Accept: 'text/lino' },
    });
    if (response.status !== 200 || !response.headers.get('content-type').startsWith('text/lino'))
      throw new Error('The packed service could not negotiate its shipped catalog');
    await response.body.cancel();
  } finally {
    server.closeAllConnections();
    await new Promise((resolve) => server.close(resolve));
  }
  console.log(
    `${filename}: ${names.length} files, kernel ${version.kernel}, api ${version.api}, proof ${proof.verdict}`,
  );
} finally {
  await rm(out, { recursive: true, force: true });
}
