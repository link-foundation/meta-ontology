import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

const check = fileURLToPath(new URL('../../scripts/verify-ghcr.mjs', import.meta.url));
const registry = `
globalThis.fetch = async (url, { method = 'GET' }) => {
  const { pathname } = new URL(url);
  if (pathname === '/token') return Response.json({ token: 'test-token' });
  if (method === 'POST' && pathname.endsWith('/uploads/')) {
    return new Response(null, {
      status: Number(process.env.GHCR_TEST_UPLOAD ?? '202'),
      headers: { Location: pathname + 'test-upload' },
    });
  }
  if (method === 'DELETE' && pathname.endsWith('/uploads/test-upload')) {
    return new Response(null, { status: Number(process.env.GHCR_TEST_CLEANUP ?? '204') });
  }
  if (method === 'GET' && pathname.includes('/manifests/')) {
    const architectures = pathname.includes('/charts/')
      ? []
      : process.env.GHCR_TEST_ARCHES.split(',');
    return Response.json({
      manifests: architectures.map(architecture => ({
        platform: { os: 'linux', architecture },
      })),
    });
  }
  throw new Error('Unexpected mocked registry request: ' + method + ' ' + pathname);
};
`;

function run(mode, response = {}) {
  const preload = `data:text/javascript,${encodeURIComponent(registry)}`;
  return spawnSync(process.execPath, ['--import', preload, check, mode, 'image', 'chart'], {
    env: {
      GITHUB_REPOSITORY: 'example/project',
      GITHUB_ACTOR: 'test-actor',
      GH_TOKEN: 'test-token',
      GHCR_TEST_ARCHES: 'amd64,arm64',
      ...response,
    },
    encoding: 'utf8',
    timeout: 5000,
  });
}

test('GHCR preflight accepts an authenticated upload even when cancellation is unsupported', () => {
  for (const cleanup of ['204', '405']) {
    const result = run('push', { GHCR_TEST_CLEANUP: cleanup });
    assert.equal(result.status, 0, result.stderr);
    assert.match(result.stdout, /project-rust verified for push/u);
    if (cleanup === '405') assert.match(result.stderr, /does not support cancelling/u);
  }
});

test('GHCR permission failures and unexpected cleanup errors fail preflight', () => {
  const forbidden = run('push', { GHCR_TEST_UPLOAD: '403' });
  assert.equal(forbidden.status, 1, forbidden.stderr);
  assert.match(forbidden.stderr, /packages: write/u);

  const failed = run('push', { GHCR_TEST_CLEANUP: '500' });
  assert.equal(failed.status, 1, failed.stderr);
  assert.match(failed.stderr, /preflight cleanup returned HTTP 500/u);
});

test('anonymous image indexes contain both required Linux architectures', () => {
  const published = run('public');
  assert.equal(published.status, 0, published.stderr);
  assert.match(published.stdout, /charts\/meta-ontology verified for public/u);

  const incomplete = run('public', { GHCR_TEST_ARCHES: 'amd64' });
  assert.equal(incomplete.status, 1, incomplete.stderr);
  assert.match(incomplete.stderr, /linux\/arm64/u);
});
