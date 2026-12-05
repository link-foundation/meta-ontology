// Feed a replayed grounded relationship to Relative Meta Logic, then store
// and recover RML's probabilistic conclusion as a typed grounded document.
import assert from 'node:assert/strict';
import { resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

import { loadKernel } from '../../js/src/kernel.mjs';
import { DEFAULT_BIN, runNative } from '../../js/tests/parity.mjs';
import { groundDocument, groundedEngineInputs, readGroundDocument } from './engines.mjs';

export function runRelativeMetaLogic(run, evaluate) {
  const { root, alias, link } = groundedEngineInputs(run);
  for (const { class: key } of [root, alias, link]) assert.match(key, /^[a-f0-9]{64}$/u);
  const statement = (key) => `(class-${key} = true)`;
  const source = [
    '(valence: 2)',
    `(${statement(root.class)} has probability 1)`,
    `(${statement(link.class)} has probability 0)`,
    `(? ${statement(alias.class)})`,
    `(? ${statement(link.class)})`,
  ].join('\n');
  const evaluation = evaluate(source);
  assert.deepEqual(evaluation.diagnostics, []);
  assert.deepEqual(evaluation.results, [1, 0]);

  const document = {
    kind: 'relative-meta-logic-observation',
    context: root.query.context,
    package: root.query.package,
    receipt: root.receipt.digest,
    observations: [
      { class: alias.class, probability: evaluation.results[0] },
      { class: link.class, probability: evaluation.results[1] },
    ],
  };
  const encoded = groundDocument(run, document);
  const decoded = readGroundDocument(run, encoded.network, encoded.entry);
  assert.deepEqual(decoded, document);
  return decoded;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [, , rmlModule, backend = DEFAULT_BIN] = process.argv;
  if (!rmlModule) throw new Error('pass the path to the Relative Meta Logic rml-links.mjs module');
  const { evaluate } = await import(pathToFileURL(resolve(rmlModule)));
  const run = backend === '--wasm'
    ? (await loadKernel()).run
    : (request) => runNative(backend, [request])[0];
  const result = runRelativeMetaLogic(run, evaluate);
  console.log(JSON.stringify(result, null, 2));
}
