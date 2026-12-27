// website/src/shared/lib/crypto/__tests__/device-identity.test.ts
//
// This is the mechanism by which a second device gains the ability to read everything in the
// account, so the properties that matter are: only the intended device can open an
// authorisation, and a wrong or tampered one is REJECTED rather than yielding garbage that
// gets installed as the account key.
import { describe, it, expect, beforeAll } from 'vite-plus/test';
import sodium from 'libsodium-wrappers';
import {
  generateDeviceIdentity,
  encodePublicKey,
  decodePublicKey,
  sealAccountKey,
  openSealedAccountKey,
  publicKeyFingerprint,
  DeviceIdentityError,
} from '@/shared/lib/crypto/device-identity';

beforeAll(async () => {
  await sodium.ready;
});

const anAccountKey = () => sodium.randombytes_buf(32);

describe('device identity', () => {
  it('generates a distinct X25519 keypair per device', () => {
    const a = generateDeviceIdentity();
    const b = generateDeviceIdentity();

    expect(a.publicKey.length).toBe(32);
    expect(a.privateKey.length).toBe(32);
    expect(Array.from(a.publicKey)).not.toEqual(Array.from(b.publicKey));
    expect(Array.from(a.privateKey)).not.toEqual(Array.from(b.privateKey));
  });

  it('round-trips a public key through transport encoding', () => {
    const { publicKey } = generateDeviceIdentity();
    expect(Array.from(decodePublicKey(encodePublicKey(publicKey)))).toEqual(
      Array.from(publicKey)
    );
  });

  it('rejects a malformed or wrong-sized public key', () => {
    expect(() => encodePublicKey(new Uint8Array(16))).toThrow(
      DeviceIdentityError
    );
    expect(() => decodePublicKey('not base64 !!!')).toThrow(
      DeviceIdentityError
    );
    expect(() => decodePublicKey(sodium.to_base64(new Uint8Array(16)))).toThrow(
      /32 bytes/
    );
  });
});

describe('authorising a device', () => {
  it('lets the intended device recover the account key', () => {
    const newDevice = generateDeviceIdentity();
    const accountKey = anAccountKey();

    // On the already-authorised device: seal to the newcomer's published public key.
    const sealed = sealAccountKey(accountKey, newDevice.publicKey);

    // On the new device: open with its own keypair.
    expect(Array.from(openSealedAccountKey(sealed, newDevice))).toEqual(
      Array.from(accountKey)
    );
  });

  it('does not let any other device open the authorisation', () => {
    const intended = generateDeviceIdentity();
    const attacker = generateDeviceIdentity();
    const sealed = sealAccountKey(anAccountKey(), intended.publicKey);

    expect(() => openSealedAccountKey(sealed, attacker)).toThrow(
      DeviceIdentityError
    );
  });

  it('rejects a tampered authorisation instead of returning wrong bytes', () => {
    const device = generateDeviceIdentity();
    const sealed = sealAccountKey(anAccountKey(), device.publicKey);

    const bytes = sodium.from_base64(sealed);
    // Flip a bit in the ciphertext body, past the 48-byte sealed-box header.
    bytes[bytes.length - 1] ^= 0x01;

    expect(() => openSealedAccountKey(sodium.to_base64(bytes), device)).toThrow(
      DeviceIdentityError
    );
  });

  it('produces a different blob every time, even for the same inputs', () => {
    const device = generateDeviceIdentity();
    const accountKey = anAccountKey();

    // Sealed boxes use an ephemeral keypair per call. Identical blobs would mean a
    // deterministic seal, which leaks that two authorisations carry the same key.
    const first = sealAccountKey(accountKey, device.publicKey);
    const second = sealAccountKey(accountKey, device.publicKey);

    expect(first).not.toEqual(second);
    expect(Array.from(openSealedAccountKey(first, device))).toEqual(
      Array.from(openSealedAccountKey(second, device))
    );
  });

  it('refuses to seal anything that is not a 32-byte account key', () => {
    const { publicKey } = generateDeviceIdentity();
    expect(() => sealAccountKey(new Uint8Array(16), publicKey)).toThrow(
      /32 bytes/
    );
    expect(() => sealAccountKey(anAccountKey(), new Uint8Array(16))).toThrow(
      /wrong size/
    );
  });

  it('rejects a payload that opens but is not an account key', () => {
    const device = generateDeviceIdentity();
    // Seal something of the wrong length directly, bypassing `sealAccountKey`'s guard, to
    // simulate an approving client that sealed the wrong value.
    const wrong = sodium.to_base64(
      sodium.crypto_box_seal(sodium.randombytes_buf(64), device.publicKey)
    );

    expect(() => openSealedAccountKey(wrong, device)).toThrow(
      /valid account key/
    );
  });

  it('rejects a garbage blob', () => {
    const device = generateDeviceIdentity();
    expect(() => openSealedAccountKey('!!!not base64!!!', device)).toThrow(
      DeviceIdentityError
    );
    expect(() =>
      openSealedAccountKey(sodium.to_base64(new Uint8Array(10)), device)
    ).toThrow(DeviceIdentityError);
  });
});

describe('fingerprints', () => {
  it('is stable for a key and differs between keys', () => {
    const a = generateDeviceIdentity();
    const b = generateDeviceIdentity();

    expect(publicKeyFingerprint(a.publicKey)).toBe(
      publicKeyFingerprint(a.publicKey)
    );
    expect(publicKeyFingerprint(a.publicKey)).not.toBe(
      publicKeyFingerprint(b.publicKey)
    );
  });

  it('is short enough to compare by eye', () => {
    const { publicKey } = generateDeviceIdentity();
    const fingerprint = publicKeyFingerprint(publicKey);

    // 8 bytes -> 16 hex characters, in groups of four.
    expect(fingerprint.replace(/ /g, '')).toMatch(/^[0-9A-F]{16}$/);
    expect(fingerprint.split(' ')).toHaveLength(4);
  });
});
