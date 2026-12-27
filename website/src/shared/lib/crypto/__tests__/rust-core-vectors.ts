// Loader for the shared Rust-core test vectors in
// mobile/crates/memento-core/tests/vectors/. Written by scripts/gen-rust-core-vectors.ts
// straight from libsodium-wrappers with fixed keys and nonces, never through the website's
// services, so the tests that load them here are an independent check of those services.
// Used by rust-core.vectors.test.ts (crypto primitives, notes) and the account, vault and
// prompts feature tests (which `shared/` may not import).
import { existsSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';

// __dirname rather than import.meta.url: under the jsdom environment import.meta.url is
// not a file: URL. Vitest provides __dirname in every environment.
const VECTORS_DIR = resolve(
  __dirname,
  '../../../../../../mobile/crates/memento-core/tests/vectors'
);

export interface RustCoreFixture<C> {
  description: string;
  generator: string;
  cases: C[];
}

/** How an item value reads on the website, as the Rust core must classify it. */
export type ExpectedItemText =
  | { kind: 'decrypted'; value: string }
  | { kind: 'legacyPlaintext'; value: string }
  | { kind: 'undecryptable' };

/** Read one fixture; throws a clear error when it is missing or malformed. */
export function loadRustCoreFixture<C>(name: string): RustCoreFixture<C> {
  const path = resolve(VECTORS_DIR, name);
  if (!existsSync(path)) {
    throw new Error(
      `Missing Rust-core vector fixture ${path}. Generate it from website/ with ` +
        '`bun scripts/gen-rust-core-vectors.ts`.'
    );
  }
  const fixture = JSON.parse(readFileSync(path, 'utf8')) as RustCoreFixture<C>;
  if (
    fixture.generator !== 'libsodium-wrappers 0.8.4' ||
    !Array.isArray(fixture.cases) ||
    fixture.cases.length === 0
  ) {
    throw new Error(`Rust-core vector fixture ${path} is malformed`);
  }
  return fixture;
}
