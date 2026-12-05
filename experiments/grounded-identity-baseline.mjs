import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import { DEFAULT_BIN, runNative } from '../js/tests/parity.mjs';

const network = readFileSync(new URL('../examples/grounded/type-anchor.lino', import.meta.url), 'utf8')
  + '\nanother-root: another-root another-root\n';
const prove = { command: 'grounded', operation: 'prove', network, root: 'type',
  body: 'forward-link', context: 'context-direct', package: 'input-package' };
const [inspection, original, alternate] = runNative(process.argv[2] ?? DEFAULT_BIN, [
  { command: 'grounded', network, compare: ['type', 'another-root'] },
  { ...prove, relation: ['meaning-binding', 'type'] },
  { ...prove, relation: ['meaning-binding', 'another-root'] },
]);
const evidence = {
  links: inspection.links,
  groundedClasses: inspection.grounded_classes,
  comparison: inspection.comparison,
  relationStatuses: [original.relation_status, alternate.relation_status],
};
console.log(JSON.stringify(evidence, null, 2));
assert.equal(evidence.links, 104);
assert.equal(evidence.groundedClasses, 103);
assert.equal(evidence.comparison.occurrence, false);
assert.equal(evidence.comparison.grounded, true);
assert.deepEqual(evidence.relationStatuses, ['BOUND', 'UNBOUND']);
