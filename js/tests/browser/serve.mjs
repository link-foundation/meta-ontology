// Serve the built assets under the real Pages subdirectory in browser tests.
import { createReadStream } from 'node:fs';
import { stat } from 'node:fs/promises';
import { createServer } from 'node:http';

const prefix = '/meta-ontology/app/';
const root = new URL('../../browser/dist/', import.meta.url);
const types = {
  '.html': 'text/html',
  '.js': 'application/javascript',
  '.css': 'text/css',
  '.json': 'application/json',
  '.wasm': 'application/wasm',
  '.woff2': 'font/woff2',
};
createServer(async (req, res) => {
  const path = new URL(req.url, 'http://localhost').pathname;
  const file = new URL(path.slice(prefix.length) || 'index.html', root);
  try {
    if (
      !path.startsWith(prefix) ||
      !file.href.startsWith(root.href) ||
      !(await stat(file)).isFile()
    )
      throw new Error('not found');
    const mime = types[file.pathname.slice(file.pathname.lastIndexOf('.'))];
    res.writeHead(200, { 'content-type': mime ?? 'application/octet-stream' });
    createReadStream(file).pipe(res);
  } catch {
    res.writeHead(404).end();
  }
}).listen(Number(process.env.PORT ?? 4173));
