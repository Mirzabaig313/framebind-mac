// @vitest-environment node
// Cross-check for the shared Rust-core test vectors (see rust-core-vectors.ts). Runs the
// website's own crypto code on fixtures written straight from libsodium-wrappers, so a
// fixture the website cannot read (or reads differently) fails here before the Rust core
// is ever checked against it. The vault and prompt fixtures, and the approval-path checks
// (sealedHash, canonical base64), are in the vault, prompts and account feature tests,
// because `shared/` may not import feature code. Helper fields (…Hex) are checked against
// the wire strings too, through website code where it exposes the value and with raw
// libsodium / @noble/hashes (the primitives the website calls) where it does not.
import sodium from 'libsodium-wrappers';
import { afterAll, beforeAll, describe, expect, it } from 'vite-plus/test';
import {
  type EncryptionResult,
  encryptionService,
  initializeEncryption,
} from '@/shared/lib/crypto/encryption';
import { deriveSubkey } from '@/shared/lib/crypto/authHash';
import {
  openSealedAccountKey,
  publicKeyFingerprint,
} from '@/shared/lib/crypto/device-identity';
import {
  accountSigningPublicKey,
  deriveAccountSigningKeyPair,
  openAndVerifyGrant,
} from '@/shared/lib/crypto/device-authorization-crypto';
import { blake2b } from '@noble/hashes/blake2';
import { loadRustCoreFixture as loadFixture } from './rust-core-vectors';

const hex = (h: string): Uint8Array => sodium.from_hex(h);

/** Install `accountKey` as the account ("device") key, as account-key-bootstrap does. */
function useAccountKey(accountKeyHex: string): void {
  encryptionService.setDeviceKey(hex(accountKeyHex));
}

beforeAll(async () => {
  await sodium.ready;
  await initializeEncryption();
});

afterAll(() => {
  encryptionService.clearKeys();
});

// Written as a char code: the formatter turns a backslash-u FEFF escape into a literal.
const BOM = String.fromCharCode(0xfeff);

/** The bytes a wire base64 string carries. */
const wireHex = (b64: string): string => sodium.to_hex(sodium.from_base64(b64));

describe('xchacha_field.json (EncryptionResult)', () => {
  interface Case {
    name: string;
    keyHex: string;
    nonceHex: string;
    plaintext?: string;
    plaintextUtf8Hex?: string;
    decrypted?: string;
    negative?: string;
    expectedError?: string;
    wire: EncryptionResult;
  }
  const { cases } = loadFixture<Case>('xchacha_field.json');
  const positive = cases.filter(c => c.expectedError === undefined);
  const negative = cases.filter(c => c.expectedError !== undefined);

  it('has the required cases', () => {
    expect(positive.some(c => c.plaintext === '')).toBe(true);
    expect(positive.some(c => c.plaintext?.startsWith(BOM))).toBe(true);
    expect(
      positive.some(
        c => c.decrypted === `${BOM}x` && c.plaintext === `${BOM}${BOM}x`
      )
    ).toBe(true);
    expect(new Set(negative.map(c => c.negative))).toEqual(
      new Set([
        'invalid_utf8',
        'tampered_ciphertext',
        'tampered_tag',
        'wrong_key',
      ])
    );
  });

  it.each(positive.map(c => [c.name, c] as const))(
    '%s decrypts with encryptionService.decryptData',
    async (_name, c) => {
      expect(c.wire.version).toBe('v2');
      expect(wireHex(c.wire.nonce)).toBe(c.nonceHex);
      expect(sodium.to_hex(sodium.from_string(c.plaintext ?? ''))).toBe(
        c.plaintextUtf8Hex
      );
      // ct ‖ tag16
      expect(sodium.from_base64(c.wire.ciphertext).length).toBe(
        (c.plaintextUtf8Hex ?? '').length / 2 + 16
      );
      await expect(
        encryptionService.decryptData(c.wire, hex(c.keyHex))
      ).resolves.toBe(c.decrypted);
    }
  );

  it.each(negative.map(c => [c.name, c] as const))(
    '%s is rejected by encryptionService.decryptData',
    async (_name, c) => {
      expect(c.expectedError).toBe('decrypt');
      expect(wireHex(c.wire.nonce)).toBe(c.nonceHex);
      await expect(
        encryptionService.decryptData(c.wire, hex(c.keyHex))
      ).rejects.toThrow('Decryption failed');
    }
  );
});

