// @vitest-environment node
// The authHash KDF step runs on @noble/hashes BLAKE2b, so stretched and authHash never enter
// libsodium's wasm heap (which is freed without zeroing). It must stay byte-identical to
// libsodium's crypto_kdf_derive_from_key, which the vectors were generated with.
import { describe, expect, it } from 'vite-plus/test';
import sodium from 'libsodium-wrappers-sumo';
import { deriveSubkey, toBase64Url } from '@/shared/lib/crypto/authHash';

describe('deriveSubkey = libsodium crypto_kdf_derive_from_key', () => {
  it('matches libsodium on random keys, ids and contexts', async () => {
    await sodium.ready;
    const cases: Array<[number, string]> = [
      [1, 'mmauth01'],
      [0, 'mmauth01'],
      [2, 'mmauth01'],
      [255, 'Examples'],
      [256, '__init__'],
      [0x01020304, 'abcdefgh'],
      [Number.MAX_SAFE_INTEGER, 'mmauth01'],
    ];
    for (let i = 0; i < 24; i++) {
      const key = sodium.randombytes_buf(32);
      const [id, ctx] = cases[i % cases.length];
      // libsodium-wrappers takes ids of 2^31 and above only as a bigint.
      const expected = sodium.crypto_kdf_derive_from_key(
        32,
        (id > 0x7fffffff ? BigInt(id) : id) as number,
        ctx,
        key
      );
      expect(deriveSubkey(key.slice(), id, ctx)).toEqual(expected);
    }
  });

  it('does not modify the key', () => {
    const key = new Uint8Array(32).map((_, i) => i);
    deriveSubkey(key, 1, 'mmauth01');
    expect(key).toEqual(new Uint8Array(32).map((_, i) => i));
  });

  it.each([
    ['a 31-byte key', new Uint8Array(31), 1, 'mmauth01'],
    ['a 33-byte key', new Uint8Array(33), 1, 'mmauth01'],
    ['a short context', new Uint8Array(32), 1, 'mmauth'],
    ['a long context', new Uint8Array(32), 1, 'mmauth012'],
    ['a non-ASCII context', new Uint8Array(32), 1, 'mmauth0é'],
    ['a negative id', new Uint8Array(32), -1, 'mmauth01'],
    ['a fractional id', new Uint8Array(32), 1.5, 'mmauth01'],
  ])('rejects %s', (_label, key, id, ctx) => {
    expect(() => deriveSubkey(key, id, ctx)).toThrow();
  });
});

describe('toBase64Url', () => {
  it('matches libsodium URLSAFE_NO_PADDING for every length 0..70', async () => {
    await sodium.ready;
    for (let n = 0; n <= 70; n++) {
      const bytes = sodium.randombytes_buf(n);
      expect(toBase64Url(bytes)).toBe(
        n === 0
          ? ''
          : sodium.to_base64(bytes, sodium.base64_variants.URLSAFE_NO_PADDING)
      );
    }
  });

  it('uses the URL-safe alphabet', () => {
    expect(toBase64Url(new Uint8Array([0xfb, 0xff, 0xbf]))).toBe('-_-_');
  });
});
