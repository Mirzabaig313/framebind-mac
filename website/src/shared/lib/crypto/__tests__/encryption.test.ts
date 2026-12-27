// website/src/shared/lib/crypto/__tests__/encryption.test.ts
import { describe, it, expect, beforeAll } from 'vite-plus/test';
import {
  encryptionService,
  initializeEncryption,
} from '@/shared/lib/crypto/encryption';

describe('encryptionService', () => {
  beforeAll(async () => {
    await initializeEncryption();
    encryptionService.generateDeviceKey();
  });

  describe('Key Generation', () => {
    it('should generate device key', () => {
      const deviceKey = encryptionService.generateDeviceKey();
      expect(deviceKey).toBeInstanceOf(Uint8Array);
      expect(deviceKey.length).toBe(32);
    });

    it('should generate data encryption key', () => {
      const dek = encryptionService.generateDataEncryptionKey();
      expect(dek).toBeInstanceOf(Uint8Array);
      expect(dek.length).toBe(32);
    });
  });

  describe('Data Encryption/Decryption', () => {
    it('should encrypt and decrypt data', async () => {
      const plaintext = 'Test data';
      const dek = encryptionService.generateDataEncryptionKey();

      const encrypted = await encryptionService.encryptData(plaintext, dek);
      expect(encrypted.version).toBe('v2');
      expect(encrypted.ciphertext).toBeTruthy();

      const decrypted = await encryptionService.decryptData(encrypted, dek);
      expect(decrypted).toBe(plaintext);
    });

    it('should fail decryption with wrong key', async () => {
      const plaintext = 'Secret';
      const dek1 = encryptionService.generateDataEncryptionKey();
      const dek2 = encryptionService.generateDataEncryptionKey();

      const encrypted = await encryptionService.encryptData(plaintext, dek1);
      await expect(
        encryptionService.decryptData(encrypted, dek2)
      ).rejects.toThrow();
    });
  });

  describe('Key Wrapping', () => {
    it('should wrap and unwrap DEK', () => {
      const dek = encryptionService.generateDataEncryptionKey();
      const wrapped = encryptionService.wrapDataEncryptionKey(dek);
      const unwrapped = encryptionService.unwrapDataEncryptionKey(wrapped);
      expect(unwrapped).toEqual(dek);
    });
  });

  describe('Hashing', () => {
    it('should hash data consistently', () => {
      const hash1 = encryptionService.hashData('test');
      const hash2 = encryptionService.hashData('test');
      expect(hash1).toBe(hash2);
    });
  });
});
