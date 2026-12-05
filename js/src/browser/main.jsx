import { useEffect, useMemo, useRef, useState } from 'react';
import { createRoot } from 'react-dom/client';
import { UiView } from '@link-foundation/ui-react';
import '@fontsource/dm-sans/400.css';
import '@fontsource/dm-sans/500.css';
import '@fontsource/dm-sans/600.css';
import '@fontsource/dm-sans/700.css';
import '@fontsource/ibm-plex-mono/400.css';

import { fetchCatalog } from '../catalog.mjs';
import { filterNodes, indexCatalog, indexFacts, neighborhood } from './model.mjs';
import { runKernel } from './kernel-client.mjs';
import { Graph } from './graph.jsx';
import { Workbench } from './workbench.jsx';
import { Notation } from './notation.jsx';
import './style.css';

const catalogName = 'catalog';
const uiNavigation = `(navigation: document
  (links: stack
    (explorer: button (label 'Explorer') (on press (emit explore)))
    (workbench: button (label 'Kernel workbench') (on press (emit workbench)))))`;

const icons = {
  brand: 'M6 17 12 6l6 11M6 17h12',
  search: 'm16 16 4 4m-2.8-8.8a6 6 0 1 1-12 0 6 6 0 0 1 12 0Z',
  upload: 'M12 16V4m-4 4 4-4 4 4M5 15v5h14v-5',
  arrow: 'M5 12h14m-5-5 5 5-5 5',
  link: 'M10 14 14 10m-5 6-1 1a3 3 0 0 1-4-4l4-4a3 3 0 0 1 4 0m3-1 1-1a3 3 0 0 1 4 4l-4 4a3 3 0 0 1-4 0',
  external: 'M13 5h6v6m0-6-9 9m7-1v6H5V7h6',
  // Each decorative icon is hidden from the accessibility tree.
};

function Icon({ name }) {
  return (
    <svg
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.7"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path d={icons[name]} />
      {name === 'brand' && (
        <g fill="#e7b579">
          <circle cx="12" cy="5" r="2" />
          <circle cx="6" cy="17" r="2" />
          <circle cx="18" cy="17" r="2" />
        </g>
      )}
    </svg>
  );
}

function locationState() {
  const params = new URLSearchParams(location.hash.slice(1));
  return {
    source: params.get('network') || catalogName,
    id: params.get('concept') ?? new URLSearchParams(location.search).get('concept'),
    page: params.get('view') === 'kernel' ? 'kernel' : 'explore',
    embed: params.has('embed') || new URLSearchParams(location.search).get('embed') === '1',
  };
}

function go(state, changes) {
  const { source, id, page, embed } = { ...state, ...changes };
  const params = new URLSearchParams();
  if (source !== catalogName) params.set('network', source);
  if (id) params.set('concept', id);
  if (page === 'kernel') params.set('view', 'kernel');
  if (embed) params.set('embed', '1');
  // Migrate old query permalinks when navigating so their selection cannot
  // override a cleared concept in the canonical hash URL.
  const url = new URL(location.href);
  if (url.searchParams.has('concept')) {
    url.searchParams.delete('concept');
    history.replaceState(null, '', url);
  }
  const hash = params.toString();
  if (location.hash.slice(1) === hash) {
    // replaceState does not notify React when only the old query changed.
    window.dispatchEvent(new HashChangeEvent('hashchange'));
  } else {
    location.hash = hash;
  }
}

function networkTitle(name) {
  if (name.startsWith('local:')) return name.slice('local:'.length);
  return name.split('.').at(-1).replaceAll('-', ' ');
}

function prettify(value) {
  return value ? value.replaceAll(/[_-]/g, ' ') : '';
}

function sourceName(path) {
  const normalized = path?.replaceAll('\\', '/');
  return normalized?.match(/(?:^|\/)(data\/.*)$/)?.[1] ?? normalized;
}

