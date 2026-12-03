// Reusable requests for the native CLI, the WebAssembly SDK and the case study.
import { readFileSync } from 'node:fs';

const read = (file) => readFileSync(new URL(file, import.meta.url), 'utf8');
const translatorAst = JSON.parse(read('double.meta.json'));
const typeAnchor = read('type-anchor.lino');
const basis = read('mts-basis.lino');
const recursive = read('replaceable-anchor.lino');
const core = recursive.slice(recursive.indexOf('context:'));
const rename = (text, names) => text.replace(/[^\s:]+/gu, (name) => names.get(name) ?? name);
const typeProof = { command: 'grounded', operation: 'prove', network: typeAnchor,
  context: 'context-direct', body: 'forward-link', package: 'input-package',
  goal: ['instance-of', 'object-x', 'parent-a'] };

const variants = [
  ['type', 'type', 'first-form', 'second-form'],
  ['link', 'link', 'first-form', 'second-form'],
  ['entity', 'entity', 'first-form', 'second-form'],
  ['rdfs', 'rdfs.Resource', 'rdfs.Class', 'rdf.Property'],
  ['owl2', 'owl.Thing', 'owl.Class', 'owl.Nothing'],
  ['bfo', 'bfo.Entity', 'bfo.Continuant', 'bfo.Occurrent'],
  ['sumo', 'sumo.Entity', 'sumo.Physical', 'sumo.Abstract'],
  ['wikibase', 'wb.Entity', 'wb.Item', 'wb.Property'],
  ['schema', 'schema.Thing', 'schema.Person', 'schema.Organization'],
];

const prove = { command: 'grounded', operation: 'prove', context: 'context', grammar: 'grammar-1',
  package: 'package', goal: 'derived' };

export function foundationCases() {
  const cases = variants.map(([name, anchor, first, second]) => {
    const source = read(`foundations/${name}.lino`);
    const labels = new Map([['anchor', anchor], ['first-form', first], ['second-form', second]]);
    return { name, source, anchor, request: {
      ...prove, network: source + rename(core, labels), root: anchor, body: first,
    } };
  });
  // The mutually recursive anchor also works with the same application interface.
  cases.push({ name: 'mutually-recursive', source: recursive.slice(0, -core.length), anchor: 'anchor',
    request: { ...prove, network: recursive, root: 'anchor', body: 'first-form' } });
  // The MTS version adds both ordered pairs to the type foundation.
  cases.push({ name: 'mts', source: basis, anchor: 'type',
    request: { ...prove, network: basis + rename(core, new Map([['anchor', 'type']])),
      root: 'type', body: 'first-form' } });
  return cases;
}

export function groundingRequests() {
  const targets = ['type', 'first-form', 'second-form', 'forward-link', 'reverse-link'];
  const names = new Map([
    ['type', 'тип'], ['first-form', 'inicio'], ['second-form', 'конец'],
    ['context-direct', 'контекст'], ['input-package', 'paquete'],
  ]);
  return [
    ...foundationCases().flatMap(({ source, anchor, request }) => [
      { command: 'grounded', network: source, targets: [anchor] }, request,
    ]),
    { command: 'grounded', network: basis, targets, compare: ['forward-link', 'reverse-link'] },
    { command: 'grounded', network: rename(basis, names), targets: targets.map((name) => names.get(name) ?? name) },
    { command: 'grounded', network: 'x: x x\ny: y y\nz: z z\np: p p\nq: q q\n', compare: ['x', 'z'] },
    { command: 'grounded', network: 'anchor: (a: a anchor) (b: anchor b)', materialize: true, targets: ['a'] },
    { command: 'pattern-equivalent', a: '($id: $s $t)', b: '($id: $id $id)' },
    { command: 'pattern-equivalent', a: '($id: $id $id)', b: '($x: $x $x)' },
    typeProof,
    { ...typeProof, max_rounds: 1 },
    { ...typeProof, network: rename(typeAnchor, names), root: 'тип',
      context: 'контекст', package: 'paquete' },
    ...groundingDiagnostics().map(({ request }) => request),
    { command: 'grounded', operation: 'encode-document', document: {
      language: 'es', expression: ['sum', 64, 16], comments: ['пример', 'mañana', 'example'],
    } },
    { command: 'grounded', operation: 'encode-document', document: translatorAst },
    mergeRequest(),
  ];
}

