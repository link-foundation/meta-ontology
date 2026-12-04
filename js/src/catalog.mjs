/** Query an interchange snapshot with the same catalog implementation as the Rust service. */
export function queryCatalog(kernel, catalog, path, query = {}, lino = false) {
  const result = kernel.run({ command: 'catalog', catalog, path, query, lino });
  if (!result.status) throw new Error(result.error ?? 'Invalid catalog response');
  return result;
}

/** Fetch the catalog snapshot shipped with the browser build or npm package. */
export async function fetchCatalog(url = new URL('../catalog.json', import.meta.url)) {
  const response = await fetch(url);
  if (!response.ok) throw new Error(`Catalog download failed (HTTP ${response.status})`);
  return response.json();
}
