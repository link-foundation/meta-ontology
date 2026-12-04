const compare = (a, b) => a.localeCompare(b, 'en');

export function indexCatalog(catalog, language = 'en') {
  const nodes = catalog.concepts.map((concept) => ({
    ...concept,
    label: concept.exponents[language] || concept.label || concept.name,
  }));
  const byName = new Map(nodes.map((concept) => [concept.name, concept.id]));
  const edges = [...catalog.relationships];
  for (const concept of nodes) {
    for (const definition of concept.definitions) {
      for (const word of new Set(definition.words)) {
        const to = byName.get(word);
        if (to) edges.push({ from: concept.id, to, kind: 'definition-word' });
      }
    }
  }
  return indexGraph(nodes, edges);
}

export function indexFacts(facts) {
  const nodes = new Map();
  const edges = [];
  function node(name) {
    if (!nodes.has(name)) nodes.set(name, { id: name, name, label: name, facts: [] });
    return nodes.get(name);
  }
  for (const fact of facts) {
    const source = node(fact.source);
    const target = node(fact.target);
    if (fact.anonymous) {
      source.facts.push(fact);
      edges.push({ from: source.id, to: target.id, kind: 'target' });
    } else {
      node(fact.id).facts.push(fact);
      edges.push({ from: fact.id, to: source.id, kind: 'source' });
      edges.push({ from: fact.id, to: target.id, kind: 'target' });
    }
  }
  return indexGraph(
    [...nodes.values()].sort((a, b) => compare(a.name, b.name)),
    edges,
  );
}

function indexGraph(nodes, rawEdges) {
  const byId = new Map(nodes.map((node) => [node.id, node]));
  const incoming = new Map(nodes.map(({ id }) => [id, []]));
  const outgoing = new Map(nodes.map(({ id }) => [id, []]));
  const unique = new Set();
  const edges = [];
  for (const edge of rawEdges) {
    if (!byId.has(edge.from) || !byId.has(edge.to)) continue;
    const key = JSON.stringify([edge.from, edge.to, edge.kind]);
    if (unique.has(key)) continue;
    unique.add(key);
    const indexed = { ...edge, key };
    edges.push(indexed);
    incoming.get(edge.to).push(indexed);
    outgoing.get(edge.from).push(indexed);
  }
  return { nodes, byId, incoming, outgoing, edges };
}

function reaches(model, from, to) {
  const seen = new Set([from]);
  const pending = [from];
  while (pending.length) {
    const id = pending.pop();
    if (id === to) return true;
    for (const edge of model.outgoing.get(id)) {
      if (!seen.has(edge.to)) {
        seen.add(edge.to);
        pending.push(edge.to);
      }
    }
  }
  return false;
}

export function neighborhood(model, id, direction = 'both') {
  const adjacent = [
    ...(direction !== 'out' ? model.incoming.get(id) : []),
    ...(direction !== 'in' ? model.outgoing.get(id) : []),
  ];
  const seen = new Set();
  const cycles = new Map();
  return adjacent.flatMap((edge) => {
    if (seen.has(edge.key)) return [];
    seen.add(edge.key);
    const outgoing = edge.from === id;
    const other = outgoing ? edge.to : edge.from;
    const cacheKey = JSON.stringify([other, outgoing]);
    if (!cycles.has(cacheKey)) cycles.set(cacheKey, reaches(model, edge.to, edge.from));
    return [{ ...edge, outgoing, other, cycle: cycles.get(cacheKey) }];
  });
}

export function filterNodes(model, query) {
  const words = query.trim().toLowerCase().split(/\s+/).filter(Boolean);
  return model.nodes.filter((node) => {
    const haystack = [
      node.name,
      node.label,
      ...(node.aliases ?? []),
      ...(node.allolexes ?? []),
      node.origin,
      ...(node.definitions ?? []).map(({ words: definition }) => definition.join(' ')),
      ...(node.mappings ?? []).map(({ external }) => external),
      ...Object.values(node.exponents ?? {}),
    ]
      .join(' ')
      .toLowerCase();
    return words.every((word) => haystack.includes(word));
  });
}
