// Attach a checked package without replacing an asset from an existing release.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtemp, readFile, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import path from 'node:path';

const [directory, tag] = process.argv.slice(2);
assert(directory && /^v\d+\.\d+\.\d+$/u.test(tag), 'usage: release-assets.mjs directory vX.Y.Z');
const repository = process.env.GITHUB_REPOSITORY;
assert(repository, 'GITHUB_REPOSITORY is required');
const gh = (args) => execFileSync('gh', [...args, '--repo', repository], { encoding: 'utf8' });
const manifest = await readFile(path.join(directory, 'release.json'), 'utf8');
const { filename, version } = JSON.parse(manifest);
assert.equal(tag, `v${version}`);
const { assets } = JSON.parse(gh(['release', 'view', tag, '--json', 'assets']));
const names = new Set(assets.map((asset) => asset.name));
for (const name of ['release.json', 'SHA256SUMS']) {
  if (!names.has(name)) continue;
  const temporary = await mkdtemp(path.join(tmpdir(), 'meta-ontology-release-'));
  try {
    gh(['release', 'download', tag, '--pattern', name, '--dir', temporary]);
    assert.equal(
      await readFile(path.join(temporary, name), 'utf8'),
      await readFile(path.join(directory, name), 'utf8'),
      'release already contains different JavaScript bytes; publish a new version',
    );
  } finally {
    await rm(temporary, { recursive: true, force: true });
  }
}
for (const name of [filename, 'SHA256SUMS', 'release.json']) {
  if (!names.has(name)) gh(['release', 'upload', tag, path.join(directory, name)]);
}
console.log(`https://github.com/${repository}/releases/tag/${tag}`);
