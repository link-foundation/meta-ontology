import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import { once } from 'node:events';
import { readFile } from 'node:fs/promises';
import { createInterface } from 'node:readline';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { decode } from 'lino-objects-codec';
import { loadKernel } from '../src/kernel.mjs';
import { openCatalog } from '../src/node-catalog.mjs';
import { createOntologyServer } from '../src/service.mjs';

const root = new URL('../../', import.meta.url);
const executable =
  process.env.META_ONTOLOGY_BIN ??
  fileURLToPath(
    new URL(`target/debug/meta-ontology${process.platform === 'win32' ? '.exe' : ''}`, root),
  );

test('native and WASM HTTP hosts expose the same catalog and proof', async (t) => {
  const native = spawn(executable, ['serve', '--bind', '127.0.0.1:0'], {
    cwd: root,
    stdio: ['ignore', 'ignore', 'pipe'],
  });
  const closed = once(native, 'close');
  t.after(async () => {
    native.kill();
    await closed;
  });
  const output = createInterface({ input: native.stderr });
  const nativeUrl = await Promise.race([
    (async () => {
      for await (const line of output) {
        const address = line.match(/http:\/\/\S+/)?.[0];
        if (address) return address;
      }
      throw new Error('native service closed before announcing its address');
    })(),
    closed.then(([code]) => {
      throw new Error(`native service exited with ${code}`);
    }),
  ]);

  const source = JSON.parse(await readFile(new URL('../catalog.json', import.meta.url), 'utf8'));
  const catalog = openCatalog(source);
  const nativeGraph = execFileSync(executable, ['graph', '--json'], {
    cwd: root,
  });
  assert.deepEqual(catalog.graph(), JSON.parse(nativeGraph));
  const server = createOntologyServer(catalog, await loadKernel());
  t.after(() => new Promise((resolve) => server.close(resolve)));
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  const jsUrl = `http://127.0.0.1:${server.address().port}`;

  const request = (path, init) =>
    Promise.all([fetch(`${nativeUrl}${path}`, init), fetch(`${jsUrl}${path}`, init)]);
  const thing = source.concepts.find(({ name }) => name === 'thing');
  for (const [path, status] of [
    ['/healthz', 200],
    ['/concepts?limit=2', 200],
    [`/concepts?limit=1&after=${encodeURIComponent(source.concepts[0].name)}`, 200],
    [`/concepts/${encodeURIComponent(thing.id)}`, 200],
    ['/concepts/thing/neighbors?dir=in', 200],
    ['/neighbors/thing?dir=out', 200],
    ['/exponents/thing?lang=ru', 200],
    ['/mappings/thing', 200],
    ['/search?q=definition&limit=5', 200],
    ['/concepts/does-not-exist', 404],
  ]) {
    const [rust, js] = await request(path);
    assert.equal(rust.status, status, path);
    assert.equal(js.status, status, path);
    assert.deepEqual(await js.json(), await rust.json(), path);
  }

  for (const url of [nativeUrl, jsUrl]) {
    for (const [path, method, allow] of [
      ['/kernel', 'GET', 'POST'],
      ['/concepts', 'PUT', 'GET, HEAD'],
    ]) {
      const response = await fetch(url + path, { method });
      assert.equal(response.status, 405);
      assert.equal(response.headers.get('allow'), allow);
      await response.body.cancel();
    }
    const search = await fetch(`${url}/search?q=thing`);
    assert.ok(Array.isArray(await search.json()), 'search keeps its array response');
    const neighbors = await fetch(`${url}/neighbors/thing`);
    const entries = await neighbors.json();
    assert.ok(Array.isArray(entries));
    assert.ok(
      entries.every(
        ({ concept, incoming, outgoing }) =>
          concept.id && typeof incoming === 'boolean' && typeof outgoing === 'boolean',
      ),
    );
    assert.ok(Array.isArray(await (await fetch(`${url}/mappings/thing`)).json()));
    assert.equal((await fetch(`${url}/concepts?limit=0`)).status, 200);
    assert.deepEqual(await (await fetch(`${url}/search?q=thing&limit=0`)).json(), []);
    assert.equal((await fetch(`${url}/search`)).status, 400);
    const wrongType = await fetch(`${url}/kernel`, { method: 'POST', body: '{}' });
    assert.equal(wrongType.status, 415);
    await wrongType.body.cancel();
    const response = await fetch(`${url}/concepts/thing`, {
      headers: { Accept: 'application/json;Q=0.1, text/lino' },
    });
    assert.match(response.headers.get('content-type'), /^text\/lino/);
    assert.equal(response.headers.get('vary'), 'Accept');
    const decoded = decode({ notation: await response.text() });
    assert.equal(decoded.name, 'thing');

    const denied = await fetch(`${url}/healthz`, {
      headers: { Accept: 'application/json;q=0, text/lino;q=0, */*' },
    });
    assert.equal(denied.status, 406);
    await denied.body.cancel();

    const kernelLino = await fetch(`${url}/kernel`, {
      method: 'POST',
      headers: { Accept: 'text/lino', 'Content-Type': 'application/json' },
      body: JSON.stringify({ command: 'version' }),
    });
    assert.equal(kernelLino.status, 200);
    assert.equal(decode({ notation: await kernelLino.text() }).ok, true);
  }

  const [rust, js] = await request('/kernel', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      command: 'prove',
      network: 'type: type type\nclass: type class',
      goal: 'class: type class',
    }),
  });
  assert.equal(rust.status, 200);
  assert.equal(js.status, 200);
  const proof = await rust.json();
  assert.equal(proof.verdict, 'proven');
  assert.deepEqual(await js.json(), proof);
});

test('the compatibility service factory accepts an object-based kernel', async (t) => {
  const catalog = openCatalog({ schema_version: 1, concepts: [], relationships: [] });
  const request = { command: 'version' };
  const result = { ok: true, api: '1' };
  const server = createOntologyServer(catalog, {
    run(input) {
      assert.deepEqual(input, request);
      return result;
    },
  });
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  t.after(() => new Promise((resolve) => server.close(resolve)));
  const response = await fetch(`http://127.0.0.1:${server.address().port}/kernel`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(request),
  });
  assert.equal(response.status, 200);
  assert.deepEqual(await response.json(), result);
});
