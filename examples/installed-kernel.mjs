// Run from a clean consumer directory after installing the release tarball.
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { readFileSync } from 'node:fs';
import { loadKernel, BUNDLED_WASM, DEFAULT_WASM } from 'meta-ontology-kernel';
import { BUNDLED_NETWORKS, loadBundledNetworks } from 'meta-ontology-kernel/networks';
import { createService } from 'meta-ontology-kernel/service';

assert.equal(DEFAULT_WASM, BUNDLED_WASM);
const kernel = await loadKernel();
const version = kernel.run({ command: 'version' });
assert.equal(version.ok, true);
const proof = kernel.run({
  command: 'prove',
  network: 'type: type type\nclass: type class',
  goal: 'class: type class',
});
assert.equal(proof.verdict, 'proven');
const conformance = kernel.run({
  command: 'conformance',
  name: 'bootstrap',
  suite: readFileSync(new URL('conformance/bootstrap.lino', BUNDLED_NETWORKS), 'utf8'),
  base: loadBundledNetworks(),
});
assert.equal(conformance.ok, true, JSON.stringify(conformance));
assert.equal(conformance.all_passed, true, JSON.stringify(conformance));
const server = await createService();
server.listen(0, '127.0.0.1');
await once(server, 'listening');
try {
  const response = await fetch(`http://127.0.0.1:${server.address().port}/concepts/thing`, {
    headers: { Accept: 'text/lino' },
  });
  assert.equal(response.status, 200);
  assert(response.headers.get('content-type').startsWith('text/lino'));
  await response.body.cancel();
} finally {
  server.closeAllConnections();
  await new Promise((resolve) => server.close(resolve));
}
console.log(
  JSON.stringify({
    version,
    proof: proof.verdict,
    bootstrap: conformance.all_passed,
  }),
);
