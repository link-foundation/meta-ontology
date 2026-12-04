import assert from 'node:assert/strict';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { parseArgs } from 'node:util';

import { loadKernel } from '../../js/src/kernel.mjs';
import { DEFAULT_BIN, runNative } from '../../js/tests/parity.mjs';
import { corpus } from './corpus.mjs';
import { checkMappings, checkModels, interpretation } from './evaluate.mjs';
import { inspect, readFragment } from './protocol.mjs';

const { values: options } = parseArgs({ options: {
  bin: { type: 'string', default: DEFAULT_BIN },
  wasm: { type: 'string' },
  'native-only': { type: 'boolean' },
  out: { type: 'string' },
} });

const hosts = [['native', (request) => runNative(options.bin, [request])[0]]];
if (!options['native-only']) {
  const wasm = await loadKernel(options.wasm);
  hosts.push(['wasm', (request) => wasm.run(request)]);
}

const spec = corpus();
const inspectRequest = { command: 'grounded' };
const rename = (network, substitution) => network.replace(/[^\s:]+/gu, substitution);
const law = (data, theory, id) => data.theories.find((t) => t.id === theory).laws.find((entry) => entry.id === id);
const interpreted = (theory, id) => interpretation(theory, theory.models.get(id));
const { theories: expected, ...metadata } = readFragment(spec);
const projection = (runtime, frame, value) => frame.map((pole) => runtime.cell(pole, [value]));

function oneTheory(data, id) {
  const theory = data.theories.find((entry) => entry.id === id);
  return {
    ...data, theories: [theory], mappings: [],
    sorts: data.sorts.filter((sort) => theory.sorts.includes(sort.id)),
    symbols: data.symbols.filter((symbol) => theory.symbols.includes(symbol.id)),
    expressions: data.expressions.filter((entry) => entry.theories.includes(id))
      .map((entry) => ({ ...entry, theories: [id] })),
  };
}

function checkBaseline(run) {
  const network = readFileSync(new URL('../grounded/replaceable-anchor.lino', import.meta.url), 'utf8')
    .replace('anchor: first-form second-form', 'anchor: anchor anchor')
    .replace('conclusions: derived-pattern anchor', 'conclusions: root-pair anchor') +
    'other: other other\nroot-lit: literal-tag anchor\nother-lit: literal-tag other\n' +
    'arg-pair: root-lit other-lit\nroot-pair: pair-tag arg-pair\n';
  const base = { ...inspectRequest, identity: 'semantic', root: 'anchor', body: 'first-form', context: 'context',
    grammar: 'grammar-1', package: 'package' };
  const declared = network + 'pair-of-roots: anchor other\n';
  const inspection = run({ ...inspectRequest, identity: 'semantic', network: declared, targets: ['anchor', 'other', 'pair-of-roots'] });
  const classes = Object.entries(inspection.projection.classes);
  const classOf = (name) => classes.find(([, entry]) => entry.occurrences.some((item) => item.name === name));
  const [r, rValue] = classOf('anchor');
  const [x, xValue] = classOf('pair-of-roots');
  assert.equal(classOf('other')[0], r);
  assert.notEqual(r, x);
  assert.deepEqual(xValue.poles, rValue.poles);
  assert.deepEqual(rValue.poles, [r, r]);
  const proof = { ...base, operation: 'prove', network: declared, goal: 'pair-of-roots', against: 'anchor' };
  const stored = run(proof);
  assert.equal(stored.verdict, 'PROVED');
  const { goal, ...withoutGoal } = proof;
  const generated = run({ ...withoutGoal, network });
  assert.equal(generated.verdict, 'UNKNOWN');
  assert.deepEqual(generated.fact_classes, stored.fact_classes);
  assert.ok(generated.fact_classes.includes(x));
  assert.equal(generated.receipt.steps.length, 1);
  assert.equal(run({ ...proof, operation: 'verify', receipt: stored.receipt }).status, 'VALID');
  return { root: r, pair: x, poles: rValue.poles, generated: x, receipt: 'VALID' };
}

