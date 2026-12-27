import sodium from 'libsodium-wrappers-sumo';
import { Argon2InputError } from 'wasm-argon2id-simd';
import { afterEach, beforeAll, describe, expect, it, vi } from 'vite-plus/test';

const created = vi.hoisted(() => ({
  destroys: [] as ReturnType<typeof vi.fn>[],
  options: [] as unknown[],
}));
vi.mock('wasm-argon2id-simd', async importOriginal => {
  const actual = await importOriginal<typeof import('wasm-argon2id-simd')>();
  return {
    ...actual,
    createArgon2id: (options: Parameters<typeof actual.createArgon2id>[0]) => {
      const engine = actual.createArgon2id(options);
      const destroy = vi.fn(engine.destroy);
      created.destroys.push(destroy);
      created.options.push(options);
      return { ...engine, destroy };
    },
  };
});

import {
  deriveStretched,
  kitStretch,
  resetArgon2ForTests,
} from '@/shared/lib/crypto/argon2';

const CEILING = { opsLimit: 16, memLimit: 1073741824 };
// A plain-realm copy: jsdom's TextEncoder returns another realm's Uint8Array, which libsodium
// refuses.
const PASS = Uint8Array.from(new TextEncoder().encode('kit test passphrase'));
const SALT = new Uint8Array(16).fill(7);
const COST = { opsLimit: 2, memLimit: 16384 * 1024 };

beforeAll(async () => {
  await sodium.ready;
});

afterEach(() => {
  resetArgon2ForTests();
  created.destroys.length = 0;
  created.options.length = 0;
});

describe('kitStretch', () => {
  it('gives the bytes of libsodium crypto_pwhash', async () => {
    const expected = sodium.crypto_pwhash(
      32,
      PASS,
      SALT,
      COST.opsLimit,
      COST.memLimit,
      sodium.crypto_pwhash_ALG_ARGON2ID13
    );
    expect(Array.from(await kitStretch(PASS, SALT, COST, CEILING))).toEqual(
      Array.from(expected)
    );
  });

  it('gives the same bytes on the libsodium fallback', async () => {
    const wasm = await kitStretch(PASS, SALT, COST, CEILING);
    resetArgon2ForTests({ backend: 'libsodium' });
    const fallback = await kitStretch(PASS, SALT, COST, CEILING);
    expect(Array.from(fallback)).toEqual(Array.from(wasm));
  });

  it('runs on its own instance with the kit ceiling, and destroys it after use', async () => {
    await kitStretch(PASS, SALT, COST, CEILING);
    expect(created.options).toHaveLength(1);
    expect(created.options[0]).toMatchObject({
      maxMemLimit: CEILING.memLimit,
      maxOpsLimit: CEILING.opsLimit,
      fallback: 'libsodium',
    });
    expect(created.destroys[0]).toHaveBeenCalledTimes(1);
  });

  it('destroys the instance when the hash fails', async () => {
    await expect(
      kitStretch(PASS, new Uint8Array(3), COST, CEILING)
    ).rejects.toBeInstanceOf(Argon2InputError);
    expect(created.destroys[0]).toHaveBeenCalledTimes(1);
  });

  it('refuses a cost above the ceiling it was given', async () => {
    await expect(
      kitStretch(PASS, SALT, { opsLimit: 17, memLimit: COST.memLimit }, CEILING)
    ).rejects.toBeInstanceOf(Argon2InputError);
    await expect(
      kitStretch(
        PASS,
        SALT,
        { opsLimit: 2, memLimit: CEILING.memLimit + 2048 },
        CEILING
      )
    ).rejects.toBeInstanceOf(Argon2InputError);
  });

  it('leaves the shared login/lock instance at 64 MiB, t = 4', async () => {
    await expect(
      deriveStretched(PASS, SALT, { mKiB: 65537, t: 3 })
    ).rejects.toBeInstanceOf(Argon2InputError);
    await expect(
      deriveStretched(PASS, SALT, { mKiB: 65536, t: 5 })
    ).rejects.toBeInstanceOf(Argon2InputError);
    const shared = created.options.find(
      o => (o as { maxMemLimit: number }).maxMemLimit === 67108864
    );
    expect(shared).toMatchObject({ maxMemLimit: 67108864, maxOpsLimit: 4 });
  });
});
