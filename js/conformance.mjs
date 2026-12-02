#!/usr/bin/env node
// Run the `.lino` conformance corpus through the WASM kernel.
//
//   node js/conformance.mjs [suite files or dirs...] [--network <spec>...] [--json]
//
// Defaults: suites `networks/conformance`, base network `networks`. Exit
// code 1 when any check fails, mirroring `meta-ontology kernel conformance`.

import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

import { loadKernel } from './kernel.mjs';
import { loadSpecs, suiteFiles } from './networks.mjs';

const root = path.join(path.dirname(fileURLToPath(import.meta.url)), '..');

export function parseArgs(argv) {
  const suites = [];
  const networks = [];
  let json = false;
  let wasm;
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === '--network' || arg === '-n') {
      networks.push(argv[(i += 1)]);
    } else if (arg === '--wasm') {
      wasm = argv[(i += 1)];
    } else if (arg === '--json') {
      json = true;
    } else {
      suites.push(arg);
    }
  }
  return { suites, networks, json, wasm };
}

/**
 * Run every suite against the base network.
 *
 * @returns {Promise<{ ok: boolean, results: { suite: string, response: object }[] }>}
 */
export async function runConformance({ suites, networks, wasm }) {
  const kernel = await loadKernel(wasm);
  const base = loadSpecs(networks.length ? networks : [path.join(root, 'networks')]);
  const files = suiteFiles(suites.length ? suites : [path.join(root, 'networks', 'conformance')]);
  const results = [];
  let ok = true;
  for (const file of files) {
    const response = kernel.run({
      command: 'conformance',
      name: path.relative(root, file),
      suite: readFileSync(file, 'utf8'),
      base,
    });
    ok &&= response.ok === true && response.all_passed === true;
    results.push({ suite: path.relative(root, file), response });
  }
  return { ok, results };
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const options = parseArgs(process.argv.slice(2));
  const { ok, results } = await runConformance(options);
  if (options.json) {
    console.log(JSON.stringify(results));
  } else {
    for (const { suite, response } of results) {
      if (response.ok) {
        process.stdout.write(`${suite}\n${response.summary}`);
      } else {
        process.stderr.write(`${suite}: ${response.error}\n`);
      }
    }
  }
  process.exit(ok ? 0 : 1);
}
