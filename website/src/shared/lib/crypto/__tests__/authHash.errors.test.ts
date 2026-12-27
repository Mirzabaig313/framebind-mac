// @vitest-environment node
// Parameter floor, ill-formed passwords and engine failures. No real hash runs here: the
// Argon2id package is mocked at its boundary so each failure can be produced on demand.
import { beforeEach, describe, expect, it, vi } from 'vite-plus/test';
import {
  Argon2AbortError,
  Argon2InputError,
  Argon2UnavailableError,
  type UnavailableReason,
} from 'wasm-argon2id-simd';

const engine = vi.hoisted(() => ({
  argon2idRaw: vi.fn(),
  hashEncoded: vi.fn(),
  verifyEncoded: vi.fn(),
  prewarm: vi.fn(),
  destroy: vi.fn(),
  options: [] as unknown[],
  createError: undefined as unknown,
}));

// Pass-through to the real BLAKE2b, recording outputs; `fail` makes the next call throw.
const blake = vi.hoisted(() => ({
  fail: undefined as unknown,
  outputs: [] as Uint8Array[],
}));

vi.mock('@noble/hashes/blake2', async importOriginal => {
  const actual = await importOriginal<typeof import('@noble/hashes/blake2')>();
  const wrapped = Object.assign(
    (...args: Parameters<typeof actual.blake2b>) => {
      if (blake.fail) throw blake.fail;
      const out = actual.blake2b(...args);
      blake.outputs.push(out);
      return out;
    },
    actual.blake2b
  );
  return { ...actual, blake2b: wrapped };
});

vi.mock('wasm-argon2id-simd', async importOriginal => {
  const actual = await importOriginal<typeof import('wasm-argon2id-simd')>();
  return {
    ...actual,
    createArgon2id: (options: unknown) => {
      if (engine.createError) throw engine.createError;
      engine.options.push(options);
      return engine;
    },
  };
});

import sodium from 'libsodium-wrappers';
import {
  AUTH_KDF_DEFAULT,
  AuthHashUnavailableError,
  AuthKdfRejected,
  assertAuthParams,
  authSaltFromBase64,
  authSaltToBase64,
  deriveAuthHash,
} from '@/shared/lib/crypto/authHash';
import {
  deriveStretched,
  LockCheckUnavailableError,
  lockHash,
  lockVerify,
  prewarmArgon2,
  resetArgon2ForTests,
} from '@/shared/lib/crypto/argon2';

const salt = new Uint8Array(16).fill(7);
const kdf = { ...AUTH_KDF_DEFAULT };

beforeEach(() => {
  resetArgon2ForTests();
  engine.argon2idRaw.mockReset();
  engine.hashEncoded.mockReset();
  engine.verifyEncoded.mockReset();
  engine.prewarm.mockReset();
  engine.options.length = 0;
  engine.createError = undefined;
  blake.fail = undefined;
  blake.outputs.length = 0;
});

describe('parameter floor', () => {
  const weak: Array<[string, unknown]> = [
    ['m below 64 MiB', { ...kdf, mKiB: 65535 }],
    ['m far below', { ...kdf, mKiB: 19456 }],
    ['t below 3', { ...kdf, t: 2 }],
    ['p of 2', { ...kdf, p: 2 }],
    ['p of 0', { ...kdf, p: 0 }],
    ['unknown alg', { ...kdf, alg: 'argon2i13' }],
    ['missing alg', { mKiB: 65536, t: 3, p: 1 }],
    ['non-integer m', { ...kdf, mKiB: 65536.5 }],
    ['string t', { ...kdf, t: '3' }],
    ['NaN t', { ...kdf, t: Number.NaN }],
    ['m above what this client computes', { ...kdf, mKiB: 131072 }],
    ['t above what this client computes', { ...kdf, t: 5 }],
    ['null', null],
    ['not an object', 'argon2id13'],
  ];

  it.each(weak)('rejects %s', async (_label, bad) => {
    await expect(
      deriveAuthHash('password', { salt, kdf: bad as typeof kdf })
    ).rejects.toBeInstanceOf(AuthKdfRejected);
    expect(() => assertAuthParams({ salt, kdf: bad })).toThrow(AuthKdfRejected);
    expect(engine.argon2idRaw).not.toHaveBeenCalled();
  });

  it.each([
    ['15-byte salt', new Uint8Array(15)],
    ['empty salt', new Uint8Array(0)],
    ['17-byte salt', new Uint8Array(17)],
    ['not bytes', 'AAAAAAAAAAAAAAAAAAAAAA=='],
  ])('rejects a %s', async (_label, badSalt) => {
    await expect(
      deriveAuthHash('password', { salt: badSalt as Uint8Array, kdf })
    ).rejects.toBeInstanceOf(AuthKdfRejected);
    expect(engine.argon2idRaw).not.toHaveBeenCalled();
  });

  it('accepts the default and t = 4', () => {
    expect(() => assertAuthParams({ salt, kdf })).not.toThrow();
    expect(() =>
      assertAuthParams({ salt, kdf: { ...kdf, t: 4 } })
    ).not.toThrow();
  });
});

