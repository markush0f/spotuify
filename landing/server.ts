import { existsSync } from 'node:fs';
import { join, resolve } from 'node:path';

const PORT = Number(process.env.PORT || 3000);
const HOST = process.env.HOST || '0.0.0.0';
const MAX_SESSIONS = Number(process.env.MAX_SESSIONS || 24);
const IDLE_TIMEOUT_MS = Number(process.env.IDLE_TIMEOUT_MS || 5 * 60 * 1000);
const DIST_DIR = resolve(import.meta.dir, 'dist');

function resolveSpotuifyBin(): string {
  if (process.env.SPOTUIFY_BIN && existsSync(process.env.SPOTUIFY_BIN)) {
    return process.env.SPOTUIFY_BIN;
  }
  const candidates = [
    '/usr/local/bin/spotuify',
    resolve(import.meta.dir, '../target/release/spotuify'),
    resolve(import.meta.dir, '../target/debug/spotuify'),
  ];
  for (const c of candidates) {
    if (existsSync(c)) return c;
  }
  throw new Error(`spotuify binary not found. Checked: ${candidates.join(', ')}`);
}

const SPOTUIFY_BIN = resolveSpotuifyBin();
let activeSessions = 0;

interface SessionData {
  cols: number;
  rows: number;
  proc?: ReturnType<typeof Bun.spawn>;
  idleTimer?: ReturnType<typeof setTimeout>;
  counted?: boolean;
  closed?: boolean;
}

function clamp(n: number, min: number, max: number): number {
  if (!Number.isFinite(n)) return min;
  return Math.max(min, Math.min(max, Math.floor(n)));
}

function cleanupSession(data: SessionData) {
  if (data.closed) return;
  data.closed = true;
  if (data.idleTimer) {
    clearTimeout(data.idleTimer);
    data.idleTimer = undefined;
  }
  if (data.proc) {
    try {
      data.proc.kill('SIGKILL');
    } catch {
      // Process may have already exited
    }
    data.proc = undefined;
  }
  if (data.counted) {
    data.counted = false;
    activeSessions = Math.max(0, activeSessions - 1);
  }
}

const server = Bun.serve<SessionData>({
  hostname: HOST,
  port: PORT,
  async fetch(req, srv) {
    const url = new URL(req.url);

    if (url.pathname === '/health') {
      return Response.json({
        status: 'ok',
        activeSessions,
        maxSessions: MAX_SESSIONS,
      });
    }

    if (url.pathname === '/ws/tui') {
      if (activeSessions >= MAX_SESSIONS) {
        return new Response('Too many active demo sessions. Please try again in a moment.', {
          status: 503,
        });
      }
      const cols = clamp(Number(url.searchParams.get('cols') || 140), 60, 220);
      const rows = clamp(Number(url.searchParams.get('rows') || 38), 18, 60);
      const upgraded = srv.upgrade(req, { data: { cols, rows } });
      if (upgraded) return undefined;
      return new Response('WebSocket upgrade failed', { status: 400 });
    }

    // Static Astro build serving
    const safePath = url.pathname === '/' ? '/index.html' : url.pathname;
    const filePath = resolve(DIST_DIR, '.' + safePath);
    if (filePath !== DIST_DIR && !filePath.startsWith(DIST_DIR + '/')) {
      return new Response('Forbidden', { status: 403 });
    }

    const file = Bun.file(filePath);
    if (await file.exists()) {
      const headers: Record<string, string> = {};
      if (url.pathname.startsWith('/_astro/')) {
        headers['Cache-Control'] = 'public, max-age=31536000, immutable';
      }
      return new Response(file, { headers });
    }

    const fallback = Bun.file(join(DIST_DIR, 'index.html'));
    if (await fallback.exists()) {
      return new Response(fallback);
    }

    return new Response('Not Found', { status: 404 });
  },

  websocket: {
    open(ws) {
      const data = ws.data;
      activeSessions += 1;
      data.counted = true;

      const resetIdle = () => {
        if (data.idleTimer) clearTimeout(data.idleTimer);
        data.idleTimer = setTimeout(() => {
          try {
            ws.close(1000, 'Idle timeout');
          } catch {
            // ignore
          }
          cleanupSession(data);
        }, IDLE_TIMEOUT_MS);
      };

      resetIdle();

      let proc: ReturnType<typeof Bun.spawn>;
      try {
        proc = Bun.spawn([SPOTUIFY_BIN, '--demo'], {
          env: {
            ...process.env,
            TERM: 'xterm-256color',
            COLORTERM: 'truecolor',
            TERM_PROGRAM: 'iTerm.app',
            LANG: 'en_US.UTF-8',
          },
          terminal: {
            cols: data.cols,
            rows: data.rows,
            data(_term, chunk) {
              if (data.closed) return;
              try {
                ws.sendBinary(chunk);
              } catch {
                cleanupSession(data);
              }
            },
          },
        });
      } catch {
        cleanupSession(data);
        try {
          ws.close(1011, 'Failed to start demo session');
        } catch {
          // ignore
        }
        return;
      }

      data.proc = proc;

      proc.exited.then(() => {
        if (!data.closed) {
          try {
            ws.close(1000, 'Spotuify exited');
          } catch {
            // ignore
          }
        }
        cleanupSession(data);
      });
    },

    message(ws, message) {
      const data = ws.data;
      if (data.closed || !data.proc?.terminal) return;

      if (data.idleTimer) {
        clearTimeout(data.idleTimer);
        data.idleTimer = setTimeout(() => {
          try {
            ws.close(1000, 'Idle timeout');
          } catch {
            // ignore
          }
          cleanupSession(data);
        }, IDLE_TIMEOUT_MS);
      }

      if (typeof message === 'string') {
        if (message.startsWith('{"type":"resize"')) {
          try {
            const parsed = JSON.parse(message) as { cols?: number; rows?: number };
            const cols = clamp(Number(parsed.cols), 60, 220);
            const rows = clamp(Number(parsed.rows), 18, 60);
            data.proc.terminal.resize(cols, rows);
            return;
          } catch {
            // Fall through and write raw string if not valid JSON
          }
        }
        data.proc.terminal.write(message);
      } else {
        data.proc.terminal.write(message);
      }
    },

    close(ws) {
      cleanupSession(ws.data);
    },
  },
});

console.log(`Spotuify landing + PTY server listening on http://${server.hostname}:${server.port}`);
console.log(`Using binary: ${SPOTUIFY_BIN}`);
