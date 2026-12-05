import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import { once } from 'node:events';
import { mkdtemp, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { createInterface } from 'node:readline';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

const cli = fileURLToPath(new URL('../src/cli.mjs', import.meta.url));
const request = { command: 'inspect', network: 'anchor: anchor anchor\n' };
const text = JSON.stringify(request, null, 2);
const run = (args, input) =>
  JSON.parse(execFileSync(process.execPath, [cli, ...args], { encoding: 'utf8', input }));

test('kernel accepts the original whole JSON stdin and request-file forms', async (t) => {
  const directory = await mkdtemp(path.join(tmpdir(), 'meta-ontology-cli-'));
  t.after(() => rm(directory, { recursive: true, force: true }));
  const file = path.join(directory, 'request');
  await writeFile(file, text);
  const expected = run(['kernel', 'inspect', file]);
  for (const args of [['kernel'], ['kernel', '-'], ['kernel', file]])
    assert.deepEqual(run(args, text), expected);
});

test('search joins all positional words', () => {
  const words = ['thing', 'no_such_catalog_term'];
  const expected = run(['search', words.join(' ')]);
  assert.deepEqual(expected, []);
  assert.deepEqual(run(['search', ...words]), expected);
});

test('serve retains host/port options and environment variables', async (t) => {
  for (const environment of [false, true]) {
    await t.test(environment ? 'environment' : 'options', async (t) => {
      const env = { ...process.env };
      for (const key of ['META_ONTOLOGY_BIND', 'META_ONTOLOGY_HOST', 'META_ONTOLOGY_PORT'])
        delete env[key];
      const args = ['serve'];
      const host = environment ? 'localhost' : '127.0.0.1';
      if (environment) {
        env.META_ONTOLOGY_HOST = host;
        env.META_ONTOLOGY_PORT = '0';
      } else args.push('--host', '127.0.0.1', '--port', '0');
      const child = spawn(process.execPath, [cli, ...args], {
        env,
        stdio: ['ignore', 'ignore', 'pipe'],
      });
      t.after(async () => {
        if (child.exitCode !== null || child.signalCode !== null) return;
        const closed = once(child, 'close');
        child.kill();
        await closed;
      });
      const lines = createInterface({ input: child.stderr });
      const address = await Promise.race([
        once(lines, 'line').then(([line]) => line.match(/http:\/\/\S+/)?.[0]),
        once(child, 'exit').then(() => null),
      ]);
      assert.ok(address, 'the CLI reports its listening address');
      assert.equal(new URL(address).hostname, host);
      assert.notEqual(new URL(address).port, '0');
      const response = await fetch(`${address}/healthz`);
      assert.equal(response.status, 200);
    });
  }
});
