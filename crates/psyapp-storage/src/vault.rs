//! Master passphrase key derivation and OS key-vault boundary (`KeyVault`).
//!
//! Security model:
//! - Derives two domain-separated 256-bit keys from a clinician passphrase + salt
//!   using `Argon2id`:
//!   1. `db_key` (Tier 1 `SQLCipher` database encryption key)
//!   2. `ClinicianKey` (Tier 2 `ChaCha20-Poly1305` clinical note/report key)
//! - `KeyVault` abstracts OS keyring storage (macOS Keychain, Windows Credential
//!   Manager, Linux Secret Service) so biometric unlock can release the stored
//!   key for daily convenience without replacing the master passphrase.

use std::collections::BTreeMap;

use zeroize::Zeroizing;

use crate::crypto::{ClinicianKey, CryptoError, KEY_LEN};
use crate::StoreError;

/// Derives domain-separated Tier 1 (`db_key`) and Tier 2 (`ClinicianKey`) keys
/// from a clinician passphrase and salt using `Argon2id`.
pub fn derive_workspace_keys(
    passphrase: &[u8],
    salt: &[u8],
) -> Result<(Zeroizing<[u8; KEY_LEN]>, ClinicianKey), CryptoError> {
    if passphrase.is_empty() || salt.len() < 8 {
        return Err(CryptoError::KeyDerivationFailed);
    }

    let mut db_salt = Vec::with_capacity(salt.len() + 3);
    db_salt.extend_from_slice(salt);
    db_salt.extend_from_slice(b":db");

    let mut cmk_salt = Vec::with_capacity(salt.len() + 4);
    cmk_salt.extend_from_slice(salt);
    cmk_salt.extend_from_slice(b":cmk");

    let mut db_key = Zeroizing::new([0u8; KEY_LEN]);
    argon2::Argon2::default()
        .hash_password_into(passphrase, &db_salt, db_key.as_mut())
        .map_err(|_| CryptoError::KeyDerivationFailed)?;

    let cmk = ClinicianKey::derive(passphrase, &cmk_salt)?;
    Ok((db_key, cmk))
}

/// Abstract key vault for storing/retrieving the Tier 1 database key.
pub trait KeyVault {
    fn store_db_key(&mut self, account: &str, key: &[u8; KEY_LEN]) -> Result<(), StoreError>;
    fn load_db_key(&self, account: &str) -> Result<Option<Zeroizing<[u8; KEY_LEN]>>, StoreError>;
    fn delete_db_key(&mut self, account: &str) -> Result<(), StoreError>;
}

/// In-memory `KeyVault` implementation for unit tests and headless environments.
#[derive(Default)]
pub struct MemoryVault {
    entries: BTreeMap<String, Zeroizing<[u8; KEY_LEN]>>,
}

impl MemoryVault {
    pub fn new() -> Self {
        Self::default()
    }
}

impl KeyVault for MemoryVault {
    fn store_db_key(&mut self, account: &str, key: &[u8; KEY_LEN]) -> Result<(), StoreError> {
        self.entries
            .insert(account.to_string(), Zeroizing::new(*key));
        Ok(())
    }

    fn load_db_key(&self, account: &str) -> Result<Option<Zeroizing<[u8; KEY_LEN]>>, StoreError> {
        Ok(self.entries.get(account).cloned())
    }

    fn delete_db_key(&mut self, account: &str) -> Result<(), StoreError> {
        self.entries.remove(account);
        Ok(())
    }
}
