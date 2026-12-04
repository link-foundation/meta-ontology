import { strict as assert } from 'node:assert';
import { test } from 'node:test';
import { catalogGraph, graphSelection } from '../src/graph.mjs';

const concepts = [
  { id: 'a', name: 'link', definitions: [{ words: ['node', 'not-a-concept'] }] },
  { id: 'b', name: 'node', definitions: [] },
  { id: 'c', name: 'orphan', definitions: [] },
];

test('marks directed cycles, merges duplicate links, and keeps isolated concepts', () => {
  const edges = catalogGraph({
    concepts,
    relationships: [
      { from: 'a', to: 'b', kind: 'related' },
      { from: 'b', to: 'a', kind: 'narrows' },
      { from: 'b', to: 'c', kind: 'related' },
      { from: 'c', to: 'c', kind: 'defines' },
    ],
  });
  assert.deepEqual(
    edges.map(({ source, target, cycle }) => [source, target, cycle]),
    [
      ['link', 'node', true],
      ['node', 'link', true],
      ['node', 'orphan', false],
      ['orphan', 'orphan', true],
    ],
  );
  assert.deepEqual(edges[0].kinds, ['definition', 'related']);
  assert.deepEqual(
    graphSelection(concepts, edges, 'link', false).nodes.map(({ name }) => name),
    ['link', 'node'],
  );
  assert.equal(graphSelection(concepts, [], 'node', true).nodes.length, 3);
});
