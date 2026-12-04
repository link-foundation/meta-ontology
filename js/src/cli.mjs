#!/usr/bin/env node
import { readFile } from 'node:fs/promises';
import { parseArgs } from 'node:util';
import { loadKernel } from '../kernel.mjs';
import { openCatalog } from './catalog.mjs';

const usage = `Usage: meta-ontology-js [--catalog path] [--wasm path] <command>

  list                     List concept names
  show <name>              Show definitions, mappings and exponents
  mappings <name>          Show cross-ontology mappings as JSON
  graph [--json]           Export the directed graph
  dot                      Export the graph as Graphviz DOT
  search <query>           Search the catalog
  langs                    List catalog languages
  export-json              Emit the versioned interchange document
  kernel [file|-]          Run a JSON kernel request from a file or stdin
  serve [--host] [--port]  Serve the catalog and kernel over HTTP`;

async function readStdin() {
  process.stdin.setEncoding('utf8');
  let body = '';
  for await (const chunk of process.stdin) body += chunk;
  return body;
}

async function main() {
  const {
    values,
    positionals: [command, ...args],
  } = parseArgs({
    allowPositionals: true,
    options: {
      catalog: { type: 'string' },
      wasm: { type: 'string' },
      host: { type: 'string' },
      port: { type: 'string' },
      json: { type: 'boolean' },
      help: { type: 'boolean', short: 'h' },
    },
  });
  if (values.help || !command) {
    console.log(usage);
    return;
  }
  if (command === 'kernel') {
    if (args.length > 1) throw new Error('kernel accepts one request file');
    const kernel = await loadKernel(values.wasm);
    const text = args[0] && args[0] !== '-' ? await readFile(args[0], 'utf8') : await readStdin();
    const result = kernel.runJson(text);
    console.log(result);
    if (!JSON.parse(result).ok) process.exitCode = 1;
    return;
  }
  const document = JSON.parse(
    await readFile(
      values.catalog ??
        process.env.META_ONTOLOGY_CATALOG ??
        new URL('../catalog.json', import.meta.url),
      'utf8',
    ),
  );
  const catalog = openCatalog(document);
  switch (command) {
    case 'list':
      console.log(document.concepts.map(({ name }) => name).join('\n'));
      break;
    case 'show':
    case 'mappings': {
      const concept = catalog.find(args[0]);
      if (!concept) throw new Error(`unknown concept: ${args[0] ?? '(missing)'}`);
      console.log(
        command === 'mappings'
          ? JSON.stringify(concept.mappings)
          : JSON.stringify(concept, null, 2),
      );
      break;
    }
    case 'graph':
    case 'dot': {
      const graph = catalog.graph();
      if (command === 'graph' && values.json) {
        console.log(JSON.stringify(graph));
        break;
      }
      const quote = (name) => JSON.stringify(name);
      console.log('digraph ontology {');
      for (const { name } of graph.nodes) console.log(`  ${quote(name)};`);
      for (const { source, target } of graph.edges)
        console.log(`  ${quote(source)} -> ${quote(target)};`);
      console.log('}');
      break;
    }
    case 'search':
      console.log(JSON.stringify(catalog.search(args.join(' '))));
      break;
    case 'langs':
      console.log(document.languages.join('\n'));
      break;
    case 'export-json':
      console.log(JSON.stringify(document));
      break;
    case 'serve': {
      const { createOntologyServer } = await import('./service.mjs');
      const kernel = await loadKernel(values.wasm);
      const host = values.host ?? process.env.META_ONTOLOGY_HOST ?? '127.0.0.1';
      const port = Number(values.port ?? process.env.META_ONTOLOGY_PORT ?? 3000);
      if (!Number.isInteger(port) || port < 0 || port > 65535) throw new Error('invalid port');
      const server = createOntologyServer(catalog, kernel);
      server.once('error', (error) => {
        console.error(error.message);
        process.exitCode = 1;
      });
      server.listen(port, host, () =>
        console.error(`Listening on http://${host}:${server.address().port}`),
      );
      break;
    }
    default:
      throw new Error(`unknown command: ${command}`);
  }
}

main().catch((error) => {
  console.error(error.message);
  process.exitCode = 1;
});
