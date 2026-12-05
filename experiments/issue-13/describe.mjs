// Let each foundation carry and recover the same catalog of every foundation.
import assert from 'node:assert/strict';

import { foundationCases } from '../../examples/grounded/requests.mjs';
import { DEFAULT_BIN, runNative } from '../../js/tests/parity.mjs';

const binary = process.argv[2] ?? DEFAULT_BIN;
const run = (request) => {
  const [result] = runNative(binary, [{ command: 'grounded', ...request }]);
  assert.equal(result.ok, true, JSON.stringify(result));
  return result;
};
const cases = foundationCases();
const describe = ({ name, source, anchor }) => {
  const targets = source.trim().split('\n').map((line) => line.split(':')[0]);
  const inspected = run({ network: source, targets });
  return { name, anchor, occurrences: inspected.targets.map(({ name: id, poles }) => [id, ...poles]) };
};
const document = cases.map(describe);
const encoded = run({ operation: 'encode-document', document });
const results = cases.map(({ name, source, anchor }) => {
  const merged = run({
    operation: 'merge',
    inputs: [
      { name: 'host', text: source },
      { name: 'descriptions', text: encoded.network },
    ],
    alignments: [{
      name: 'describes',
      role: ['descriptions', 'type'],
      left: ['host', anchor],
      right: ['descriptions', encoded.entry],
    }],
  });
  const decoded = run({ operation: 'decode-document', network: merged.network,
    entry: `descriptions::${encoded.entry}` });
  assert.deepEqual(decoded.document, document);
  return { host: name, recovered: decoded.document.length, document: encoded.links, total: merged.links };
});
console.table(results);