describe('ill-formed passwords', () => {
  it.each([
    ['lone high surrogate', 'pass\ud800word'],
    ['lone low surrogate', '\udc00password'],
    ['reversed pair', 'pw\udc00\ud800'],
  ])('rejects a %s', async (_label, pw) => {
    await expect(deriveAuthHash(pw, { salt, kdf })).rejects.toBeInstanceOf(
      AuthKdfRejected
    );
    expect(engine.argon2idRaw).not.toHaveBeenCalled();
  });

  describe('without String.prototype.isWellFormed (engines before ES2024)', () => {
    let saved: PropertyDescriptor | undefined;
    beforeEach(() => {
      saved = Object.getOwnPropertyDescriptor(String.prototype, 'isWellFormed');
      Reflect.deleteProperty(String.prototype, 'isWellFormed');
      return () => {
        if (saved)
          Object.defineProperty(String.prototype, 'isWellFormed', saved);
      };
    });

    it.each([
      ['lone high surrogate', 'pass\ud800word'],
      ['lone high surrogate at the end', 'password\ud83d'],
      ['lone low surrogate', '\udc00password'],
      ['reversed pair', 'pw\udc00\ud800'],
    ])('rejects a %s', async (_label, pw) => {
      expect('isWellFormed' in String.prototype).toBe(false);
      await expect(deriveAuthHash(pw, { salt, kdf })).rejects.toBeInstanceOf(
        AuthKdfRejected
      );
      expect(engine.argon2idRaw).not.toHaveBeenCalled();
    });

    it.each([
      ['emoji (valid pair)', '\ud83d\udd10 vault'],
      ['two adjacent pairs', '\ud83e\udd8a\ud83d\udc69'],
      ['plain text', 'password'],
    ])('accepts %s', async (_label, pw) => {
      expect('isWellFormed' in String.prototype).toBe(false);
      engine.argon2idRaw.mockResolvedValue(new Uint8Array(32).fill(1));
      await expect(deriveAuthHash(pw, { salt, kdf })).resolves.toMatch(
        /^[A-Za-z0-9_-]{43}$/
      );
      expect(engine.argon2idRaw).toHaveBeenCalledTimes(1);
    });
  });

  it('rejects a non-string password', async () => {
    await expect(
      deriveAuthHash(42 as unknown as string, { salt, kdf })
    ).rejects.toBeInstanceOf(AuthKdfRejected);
  });
});

