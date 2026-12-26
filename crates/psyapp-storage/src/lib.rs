//! Zero-Knowledge persistence & crypto adapter for PsyApp (`psyapp-storage`).
//!
//! Architectural boundary:
//! - Depends on `psyapp-core` (which stays 100% dependency-free for Anneal MIR isolation).
//! - Tier 1 (scheduling, clients, billing metadata) and Tier 2 (clinical encrypted envelopes)
//!   enforce `psyapp_core::can_access` before exposing clinical payloads.

#![forbid(unsafe_code)]

pub mod audit;
pub mod backup;
pub mod calendar;
pub mod crypto;
pub mod sqlite;
pub mod vault;

use std::collections::BTreeMap;

use psyapp_core::{
    Appointment, AppointmentStatus, DataTier, RecurrenceKind, Role, TimeSlot, can_access,
    saturating_balance_cents,
};

pub use audit::{AuditAction, AuditEvent};
pub use backup::{BACKUP_HEADER_LEN, BACKUP_MAGIC, BACKUP_SALT_LEN, open_backup, seal_backup};
pub use calendar::{CalendarPrivacyMode, build_calendar_event_title};
pub use crypto::{ClinicianKey, CryptoError, EncryptedEnvelope, KEY_LEN, NONCE_LEN};
pub use sqlite::SqlCipherStore;
pub use vault::{KeyVault, MemoryVault, derive_workspace_keys};

/// Errors returned by repository operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoreError {
    AccessDenied,
    NotFound,
    AlreadyExists,
    StorageIo,
    InvalidKeyOrCorrupt,
    Crypto(CryptoError),
}

impl From<CryptoError> for StoreError {
    fn from(value: CryptoError) -> Self {
        Self::Crypto(value)
    }
}

/// Tier 1 client directory record (canonical term: `Client`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientRecord {
    pub id: u64,
    pub display_name: String,
    pub emergency_contact: String,
    pub active: bool,
}

/// Tier 2 encrypted clinical progress note (`Records`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClinicalNoteRecord {
    pub id: u64,
    pub client_id: u64,
    pub session_epoch: i64,
    pub envelope: EncryptedEnvelope,
}

/// Tier 2 immutable encrypted report (`Reports`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportRecord {
    pub id: u64,
    pub client_id: u64,
    pub created_epoch: i64,
    pub title: String,
    pub envelope: EncryptedEnvelope,
}

/// Tier 1 billing record (`Billing`), using integer cents.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PaymentRecord {
    pub id: u64,
    pub appointment_id: u64,
    pub client_id: u64,
    pub charged_cents: i64,
    pub paid_cents: i64,
}

impl PaymentRecord {
    /// Remaining unpaid balance floored at zero via `psyapp_core::saturating_balance_cents`.
    pub const fn remaining_cents(self) -> i64 {
        saturating_balance_cents(self.charged_cents, self.paid_cents)
    }
}

/// Unified repository boundary for Solo and Server modes.
pub trait PracticeStore {
    fn upsert_client(&mut self, role: Role, client: ClientRecord) -> Result<(), StoreError>;
    fn list_clients(&self, role: Role) -> Result<Vec<ClientRecord>, StoreError>;

    fn upsert_appointment(&mut self, role: Role, appointment: Appointment) -> Result<(), StoreError>;
    fn list_appointments(&self, role: Role) -> Result<Vec<Appointment>, StoreError>;

    fn store_clinical_note(
        &mut self,
        role: Role,
        note: ClinicalNoteRecord,
    ) -> Result<(), StoreError>;
    fn list_clinical_notes(&self, role: Role) -> Result<Vec<ClinicalNoteRecord>, StoreError>;

    /// Stores an immutable report. Returns `StoreError::AlreadyExists` if `report.id` already exists.
    fn store_report(&mut self, role: Role, report: ReportRecord) -> Result<(), StoreError>;
    fn list_reports(&self, role: Role) -> Result<Vec<ReportRecord>, StoreError>;

