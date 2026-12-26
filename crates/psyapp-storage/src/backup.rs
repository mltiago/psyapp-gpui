//! Zero-Knowledge single-file backup export/restore (`.psyapp-backup`).
//!
//! Uses a magic header + version + random salt + nonce + ChaCha20-Poly1305
//! authenticated ciphertext derived via `Argon2id`, so the file can be safely
//! copied to a USB drive or consumer cloud storage without exposing data.

use crate::crypto::{ClinicianKey, CryptoError, EncryptedEnvelope, NONCE_LEN};

/// Magic bytes identifying a PsyApp encrypted backup file.
pub const BACKUP_MAGIC: &[u8; 8] = b"PSYBKUP1";
/// Length of the random Argon2id salt stored in the backup header.
pub const BACKUP_SALT_LEN: usize = 16;

/// Header size: magic (8) + salt (16) + nonce (12).
pub const BACKUP_HEADER_LEN: usize = 8 + BACKUP_SALT_LEN + NONCE_LEN;

/// Encrypts serialized workspace payload bytes into a portable `.psyapp-backup` blob.
pub fn seal_backup(
    passphrase: &[u8],
    salt: [u8; BACKUP_SALT_LEN],
    nonce: [u8; NONCE_LEN],
    payload: &[u8],
) -> Result<Vec<u8>, CryptoError> {
    let key = ClinicianKey::derive(passphrase, &salt)?;
    let envelope = key.encrypt(nonce, payload)?;

    let mut out = Vec::with_capacity(BACKUP_HEADER_LEN + envelope.ciphertext.len());
    out.extend_from_slice(BACKUP_MAGIC);
    out.extend_from_slice(&salt);
    out.extend_from_slice(&envelope.nonce);
    out.extend_from_slice(&envelope.ciphertext);
    Ok(out)
}

/// Validates header, derives the key, authenticates, and decrypts a `.psyapp-backup` blob.
pub fn open_backup(passphrase: &[u8], blob: &[u8]) -> Result<zeroize::Zeroizing<Vec<u8>>, CryptoError> {
    if blob.len() < BACKUP_HEADER_LEN || &blob[..8] != BACKUP_MAGIC {
        return Err(CryptoError::DecryptFailed);
    }

    let salt = &blob[8..8 + BACKUP_SALT_LEN];
    let mut nonce = [0u8; NONCE_LEN];
    nonce.copy_from_slice(&blob[8 + BACKUP_SALT_LEN..BACKUP_HEADER_LEN]);
    let ciphertext = blob[BACKUP_HEADER_LEN..].to_vec();

    let key = ClinicianKey::derive(passphrase, salt)?;
    key.decrypt(&EncryptedEnvelope { nonce, ciphertext })
}
