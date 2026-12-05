/** Run a bounded request away from the UI thread, with independent cancellation. */
export function runKernel(request, signal) {
  if (new TextEncoder().encode(JSON.stringify(request)).length > 2 * 1024 * 1024) {
    return Promise.reject(new Error('Requests may be at most 2 MiB.'));
  }
  return new Promise((resolve, reject) => {
    const worker = new Worker(new URL('./kernel-worker.mjs', import.meta.url), { type: 'module' });
    const timer = setTimeout(
      () => finish(reject, new Error('The kernel request timed out.')),
      12_000,
    );
    const abort = () => finish(reject, signal.reason);
    function finish(callback, result) {
      clearTimeout(timer);
      signal?.removeEventListener('abort', abort);
      worker.terminate();
      callback(result);
    }
    if (signal?.aborted) {
      abort();
      return;
    }
    signal?.addEventListener('abort', abort, { once: true });
    worker.onmessage = ({ data }) => finish(resolve, data);
    worker.onerror = (error) =>
      finish(reject, new Error(error.message || 'The kernel could not start.'));
    worker.postMessage(request);
  });
}
