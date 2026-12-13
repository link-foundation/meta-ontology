import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

test(
  'publish the checked archive and reject mismatched versions or checksums',
  { timeout: 10000, skip: process.platform === 'win32' },
  async () => {
    const root = await mkdtemp(path.join(tmpdir(), 'publish-archive-'));
    try {
      const bin = path.join(root, 'bin');
      const bytes = 'checked archive fixture';
      const packageName = 'meta-ontology-kernel';
      const sha256 = createHash('sha256').update(bytes).digest('hex');
      const filename = `${packageName}-1.2.3-sha256-${sha256}.tgz`;
      const archive = path.join(root, filename);
      const log = path.join(root, 'npm.json');
      await mkdir(bin);
      await writeFile(archive, bytes);
      await writeFile(
        path.join(bin, 'npm'),
        '#!/usr/bin/env node\nrequire("node:fs").writeFileSync(process.env.NPM_TEST_LOG, JSON.stringify(process.argv.slice(2)));\n',
        { mode: 0o755 },
      );
      const manifest = path.join(root, 'release.json');
      const release = { version: '1.2.3', package: packageName, filename, sha256 };
      await writeFile(manifest, JSON.stringify(release));
      const run = () =>
        spawnSync(
          process.execPath,
          [fileURLToPath(new URL('../scripts/release.mjs', import.meta.url)), 'publish', root],
          {
            encoding: 'utf8',
            env: {
              ...process.env,
              PATH: `${bin}${path.delimiter}${process.env.PATH}`,
              RELEASE_VERSION: '1.2.3',
              NPM_TEST_LOG: log,
            },
          },
        );
      const result = run();
      assert.equal(result.status, 0, result.stderr);
      const args = JSON.parse(await readFile(log, 'utf8'));
      assert.deepEqual(args.slice(0, 2), ['publish', archive]);
      assert(args.includes('--provenance'));
      assert(args.includes('--ignore-scripts'));
      await writeFile(manifest, JSON.stringify({ ...release, version: '9.9.9' }));
      const mismatch = run();
      assert.notEqual(mismatch.status, 0);
      assert.match(
        mismatch.stderr,
        /Archive manifest must match the package name, release version and digest/u,
      );
      assert.deepEqual(JSON.parse(await readFile(log, 'utf8')), args);
      await writeFile(manifest, JSON.stringify(release));
      await writeFile(archive, 'wrong bytes');
      const corrupted = run();
      assert.notEqual(corrupted.status, 0);
      assert.match(corrupted.stderr, /Release archive checksum mismatch/u);
      assert.deepEqual(JSON.parse(await readFile(log, 'utf8')), args);
    } finally {
      await rm(root, { recursive: true, force: true });
    }
  },
);
