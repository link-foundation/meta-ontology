import { createServer } from 'node:http';
import { Worker, isMainThread, parentPort, workerData } from 'node:worker_threads';
import { once } from 'node:events';
import { encode } from 'lino-objects-codec';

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

const mediaTypes = ['application/json', 'text/lino'];

function selectMediaType(accept = '*/*') {
  const choices = mediaTypes.map((type) => {
    let specificity = -1;
    let quality = 0;
    for (const entry of accept.split(',')) {
      const [range, ...params] = entry.split(';').map((field) => field.trim().toLowerCase());
      const priority = ['*/*', `${type.split('/')[0]}/*`, type].indexOf(range);
      if (priority < 0) continue;
      const q = Number(params.find((item) => item.startsWith('q='))?.slice(2) ?? 1);
      if (q < 0 || q > 1 || !Number.isFinite(q)) return 0;
      if (priority > specificity || (priority === specificity && q > quality)) {
        specificity = priority;
        quality = q;
      }
    }
    return quality;
  });
  if (choices[1] > choices[0]) return mediaTypes[1];
  return choices[0] > 0 ? mediaTypes[0] : null;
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
  return ontologyServer(catalog, kernel, (input) => runKernel(wasm, input));
}

/** Compatibility factory for callers supplying a catalog SDK and kernel instance. */
export function createOntologyServer(catalog, kernel) {
  return ontologyServer(catalog.document, kernel, async (input) => ({
    status: 200,
    body: kernel.runJson ? kernel.runJson(input) : JSON.stringify(kernel.run(JSON.parse(input))),
  }));
}

function ontologyServer(catalog, kernel, run) {
  let running = 0;
  return createServer(async (request, response) => {
    try {
      const url = new URL(request.url, 'http://localhost');
      const media = selectMediaType(request.headers.accept);
      if (!media)
        return fail(response, 406, 'no available representation matches the Accept header');
      if (url.pathname === '/kernel') {
        if (request.method !== 'POST') {
          response.setHeader('Allow', 'POST');
          return fail(response, 405, 'method not allowed');
        }
        const type = request.headers['content-type']?.split(';')[0].trim().toLowerCase();
        if (type !== 'application/json' && !/^application\/[^/]+\+json$/.test(type ?? ''))
          return fail(response, 415, 'send the kernel request as application/json');
        if (Number(request.headers['content-length']) > maxRequest)
          return fail(response, 413, 'request body is too large');
        return await readKernelRequest(
          request,
          (input) => {
            if (running >= kernelSlots) return fail(response, 503, 'kernel is busy');
            running += 1;
            return run(input)
              .then(({ status, body, message }) => {
                if (message) fail(response, status, message);
                else if (media === 'text/lino')
                  say(
                    response,
                    status,
                    encode({ obj: JSON.parse(body) }),
                    'text/lino; charset=utf-8',
                  );
                else say(response, status, body);
              })
              .finally(() => {
                running -= 1;
              });
          },
          response,
        );
      }
      if (!['GET', 'HEAD'].includes(request.method)) {
        response.setHeader('Allow', 'GET, HEAD');
        return fail(response, 405, 'method not allowed');
      }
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
        media === 'text/lino',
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
