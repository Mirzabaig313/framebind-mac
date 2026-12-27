// Starts a throwaway Memento backend for the memento-core integration tests
// (crates/memento-core/tests/e2e_*.rs): a one-node in-memory MongoDB replica set and
// backend/src/server.ts on a free loopback port, with a complete, explicit environment of
// random secrets. Run by scripts/e2e-local.sh; usable on its own:
//
//   bun --no-env-file mobile/scripts/e2e-backend.ts
//
// Prints MEMENTO_E2E_API=… and MEMENTO_E2E_DEV_SECRET=… on stdout once /health answers, then
// stays up until SIGINT or SIGTERM, stops the server and MongoDB, and deletes its temporary
// directories. Progress goes to stderr; the server's own output goes to a log file in the
// temporary directory and is shown only if the server fails.
//
// Isolation: the server never sees backend/.env. Bun and dotenv load .env from the working
// directory only, and the server runs with a fresh empty temporary directory as its working
// directory and --no-env-file. It gets no mail, OAuth, storage or cloud credentials, and
// MongoDB comes from the cached binary (runtime downloads are off), so nothing here reaches an
// external service.

import { randomBytes } from 'node:crypto';
import {
  closeSync,
  mkdirSync,
  mkdtempSync,
  openSync,
  readFileSync,
  rmSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

const repo = resolve(import.meta.dir, '../..');
const backendDir = join(repo, 'backend');
const serverEntry = join(backendDir, 'src', 'server.ts');
const DB_NAME = 'memento_e2e';
const HEALTH_TIMEOUT_MS = 90_000;
const STOP_TIMEOUT_MS = 15_000;

// Never fetch a MongoDB binary at runtime: use the one mongodb-memory-server already cached.
process.env.MONGOMS_RUNTIME_DOWNLOAD = 'false';

const log = (message: string) => console.error(`[e2e-backend] ${message}`);

/** Random URL-safe text with `bytes` bytes of entropy. */
const secret = (bytes: number) => randomBytes(bytes).toString('base64url');

/** A loopback port that was free a moment ago. */
function freePort(): number {
  const probe = Bun.serve({
    hostname: '127.0.0.1',
    port: 0,
    fetch: () => new Response(),
  });
  const port = probe.port;
  probe.stop(true);
  if (!port) throw new Error('could not find a free port');
  return port;
}

const root = mkdtempSync(join(tmpdir(), 'memento-e2e-'));
const serverCwd = join(root, 'cwd');
const dbPath = join(root, 'db');
const serverLog = join(root, 'server.log');
mkdirSync(serverCwd);
mkdirSync(dbPath);

type ReplSet = {
  getUri(dbName?: string): string;
  stop(options?: { doCleanup?: boolean; force?: boolean }): Promise<boolean>;
};
let replSet: ReplSet | undefined;
let server: ReturnType<typeof Bun.spawn> | undefined;
/** Set by the first stopAll; later calls (a second signal, the server's exit) wait for it. */
let cleanup: Promise<void> | undefined;
let exitCode = 0;

function stopAll(code: number): Promise<never> {
  if (!cleanup) {
    exitCode = code;
    cleanup = cleanUp();
  }
  return cleanup.then(
    () => process.exit(exitCode),
    err => {
      log(`cleanup failed: ${String(err)}`);
      return process.exit(1);
    }
  );
}

async function cleanUp(): Promise<void> {
  if (server && server.exitCode === null) {
    server.kill('SIGTERM');
    const exited = await Promise.race([
      server.exited.then(() => true),
      Bun.sleep(STOP_TIMEOUT_MS).then(() => false),
    ]);
    if (!exited) {
      log('server did not stop in time; killing it');
      server.kill('SIGKILL');
      await server.exited;
    }
  }
  if (replSet) {
    await replSet
      .stop({ doCleanup: true, force: true })
      .catch(err => log(`stopping MongoDB failed: ${String(err)}`));
  }
  rmSync(root, { recursive: true, force: true });
  log('stopped and cleaned up');
}

function showServerLog() {
  try {
    const lines = readFileSync(serverLog, 'utf8').trimEnd().split('\n');
    console.error(lines.slice(-60).join('\n'));
  } catch {
    log('no server log');
  }
}

process.on('SIGINT', () => void stopAll(0));
process.on('SIGTERM', () => void stopAll(0));

try {
  const mms = await import(
    Bun.resolveSync('mongodb-memory-server', backendDir)
  );
  replSet = (await mms.MongoMemoryReplSet.create({
    replSet: { count: 1, storageEngine: 'wiredTiger' },
    instanceOpts: [{ dbPath, ip: '127.0.0.1' }],
  })) as ReplSet;
  const mongoUri = replSet.getUri();
  log('MongoDB replica set started on loopback');

  const port = freePort();
  const devSecret = secret(32);
  // Everything the server reads at startup, and nothing from this shell beyond what Bun needs.
  const env: Record<string, string> = {
    PATH: process.env.PATH ?? '/usr/bin:/bin',
    HOME: process.env.HOME ?? root,
    TMPDIR: process.env.TMPDIR ?? tmpdir(),
    // Bun's crash reporter would upload a crash report to bun.report.
    DO_NOT_TRACK: '1',
    NODE_ENV: 'development',
    HOST: '127.0.0.1',
    PORT: String(port),
    MONGODB_URI: mongoUri,
    MONGODB_DB_NAME: DB_NAME,
    // validateJwtConfig: at least 32 characters each, and different.
    JWT_SECRET: secret(48),
    JWT_REFRESH_SECRET: secret(48),
    // assertInboxHoldKey: 64 hex characters.
    INBOX_HOLD_KEY: randomBytes(32).toString('hex'),
    // assertPreloginSaltSecret: at least 32 characters.
    PRELOGIN_SALT_SECRET: secret(48),
    // describeAuditKeyProblem: a stable key for this run.
    AUDIT_SIGNING_KEY: secret(48),
    // Purpose-bound secrets (otherwise derived from JWT_SECRET); at least 32 characters.
    OTP_HASH_SECRET: secret(48),
    OAUTH_STATE_SECRET: secret(48),
    // dev.routes.ts: verify and unlock test users; the secret is at least 16 characters.
    ENABLE_DEV_ROUTES: 'true',
    DEV_UNLOCK_SECRET: devSecret,
    // Tests give each sign-in its own rate-limit bucket with X-Forwarded-For from loopback.
    TRUST_PROXY: 'loopback',
    SMTP_ENABLED: 'false',
    // ESCROW_*, mail (SENDER_*, BREVO_*, MAILGUN_*), OAuth (GOOGLE_*, DROPBOX_*, ONEDRIVE_*,
    // OUTLOOK_*) and media storage (MEDIA_B2_*, R2) are left unset on purpose: those features
    // stay off and never reach the network.
  };

  const logFd = openSync(serverLog, 'a', 0o600);
  server = Bun.spawn([process.execPath, '--no-env-file', serverEntry], {
    cwd: serverCwd,
    env,
    stdin: 'ignore',
    stdout: logFd,
    stderr: logFd,
  });
  closeSync(logFd);
  log(`backend starting on 127.0.0.1:${port}`);

  const api = `http://127.0.0.1:${port}`;
  const deadline = Date.now() + HEALTH_TIMEOUT_MS;
  for (;;) {
    if (server.exitCode !== null) {
      log(`backend exited with code ${server.exitCode} before it was healthy`);
      showServerLog();
      await stopAll(1);
    }
    const healthy = await fetch(`${api}/health`)
      .then(res => res.ok)
      .catch(() => false);
    if (healthy) break;
    if (Date.now() > deadline) {
      log('backend did not become healthy in time');
      showServerLog();
      await stopAll(1);
    }
    await Bun.sleep(250);
  }

  // Proof that the server uses this replica set and no other database: its startup created
  // the collections and indexes here.
  const { MongoClient } = await import(Bun.resolveSync('mongodb', backendDir));
  const client = new MongoClient(mongoUri);
  try {
    const collections = await client.db(DB_NAME).listCollections().toArray();
    if (collections.length === 0) {
      log(
        'isolation check failed: the backend created nothing in the in-memory database'
      );
      await stopAll(1);
    }
    log(
      `isolation check: the backend created ${collections.length} collections in the in-memory replica set`
    );
  } finally {
    await client.close();
  }

  server.exited.then(code => {
    if (!cleanup) {
      log(`backend exited unexpectedly with code ${code}`);
      showServerLog();
      void stopAll(1);
    }
  });

  console.log(`MEMENTO_E2E_API=${api}`);
  console.log(`MEMENTO_E2E_DEV_SECRET=${devSecret}`);
  log('ready; stop with Ctrl-C or SIGTERM');
} catch (err) {
  log(`failed: ${err instanceof Error ? err.message : String(err)}`);
  showServerLog();
  await stopAll(1);
}
