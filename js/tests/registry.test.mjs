import assert from 'node:assert/strict';
import test from 'node:test';

const packages = ['example/meta-ontology-rust', 'example/meta-ontology-js'];
const chart = 'example/charts/meta-ontology';

test('registry preflight and public verification include both images and the chart', async (t) => {
  const args = process.argv;
  const repository = process.env.GITHUB_REPOSITORY;
  process.env.GITHUB_REPOSITORY = 'example/meta-ontology';
  t.after(() => {
    process.argv = args;
    if (repository === undefined) delete process.env.GITHUB_REPOSITORY;
    else process.env.GITHUB_REPOSITORY = repository;
  });
  const scopes = [];
  const uploads = [];
  const cleanups = [];
  const manifests = [];
  t.mock.method(globalThis, 'fetch', async (url, options) => {
    if (url.pathname === '/token') {
      scopes.push(url.searchParams.get('scope'));
      return Response.json({ token: 'test-token' });
    }
    assert.equal(options.headers.Authorization, 'Bearer test-token');
    if (options.method === 'POST') {
      uploads.push(url.pathname);
      return new Response(null, {
        status: 202,
        headers: { Location: `${url.pathname}test-upload` },
      });
    }
    if (options.method === 'DELETE') {
      cleanups.push(url.pathname);
      return new Response(null, { status: 204 });
    }
    manifests.push(url.pathname);
    assert.match(options.headers.Accept, /application\/vnd\.oci\.image\.manifest\.v1\+json/);
    if (url.pathname === `/v2/${chart}/manifests/0.1.3`) {
      return Response.json({ schemaVersion: 2 });
    }
    return Response.json({
      schemaVersion: 2,
      manifests: ['amd64', 'arm64'].map((architecture) => ({
        platform: { os: 'linux', architecture },
      })),
    });
  });

  process.argv = [...args.slice(0, 2), 'push'];
  await import('../../scripts/verify-ghcr.mjs?push');
  process.argv = [...args.slice(0, 2), 'public', 'sha-fixture', '0.1.3'];
  await import('../../scripts/verify-ghcr.mjs?public');

  assert.deepEqual(scopes, [
    ...[...packages, chart].map((name) => `repository:${name}:pull,push`),
    ...[...packages, chart].map((name) => `repository:${name}:pull`),
  ]);
  assert.deepEqual(
    uploads,
    [...packages, chart].map((name) => `/v2/${name}/blobs/uploads/`),
  );
  assert.deepEqual(
    cleanups,
    uploads.map((path) => `${path}test-upload`),
  );
  assert.deepEqual(manifests, [
    ...packages.map((name) => `/v2/${name}/manifests/sha-fixture`),
    `/v2/${chart}/manifests/0.1.3`,
  ]);
});
