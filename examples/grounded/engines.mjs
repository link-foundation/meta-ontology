// One occurrence graph carries application data and five engine descriptions.
// The host chooses each evaluation convention and passes admitted class values.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

import { DEFAULT_BIN, runNative } from '../../js/tests/parity.mjs';

const theory = readFileSync(new URL('type-anchor.lino', import.meta.url), 'utf8');
const app = (f, x) => ['apply', f, x];
const lambda = (v, body) => ['lambda', v, body];
const iota = 'ι';
const first = '$first';
const second = '$second';

const descriptions = {
  lambda: lambda(first, lambda(second, first)),
  ski: app(app('S', app('K', 'K')), 'I'),
  iota: app(iota, app(iota, app(iota, iota))),
  substitution: { from: ['choose', first, second], to: first },
  markov: [
    ...Array.from('0123456789abcdef', (digit) => [`${digit}!`, '!', false]),
    ['#!', '', true],
  ],
};

function substitute(term, variable, value) {
  if (!Array.isArray(term)) return term === variable ? value : term;
  const [op, left, right] = term;
  if (op === 'lambda') {
    // Beta substitution here receives a closed class value.
    return variable === left ? term : lambda(left, substitute(right, variable, value));
  }
  return app(substitute(left, variable, value), substitute(right, variable, value));
}

function beta(term) {
  if (term[0]?.[0] !== 'lambda') return undefined;
  const [[, variable, body], value] = term;
  if (Array.isArray(value)) return undefined;
  return { arity: 1, term: substitute(body, variable, value) };
}

function ski([head, a, b, c]) {
  if (head === 'K' && b !== undefined) return { arity: 2, term: a };
  if (head === 'S' && c !== undefined) return { arity: 3, term: app(app(a, c), app(b, c)) };
  if (head === 'I' && a !== undefined) return { arity: 1, term: a };
  return undefined;
}

function iotaRule(spine) {
  const [head, a] = spine;
  if (head === iota && a !== undefined) return { arity: 1, term: app(app(a, 'S'), 'K') };
  return ski(spine);
}

// Reduce the head of the application spine. The sample programs need only
// weak-head reduction and the expected final result is an opaque class atom.
function reduce(term, rewrite) {
  for (let steps = 0; steps < 128; steps++) {
    if (!Array.isArray(term)) return term;
    const args = [];
    let head = term;
    while (head[0] === 'apply') {
      args.unshift(head[2]);
      head = head[1];
    }
    const next = rewrite([head, ...args]);
    if (!next) throw new Error('example engine reached a stuck term');
    term = args.slice(next.arity).reduce(app, next.term);
  }
  throw new Error('example engine exceeded its reduction bound');
}

function rewriteString(rules, text) {
  for (let steps = 0; steps < 128; steps++) {
    const rule = rules.find(([from]) => text.includes(from));
    if (!rule) return text;
    const [from, to, terminal] = rule;
    text = text.replace(from, to);
    if (terminal) return text;
  }
  throw new Error('example Markov algorithm exceeded its rewrite bound');
}

const engines = {
  lambda: (expression, a, b) => reduce(app(app(expression, a), b), beta),
  ski: (expression, a, b) => reduce(app(app(expression, a), b), ski),
  iota: (expression, a, b) => reduce(app(app(expression, a), b), iotaRule),
  substitution: ({ from, to }, a, b) => {
    const values = ['choose', a, b];
    const bindings = new Map();
    for (const [i, term] of from.entries()) {
      if (term.startsWith('$')) {
        if (bindings.has(term)) assert.equal(values[i], bindings.get(term));
        bindings.set(term, values[i]);
      } else {
        assert.equal(term, values[i]);
      }
    }
    assert.ok(bindings.has(to));
    return bindings.get(to);
  },
  // The stored rules remove the second hex atom right to left, then remove
  // the delimiter and halt. The host only supplies the two input atoms.
  markov: (rules, a, b) => rewriteString(rules, `${a}#${b}!`),
};

export function groundDocument(run, document) {
  const result = run({ command: 'grounded', operation: 'encode-document', document });
  assert.equal(result.ok, true, JSON.stringify(result));
  return result;
}

export function readGroundDocument(run, network, entry) {
  const result = run({ command: 'grounded', operation: 'decode-document', network, entry });
  assert.equal(result.ok, true, JSON.stringify(result));
  return result.document;
}

export function groundedEngineInputs(run) {
  const encoded = groundDocument(run, descriptions);
  const merged = run({ command: 'grounded', operation: 'merge', inputs: [
    { name: 'data', text: theory + 'another-root: another-root another-root\n' },
    { name: 'engines', text: encoded.network },
  ] });
  assert.equal(merged.ok, true, JSON.stringify(merged));

  const request = { command: 'grounded', operation: 'prove', identity: 'semantic',
    network: merged.network, root: 'data::type', body: 'data::forward-link',
    context: 'data::context-direct', package: 'data::input-package' };
  const lookup = (subject) => {
    const query = { ...request, relation: ['data::meaning-binding', `data::${subject}`] };
    const proof = run(query);
    assert.equal(proof.relation_status, 'BOUND', JSON.stringify(proof));
    assert.equal(proof.objects.length, 1);
    const replay = run({ ...query, operation: 'verify', receipt: proof.receipt });
    assert.equal(replay.status, 'VALID');
    assert.deepEqual(replay.objects, proof.objects);
    return { class: proof.objects[0].class, query, receipt: proof.receipt };
  };
  return {
    programs: readGroundDocument(run, merged.network, `engines::${encoded.entry}`),
    root: lookup('type'),
    alias: lookup('another-root'),
    link: lookup('forward-link'),
    links: merged.links,
  };
}

export function runEngines(run) {
  const { programs, root, alias, link, links } = groundedEngineInputs(run);
  assert.notEqual(root.class, link.class);
  assert.equal(root.class, alias.class);
  const results = Object.fromEntries(Object.entries(engines).map(([name, execute]) => {
    const direct = execute(programs[name], root.class, link.class);
    assert.equal(direct, root.class, name);
    assert.equal(execute(programs[name], alias.class, link.class), direct, name);
    assert.equal(execute(programs[name], link.class, root.class), link.class, name);
    return [name, direct];
  }));
  return { links, results };
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const bin = process.argv[2] ?? DEFAULT_BIN;
  console.log(JSON.stringify(runEngines((request) => runNative(bin, [request])[0]), null, 2));
}
