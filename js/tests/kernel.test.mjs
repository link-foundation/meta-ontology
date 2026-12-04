import { test } from 'node:test';
import assert from 'node:assert/strict';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

import { loadKernel } from '../src/kernel.mjs';
import { loadSpecs } from '../src/networks.mjs';
import { runConformance } from './conformance.mjs';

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
    policy: 'exclusive\n  regularity anti-foundation\n',
  });
  assert.equal(r.conflicts.length, 1);
  // The isolated name is defined once and described under its definition.
  assert.match(r.lino, /^zfc\.regularity: axiom zfc\.regularity\n {2}isolated zfc\n/mu);
  // Which context stated a definition is a record about that very link.
  assert.match(
    r.lino,
    /^\(\(afa\.anti-foundation: axiom afa\.anti-foundation\)\) \(provenance afa\)$/mu,
  );
  assert.equal(kernel.run({ command: 'lint', network: r.lino }).clean, true);
  // A policy written as a definition of its word states no policy: refused.
  const defined = kernel.run({
    command: 'merge',
    inputs: [{ name: 'zfc', text: 'regularity: axiom regularity\n' }],
    policy: 'exclusive: regularity anti-foundation\n',
  });
  assert.equal(defined.ok, false);
  assert.match(defined.error, /defines the policy word `exclusive`/u);
});

test('paradoxes and undecidable goals return explicit values', () => {
  const liar = [
    'liar-a: rule (liar: true liar) (not (liar: true liar))',
    'liar-b: rule (not (liar: true liar)) (liar: true liar)',
    '',
  ].join('\n');
  assert.equal(
    kernel.run({ command: 'value', network: liar, goal: 'liar: true liar' }).value,
    'neither',
  );
  assert.equal(
    kernel.run({ command: 'value', network: `${liar}liar: true liar\n`, goal: 'liar: true liar' })
      .value,
    'both',
  );
  const bounded = kernel.run({
    command: 'prove',
    network: 'succ: rule (nat $n) (nat (s $n))\n(nat zero)\n',
    goal: 'halts: machine halts',
    max_facts: 3,
    max_depth: 64,
  });
  assert.equal(bounded.verdict, 'unknown');
  assert.equal(bounded.reason, 'resource-bound');
});

test('a definition and a description are different links, whatever their layout', () => {
  const hash = (network) => kernel.run({ command: 'hash', network, mode: 'named' }).hash;
  const alike = (spellings) => new Set(spellings.map(hash)).size;
  // A definition is the link itself; where its two ends stand does not matter.
  const definitions = [
    'owl.DataRange: rdfs.Class owl.DataRange\n',
    'owl.DataRange:\n  rdfs.Class owl.DataRange\n',
    'owl.DataRange:\n  rdfs.Class\n  owl.DataRange\n',
    '(owl.DataRange: rdfs.Class owl.DataRange)\n',
  ];
  assert.equal(alike(definitions), 1);
  // A description is a link from the name to one property of it.
  const described = [
    'owl.DataRange: rdfs.Class owl.DataRange\n  rdfs.subClassOf rdfs.Datatype\n',
    'owl.DataRange: rdfs.Class owl.DataRange\nowl.DataRange\n  rdfs.subClassOf rdfs.Datatype\n',
    'owl.DataRange: rdfs.Class owl.DataRange\nowl.DataRange (rdfs.subClassOf rdfs.Datatype)\n',
    '(owl.DataRange: rdfs.Class owl.DataRange)\n(owl.DataRange (rdfs.subClassOf rdfs.Datatype))\n',
  ];
  assert.equal(alike(described), 1);
  assert.notEqual(hash(described[0]), hash(definitions[0]));
  const normal = kernel.run({ command: 'normalize', network: described[3] });
  assert.equal(normal.facts, 2);
  assert.equal(normal.lino, described[0]);
  // A definition of nothing, and a group whose colon was forgotten, are errors.
  assert.match(
    kernel.run({ command: 'hash', network: 'owl.DataRange:\n' }).error,
    /defines `owl\.DataRange` as nothing/u,
  );
  const forgotten = kernel.run({
    command: 'hash',
    network: 'square\n  and\n    rectangle square\n    rhombus square\n',
  });
  assert.match(forgotten.error, /stands under `square:`, with the colon/u);
  // `and` joins links a name cannot exist without; `or` defines a union type.
  const conjunctions = [
    'square:\n  and\n    rectangle square\n    rhombus square\n',
    'square: and (rectangle square) (rhombus square)\n',
    'square: (rectangle square) and (rhombus square)\n',
  ];
  assert.equal(alike(conjunctions), 1);
  assert.equal(
    kernel.run({ command: 'normalize', network: conjunctions[2] }).lino,
    conjunctions[0],
  );
  const unions = [
    'shape:\n  or\n    circle shape\n    square shape\n',
    'shape: or (circle shape) (square shape)\n',
    'shape: (circle shape) or (square shape)\n',
  ];
  assert.equal(alike(unions), 1);
  assert.equal(kernel.run({ command: 'normalize', network: unions[2] }).facts, 1);
  assert.notEqual(hash(unions[0]), hash(unions[0].replace('or', 'and')));
  // Every member of a group is a link: a keyword between plain names is refused.
  assert.match(
    kernel.run({ command: 'hash', network: 'shape: circle or square\n' }).error,
    /puts `or` between plain names/u,
  );
  // Defining a name again on the next line reads as an error, and is one.
  const twice = kernel.run({
    command: 'lint',
    network:
      'owl.DataRange: rdfs.Class owl.DataRange\nowl.DataRange: rdfs.subClassOf rdfs.Datatype\n',
  });
  assert.equal(twice.clean, false);
  assert.deepEqual(
    twice.redefinitions.map((r) => [r.id, r.count]),
    [['owl.DataRange', 2]],
  );
  assert.equal(kernel.run({ command: 'lint', network: described[0] }).clean, true);
  assert.equal(
    kernel.run({ command: 'lint', network: loadSpecs([path.join(root, 'networks')]) }).clean,
    true,
  );
});

