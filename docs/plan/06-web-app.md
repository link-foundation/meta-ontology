# 06 — Web Application (M4)

Goal: a static SPA on GitHub Pages where users can browse the ontology, see
how concepts define each other, and follow cycles.

Status: **planned for M4** — the application is not implemented. Its core
is: issue #11 delivered the kernel compiled to WebAssembly (`wasm/`) and the
npm package around it (`js/`, `meta-ontology-kernel`), tested in CI against
the native build. The application is a view over that package.

## Stack

- **Rust → WASM**: the existing crate `wasm/`, built for
  `wasm32-unknown-unknown` without `wasm-bindgen`; it exports three
  functions and exchanges JSON.
- **Loader**: the existing package `js/` (`kernel.mjs`, `networks.mjs`); no
  dependencies, runs in Node and in a browser.
- **Front‑end**: React 18+, written in TypeScript.
- **Bundler**: Vite + `@vitejs/plugin-react` + `vite-plugin-wasm` +
  `vite-plugin-top-level-await`.
- **Graph viz**: `react-cytoscapejs` (preferred; battle‑tested for thousands of
  nodes) or `reactflow` (better DX, less ideal for dense graphs).
- **State**: React Query for data, Zustand for UI state.
- **Styling**: Tailwind CSS.

## Repository layout

```
wasm/                       # exists: the kernel as a cdylib
└── src/lib.rs              #   kernel_alloc, kernel_run_json, kernel_free_result

js/                         # exists: npm package meta-ontology-kernel
├── kernel.mjs              #   loads kernel.wasm, run(request) -> response
├── networks.mjs            #   the shipped networks/ as text
└── kernel.wasm

web/                        # to be written
├── package.json            #   depends on meta-ontology-kernel
├── vite.config.ts
├── tsconfig.json
├── public/
│   └── data/               # copies of data/*.lino (or fetched at runtime)
└── src/
    ├── main.tsx
    ├── App.tsx
    ├── components/
    │   ├── ConceptGraph.tsx
    │   ├── ConceptDetail.tsx
    │   ├── LangSwitcher.tsx
    │   └── SearchBar.tsx
    └── lib/
        └── ontology.ts     # thin wrapper around the package
```

## Talking to the kernel

The dictionary is a network like any other, so the application needs no
second API. It loads `data/*.lino` as text and asks the kernel:

```js
import { loadKernel } from 'meta-ontology-kernel';

const wasm = await (await fetch('kernel.wasm')).arrayBuffer();
const kernel = await loadKernel(new Uint8Array(wasm));
// a network is one text, or an object of named texts
const network = { core: await (await fetch('data/concepts/core.lino')).text() };

// every concept, with the links that define it
kernel.run({ command: 'normalize', network });
// a proof, with its trace, for the proof view
kernel.run({ command: 'prove', network, goal: 'thing: concept thing' });
```

The exact exports and request fields are in [`js/README.md`](../../js/README.md)
and in the API table of
[`architecture.md`](../case-studies/issue-11/architecture.md).

## Build pipeline

1. `cargo build --release -p meta-ontology-kernel-wasm --target wasm32-unknown-unknown`
   and `node js/bundle.mjs` (both already run in CI).
2. `cd web && npm install && npm run build` — Vite produces `web/dist/`.
3. Deploy `web/dist/` to `gh-pages` branch under `app/` (the existing
   `cargo doc` deploy continues to publish to the root).

## GitHub Pages layout

```
https://<org>.github.io/meta-ontology/         ← cargo doc (existing)
https://<org>.github.io/meta-ontology/app/     ← React SPA (new)
```

Both can coexist via subdirectory deployment with
`peaceiris/actions-gh-pages@v4` and the `keep_files: true` option (or by
deploying both in a single step into separate folders of the same artefact).

## Features

### MVP (M4 first cut)

- Graph view with all concepts.
- Click a node → side panel with definitions, mappings, exponents.
- Search by name (substring).
- Highlight cycles (edges that participate in a cycle get a colour).
- Mobile responsive; basic dark mode.

### Polish (M5)

- Language switcher: pick a language that has a lexicon → the whole graph
  is rendered through `render`, losslessly, not only its labels.
- Proof view: the trace the kernel returns for `prove`, `entails` and
  `equivalent`.
- "Random walk" mode: animate a random path through the graph.
- Embed mode: a query‑string flag that hides chrome, suitable for iframing.
- Permalinks to specific concepts.

## Performance budget

- Initial load: `<300 KiB` gzipped JS + `<200 KiB` WASM.
- Time to first interaction: `<2s` on a 4G connection.

## Accessibility

- Keyboard navigation through the concept list.
- High‑contrast theme.
- ARIA labels on graph nodes (cytoscape supports this via `aria-label` on
  the underlying canvas overlay).
