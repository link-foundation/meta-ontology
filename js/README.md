# meta-ontology-kernel

The frozen duplet-link trust kernel of
[meta-ontology](https://github.com/link-foundation/meta-ontology) as one
WebAssembly module and a small loader. It is the same source
as the Rust build (`rust/src/kernel` and `rust/src/import`, compiled by path), it
answers the same JSON command API, and CI compares the two answer by answer.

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
module has no imports, so it runs wherever `WebAssembly` does; in a browser,
fetch `meta-ontology-kernel/kernel.wasm` and pass its bytes.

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

## Catalog, CLI, and HTTP

~~~js
import { loadKernel } from 'meta-ontology-kernel';
import { loadCatalog, queryCatalog } from 'meta-ontology-kernel/catalog';

const kernel = await loadKernel();
const catalog = await loadCatalog();
const response = queryCatalog(kernel, catalog, ['search'], { q: 'thing' });
console.log(JSON.parse(response.body));
~~~

Install with `npm install -g meta-ontology-kernel` after publication. From
a checkout, use `node js/src/cli.mjs` in place of `meta-ontology-js`.

~~~sh
meta-ontology-js show thing
meta-ontology-js search thing --limit 3
meta-ontology-js neighbors thing --lino
meta-ontology-js graph --json
meta-ontology-js mappings thing
meta-ontology-js kernel hash --network networks/kernel
meta-ontology-js kernel api < requests.ndjson
meta-ontology-js kernel request.json
meta-ontology-js kernel - < request.json
meta-ontology-js serve --bind 127.0.0.1:3000
meta-ontology-js serve --host 127.0.0.1 --port 3000
~~~

The JSON API accepts every portable kernel operation. The native CLI also
provides direct editing and validation of the Links Notation dictionary
directory and native filesystem spill for large merges. The JavaScript
service can read a replacement catalog snapshot with `--catalog`.

Use `openCatalog(catalog).definitionEdges('link')` to read direct structural
references in order, including repeated or unresolved targets. Each occurrence
has a `concept`, zero-based `definition_index`, `child_path` and `target`.
Use `walkDefinitionEdges('link')` to expand each reachable concept once
while keeping all argument positions and back edges. The corresponding
`structural_definitions` entry contains the nested links,
literal values and source file. See the [dictionary grammar](../docs/plan/04-ontology-data.md#structural-definitions).

The catalog includes stable contact, credential and redaction concepts. The
[contact and credential guide](https://github.com/link-foundation/meta-ontology/blob/main/docs/redaction.md)
shows how to use them with parser captures and application policy.

In a bundler use `import wasm from 'meta-ontology-kernel/kernel.wasm?url'` and
pass the URL to the browser `loadKernel` export. The browser catalog export
exports `fetchCatalog(url)` and `openCatalog(document)`. See the [service guide](../docs/plan/05-microservice.md)
and [browser guide](../docs/plan/06-web-app.md).

## Development

From the repository root:

~~~sh
rustup target add wasm32-unknown-unknown
cargo build --locked --bin meta-ontology
npm --prefix js ci
npm --prefix js run build
npm --prefix js run bundle
npm --prefix js test
npm --prefix js run conformance
npm --prefix js run parity
npm --prefix js run pack-check
~~~

Packing includes the built kernel, the catalog and schema, the network
index, the CLI, and the runtime modules. The release workflow derives the npm
version from the Cargo release tag. The first publication requires an npm
package creation token stored as `NPM_TOKEN` and a `bootstrap-npm` release run on `main`.
After publishing, register the `release.yml` GitHub Actions workflow as a
trusted publisher in npm and remove the bootstrap secret.

## Install a release

The first release containing PR #26 ships a checksum-addressed npm archive with
WASM, the catalog and all networks. Download its `release.json`, `SHA256SUMS`
and `.tgz`, verify the checksum and run `npm install ./<archive>.tgz`. Older
releases, including v0.15.0, do not have these assets. Package versions in release
archives match the release tag. See the
[installation and trusted publishing guide](../docs/ci-cd/javascript-releases.md)
for exact commands and owner setup.

`meta-ontology-kernel/networks` exports `BUNDLED_NETWORKS` (a directory URL) and
`loadBundledNetworks()` so an installed consumer can load the bundled foundations,
rules, theories, lexicons and conformance suites without a repository checkout.
