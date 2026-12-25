import assert from 'node:assert/strict';
import { test } from 'node:test';
import { openCatalog } from '../src/catalog.mjs';

test('structural references retain positions even when unresolved or repeated', () => {
  const concepts = ['link', 'thing'].map((name) => ({ name, id: 'id:' + name, definitions: [] }));
  concepts[0].structural_definitions = [
    {
      children: [
        { reference: { name: 'thing', id: 'id:thing' } },
        {
          link: [
            { reference: { name: 'missing' } },
            { literal: 'link' },
            { reference: { name: 'thing', id: 'id:thing' } },
          ],
        },
      ],
    },
  ];
  const catalog = openCatalog({ schema_version: 1, concepts, relationships: [] });
  assert.deepEqual(catalog.definitionEdges('id:link'), [
    {
      concept: 'link',
      definition_index: 0,
      target: 'thing',
      target_id: 'id:thing',
      child_path: [0],
    },
    { concept: 'link', definition_index: 0, target: 'missing', child_path: [1, 0] },
    {
      concept: 'link',
      definition_index: 0,
      target: 'thing',
      target_id: 'id:thing',
      child_path: [1, 2],
    },
  ]);
  assert.deepEqual(catalog.definitionEdges('thing'), []);
  assert.deepEqual(catalog.graph().edges, [{ source: 'link', target: 'thing' }]);
});

test('a recursive walk expands a shared target once and keeps its back edge', () => {
  const concepts = [
    ['link', ['pair', 'pair']],
    ['pair', ['link']],
  ].map(([name, targets]) => ({
    name,
    id: 'id:' + name,
    definitions: [],
    structural_definitions: [{ children: targets.map((name) => ({ reference: { name } })) }],
  }));
  const catalog = openCatalog({ schema_version: 1, concepts, relationships: [] });
  assert.deepEqual(catalog.walkDefinitionEdges('link'), [
    ...catalog.definitionEdges('link'),
    ...catalog.definitionEdges('pair'),
  ]);
});