export function groundingDiagnostics() {
  const growing = recursive
    .replace('stated-pattern: literal-tag stated', 'stated-pattern: variable-tag stated')
    .replace('derived-pattern: literal-tag derived', [
      'first-as-literal: literal-tag first-form',
      'pair-body: first-as-literal stated-pattern',
      'derived-pattern: pair-tag pair-body',
    ].join('\n'));
  const meaning = { ...typeProof, relation: ['meaning-binding', 'forward-link'] };
  return [
    { request: { command: 'grounded', network: basis, body: 'forward-link', context: 'type' },
      expected: { status: 'INVALID_CONTEXT' } },
    { request: { command: 'grounded', network: 'x: x x\nx: x y\ny: y y' },
      expected: { status: 'INVALID_REQUEST' } },
    { request: { ...meaning, network: typeAnchor.replace('input-4: link-binding-in-context input-5',
      'input-4: start-binding-in-context input-5') }, expected: { relation_status: 'UNBOUND' } },
    { request: { ...typeProof, network: typeAnchor.replace('input-7: declare-a-in-context input-8',
      'input-7: declare-b-in-context input-8') }, expected: { status: 'INVALID_FACT' } },
    { request: { ...typeProof, network: (typeAnchor + 'unused-var: variable-tag reverse-link\n')
      .replace('pattern-x-b-data: var-x var-b', 'pattern-x-b-data: unused-var var-b') },
      expected: { status: 'INVALID_RULE' } },
    { request: { ...prove, network: growing, root: 'anchor', body: 'first-form', max_rounds: 8 },
      expected: { status: 'RESOURCE_LIMIT' } },
    { request: { ...prove, network: recursive, root: 'anchor', body: 'first-form', against: 'stated' },
      expected: { verdict: 'CONFLICT' } },
  ];
}

export function semanticRequests() {
  const network = typeAnchor + 'another-root: another-root another-root\n';
  const request = { ...typeProof, network, identity: 'semantic', root: 'type' };
  const mirror = network.replace(/^(\S+:) (\S+) (\S+)$/gmu, '$1 $3 $2');
  const merged = { inputs: [{ name: 'a', text: typeAnchor }, { name: 'b', text: network }],
    body: 'a::forward-link', context: 'a::context-direct', identity: 'semantic', command: 'grounded' };
  return [
    { command: 'grounded', network, identity: 'semantic', compare: ['type', 'another-root'],
      targets: ['type', 'another-root'] },
    { ...request, relation: ['meaning-binding', 'type'] },
    { ...request, relation: ['meaning-binding', 'another-root'] },
    { ...request, identity: 'occurrence', relation: ['meaning-binding', 'another-root'] },
    { ...request, network: mirror, relation: ['meaning-binding', 'another-root'] },
    { ...request, relation: ['instance-of', 'object-x'] },
    { ...request, max_rounds: 1 },
    { ...request, network: network + 'a: a b\nb: c b\nc: a c\n', goal: 'a' },
    merged,
    { ...merged, operation: 'prove', root: 'a::type', package: 'a::input-package',
      relation: ['a::meaning-binding', 'b::another-root'] },
    { ...merged, operation: 'prove', root: 'a::type', package: 'b::input-package' },
  ];
}

export function mergeRequest() {
  const cases = foundationCases();
  const type = cases.find(({ name }) => name === 'type');
  const owl = cases.find(({ name }) => name === 'owl2');
  return {
    command: 'grounded',
    operation: 'merge',
    inputs: [
      { name: 'mts', text: type.request.network },
      { name: 'owl', text: owl.request.network },
    ],
    alignments: [{
      name: 'candidate',
      role: ['mts', 'first-form'],
      left: ['mts', type.anchor],
      right: ['owl', owl.anchor],
    }],
  };
}

export function mergedProofRequests(network) {
  return [
    { scope: 'mts', root: 'type', body: 'first-form' },
    { scope: 'owl', root: 'owl.Thing', body: 'owl.Class' },
  ].map(({ scope, root, body }) => ({
    ...prove,
    network,
    root: `${scope}::${root}`,
    body: `${scope}::${body}`,
    context: `${scope}::${prove.context}`,
    grammar: `${scope}::${prove.grammar}`,
    package: `${scope}::${prove.package}`,
    goal: `${scope}::${prove.goal}`,
    against: `${scope === 'mts' ? 'owl' : 'mts'}::${prove.goal}`,
  }));
}
