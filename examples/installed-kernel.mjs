// Run from a clean consumer directory after installing the release tarball.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { loadKernel, BUNDLED_WASM, DEFAULT_WASM } from 'meta-ontology-kernel';
import { BUNDLED_NETWORKS, loadBundledNetworks } from 'meta-ontology-kernel/networks';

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
console.log(
  JSON.stringify({
    version,
    proof: proof.verdict,
    bootstrap: conformance.all_passed,
  }),
);
