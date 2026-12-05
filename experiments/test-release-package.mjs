// End-to-end regressions use the built package; no additional compilation.
import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import { mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const repository = fileURLToPath(new URL('../', import.meta.url));
const check = path.join(repository, 'js', 'tests', 'pack-check.mjs');

test(
  'install the final release version and reject missing WASM or networks',
  { timeout: 110000 },
  async () => {
    const work = await mkdtemp(path.join(tmpdir(), 'release-package-regression-'));
    try {
      const result = JSON.parse(
        execFileSync('npm', ['pack', '--json', '--pack-destination', work], {
          cwd: path.join(repository, 'js'),
          encoding: 'utf8',
        }),
      );
      const [{ filename }] = Array.isArray(result) ? result : Object.values(result);
      const tarball = path.join(work, filename);
      execFileSync(
        process.execPath,
        [
          check,
          '--tarball',
          tarball,
          '--version',
          '0.0.0-regression',
          '--out',
          path.join(work, 'release'),
        ],
        { cwd: work, stdio: 'pipe' },
      );
      const manifest = JSON.parse(
        await readFile(path.join(work, 'release', 'release.json'), 'utf8'),
      );
      assert.equal(manifest.version, '0.0.0-regression');
      assert.match(manifest.filename, /-sha256-[a-f0-9]{64}\.tgz$/u);
      execFileSync('tar', ['-xzf', tarball, '-C', work]);
      for (const asset of ['kernel.wasm', 'networks/conformance/bootstrap.lino']) {
        const target = path.join(work, 'package', asset);
        const bytes = await readFile(target);
        await rm(target);
        const broken = path.join(work, 'broken.tgz');
        execFileSync('tar', ['-czf', broken, '-C', work, 'package']);
        const result = spawnSync(process.execPath, [check, '--tarball', broken], {
          encoding: 'utf8',
          cwd: work,
        });
        assert.notEqual(result.status, 0, `missing ${asset} must fail`);
        assert.match(result.stderr, /archive must contain/u);
        await writeFile(target, bytes);
      }
    } finally {
      await rm(work, { recursive: true, force: true });
    }
  },
);
