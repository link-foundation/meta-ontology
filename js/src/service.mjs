import { createServer } from 'node:http';
import { encode } from 'lino-objects-codec';

const mediaTypes = ['application/json', 'text/lino'];
const limitBytes = 1024 * 1024;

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

function send(request, response, status, value) {
  const type = selectMediaType(request.headers.accept);
  response.setHeader('Vary', 'Accept');
  if (!type) {
    response.writeHead(406, { 'Content-Type': mediaTypes[0] });
    response.end(
      JSON.stringify({ error: `supported media types are ${mediaTypes.join(' and ')}` }),
    );
    return;
  }
  response.writeHead(status, {
    'Content-Type': type === mediaTypes[1] ? `${type}; charset=utf-8` : type,
  });
  response.end(type === mediaTypes[1] ? encode({ obj: value }) : JSON.stringify(value));
}

function limitParam(params, fallback) {
  const value = params.get('limit');
  if (value === null) return fallback;
  if (!/^\d+$/.test(value) || !Number.isSafeInteger(Number(value))) return undefined;
  return Number(value);
}

function catalogRequest(catalog, path, params) {
  if (path === '/healthz') return [200, { status: 'ok' }];
  if (path === '/concepts' || path === '/search') {
    const limit = limitParam(params, path === '/concepts' ? 50 : 20);
    if (limit === undefined) return [400, { error: 'limit must be an unsigned integer' }];
    if (path === '/concepts') return [200, catalog.list({ after: params.get('after'), limit })];
    const query = params.get('q');
    return query === null
      ? [400, { error: 'missing query parameter q' }]
      : [200, catalog.search(query, limit)];
  }
  const match = /^\/(concepts|neighbors|mappings|exponents)\/([^/]+)(\/neighbors)?$/.exec(path);
  if (!match || (match[3] && match[1] !== 'concepts')) return [404, { error: 'unknown route' }];
  const concept = catalog.find(decodeURIComponent(match[2]));
  if (!concept) return [404, { error: `unknown concept: ${decodeURIComponent(match[2])}` }];
  if (match[1] === 'mappings') return [200, concept.mappings];
  if (match[1] === 'exponents') {
    const lang = params.get('lang');
    const forms = Object.entries(concept.exponents).filter(
      ([key]) => lang === null || lang === key,
    );
    return [200, Object.fromEntries(forms)];
  }
  if (match[1] === 'neighbors' || match[3]) {
    const direction = params.get('dir') ?? 'both';
    if (!['in', 'out', 'both'].includes(direction))
      return [400, { error: 'dir must be in, out or both' }];
    return [200, catalog.neighbors(concept.name, direction)];
  }
  return [200, concept];
}

async function kernelRequest(request, response, kernel) {
  const contentType = request.headers['content-type']?.split(';')[0].trim().toLowerCase();
  if (contentType !== mediaTypes[0] && !/^application\/[^/]+\+json$/.test(contentType ?? '')) {
    return [415, { error: 'send the kernel request as application/json' }];
  }
  const chunks = [];
  let length = 0;
  for await (const chunk of request.iterator({ destroyOnReturn: false })) {
    length += chunk.length;
    if (length > limitBytes) {
      response.setHeader('Connection', 'close');
      return [413, { error: 'kernel request exceeds 1 MiB' }];
    }
    chunks.push(chunk);
  }
  let payload;
  try {
    payload = JSON.parse(new TextDecoder('utf-8', { fatal: true }).decode(Buffer.concat(chunks)));
  } catch {
    return [400, { error: 'invalid JSON request' }];
  }
  return [200, kernel.run(payload)];
}

/** Create a Node.js HTTP server running the shared Rust kernel in WebAssembly. */
export function createOntologyServer(catalog, kernel) {
  return createServer(async (request, response) => {
    try {
      const { pathname, searchParams } = new URL(request.url, 'http://localhost');
      if (pathname === '/kernel' && request.method === 'POST') {
        send(request, response, ...(await kernelRequest(request, response, kernel)));
      } else if (['GET', 'HEAD'].includes(request.method) && pathname !== '/kernel') {
        send(request, response, ...catalogRequest(catalog, pathname, searchParams));
      } else {
        response.setHeader('Allow', pathname === '/kernel' ? 'POST' : 'GET, HEAD');
        send(request, response, 405, { error: 'method not allowed' });
      }
    } catch (error) {
      if (response.headersSent || request.aborted) return response.destroy();
      const status = error instanceof URIError ? 400 : 500;
      send(request, response, status, {
        error: status === 400 ? 'invalid request path' : 'request processing failed',
      });
    }
  });
}
