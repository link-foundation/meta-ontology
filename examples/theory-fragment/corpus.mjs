// The authoring source for the three theory descriptions and their finite data.
// Numeric references are explicit addresses within a declared record category.
const link = 1;
const rank = 2;
const normalForm = 3;
const node = 4;
const count = 5;

const start = 1;
const finish = 2;
const form = 3;
const admitted = 4;
const root = 5;
const groundedS = 6;
const groundedM = 7;
const selfStart = 8;
const selfFinish = 9;
const height = 10;
const normalize = 11;
const compose = 12;
const fullSelfS = 13;
const fullSelfM = 14;

const s = 1;
const m = 2;
const protocol = 3;
const sharedForm = 1;
const R = 1;
const X = 2;
const O = 2;
const C = 3;
const L = 4;
const U = 5;

const prior = 1;
const lean = 2;
const issue = 3;
const guide = 4;

const call = (symbol, ...args) => ['call', symbol, args];
const v = (id) => ['var', id];
const nat = (sort, n) => ['nat', sort, n];
const eq = (a, b) => ['eq', a, b];
const neq = (a, b) => ['neq', a, b];
const and = (...items) => ['and', ...items];
const or = (...items) => ['or', ...items];
const not = (item) => ['not', item];
const implies = (a, b) => ['implies', a, b];
const iff = (a, b) => ['iff', a, b];
const all = (sort, binders, body) => ['forall', binders.map((id) => ({ id, sort })), body];
const a = v(0);
const b = v(1);
const r = call(root);
const f = ['use', sharedForm];
const pair = call(form, a, b);
const grounds = (symbol) => and(call(symbol, a), call(symbol, b));
const samePoles = and(eq(call(start, a), call(start, b)), eq(call(finish, a), call(finish, b)));
const projection = (pole, arg) => all(link, [0, 1], implies(call(admitted, a, b), eq(call(pole, pair), arg)));
const symbol = (id, label, args, result, source, when) =>
  ({ id, label, args, result, source, ...(when === undefined ? {} : { when }) });
const law = (context, id, label, status, ast, source, depends = []) =>
  ({ id, label, context, status, ast, source, depends });
const common = (theory, source) => [
  law(theory, 1, 'first projection of an admitted pair', 'axiom', projection(start, a), source),
  law(theory, 2, 'second projection of an admitted pair', 'axiom', projection(finish, b), source),
];
const sideShape = (self, pole) => or(
  and(call(self, a), call(self, b)),
  and(not(call(self, a)), not(call(self, b)), eq(call(pole, a), call(pole, b))),
);
const depthDecreases = (self, pole) => all(link, [0], implies(and(call(groundedS, a), not(call(self, a))),
  and(call(groundedS, call(pole, a)), ['lt', call(height, call(pole, a)), call(height, a)])));

const lawsS = [
  ...common(s, prior),
  law(s, 3, 'finite ordered SELF/Child signature equality', 'definition', all(link, [0, 1],
    implies(grounds(groundedS), iff(eq(a, b), and(sideShape(selfStart, start), sideShape(selfFinish, finish))))), prior, [4, 5]),
  law(s, 4, 'first Child is grounded with lesser natural height', 'axiom', depthDecreases(selfStart, start), prior),
  law(s, 5, 'second Child is grounded with lesser natural height', 'axiom', depthDecreases(selfFinish, finish), prior),
  law(s, 6, 'form selects an ordinary signature', 'axiom', all(link, [0, 1], implies(call(admitted, a, b),
    and(call(groundedS, pair), not(call(selfStart, pair)), not(call(selfFinish, pair))))), prior, [1, 2]),
  law(s, 7, 'full self-incidence', 'definition', all(link, [0],
    iff(call(fullSelfS, a), and(call(selfStart, a), call(selfFinish, a)))), prior),
  law(s, 8, 'root pair differs from root in the S witness', 'observation', neq(f, r), issue),
  law(s, 9, 'same projected poles do not imply identity in the S witness', 'observation',
    and(eq(call(start, f), call(start, r)), eq(call(finish, f), call(finish, r))), issue, [8]),
  law(s, 10, 'first SELF projects to its own value', 'axiom', all(link, [0],
    implies(and(call(groundedS, a), call(selfStart, a)), eq(call(start, a), a))), prior),
  law(s, 11, 'second SELF projects to its own value', 'axiom', all(link, [0],
    implies(and(call(groundedS, a), call(selfFinish, a)), eq(call(finish, a), a))), prior),
  law(s, 12, 'grounded root is a full self-closure', 'assumption', and(call(groundedS, r), call(fullSelfS, r)), prior),
  law(s, 13, 'all finite grounded arguments admit form in the full profile', 'axiom',
    all(link, [0, 1], implies(grounds(groundedS), call(admitted, a, b))), prior),
];

