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
  const components = strongComponents(nodes, incoming, outgoing);
  for (const edge of edges) edge.cycle = components.get(edge.from) === components.get(edge.to);
  return { nodes, byId, incoming, outgoing, edges };
}

// Iterative Kosaraju traversal: mark every cycle in O(nodes + edges), including
// imported networks whose depth would overflow a recursive traversal.
function strongComponents(nodes, incoming, outgoing) {
  const seen = new Set();
  const order = [];
  for (const { id } of nodes) {
    if (seen.has(id)) continue;
    seen.add(id);
    const pending = [[id, 0]];
    while (pending.length) {
      const frame = pending.at(-1);
      const edge = outgoing.get(frame[0])[frame[1]++];
      if (!edge) {
        order.push(frame[0]);
        pending.pop();
      } else if (!seen.has(edge.to)) {
        seen.add(edge.to);
        pending.push([edge.to, 0]);
      }
    }
  }
  const components = new Map();
  for (const root of order.reverse()) {
    if (components.has(root)) continue;
    components.set(root, root);
    const pending = [root];
    while (pending.length) {
      for (const { from } of incoming.get(pending.pop())) {
        if (components.has(from)) continue;
        components.set(from, root);
        pending.push(from);
      }
    }
  }
  return components;
}

export function overview(model, selected, limit = 200) {
  const nodes = model.nodes.slice(0, limit);
  if (!nodes.some(({ id }) => id === selected.id)) nodes[nodes.length - 1] = selected;
  const visible = new Set(nodes.map(({ id }) => id));
  return {
    nodes,
    edges: model.edges.filter(({ from, to }) => visible.has(from) && visible.has(to)),
  };
}

export function neighborhood(model, id, direction = 'both') {
  const adjacent = [
    ...(direction !== 'out' ? model.incoming.get(id) : []),
    ...(direction !== 'in' ? model.outgoing.get(id) : []),
  ];
  const seen = new Set();
  return adjacent.flatMap((edge) => {
    if (seen.has(edge.key)) return [];
    seen.add(edge.key);
    const outgoing = edge.from === id;
    const other = outgoing ? edge.to : edge.from;
    return [{ ...edge, outgoing, other }];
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
