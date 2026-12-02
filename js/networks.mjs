// Load `.lino` networks the way the Rust CLI does: a file is one context
// named after its stem, a directory is one context per file named after the
// relative path with dots (`theories/zfc.lino` -> `theories.zfc`), and
// `name=path` overrides the context name of a file.

import { readdirSync, readFileSync, statSync, existsSync } from 'node:fs';
import path from 'node:path';

function linoFiles(target, out) {
  if (statSync(target).isDirectory()) {
    const entries = readdirSync(target).sort();
    for (const entry of entries) {
      const full = path.join(target, entry);
      if (statSync(full).isDirectory() || entry.endsWith('.lino')) {
        linoFiles(full, out);
      }
    }
  } else {
    out.push(target);
  }
  return out;
}

/** Context name of `file` relative to the directory `root`. */
export function contextName(root, file) {
  const rel = path.relative(root, file).replace(/\.lino$/u, '');
  return rel.split(path.sep).join('.');
}

/**
 * Expand one spec into `{ name, text }` entries.
 *
 * @param {string} spec file, directory or `name=path`
 * @returns {{ name: string, text: string }[]}
 */
export function loadSpec(spec) {
  let name = null;
  let target = spec;
  const eq = spec.indexOf('=');
  if (eq > 0 && !existsSync(spec)) {
    name = spec.slice(0, eq);
    target = spec.slice(eq + 1);
  }
  const files = linoFiles(target, []);
  if (files.length === 0) {
    throw new Error(`${target}: no .lino files`);
  }
  const isDir = statSync(target).isDirectory();
  return files.map((file) => {
    let context;
    if (isDir) {
      const rel = contextName(target, file);
      context = name === null ? rel : `${name}.${rel}`;
    } else if (name !== null) {
      context = name;
    } else {
      context = path.basename(file, '.lino');
    }
    return { name: context, text: readFileSync(file, 'utf8') };
  });
}

/** Expand several specs, in order. */
export function loadSpecs(specs) {
  return specs.flatMap(loadSpec);
}

/** Suite files below the given files or directories, sorted. */
export function suiteFiles(targets) {
  return targets.flatMap((t) => linoFiles(t, []));
}
