import assert from 'node:assert/strict';
import test from 'node:test';
import { indexFacts, neighborhood, overview } from '../src/browser/model.mjs';

const graph = (pairs) =>
  indexFacts(pairs.map(([source, target]) => ({ source, target, anonymous: true })));

test('overview distinguishes cycles from bridges between separate cycles', () => {
  const model = graph([
    ['a', 'b'],
    ['b', 'a'],
    ['b', 'c'],
    ['c', 'd'],
    ['d', 'c'],
    ['d', 'e'],
    ['e', 'e'],
  ]);
  assert.deepEqual(
    model.edges.map(({ cycle }) => cycle),
    [true, true, false, true, true, false, true],
  );
  assert.equal(neighborhood(model, 'b', 'out').find(({ to }) => to === 'c').cycle, false);
  assert.equal(overview(model, model.byId.get('a')).nodes.length, 5);
});

test('large imported overviews are progressive and keep the selected concept', () => {
  const model = graph(Array.from({ length: 5000 }, (_, index) => [`n${index}`, `n${index + 1}`]));
  const selected = model.byId.get('n5000');
  const initial = overview(model, selected);
  assert.equal(initial.nodes.length, 200);
  assert.ok(initial.nodes.includes(selected));
  const visible = new Set(initial.nodes.map(({ id }) => id));
  assert.ok(initial.edges.every(({ from, to }) => visible.has(from) && visible.has(to)));
  assert.ok(model.edges.every(({ cycle }) => !cycle));
  assert.equal(overview(model, selected, 400).nodes.length, 400);
});