describe('dek_wrap.json (wrappedDek)', () => {
  interface Case {
    name: string;
    accountKeyHex: string;
    dekHex?: string;
    nonceHex: string;
    boxedHex: string;
    wrapped: string;
    negative?: string;
    expectedError?: string;
  }
  const { cases } = loadFixture<Case>('dek_wrap.json');

  it('has positive and negative cases', () => {
    expect(
      cases.filter(c => c.expectedError === undefined).length
    ).toBeGreaterThanOrEqual(2);
    expect(new Set(cases.map(c => c.negative).filter(Boolean))).toEqual(
      new Set(['tampered_tag', 'tampered_ciphertext', 'wrong_key'])
    );
  });

  it.each(cases.map(c => [c.name, c] as const))(
    '%s with encryptionService.unwrapDataEncryptionKey',
    (_name, c) => {
      expect(c.wrapped).toMatch(/^[A-Za-z0-9_-]{64}:[A-Za-z0-9_-]{32}$/);
      const [boxedB64 = '', nonceB64 = ''] = c.wrapped.split(':');
      expect(wireHex(boxedB64)).toBe(c.boxedHex);
      expect(wireHex(nonceB64)).toBe(c.nonceHex);
      useAccountKey(c.accountKeyHex);
      if (c.expectedError === undefined) {
        expect(
          sodium.to_hex(encryptionService.unwrapDataEncryptionKey(c.wrapped))
        ).toBe(c.dekHex);
      } else {
        expect(c.expectedError).toBe('unwrap');
        expect(() =>
          encryptionService.unwrapDataEncryptionKey(c.wrapped)
        ).toThrow();
      }
    }
  );
});

describe('base64_negative.json (decoder "sodium_default")', () => {
  interface Case {
    name: string;
    decoder: string;
    input: string;
    valid: boolean;
    bytesHex?: string;
  }
  // The "canonical" decoder cases are checked in the account feature test.
  const cases = loadFixture<Case>('base64_negative.json').cases.filter(
    c => c.decoder === 'sodium_default'
  );

  it('covers both accepted and rejected inputs', () => {
    expect(cases.some(c => c.valid)).toBe(true);
    expect(cases.some(c => !c.valid)).toBe(true);
    expect(cases.find(c => c.input === '')?.valid).toBe(true);
  });

  // Every website decode of an item wire field goes through this call (encryption.ts uses
  // the default variant; device-identity.ts passes URLSAFE_NO_PADDING, the same variant).
  it.each(cases.map(c => [c.name, c] as const))('%s', (_name, c) => {
    if (c.valid) {
      expect(sodium.to_hex(sodium.from_base64(c.input))).toBe(c.bytesHex);
      expect(
        sodium.to_hex(
          sodium.from_base64(c.input, sodium.base64_variants.URLSAFE_NO_PADDING)
        )
      ).toBe(c.bytesHex);
    } else {
      expect(() => sodium.from_base64(c.input)).toThrow();
    }
  });
});

describe('kdf_subkey.json (crypto_kdf_derive_from_key)', () => {
  interface Case {
    keyHex: string;
    subkeyId: number;
    context: string;
    outLen: number;
    saltHex: string;
    personalHex: string;
    outputHex: string;
  }
  const { cases } = loadFixture<Case>('kdf_subkey.json');

  it('includes the required subkey ids', () => {
    const ids = cases
      .filter(c => c.context === 'mmauth01')
      .map(c => c.subkeyId);
    for (const id of [0, 1, 2, 255, 256, 2 ** 32 + 5]) {
      expect(ids).toContain(id);
    }
  });

  it.each(cases.map(c => [`${c.context} id ${c.subkeyId}`, c] as const))(
    '%s matches deriveSubkey',
    (_name, c) => {
      expect(c.outLen).toBe(32);
      expect(
        sodium.to_hex(deriveSubkey(hex(c.keyHex), c.subkeyId, c.context))
      ).toBe(c.outputHex);
    }
  );

  // deriveSubkey does not expose its parameter block, so saltHex and personalHex are
  // checked by layout and with the raw @noble/hashes call authHash.ts makes.
  it.each(cases.map(c => [`${c.context} id ${c.subkeyId}`, c] as const))(
    '%s salt and personal give the output',
    (_name, c) => {
      const salt = hex(c.saltHex);
      const personal = hex(c.personalHex);
      const view = new DataView(salt.buffer, salt.byteOffset, 16);
      expect(view.getUint32(0, true) + view.getUint32(4, true) * 2 ** 32).toBe(
        c.subkeyId
      );
      expect(Array.from(salt.slice(8))).toEqual(new Array(8).fill(0));
      expect(sodium.to_string(personal.slice(0, 8))).toBe(c.context);
      expect(Array.from(personal.slice(8))).toEqual(new Array(8).fill(0));
      expect(
        sodium.to_hex(
          blake2b(new Uint8Array(0), {
            key: hex(c.keyHex),
            dkLen: 32,
            salt,
            personalization: personal,
          })
        )
      ).toBe(c.outputHex);
    }
  );
});

