# Ontology explorer

The explorer runs entirely in the browser. It opens the bundled catalog or
any bundled theory and can inspect a local Links Notation or supported
foreign ontology file. Files opened in the explorer stay on the device.
Search the current ontology, select a node or navigate the results with the
keyboard, and examine its definitions, exponents, mappings, provenance,
source, and incoming and outgoing links. A cycle edge connects two members
of the same strongly connected component or is a self-loop.

Use **Browse all** for an overview of the entire catalog and **Focus concept**
to return to the selected concept's neighborhood. Larger imported networks
start with 200 concepts; **Show more** expands the graph. The selected concept
stays visible. Direction filters apply in focus mode.

Choose a language to see catalog exponents or render network names through
the corresponding kernel lexicon. Copy a concept link to share the selected
bundled ontology and concept. Add `?embed=1` before the hash to use the graph
without the surrounding navigation. A local file has no shareable permalink.
Existing `?concept=thing` links still open their concept. **Links Notation**
shows the normalized network and renders it in the chosen language; **Source**
retains the original source or catalog JSON.

The workbench runs editable JSON requests for proofs, rule derivation,
grounded operations, import, export, merging, and conformance. It runs the
same shared module as Node in a Web Worker and displays the structured
response, including proof traces and diagnostics. The graph and keyboard
list remain available for independent inspection.

React renders the explorer. `@link-foundation/ui-react` provides the
navigation view, and React Flow supplies the graph controls. Vite uses
relative asset paths and loads the WASM kernel on demand.

~~~sh
rustup target add wasm32-unknown-unknown
cargo build --locked --bin meta-ontology
npm --prefix js ci
npm --prefix js run build
npm --prefix js run bundle
npm --prefix js run web:dev
npm --prefix js run web:build
(cd js && npx playwright install chromium)
npm --prefix js run web:test
~~~

GitHub Pages hosts the [explorer](https://link-foundation.github.io/meta-ontology/app/)
and [Rust API documentation](https://link-foundation.github.io/meta-ontology/meta_ontology/).
The release workflow verifies the explorer at `/meta-ontology/app/`, then
deploys the same artifact alongside the generated Rust documentation. The
repository uses GitHub Actions as the Pages source. The root redirects to
the explorer and provides links to both destinations.

[Issue #21 study](../case-studies/issue-21/README.md)
