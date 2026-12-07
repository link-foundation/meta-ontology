#!/usr/bin/env node
// Rust/JS parity: the same JSON requests go through the native CLI
// (`meta-ontology kernel api`) and through the WASM build, and every
// response must be identical. Exit code 1 on the first difference.
//
//   node js/tests/parity.mjs [--bin path/to/meta-ontology] [--wasm path/to.wasm]

import { readFileSync } from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

import {
  groundingRequests,
  mergedProofRequests,
  semanticRequests,
} from '../../examples/grounded/requests.mjs';
import { loadKernel } from '../src/kernel.mjs';
import { loadSpecs, suiteFiles } from '../src/networks.mjs';

const root = path.join(path.dirname(fileURLToPath(import.meta.url)), '..', '..');

export const DEFAULT_BIN = path.join(
  root,
  'target',
  'debug',
  process.platform === 'win32' ? 'meta-ontology.exe' : 'meta-ontology',
);

/** The request battery: one of each command, exercised on the real networks. */
export function parityRequests() {
  const all = loadSpecs([path.join(root, 'networks')]);
  const bootstrap = loadSpecs([path.join(root, 'networks', 'kernel', 'bootstrap.lino')]);
  const zfc = loadSpecs([`theories.zfc=${path.join(root, 'networks', 'theories', 'zfc.lino')}`]);
  const afa = loadSpecs([`theories.afa=${path.join(root, 'networks', 'theories', 'afa.lino')}`]);
  const foundations = loadSpecs([
    path.join(root, 'networks', 'kernel', 'foundation.lino'),
    `foundations=${path.join(root, 'networks', 'foundations')}`,
  ]);
  const self = loadSpecs(
    ['kernel', 'semantics', 'foundations', 'theorems'].map(
      (d) => `${d}=${path.join(root, 'networks', d)}`,
    ),
  );
  // Foreign ontologies: the importers are compiled into both runtimes.
  const fixtures = path.join(root, 'rust', 'tests', 'fixtures', 'ontologies');
  const fixture = (name) => readFileSync(path.join(fixtures, name), 'utf8');
  const sources = loadSpecs([
    `schema=${path.join(fixtures, 'schema.ttl')}`,
    `dbpedia=${path.join(fixtures, 'dbpedia.nt')}`,
    `sumo=${path.join(fixtures, 'sumo.kif')}`,
    `wikidata=${path.join(fixtures, 'Q42.json')}`,
    `conceptnet=${path.join(fixtures, 'conceptnet.csv')}`,
    `framenet=${path.join(fixtures, 'framenet')}`,
    `alignments=${path.join(root, 'networks', 'alignments')}`,
  ]);
  const declared = '@prefix ex: <http://example.org/vocab#> .\nex:a ex:knows ex:b .\n';
  const policy = readFileSync(path.join(root, 'networks', 'policies', 'merge.lino'), 'utf8');
  const grammar = (name) => readFileSync(path.join(root, 'networks', 'grammar', name), 'utf8');
  const requests = [
    { command: 'version' },
    ...groundingRequests(),
    ...semanticRequests(),
    { command: 'normalize', network: bootstrap },
    { command: 'hash', network: bootstrap },
    { command: 'hash', network: bootstrap, mode: 'named' },
    { command: 'hash', network: all },
    { command: 'equivalent', network: bootstrap, a: 'type', b: 'link' },
    { command: 'equivalent', network: bootstrap, a: 'type', b: 'link', mode: 'named' },
    { command: 'bisimilar', a: bootstrap, b: zfc },
    { command: 'prove', network: all, goal: 'concept: link concept' },
    {
      command: 'value',
      network: all,
      goal: 'zfc.regularity: axiom zfc.regularity',
      contexts: ['theories.zfc'],
    },
    {
      command: 'value',
      network: all,
      goal: 'zfc.regularity: axiom zfc.regularity',
      contexts: ['theories.afa'],
    },
    { command: 'derive', network: zfc, max_facts: 50 },
    {
      command: 'parse',
      network: {
        parser: grammar('parser.lino'),
        english: grammar('en.lino'),
        arithmetic: grammar('arithmetic.lino'),
      },
      text: 'John saw the man with a telescope.\n\n2+3*4',
    },
    {
      command: 'parse',
      network: [
        { name: 'parser', text: grammar('parser.lino') },
        { name: 'english', text: grammar('en.lino') },
        { name: 'text', format: 'text', text: 'The cat sleeps.' },
      ],
      text: 'The dog runs.',
    },
    { command: 'emit', tree: '(sentence (word café) (symbol .))' },
    { command: 'emit', tree: "(word 'two tokens')" },
    { command: 'emit', tree: '(marker \uFEFF)' },
    { command: 'merge', inputs: [...zfc, ...afa], policy },
    {
      command: 'render',
      network: bootstrap,
      lexicon: loadSpecs([path.join(root, 'networks', 'lexicon')]),
      base: 'ru',
    },
    {
      command: 'render',
      network: bootstrap,
      lexicon: loadSpecs([path.join(root, 'networks', 'lexicon')]),
      base: 'es',
    },
    { command: 'lint', network: all },
    { command: 'lint', network: 'a: b a\na: c a\n' },
    { command: 'foundation' },
    { command: 'foundation', network: foundations },
    ...['closed-world', 'paraconsistent', 'three-valued', 'symbolic', 'small'].map(
      (foundation) => ({
        command: 'foundation',
        foundation,
        foundations,
      }),
    ),
    {
      command: 'prove',
      network: bootstrap,
      goal: 'q: true q',
      foundation: 'closed-world',
      foundations,
    },
    {
      command: 'value',
      network: bootstrap,
      goal: 'q: true q',
      foundation: 'three-valued',
      foundations,
    },
    { command: 'prove', network: bootstrap, goal: 'q: true q', foundation: 'nope' },
    { command: 'entails', network: self, marked: 'theorem' },
    { command: 'entails', network: self, statement: '(used $x) (defined $x)', listed: 2 },
    {
      command: 'entails',
      network: [...self, { name: 'broken', text: 'widget: gadget widget\n' }],
      marked: 'theorem',
    },
    { command: 'entails', network: zfc, statement: '($a: axiom $a) ($a: formula $f)' },
    {
      command: 'entails',
      network: zfc,
      statement: '($a: axiom $a) ($a: formula $f)',
      stated: true,
    },
    { command: 'entails', network: bootstrap, statement: 'not a statement' },
    { command: 'nope' },
    { command: 'formats' },
    ...[
      'schema.ttl',
      'schema.nt',
      'schema.nq',
      'schema.rdf',
      'schema.jsonld',
      'dbpedia.nt',
      'sumo.kif',
      'Q42.json',
      'conceptnet.csv',
      'framenet/Abandonment.xml',
      'text.txt',
    ].map((name) => ({
      command: 'import',
      file: path.basename(name),
      text: fixture(name),
      context: 'fixture',
    })),
    { command: 'import', format: 'text', text: fixture('text.txt'), context: 't', keep_case: true },
    {
      command: 'import',
      format: 'turtle',
      text: fixture('schema.ttl'),
      prefix_table: "s\n  namespace 'https://schema.org/'\n",
    },
    { command: 'import', format: 'turtle', text: declared, prefix_table: 'a: b c\n' },
    ...['ntriples', 'nquads', 'turtle', 'jsonld'].map((format) => ({
      command: 'export',
      format,
      context: 'schema',
      network: [{ name: 'schema', file: 'schema.ttl', text: fixture('schema.ttl') }],
    })),
    { command: 'export', format: 'turtle', network: sources },
    { command: 'export', format: 'kif', network: '(a (b c))\n' },
    {
      command: 'import',
      format: 'kif',
      text: fixture('sumo.kif'),
      context: 'merge',
      namespace: 'sumo',
      rules: true,
    },
    { command: 'import', format: 'wikidata', text: fixture('Q42.json'), languages: ['ru'] },
    { command: 'import', format: 'turtle', text: declared },
    { command: 'import', format: 'turtle', text: declared, declared_prefixes: true },
    {
      command: 'import',
      format: 'turtle',
      text: declared,
      prefixes: { v: 'http://example.org/vocab#' },
    },
    { command: 'import', format: 'turtle', text: declared, foundation: 'small', foundations },
    { command: 'import', format: 'ntriples', text: '<a> <b> .\n' },
    { command: 'import', format: 'nope', text: '' },
    { command: 'import', text: declared },
    ...['schema.ttl', 'schema.rdf', 'schema.jsonld'].map((name) => ({
      command: 'hash',
      mode: 'named',
      network: [{ name: 'schema', file: path.basename(name), text: fixture(name) }],
    })),
    { command: 'merge', inputs: sources },
    { command: 'prove', network: sources, goal: 'wd.Q42 (rdf.type sumo.Entity)' },
    { command: 'prove', network: sources, goal: 'wd.Q42 (rdf.type sumo.Human)' },
    { command: 'lint', network: sources },
  ];
  for (const file of suiteFiles([path.join(root, 'networks', 'conformance')])) {
    requests.push({
      command: 'conformance',
      name: path.relative(root, file),
      suite: readFileSync(file, 'utf8'),
      base: all,
    });
  }
  return requests;
}

