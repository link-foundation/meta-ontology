// Build or verify the exact archive consumers install. --out retains the checked
// bytes for CI/release upload; --tarball checks an existing archive. Release jobs
// can set --version to repackage tested assets with the release version.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { cp, mkdir, mkdtemp, readFile, readdir, rm, stat, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = fileURLToPath(new URL('..', import.meta.url));
const args = process.argv.slice(2);
const options = {};
for (let i = 0; i < args.length; i += 2) {
  assert(['--out', '--tarball', '--version'].includes(args[i]), `unknown option ${args[i]}`);
  assert(args[i + 1], `missing value for ${args[i]}`);
  options[args[i].slice(2)] = args[i + 1];
}
const work = await mkdtemp(path.join(tmpdir(), 'meta-ontology-kernel-'));
const npm = process.platform === 'win32' ? 'npm.cmd' : 'npm';
const run = (command, argv, cwd) =>
  execFileSync(command, argv, {
    cwd,
    encoding: 'utf8',
    stdio: ['ignore', 'pipe', 'inherit'],
    shell: process.platform === 'win32' && command === npm,
  });
const pack = (cwd, extra = []) => {
  const result = JSON.parse(
    run(npm, ['pack', '--json', '--pack-destination', work, ...extra], cwd),
  );
  // npm 12 keys JSON results by package name; earlier CLIs return an array.
  const [{ filename }] = Array.isArray(result) ? result : Object.values(result);
  return path.join(work, filename);
};

try {
  let tarball = options.tarball ? path.resolve(options.tarball) : pack(here);
  const unpack = path.join(work, 'unpack');
  await mkdir(unpack);
  run('tar', ['-xzf', tarball, '-C', unpack]);
  const root = path.join(unpack, 'package');
  const manifestPath = path.join(root, 'package.json');
  const manifest = JSON.parse(await readFile(manifestPath, 'utf8'));
  if (options.version) {
    assert(/^\d+\.\d+\.\d+(?:-[\w.-]+)?$/u.test(options.version), 'invalid release version');
    manifest.version = options.version;
    await writeFile(manifestPath, `${JSON.stringify(manifest, null, 2)}\n`);
    // Assets are already built and tested. Never run checkout-only prepack here.
    tarball = pack(root, ['--ignore-scripts']);
  }
  const files = await readdir(root, { recursive: true, withFileTypes: true });
  const names = files
    .filter((entry) => entry.isFile())
    .map((entry) =>
      path.relative(root, path.join(entry.parentPath, entry.name)).split(path.sep).join('/'),
    )
    .sort();
  const networks = await readdir(path.join(here, '..', 'networks'), { recursive: true });
  const wanted = [
    'LICENSE',
    'README.md',
    'catalog.json',
    'examples/redaction.lino',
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
    'src/wasm.mjs',
    'src/service.mjs',
    ...networks
      .filter((file) => file.endsWith('.lino'))
      .map((file) => `networks/${file.split(path.sep).join('/')}`),
  ].sort();
  assert.deepEqual(names, wanted, 'archive must contain the complete public package and networks');
  assert((await stat(tarball)).size <= 1024 * 1024, 'the npm archive must not exceed 1 MiB');
  for (const file of wanted.filter((name) => name.startsWith('networks/'))) {
    assert.deepEqual(
      await readFile(path.join(root, file)),
      await readFile(path.join(here, '..', file)),
      `stale ${file}`,
    );
  }

  const consumer = path.join(work, 'consumer');
  await mkdir(consumer);
  await writeFile(path.join(consumer, 'package.json'), '{"private":true,"type":"module"}\n');
  run(npm, ['install', '--ignore-scripts', '--no-audit', '--no-fund', tarball], consumer);
  await cp(
    path.join(here, '..', 'examples', 'installed-kernel.mjs'),
    path.join(consumer, 'smoke.mjs'),
  );
  process.stdout.write(run(process.execPath, ['smoke.mjs'], consumer));
  await cp(
    path.join(here, '..', 'examples', 'redaction', 'installed.mjs'),
    path.join(consumer, 'redaction.mjs'),
  );
  process.stdout.write(run(process.execPath, ['redaction.mjs'], consumer));
  const installed = path.join(consumer, 'node_modules', ...manifest.name.split('/'));
  const concept = JSON.parse(run(process.execPath, ['src/cli.mjs', 'show', 'thing'], installed));
  assert.equal(concept.name, 'thing');
  const installedManifest = JSON.parse(
    await readFile(path.join(installed, 'package.json'), 'utf8'),
  );
  assert.equal(installedManifest.version, manifest.version);

  const bytes = await readFile(tarball);
  const sha256 = createHash('sha256').update(bytes).digest('hex');
  const filename = `${manifest.name.replace(/^@/u, '').replaceAll('/', '-')}-${manifest.version}-sha256-${sha256}.tgz`;
  if (options.out) {
    const out = path.resolve(options.out);
    await mkdir(out, { recursive: true });
    await cp(tarball, path.join(out, filename));
    await writeFile(path.join(out, 'SHA256SUMS'), `${sha256}  ${filename}\n`);
    const source = process.env.SOURCE_REVISION || run('git', ['rev-parse', 'HEAD'], here).trim();
    await writeFile(
      path.join(out, 'release.json'),
      `${JSON.stringify({ package: manifest.name, version: manifest.version, source, filename, sha256 }, null, 2)}\n`,
    );
  }
  console.log(
    `${filename}: ${names.length} files; installed SDK, bootstrap conformance and CLI passed`,
  );
} finally {
  await rm(work, { recursive: true, force: true });
}