const lawsM = [
  ...common(m, lean),
  law(m, 3, 'F2F3GroundedNormalization.recursiveEquation', 'assumption', all(link, [0],
    implies(call(groundedM, a), eq(call(normalize, a), call(compose, call(normalize, call(start, a)),
      call(normalize, call(finish, a)))))), lean),
  law(m, 4, 'F2F3GroundedNormalization.complete', 'assumption', all(link, [0, 1],
    implies(and(grounds(groundedM), eq(call(normalize, a), call(normalize, b))), eq(a, b))), lean),
  law(m, 5, 'FND_13_identity_by_poles', 'external-theorem', all(link, [0, 1],
    implies(grounds(groundedM), iff(eq(a, b), samePoles))), lean, [3, 4]),
  law(m, 6, 'root is grounded', 'assumption', call(groundedM, r), lean),
  law(m, 7, 'root has both poles at root', 'assumption', and(eq(call(start, r), r), eq(call(finish, r), r)), lean),
  law(m, 8, 'form(R,R) is admitted', 'assumption', call(admitted, r, r), issue),
  law(m, 9, 'form(R,R) returns a grounded value', 'assumption', implies(call(admitted, r, r), call(groundedM, f)), issue),
  law(m, 10, 'root pair equals root under the stated assumptions', 'consequence',
    implies(and(call(groundedM, r), eq(call(start, r), r), eq(call(finish, r), r),
      call(admitted, r, r), call(groundedM, f)), eq(f, r)), issue, [1, 2, 5, 6, 7, 8, 9]),
  law(m, 11, 'root pair in the M witnesses', 'observation', eq(f, r), issue, [10]),
  law(m, 12, 'full self-incidence among M values', 'definition', all(link, [0],
    iff(call(fullSelfM, a), and(eq(call(start, a), a), eq(call(finish, a), a)))), issue),
];

const domain = (id, ...values) => ({ id, values });
const table = (id, rows) => ({ id, rows });
const occurrence = (id, label, value, poles, source) => ({ id, label, sort: link, value, poles, source });
const pairsOf = (values) => values.flatMap((x) => values.map((y) => [x, y]));
const guardTable = (values, rows) => table(admitted, pairsOf(values).map(([x, y]) =>
  [x, y, rows.some(([u, w]) => x === u && y === w)]));
const modelS = {
  id: 1, label: 'two values with three source occurrences', context: s, source: issue,
  domains: [domain(link, R, X), domain(rank, 0, 1)],
  tables: [
    table(start, [[R, R], [X, R]]), table(finish, [[R, R], [X, R]]),
    table(form, [[R, R, X]]), guardTable([R, X], [[R, R, X]]),
    table(root, [[R]]), table(groundedS, [[R, true], [X, true]]),
    table(selfStart, [[R, true], [X, false]]), table(selfFinish, [[R, true], [X, false]]),
    table(fullSelfS, [[R, true], [X, false]]), table(height, [[R, 0], [X, 1]]),
  ],
  occurrences: [
    occurrence(1, 'root', R, [1, 1], issue), occurrence(2, 'another-root', R, [2, 2], issue),
    occurrence(3, 'pair-of-roots', X, [1, 2], issue),
  ],
  // This finite fragment checks the laws on its carrier and admitted calls.
  // The full closure law requires the unbounded carrier of finite signatures.
  checks: lawsS.filter(({ id }) => id !== 13).map(({ id }) => id),
};