/** Run `requests` through the native binary's `kernel api` loop. */
export function runNative(bin, requests) {
  const input = requests.map((r) => `${JSON.stringify(r)}\n`).join('');
  const proc = spawnSync(bin, ['kernel', 'api'], { input, maxBuffer: 1 << 28 });
  if (proc.status !== 0) {
    throw new Error(`${bin} kernel api failed: ${proc.stderr}`);
  }
  return proc.stdout
    .toString('utf8')
    .trim()
    .split('\n')
    .map((l) => JSON.parse(l));
}

/** Compare the two runtimes; returns the list of differing request indices. */
export async function checkParity({ bin = DEFAULT_BIN, wasm } = {}) {
  const requests = parityRequests();
  const kernel = await loadKernel(wasm);
  const native = runNative(bin, requests);
  const followUps = requests.flatMap((request, i) => {
    const result = native[i];
    if (request.command !== 'grounded' || !result.ok) return [];
    switch (request.operation) {
      case 'prove': {
        const replay = { ...request, operation: 'verify', receipt: result.receipt };
        if (request.identity === 'semantic') {
          return [
            replay,
            {
              ...replay,
              receipt: {
                ...result.receipt,
                profile: { ...result.receipt.profile, normalization: 'forged' },
              },
            },
          ];
        }
        return [replay];
      }
      case 'encode-document':
        return [
          {
            command: 'grounded',
            operation: 'decode-document',
            network: result.network,
            entry: result.entry,
          },
        ];
      case 'merge':
        return mergedProofRequests(result.network);
      default:
        return [];
    }
  });
  requests.push(...followUps);
  native.push(...runNative(bin, followUps));
  const differences = [];
  requests.forEach((request, i) => {
    const js = kernel.run(request);
    // The host crate version legitimately differs between runtimes.
    delete js.host;
    delete native[i].host;
    if (JSON.stringify(js) !== JSON.stringify(native[i])) {
      differences.push({ index: i, command: request.command, native: native[i], js });
    }
  });
  return { requests, differences };
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const argv = process.argv.slice(2);
  const opt = (flag) => (argv.includes(flag) ? argv[argv.indexOf(flag) + 1] : undefined);
  const { requests, differences } = await checkParity({
    bin: opt('--bin') ?? DEFAULT_BIN,
    wasm: opt('--wasm'),
  });
  for (const d of differences) {
    console.error(
      `request ${d.index} (${d.command}) differs:\n native ${JSON.stringify(d.native)}\n js     ${JSON.stringify(d.js)}`,
    );
  }
  console.log(`${requests.length} requests, ${differences.length} differences`);
  process.exit(differences.length === 0 ? 0 : 1);
}