    fn upsert_payment(&mut self, role: Role, payment: PaymentRecord) -> Result<(), StoreError>;
    fn list_payments(&self, role: Role) -> Result<Vec<PaymentRecord>, StoreError>;
}

/// Ephemeral in-memory implementation for fast unit tests and the first functional prototype.
#[derive(Debug, Default)]
pub struct MemoryStore {
    clients: BTreeMap<u64, ClientRecord>,
    appointments: BTreeMap<u64, Appointment>,
    clinical_notes: BTreeMap<u64, ClinicalNoteRecord>,
    reports: BTreeMap<u64, ReportRecord>,
    payments: BTreeMap<u64, PaymentRecord>,
}

impl MemoryStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// Populates a cohesive demo workspace encrypted with `key` (for the first prototype).
    pub fn with_demo_data(key: &ClinicianKey) -> Result<Self, StoreError> {
        let mut store = Self::new();
        let base = 1_798_376_400_i64; // 2026-12-27 13:00 UTC

        for client in [
            ClientRecord {
                id: 101,
                display_name: "Ana Costa".into(),
                emergency_contact: "+55 11 99999-0101".into(),
                active: true,
            },
            ClientRecord {
                id: 102,
                display_name: "Bruno Lima".into(),
                emergency_contact: "+55 21 98888-0202".into(),
                active: true,
            },
            ClientRecord {
                id: 103,
                display_name: "Clara Souza".into(),
                emergency_contact: "+55 31 97777-0303".into(),
                active: true,
            },
        ] {
            store.upsert_client(Role::Clinician, client)?;
        }

        for appt in [
            Appointment {
                id: 1,
                client_id: 101,
                slot: TimeSlot::new(base, base + 3_000).expect("valid slot"),
                recurrence: RecurrenceKind::Weekly,
                status: AppointmentStatus::Scheduled,
                fee_cents: 18_000,
            },
            Appointment {
                id: 2,
                client_id: 102,
                slot: TimeSlot::new(base + 3_600, base + 6_600).expect("valid slot"),
                recurrence: RecurrenceKind::Biweekly,
                status: AppointmentStatus::Scheduled,
                fee_cents: 20_000,
            },
            Appointment {
                id: 3,
                client_id: 103,
                slot: TimeSlot::new(base + 7_200, base + 10_200).expect("valid slot"),
                recurrence: RecurrenceKind::None,
                status: AppointmentStatus::Completed,
                fee_cents: 15_000,
            },
        ] {
            store.upsert_appointment(Role::Clinician, appt)?;
        }

        let note1 = key.encrypt(
            [1u8; NONCE_LEN],
            b"Session #14: improved sleep hygiene, practicing cognitive reframing.",
        )?;
        let note2 = key.encrypt(
            [2u8; NONCE_LEN],
            b"Session #08: reviewed work boundaries and weekly grounding exercises.",
        )?;
        store.store_clinical_note(
            Role::Clinician,
            ClinicalNoteRecord {
                id: 1,
                client_id: 101,
                session_epoch: base - 7 * 86_400,
                envelope: note1,
            },
        )?;
        store.store_clinical_note(
            Role::Clinician,
            ClinicalNoteRecord {
                id: 2,
                client_id: 102,
                session_epoch: base - 14 * 86_400,
                envelope: note2,
            },
        )?;

        let report1 = key.encrypt(
            [3u8; NONCE_LEN],
            b"Psychological Evaluation Summary (v1) - Immutable signed record.",
        )?;
        store.store_report(
            Role::Clinician,
            ReportRecord {
                id: 1,
                client_id: 101,
                created_epoch: base - 30 * 86_400,
                title: "Initial Evaluation Report".into(),
                envelope: report1,
            },
        )?;

        for payment in [
            PaymentRecord {
                id: 1,
                appointment_id: 1,
                client_id: 101,
                charged_cents: 18_000,
                paid_cents: 0,
            },
            PaymentRecord {
                id: 2,
                appointment_id: 2,
                client_id: 102,
                charged_cents: 20_000,
                paid_cents: 10_000,
            },
            PaymentRecord {
                id: 3,
                appointment_id: 3,
                client_id: 103,
                charged_cents: 15_000,
                paid_cents: 15_000,
            },
        ] {
            store.upsert_payment(Role::Clinician, payment)?;
        }

        Ok(store)
    }
}

