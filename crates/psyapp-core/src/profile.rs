//! Compiled-in regulatory profiles (Anneal Profile v1 compatible).
//!
//! Regional/professional rules are compiled directly into the binary as typed
//! constants — never loaded from loose external config files at runtime.

/// Wave 1 priority regulatory regions (Brazil + top FOSS contributor regions).
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegionProfile {
    /// Brazil — CFP / LGPD (`pt-BR`, `BRL`).
    BrCfpLgpd = 1,
    /// United States — HIPAA (`en-US`, `USD`).
    UsHipaa = 2,
    /// European Union — GDPR (`EUR`).
    EuGdpr = 3,
    /// India — DPDP (`en-IN`, `INR`).
    InDpdp = 4,
    /// United Kingdom — UK-GDPR (`en-GB`, `GBP`).
    GbUkGdpr = 5,
    /// Canada — PIPEDA (`en-CA` / `fr-CA`, `CAD`).
    CaPipeda = 6,
    /// Japan — APPI (`ja-JP`, `JPY`).
    JpAppi = 7,
}

impl RegionProfile {
    /// Short ISO-like profile identifier.
    pub const fn code(self) -> &'static str {
        match self {
            Self::BrCfpLgpd => "BR-CFP/LGPD",
            Self::UsHipaa => "US-HIPAA",
            Self::EuGdpr => "EU-GDPR",
            Self::InDpdp => "IN-DPDP",
            Self::GbUkGdpr => "UK-GDPR",
            Self::CaPipeda => "CA-PIPEDA",
            Self::JpAppi => "JP-APPI",
        }
    }

    /// Default currency code (ISO 4217).
    pub const fn currency_code(self) -> &'static str {
        match self {
            Self::BrCfpLgpd => "BRL",
            Self::UsHipaa => "USD",
            Self::EuGdpr => "EUR",
            Self::InDpdp => "INR",
            Self::GbUkGdpr => "GBP",
            Self::CaPipeda => "CAD",
            Self::JpAppi => "JPY",
        }
    }

    /// Default currency symbol for display layers.
    pub const fn currency_symbol(self) -> &'static str {
        match self {
            Self::BrCfpLgpd => "R$",
            Self::UsHipaa => "$",
            Self::EuGdpr => "€",
            Self::InDpdp => "₹",
            Self::GbUkGdpr => "£",
            Self::CaPipeda => "C$",
            Self::JpAppi => "¥",
        }
    }

    /// Minimum record retention period in full years.
    pub const fn min_retention_years(self) -> u8 {
        min_retention_years_raw(self as u8)
    }

    /// Checks whether a record with the given age (in full years) may be deleted.
    pub const fn may_delete_record(self, age_years: u8) -> bool {
        may_delete_record_raw(self as u8, age_years)
    }
}

/// Pure scalar retention lookup by region code (Anneal Profile v1 compatible).
///
/// Defaults conservatively to `7` years for unknown region codes.
pub const fn min_retention_years_raw(region_code: u8) -> u8 {
    match region_code {
        1 => 5, // BR-CFP/LGPD (minimum 5 years)
        2 => 6, // US-HIPAA (6 years for HIPAA documentation)
        3 => 10, // EU-GDPR / member-state clinical default
        4 => 5, // IN-DPDP conservative clinical default
        5 => 8, // UK-GDPR / NHS adult mental health baseline
        6 => 10, // CA-PIPEDA / provincial college baseline
        7 => 5, // JP-APPI / clinical default
        _ => 7,
    }
}

/// Pure scalar deletion-guard check (Anneal Profile v1 compatible).
///
/// Returns `true` only when `age_years >= min_retention_years_raw(region_code)`.
pub const fn may_delete_record_raw(region_code: u8, age_years: u8) -> bool {
    age_years >= min_retention_years_raw(region_code)
}
