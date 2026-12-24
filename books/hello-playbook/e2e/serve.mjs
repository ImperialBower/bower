// A static file server for the rendered sample book, on localhost, with no
// dependencies — what tests/ and `make serve-hello` point the browser at.
// The REPL (EPIC-25) loads its wasm only over http.
//   node serve.mjs <port> <dir>
import { createServer } from 'node:http';
import { createReadStream, realpathSync, statSync } from 'node:fs';
import { extname, join, normalize, resolve, sep } from 'node:path';
import { pathToFileURL } from 'node:url';

const TYPES = {
  '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.mjs': 'text/javascript',
  '.css': 'text/css', '.wasm': 'application/wasm', '.json': 'application/json',
  '.png': 'image/png', '.svg': 'image/svg+xml', '.woff2': 'font/woff2', '.woff': 'font/woff',
  '.ttf': 'font/ttf', '.txt': 'text/plain; charset=utf-8',
  '.m4a': 'audio/mp4', '.mp3': 'audio/mpeg', '.ogg': 'audio/ogg', '.wav': 'audio/wav', '.mp4': 'video/mp4',
  '.webm': 'video/webm', '.vtt': 'text/vtt; charset=utf-8',
};

export function serve(dir, port, host = '127.0.0.1') {
  const root = realpathSync(resolve(dir));
  // Inside `root` itself, or under it at a separator: `/a/book` must not admit
  // `/a/book-secrets`.
  const inside = p => p === root || p.startsWith(root + sep);
  const server = createServer((req, res) => {
    let path;
    try {
      path = decodeURIComponent(new URL(req.url, 'http://x').pathname);
    } catch {
      // A malformed escape like `%E0%A4%A` throws. Uncaught, it would take the
      // whole server down.
      res.writeHead(400, { 'content-type': 'text/plain' }).end('bad request');
      return;
    }
    // The path is rooted, so `normalize` clamps any `..` at `/` and `join` keeps
    // the result under `root`. The check is the backstop, not the defence.
    let file = join(root, normalize(path));
    if (!inside(file)) { res.writeHead(403).end(); return; }
    try {
      if (statSync(file).isDirectory()) file = join(file, 'index.html');
      // Follow symlinks before serving, and refuse one that points outside the
      // book: `createReadStream` would read wherever it leads.
      file = realpathSync(file);
      if (!inside(file)) { res.writeHead(403).end(); return; }
      const size = statSync(file).size;
      const head = { 'content-type': TYPES[extname(file)] ?? 'application/octet-stream', 'accept-ranges': 'bytes' };
      // A recording (EPIC-26) is played from the middle: the browser asks for
      // a range, and without an answer in kind it cannot seek.
      const range = /^bytes=(\d+)-(\d*)$/.exec(req.headers.range ?? '');
      if (range) {
        const start = Number(range[1]);
        const end = Math.min(range[2] === '' ? size - 1 : Number(range[2]), size - 1);
        if (start > end) { res.writeHead(416, { 'content-range': `bytes */${size}` }).end(); return; }
        res.writeHead(206, { ...head, 'content-range': `bytes ${start}-${end}/${size}`, 'content-length': end - start + 1 });
        createReadStream(file, { start, end }).pipe(res);
        return;
      }
      res.writeHead(200, { ...head, 'content-length': size });
      createReadStream(file).pipe(res);
    } catch {
      res.writeHead(404, { 'content-type': 'text/plain' }).end('not found: ' + req.url);
    }
  });
  return new Promise(ok => server.listen(port, host, () => ok(server)));
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  const [port, dir] = process.argv.slice(2);
  if (!port || !dir) { console.error('usage: node serve.mjs <port> <dir>'); process.exit(2); }
  await serve(dir, Number(port));
  console.log(`serving ${resolve(dir)} at http://127.0.0.1:${port}/`);
}
