/** Build a directed graph from definition words and typed catalog relationships. */
export function catalogGraph(catalog) {
  const names = new Set(catalog.concepts.map(({ name }) => name));
  const ids = new Map(catalog.concepts.map(({ id, name }) => [id, name]));
  const bySource = new Map(catalog.concepts.map(({ name }) => [name, new Map()]));
  const add = (from, to, kind) => {
    if (!names.has(from) || !names.has(to)) return;
    const targets = bySource.get(from);
    if (!targets.has(to)) targets.set(to, new Set());
    targets.get(to).add(kind);
  };
  for (const { name, definitions } of catalog.concepts) {
    for (const { words } of definitions) {
      for (const word of words) add(name, word, 'definition');
    }
  }
  for (const { from, to, kind } of catalog.relationships) {
    add(ids.get(from), ids.get(to), kind);
  }
  return [...bySource].flatMap(([source, targets]) =>
    [...targets].map(([target, kinds]) => ({
      source,
      target,
      kinds: [...kinds],
      cycle: reaches(target, source, bySource),
    })),
  );
}

function reaches(start, goal, adjacency) {
  const pending = [start];
  const seen = new Set();
  while (pending.length > 0) {
    const next = pending.pop();
    if (next === goal) return true;
    if (seen.has(next)) continue;
    seen.add(next);
    for (const neighbor of adjacency.get(next).keys()) pending.push(neighbor);
  }
  return false;
}

export function graphSelection(concepts, edges, selected, all) {
  const names = new Set(all ? concepts.map(({ name }) => name) : [selected]);
  for (const { source, target } of edges) {
    if (source === selected) names.add(target);
    if (target === selected) names.add(source);
  }
  return {
    nodes: concepts.filter(({ name }) => names.has(name)),
    edges: edges.filter(({ source, target }) => names.has(source) && names.has(target)),
  };
}
