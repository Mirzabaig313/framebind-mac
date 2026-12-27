import { describe, it, expect, beforeAll } from 'vite-plus/test';
import sodium from 'libsodium-wrappers';
import {
  accountSigningPublicKey,
  openAndVerifyGrant,
  GrantVerificationError,
} from '@/shared/lib/crypto/device-authorization-crypto';
import {
  generateDeviceIdentity,
  sealAccountKey,
} from '@/shared/lib/crypto/device-identity';

beforeAll(async () => {
  await sodium.ready;
});

const fixedKey = () => new Uint8Array(32).map((_, i) => i + 1);

describe('device-authorization-crypto', () => {
  it('derives the same account signing public key as the original implementation', () => {
    expect(accountSigningPublicKey(fixedKey())).toBe(
      'ejr2qananKdthnNEEHXK-bcguojX9hlZppkpmbGiYt8'
    );
  });

  it('opens and verifies a grant sealed to this device', async () => {
    const identity = generateDeviceIdentity();
    const key = fixedKey();
    const sealed = sealAccountKey(key, identity.publicKey);
    const opened = await openAndVerifyGrant(
      sealed,
      identity,
      accountSigningPublicKey(key)
    );
    expect(Array.from(opened)).toEqual(Array.from(key));
  });

  it('throws GrantVerificationError when the signing key differs', async () => {
    const identity = generateDeviceIdentity();
    const sealed = sealAccountKey(fixedKey(), identity.publicKey);
    const other = accountSigningPublicKey(new Uint8Array(32).fill(9));
    await expect(
      openAndVerifyGrant(sealed, identity, other)
    ).rejects.toBeInstanceOf(GrantVerificationError);
  });
});
