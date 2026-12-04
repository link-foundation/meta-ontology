// Compare the executable foundation registry with the descriptive semantics.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import { DEFAULT_BIN, runNative } from '../../js/tests/parity.mjs';

const read = (file) => readFileSync(new URL(`../../networks/${file}`, import.meta.url), 'utf8');
const operational = read('semantics/operational.lino');
const registry = read('kernel/foundation.lino');
const request = {
  command: 'derive',
  network: [
    { name: 'bootstrap', text: read('kernel/bootstrap.lino') },
    { name: 'operational', text: operational },
    { name: 'witness', text: 'a: p a\nr: rule ($x: p $x) ($x: q $x)\ns: rule ($x: q $x) ($x: t $x)\n' },
  ],
  foundations: registry,
};
const changed = '  default 1';
const description = {
  ...request,
  network: request.network.map((source) => source.name === 'operational'
    ? { ...source, text: operational.replace('  default 64', changed) }
    : source),
};
const bounded = { ...request, foundations: registry.replace('rounds 64', 'rounds 1') };
assert.notEqual(description.network[1].text, operational);
assert.notEqual(bounded.foundations, registry);
const [baseline, mutated, override] = runNative(process.argv[2] ?? DEFAULT_BIN, [request, description, bounded]);
const summary = ({ derived, rounds, stop }) => ({ derived, rounds, stop });
assert.deepEqual(summary(mutated), summary(baseline));
assert.equal(baseline.derived, 2);
assert.equal(baseline.stop, 'FixedPoint');
assert.equal(override.rounds, 1);
assert.match(override.stop, /^Bound /u);
console.log({ baseline: summary(baseline), description: summary(mutated), registry: summary(override) });
