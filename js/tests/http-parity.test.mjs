import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import { once } from 'node:events';
import { readFile } from 'node:fs/promises';
import { createInterface } from 'node:readline';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { decode } from 'lino-objects-codec';
import { loadKernel } from '../kernel.mjs';
import { openCatalog } from '../src/catalog.mjs';
import { createOntologyServer } from '../src/service.mjs';

const root = new URL('../../', import.meta.url);
const executable =
  process.env.META_ONTOLOGY_BIN ??
  fileURLToPath(
    new URL(`target/debug/meta-ontology${process.platform === 'win32' ? '.exe' : ''}`, root),
  );

test('native and WASM HTTP hosts expose the same catalog and proof', async (t) => {
  const native = spawn(executable, ['--data', 'data', 'serve', '--bind', '127.0.0.1:0'], {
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
        if (line.startsWith('Listening on ')) return line.slice('Listening on '.length);
      }
      throw new Error('native service closed before announcing its address');
    })(),
    closed.then(([code]) => {
      throw new Error(`native service exited with ${code}`);
    }),
  ]);

  const source = JSON.parse(await readFile(new URL('../catalog.json', import.meta.url), 'utf8'));
  const catalog = openCatalog(source);
  const nativeGraph = execFileSync(executable, ['--data', 'data', 'graph', '--json'], {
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
