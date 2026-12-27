// The credential helpers both surfaces share. The Argon2id hash is mocked at authHash.ts (the
// real derivation and its vectors are tested next to it); parameter checks are the real ones.
import { beforeEach, describe, expect, it, vi } from 'vite-plus/test';

const derive = vi.hoisted(() => ({
  deriveAuthHash: vi.fn(),
  newAuthSalt: vi.fn(),
}));

vi.mock('@/shared/lib/crypto/authHash', async importOriginal => ({
  ...(await importOriginal<typeof import('@/shared/lib/crypto/authHash')>()),
  deriveAuthHash: derive.deriveAuthHash,
  newAuthSalt: derive.newAuthSalt,
}));

import {
  AUTH_KDF_DEFAULT,
  AuthHashUnavailableError,
  AuthKdfRejected,
  authSaltToBase64,
} from '@/shared/lib/crypto/authHash';
import {
  PasswordTextRejected,
  authHashFromPrelogin,
  buildNewAuthCredential,
} from '@/shared/lib/crypto/authCredential';

const SALT = Uint8Array.from({ length: 16 }, (_, i) => i + 1);
const SALT_B64 = authSaltToBase64(SALT);
const HASH = 'A'.repeat(43);
const GOOD = {
  kdf: { alg: 'argon2id13', mKiB: 65536, t: 3, p: 1 },
  salt: SALT_B64,
};

beforeEach(() => {
  derive.deriveAuthHash.mockReset();
  derive.deriveAuthHash.mockResolvedValue(HASH);
  derive.newAuthSalt.mockReset();
  derive.newAuthSalt.mockResolvedValue(SALT);
});

describe('authHashFromPrelogin', () => {
  it('derives from the decoded salt and the answer parameters', async () => {
    await expect(authHashFromPrelogin(GOOD, 'pw')).resolves.toBe(HASH);
    const [password, params] = derive.deriveAuthHash.mock.calls[0];
    expect(password).toBe('pw');
    expect(params.salt).toEqual(SALT);
    expect(params.kdf).toEqual(GOOD.kdf);
  });

  it.each([
    ['memory below the floor', { ...GOOD, kdf: { ...GOOD.kdf, mKiB: 8192 } }],
    ['passes below the floor', { ...GOOD, kdf: { ...GOOD.kdf, t: 1 } }],
    ['parallelism other than 1', { ...GOOD, kdf: { ...GOOD.kdf, p: 4 } }],
    ['another algorithm', { ...GOOD, kdf: { ...GOOD.kdf, alg: 'argon2i13' } }],
    [
      'memory above the ceiling',
      { ...GOOD, kdf: { ...GOOD.kdf, mKiB: 1 << 20 } },
    ],
    ['string numbers', { ...GOOD, kdf: { ...GOOD.kdf, mKiB: '65536' } }],
    ['no kdf', { salt: SALT_B64 }],
    ['an 8-byte salt', { ...GOOD, salt: btoa('12345678') }],
    ['a non-string salt', { ...GOOD, salt: Array.from(SALT) }],
    ['no salt', { kdf: GOOD.kdf }],
    ['null', null],
    ['undefined', undefined],
    ['a string', 'nope'],
    ['an array', [GOOD]],
  ])('refuses %s and derives nothing', async (_name, answer) => {
    await expect(authHashFromPrelogin(answer, 'pw')).rejects.toBeInstanceOf(
      AuthKdfRejected
    );
    expect(derive.deriveAuthHash).not.toHaveBeenCalled();
  });

  it('reports bad password text as the user input, not as unsafe settings', async () => {
    derive.deriveAuthHash.mockRejectedValue(
      new AuthKdfRejected('The password contains invalid characters')
    );
    await expect(authHashFromPrelogin(GOOD, '\uD800')).rejects.toBeInstanceOf(
      PasswordTextRejected
    );
  });

  it('passes "could not compute here" through unchanged', async () => {
    const unavailable = new AuthHashUnavailableError(new Error('worker'));
    derive.deriveAuthHash.mockRejectedValue(unavailable);
    await expect(authHashFromPrelogin(GOOD, 'pw')).rejects.toBe(unavailable);
  });
});

describe('buildNewAuthCredential', () => {
  it('makes a fresh salt, uses the default parameters and returns the API encodings', async () => {
    const credential = await buildNewAuthCredential('Correct-Horse-9');
    expect(credential).toEqual({
      authHash: HASH,
      authSalt: SALT_B64,
      authKdf: { ...AUTH_KDF_DEFAULT },
    });
    const [password, params] = derive.deriveAuthHash.mock.calls[0];
    expect(password).toBe('Correct-Horse-9');
    expect(params).toEqual({ salt: SALT, kdf: { ...AUTH_KDF_DEFAULT } });
    expect(Object.isFrozen(credential.authKdf)).toBe(false);
  });

  it('takes a new salt each time', async () => {
    const other = Uint8Array.from({ length: 16 }, () => 9);
    derive.newAuthSalt.mockResolvedValueOnce(SALT).mockResolvedValueOnce(other);
    const a = await buildNewAuthCredential('pw-one-A1!');
    const b = await buildNewAuthCredential('pw-one-A1!');
    expect(a.authSalt).not.toBe(b.authSalt);
  });

  it('reports bad password text as such', async () => {
    derive.deriveAuthHash.mockRejectedValue(
      new AuthKdfRejected('The password contains invalid characters')
    );
    await expect(buildNewAuthCredential('\uDC00')).rejects.toBeInstanceOf(
      PasswordTextRejected
    );
  });

  it('passes "could not compute here" through unchanged', async () => {
    const unavailable = new AuthHashUnavailableError(new Error('worker'));
    derive.deriveAuthHash.mockRejectedValue(unavailable);
    await expect(buildNewAuthCredential('pw')).rejects.toBe(unavailable);
  });
});
