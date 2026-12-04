# HTTP service (M3)

The Rust binary serves the loaded catalog with Axum and Tokio. The JavaScript
service reads the catalog's versioned JSON export and runs the same Rust
kernel compiled to WebAssembly.

```sh
cargo run -- serve --bind 127.0.0.1:3000
curl 'http://127.0.0.1:3000/search?q=definition&limit=5'
curl -H 'Accept: text/lino' http://127.0.0.1:3000/concepts/thing
curl --json '{"command":"prove","network":"type: type type\nclass: type class","goal":"class: type class"}' \
  http://127.0.0.1:3000/kernel
```

| Request | Response |
| --- | --- |
| `GET /healthz` | `{"status":"ok"}` when the catalog is ready |
| `GET /concepts?limit=50&after=concept` | Concepts sorted by name and a `next` cursor, up to 250 entries |
| `GET /concepts/:id` | Concept by name or stable ID |
| `GET /concepts/:id/neighbors?dir=both` | Adjacency with distinct incoming and outgoing flags. `/neighbors/:id` is an alias |
| `GET /search?q=link&limit=20` | Ranked matches including name, ID, aliases and definitions |
| `GET /mappings/:id` | Cross-ontology mappings for a concept |
| `GET /exponents/:id?lang=en` | Exponents, with an optional locale filter |
| `POST /kernel` | The [kernel JSON command API](../case-studies/issue-11/architecture.md) with a 1 MiB request body limit |

The default response is JSON. `Accept: text/lino` requests the object-codec
representation. HTTP 406 indicates an unsupported response media type. For
the Rust binary, `--no-default-features` disables the codec and serves JSON.
The native bind address can also be set with `META_ONTOLOGY_BIND`.
The installed Rust binary carries the seed catalog, and `--data` or
`META_ONTOLOGY_DATA` selects a catalog on disk.
Both CLIs provide `graph --json`, `dot` and `mappings <name>`. Graph
exports preserve the direction of definition edges and relationships.

## JavaScript and containers

Build the Rust CLI and WebAssembly module, then install the locked package
dependencies and export the catalog. See the [JavaScript package guide](../../js/README.md).

```sh
cargo build --locked --bin meta-ontology
npm ci --prefix js
npm run build --prefix js
node js/catalog-build.mjs
node js/src/cli.mjs serve --port 3001
```

Both images use the same Dockerfile and listen on port 3000.

```sh
docker build --target rust-service -t meta-ontology-rust .
docker build --target js-service -t meta-ontology-js .
docker run --rm -p 127.0.0.1:3000:3000 meta-ontology-rust
helm upgrade --install ontology deploy/helm --set image.tag=rust-main
```

Use `image.tag=js-main` for the JavaScript service, or use a commit-specific
tag from the container workflow for a repeatable deployment.

## Verification

Run `npm test --prefix js` after building both hosts and exporting the
catalog. It starts both local services, compares catalog answers and proof
receipts, and decodes each host's Links Notation response. The container
workflow verifies the health, catalog and proof endpoints on native amd64
and arm64 runners and renders the Helm chart for both hosts.
