import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

test(
  'publish the checked archive and reject mismatched release versions',
  { timeout: 10000, skip: process.platform === 'win32' },
  async () => {
    const root = await mkdtemp(path.join(tmpdir(), 'publish-archive-'));
    try {
      const bin = path.join(root, 'bin');
      const archive = path.join(root, 'kernel.tgz');
      const log = path.join(root, 'npm.json');
      await mkdir(bin);
      await writeFile(archive, 'checked archive fixture');
      await writeFile(
        path.join(bin, 'npm'),
        '#!/usr/bin/env node\nrequire("node:fs").writeFileSync(process.env.NPM_TEST_LOG, JSON.stringify(process.argv.slice(2)));\n',
        { mode: 0o755 },
      );
      const manifest = path.join(root, 'release.json');
      await writeFile(manifest, JSON.stringify({ version: '1.2.3', filename: 'kernel.tgz' }));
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
      await writeFile(manifest, JSON.stringify({ version: '9.9.9', filename: 'kernel.tgz' }));
      const mismatch = run();
      assert.notEqual(mismatch.status, 0);
      assert.match(mismatch.stderr, /Archive version must match the release/u);
      assert.deepEqual(JSON.parse(await readFile(log, 'utf8')), args);
    } finally {
      await rm(root, { recursive: true, force: true });
    }
  },
);