describe('signing_key.json (account signing key)', () => {
  interface Case {
    name: string;
    accountKeyHex: string;
    seedHex: string;
    publicKeyHex: string;
    signingPublicKey: string;
  }
  const { cases } = loadFixture<Case>('signing_key.json');

  it('pins the known answer for account key bytes 1..32', () => {
    const bytes1to32 = sodium.to_hex(new Uint8Array(32).map((_, i) => i + 1));
    expect(
      cases.find(c => c.accountKeyHex === bytes1to32)?.signingPublicKey
    ).toBe('ejr2qananKdthnNEEHXK-bcguojX9hlZppkpmbGiYt8');
  });

  it.each(cases.map(c => [c.name, c] as const))(
    '%s matches accountSigningPublicKey and deriveAccountSigningKeyPair',
    (_name, c) => {
      expect(accountSigningPublicKey(hex(c.accountKeyHex))).toBe(
        c.signingPublicKey
      );
      expect(wireHex(c.signingPublicKey)).toBe(c.publicKeyHex);
      // libsodium's 64-byte Ed25519 secret key is seed ‖ pk.
      const pair = deriveAccountSigningKeyPair(hex(c.accountKeyHex));
      expect(sodium.to_hex(pair.privateKey.slice(0, 32))).toBe(c.seedHex);
      expect(sodium.to_hex(pair.privateKey.slice(32))).toBe(c.publicKeyHex);
      expect(sodium.to_hex(pair.publicKey)).toBe(c.publicKeyHex);
    }
  );
});

describe('fingerprint.json (device verification code)', () => {
  interface Case {
    name: string;
    publicKeyHex: string;
    digest16Hex: string;
    code: string;
  }
  const { cases } = loadFixture<Case>('fingerprint.json');

  it.each(cases.map(c => [c.name, c] as const))(
    '%s matches publicKeyFingerprint',
    (_name, c) => {
      expect(c.code).toMatch(/^[0-9A-F]{4}( [0-9A-F]{4}){3}$/);
      expect(publicKeyFingerprint(hex(c.publicKeyHex))).toBe(c.code);
      // publicKeyFingerprint does not expose its digest: check digest16Hex with the raw
      // libsodium call it makes, and that the code is its first 8 bytes.
      expect(
        sodium.to_hex(sodium.crypto_generichash(16, hex(c.publicKeyHex), null))
      ).toBe(c.digest16Hex);
      expect(c.code.split(' ').join('')).toBe(
        c.digest16Hex.slice(0, 16).toUpperCase()
      );
    }
  );
});