test('the foundation is data: the default is the simple core and a request redefines it', () => {
  const core = kernel.run({ command: 'foundation' });
  assert.equal(core.name, 'core');
  assert.equal(core.bindings.length, 23);
  assert.ok(core.bindings.every((b) => b.status === 'host-seed'));
  const carried = kernel.run({
    command: 'foundation',
    network: loadSpecs([path.join(root, 'networks', 'kernel', 'foundation.lino')]),
  });
  assert.ok(carried.bindings.every((b) => b.status === 'links-defined'));
  assert.deepEqual(
    carried.bindings.map((b) => [b.role, b.word]),
    core.bindings.map((b) => [b.role, b.word]),
  );
  const foundations = loadSpecs([
    path.join(root, 'networks', 'kernel', 'foundation.lino'),
    path.join(root, 'networks', 'foundations'),
  ]);
  const open = kernel.run({ command: 'prove', network: 'p: true p\n', goal: 'q: true q' });
  assert.deepEqual([open.verdict, open.foundation], ['unknown', 'core']);
  const closed = kernel.run({
    command: 'prove',
    network: 'p: true p\n',
    goal: 'q: true q',
    foundation: 'closed-world',
    foundations,
  });
  assert.deepEqual(
    [closed.verdict, closed.reason, closed.foundation],
    ['refuted', 'not-derivable-within-axioms', 'closed-world'],
  );
  const unknown = kernel.run({
    command: 'prove',
    network: 'p: true p\n',
    goal: 'q: true q',
    foundation: 'nope',
  });
  assert.equal(unknown.ok, false);
  assert.match(unknown.error, /nope/u);
});

