import { test } from 'node:test';
import assert from 'node:assert/strict';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

import { loadKernel } from '../kernel.mjs';
import { loadSpecs } from '../networks.mjs';
import { runConformance } from '../conformance.mjs';

const root = path.join(path.dirname(fileURLToPath(import.meta.url)), '..', '..');
const kernel = await loadKernel();

test('version reports the api', () => {
  const r = kernel.run({ command: 'version' });
  assert.equal(r.ok, true);
  assert.equal(r.api, '1');
  assert.equal(r.kernel, '1.0.0');
});

test('structural hash is content-addressed and matches the Rust kernel', () => {
  const r = kernel.run({ command: 'hash', network: 'a: a a\n' });
  assert.equal(r.hash, '132b74a1b6d10aad729311638617222252b2e011746b549f2fdb4cfb3b2f243a');
  const bootstrap = loadSpecs([path.join(root, 'networks', 'kernel', 'bootstrap.lino')]);
  const once = kernel.run({ command: 'hash', network: bootstrap });
  const twice = kernel.run({ command: 'hash', network: bootstrap });
  assert.equal(once.hash, twice.hash);
  assert.equal(once.hash.length, 64);
});

test('rendering into another language base is lossless', () => {
  const r = kernel.run({
    command: 'render',
    network: 'type: type type\nclass: type class\n',
    lexicon: loadSpecs([path.join(root, 'networks', 'lexicon', 'ru.lino')]),
    base: 'ru',
  });
  assert.equal(r.lino, 'тип: тип тип\nкласс: тип класс\n');
  assert.equal(r.lossless, true);
  assert.equal(r.complete, true);
});

test('merge isolates conflicting foundations with provenance', () => {
  const r = kernel.run({
    command: 'merge',
    inputs: [
      { name: 'zfc', text: 'regularity: axiom regularity\n' },
      { name: 'afa', text: 'anti-foundation: axiom anti-foundation\n' },
    ],
    policy: 'exclusive: regularity anti-foundation\n',
  });
  assert.equal(r.conflicts.length, 1);
  assert.match(r.lino, /zfc\.regularity: axiom zfc\.regularity/u);
  assert.match(r.lino, /provenance: \(afa\.anti-foundation: axiom afa\.anti-foundation\) afa/u);
});

test('paradoxes and undecidable goals return explicit values', () => {
  const liar = 'liar-a: rule liar-a\nliar-a: (liar: true liar) (not (liar: true liar))\nliar-b: rule liar-b\nliar-b: (not (liar: true liar)) (liar: true liar)\n';
  assert.equal(kernel.run({ command: 'value', network: liar, goal: 'liar: true liar' }).value, 'neither');
  assert.equal(kernel.run({ command: 'value', network: `${liar}liar: true liar\n`, goal: 'liar: true liar' }).value, 'both');
  const bounded = kernel.run({
    command: 'prove',
    network: 'succ: rule succ\nsucc: (nat $n) (nat (s $n))\n(nat zero)\n',
    goal: 'halts: machine halts',
    max_facts: 3,
    max_depth: 64,
  });
  assert.equal(bounded.verdict, 'unknown');
  assert.equal(bounded.reason, 'resource-bound');
});

test('errors are reported, never thrown', () => {
  assert.equal(kernel.run({ command: 'nope' }).ok, false);
  assert.equal(JSON.parse(kernel.runJson('not json')).ok, false);
  assert.equal(kernel.run({ command: 'hash', network: 'a: b: c\n' }).ok, false);
});

test('the whole conformance corpus passes in JS', async () => {
  const { ok, results } = await runConformance({ suites: [], networks: [] });
  const failed = results.filter((r) => !(r.response.ok && r.response.all_passed));
  assert.deepEqual(failed.map((r) => `${r.suite}: ${r.response.summary ?? r.response.error}`), []);
  assert.equal(ok, true);
  assert.ok(results.length >= 9);
});
