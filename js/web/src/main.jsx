import { Fragment, useEffect, useMemo, useState } from 'react';
import { createRoot } from 'react-dom/client';
import { UiView } from '@link-foundation/ui-react';
import { instantiateKernel } from '../../src/runtime.mjs';
import Graph from './Graph.jsx';
import { catalogGraph, graphSelection } from './graph.mjs';
import './styles.css';

const toolbar = `
(explorer: document
  (tools: row
    (browse: button (label 'Browse all') (on press (emit browse)))
    (focus: button (label 'Focus concept') (on press (emit focus)))))`;
const languages = { en: 'English', es: 'Español', ru: 'Русский' };
const asset = (file) => `${import.meta.env.BASE_URL}assets/${file}`;

async function getAsset(file, format) {
  const response = await fetch(asset(file));
  if (!response.ok) throw new Error(`Could not load ${file} (${response.status})`);
  return response[format]();
}

async function loadExplorer() {
  const [catalog, sources, bytes] = await Promise.all([
    getAsset('catalog.json', 'json'),
    getAsset('network.json', 'json'),
    getAsset('kernel.wasm', 'arrayBuffer'),
  ]);
  const kernel = await instantiateKernel(bytes);
  const normalized = kernel.run({ command: 'normalize', network: sources.network });
  if (!normalized.ok) throw new Error(normalized.error);
  return { catalog, kernel, sources, normalized };
}

function conceptLabel(concept, language) {
  return concept.exponents[language] ?? (concept.label || concept.name);
}

function Proof({ kernel, network }) {
  const [goal, setGoal] = useState('thing: concept thing');
  const [result, setResult] = useState(null);
  function prove(event) {
    event.preventDefault();
    setResult(kernel.run({ command: 'prove', network, goal }));
  }
  return (
    <section className="proof panel" aria-labelledby="proof-title">
      <h2 id="proof-title">Check a statement</h2>
      <form onSubmit={prove}>
        <label htmlFor="goal">Statement in Links Notation</label>
        <div className="proof-input">
          <input
            id="goal"
            required
            value={goal}
            onChange={(event) => setGoal(event.target.value)}
          />
          <button type="submit">Prove</button>
        </div>
      </form>
      {result && (
        <div className="proof-result" role="status">
          <strong>{result.ok ? result.verdict : 'Invalid statement'}</strong>
          <p>{result.ok ? result.reason : result.error}</p>
          {result.trace?.length > 0 && <pre>{result.trace.join('\n')}</pre>}
        </div>
      )}
    </section>
  );
}

function KernelRequest({ kernel }) {
  const [request, setRequest] = useState('{"command":"formats"}');
  const [result, setResult] = useState(null);
  function run(event) {
    event.preventDefault();
    setResult(JSON.stringify(JSON.parse(kernel.runJson(request)), null, 2));
  }
  return (
    <details className="panel kernel-request">
      <summary>Kernel API</summary>
      <form onSubmit={run}>
        <label htmlFor="kernel-input">JSON request</label>
        <textarea
          id="kernel-input"
          rows={5}
          value={request}
          onChange={(event) => setRequest(event.target.value)}
          required
        />
        <button type="submit">Run request</button>
      </form>
      {result && <pre role="status">{result}</pre>}
    </details>
  );
}

function Detail({ concept, language, selection, select }) {
  const others = selection.edges.filter(
    ({ source, target }) => source === concept.name || target === concept.name,
  );
  const related = new Map(
    others.map(({ source, target }) => {
      const name = source === concept.name ? target : source;
      return [name, selection.nodes.find((node) => node.name === name)];
    }),
  );
  return (
    <section className="panel detail" aria-labelledby="detail-title">
      <div className="detail-top">
        <span className="eyebrow">Selected concept</span>
        <h2 id="detail-title">{conceptLabel(concept, language)}</h2>
        <code className="concept-id">{concept.id}</code>
      </div>
      {concept.definitions.length > 0 && (
        <section>
          <h3>Definitions</h3>
          <ol className="definitions">
            {concept.definitions.map(({ words }, index) => (
              <li key={index}>{words.join(' ')}</li>
            ))}
          </ol>
        </section>
      )}
      {related.size > 0 && (
        <section>
          <h3>Related concepts</h3>
          <div className="chips">
            {[...related].map(([name, node]) => (
              <button className="chip" key={name} onClick={() => select(name)}>
                {conceptLabel(node, language)}
              </button>
            ))}
          </div>
        </section>
      )}
      {concept.mappings.length > 0 && (
        <section>
          <h3>Ontology mappings</h3>
          <ul className="mappings">
            {concept.mappings.map(({ kind, external }) => (
              <li key={`${kind}:${external}`}>
                <code>{external}</code>
                <span>{kind}</span>
              </li>
            ))}
          </ul>
        </section>
      )}
      {Object.keys(concept.exponents).length > 0 && (
        <section>
          <h3>Exponents</h3>
          <dl className="exponents">
            {Object.entries(concept.exponents).map(([code, form]) => (
              <Fragment key={code}>
                <dt>{languages[code] ?? code}</dt>
                <dd lang={code}>{form}</dd>
              </Fragment>
            ))}
          </dl>
        </section>
      )}
    </section>
  );
}

