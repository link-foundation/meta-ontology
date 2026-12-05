import { useEffect, useRef, useState } from 'react';
import { runKernel } from './kernel-client.mjs';

const seed = 'type: type type\nlink: type link\nconcept: type concept\n';
const goal = 'concept: type concept';
const examples = {
  prove: { network: seed, goal },
  entails: { network: seed, statement: '() ((concept: type concept))', stated: true },
  value: { network: seed, goal },
  derive: { network: seed, max_facts: 100 },
  equivalent: { network: seed, a: 'link', b: 'concept' },
  bisimilar: { a: seed, b: seed },
  'pattern-equivalent': { a: '($id: $s $t)', b: '($name: $a $b)' },
  grounded: { network: 'type: type type\n', targets: ['type'], identity: 'semantic' },
  merge: {
    inputs: [
      { name: 'first', text: seed },
      { name: 'second', text: 'entity: type entity\n' },
    ],
  },
  render: {
    network: seed,
    base: 'es',
    lexicon:
      'es: lexicon es\nes.type: tipo type\nes.link: vínculo link\nes.concept: concepto concept',
  },
  import: {
    format: 'turtle',
    text: '@prefix ex: <http://example.org/> .\nex:Moon ex:orbits ex:Earth .',
  },
  export: { network: seed, format: 'jsonld' },
  conformance: { suite: 'check: test case\n  input x\n  expect x', base: seed },
  formats: {},
  foundation: { network: seed },
  hash: { network: seed },
  inspect: { network: seed },
  lint: { network: seed },
  normalize: { network: seed },
  version: {},
};

function template(demo, networks) {
  const request = { command: demo, ...examples[demo] };
  if (demo === 'conformance') {
    const suite = networks.find(({ name }) => name === 'conformance.bootstrap');
    if (suite)
      return {
        command: demo,
        name: suite.name,
        suite: suite.text,
        base: networks
          .filter(({ group }) => group === 'networks')
          .map(({ name, text }) => ({ name, text })),
      };
  }
  return request;
}

export function Workbench({ networks, activeNetwork }) {
  const [demo, setDemo] = useState('prove');
  const [text, setText] = useState(() => JSON.stringify(template('prove', networks), null, 2));
  const [result, setResult] = useState(null);
  const [pending, setPending] = useState(false);
  const active = useRef(null);
  useEffect(() => () => active.current?.abort(), []);

  function update(request) {
    active.current?.abort();
    active.current = null;
    setPending(false);
    setResult(null);
    setText(JSON.stringify(request, null, 2));
  }

  async function run(event) {
    event.preventDefault();
    let request;
    try {
      request = JSON.parse(text);
    } catch (error) {
      setResult({ ok: false, error: error.message });
      return;
    }
    active.current?.abort();
    const controller = new AbortController();
    active.current = controller;
    setPending(true);
    try {
      const result = await runKernel(request, controller.signal);
      if (!controller.signal.aborted) setResult(result);
    } catch (error) {
      if (!controller.signal.aborted) setResult({ ok: false, error: error.message });
    } finally {
      if (active.current === controller) setPending(false);
    }
  }

  return (
    <main className="workbench" id="main">
      <header className="workspace-heading">
        <h1>Kernel workbench</h1>
        <p>Run a proof or transform a network with the WebAssembly kernel.</p>
      </header>
      <form className="workbench-form" onSubmit={run}>
        <div className="toolbar">
          <label>
            Example{' '}
            <select
              value={demo}
              onChange={(event) => {
                setDemo(event.target.value);
                update(template(event.target.value, networks));
              }}
            >
              {Object.keys(examples).map((name) => (
                <option key={name}>{name}</option>
              ))}
            </select>
          </label>
          {activeNetwork && (
            <button
              className="quiet-button"
              type="button"
              onClick={() =>
                update({
                  command: 'inspect',
                  network: activeNetwork,
                })
              }
            >
              Inspect selected network
            </button>
          )}
          <button className="primary-button" disabled={pending}>
            {pending ? 'Running…' : 'Run request'}
          </button>
        </div>
        <div className="editors">
          <label className="editor">
            Request JSON
            <textarea
              spellCheck={false}
              value={text}
              onChange={(event) => setText(event.target.value)}
            />
          </label>
          <div className="editor">
            <div className="editor-title">
              Kernel response{' '}
              {result?.verdict && <span className="status-tag">{result.verdict}</span>}
            </div>
            {result ? (
              <pre tabIndex={0}>{JSON.stringify(result, null, 2)}</pre>
            ) : (
              <p className="editor-empty">Run a request to see the response and any proof trace.</p>
            )}
          </div>
        </div>
        <p className="sr-only" role="status">
          {pending
            ? 'Running request'
            : result
              ? result.error || result.verdict || 'Response ready'
              : ''}
        </p>
      </form>
    </main>
  );
}
