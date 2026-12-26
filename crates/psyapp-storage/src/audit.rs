//! Append-only immutable audit log for LGPD / CFP compliance.
//!
//! Records *who* (`Role`), *what* (`AuditAction`), *which record* (`target_id`),
//! and *when* (`epoch_secs`) without ever storing plaintext clinical content.

use psyapp_core::Role;

/// Auditable action performed on Tier 1 or Tier 2 records.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditAction {
    WorkspaceUnlocked = 1,
    WorkspaceLocked = 2,
    ClientUpserted = 3,
    AppointmentUpserted = 4,
    ClinicalNoteStored = 5,
    ClinicalNoteRead = 6,
    ReportCreated = 7,
    ReportRead = 8,
    PaymentUpserted = 9,
    BackupExported = 10,
    BackupRestored = 11,
}

impl AuditAction {
    pub const fn as_code(self) -> u8 {
        self as u8
    }

    pub const fn from_code(code: u8) -> Option<Self> {
        match code {
            1 => Some(Self::WorkspaceUnlocked),
            2 => Some(Self::WorkspaceLocked),
            3 => Some(Self::ClientUpserted),
            4 => Some(Self::AppointmentUpserted),
            5 => Some(Self::ClinicalNoteStored),
            6 => Some(Self::ClinicalNoteRead),
            7 => Some(Self::ReportCreated),
            8 => Some(Self::ReportRead),
            9 => Some(Self::PaymentUpserted),
            10 => Some(Self::BackupExported),
            11 => Some(Self::BackupRestored),
            _ => None,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::WorkspaceUnlocked => "workspace_unlocked",
            Self::WorkspaceLocked => "workspace_locked",
            Self::ClientUpserted => "client_upserted",
            Self::AppointmentUpserted => "appointment_upserted",
            Self::ClinicalNoteStored => "clinical_note_stored",
            Self::ClinicalNoteRead => "clinical_note_read",
            Self::ReportCreated => "report_created",
            Self::ReportRead => "report_read",
            Self::PaymentUpserted => "payment_upserted",
            Self::BackupExported => "backup_exported",
            Self::BackupRestored => "backup_restored",
        }
    }
}

/// Immutable audit event entry (no clinical text, minimal metadata only).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AuditEvent {
    pub id: u64,
    pub epoch_secs: i64,
    pub actor_role: Role,
    pub action: AuditAction,
    pub target_id: u64,
}
