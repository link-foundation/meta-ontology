// Reusable requests for the native CLI, the WebAssembly SDK and the case study.
import { readFileSync } from 'node:fs';

const read = (file) => readFileSync(new URL(file, import.meta.url), 'utf8');
const translatorAst = JSON.parse(read('double.meta.json'));
const typeAnchor = read('type-anchor.lino');
const basis = read('mts-basis.lino');
const recursive = read('replaceable-anchor.lino');
const core = recursive.slice(recursive.indexOf('context:'));
const rename = (text, names) => text.replace(/[^\s:]+/gu, (name) => names.get(name) ?? name);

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
  const theory = { command: 'grounded', operation: 'prove', network: typeAnchor,
    context: 'context-direct', body: 'forward-link', package: 'input-package',
    goal: ['instance-of', 'object-x', 'parent-a'] };
  const names = new Map([
    ['type', 'тип'], ['first-form', 'inicio'], ['second-form', 'конец'],
    ['context-direct', 'контекст'], ['input-package', 'paquete'],
  ]);
  return [
    ...foundationCases().flatMap(({ source, anchor, request }) => [
      { command: 'grounded', network: source, targets: [anchor] }, request,
    ]),
    { command: 'grounded', network: basis, targets: ['type', 'first-form', 'second-form'] },
    { command: 'grounded', network: rename(basis, names), targets: ['тип', 'inicio', 'конец'] },
    { command: 'grounded', network: 'anchor: (a: a anchor) (b: anchor b)', materialize: true, targets: ['a'] },
    { command: 'grounded', network: basis, body: 'forward-link', context: 'type' },
    { command: 'pattern-equivalent', a: '($id: $s $t)', b: '($id: $id $id)' },
    theory,
    { ...theory, max_rounds: 1 },
    { ...theory, network: rename(typeAnchor, names), root: 'тип',
      context: 'контекст', package: 'paquete' },
    { command: 'grounded', operation: 'encode-document', document: {
      language: 'es', expression: ['sum', 64, 16], comments: ['пример', 'mañana', 'example'],
    } },
    { command: 'grounded', operation: 'encode-document', document: translatorAst },
    mergeRequest(),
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
