# Ontology browser (M4)

The browser in [js/web](../../js/web/) shows directed definition edges and
catalog relationships, including self-links and multi-concept cycles.
Use search to open a concept, follow its neighbors, or copy its permalink.
The detail panel lists definitions, mappings and exponents. The notation and
proof panels call the shipped WebAssembly kernel for lexicon rendering and
proof traces.

The interface uses the React bindings from [Link Foundation UI](https://github.com/link-foundation/ui),
Cytoscape for graph layout and Vite to produce a static site. The native CLI
exports the versioned catalog at build time. The build also copies the
shipped Links Notation networks and WebAssembly module into the site.

## Local build

```sh
rustup target add wasm32-unknown-unknown
cargo build --locked --bin meta-ontology
cargo build --locked --release --target wasm32-unknown-unknown -p meta-ontology-kernel-wasm
npm ci --prefix js/web
npm run build --prefix js/web
npm run preview --prefix js/web
```

The graph unit tests check directed cycles and isolated concepts. The
Chromium test opens the built site, switches between the global and local
graph, submits a proof, renders a lexicon and opens a saved concept URL.

```sh
npm test --prefix js/web
cd js/web
npx playwright install chromium
npx playwright test
```

## Pages

The main-branch workflow combines the tested site under `app/` with the Rust
API docs in one GitHub Pages artifact. The project root redirects to the
explorer. Deployment runs independently of package publication. The target URLs are the
[ontology browser](https://link-foundation.github.io/meta-ontology/app/)
and the [Rust API docs](https://link-foundation.github.io/meta-ontology/meta_ontology/).