describe('engine failures are "try again", never a wrong password', () => {
  const reasons: UnavailableReason[] = [
    'memory',
    'simd',
    'csp',
    'worker',
    'busy',
    'unsupported',
    'destroyed',
  ];

  it.each(reasons)('Argon2UnavailableError(%s)', async reason => {
    const cause = new Argon2UnavailableError(reason, 'nope');
    engine.argon2idRaw.mockRejectedValue(cause);
    const err = await deriveAuthHash('password', { salt, kdf }).catch(
      (e: unknown) => e
    );
    expect(err).toBeInstanceOf(AuthHashUnavailableError);
    expect(err).not.toBeInstanceOf(AuthKdfRejected);
    expect((err as AuthHashUnavailableError).reason).toBe(reason);
    expect((err as AuthHashUnavailableError).cause).toBe(cause);
  });

  it.each([
    ['aborted', new Argon2AbortError()],
    ['input', new Argon2InputError('bad')],
    ['internal', new Error('wasm trap')],
    ['internal', 'boom'],
  ])('reason %s for %s', async (reason, cause) => {
    engine.argon2idRaw.mockRejectedValue(cause);
    const err = await deriveAuthHash('password', { salt, kdf }).catch(
      (e: unknown) => e
    );
    expect(err).toBeInstanceOf(AuthHashUnavailableError);
    expect(err).not.toBeInstanceOf(AuthKdfRejected);
    expect((err as AuthHashUnavailableError).reason).toBe(reason);
    expect((err as AuthHashUnavailableError).cause).toBe(cause);
  });

  it('a malformed engine result is "try again" (internal)', async () => {
    engine.argon2idRaw.mockResolvedValue(new Uint8Array(16));
    const err = await deriveAuthHash('password', { salt, kdf }).catch(
      (e: unknown) => e
    );
    expect(err).toBeInstanceOf(AuthHashUnavailableError);
    expect((err as AuthHashUnavailableError).reason).toBe('internal');
  });

  it('an engine that cannot be created is "try again" (internal)', async () => {
    const cause = new RangeError('maxWorkers must be an integer');
    engine.createError = cause;
    const err = await deriveAuthHash('password', { salt, kdf }).catch(
      (e: unknown) => e
    );
    expect(err).toBeInstanceOf(AuthHashUnavailableError);
    expect((err as AuthHashUnavailableError).reason).toBe('internal');
    expect((err as AuthHashUnavailableError).cause).toBe(cause);
  });

  it('a failure in the kdf step is "try again" and still wipes', async () => {
    const stretched = new Uint8Array(32).fill(9);
    engine.argon2idRaw.mockResolvedValue(stretched);
    const cause = new Error('kdf failed');
    blake.fail = cause;
    const err = await deriveAuthHash('password', { salt, kdf }).catch(
      (e: unknown) => e
    );
    expect(err).toBeInstanceOf(AuthHashUnavailableError);
    expect((err as AuthHashUnavailableError).reason).toBe('internal');
    expect((err as AuthHashUnavailableError).cause).toBe(cause);
    expect(stretched.every(b => b === 0)).toBe(true);
  });

  it('never hands stretched or authHash to libsodium, and wipes the authHash bytes', async () => {
    const stretched = new Uint8Array(32).fill(9);
    engine.argon2idRaw.mockResolvedValue(stretched);
    const spies = [
      vi.spyOn(sodium, 'crypto_kdf_derive_from_key'),
      vi.spyOn(sodium, 'crypto_generichash'),
      vi.spyOn(sodium, 'to_base64'),
    ];
    try {
      const out = await deriveAuthHash('password', { salt, kdf });
      expect(out).toMatch(/^[A-Za-z0-9_-]{43}$/);
      for (const spy of spies) expect(spy).not.toHaveBeenCalled();
      expect(blake.outputs).toHaveLength(1);
      expect(blake.outputs[0].every(b => b === 0)).toBe(true);
    } finally {
      for (const spy of spies) spy.mockRestore();
    }
  });

  it('libsodium failing to load is "try again"', async () => {
    const cause = new Error('libsodium did not initialise');
    const failed = Promise.reject(cause);
    failed.catch(() => {});
    const saved = Object.getOwnPropertyDescriptor(sodium, 'ready');
    Object.defineProperty(sodium, 'ready', {
      value: failed,
      configurable: true,
      writable: true,
    });
    try {
      const err = await deriveAuthHash('password', { salt, kdf }).catch(
        (e: unknown) => e
      );
      expect(err).toBeInstanceOf(AuthHashUnavailableError);
      expect((err as AuthHashUnavailableError).reason).toBe('internal');
      expect((err as AuthHashUnavailableError).cause).toBe(cause);
      expect(engine.argon2idRaw).not.toHaveBeenCalled();
    } finally {
      if (saved) Object.defineProperty(sodium, 'ready', saved);
    }
  });

  it('never puts the password in the error', async () => {
    engine.argon2idRaw.mockRejectedValue(
      new Argon2UnavailableError('memory', 'out of memory')
    );
    const err = (await deriveAuthHash('hunter2-secret', { salt, kdf }).catch(
      (e: unknown) => e
    )) as Error;
    expect(String(err.message)).not.toContain('hunter2');
  });
});