function verify(run) {
  const request = (operation, payload) => {
    const result = run({ ...inspectRequest, operation, ...payload });
    assert.equal(result.ok, true, JSON.stringify(result));
    return result;
  };
  const encode = (document) => {
    const { network, entry, links } = request('encode-document', { document });
    assert.equal(network.trimEnd().split('\n').length, links);
    assert.ok(network.trim().split('\n').every((line) => /^\S+: \S+ \S+$/u.test(line)));
    return { network, entry, links };
  };
  const decode = ({ network, entry }) => request('decode-document', { network, entry }).document;
  const carrier = encode(spec);
  const recover = (data) => readFragment(decode(encode(data)));
  const recovered = decode(carrier);
  assert.deepEqual(recovered, spec);
  const decoded = readFragment(recovered);
  const baseline = checkBaseline(run); // OI01
  const S = inspect(decoded, 1, 1);
  const M = inspect(decoded, 2, 2);
  assert.deepEqual(decoded.theories, expected); // OI02

  // OI03. Independently spell out the canonical binder ordinals, the guard
  // and both directions of equality, rather than deriving the expected AST.
  const x = ['var', 1];
  const y = ['var', 0];
  const invoke = (symbol, ...args) => ['call', symbol, args];
  const guarded = ['forall', [1, 1], ['implies', ['and', invoke(7, x), invoke(7, y)], ['iff',
    ['eq', x, y], ['and', ['eq', invoke(1, x), invoke(1, y)], ['eq', invoke(2, x), invoke(2, y)]]]]];
  assert.deepEqual(M.laws.get(5).ast, guarded);
  assert.deepEqual(M.laws.get(5).depends, [3, 4]);
  assert.equal(M.laws.get(5).status, 'external-theorem');
  assert.equal(M.laws.get(3).status, 'assumption');
  assert.equal(M.laws.get(4).status, 'assumption');
  const shapeMutation = structuredClone(spec);
  const fnd = law(shapeMutation, 2, 5);
  fnd.ast[2] = fnd.ast[2][2]; // Remove both Grounded premises.
  assert.notDeepEqual(inspect(recover(shapeMutation), 2, 2).laws.get(5).ast, guarded);
  const missingPremise = structuredClone(spec);
  const incomplete = law(missingPremise, 2, 5);
  incomplete.ast[2][1] = incomplete.ast[2][1][1]; // Remove Grounded(y) only.
  assert.notDeepEqual(inspect(recover(missingPremise), 2, 2).laws.get(5).ast, guarded);

  const modelS = interpreted(S, 1);
  const modelM = interpreted(M, 1);
  const R = modelS.cell(5, []);
  const X = modelS.evaluate(S.shared.get(1).ast);
  const rM = modelM.cell(5, []);
  assert.notEqual(R, X); // OI04
  assert.deepEqual(projection(modelS, S.frame, X), [R, R]);
  assert.deepEqual(projection(modelS, S.frame, R), [R, R]);
  assert.deepEqual(S.models.get(1).occurrences.map(({ id, value, poles }) => [id, value, poles]),
    [[1, R, [1, 1]], [2, R, [2, 2]], [3, X, [1, 2]]]);
  assert.equal(modelS.evaluate(['forall', [1, 1], guarded[2][2]]), false);
  assert.equal(modelM.evaluate(M.shared.get(1).ast), rM); // OI05
  assert.deepEqual(M.models.get(1).domains[0].values, [rM]);
  const rootOccurrences = M.models.get(1).occurrences.map(({ id, value, poles }) => [id, value, poles]);
  assert.deepEqual(rootOccurrences, [[1, rM, [1, 1]], [2, rM, [2, 2]]]);
  assert.equal(M.laws.get(9).status, 'assumption');
  assert.equal(M.laws.get(10).status, 'consequence');
  const five = interpreted(M, 2);
  const poles = M.models.get(2).domains[0].values.map((value) => projection(five, M.frame, value));
  assert.deepEqual(poles, [[1, 1], [2, 1], [1, 3], [2, 3], [3, 2]]); // OI06
  assert.deepEqual(decoded.provenance.filter(([path]) => path === '2/2/occurrence').map(([, , , label]) => label),
    ['R', 'O', 'C', 'L', 'U']);
  assert.equal(new Set(poles.map(String)).size, 5);
  assert.equal(five.cell(4, [1, 2]), false);

  // A finite countermodel to weakening FND-13: adjoin an ungrounded
  // duplicate of the root's projected poles and leave the grounded laws intact.
  for (const candidate of [shapeMutation, missingPremise]) {
    const model = candidate.theories[1].models[0];
    model.domains.find(({ id }) => id === 1).values.push(2);
    const addRow = (id, ...rows) => model.tables.find((table) => table.id === id).rows.push(...rows);
    addRow(1, [2, 1]);
    addRow(2, [2, 1]);
    addRow(4, [1, 2, false], [2, 1, false], [2, 2, false]);
    addRow(7, [2, false]);
    addRow(11, [2, 1]);
    addRow(14, [2, false]);
    const theory = inspect(recover(candidate), 2, 2);
    const runtime = interpreted(theory, 1);
    assert.equal(modelS.cell(6, [2]), true);
    assert.equal(runtime.cell(7, [2]), false);
    assert.equal(runtime.evaluate(guarded), true);
    assert.equal(runtime.evaluate(theory.laws.get(5).ast), false);
  }

  // OI07. Alpha rename the binders and every reference. Then use the left
  // variable twice in one well-typed pole comparison and change the order.
  const alpha = structuredClone(spec);
  const renameBinder = (node) => {
    if (Array.isArray(node)) {
      if (node[0] === 'var') node[1] += 100;
      else node.forEach(renameBinder);
    } else if (node && Object.hasOwn(node, 'sort')) {
      node.id += 100;
    }
  };
  renameBinder(law(alpha, 2, 5).ast);
  assert.deepEqual(inspect(recover(alpha), 2, 2).laws.get(5).ast, guarded);
  const repeated = structuredClone(spec);
  law(repeated, 2, 5).ast[2][2][2][2][2][2][0] = ['var', 0];
  assert.notDeepEqual(inspect(recover(repeated), 2, 2).laws.get(5).ast, guarded);
  const swapped = structuredClone(spec);
  swapped.theories[1].frame.reverse();
  const reversed = inspect(recover(swapped), 2, 2);
  assert.deepEqual(projection(interpreted(reversed, 2), reversed.frame, 4), [3, 2]);
  const escaped = structuredClone(spec);
  law(escaped, 2, 5).ast[1].pop();
  assert.throws(() => recover(escaped), /unbound variable/u);

  assert.equal(S.laws.get(8).ast[0], 'neq'); // OI08
  assert.equal(M.laws.get(11).ast[0], 'eq');
  assert.deepEqual(S.laws.get(8).ast.slice(1), M.laws.get(11).ast.slice(1));
  assert.notDeepEqual(S.laws.get(11).ast, M.laws.get(11).ast);
  assert.equal(M.laws.get(8).status, 'assumption');
  assert.ok([...S.laws.values()].every(({ context }) => context === 1));
  assert.ok([...M.laws.values()].every(({ context }) => context === 2));
  assert.deepEqual(S.shared.get(1), M.shared.get(1)); // OI09
  const groundLabels = decoded.provenance.filter(([path, , , label]) => path === 'symbol' && label === 'Grounded');
  assert.deepEqual(groundLabels, [['symbol', 6, 1, 'Grounded'], ['symbol', 7, 2, 'Grounded']]);
  assert.equal(S.symbols.has(7), false);
  assert.equal(M.symbols.has(6), false);
  assert.notEqual(modelS.evaluate(S.shared.get(1).ast), modelM.evaluate(M.shared.get(1).ast));

  const alias = structuredClone(spec);
  for (const rows of [alias.theories, alias.symbols, alias.sorts, alias.mappings, ...alias.theories.map((t) => t.laws)]) {
    rows.reverse();
    for (const row of rows) row.label = `renamed-${row.id}`;
  }
  alias.notes = 'non-authoritative prose';
  const renamed = recover(alias);
  assert.deepEqual(renamed.theories, decoded.theories); // OI10
  assert.deepEqual(renamed.mappings, decoded.mappings);
  assert.deepEqual(renamed.sources, decoded.sources);
  assert.deepEqual(renamed.provenance.map((row) => row.slice(0, 3)), decoded.provenance.map((row) => row.slice(0, 3)));
  const address = (name) => `renamed-${name}`;
  const reordered = rename(carrier.network, address).trimEnd().split('\n').reverse().join('\n') + '\n';
  assert.deepEqual(readFragment(decode({ network: reordered, entry: address(carrier.entry) })), decoded);

  assert.throws(() => inspect(decoded, 1, 2), /foreign inspection context/u); // OI11
  const foreign = structuredClone(spec);
  law(foreign, 1, 8).context = 2;
  assert.throws(() => recover(foreign), /foreign law context/u);
  const unresolved = structuredClone(spec);
  law(unresolved, 1, 8).ast[2][1] = 7; // Grounded from M is outside S.
  assert.throws(() => recover(unresolved), /unresolved admitted symbol/u);
  const foreignDependency = structuredClone(spec);
  law(foreignDependency, 1, 8).depends = [999];
  assert.throws(() => recover(foreignDependency), /unresolved local law dependency/u);

  const mappings = checkMappings(decoded);
  for (const { claims } of mappings) {
    for (const { holds, verified } of claims) assert.equal(verified, holds);
  }
  const [h, g] = mappings;
  assert.deepEqual(h.claims.map(({ verified }) => verified), [true, true, true, false, true, false, false, false]); // OI12
  assert.deepEqual(h.claims[6].counterexample, { distinctInputs: [1, 2], commonImage: 1 });
  assert.deepEqual(h.claims[3].counterexample, { args: [2], mappedArgs: [1], sourceValue: false, mappedValue: false, targetValue: true });
  assert.deepEqual(g.claims.map(({ verified }) => verified), [true, true, false, true, true, true, true, true]); // OI13
  assert.deepEqual(g.claims[2].counterexample, { args: [1, 1], mappedArgs: [1, 1], sourceValue: 1, mappedValue: 1, targetValue: 2 });

  // OI14. Compare independently decoded formal and provenance records after
  // export/reimport; also transport two standalone editions through native merge.
  assert.deepEqual(decoded, { ...metadata, theories: expected });
  assert.deepEqual(recover(decode(carrier)), decoded);
  const inputs = [1, 2].map((id) => {
    const data = oneTheory(spec, id);
    const result = encode(data);
    assert.deepEqual(readFragment(decode(result)), readFragment(data));
    return { id, ...result };
  });
  const merged = request('merge', { inputs: inputs.map(({ id, network }) => ({ name: `source-${id}`, text: network })) });
  for (const { id, entry } of inputs) {
    const original = merged.provenance.find((row) => row.source === `source-${id}` && row.original === entry);
    assert.ok(original);
    const standalone = readFragment(decode({ network: merged.network, entry: original.name }));
    assert.deepEqual(standalone, readFragment(oneTheory(spec, id)));
  }

  const meta = inspect(decoded, 3, 3); // OI15
  const arities = Object.fromEntries(meta.grammar.map(([role, symbol]) => {
    const { ast } = [...meta.laws.values()].find(({ ast }) => ast[0] === 'and' && ast[1][1][2][0][1] === symbol);
    return [role, { slots: ast[1][2][2], exact: ast[2][0] === 'call' }];
  }));
  assert.deepEqual(Object.fromEntries(Object.entries(arities).map(([role, { slots }]) => [role, slots])),
    { and: 2, call: 2, eq: 2, forall: 2, iff: 2, implies: 2, lt: 2, nat: 2, neq: 2, not: 1, or: 2, use: 1, var: 1 });
  assert.deepEqual(Object.keys(arities).filter((role) => !arities[role].exact), ['and', 'or']);
  assert.deepEqual([...meta.laws.values()].slice(0, 3).map(({ ast }) => ast[2][0]), ['iff', 'implies', 'iff']);

  const models = checkModels(decoded);
  for (const model of models) assert.ok(model.laws.every(({ holds }) => holds));
  return { carrier, report: { baseline, links: carrier.links, models, poles, rootOccurrences, mappings, arities } };
}

const results = hosts.map(([name, run]) => [name, verify(run)]);
const { report, carrier } = results[0][1];
for (const [, result] of results.slice(1)) assert.deepEqual(result, results[0][1]); // OI16 transport parity
if (options.out) {
  mkdirSync(options.out, { recursive: true });
  writeFileSync(join(options.out, 'theories.lino'), carrier.network);
  writeFileSync(join(options.out, 'entry.json'), JSON.stringify({ entry: carrier.entry }) + '\n');
}
const checks = Array.from({ length: options['native-only'] ? 15 : 16 }, (_, i) => `OI${String(i + 1).padStart(2, '0')}`);
console.log(JSON.stringify({ protocol: spec.protocol, hosts: hosts.map(([name]) => name), checks, ...report }, null, 2));