describe('sealed_account_key.json (device grant, open path)', () => {
  interface Case {
    name: string;
    recipientSeedHex: string;
    pkHex: string;
    skHex: string;
    accountKeyHex: string;
    sealed: string;
    canonical: boolean;
    sealedHashB64?: string;
    openPathOnly?: boolean;
    signingPublicKey: string;
  }
  const { cases } = loadFixture<Case>('sealed_account_key.json');

  it('gives sealedHashB64 only for canonical cases', () => {
    for (const c of cases) {
      expect(c.sealedHashB64 !== undefined).toBe(c.canonical);
      expect(c.openPathOnly === true).toBe(!c.canonical);
    }
    expect(cases.some(c => !c.canonical)).toBe(true);
  });

  // sealedHashB64 is checked through canonicalApprovalMessage in
  // features/account/services/__tests__/rust-core.device-vectors.test.ts.
  it.each(cases.map(c => [c.name, c] as const))(
    '%s opens with openSealedAccountKey and openAndVerifyGrant',
    async (_name, c) => {
      // The website has no seed-based identity: check the recorded pair with the raw
      // libsodium calls (crypto_box_seed_keypair, and pk = X25519(sk, base)).
      const pair = sodium.crypto_box_seed_keypair(hex(c.recipientSeedHex));
      expect(sodium.to_hex(pair.publicKey)).toBe(c.pkHex);
      expect(sodium.to_hex(pair.privateKey)).toBe(c.skHex);
      expect(sodium.to_hex(sodium.crypto_scalarmult_base(hex(c.skHex)))).toBe(
        c.pkHex
      );
      const identity = { publicKey: hex(c.pkHex), privateKey: hex(c.skHex) };
      expect(sodium.to_hex(openSealedAccountKey(c.sealed, identity))).toBe(
        c.accountKeyHex
      );
      const verified = await openAndVerifyGrant(
        c.sealed,
        identity,
        c.signingPublicKey
      );
      expect(sodium.to_hex(verified)).toBe(c.accountKeyHex);
    }
  );
});

describe('note_envelope.json (v2 note envelope)', () => {
  type NoteExpected =
    | { kind: 'opened'; title: string; content: string; ocrText?: string }
    | { kind: 'undecryptable' };
  interface Case {
    name: string;
    accountKeyHex: string;
    dekHex: string;
    wrapNonceHex: string;
    titleNonceHex: string;
    contentNonceHex: string;
    ocrTextNonceHex?: string;
    encryptedContent: string;
    expected: NoteExpected;
  }
  interface NoteEnvelope {
    version: number;
    wrappedDek: string;
    title: EncryptionResult;
    content: EncryptionResult;
    ocrText?: EncryptionResult;
  }
  const { cases } = loadFixture<Case>('note_envelope.json');

  it('includes an envelope with a field the clients do not know', () => {
    const known = new Set([
      'version',
      'wrappedDek',
      'title',
      'content',
      'ocrText',
      'folderId',
      'tags',
      'createdAt',
      'updatedAt',
    ]);
    expect(
      cases.some(c =>
        Object.keys(JSON.parse(c.encryptedContent)).some(k => !known.has(k))
      )
    ).toBe(true);
  });

  // `decryptServerNote` is private to features/notes/hooks/useNotes.ts, so this reproduces
  // its steps with the same exported services (parse, unwrap with the installed account
  // key, decrypt title, content and optional ocrText; any throw means a decrypt-failed
  // placeholder). Keep it in step with useNotes.ts.
  async function openLikeDecryptServerNote(
    encryptedContent: string
  ): Promise<NoteExpected> {
    try {
      const envelope: NoteEnvelope = JSON.parse(encryptedContent);
      const dek = encryptionService.unwrapDataEncryptionKey(
        envelope.wrappedDek
      );
      const title = await encryptionService.decryptData(envelope.title, dek);
      const content = await encryptionService.decryptData(
        envelope.content,
        dek
      );
      const ocrText = envelope.ocrText
        ? await encryptionService.decryptData(envelope.ocrText, dek)
        : undefined;
      return ocrText === undefined
        ? { kind: 'opened', title, content }
        : { kind: 'opened', title, content, ocrText };
    } catch {
      return { kind: 'undecryptable' };
    }
  }

  it.each(cases.map(c => [c.name, c] as const))('%s', async (_name, c) => {
    const envelope = JSON.parse(c.encryptedContent) as NoteEnvelope;
    expect(envelope.version).toBe(2);
    expect(envelope.title.version).toBe('v2');
    expect(wireHex(envelope.wrappedDek.split(':')[1] ?? '')).toBe(
      c.wrapNonceHex
    );
    expect(wireHex(envelope.title.nonce)).toBe(c.titleNonceHex);
    expect(wireHex(envelope.content.nonce)).toBe(c.contentNonceHex);
    expect(envelope.ocrText && wireHex(envelope.ocrText.nonce)).toBe(
      c.ocrTextNonceHex
    );
    useAccountKey(c.accountKeyHex);
    if (c.expected.kind === 'opened') {
      expect(
        sodium.to_hex(
          encryptionService.unwrapDataEncryptionKey(envelope.wrappedDek)
        )
      ).toBe(c.dekHex);
    }
    expect(await openLikeDecryptServerNote(c.encryptedContent)).toEqual(
      c.expected
    );
  });
});
