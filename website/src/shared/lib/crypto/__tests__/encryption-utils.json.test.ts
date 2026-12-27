// website/src/shared/lib/crypto/__tests__/encryption-utils.json.test.ts
import { describe, it, expect, beforeAll } from 'vite-plus/test';
import {
  encryptionService,
  initializeEncryption,
} from '@/shared/lib/crypto/encryption';
import { encryptJson, decryptJson } from '@/shared/lib/crypto/encryption-utils';

describe('encryptJson / decryptJson', () => {
  let key: Uint8Array;

  beforeAll(async () => {
    await initializeEncryption();
    key = encryptionService.generateDataEncryptionKey();
  });

  const sample = {
    name: 'Ünïcödé 日本語 🔐',
    createdAt: '2026-10-24T10:20:30.000Z',
    filters: { tags: [], nested: { depth: [1, 2, { x: null }] } },
    empty: [],
  };

  it('round-trips a nested object', async () => {
    const out = await decryptJson<typeof sample>(
      await encryptJson(sample, key),
      key
    );
    expect(out).toEqual(sample);
  });

  it('never exposes the plaintext in the output', async () => {
    const out = await encryptJson(sample, key);
    expect(out).not.toContain('Ünïcödé');
    expect(out).not.toContain('2026-10-24');
    expect(out).not.toContain('depth');
  });

  const DEC = 'Failed to decrypt JSON';
  const expectDecryptFails = async (input: string, k: Uint8Array = key) => {
    const err = await decryptJson(input, k).then(
      () => null,
      (e: unknown) => e
    );
    expect(err).toBeInstanceOf(Error);
    expect((err as Error).message).toBe(DEC);
    expect((err as Error).message).not.toContain('not json');
  };
  const b64 = (b: Uint8Array) =>
    btoa(String.fromCharCode(...b))
      .replace(/\+/g, '-')
      .replace(/\//g, '_')
      .replace(/=+$/, '');
  const unb64 = (s: string) =>
    Uint8Array.from(atob(s.replace(/-/g, '+').replace(/_/g, '/')), c =>
      c.charCodeAt(0)
    );

  it('throws with the wrong key', async () => {
    const out = await encryptJson(sample, key);
    await expectDecryptFails(
      out,
      encryptionService.generateDataEncryptionKey()
    );
  });

  it('throws when the ciphertext is tampered', async () => {
    const env = JSON.parse(await encryptJson(sample, key));
    const bytes = unb64(env.ciphertext);
    bytes[0] ^= 0x01;
    env.ciphertext = b64(bytes);
    await expectDecryptFails(JSON.stringify(env));
  });

  it('throws when the nonce is modified', async () => {
    const env = JSON.parse(await encryptJson(sample, key));
    const bytes = unb64(env.nonce);
    bytes[0] ^= 0x01;
    env.nonce = b64(bytes);
    await expectDecryptFails(JSON.stringify(env));
  });

  it('throws on bad base64 in the ciphertext', async () => {
    const env = JSON.parse(await encryptJson(sample, key));
    env.ciphertext = '!!!not base64!!!';
    await expectDecryptFails(JSON.stringify(env));
  });

  it('throws on an unsupported envelope version', async () => {
    const env = JSON.parse(await encryptJson(sample, key));
    env.version = 'v1';
    await expectDecryptFails(JSON.stringify(env));
  });

  it('throws when the plaintext inside a valid envelope is not JSON', async () => {
    const envelope = await encryptionService.encryptData('not json {', key);
    await expectDecryptFails(JSON.stringify(envelope));
  });

  it('throws on a malformed envelope', async () => {
    await expectDecryptFails('not an envelope');
    await expectDecryptFails('{"version":"v2"}');
    await expectDecryptFails('null');
  });

  it('encryptJson throws a clear error without plaintext on a bad key', async () => {
    const err = await encryptJson(
      { secret: 'not json' },
      new Uint8Array(3)
    ).then(
      () => null,
      (e: unknown) => e
    );
    expect(err).toBeInstanceOf(Error);
    expect((err as Error).message).toBe('Failed to encrypt JSON');
    expect((err as Error).message).not.toContain('not json');
  });
});