function Details({ selected, edges, model, select, language }) {
  const [tab, setTab] = useState('overview');
  return (
    <aside className="details" aria-label="Concept details">
      <div className="detail-heading">
        <div className="section-label">
          <span className="node-dot" /> {selected.facts ? 'Network term' : 'Concept details'}
        </div>
        <h2>{selected.label}</h2>
        <div className="detail-id">{selected.name}</div>
      </div>
      <div className="details-nav" aria-label="Detail views">
        <button aria-pressed={tab === 'overview'} onClick={() => setTab('overview')}>
          Overview
        </button>
        <button aria-pressed={tab === 'relations'} onClick={() => setTab('relations')}>
          Relations <span>{edges.length}</span>
        </button>
      </div>
      <div className="details-content">
        {tab === 'relations' ? (
          edges.length ? (
            <ul className="relations">
              {edges.map((edge) => (
                <li key={edge.key}>
                  <button onClick={() => select(edge.other)}>
                    <span className={edge.cycle ? 'relation-cycle' : ''}>
                      {edge.outgoing ? '→' : '←'}
                    </span>
                    <span>
                      <strong>{model.byId.get(edge.other).label}</strong>
                      <small>
                        {prettify(edge.kind)}
                        {edge.cycle ? ' · cycle' : ''}
                      </small>
                    </span>
                  </button>
                </li>
              ))}
            </ul>
          ) : (
            <p>No relationships in this direction.</p>
          )
        ) : selected.facts ? (
          <section>
            <h3>Statements</h3>
            {selected.facts.length ? (
              selected.facts.map((fact, i) => (
                <figure key={i}>
                  <pre>
                    {fact.anonymous ? fact.id : `${fact.id}: ${fact.source} ${fact.target}`}
                  </pre>
                  <figcaption>{fact.context}</figcaption>
                </figure>
              ))
            ) : (
              <p>This term is referenced by other statements.</p>
            )}
          </section>
        ) : (
          <>
            <section>
              <h3>Definition</h3>
              {selected.definitions.length ? (
                selected.definitions.map(({ words }, i) => <p key={i}>{words.join(' ')}</p>)
              ) : (
                <p>No definition recorded.</p>
              )}
            </section>
            <section>
              <h3>Classification</h3>
              <dl className="metadata">
                <div>
                  <dt>Origin</dt>
                  <dd>{prettify(selected.origin) || '—'}</dd>
                </div>
                <div>
                  <dt>Category</dt>
                  <dd>{prettify(selected.category) || '—'}</dd>
                </div>
                {selected.aliases.length > 0 && (
                  <div>
                    <dt>Aliases</dt>
                    <dd>{selected.aliases.join(', ')}</dd>
                  </div>
                )}
              </dl>
            </section>
            {selected.mappings.length > 0 && (
              <section>
                <h3>External mappings</h3>
                <ul className="mapping-list">
                  {selected.mappings.map(({ kind, external }) => (
                    <li key={`${kind}${external}`}>
                      <span aria-label={kind === '~' ? 'equivalent' : kind}>{kind}</span>
                      <code>{external}</code>
                    </li>
                  ))}
                </ul>
              </section>
            )}
            {Object.keys(selected.exponents).length > 0 && (
              <section>
                <h3>Language exponents</h3>
                <dl className="metadata">
                  {Object.entries(selected.exponents).map(([code, value]) => (
                    <div key={code} className={code === language ? 'current-language' : ''}>
                      <dt>{code}</dt>
                      <dd>{value}</dd>
                    </div>
                  ))}
                </dl>
              </section>
            )}
            <section>
              <h3>Provenance</h3>
              <div className="source-ref">
                {sourceName(selected.provenance.source_uri)}
                {selected.provenance.source_line ? `:${selected.provenance.source_line}` : ''}
              </div>
            </section>
          </>
        )}
      </div>
    </aside>
  );
}

