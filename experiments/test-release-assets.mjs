// Exercise immutable GitHub upload/retry behavior against a local gh stub.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const script = fileURLToPath(new URL('../js/scripts/release-assets.mjs', import.meta.url));

test(
  'upload immutable assets, recover partial uploads and reject conflicting reruns',
  { timeout: 10000 },
  async () => {
    const work = await mkdtemp(path.join(tmpdir(), 'release-assets-test-'));
    try {
      const bin = path.join(work, 'bin');
      const assets = path.join(work, 'assets');
      await mkdir(bin);
      await mkdir(assets);
      const archive = 'kernel-sha256-test.tgz';
      const manifest = JSON.stringify({
        filename: archive,
        version: '1.2.3',
        source: 'abc',
      });
      await writeFile(path.join(assets, archive), 'package bytes');
      await writeFile(path.join(assets, 'release.json'), manifest);
      await writeFile(path.join(assets, 'SHA256SUMS'), 'digest  kernel-sha256-test.tgz\n');
      const state = path.join(work, 'state.json');
      await writeFile(state, '{}');
      await writeFile(
        path.join(bin, 'gh'),
        `#!/usr/bin/env node
const fs = require('node:fs');
const path = require('node:path');
const args = process.argv.slice(2);
const file = process.env.GH_STUB_STATE;
const state = JSON.parse(fs.readFileSync(file, 'utf8'));
if (args[1] === 'view') console.log(JSON.stringify({assets: Object.keys(state).map(name => ({name}))}));
else if (args[1] === 'download') fs.writeFileSync(path.join(args[args.indexOf('--dir')+1], args[args.indexOf('--pattern')+1]), state[args[args.indexOf('--pattern')+1]]);
else if (args[1] === 'upload') {
  const name = path.basename(args[3]);
  if (state[name] !== undefined || args.includes('--clobber')) process.exit(2);
  state[name] = fs.readFileSync(args[3], 'utf8');
  fs.writeFileSync(file, JSON.stringify(state));
} else process.exit(3);
`,
        { mode: 0o755 },
      );
      const run = () =>
        spawnSync(process.execPath, [script, assets, 'v1.2.3'], {
          encoding: 'utf8',
          env: {
            ...process.env,
            PATH: `${bin}${path.delimiter}${process.env.PATH}`,
            GH_STUB_STATE: state,
            GITHUB_REPOSITORY: 'example/project',
          },
        });
      let result = run();
      assert.equal(result.status, 0, result.stderr);
      const complete = await readFile(state, 'utf8');
      assert.deepEqual(
        Object.keys(JSON.parse(complete)).sort(),
        [archive, 'SHA256SUMS', 'release.json'].sort(),
      );
      result = run();
      assert.equal(result.status, 0, result.stderr);
      assert.equal(await readFile(state, 'utf8'), complete);
      // Recover a run interrupted before the source manifest upload.
      const partial = JSON.parse(complete);
      delete partial['release.json'];
      await writeFile(state, JSON.stringify(partial));
      assert.equal(run().status, 0);
      assert.equal(await readFile(state, 'utf8'), complete);
      await writeFile(path.join(assets, 'release.json'), `${manifest} `);
      result = run();
      assert.notEqual(result.status, 0);
      assert.match(result.stderr, /different JavaScript bytes/u);
      assert.equal(await readFile(state, 'utf8'), complete);
      // An interrupted upload must also preserve its checksum file.
      await writeFile(state, JSON.stringify(partial));
      await writeFile(path.join(assets, 'release.json'), manifest);
      await writeFile(path.join(assets, 'SHA256SUMS'), 'different digest');
      result = run();
      assert.notEqual(result.status, 0);
      assert.match(result.stderr, /different JavaScript bytes/u);
      assert.equal(await readFile(state, 'utf8'), JSON.stringify(partial));
    } finally {
      await rm(work, { recursive: true, force: true });
    }
  },
);
