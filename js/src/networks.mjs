// Load networks the way the Rust CLI does: a file is one context named
// after its stem, a directory is one context per file named after the
// relative path with dots (`theories/zfc.lino` -> `theories.zfc`), and
// `name=path` overrides the context name of a file.
//
// A file in a foreign ontology format is loaded with its `file` name beside
// its text, which is what asks the kernel host to import it first; the
// files of a named directory (`sumo=dir/`) share the namespace `sumo`.

import { readdirSync, readFileSync, statSync, existsSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

/** Extensions read out of a directory beside its `.lino` files. */
const ONTOLOGY_EXTENSIONS = ['nt', 'nq', 'ttl', 'rdf', 'owl', 'jsonld', 'kif'];
/** Extensions that are a foreign format only when the file is named. */
const NAMED_EXTENSIONS = ['json', 'csv', 'tsv', 'xml', 'txt'];
const FRAMENET = 'http://framenet.icsi.berkeley.edu';

function extension(file) {
  return path.extname(file).slice(1).toLowerCase();
}

/** True when an XML text is a FrameNet document rather than RDF/XML. */
function looksLikeFrameNet(text) {
  const head = text.slice(0, 4096);
  return head.includes(FRAMENET) && !head.includes('rdf:RDF');
}

function files(target, out, known) {
  if (statSync(target).isDirectory()) {
    const entries = readdirSync(target).sort();
    for (const entry of entries) {
      const full = path.join(target, entry);
      if (statSync(full).isDirectory() || known(entry)) {
        files(full, out, known);
      }
    }
  } else {
    out.push(target);
  }
  return out;
}

const linoFiles = (target, out) => files(target, out, (entry) => entry.endsWith('.lino'));
const networkFiles = (target, out) =>
  files(target, out, (entry) => {
    const ext = path.extname(entry).slice(1);
    return (
      ext === 'lino' ||
      ext.toLowerCase() === 'xml' ||
      ONTOLOGY_EXTENSIONS.includes(ext.toLowerCase())
    );
  });

/** Context name of `file` relative to the directory `root`. */
export function contextName(root, file) {
  const rel = path.relative(root, file).replace(/\.[^./\\]*$/u, '');
  return rel.split(path.sep).join('.');
}

/**
 * Expand one spec into `{ name, text }` entries; the entry of a foreign
 * file also has `file` (and `namespace`, in a named directory).
 *
 * @param {string} spec file, directory or `name=path`
 * @returns {{ name: string, text: string, file?: string, namespace?: string }[]}
 */
export function loadSpec(spec) {
  let name = null;
  let target = spec;
  const eq = spec.indexOf('=');
  if (eq > 0 && !existsSync(spec)) {
    name = spec.slice(0, eq);
    target = spec.slice(eq + 1);
  }
  const found = networkFiles(target, []);
  if (found.length === 0) {
    throw new Error(`${target}: no .lino files`);
  }
  const isDir = statSync(target).isDirectory();
  const entries = [];
  for (const file of found) {
    const text = readFileSync(file, 'utf8');
    const ext = extension(file);
    if (isDir && ext === 'xml' && !looksLikeFrameNet(text)) {
      continue;
    }
    let context;
    if (isDir) {
      const rel = contextName(target, file);
      context = name === null ? rel : `${name}.${rel}`;
    } else if (name !== null) {
      context = name;
    } else {
      context = path.basename(file, path.extname(file));
    }
    const entry = { name: context, text };
    if (ONTOLOGY_EXTENSIONS.includes(ext) || NAMED_EXTENSIONS.includes(ext)) {
      entry.file = path.basename(file);
      if (isDir && name !== null) {
        entry.namespace = name;
      }
    }
    entries.push(entry);
  }
  return entries;
}

/** Expand several specs, in order. */
export function loadSpecs(specs) {
  return specs.flatMap(loadSpec);
}

/** Suite files below the given files or directories, sorted. */
export function suiteFiles(targets) {
  return targets.flatMap((t) => linoFiles(t, []));
}

/** Packaged ontology data, including the bootstrap conformance suite. */
export const BUNDLED_NETWORKS = new URL('../networks/', import.meta.url);

/** Read the networks shipped in the installed package without a source checkout. */
export function loadBundledNetworks() {
  return loadSpec(fileURLToPath(BUNDLED_NETWORKS));
}