function Explorer({ data }) {
  const { catalog, kernel, sources, normalized } = data;
  const { concepts } = catalog;
  const byName = useMemo(
    () => new Map(concepts.map((concept) => [concept.name, concept])),
    [concepts],
  );
  const initial = new URLSearchParams(location.search).get('concept');
  const [selected, setSelected] = useState(byName.has(initial) ? initial : 'thing');
  const [language, setLanguage] = useState('en');
  const [query, setQuery] = useState('');
  const [all, setAll] = useState(false);
  const [showNotation, setShowNotation] = useState(false);
  const edges = useMemo(() => catalogGraph(catalog), [catalog]);
  const selection = useMemo(
    () => graphSelection(concepts, edges, selected, all),
    [concepts, edges, selected, all],
  );
  const graphActions = useMemo(
    () => ({ browse: () => setAll(true), focus: () => setAll(false) }),
    [],
  );
  const rendered = useMemo(() => {
    if (language === 'en') return normalized;
    return kernel.run({
      command: 'render',
      network: sources.network,
      lexicon: sources.lexicon,
      base: language,
    });
  }, [kernel, language, normalized, sources]);
  const needle = query.trim().toLowerCase();
  const matches = concepts.filter((concept) =>
    [concept.name, conceptLabel(concept, language), ...concept.aliases].some((value) =>
      value.toLowerCase().includes(needle),
    ),
  );

  function select(name) {
    setSelected(name);
    const url = new URL(location.href);
    url.searchParams.set('concept', name);
    history.replaceState(null, '', url);
  }

  return (
    <main className="workspace">
      <aside className="panel index" aria-label="Concept index">
        <div className="index-heading">
          <h2>Concepts</h2>
          <span>{concepts.length}</span>
        </div>
        <label htmlFor="search" className="sr-only">
          Search concepts
        </label>
        <input
          id="search"
          type="search"
          placeholder="Search concepts"
          value={query}
          onChange={(event) => setQuery(event.target.value)}
        />
        <ul className="concept-list">
          {matches.map((concept) => (
            <li key={concept.name}>
              <button onClick={() => select(concept.name)} aria-pressed={concept.name === selected}>
                <span>{conceptLabel(concept, language)}</span>
                <span>{concept.origin}</span>
              </button>
            </li>
          ))}
        </ul>
        {matches.length === 0 && <p className="empty">No matching concepts.</p>}
      </aside>
      <div className="center">
        <section className="panel graph-panel" aria-labelledby="graph-title">
          <div className="graph-heading">
            <div>
              <h2 id="graph-title">Concept graph</h2>
              <p>
                {selection.nodes.length} concepts · {selection.edges.length} links
              </p>
            </div>
            <UiView source={toolbar} actions={graphActions} className="graph-tools" />
          </div>
          <Graph
            view={selection}
            selected={selected}
            language={language}
            onSelect={select}
            all={all}
          />
          <div className="graph-footer">
            <div className="legend">
              <span>Definition or relation</span>
              <span className="cycle-label">Part of a cycle</span>
            </div>
            <label htmlFor="language">Language</label>
            <select
              id="language"
              value={language}
              onChange={(event) => setLanguage(event.target.value)}
            >
              {Object.entries(languages).map(([code, label]) => (
                <option key={code} value={code}>
                  {label}
                </option>
              ))}
            </select>
          </div>
        </section>
        <Proof kernel={kernel} network={sources.network} />
        <section className="panel notation">
          <button
            className="text-button"
            aria-expanded={showNotation}
            onClick={() => setShowNotation(!showNotation)}
          >
            Links Notation
          </button>
          {showNotation && (
            <>
              {rendered.ok && rendered.complete === false && (
                <p>{rendered.missing.length} terms keep their source names.</p>
              )}
              {rendered.ok ? <pre>{rendered.lino}</pre> : <p role="alert">{rendered.error}</p>}
            </>
          )}
        </section>
        <KernelRequest kernel={kernel} />
      </div>
      <Detail
        concept={byName.get(selected)}
        language={language}
        selection={selection}
        select={select}
      />
    </main>
  );
}

function App() {
  const [data, setData] = useState(null);
  const [error, setError] = useState(null);
  useEffect(() => {
    loadExplorer().then(setData, (reason) => setError(reason.message));
  }, []);
  return (
    <>
      <header className="site-header">
        <a className="brand" href="./">
          <span className="brand-mark" aria-hidden="true">
            ⟐
          </span>{' '}
          Meta-ontology
        </a>
        <a className="repo" href="https://github.com/link-foundation/meta-ontology">
          Source on GitHub ↗
        </a>
      </header>
      <div className="page-title">
        <h1>Ontology explorer</h1>
      </div>
      {error ? (
        <main className="state" role="alert">
          {error}
        </main>
      ) : data ? (
        <Explorer data={data} />
      ) : (
        <main className="state" role="status">
          Loading the ontology…
        </main>
      )}
    </>
  );
}

createRoot(document.getElementById('root')).render(<App />);