describe('lock check errors (never false, never a wrong secret)', () => {
  const lockError = async (p: Promise<unknown>) => {
    const err = await p.then(
      () => undefined,
      (e: unknown) => e
    );
    expect(err).toBeInstanceOf(LockCheckUnavailableError);
    return err as LockCheckUnavailableError;
  };

  it.each(['memory', 'worker', 'busy', 'csp'] as const)(
    'lockVerify: engine failure (%s) is reason engine',
    async r => {
      const cause = new Argon2UnavailableError(r, 'nope');
      engine.verifyEncoded.mockRejectedValue(cause);
      const err = await lockError(lockVerify('$argon2id$x', new Uint8Array(1)));
      expect(err.reason).toBe('engine');
      expect(err.cause).toBe(cause);
    }
  );

  it('lockVerify: abort and unexpected errors are reason engine', async () => {
    engine.verifyEncoded.mockRejectedValueOnce(new Argon2AbortError());
    expect(
      (await lockError(lockVerify('$argon2id$x', new Uint8Array(1)))).reason
    ).toBe('engine');
    engine.verifyEncoded.mockRejectedValueOnce(new Error('trap'));
    expect(
      (await lockError(lockVerify('$argon2id$x', new Uint8Array(1)))).reason
    ).toBe('engine');
  });

  it('lockVerify: an unusable stored string is reason stored-value', async () => {
    const cause = new Argon2InputError(
      'stored opsLimit is below the configured floor'
    );
    engine.verifyEncoded.mockRejectedValue(cause);
    const err = await lockError(lockVerify('$argon2id$x', new Uint8Array(1)));
    expect(err.reason).toBe('stored-value');
    expect(err.cause).toBe(cause);
  });

  it('lockVerify: a non-string stored value is reason stored-value', async () => {
    const err = await lockError(
      lockVerify(null as unknown as string, new Uint8Array(1))
    );
    expect(err.reason).toBe('stored-value');
    expect(engine.verifyEncoded).not.toHaveBeenCalled();
  });

  it('lockVerify / lockHash: a non-bytes secret is reason input', async () => {
    const bad = 'pin' as unknown as Uint8Array;
    expect((await lockError(lockVerify('$argon2id$x', bad))).reason).toBe(
      'input'
    );
    expect((await lockError(lockHash(bad))).reason).toBe('input');
    expect(engine.verifyEncoded).not.toHaveBeenCalled();
    expect(engine.hashEncoded).not.toHaveBeenCalled();
  });

  it('lockHash: an engine failure is reason engine', async () => {
    const cause = new Argon2UnavailableError('memory', 'nope');
    engine.hashEncoded.mockRejectedValue(cause);
    const err = await lockError(lockHash(new Uint8Array(1)));
    expect(err.reason).toBe('engine');
    expect(err.cause).toBe(cause);
  });
});

describe('engine construction failures are rejections, never synchronous throws', () => {
  const cause = new RangeError('bad pool option');
  beforeEach(() => {
    engine.createError = cause;
  });

  it('deriveStretched rejects with the original error', async () => {
    const p = deriveStretched(new Uint8Array(1), salt, kdf);
    expect(p).toBeInstanceOf(Promise);
    await expect(p).rejects.toBe(cause);
  });

  it('lockHash rejects with reason engine', async () => {
    const p = lockHash(new Uint8Array(1));
    expect(p).toBeInstanceOf(Promise);
    const err = await p.catch((e: unknown) => e);
    expect(err).toBeInstanceOf(LockCheckUnavailableError);
    expect((err as LockCheckUnavailableError).reason).toBe('engine');
    expect((err as LockCheckUnavailableError).cause).toBe(cause);
  });

  it('lockVerify rejects with reason engine', async () => {
    const p = lockVerify('$argon2id$x', new Uint8Array(1));
    expect(p).toBeInstanceOf(Promise);
    const err = await p.catch((e: unknown) => e);
    expect(err).toBeInstanceOf(LockCheckUnavailableError);
    expect((err as LockCheckUnavailableError).reason).toBe('engine');
  });

  it('prewarmArgon2 does not throw, and a later call can still create the engine', async () => {
    expect(() => prewarmArgon2()).not.toThrow();
    engine.createError = undefined;
    engine.hashEncoded.mockResolvedValue('$argon2id$ok');
    await expect(lockHash(new Uint8Array(1))).resolves.toBe('$argon2id$ok');
  });

  it('prewarmArgon2 does not throw when prewarm itself throws', () => {
    engine.createError = undefined;
    engine.prewarm.mockImplementation(() => {
      throw new Error('spawn failed');
    });
    expect(() => prewarmArgon2()).not.toThrow();
  });
});