function modelM(id, entries, formRows) {
  const values = entries.map(([value]) => value);
  return {
    id, label: id === 1 ? 'singleton root witness' : 'R/O/C/L/U ordered witness',
    context: m, source: issue, domains: [domain(link, ...values), domain(normalForm, ...values)],
    tables: [
      table(start, entries.map(([value, left]) => [value, left])),
      table(finish, entries.map(([value, , right]) => [value, right])),
      table(form, formRows), guardTable(values, formRows), table(root, [[R]]),
      table(groundedM, values.map((value) => [value, true])),
      table(fullSelfM, entries.map(([value, left, right]) => [value, value === left && value === right])),
      table(normalize, values.map((value) => [value, value])),
      // One finite completion of the normalization operation's table. The
      // recursive equation constrains only the pairs occurring in these entries.
      table(compose, pairsOf(values).map(([left, right]) => [left, right,
        entries.find(([, a, b]) => a === left && b === right)?.[0] ?? R])),
    ],
    occurrences: [
      ...entries.map(([value, left, right]) =>
        occurrence(value, ['R', 'O', 'C', 'L', 'U'][value - 1], value, [left, right], issue)),
      // The singleton carrier has a second occurrence of the same root value.
      ...(id === 1 ? [occurrence(2, 'another-root', R, [2, 2], issue)] : []),
    ],
    checks: lawsM.map(({ id }) => id),
  };
}

const grammar = [
  ['var', 1], ['nat', 2], ['use', 1], ['call', 2], ['eq', 2], ['neq', 2], ['lt', 2],
  ['not', 1], ['and', 2, true], ['or', 2, true], ['implies', 2], ['iff', 2], ['forall', 2],
];
const payloadArity = 20;
const exactArity = 21;
const isReference = 22;
const isAdmitted = 23;
const isResolved = 24;
const isVariable = 25;
const hasBinder = 26;
const sameAddress = 27;
const protocolSymbols = [
  symbol(payloadArity, 'required payload slots', [node], count, guide),
  symbol(exactArity, 'fixed arity', [node], 'Bool', guide),
  symbol(isReference, 'valid reference', [node], 'Bool', guide),
  symbol(isAdmitted, 'reference in selected scope', [node], 'Bool', guide),
  symbol(isResolved, 'resolved reference', [node], 'Bool', guide),
  symbol(isVariable, 'valid variable reference', [node], 'Bool', guide),
  symbol(hasBinder, 'has an active binder', [node], 'Bool', guide),
  symbol(sameAddress, 'same carrier occurrence address', [node, node], 'Bool', guide),
  ...grammar.map(([role], i) => symbol(30 + i, role, [], node, guide)),
];
const protocolLaws = [
  law(protocol, 1, 'reference admission', 'definition', all(node, [0],
    iff(call(isReference, a), and(call(isAdmitted, a), call(isResolved, a)))), guide),
  law(protocol, 2, 'lexical binding', 'axiom', all(node, [0], implies(call(isVariable, a), call(hasBinder, a))), guide),
  law(protocol, 3, 'identity at the carrier address level', 'definition', all(node, [0, 1],
    iff(eq(a, b), call(sameAddress, a, b))), guide),
  ...grammar.map(([role, arity, variable], i) => law(protocol, 10 + i, role, 'definition',
    and(eq(call(payloadArity, call(30 + i)), nat(count, arity)),
      variable ? not(call(exactArity, call(30 + i))) : call(exactArity, call(30 + i))), guide)),
];

const claim = (id, property, holds, symbol) =>
  ({ id, property, holds, status: 'finite-check', ...(symbol === undefined ? {} : { symbol }) });