impl PracticeStore for MemoryStore {
    fn upsert_client(&mut self, role: Role, client: ClientRecord) -> Result<(), StoreError> {
        if !can_access(role, DataTier::Tier1Metadata) {
            return Err(StoreError::AccessDenied);
        }
        self.clients.insert(client.id, client);
        Ok(())
    }

    fn list_clients(&self, role: Role) -> Result<Vec<ClientRecord>, StoreError> {
        if !can_access(role, DataTier::Tier1Metadata) {
            return Err(StoreError::AccessDenied);
        }
        Ok(self.clients.values().cloned().collect())
    }

    fn upsert_appointment(&mut self, role: Role, appointment: Appointment) -> Result<(), StoreError> {
        if !can_access(role, DataTier::Tier1Metadata) {
            return Err(StoreError::AccessDenied);
        }
        self.appointments.insert(appointment.id, appointment);
        Ok(())
    }

    fn list_appointments(&self, role: Role) -> Result<Vec<Appointment>, StoreError> {
        if !can_access(role, DataTier::Tier1Metadata) {
            return Err(StoreError::AccessDenied);
        }
        Ok(self.appointments.values().copied().collect())
    }

    fn store_clinical_note(
        &mut self,
        role: Role,
        note: ClinicalNoteRecord,
    ) -> Result<(), StoreError> {
        if !can_access(role, DataTier::Tier2Clinical) {
            return Err(StoreError::AccessDenied);
        }
        self.clinical_notes.insert(note.id, note);
        Ok(())
    }

    fn list_clinical_notes(&self, role: Role) -> Result<Vec<ClinicalNoteRecord>, StoreError> {
        if !can_access(role, DataTier::Tier2Clinical) {
            return Err(StoreError::AccessDenied);
        }
        Ok(self.clinical_notes.values().cloned().collect())
    }

    fn store_report(&mut self, role: Role, report: ReportRecord) -> Result<(), StoreError> {
        if !can_access(role, DataTier::Tier2Clinical) {
            return Err(StoreError::AccessDenied);
        }
        if self.reports.contains_key(&report.id) {
            return Err(StoreError::AlreadyExists);
        }
        self.reports.insert(report.id, report);
        Ok(())
    }

    fn list_reports(&self, role: Role) -> Result<Vec<ReportRecord>, StoreError> {
        if !can_access(role, DataTier::Tier2Clinical) {
            return Err(StoreError::AccessDenied);
        }
        Ok(self.reports.values().cloned().collect())
    }

    fn upsert_payment(&mut self, role: Role, payment: PaymentRecord) -> Result<(), StoreError> {
        if !can_access(role, DataTier::Tier1Metadata) {
            return Err(StoreError::AccessDenied);
        }
        self.payments.insert(payment.id, payment);
        Ok(())
    }

