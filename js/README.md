# meta-ontology-kernel

The frozen duplet-link trust kernel of
[meta-ontology](https://github.com/link-foundation/meta-ontology) as one
WebAssembly module and a loader with no dependencies. It is the same source
as the Rust build (`src/kernel` and `src/import`, compiled by path), it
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

## Working on it

```sh
npm run build        # cargo build of the wasm crate
npm test             # node:test cases
npm run conformance  # the whole corpus under networks/conformance
npm run parity       # the same requests to the Rust CLI and to the module
npm run pack-check   # pack, unpack elsewhere, ask the packed kernel
```

`npm pack` copies the built module to `kernel.wasm` first (`prepack`), so the
tarball is self-contained. Publishing it to a registry is a maintainer's
step: it needs the registry's credentials, which this repository does not
hold.