function Explorer({ state, catalog, networks, imported, setImported, setActiveNetwork }) {
  const [query, setQuery] = useState('');
  const [direction, setDirection] = useState('both');
  const [mode, setMode] = useState('graph');
  const [all, setAll] = useState(false);
  const [language, setLanguage] = useState('en');
  const [remote, setRemote] = useState(null);
  const [importStatus, setImportStatus] = useState('');
  const [pageSize, setPageSize] = useState(60);
  const [copyStatus, setCopyStatus] = useState('');
  const search = useRef(null);
  const importRequest = useRef(null);
  const entry =
    networks.find(({ name }) => name === state.source) ??
    imported.find(({ name }) => name === state.source);
  const modelCatalog = useMemo(() => indexCatalog(catalog, language), [catalog, language]);
  const model =
    state.source === catalogName
      ? modelCatalog
      : remote?.entry === entry && remote?.language === language
        ? remote.model
        : null;

  useEffect(() => {
    const keydown = (event) => {
      if (
        event.key === '/' &&
        !['INPUT', 'SELECT', 'TEXTAREA'].includes(document.activeElement?.tagName)
      ) {
        event.preventDefault();
        search.current?.focus();
      }
    };
    window.addEventListener('keydown', keydown);
    return () => {
      window.removeEventListener('keydown', keydown);
      importRequest.current?.abort();
    };
  }, []);

  useEffect(() => {
    if (!entry || state.source === catalogName) {
      setActiveNetwork(undefined);
      return;
    }
    const controller = new AbortController();
    const inspect = async () => {
      try {
        let documents = entry.documents ?? [{ name: entry.name, text: entry.text }];
        if (language !== 'en') {
          const lexicon = networks.find(({ name }) => name === `lexicon.${language}`);
          if (lexicon) {
            const rendered = await runKernel(
              { command: 'render', network: documents, lexicon: lexicon.text, base: language },
              controller.signal,
            );
            if (!rendered.ok) throw new Error(rendered.error);
            documents = [
              { name: 'foundation', text: rendered.foundation_lino },
              { name: entry.name, text: rendered.lino },
            ];
            const result = await runKernel(
              { command: 'inspect', network: documents, foundation: rendered.foundation },
              controller.signal,
            );
            if (!result.ok) throw new Error(result.error);
            setRemote({ entry, language, model: indexFacts(result.facts) });
            return;
          }
        }
        const result = await runKernel(
          { command: 'inspect', network: documents },
          controller.signal,
        );
        if (!result.ok) throw new Error(result.error);
        setRemote({ entry, language, model: indexFacts(result.facts) });
      } catch (error) {
        if (!controller.signal.aborted) setRemote({ entry, language, error: error.message });
      }
    };
    setActiveNetwork(entry.documents ?? [{ name: entry.name, text: entry.text }]);
    void inspect();
    return () => controller.abort();
  }, [entry, language, networks, setActiveNetwork, state.source]);

  const selected =
    model?.byId.get(state.id) ??
    model?.nodes.find(({ name }) => name === (state.id ?? 'thing')) ??
    model?.nodes[0];
  const results = useMemo(() => (model ? filterNodes(model, query) : []), [model, query]);
  const adjacent = useMemo(
    () => (selected ? neighborhood(model, selected.id, direction) : []),
    [model, selected, direction],
  );
  const select = (id) => go(state, { id });

  async function importFile(event) {
    const file = event.target.files?.[0];
    event.target.value = '';
    if (!file) return;
    importRequest.current?.abort();
    const controller = new AbortController();
    importRequest.current = controller;
    try {
      if (file.size > 1024 * 1024) throw new Error('Choose a file up to 1 MiB.');
      setImportStatus(`Reading ${file.name}…`);
      const name = `local:${file.name}`;
      const text = await file.text();
      if (controller.signal.aborted) return;
      let documents;
      if (!file.name.toLowerCase().endsWith('.lino')) {
        const response = await runKernel(
          { command: 'import', file: file.name, text, context: file.name },
          controller.signal,
        );
        if (!response.ok) throw new Error(response.error);
        documents = response.documents;
      }
      const result = await runKernel(
        { command: 'inspect', network: documents ?? [{ name, text }] },
        controller.signal,
      );
      if (!result.ok) throw new Error(result.error);
      setImported((previous) => [
        ...previous.filter((item) => item.name !== name),
        { name, text, documents },
      ]);
      setQuery('');
      setLanguage('en');
      go(state, { source: name, id: null });
      setImportStatus(`Opened ${file.name}`);
    } catch (error) {
      if (!controller.signal.aborted) setImportStatus(error.message);
    }
  }

  async function copyConceptLink() {
    try {
      const url = new URL(location.href);
      const params = new URLSearchParams(url.hash.slice(1));
      params.set('concept', selected.id);
      url.hash = params.toString();
      await navigator.clipboard.writeText(url.href);
      setCopyStatus('Link copied');
    } catch {
      go(state, { id: selected.id });
      setCopyStatus('Link in address bar');
    }
  }

  return (
    <main className="explorer" id="main">
      <aside className="sidebar" aria-label="Browse ontology">
        <label className="section-label" htmlFor="source">
          Ontology
        </label>
        <select
          id="source"
          value={state.source}
          onChange={(event) => {
            setQuery('');
            setPageSize(60);
            go(state, { source: event.target.value, id: null });
          }}
        >
          <option value={catalogName}>Meta ontology catalog</option>
          <optgroup label="Theory and foundation networks">
            {networks
              .filter(({ group }) => group === 'networks')
              .map(({ name }) => (
                <option key={name}>{name}</option>
              ))}
          </optgroup>
          <optgroup label="Dictionary sources">
            {networks
              .filter(({ group }) => group === 'data')
              .map(({ name }) => (
                <option key={name}>{name}</option>
              ))}
          </optgroup>
          {imported.length > 0 && (
            <optgroup label="Local imports">
              {imported.map(({ name }) => (
                <option key={name} value={name}>
                  {name.slice('local:'.length)}
                </option>
              ))}
            </optgroup>
          )}
        </select>
        <div className="searchbox">
          <Icon name="search" />
          <input
            ref={search}
            type="search"
            aria-label="Search concepts"
            placeholder="Search concepts…"
            value={query}
            onChange={(event) => {
              setQuery(event.target.value);
              setPageSize(60);
            }}
          />
          {!query && <kbd>/</kbd>}
        </div>
        <div className="list-heading">
          <span>{entry ? 'Terms' : 'Concepts'}</span>
          <span>{results.length.toLocaleString('en')}</span>
        </div>
        <ul className="concept-list" aria-label="Matching concepts">
          {results.slice(0, pageSize).map((item) => (
            <li key={item.id}>
              <button
                aria-current={item.id === selected?.id ? 'true' : undefined}
                onClick={() => select(item.id)}
              >
                <span className="list-dot" />
                <span>{item.label}</span>
                {item.id === selected?.id && <Icon name="arrow" />}
              </button>
            </li>
          ))}
          {model && results.length === 0 && (
            <li className="no-results">No matches for “{query}”.</li>
          )}
          {results.length > pageSize && (
            <li>
              <button className="text-button" onClick={() => setPageSize(pageSize + 60)}>
                Show more results
              </button>
            </li>
          )}
        </ul>
        <div className="sidebar-footer">
          <label className="quiet-button import-button">
            <Icon name="upload" /> Open ontology file
            <input type="file" aria-label="Open ontology file" onChange={importFile} />
          </label>
          <p role="status">{importStatus}</p>
        </div>
      </aside>

      <section className="graph-panel">
        <header className="workspace-heading">
          <div>
            <div className="section-label">
              {entry ? networkTitle(entry.name) : 'Meta ontology catalog'}
            </div>
            <h1>{selected?.label ?? 'Ontology explorer'}</h1>
          </div>
          {selected && !state.source.startsWith('local:') && (
            <button className="quiet-button copy-link" onClick={copyConceptLink}>
              <Icon name="link" /> {copyStatus || 'Copy link'}
            </button>
          )}
        </header>
        <div className="graph-toolbar">
          <div className="view-switch" aria-label="Explorer view">
            <button aria-pressed={mode === 'graph'} onClick={() => setMode('graph')}>
              Graph
            </button>
            <button aria-pressed={mode === 'source'} onClick={() => setMode('source')}>
              Source
            </button>
            <button aria-pressed={mode === 'notation'} onClick={() => setMode('notation')}>
              Links Notation
            </button>
          </div>
          {mode === 'graph' && (
            <button className="quiet-button" aria-pressed={all} onClick={() => setAll(!all)}>
              {all ? 'Focus concept' : 'Browse all'}
            </button>
          )}
          <label className="sr-only" htmlFor="direction">
            Relationship direction
          </label>
          <select
            id="direction"
            value={all ? 'both' : direction}
            disabled={all || mode !== 'graph'}
            onChange={(event) => setDirection(event.target.value)}
          >
            <option value="both">All directions</option>
            <option value="in">Incoming</option>
            <option value="out">Outgoing</option>
          </select>
          <label className="sr-only" htmlFor="language">
            Ontology language
          </label>
          <select
            id="language"
            value={language}
            onChange={(event) => setLanguage(event.target.value)}
          >
            <option value="en">English</option>
            <option value="es">Español</option>
            <option value="ru">Русский</option>
          </select>
        </div>
        {mode === 'notation' ? (
          <Notation entry={entry} networks={networks} language={language} />
        ) : mode === 'source' ? (
          <div className="source-view">
            <div className="section-label">
              {entry
                ? entry.documents
                  ? sourceName(entry.name.slice('local:'.length))
                  : 'Links Notation source'
                : 'Catalog interchange JSON'}
            </div>
            <pre tabIndex={0}>
              {entry ? entry.text : JSON.stringify(selected ?? catalog, null, 2)}
            </pre>
          </div>
        ) : selected ? (
          <Graph
            key={`${state.source}-${selected.id}-${all}`}
            model={model}
            selected={selected}
            adjacent={adjacent}
            select={select}
            direction={direction}
            all={all}
          />
        ) : (
          <div className="graph-message" role="status">
            {remote?.entry === entry && remote?.language === language && remote.error
              ? remote.error
              : model
                ? 'This network has no terms.'
                : entry
                  ? 'Reading the network…'
                  : 'Choose a network from the ontology selector.'}
          </div>
        )}
        {selected && (
          <div className="graph-footer">
            <span>{adjacent.length} relationships</span>
            <span>{adjacent.filter(({ cycle }) => cycle).length} in cycles</span>
          </div>
        )}
        <span className="sr-only" role="status">
          {copyStatus}
        </span>
      </section>
      {selected && (
        <Details
          selected={selected}
          edges={adjacent}
          model={model}
          select={select}
          language={language}
        />
      )}
    </main>
  );
}