    fn list_payments(&self, role: Role) -> Result<Vec<PaymentRecord>, StoreError> {
        if !can_access(role, DataTier::Tier1Metadata) {
            return Err(StoreError::AccessDenied);
        }
        Ok(self.payments.values().copied().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn envelope_roundtrip_and_tamper_detection() {
        let salt = b"psyapp-test-salt-16b";
        let key = ClinicianKey::derive(b"correct horse battery staple", salt).expect("derive");
        let wrong_key = ClinicianKey::derive(b"wrong passphrase", salt).expect("derive wrong");

        let nonce = [7u8; NONCE_LEN];
        let secret = b"Session note: client reported improved sleep.";
        let envelope = key.encrypt(nonce, secret).expect("encrypt");

        assert_ne!(envelope.ciphertext.as_slice(), secret);

        let decrypted = key.decrypt(&envelope).expect("decrypt");
        assert_eq!(decrypted.as_slice(), secret);

        assert_eq!(
            wrong_key.decrypt(&envelope).unwrap_err(),
            CryptoError::DecryptFailed
        );

        let mut tampered = envelope.clone();
        tampered.ciphertext[0] ^= 0xFF;
        assert_eq!(
            key.decrypt(&tampered).unwrap_err(),
            CryptoError::DecryptFailed
        );
    }

    #[test]
    fn demo_store_enforces_tier_isolation_and_immutable_reports() {
        let key = ClinicianKey::from_bytes([9u8; KEY_LEN]);
        let mut store = MemoryStore::with_demo_data(&key).expect("demo store");

        // Reception can access Tier 1 (Clients, Schedule, Billing).
        assert_eq!(store.list_clients(Role::Reception).unwrap().len(), 3);
        assert_eq!(store.list_appointments(Role::Reception).unwrap().len(), 3);
        assert_eq!(store.list_payments(Role::Reception).unwrap().len(), 3);

        // Reception MUST be denied Tier 2 (Records, Reports).
        assert_eq!(
            store.list_clinical_notes(Role::Reception),
            Err(StoreError::AccessDenied)
        );
        assert_eq!(
            store.list_reports(Role::Reception),
            Err(StoreError::AccessDenied)
        );

        // Clinician can read & decrypt Tier 2 notes.
        let notes = store.list_clinical_notes(Role::Clinician).unwrap();
        assert_eq!(notes.len(), 2);
        let pt = key.decrypt(&notes[0].envelope).expect("decrypt note");
        assert!(std::str::from_utf8(&pt).unwrap().contains("Session #14"));

        // Reports are immutable (cannot overwrite ID 1).
        let duplicate = ReportRecord {
            id: 1,
            client_id: 101,
            created_epoch: 0,
            title: "Tampered".into(),
            envelope: notes[0].envelope.clone(),
        };
        assert_eq!(
            store.store_report(Role::Clinician, duplicate),
            Err(StoreError::AlreadyExists)
        );
    }

    #[test]
    fn payment_remaining_balance_never_negative() {
        let p = PaymentRecord {
            id: 1,
            appointment_id: 1,
            client_id: 101,
            charged_cents: 15_000,
            paid_cents: 20_000,
        };
        assert_eq!(p.remaining_cents(), 0);
    }

    #[test]
    fn encrypted_backup_roundtrip_and_tamper_rejected() {
        let payload = b"{\"clients\":3,\"notes\":2,\"reports\":1}";
        let salt = [0x11u8; BACKUP_SALT_LEN];
        let nonce = [0x22u8; NONCE_LEN];

        let blob = seal_backup(b"clinician-passphrase", salt, nonce, payload).expect("seal");
        assert!(blob.starts_with(BACKUP_MAGIC));

        let restored = open_backup(b"clinician-passphrase", &blob).expect("open");
        assert_eq!(restored.as_slice(), payload);

        assert_eq!(
            open_backup(b"wrong-passphrase", &blob).unwrap_err(),
            CryptoError::DecryptFailed
        );

        let mut bad_magic = blob.clone();
        bad_magic[0] = b'X';
        assert_eq!(
            open_backup(b"clinician-passphrase", &bad_magic).unwrap_err(),
            CryptoError::DecryptFailed
        );

        let mut tampered = blob;
        let last = tampered.len() - 1;
        tampered[last] ^= 0x01;
        assert_eq!(
            open_backup(b"clinician-passphrase", &tampered).unwrap_err(),
            CryptoError::DecryptFailed
        );
    }

    #[test]
    fn sqlcipher_persists_on_disk_and_rejects_wrong_key() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db_path = dir.path().join("psyapp.db");
        let db_key = [0xA5u8; KEY_LEN];
        let wrong_key = [0x5Au8; KEY_LEN];
        let cmk = ClinicianKey::from_bytes([0x42u8; KEY_LEN]);
        let note_env = cmk
            .encrypt([0x01u8; NONCE_LEN], b"Encrypted progress note on disk")
            .expect("encrypt");
        let report_env = cmk
            .encrypt([0x02u8; NONCE_LEN], b"Immutable report on disk")
            .expect("encrypt");

        // Write and close DB.
        {
            let mut store = SqlCipherStore::open(&db_path, &db_key).expect("open sqlcipher");
            store
                .upsert_client(
                    Role::Clinician,
                    ClientRecord {
                        id: 101,
                        display_name: "Ana Costa".into(),
                        emergency_contact: "+55 11 99999-0101".into(),
                        active: true,
                    },
                )
                .expect("upsert client");
            store
                .upsert_appointment(
                    Role::Reception,
                    Appointment {
                        id: 1,
                        client_id: 101,
                        slot: TimeSlot::new(1_798_376_400, 1_798_379_400).expect("valid slot"),
                        recurrence: RecurrenceKind::Weekly,
                        status: AppointmentStatus::Scheduled,
                        fee_cents: 18_000,
                    },
                )
                .expect("upsert appt");
            store
                .store_clinical_note(
                    Role::Clinician,
                    ClinicalNoteRecord {
                        id: 1,
                        client_id: 101,
                        session_epoch: 1_798_376_400,
                        envelope: note_env.clone(),
                    },
                )
                .expect("store note");
            store
                .store_report(
                    Role::Clinician,
                    ReportRecord {
                        id: 1,
                        client_id: 101,
                        created_epoch: 1_798_376_400,
                        title: "Initial Evaluation".into(),
                        envelope: report_env.clone(),
                    },
                )
                .expect("store report");
            store
                .upsert_payment(
                    Role::Reception,
                    PaymentRecord {
                        id: 1,
                        appointment_id: 1,
                        client_id: 101,
                        charged_cents: 18_000,
                        paid_cents: 5_000,
                    },
                )
                .expect("upsert payment");
        }

        // Wrong key must be rejected.
        assert_eq!(
            SqlCipherStore::open(&db_path, &wrong_key).err(),
            Some(StoreError::InvalidKeyOrCorrupt)
        );

        // Reopen with the right key and verify everything persisted.
        let mut reopened = SqlCipherStore::open(&db_path, &db_key).expect("reopen sqlcipher");
        assert_eq!(reopened.list_clients(Role::Reception).unwrap().len(), 1);
        assert_eq!(reopened.list_appointments(Role::Reception).unwrap().len(), 1);
        let payments = reopened.list_payments(Role::Reception).unwrap();
        assert_eq!(payments.len(), 1);
        assert_eq!(payments[0].remaining_cents(), 13_000);

        // Tier 2 RBAC enforced on disk too.
        assert_eq!(
            reopened.list_clinical_notes(Role::Reception),
            Err(StoreError::AccessDenied)
        );
        assert_eq!(
            reopened.list_reports(Role::Reception),
            Err(StoreError::AccessDenied)
        );

        // Clinician decrypts persisted Tier 2 note.
        let notes = reopened.list_clinical_notes(Role::Clinician).unwrap();
        assert_eq!(notes.len(), 1);
        let pt = cmk.decrypt(&notes[0].envelope).expect("decrypt");
        assert_eq!(pt.as_slice(), b"Encrypted progress note on disk");

        // Immutable report cannot be overwritten on disk.
        let dup = ReportRecord {
            id: 1,
            client_id: 101,
            created_epoch: 0,
            title: "Overwrite attempt".into(),
            envelope: report_env,
        };
        assert_eq!(
            reopened.store_report(Role::Clinician, dup),
            Err(StoreError::AlreadyExists)
        );
    }

    #[test]
    fn workspace_key_derivation_and_vault_roundtrip() {
        let salt = b"psyapp-vault-salt";
        let (db_key, cmk) =
            derive_workspace_keys(b"correct horse battery staple", salt).expect("derive");
        let (wrong_db_key, _wrong_cmk) =
            derive_workspace_keys(b"wrong passphrase", salt).expect("derive wrong");

        assert_ne!(db_key.as_slice(), wrong_db_key.as_slice());

        // Vault roundtrip.
        let mut vault = MemoryVault::new();
        assert!(vault.load_db_key("solo").unwrap().is_none());
        vault.store_db_key("solo", &db_key).expect("store");
        assert_eq!(
            vault.load_db_key("solo").unwrap().unwrap().as_slice(),
            db_key.as_slice()
        );
        vault.delete_db_key("solo").expect("delete");
        assert!(vault.load_db_key("solo").unwrap().is_none());

        // Open SQLCipher with derived key, then verify wrong passphrase is rejected.
        let dir = tempfile::tempdir().expect("tempdir");
        let db_path = dir.path().join("vault-test.db");
        let note_env = cmk.encrypt([5u8; NONCE_LEN], b"Secret note").expect("encrypt");
        {
            let mut store = SqlCipherStore::open(&db_path, &db_key).expect("open");
            store
                .store_clinical_note(
                    Role::Clinician,
                    ClinicalNoteRecord {
                        id: 1,
                        client_id: 101,
                        session_epoch: 1_798_376_400,
                        envelope: note_env,
                    },
                )
                .expect("store note");
        }

        assert_eq!(
            SqlCipherStore::open(&db_path, &wrong_db_key).err(),
            Some(StoreError::InvalidKeyOrCorrupt)
        );
        let reopened = SqlCipherStore::open(&db_path, &db_key).expect("reopen");
        assert_eq!(reopened.list_clinical_notes(Role::Clinician).unwrap().len(), 1);
    }

    #[test]
    fn audit_log_is_append_only_and_clinician_only() {
        let mut store = SqlCipherStore::open_in_memory(&[0x33u8; KEY_LEN]).expect("open");
        store
            .record_audit_event(1_798_376_400, Role::Clinician, AuditAction::WorkspaceUnlocked, 0)
            .expect("record unlock");
        store
            .record_audit_event(1_798_376_460, Role::Clinician, AuditAction::ReportCreated, 1)
            .expect("record report");
        store
            .record_audit_event(1_798_376_520, Role::Reception, AuditAction::AppointmentUpserted, 2)
            .expect("record appt");

        assert_eq!(
            store.list_audit_events(Role::Reception),
            Err(StoreError::AccessDenied)
        );
        let events = store.list_audit_events(Role::Clinician).expect("list audit");
        assert_eq!(events.len(), 3);
        assert_eq!(events[0].action, AuditAction::WorkspaceUnlocked);
        assert_eq!(events[1].action, AuditAction::ReportCreated);
        assert_eq!(events[1].target_id, 1);
        assert_eq!(events[2].actor_role, Role::Reception);
        assert_eq!(events[2].action.label(), "appointment_upserted");
    }

    #[test]
    fn calendar_event_title_respects_privacy_modes() {
        assert_eq!(
            build_calendar_event_title(CalendarPrivacyMode::Anonymous, "Ana Costa", "Appointment"),
            "Appointment"
        );
        assert_eq!(
            build_calendar_event_title(
                CalendarPrivacyMode::InitialsOnly,
                "Ana Costa",
                "Appointment"
            ),
            "A.C."
        );
        assert_eq!(
            build_calendar_event_title(CalendarPrivacyMode::InitialsOnly, "   ", "Atendimento"),
            "Atendimento"
        );
    }
}
