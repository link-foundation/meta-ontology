// Translate a supported program through a duplet representation of its typed AST.
// Pass the path to the entry point of @link-foundation/universal-translator.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

import { DEFAULT_BIN, runNative } from '../../js/tests/parity.mjs';

const translatorPath = process.argv[2];
if (!translatorPath) {
  throw new Error('Usage: node examples/grounded/translate.mjs PATH_TO_TRANSLATOR_ENTRY [META_ONTOLOGY_BIN]');
}
const { createTranslator } = await import(pathToFileURL(path.resolve(translatorPath)).href);
const translator = createTranslator();
const binary = process.argv[3] ?? DEFAULT_BIN;
const source = readFileSync(new URL('double.js', import.meta.url), 'utf8');
const target = 'python';
const ast = JSON.parse(JSON.stringify(translator.toMeta(source, 'javascript')));
assert.deepEqual(ast, JSON.parse(readFileSync(new URL('double.meta.json', import.meta.url), 'utf8')));
const [encoded] = runNative(binary, [{ command: 'grounded', operation: 'encode-document', document: ast }]);
assert.equal(encoded.ok, true, JSON.stringify(encoded));
const [decoded] = runNative(binary, [{ command: 'grounded', operation: 'decode-document',
  network: encoded.network, entry: encoded.entry }]);
assert.deepEqual(decoded.document, ast);
const translated = translator.fromMeta(decoded.document, target, { from: 'javascript' });
assert.equal(translated, translator.fromMeta(ast, target, { from: 'javascript' }));

function stdout(executable, args) {
  const result = spawnSync(executable, args, { encoding: 'utf8' });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  return result.stdout;
}

const original = stdout(process.execPath, ['-e', source]);
assert.equal(original.trim(), '42');
assert.equal(stdout('python3', ['-c', translated]), original);
console.log(JSON.stringify({ source: 'javascript', target, links: encoded.links, stdout: original.trim() }));