const mapping = (forward) => {
  const [from, to, selfFrom, selfTo, groundedFrom, groundedTo] =
    forward ? [s, m, fullSelfS, fullSelfM, groundedS, groundedM] : [m, s, fullSelfM, fullSelfS, groundedM, groundedS];
  return { id: forward ? 1 : 2, label: forward ? 'h' : 'g', source: issue,
    from: [from, from, 1], to: [to, to, 1],
    values: [link, link, forward ? [[R, R], [X, R]] : [[R, R]]],
    symbols: [[start, start], [finish, finish], [form, form], [selfFrom, selfTo], [groundedFrom, groundedTo]],
    claims: [
      claim(1, 'function', true, start), claim(2, 'function', true, finish), claim(3, 'function', forward, form),
      claim(4, 'predicate', !forward, selfFrom), claim(5, 'predicate', true, groundedFrom),
      claim(6, 'injective', !forward), claim(7, 'disequality', !forward), claim(8, 'equality-reflection', !forward),
    ] };
};

export function corpus() {
  const commonSymbols = [start, finish, form, admitted, root];
  // Materialize the JSON tree so source helpers do not alias mutable AST nodes.
  return JSON.parse(JSON.stringify({
    protocol: 'theory-fragment/1',
    sources: [
      { id: prior, reference: 'https://github.com/link-foundation/meta-ontology/blob/b4af4f745e9524e09e669683b390a3017b37228c/docs/case-studies/issue-15/contract.md' },
      { id: lean, reference: 'https://github.com/netkeep80/anum_docs/blob/12d300add3eab133679675ba5f491e13794d8a9f/proofs/lean4/MtsFoundation.lean#L190-L281' },
      { id: issue, reference: 'https://github.com/link-foundation/meta-ontology/issues/17' },
      { id: guide, reference: 'docs/case-studies/issue-17/contract.md' },
    ],
    sorts: [
      { id: link, label: 'Link', kind: 'abstract', source: issue },
      { id: rank, label: 'height', kind: 'natural', source: prior },
      { id: normalForm, label: 'NormalForm', kind: 'abstract', source: lean },
      { id: node, label: 'expression role', kind: 'abstract', source: guide },
      { id: count, label: 'arity', kind: 'natural', source: guide },
    ],
    symbols: [
      symbol(start, 'start', [link], link, issue), symbol(finish, 'finish', [link], link, issue),
      symbol(form, 'form', [link, link], link, issue, admitted), symbol(admitted, 'FormAdmitted', [link, link], 'Bool', issue),
      symbol(root, 'R', [], link, issue), symbol(groundedS, 'Grounded', [link], 'Bool', prior),
      symbol(groundedM, 'Grounded', [link], 'Bool', lean), symbol(selfStart, 'SelfStart', [link], 'Bool', prior),
      symbol(selfFinish, 'SelfFinish', [link], 'Bool', prior), symbol(height, 'height', [link], rank, prior),
      symbol(normalize, 'normalForm', [link], normalForm, lean), symbol(compose, 'compose', [normalForm, normalForm], normalForm, lean),
      symbol(fullSelfS, 'FullSelf', [link], 'Bool', prior), symbol(fullSelfM, 'FullSelf', [link], 'Bool', lean),
      ...protocolSymbols,
    ],
    expressions: [{ id: sharedForm, label: 'form(R,R)', theories: [s, m], ast: call(form, r, r), source: issue }],
    theories: [
      { id: s, context: s, version: '1', label: 'S', source: prior, frame: [start, finish],
        sorts: [link, rank], symbols: [...commonSymbols, groundedS, selfStart, selfFinish, height, fullSelfS],
        laws: lawsS, models: [modelS] },
      { id: m, context: m, version: '1', label: 'M', source: lean, frame: [start, finish],
        sorts: [link, normalForm], symbols: [...commonSymbols, groundedM, normalize, compose, fullSelfM],
        laws: lawsM, models: [modelM(1, [[R, R, R]], [[R, R, R]]),
          modelM(2, [[R, R, R], [O, O, R], [C, R, C], [L, O, C], [U, C, O]], [[R, R, R], [O, C, L], [C, O, U]])] },
      { id: protocol, context: protocol, version: '1', label: 'theory-fragment/1', source: guide, frame: [],
        grammar: Object.fromEntries(grammar.map(([role], i) => [role, 30 + i])),
        sorts: [node, count], symbols: protocolSymbols.map(({ id }) => id), laws: protocolLaws, models: [] },
    ],
    mappings: [mapping(true), mapping(false)],
  }));
}
