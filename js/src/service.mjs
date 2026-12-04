import { createServer } from 'node:http';
import { Worker, isMainThread, parentPort, workerData } from 'node:worker_threads';
import { once } from 'node:events';

import { DEFAULT_WASM, loadKernel } from './kernel.mjs';
import { loadCatalog, queryCatalog } from './node-catalog.mjs';

const maxRequest = 2 * 1024 * 1024;
const maxResponse = 8 * 1024 * 1024;
const kernelSlots = 4;
const kernelTimeout = 10_000;

if (!isMainThread && workerData?.kernelRequest !== undefined) {
  const kernel = await loadKernel(workerData.wasm);
  const result = kernel.runJson(workerData.kernelRequest);
  parentPort.postMessage(Buffer.byteLength(result) <= maxResponse ? result : null);
}

function runKernel(wasm, kernelRequest) {
  return new Promise((resolve) => {
    const worker = new Worker(new URL(import.meta.url), {
      workerData: { wasm, kernelRequest },
      resourceLimits: { maxOldGenerationSizeMb: 64, stackSizeMb: 4 },
    });
    const timer = setTimeout(() => {
      resolve({ status: 504, message: 'kernel request timed out' });
      void worker.terminate();
    }, kernelTimeout);
    const complete = (result) => {
      clearTimeout(timer);
      resolve(result);
    };
    const failed = { status: 422, message: 'kernel could not complete the request' };
    worker.once('message', (body) => complete(body === null ? failed : { status: 200, body }));
    worker.once('error', () => complete(failed));
    worker.once('exit', () => complete(failed));
  });
}

function wantsLino(header = '') {
  const preference = (mime) =>
    Math.max(
      0,
      ...header.split(',').map((part) => {
        const [type, ...parameters] = part.split(';').map((field) => field.trim());
        if (type !== mime) return 0;
        const quality = parameters.find((parameter) => parameter.startsWith('q='));
        return quality === undefined ? 1 : Number(quality.slice(2)) || 0;
      }),
    );
  const lino = preference('text/lino');
  return lino > 0 && lino >= preference('application/json');
}

function say(response, status, body, contentType = 'application/json') {
  response.writeHead(status, { 'content-type': contentType, vary: 'Accept' }).end(body);
}

function fail(response, status, error) {
  say(response, status, JSON.stringify({ ok: false, error }));
}

/** Create the Node HTTP service. Call .listen on the returned http.Server. */
export async function createService({ catalogFile, wasm = DEFAULT_WASM } = {}) {
  const [catalog, kernel] = await Promise.all([loadCatalog(catalogFile), loadKernel(wasm)]);
  let running = 0;
  return createServer(async (request, response) => {
    try {
      const url = new URL(request.url, 'http://localhost');
      if (url.pathname === '/kernel') {
        if (request.method !== 'POST') return fail(response, 405, 'method not allowed');
        if (Number(request.headers['content-length']) > maxRequest)
          return fail(response, 413, 'request body is too large');
        return await readKernelRequest(
          request,
          (input) => {
            if (running >= kernelSlots) return fail(response, 503, 'kernel is busy');
            running += 1;
            return runKernel(wasm, input)
              .then(({ status, body, message }) => {
                if (message) fail(response, status, message);
                else say(response, status, body);
              })
              .finally(() => {
                running -= 1;
              });
          },
          response,
        );
      }
      if (!['GET', 'HEAD'].includes(request.method))
        return fail(response, 405, 'method not allowed');
      let path;
      try {
        path = url.pathname.slice(1).split('/').map(decodeURIComponent);
      } catch {
        return fail(response, 400, 'invalid URL encoding');
      }
      const result = queryCatalog(
        kernel,
        catalog,
        path,
        Object.fromEntries(url.searchParams),
        wantsLino(request.headers.accept),
      );
      return say(response, result.status, result.body, result.content_type);
    } catch (error) {
      if (!response.headersSent) fail(response, 500, 'could not process the request');
      else response.destroy(error);
    }
  });
}

function readKernelRequest(request, run, response) {
  return new Promise((resolve, reject) => {
    const chunks = [];
    let size = 0;
    request.on('error', reject);
    request.on('aborted', resolve);
    request.on('data', (chunk) => {
      size += chunk.length;
      if (size <= maxRequest) chunks.push(chunk);
      else if (!response.headersSent) {
        chunks.length = 0;
        fail(response, 413, 'request body is too large');
      }
    });
    request.on('end', () => {
      if (response.headersSent) return resolve();
      let input;
      try {
        input = new TextDecoder('utf-8', { fatal: true }).decode(Buffer.concat(chunks));
        JSON.parse(input);
      } catch {
        return resolve(fail(response, 400, 'invalid JSON request'));
      }
      return Promise.resolve(run(input)).then(resolve, reject);
    });
  });
}

/** Start the Node service on the given host:port. */
export async function listen({ bind = '127.0.0.1:3000', ...options } = {}) {
  const match = /^(\[[^\]]+\]|[^:]+):(\d{1,5})$/.exec(bind);
  if (!match || Number(match[2]) > 65535) throw new Error('Bind address must be host:port');
  const [, host, port] = match;
  const server = await createService(options);
  server.listen(Number(port), host.replace(/^\[|\]$/g, ''));
  await once(server, 'listening');
  const address = server.address();
  console.error(`meta-ontology listening on http://${host}:${address.port}`);
  return server;
}
