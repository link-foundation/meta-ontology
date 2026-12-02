#!/usr/bin/env node
// Rust/JS parity: the same JSON requests go through the native CLI
// (`meta-ontology kernel api`) and through the WASM build, and every
// response must be identical. Exit code 1 on the first difference.
//
//   node js/parity.mjs [--bin path/to/meta-ontology] [--wasm path/to.wasm]

import { readFileSync } from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

import { loadKernel } from './kernel.mjs';
import { loadSpecs, suiteFiles } from './networks.mjs';

const root = path.join(path.dirname(fileURLToPath(import.meta.url)), '..');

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
    ['kernel', 'semantics', 'foundations', 'theorems'].map((d) => `${d}=${path.join(root, 'networks', d)}`),
  );
  const policy = readFileSync(path.join(root, 'networks', 'policies', 'merge.lino'), 'utf8');
  const requests = [
    { command: 'version' },
    { command: 'normalize', network: bootstrap },
    { command: 'hash', network: bootstrap },
    { command: 'hash', network: bootstrap, mode: 'named' },
    { command: 'hash', network: all },
    { command: 'equivalent', network: bootstrap, a: 'type', b: 'link' },
    { command: 'equivalent', network: bootstrap, a: 'type', b: 'link', mode: 'named' },
    { command: 'bisimilar', a: bootstrap, b: zfc },
    { command: 'prove', network: all, goal: 'concept: link concept' },
    { command: 'value', network: all, goal: 'zfc.regularity: axiom zfc.regularity', contexts: ['theories.zfc'] },
    { command: 'value', network: all, goal: 'zfc.regularity: axiom zfc.regularity', contexts: ['theories.afa'] },
    { command: 'derive', network: zfc, max_facts: 50 },
    { command: 'merge', inputs: [...zfc, ...afa], policy },
    { command: 'render', network: bootstrap, lexicon: loadSpecs([path.join(root, 'networks', 'lexicon')]), base: 'ru' },
    { command: 'render', network: bootstrap, lexicon: loadSpecs([path.join(root, 'networks', 'lexicon')]), base: 'es' },
    { command: 'lint', network: all },
    { command: 'lint', network: 'a: b a\na: c a\n' },
    { command: 'foundation' },
    { command: 'foundation', network: foundations },
    ...['closed-world', 'paraconsistent', 'three-valued', 'symbolic', 'small'].map((foundation) => ({
      command: 'foundation',
      foundation,
      foundations,
    })),
    { command: 'prove', network: bootstrap, goal: 'q: true q', foundation: 'closed-world', foundations },
    { command: 'value', network: bootstrap, goal: 'q: true q', foundation: 'three-valued', foundations },
    { command: 'prove', network: bootstrap, goal: 'q: true q', foundation: 'nope' },
    { command: 'entails', network: self, marked: 'theorem' },
    { command: 'entails', network: self, statement: '(used $x) (defined $x)', listed: 2 },
    { command: 'entails', network: [...self, { name: 'broken', text: 'widget: gadget widget\n' }], marked: 'theorem' },
    { command: 'entails', network: zfc, statement: '($a: axiom $a) ($a: formula $f)' },
    { command: 'entails', network: zfc, statement: '($a: axiom $a) ($a: formula $f)', stated: true },
    { command: 'entails', network: bootstrap, statement: 'not a statement' },
    { command: 'nope' },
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
  return proc.stdout.toString('utf8').trim().split('\n').map((l) => JSON.parse(l));
}

/** Compare the two runtimes; returns the list of differing request indices. */
export async function checkParity({ bin = DEFAULT_BIN, wasm } = {}) {
  const requests = parityRequests();
  const kernel = await loadKernel(wasm);
  const native = runNative(bin, requests);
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
  const { requests, differences } = await checkParity({ bin: opt('--bin') ?? DEFAULT_BIN, wasm: opt('--wasm') });
  for (const d of differences) {
    console.error(`request ${d.index} (${d.command}) differs:\n native ${JSON.stringify(d.native)}\n js     ${JSON.stringify(d.js)}`);
  }
  console.log(`${requests.length} requests, ${differences.length} differences`);
  process.exit(differences.length === 0 ? 0 : 1);
}
