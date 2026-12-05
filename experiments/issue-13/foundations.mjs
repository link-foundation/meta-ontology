// Run the same kernel rule over each candidate and count stored duplets.
import assert from 'node:assert/strict';

import { foundationCases } from '../../examples/grounded/requests.mjs';
import { DEFAULT_BIN, runNative } from '../../js/tests/parity.mjs';

const binary = process.argv[2] ?? DEFAULT_BIN;
const cases = foundationCases();
const rows = [];
for (const { name, source, anchor, request } of cases) {
  const [basis, full, proof] = runNative(binary, [
    { command: 'grounded', network: source, targets: [anchor] },
    { command: 'grounded', network: request.network },
    request,
  ]);
  assert.equal(basis.ok, true, JSON.stringify({ name, basis }));
  assert.equal(full.ok, true, JSON.stringify({ name, full }));
  assert.equal(proof.verdict, 'PROVED', JSON.stringify({ name, proof }));
  assert.equal(proof.receipt.steps.length, 1, name);
  const [replay] = runNative(binary, [{ ...request, operation: 'verify', receipt: proof.receipt }]);
  assert.equal(replay.status, 'VALID', JSON.stringify({ name, replay }));
  rows.push({
    foundation: name,
    basis: basis.links,
    grounded: basis.grounded_links,
    forms: basis.grounded_classes,
    reachable: basis.targets[0].canonical.length,
    program: full.links - basis.links,
    total: full.links,
    proof: proof.verdict,
    replay: replay.status,
  });
}
console.table(rows);

const inputs = cases.map(({ name, request }) => ({ name, text: request.network }));
const union = { command: 'grounded', operation: 'merge' };
const [merged, permuted] = runNative(binary, [
  { ...union, inputs },
  { ...union, inputs: [...inputs].reverse() },
]);
assert.equal(merged.ok, true, JSON.stringify(merged));
assert.deepEqual(merged, permuted);
assert.equal(merged.links, rows.reduce((total, row) => total + row.total, 0));
assert.equal(merged.provenance.length, merged.links);

const scopedRequests = cases.map(({ name, request }, index) => {
  const neighbor = cases[(index + 1) % cases.length];
  const qualify = (field) => `${name}::${request[field]}`;
  return {
    ...request,
    network: merged.network,
    root: qualify('root'),
    body: qualify('body'),
    context: qualify('context'),
    grammar: qualify('grammar'),
    package: qualify('package'),
    goal: qualify('goal'),
    against: `${neighbor.name}::${neighbor.request.goal}`,
  };
});
const proofs = runNative(binary, scopedRequests);
const replays = runNative(binary, scopedRequests.map((request, index) => ({
  ...request, operation: 'verify', receipt: proofs[index].receipt,
})));
for (const [index, { name }] of cases.entries()) {
  assert.equal(proofs[index].verdict, 'PROVED', JSON.stringify({ name, proof: proofs[index] }));
  assert.equal(replays[index].status, 'VALID', JSON.stringify({ name, replay: replays[index] }));
  assert.equal(replays[index].verdict, 'PROVED', name);
}
console.log(`${merged.links} merged duplets, ${proofs.length} isolated proofs and ${replays.length} valid replays`);
