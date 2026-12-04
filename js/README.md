# meta-ontology-kernel

The frozen duplet-link trust kernel of
[meta-ontology](https://github.com/link-foundation/meta-ontology) with a WebAssembly kernel, a read-only catalog, a CLI and an HTTP service.
The Node and browser kernel loaders have no dependencies and compile from
the same source as the Rust CLI. CI compares the JSON answers across hosts.

```js
import { loadKernel } from 'meta-ontology-kernel';

const kernel = await loadKernel();

kernel.run({ command: 'version' });
// { ok: true, api: '1', kernel: '1.0.0', host: '0.1.0' }

kernel.run({
  command: 'prove',
  network: 'type: type type\nclass: type class',
  goal: 'class: type class',
});
// { ok: true, verdict: 'proven', reason: 'derived', trace: [...], foundation: 'core' }

kernel.run({
  command: 'merge',
  inputs: [
    { name: 'schema', file: 'schema.ttl', text: turtleText },
    { name: 'mine', text: 'schema.Person\n  rdfs.subClassOf mine.Agent\n' },
  ],
});
// { ok: true, lino: '...', facts: ..., conflicts: [], isolated: [], imports: [...] }
```

`loadKernel(source?)` takes the path of a `.wasm` file or its bytes; without
an argument it reads the module shipped beside the loader. `run(request)`
takes and returns objects, `runJson(text)` takes and returns JSON text. The
browser export accepts a URL or bytes and defaults to the packaged module.

Every command (`version`, `foundation`, `lint`, `normalize`, `hash`,
`equivalent`, `bisimilar`, `prove`, `entails`, `value`, `derive`, `merge`,
`render`, `conformance`, `import`, `formats`), its arguments and its answer
are specified in
[`docs/case-studies/issue-11/architecture.md`](https://github.com/link-foundation/meta-ontology/blob/main/docs/case-studies/issue-11/architecture.md).

Use `grounded` to inspect finite duplet graphs, select a context, replay proofs,
merge source scopes, or exchange typed JSON documents. Use `pattern-equivalent`
to check whether two patterns differ only in their bound variable names.
[Grounded JSON API](https://github.com/link-foundation/meta-ontology/blob/main/docs/case-studies/issue-13/api.md)

Set `identity: 'semantic'` on grounded `inspect`, `prove`, and `verify` to
compare admitted data by finite grounded class. The default uses occurrence
identity. Semantic queries return class keys and semantic receipts bind the
selected context and package. [Semantic execution API](https://github.com/link-foundation/meta-ontology/blob/main/docs/case-studies/issue-15/contract.md)

`meta-ontology-kernel/networks` reads networks from disk under Node the way
the Rust CLI does (a file, a directory, or `name=path`).

## Catalog and CLI

```js
import { openCatalog } from 'meta-ontology-kernel/catalog';
import { createOntologyServer } from 'meta-ontology-kernel/service';

const catalog = openCatalog(exportedCatalog); // `meta-ontology export-json`
console.log(catalog.find('thing'));
console.log(catalog.search('definition', 5));

const server = createOntologyServer(catalog, await loadKernel());
server.listen(3000, '127.0.0.1');
```

The packaged `meta-ontology-js` command ships the catalog and WASM module.
Use `list`, `show thing`, `search definition`, `langs`, `export-json`,
`kernel request.json`, or `serve`. Pass `--catalog` or `--wasm` to replace
the packaged assets. See the [HTTP service guide](https://github.com/link-foundation/meta-ontology/blob/main/docs/plan/05-microservice.md).

## Build and verification

Run these commands from the repository root. CI and the development lint
tools use Node.js 24. The published package supports Node.js 22.11 and newer.

```sh
rustup target add wasm32-unknown-unknown
cargo build --locked --bin meta-ontology
npm ci --prefix js
npm run check --prefix js
npm run build --prefix js
node js/catalog-build.mjs
npm test --prefix js
npm run conformance --prefix js
npm run parity --prefix js
npm run pack-check --prefix js
```

`npm pack` generates the catalog from the native CLI and copies the built
WebAssembly module into the tarball. The CI package check unpacks it outside
the checkout and runs both the kernel and the CLI. The main-branch release
workflow can publish the verified tarball in `npm` mode after the package
owner configures [trusted publishing](https://docs.npmjs.com/trusted-publishers).

## Install a release

The first release containing PR #26 ships a checksum-addressed npm archive with
WASM, the catalog and all networks. Download its `release.json`, `SHA256SUMS`
and `.tgz`, verify the checksum and run `npm install ./<archive>.tgz`. Older
releases, including v0.15.0, do not have these assets. Package versions in release
archives match the release tag. See the
[installation and trusted publishing guide](https://github.com/link-foundation/meta-ontology/blob/main/docs/ci-cd/javascript-releases.md)
for exact commands and owner setup.

`meta-ontology-kernel/networks` exports `BUNDLED_NETWORKS` (a directory URL) and
`loadBundledNetworks()` so an installed consumer can load the bundled foundations,
rules, theories, lexicons and conformance suites without a repository checkout.