describe('the shared engine', () => {
  it('is created once with the reviewed options', async () => {
    engine.argon2idRaw.mockResolvedValue(new Uint8Array(32).fill(1));
    await deriveAuthHash('a', { salt, kdf });
    await deriveAuthHash('b', { salt, kdf });
    expect(engine.options).toHaveLength(1);
    expect(engine.options[0]).toMatchObject({
      maxWorkers: 1,
      maxMemLimit: 67108864,
      maxOpsLimit: 4,
      fallback: 'libsodium',
      readyTimeoutMs: 10000,
      jobTimeoutMs: 30000,
    });
    expect(
      typeof (engine.options[0] as { sodiumLoader: unknown }).sodiumLoader
    ).toBe('function');
  });

  it('keeps the package default (a module worker) where Worker exists', async () => {
    vi.stubGlobal('Worker', function Worker() {});
    try {
      resetArgon2ForTests();
      engine.argon2idRaw.mockResolvedValue(new Uint8Array(32).fill(1));
      await deriveAuthHash('a', { salt, kdf });
      expect((engine.options[0] as { mode?: string }).mode).toBeUndefined();
    } finally {
      vi.unstubAllGlobals();
    }
  });

  it('runs inline where there is no Worker (the extension service worker)', async () => {
    vi.stubGlobal('Worker', undefined);
    try {
      resetArgon2ForTests();
      engine.argon2idRaw.mockResolvedValue(new Uint8Array(32).fill(1));
      await deriveAuthHash('a', { salt, kdf });
      expect(engine.options[0]).toMatchObject({ mode: 'inline' });
    } finally {
      vi.unstubAllGlobals();
    }
  });

  it('calls argon2idRaw with the sign-in parameters and wipes the inputs', async () => {
    let seen: { password: Uint8Array; salt: Uint8Array } | undefined;
    let passwordDuringHash: string | undefined;
    const stretched = new Uint8Array(32).fill(9);
    engine.argon2idRaw.mockImplementation(
      async (p: { password: Uint8Array; salt: Uint8Array }) => {
        seen = p;
        passwordDuringHash = new TextDecoder().decode(p.password);
        return stretched;
      }
    );
    await deriveAuthHash('Cafe\u0301', { salt, kdf });
    // NFKC-normalised UTF-8, intact while the hash ran.
    expect(passwordDuringHash).toBe('Caf\u00e9');
    expect(engine.argon2idRaw).toHaveBeenCalledWith({
      password: expect.any(Uint8Array),
      salt,
      t: 3,
      m: 65536,
      p: 1,
      outLen: 32,
    });
    // Wiped afterwards.
    expect(seen?.password.every(b => b === 0)).toBe(true);
    expect(stretched.every(b => b === 0)).toBe(true);
  });

  it('lockHash and lockVerify use the 64 MiB, t = 4 cost and floor', async () => {
    engine.hashEncoded.mockResolvedValue('$argon2id$encoded');
    engine.verifyEncoded.mockResolvedValue(false);
    const secret = new Uint8Array([1, 2, 3]);
    expect(await lockHash(secret)).toBe('$argon2id$encoded');
    expect(engine.hashEncoded).toHaveBeenCalledWith(secret, {
      opsLimit: 4,
      memLimit: 67108864,
    });
    expect(await lockVerify('$argon2id$encoded', secret)).toBe(false);
    expect(engine.verifyEncoded).toHaveBeenCalledWith(
      '$argon2id$encoded',
      secret,
      { minOpsLimit: 4, minMemLimit: 67108864 }
    );
  });

  it('prewarmArgon2 starts the shared engine', () => {
    prewarmArgon2();
    expect(engine.prewarm).toHaveBeenCalledTimes(1);
  });
});

describe('salt base64', () => {
  it('round-trips standard base64', () => {
    const s = new Uint8Array(16).map((_, i) => i * 17);
    const b64 = authSaltToBase64(s);
    expect(b64).toBe(Buffer.from(s).toString('base64'));
    expect(authSaltFromBase64(b64)).toEqual(s);
  });

  it.each([
    ['too short', Buffer.alloc(15).toString('base64')],
    ['too long', Buffer.alloc(17).toString('base64')],
    ['not base64', '!!!!not-base64!!!!!!!!=='],
    ['empty', ''],
    ['not a string', 7],
  ])('rejects %s', (_label, bad) => {
    expect(() => authSaltFromBase64(bad as string)).toThrow(AuthKdfRejected);
  });
});
