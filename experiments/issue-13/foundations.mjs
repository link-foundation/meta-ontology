// Run the same kernel rule over each candidate and count stored duplets.
import assert from 'node:assert/strict';

import { foundationCases } from '../../examples/grounded/requests.mjs';
import { DEFAULT_BIN, runNative } from '../../js/parity.mjs';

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