test('the ontology proves the theorems it states about itself', () => {
  const self = loadSpecs(
    ['kernel', 'semantics', 'foundations', 'theorems'].map((d) => path.join(root, 'networks', d)),
  );
  const all = kernel.run({ command: 'entails', network: self, marked: 'theorem' });
  assert.equal(all.ok, true);
  assert.deepEqual([all.verdict, all.proven, all.total], ['proven', 11, 11]);
  assert.ok(all.statements.every((t) => t.verdict === 'proven' && t.trace.length > 0));
  const one = kernel.run({
    command: 'entails',
    network: self,
    statement: '(used $x) (defined $x)',
  });
  assert.deepEqual([one.verdict, one.reason], ['proven', 'derived']);
  // One word used without a definition is a named counterexample.
  const broken = kernel.run({
    command: 'entails',
    network: [...self, { name: 'broken', text: 'widget: gadget widget\n' }],
    statement: '(used $x) (defined $x)',
  });
  assert.equal(broken.verdict, 'unknown');
  assert.ok(
    broken.trace.some((line) =>
      line.includes('(used gadget) but (defined gadget) is not derivable'),
    ),
  );
  // A stated denial refutes; what is only written is decided without rules.
  const birds =
    'bird: type bird\nflies: type flies\na: bird a\nb: bird b\n(flies a)\n(not (flies b))\n';
  const refuted = kernel.run({
    command: 'entails',
    network: birds,
    statement: '($x: bird $x) (flies $x)',
  });
  assert.equal(refuted.verdict, 'refuted');
  const stated = kernel.run({
    command: 'entails',
    network: birds,
    statement: '($x: bird $x) ($x: $t $x)',
    stated: true,
  });
  assert.deepEqual([stated.verdict, stated.stated], ['proven', true]);
});

test('errors are reported, never thrown', () => {
  assert.equal(kernel.run({ command: 'nope' }).ok, false);
  assert.equal(JSON.parse(kernel.runJson('not json')).ok, false);
  assert.equal(kernel.run({ command: 'hash', network: 'a: b: c\n' }).ok, false);
});

test('the whole conformance corpus passes in JS', async () => {
  const { ok, results } = await runConformance({ suites: [], networks: [] });
  const failed = results.filter((r) => !(r.response.ok && r.response.all_passed));
  assert.deepEqual(
    failed.map((r) => `${r.suite}: ${r.response.summary ?? r.response.error}`),
    [],
  );
  assert.equal(ok, true);
  assert.ok(results.length >= 12);
});

const fixtures = path.join(root, 'rust', 'tests', 'fixtures', 'ontologies');
const ontologies = () =>
  loadSpecs([
    `schema=${path.join(fixtures, 'schema.ttl')}`,
    `dbpedia=${path.join(fixtures, 'dbpedia.nt')}`,
    `sumo=${path.join(fixtures, 'sumo.kif')}`,
    `wikidata=${path.join(fixtures, 'Q42.json')}`,
    `conceptnet=${path.join(fixtures, 'conceptnet.csv')}`,
    `framenet=${path.join(fixtures, 'framenet')}`,
    `alignments=${path.join(root, 'networks', 'alignments')}`,
  ]);

test('the loader marks foreign ontology files for import', () => {
  const loaded = ontologies();
  assert.deepEqual(
    loaded.map((d) => [d.name, d.file, d.namespace]),
    [
      ['schema', 'schema.ttl', undefined],
      ['dbpedia', 'dbpedia.nt', undefined],
      ['sumo', 'sumo.kif', undefined],
      ['wikidata', 'Q42.json', undefined],
      ['conceptnet', 'conceptnet.csv', undefined],
      ['framenet.Abandonment', 'Abandonment.xml', 'framenet'],
      ['alignments.upper', undefined, undefined],
    ],
  );
});

test('the kernel host reads the nine foreign formats and plain text', () => {
  const formats = kernel.run({ command: 'formats' });
  assert.deepEqual(formats.formats, [
    'ntriples',
    'nquads',
    'turtle',
    'rdfxml',
    'jsonld',
    'kif',
    'wikidata',
    'conceptnet',
    'framenet',
    'text',
  ]);
  const hashes = new Set();
  for (const file of ['schema.ttl', 'schema.nt', 'schema.nq', 'schema.rdf', 'schema.jsonld']) {
    const [document] = loadSpecs([`schema=${path.join(fixtures, file)}`]);
    const imported = kernel.run({
      command: 'import',
      context: 'schema',
      file,
      text: document.text,
    });
    assert.equal(imported.ok, true, file);
    assert.equal(imported.links, 16, file);
    assert.equal(imported.statements, 12, file);
    assert.equal(kernel.run({ command: 'lint', network: imported.lino }).clean, true, file);
    hashes.add(kernel.run({ command: 'hash', mode: 'named', network: [document] }).hash);
  }
  // One vocabulary in five serialisations is one network.
  assert.equal(hashes.size, 1);
});

