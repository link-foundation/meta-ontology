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

// Only explicit references are edges. Preserve occurrence order and positions.
function* references(children, path = []) {
  for (const [index, node] of children.entries()) {
    const childPath = [...path, index];
    if (node.link) yield* references(node.link, childPath);
    else if (node.reference) {
      const { name, id } = node.reference;
      yield { target: name, child_path: childPath, ...(id && { target_id: id }) };
    }
  }
}

function* definitionEdges(concept) {
  for (const [index, definition] of (concept.structural_definitions ?? []).entries()) {
    for (const edge of references(definition.children)) {
      yield { concept: concept.name, definition_index: index, ...edge };
    }
  }
}

/** Read-only queries over the Rust catalog's versioned interchange document. */
export function openCatalog(document) {
  if (
    document.schema_version !== 1 ||
    !Array.isArray(document.concepts) ||
    !Array.isArray(document.relationships)
  ) {
    throw new Error('expected a version 1 catalog document');
  }
  const concepts = [...document.concepts].sort((a, b) => compare(a.name, b.name));
  const byName = new Map(concepts.map((concept) => [concept.name, concept]));
  const byId = new Map(concepts.map((concept) => [concept.id, concept]));
  const find = (key) => byName.get(key) ?? byId.get(key);
  const outgoing = new Map(concepts.map(({ name }) => [name, new Set()]));
  const incoming = new Map(concepts.map(({ name }) => [name, new Set()]));

  function connect(from, to) {
    if (!outgoing.has(from) || !incoming.has(to)) return;
    outgoing.get(from).add(to);
    incoming.get(to).add(from);
  }

  for (const concept of concepts) {
    const { name, definitions } = concept;
    for (const { target } of definitionEdges(concept)) connect(name, target);
    for (const { words } of definitions) {
      for (const word of words) connect(name, word);
    }
  }
  for (const { from, to } of document.relationships) {
    connect(byId.get(from)?.name, byId.get(to)?.name);
  }

  return {
    document,
    find,
    definitionEdges(key) {
      const concept = find(key);
      return concept && [...definitionEdges(concept)];
    },
    walkDefinitionEdges(key) {
      const root = find(key);
      if (!root) return undefined;
      const pending = new Set([root]);
      const edges = [];
      // Set iteration visits newly added concepts once, in discovery order.
      for (const concept of pending) {
        for (const edge of definitionEdges(concept)) {
          edges.push(edge);
          const target = byName.get(edge.target);
          if (target) pending.add(target);
        }
      }
      return edges;
    },
    graph() {
      return {
        nodes: concepts.map(({ name, id }) => ({ name, id })),
        edges: concepts.flatMap(({ name: source }) =>
          [...outgoing.get(source)].sort(compare).map((target) => ({ source, target })),
        ),
      };
    },
    list({ after = null, limit = 50 } = {}) {
      const limitCount = Math.min(250, Math.max(1, limit));
      const items = concepts
        .filter(({ name }) => after === null || compare(name, after) > 0)
        .slice(0, limitCount + 1);
      const next = items.length > limitCount ? items[limitCount - 1].name : null;
      return { items: items.slice(0, limitCount), next };
    },
    neighbors(key, direction = 'both') {
      const concept = find(key);
      if (!concept) return undefined;
      const inLinks = incoming.get(concept.name);
      const outLinks = outgoing.get(concept.name);
      return concepts.flatMap((neighbor) => {
        const inLink = inLinks.has(neighbor.name);
        const outLink = outLinks.has(neighbor.name);
        if (!(direction !== 'out' && inLink) && !(direction !== 'in' && outLink)) return [];
        return [{ concept: neighbor, incoming: inLink, outgoing: outLink }];
      });
    },
    search(query, limit = 20) {
      const needle = query.trim().toLowerCase();
      if (!needle) return [];
      return concepts
        .map((concept) => ({ concept, score: rank(concept, needle) }))
        .filter(({ score }) => score > 0)
        .sort((a, b) => b.score - a.score || compare(a.concept.name, b.concept.name))
        .slice(0, Math.min(250, limit));
    },
  };
}

function compare(a, b) {
  for (let i = 0; i < Math.min(a.length, b.length);) {
    const left = a.codePointAt(i);
    const right = b.codePointAt(i);
    if (left !== right) return left - right;
    i += left > 0xffff ? 2 : 1;
  }
  return a.length - b.length;
}

function rank(concept, needle) {
  const { name, id, label, aliases, allolexes, definitions } = concept;
  const identities = [name.toLowerCase(), id.toLowerCase()];
  const heading = label.toLowerCase();
  const contains = (text) => text.toLowerCase().includes(needle);
  const identityScore = identities.includes(needle) ? 100 : identities.some(contains) ? 50 : 0;
  const labelScore = heading === needle ? 80 : contains(heading) ? 40 : 0;
  const aliasScore = [...aliases, ...allolexes].some(contains) ? 30 : 0;
  const definitionScore = definitions.some(({ words }) => contains(words.join(' '))) ? 20 : 0;
  return identityScore + labelScore + aliasScore + definitionScore;
}
