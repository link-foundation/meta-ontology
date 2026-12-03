import assert from 'node:assert/strict';
import test from 'node:test';

import { foundationCases, groundingDiagnostics, groundingRequests, mergedProofRequests,
  mergeRequest } from '../../examples/grounded/requests.mjs';
import { loadKernel } from '../kernel.mjs';

test('grounded proofs run over replaceable foundations and replay in WebAssembly', async () => {
  const kernel = await loadKernel();
  for (const { name, source, anchor, request } of foundationCases()) {
    const inspected = kernel.run({ command: 'grounded', network: source, targets: [anchor] });
    assert.equal(inspected.ok, true, name);
    const proved = kernel.run(request);
    assert.equal(proved.verdict, 'PROVED', JSON.stringify({ name, proved }));
    const replay = kernel.run({ ...request, operation: 'verify', receipt: proved.receipt });
    assert.equal(replay.status, 'VALID', name);
    assert.equal(replay.verdict, 'PROVED', name);
  }
  const theory = groundingRequests().find((request) => request.package === 'input-package');
  const nativeRoles = kernel.run(theory);
  assert.equal(nativeRoles.verdict, 'PROVED');
  assert.equal(nativeRoles.receipt.steps.length, 2);
  assert.equal(kernel.run({ ...theory, max_rounds: 1 }).status, 'RESOURCE_LIMIT');

  const renamed = groundingRequests().find((request) => request.package === 'paquete');
  assert.equal(kernel.run(renamed).verdict, nativeRoles.verdict);
  const documents = groundingRequests().filter(({ operation }) => operation === 'encode-document');
  for (const request of documents) {
    const packed = kernel.run(request);
    const decoded = kernel.run({ command: 'grounded', operation: 'decode-document',
      network: packed.network, entry: packed.entry });
    assert.deepEqual(decoded.document, request.document);
  }
});

test('merged foundations run in their own context with shared access to provenance', async () => {
  const kernel = await loadKernel();
  const merged = kernel.run(mergeRequest());
  assert.equal(merged.ok, true, JSON.stringify(merged));
  assert.equal(merged.provenance.length, 51);
  assert.equal(merged.links, 53);
  assert.equal(typeof merged.alignments.candidate, 'string');
  for (const request of mergedProofRequests(merged.network)) {
    const proof = kernel.run(request);
    assert.equal(proof.verdict, 'PROVED', JSON.stringify(proof));
    const replay = kernel.run({ ...request, operation: 'verify', receipt: proof.receipt });
    assert.equal(replay.verdict, 'PROVED', JSON.stringify(replay));
  }
});

test('grounded diagnostics distinguish missing admission, malformed inputs and bounded search', async () => {
  const kernel = await loadKernel();
  for (const { request, expected } of groundingDiagnostics()) {
    const result = kernel.run(request);
    for (const [field, value] of Object.entries(expected)) {
      assert.equal(result[field], value, JSON.stringify(result));
    }
  }
});
