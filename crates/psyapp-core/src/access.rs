//! Pure scalar Zero-Knowledge Tier 1 / Tier 2 RBAC policy (Anneal Profile v1 target).

/// Application role in Solo or Server mode.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// Licensed psychologist holding Tier 2 decryption key.
    Clinician = 1,
    /// Administrative / reception role restricted to Tier 1 metadata.
    Reception = 2,
}

/// Zero-Knowledge encryption tier.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataTier {
    /// Tier 1 (SQLCipher): scheduling & billing metadata.
    Tier1Metadata = 1,
    /// Tier 2 (Argon2id + ChaCha20-Poly1305): clinical progress notes & reports.
    Tier2Clinical = 2,
}

/// Typed access policy check (passed by value for Anneal Profile v1).
pub const fn can_access(role: Role, tier: DataTier) -> bool {
    can_access_raw(role as u8, tier as u8)
}

/// Default-deny scalar RBAC kernel (Anneal Profile v1 target).
///
/// Invariants:
/// - `Reception` (`2`) MUST NEVER access `Tier2Clinical` (`2`).
/// - Any unknown role or tier code is denied (`false`).
pub const fn can_access_raw(role_code: u8, tier_code: u8) -> bool {
    (role_code == 1 && (tier_code == 1 || tier_code == 2)) || (role_code == 2 && tier_code == 1)
}
