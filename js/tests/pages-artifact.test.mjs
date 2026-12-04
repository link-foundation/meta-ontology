import assert from 'node:assert/strict';
import test from 'node:test';
import { waitForPagesArtifact } from '../../scripts/wait-for-pages-artifact.mjs';

const artifact = { id: 42, name: 'github-pages', expired: false };
const ok = (artifacts) => ({ ok: true, json: async () => ({ artifacts }) });
const options = { url: 'https://example.test/artifacts', token: 'test', artifactId: '42' };

test('Pages waits for the uploaded ID rather than a stale artifact with the same name', async () => {
  let calls = 0;
  let waits = 0;
  await waitForPagesArtifact({
    ...options,
    request: async () => ok(++calls === 3 ? [artifact] : [{ ...artifact, id: 41 }]),
    wait: async (ms) => {
      assert.equal(ms, 2000);
      waits += 1;
    },
  });
  assert.equal(calls, 3);
  assert.equal(waits, 2);
});

test('Pages metadata wait is bounded and ignores expired artifacts', async () => {
  let calls = 0;
  await assert.rejects(
    waitForPagesArtifact({
      ...options,
      attempts: 2,
      request: async () => {
        calls += 1;
        return ok([{ ...artifact, expired: true }]);
      },
      wait: async () => {},
    }),
    /still absent/,
  );
  assert.equal(calls, 2);
});

test('Pages reports permission failures without retrying', async () => {
  await assert.rejects(
    waitForPagesArtifact({
      ...options,
      request: async () => ({ ok: false, status: 403 }),
      wait: async () => {
        assert.fail('permission failures should stop immediately');
      },
    }),
    /HTTP 403/,
  );
});

test('Pages selects the unique artifact name for a rerun with older artifacts retained', async () => {
  const artifactName = 'github-pages-123-2';
  await waitForPagesArtifact({
    ...options,
    artifactName,
    attempts: 1,
    request: async () =>
      ok([
        { ...artifact, id: 41, name: 'github-pages-123-1' },
        { ...artifact, name: artifactName },
      ]),
  });
});
