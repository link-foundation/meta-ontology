import assert from 'node:assert/strict';
import test from 'node:test';

import {
  foundationCases,
  groundingDiagnostics,
  groundingRequests,
  mergedProofRequests,
  mergeRequest,
  semanticRequests,
} from '../../examples/grounded/requests.mjs';
import { runEngines } from '../../examples/grounded/engines.mjs';
import { loadKernel } from '../src/kernel.mjs';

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
    const decoded = kernel.run({
      command: 'grounded',
      operation: 'decode-document',
      network: packed.network,
      entry: packed.entry,
    });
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

test('semantic execution shares finite classes and replays only the admitted scope', async () => {
  const kernel = await loadKernel();
  const requests = semanticRequests();
  const [
    inspect,
    original,
    alternate,
    occurrence,
    mirror,
    memberships,
    limit,
    cyclic,
    merged,
    admitted,
    foreign,
  ] = requests.map((request) => kernel.run(request));
  assert.equal(inspect.links, 104);
  assert.equal(inspect.grounded_classes, 103);
  assert.equal(inspect.comparison.occurrence, false);
  assert.equal(inspect.comparison.grounded, true);
  assert.equal(original.relation_status, 'BOUND');
  assert.equal(occurrence.relation_status, 'UNBOUND');
  assert.deepEqual(alternate, original);
  assert.deepEqual(mirror, original);
  assert.equal(memberships.objects.length, 3);
  assert.equal(limit.status, 'RESOURCE_LIMIT');
  assert.equal(cyclic.status, 'UNGROUNDED_VALUE');
  assert.equal(merged.links, 207);
  assert.equal(merged.grounded_classes, 103);
  assert.deepEqual(merged.projection.classes[original.objects[0].class].occurrences, [
    { source: 'a', ordinal: 0, name: 'a::type', original: 'type' },
    { source: 'b', ordinal: 103, name: 'b::another-root', original: 'another-root' },
    { source: 'b', ordinal: 0, name: 'b::type', original: 'type' },
  ]);
  assert.deepEqual(admitted.objects, original.objects);
  assert.equal(foreign.status, 'INVALID_PROGRAM');
  const replay = { ...requests[1], operation: 'verify', receipt: original.receipt };
  assert.equal(kernel.run(replay).status, 'VALID');
  assert.equal(kernel.run({ ...replay, identity: 'occurrence' }).status, 'INVALID_PROOF');
  replay.receipt.steps[0].binding = {};
  assert.equal(kernel.run(replay).status, 'INVALID_PROOF');
});

test('one WASM graph supplies the same admitted inputs to five evaluation conventions', async () => {
  const kernel = await loadKernel();
  const { results } = runEngines(kernel.run);
  assert.deepEqual(Object.keys(results), ['lambda', 'ski', 'iota', 'substitution', 'markov']);
  assert.equal(new Set(Object.values(results)).size, 1);
});