test('the kernel host converts a network into RDF and reads it back', () => {
  const [document] = loadSpecs([`schema=${path.join(fixtures, 'schema.ttl')}`]);
  assert.deepEqual(kernel.run({ command: 'formats' }).exports, [
    'ntriples',
    'nquads',
    'turtle',
    'jsonld',
  ]);
  const original = kernel.run({ command: 'hash', mode: 'named', network: [document] }).hash;
  for (const [format, file] of [
    ['ntriples', 'schema.nt'],
    ['nquads', 'schema.nq'],
    ['turtle', 'schema.ttl'],
    ['jsonld', 'schema.jsonld'],
  ]) {
    const exported = kernel.run({
      command: 'export',
      format,
      context: 'schema',
      network: [document],
    });
    assert.equal(exported.ok, true, format);
    assert.equal(exported.triples, 16, format);
    // The import declares the namespaces it uses (`rdf`, `rdfs`, `xsd`, `schema`): links written whole.
    assert.equal(exported.links, 4, format);
    const back = kernel.run({
      command: 'hash',
      mode: 'named',
      network: [{ name: 'schema', file, text: exported.text }],
    });
    assert.equal(back.hash, original, format);
  }
  const refused = kernel.run({ command: 'export', format: 'kif', network: '(a (b c))\n' });
  assert.equal(refused.ok, false);
});

test('the kernel host parses text with a grammar written as rules', () => {
  const grammar = loadSpecs([
    `parser=${path.join(root, 'networks', 'grammar', 'parser.lino')}`,
    `en=${path.join(root, 'networks', 'grammar', 'en.lino')}`,
  ]);
  const [text] = loadSpecs([`text=${path.join(fixtures, 'text.txt')}`]);
  assert.equal(text.file, 'text.txt');
  const every = kernel.run({
    command: 'entails',
    network: [...grammar, text],
    statement: '($s (begins $i)) ($s (parse $t))',
  });
  assert.equal(every.verdict, 'proven', JSON.stringify(every));
  const derived = kernel.run({ command: 'derive', network: [...grammar, text] });
  // Who has the telescope: two parses of the first line, one of the second.
  assert.equal(derived.lino.match(/parse \(english\.sentence/gu).length, 3);
});

test('a malformed foreign document is refused with the line it fails at', () => {
  const r = kernel.run({ command: 'import', format: 'ntriples', text: '<a> <b> .\n' });
  assert.equal(r.ok, false);
  assert.equal(r.error, 'line 1: expected an IRI, a prefixed name or a literal, found `.`');
});

test('ontologies that were written apart merge and prove together', () => {
  const sources = ontologies();
  const merged = kernel.run({ command: 'merge', inputs: sources });
  assert.equal(merged.ok, true);
  assert.equal(merged.facts, 179);
  assert.equal(merged.conflicts.length, 0);
  assert.equal(merged.imports.length, 6);
  // An imported statement describes its subject, and its origin describes it.
  assert.match(
    merged.lino,
    /\nwd\.Q42\n(?: {2,}.*\n)* {2}wdt\.P31 wd\.Q5\n {4}provenance wikidata\n/u,
  );
  assert.match(
    merged.lino,
    /\nsumo\.Hominid\n {2}sumo\.subclass sumo\.Primate\n {4}provenance sumo\n/u,
  );

  const proof = kernel.run({
    command: 'prove',
    network: sources,
    goal: 'wd.Q42 (rdf.type sumo.Entity)',
  });
  assert.equal(proof.verdict, 'proven');
  assert.ok(proof.trace.length > 1);
  const open = kernel.run({
    command: 'prove',
    network: sources,
    goal: 'wd.Q42 (rdf.type sumo.Human)',
  });
  assert.equal(open.verdict, 'unknown');
  assert.equal(open.reason, 'not-derivable-within-axioms');
  // Without the alignment network the ontologies do not meet.
  const apart = kernel.run({
    command: 'prove',
    network: sources.filter((d) => d.name !== 'alignments.upper'),
    goal: 'wd.Q42 (rdf.type sumo.Entity)',
  });
  assert.equal(apart.verdict, 'unknown');
  // The same words as a definition ask another question: nobody defines `wd.Q42` so.
  const defined = kernel.run({
    command: 'prove',
    network: sources,
    goal: 'wd.Q42: rdf.type sumo.Entity',
  });
  assert.equal(defined.verdict, 'unknown');
});
