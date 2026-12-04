#!/usr/bin/env node
import { parseArgs } from 'node:util';
import { readFile } from 'node:fs/promises';
import { existsSync } from 'node:fs';
import { createInterface } from 'node:readline';

import { loadKernel } from './kernel.mjs';
import { loadCatalog, openCatalog, queryCatalog } from './node-catalog.mjs';
import { loadSpecs } from './networks.mjs';

const help = `Usage: meta-ontology-js [options] <command>

  list / show <id> / langs / export-json / json-schema
  graph [--json] / dot
  search <query> / neighbors <id> / mappings <id> / exponents <id>
  kernel api                         Read one JSON request per line on stdin
  kernel [file|-]                    Run a whole JSON request from a file or stdin
  kernel <command> [request.json]    Run one kernel command from JSON or --network
  serve                              Start the HTTP service

Options:
  --catalog <file>   Interchange JSON snapshot (META_ONTOLOGY_CATALOG)
  --bind <address>   Address and port for serve (META_ONTOLOGY_BIND)
  --host / --port    Separate serve address options (META_ONTOLOGY_HOST / PORT)
  --wasm <file>      Override the WebAssembly module
  --network, -n     Input .lino file, directory, or name=path (repeatable)
  --limit <number>  Maximum search results (up to 250)
  --lino            Return catalog queries in Links Notation
  --help            Show help
`;

const print = (value) => process.stdout.write(`${JSON.stringify(value, null, 2)}\n`);

async function kernelCommand(command, file, options) {
  const kernel = await loadKernel(options.wasm);
  if (command === 'api') {
    for await (const line of createInterface({ input: process.stdin, crlfDelay: Infinity })) {
      if (line.trim()) process.stdout.write(`${kernel.runJson(line)}\n`);
    }
    return;
  }
  if (!command || command === '-' || (!file && existsSync(command))) {
    let text = '';
    if (command && command !== '-') text = await readFile(command, 'utf8');
    else {
      process.stdin.setEncoding('utf8');
      for await (const chunk of process.stdin) text += chunk;
    }
    const result = kernel.runJson(text);
    process.stdout.write(`${result}\n`);
    if (!JSON.parse(result).ok) process.exitCode = 1;
    return;
  }
  const input = file ? JSON.parse(await readFile(file, 'utf8')) : {};
  const request = { ...input, command };
  if (options.network) request.network = loadSpecs(options.network);
  const result = kernel.run(request);
  print(result);
  if (!result.ok || result.all_passed === false) process.exitCode = 1;
}

async function main() {
  const {
    positionals: [command, ...args],
    values,
  } = parseArgs({
    options: {
      catalog: { type: 'string' },
      bind: { type: 'string' },
      host: { type: 'string' },
      port: { type: 'string' },
      wasm: { type: 'string' },
      network: { type: 'string', multiple: true, short: 'n' },
      limit: { type: 'string' },
      lino: { type: 'boolean' },
      json: { type: 'boolean' },
      help: { type: 'boolean', short: 'h' },
      version: { type: 'boolean', short: 'V' },
    },
    allowPositionals: true,
  });
  const [arg, file] = args;
  const catalogFile = values.catalog ?? process.env.META_ONTOLOGY_CATALOG;
  if (values.version) {
    const manifest = JSON.parse(
      await readFile(new URL('../package.json', import.meta.url), 'utf8'),
    );
    console.log(`meta-ontology-js ${manifest.version}`);
    return;
  }
  if (values.help || !command) {
    process.stdout.write(help);
    return;
  }
  if (command === 'kernel') {
    await kernelCommand(arg, file, values);
    return;
  }
  if (command === 'serve') {
    const { listen } = await import('./service.mjs');
    const host = values.host ?? process.env.META_ONTOLOGY_HOST ?? '127.0.0.1';
    const port = values.port ?? process.env.META_ONTOLOGY_PORT ?? '3000';
    const separateAddress = `${host.includes(':') ? `[${host}]` : host}:${port}`;
    await listen({
      catalogFile,
      wasm: values.wasm,
      bind:
        values.bind ??
        (values.host !== undefined || values.port !== undefined
          ? separateAddress
          : (process.env.META_ONTOLOGY_BIND ?? separateAddress)),
    });
    return;
  }
  if (command === 'json-schema') {
    process.stdout.write(await readFile(new URL('../schema.json', import.meta.url), 'utf8'));
    return;
  }
  const catalog = await loadCatalog(catalogFile);
  if (command === 'list' || command === 'langs') {
    for (const word of command === 'list'
      ? catalog.concepts.map(({ name }) => name)
      : catalog.languages)
      console.log(word);
    return;
  }
  if (command === 'graph' || command === 'dot') {
    const graph = openCatalog(catalog).graph();
    if (values.json && command === 'graph') print(graph);
    else {
      console.log('digraph ontology {');
      for (const { name } of graph.nodes) console.log(`  ${JSON.stringify(name)};`);
      for (const { source, target } of graph.edges)
        console.log(`  ${JSON.stringify(source)} -> ${JSON.stringify(target)};`);
      console.log('}');
    }
    return;
  }
  const routes = {
    'export-json': ['catalog'],
    show: ['concepts', arg],
    search: ['search'],
    neighbors: ['neighbors', arg],
    mappings: ['mappings', arg],
    exponents: ['exponents', arg],
  };
  if (!Object.hasOwn(routes, command)) throw new Error(`Unknown command: ${command}`);
  const route = routes[command];
  if (route.includes(undefined) || (command === 'search' && arg === undefined))
    throw new Error(`${command} requires an argument`);
  const kernel = await loadKernel(values.wasm);
  const response = queryCatalog(
    kernel,
    catalog,
    route,
    { q: command === 'search' ? args.join(' ') : arg, limit: values.limit },
    values.lino,
  );
  if (!response.ok) throw new Error(JSON.parse(response.body).error);
  if (values.lino) process.stdout.write(response.body);
  else print(JSON.parse(response.body));
}

main().catch((error) => {
  console.error(error.message);
  process.exitCode = 1;
});
