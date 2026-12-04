import { useEffect, useState } from 'react';
import { runKernel } from './kernel-client.mjs';

export function Notation({ entry, networks, language }) {
  const [result, setResult] = useState(null);
  useEffect(() => {
    const controller = new AbortController();
    const network = entry
      ? (entry.documents ?? [{ name: entry.name, text: entry.text }])
      : networks.filter(({ name }) => name.startsWith('data.concepts.'));
    const lexicon = networks.find(({ name }) => name === `lexicon.${language}`);
    const request =
      language === 'en'
        ? { command: 'normalize', network }
        : { command: 'render', network, lexicon: lexicon?.text ?? '', base: language };
    setResult(null);
    runKernel(request, controller.signal).then(
      (response) => {
        if (!controller.signal.aborted) setResult(response);
      },
      (error) => {
        if (!controller.signal.aborted) setResult({ ok: false, error: error.message });
      },
    );
    return () => controller.abort();
  }, [entry, networks, language]);
  return (
    <div className="source-view">
      <div className="section-label">Links Notation</div>
      {!result ? (
        <p role="status">Rendering Links Notation…</p>
      ) : result.ok ? (
        <>
          {result.complete === false && (
            <p>{result.missing.length} terms keep their source names.</p>
          )}
          <pre tabIndex={0}>{result.lino}</pre>
        </>
      ) : (
        <p role="alert">{result.error}</p>
      )}
    </div>
  );
}
