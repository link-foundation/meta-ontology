import assert from 'node:assert/strict';
import { spawn, execFileSync } from 'node:child_process';
import { once } from 'node:events';
import { fileURLToPath } from 'node:url';
import { createInterface } from 'node:readline';
import test from 'node:test';

import { createService } from '../src/service.mjs';
import { loadCatalog, queryCatalog } from '../src/node-catalog.mjs';
import { loadKernel } from '../src/kernel.mjs';
import { DEFAULT_BIN, runNative } from './parity.mjs';

const cli = fileURLToPath(new URL('../src/cli.mjs', import.meta.url));

test('the JavaScript package exposes the catalog through its CLI and library', async () => {
  const snapshot = await loadCatalog();
  const kernel = await loadKernel();
  const response = queryCatalog(kernel, snapshot, ['concepts', 'thing']);
  assert.equal(response.status, 200);
  assert.equal(JSON.parse(response.body).name, 'thing');
  const result = execFileSync(process.execPath, [cli, 'show', 'thing'], { encoding: 'utf8' });
  assert.deepEqual(JSON.parse(result), JSON.parse(response.body));
  const inspect = { command: 'inspect', network: 'anchor: anchor anchor\n' };
  const raw = execFileSync(process.execPath, [cli, 'kernel', 'api'], {
    encoding: 'utf8',
    input: JSON.stringify(inspect),
  });
  assert.deepEqual(JSON.parse(raw), {
    ok: true,
    foundation: 'core',
    facts: [
      { id: 'anchor', source: 'anchor', target: 'anchor', context: 'input', anonymous: false },
    ],
  });
});

async function startNative(t) {
  const child = spawn(DEFAULT_BIN, ['serve', '--bind', '127.0.0.1:0'], {
    stdio: ['ignore', 'ignore', 'pipe'],
  });
  const lines = createInterface({ input: child.stderr });
  t.after(async () => {
    const exited = once(child, 'close');
    if (child.exitCode === null && child.signalCode === null) child.kill();
    else return;
    await exited;
  });
  const address = await Promise.race([
    once(lines, 'line').then(([line]) => line.match(/http:\/\/\S+/)?.[0]),
    once(child, 'exit').then(() => null),
  ]);
  assert.ok(address, 'the native service reported its listening address');
  return address;
}

async function startNode(t) {
  const server = await createService();
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  t.after(() => new Promise((resolve) => server.close(resolve)));
  return `http://127.0.0.1:${server.address().port}`;
}

test('native and JavaScript HTTP endpoints share catalog semantics and the kernel API', async (t) => {
  const [native, node] = await Promise.all([startNative(t), startNode(t)]);
  async function get(url, path, headers) {
    const response = await fetch(url + path, { headers });
    const type = response.headers.get('content-type');
    return [
      response.status,
      type,
      type === 'application/json' ? await response.json() : await response.text(),
    ];
  }
  for (const [path, status, headers] of [
    ['/healthz', 200],
    ['/catalog', 200],
    ['/concepts?limit=2', 200],
    ['/concepts?limit=2&after=about', 200],
    ['/concepts/%74hing', 200],
    ['/concepts/thing/neighbors?dir=in', 200],
    ['/neighbors/thing?dir=out', 200],
    ['/mappings/thing', 200],
    ['/exponents/i?lang=es', 200],
    ['/search?q=thing', 200],
    ['/concepts/thing', 200, { accept: 'text/lino' }],
    ['/concepts/no-such-concept', 404],
    ['/concepts?limit=invalid', 400],
    ['/concepts/thing/neighbors?dir=left', 400],
    ['/%C3', 400],
    ['/kernel', 405],
  ]) {
    const [rustReply, nodeReply] = await Promise.all([
      get(native, path, headers),
      get(node, path, headers),
    ]);
    assert.equal(rustReply[0], status, path);
    assert.deepEqual(nodeReply, rustReply, path);
    if (headers?.accept === 'text/lino') assert.match(rustReply[1], /^text\/lino/);
    if (path === '/search?q=thing') assert.equal(rustReply[2][0].concept.name, 'thing');
  }
  const network = 'anchor: anchor anchor\n';
  const requests = [
    { command: 'inspect', network },
    { command: 'prove', network, goal: network.trim() },
    { command: 'merge', inputs: [{ name: 'fixture', text: network }] },
    { command: 'import', format: 'ntriples', text: '<urn:a> <urn:b> <urn:c> .' },
    { command: 'export', network, format: 'jsonld' },
    { command: 'grounded', network, targets: ['anchor'], identity: 'semantic' },
    { command: 'render', network, base: 'es', lexicon: 'es: lexicon es\nes.anchor: ancla anchor' },
  ];
  const expected = runNative(DEFAULT_BIN, requests);
  for (const [index, request] of requests.entries()) {
    for (const server of [native, node]) {
      const response = await fetch(server + '/kernel', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(request),
      });
      assert.equal(response.status, 200, request.command);
      assert.deepEqual(await response.json(), expected[index], request.command);
    }
  }
  for (const server of [native, node]) {
    const invalid = await fetch(server + '/kernel', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: '{',
    });
    assert.equal(invalid.status, 400);
    assert.deepEqual(await invalid.json(), { ok: false, error: 'invalid JSON request' });
    const oversized = await fetch(server + '/kernel', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: 'x'.repeat(2 * 1024 * 1024 + 1),
    });
    assert.equal(oversized.status, 413);
    assert.equal(oversized.headers.get('content-type'), 'application/json');
    assert.deepEqual(await oversized.json(), { ok: false, error: 'request body is too large' });
  }
});