function App() {
  const [state, setState] = useState(locationState);
  const [catalog, setCatalog] = useState(null);
  const [networks, setNetworks] = useState([]);
  const [imported, setImported] = useState([]);
  const [error, setError] = useState('');
  const [activeNetwork, setActiveNetwork] = useState(undefined);
  const nav = useRef(null);
  const actions = useMemo(
    () => ({
      explore: () => go(locationState(), { page: 'explore' }),
      workbench: () => go(locationState(), { page: 'kernel' }),
    }),
    [],
  );

  useEffect(() => {
    const sync = () => setState(locationState());
    window.addEventListener('hashchange', sync);
    fetchCatalog()
      .then(setCatalog)
      .catch((error) => setError(error.message));
    fetch(new URL('../../networks.json', import.meta.url))
      .then((response) => {
        if (!response.ok) throw new Error(`Network download failed (HTTP ${response.status})`);
        return response.json();
      })
      .then(setNetworks)
      .catch((error) => setError(error.message));
    return () => window.removeEventListener('hashchange', sync);
  }, []);

  useEffect(() => {
    for (const [id, active] of [
      ['explorer', state.page === 'explore'],
      ['workbench', state.page === 'kernel'],
    ]) {
      const button = nav.current?.querySelector(`[data-link-id="${id}"] button`);
      if (active) button?.setAttribute('aria-current', 'page');
      else button?.removeAttribute('aria-current');
    }
  }, [state.page]);

  return (
    <>
      <a
        className="skip"
        href="#main"
        onClick={(event) => {
          event.preventDefault();
          document.getElementById('main')?.scrollIntoView();
          document.getElementById('main')?.querySelector('button, select, textarea')?.focus();
        }}
      >
        Skip to content
      </a>
      {!state.embed && (
        <header className="masthead">
          <a
            className="brand"
            href="./"
            aria-label="Meta Ontology home"
            onClick={(event) => {
              if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
              event.preventDefault();
              go(state, { source: catalogName, id: null, page: 'explore' });
            }}
          >
            <span className="brand-icon">
              <Icon name="brand" />
            </span>
            Meta Ontology
          </a>
          <nav ref={nav} aria-label="Main">
            <UiView source={uiNavigation} actions={actions} />
          </nav>
          <div className="masthead-links">
            <a href="../meta_ontology/">
              Rust docs <Icon name="external" />
            </a>
            <a href="https://github.com/link-foundation/meta-ontology">
              GitHub <Icon name="external" />
            </a>
          </div>
        </header>
      )}
      {error && (
        <p role="alert" className="error">
          {error}
        </p>
      )}
      {state.page === 'kernel' ? (
        <Workbench networks={networks} activeNetwork={activeNetwork} />
      ) : catalog ? (
        <Explorer {...{ state, catalog, networks, imported, setImported, setActiveNetwork }} />
      ) : (
        <p className="loading" role="status">
          {error ? 'Catalog unavailable.' : 'Loading the ontology catalog…'}
        </p>
      )}
    </>
  );
}

createRoot(document.getElementById('root')).render(<App />);
