//! Compiled-in UI internationalization (`pt-BR` / `en-US`) and regional formatting.
//!
//! No loose external translation files at runtime (matches `references/architecture.md`).

use psyapp_core::{AppointmentStatus, RecurrenceKind, RegionProfile, Role};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Language {
    PtBr,
    EnUs,
}

impl Language {
    pub const fn label(self) -> &'static str {
        match self {
            Self::PtBr => "Português (BR)",
            Self::EnUs => "English (US)",
        }
    }

    pub const fn next(self) -> Self {
        match self {
            Self::PtBr => Self::EnUs,
            Self::EnUs => Self::PtBr,
        }
    }

    pub const fn nav_schedule(self) -> &'static str {
        match self {
            Self::PtBr => "Agenda",
            Self::EnUs => "Schedule",
        }
    }

    pub const fn nav_clients(self) -> &'static str {
        match self {
            Self::PtBr => "Clientes",
            Self::EnUs => "Clients",
        }
    }

    pub const fn nav_records(self) -> &'static str {
        match self {
            Self::PtBr => "Prontuário",
            Self::EnUs => "Records",
        }
    }

    pub const fn nav_reports(self) -> &'static str {
        match self {
            Self::PtBr => "Laudos",
            Self::EnUs => "Reports",
        }
    }

    pub const fn nav_billing(self) -> &'static str {
        match self {
            Self::PtBr => "Financeiro",
            Self::EnUs => "Billing",
        }
    }

    pub const fn nav_settings(self) -> &'static str {
        match self {
            Self::PtBr => "Configurações",
            Self::EnUs => "Settings",
        }
    }

    pub const fn role_label(self, role: Role) -> &'static str {
        match (self, role) {
            (Self::PtBr, Role::Clinician) => "Psicóloga (Tier 1 + 2)",
            (Self::PtBr, Role::Reception) => "Recepção (somente Tier 1)",
            (Self::EnUs, Role::Clinician) => "Clinician (Tier 1 + 2)",
            (Self::EnUs, Role::Reception) => "Reception (Tier 1 only)",
        }
    }

    pub const fn status_label(self, status: AppointmentStatus) -> &'static str {
        match (self, status) {
            (Self::PtBr, AppointmentStatus::Scheduled) => "Agendado",
            (Self::PtBr, AppointmentStatus::Completed) => "Concluído",
            (Self::PtBr, AppointmentStatus::Cancelled) => "Cancelado",
            (Self::PtBr, AppointmentStatus::NoShow) => "Falta",
            (Self::EnUs, _) => status.label(),
        }
    }

    pub const fn recurrence_label(self, rec: RecurrenceKind) -> &'static str {
        match (self, rec) {
            (Self::PtBr, RecurrenceKind::None) => "Única",
            (Self::PtBr, RecurrenceKind::Weekly) => "Semanal",
            (Self::PtBr, RecurrenceKind::Biweekly) => "Quinzenal",
            (Self::EnUs, _) => rec.label(),
        }
    }

    pub fn format_money(self, profile: RegionProfile, cents: i64) -> String {
        let sign = if cents < 0 { "-" } else { "" };
        let abs = cents.unsigned_abs();
        let sym = profile.currency_symbol();
        match self {
            Self::PtBr => format!("{sign}{sym} {},{:02}", abs / 100, abs % 100),
            Self::EnUs => format!("{sign}{sym}{}.{:02}", abs / 100, abs % 100),
        }
    }
}

pub const ALL_REGIONS: [RegionProfile; 7] = [
    RegionProfile::BrCfpLgpd,
    RegionProfile::UsHipaa,
    RegionProfile::EuGdpr,
    RegionProfile::InDpdp,
    RegionProfile::GbUkGdpr,
    RegionProfile::CaPipeda,
    RegionProfile::JpAppi,
];

pub fn next_region(current: RegionProfile) -> RegionProfile {
    let idx = ALL_REGIONS
        .iter()
        .position(|&r| r == current)
        .unwrap_or(0);
    ALL_REGIONS[(idx + 1) % ALL_REGIONS.len()]
}
