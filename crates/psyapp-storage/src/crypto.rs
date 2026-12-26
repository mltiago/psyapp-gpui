//! Tier 2 Zero-Knowledge envelope encryption (`Argon2id` + `ChaCha20-Poly1305`).
//!
//! Clinical progress notes (`Records`) and reports (`Reports`) are encrypted
//! client-side before touching storage or sync envelopes.

use argon2::Argon2;
use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Nonce};
use zeroize::Zeroizing;

/// Size in bytes of the symmetric Clinician Master Key (CMK).
pub const KEY_LEN: usize = 32;
/// Size in bytes of a ChaCha20-Poly1305 nonce.
pub const NONCE_LEN: usize = 12;

/// Errors returned by Tier 2 cryptographic operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CryptoError {
    KeyDerivationFailed,
    EncryptFailed,
    DecryptFailed,
}

/// Encrypted envelope ready for Tier 1 storage or blind server sync.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncryptedEnvelope {
    pub nonce: [u8; NONCE_LEN],
    pub ciphertext: Vec<u8>,
}

/// Zeroizing wrapper around a 256-bit Clinician Master Key.
pub struct ClinicianKey(Zeroizing<[u8; KEY_LEN]>);

impl ClinicianKey {
    /// Constructs a key from raw bytes (zeroized on drop).
    pub fn from_bytes(bytes: [u8; KEY_LEN]) -> Self {
        Self(Zeroizing::new(bytes))
    }

    /// Derives a 256-bit key from a clinician passphrase and salt using `Argon2id`.
    pub fn derive(passphrase: &[u8], salt: &[u8]) -> Result<Self, CryptoError> {
        let mut out = Zeroizing::new([0u8; KEY_LEN]);
        Argon2::default()
            .hash_password_into(passphrase, salt, out.as_mut())
            .map_err(|_| CryptoError::KeyDerivationFailed)?;
        Ok(Self(out))
    }

    /// Encrypts plaintext clinical payload into an AEAD envelope.
    pub fn encrypt(&self, nonce: [u8; NONCE_LEN], plaintext: &[u8]) -> Result<EncryptedEnvelope, CryptoError> {
        let cipher = ChaCha20Poly1305::new(self.0.as_slice().into());
        let ciphertext = cipher
            .encrypt(Nonce::from_slice(&nonce), plaintext)
            .map_err(|_| CryptoError::EncryptFailed)?;
        Ok(EncryptedEnvelope { nonce, ciphertext })
    }

    /// Decrypts and authenticates an AEAD envelope back into a zeroizing buffer.
    pub fn decrypt(&self, envelope: &EncryptedEnvelope) -> Result<Zeroizing<Vec<u8>>, CryptoError> {
        let cipher = ChaCha20Poly1305::new(self.0.as_slice().into());
        let plaintext = cipher
            .decrypt(Nonce::from_slice(&envelope.nonce), envelope.ciphertext.as_ref())
            .map_err(|_| CryptoError::DecryptFailed)?;
        Ok(Zeroizing::new(plaintext))
    }
}
