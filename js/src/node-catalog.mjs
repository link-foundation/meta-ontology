import { readFile } from 'node:fs/promises';

export { openCatalog, fetchCatalog, queryCatalog } from './catalog.mjs';

/** Read the shipped interchange catalog or a caller-provided JSON snapshot. */
export async function loadCatalog(file = new URL('../catalog.json', import.meta.url)) {
  const catalog = JSON.parse(await readFile(file, 'utf8'));
  if (!Array.isArray(catalog.concepts) || !Array.isArray(catalog.relationships)) {
    throw new Error('Expected a meta-ontology interchange catalog');
  }
  return catalog;
}
