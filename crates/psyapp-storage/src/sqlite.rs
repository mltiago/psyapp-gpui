//! Tier 1 encrypted on-disk persistence (`rusqlite` + `bundled-sqlcipher`).
//!
//! Security model:
//! - The entire SQLite file is encrypted at rest with SQLCipher (AES-256).
//! - Tier 2 clinical payloads (`Records` and `Reports`) are stored solely as
//!   `ChaCha20-Poly1305` `EncryptedEnvelope` blobs (`nonce` + `ciphertext`).
//! - Implements the unified `PracticeStore` trait so Solo and Server modes share
//!   the same contract.

use std::path::Path;

use psyapp_core::{
    Appointment, AppointmentStatus, DataTier, RecurrenceKind, Role, TimeSlot, can_access,
};
use rusqlite::{Connection, ErrorCode, params};
use zeroize::Zeroizing;

use crate::crypto::{EncryptedEnvelope, KEY_LEN, NONCE_LEN};
use crate::{ClientRecord, ClinicalNoteRecord, PaymentRecord, PracticeStore, ReportRecord, StoreError};

/// SQLCipher-encrypted local database implementing `PracticeStore`.
pub struct SqlCipherStore {
    conn: Connection,
}

impl SqlCipherStore {
    /// Opens (or creates) an encrypted SQLite database at `path` using a 256-bit `db_key`.
    pub fn open<P: AsRef<Path>>(path: P, db_key: &[u8; KEY_LEN]) -> Result<Self, StoreError> {
        let conn = Connection::open(path).map_err(|_| StoreError::StorageIo)?;
        Self::init(conn, db_key)
    }

    /// Opens an encrypted in-memory SQLCipher database (useful for tests).
    pub fn open_in_memory(db_key: &[u8; KEY_LEN]) -> Result<Self, StoreError> {
        let conn = Connection::open_in_memory().map_err(|_| StoreError::StorageIo)?;
        Self::init(conn, db_key)
    }

    fn init(conn: Connection, db_key: &[u8; KEY_LEN]) -> Result<Self, StoreError> {
        let key_hex = encode_hex_key(db_key);
        let pragma = Zeroizing::new(format!("PRAGMA key = \"x'{}'\";", key_hex.as_str()));
        conn.execute_batch(&pragma)
            .map_err(|_| StoreError::StorageIo)?;

        // Probe the database header to fail fast on wrong key / corrupt file.
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS clients (
                id INTEGER PRIMARY KEY,
                display_name TEXT NOT NULL,
                emergency_contact TEXT NOT NULL,
                active INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS appointments (
                id INTEGER PRIMARY KEY,
                client_id INTEGER NOT NULL,
                start_epoch INTEGER NOT NULL,
                end_epoch INTEGER NOT NULL,
                recurrence_code INTEGER NOT NULL,
                status_code INTEGER NOT NULL,
                fee_cents INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS clinical_notes (
                id INTEGER PRIMARY KEY,
                client_id INTEGER NOT NULL,
                session_epoch INTEGER NOT NULL,
                nonce BLOB NOT NULL,
                ciphertext BLOB NOT NULL
            );
            CREATE TABLE IF NOT EXISTS reports (
                id INTEGER PRIMARY KEY,
                client_id INTEGER NOT NULL,
                created_epoch INTEGER NOT NULL,
                title TEXT NOT NULL,
                nonce BLOB NOT NULL,
                ciphertext BLOB NOT NULL
            );
            CREATE TABLE IF NOT EXISTS payments (
                id INTEGER PRIMARY KEY,
                appointment_id INTEGER NOT NULL,
                client_id INTEGER NOT NULL,
                charged_cents INTEGER NOT NULL,
                paid_cents INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS audit_events (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                epoch_secs INTEGER NOT NULL,
                actor_role_code INTEGER NOT NULL,
                action_code INTEGER NOT NULL,
                target_id INTEGER NOT NULL
            );",
        )
        .map_err(|_| StoreError::InvalidKeyOrCorrupt)?;

        Ok(Self { conn })
    }

    /// Appends an immutable audit event (no clinical text, minimal metadata only).
    pub fn record_audit_event(
        &mut self,
        epoch_secs: i64,
        actor_role: Role,
        action: crate::AuditAction,
        target_id: u64,
    ) -> Result<(), StoreError> {
        self.conn
            .execute(
                "INSERT INTO audit_events (epoch_secs, actor_role_code, action_code, target_id)
                 VALUES (?1, ?2, ?3, ?4)",
                params![
                    epoch_secs,
                    i64::from(actor_role as u8),
                    i64::from(action.as_code()),
                    target_id as i64,
                ],
            )
            .map_err(|_| StoreError::StorageIo)?;
        Ok(())
    }

    /// Lists audit events in chronological insertion order (clinician-only).
    pub fn list_audit_events(&self, role: Role) -> Result<Vec<crate::AuditEvent>, StoreError> {
        if !can_access(role, DataTier::Tier2Clinical) {
            return Err(StoreError::AccessDenied);
        }
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, epoch_secs, actor_role_code, action_code, target_id
                 FROM audit_events ORDER BY id",
            )
            .map_err(|_| StoreError::StorageIo)?;
        let rows = stmt
            .query_map([], |row| {
                let id: i64 = row.get(0)?;
                let epoch_secs: i64 = row.get(1)?;
                let role_code: u8 = row.get(2)?;
                let action_code: u8 = row.get(3)?;
                let target_id: i64 = row.get(4)?;
                Ok((id, epoch_secs, role_code, action_code, target_id))
            })
            .map_err(|_| StoreError::StorageIo)?;

        let mut out = Vec::new();
        for row in rows {
            let (id, epoch_secs, role_code, action_code, target_id) =
                row.map_err(|_| StoreError::StorageIo)?;
            let actor_role = match role_code {
                1 => Role::Clinician,
                _ => Role::Reception,
            };
            let action = crate::AuditAction::from_code(action_code)
                .ok_or(StoreError::InvalidKeyOrCorrupt)?;
            out.push(crate::AuditEvent {
                id: id as u64,
                epoch_secs,
                actor_role,
                action,
                target_id: target_id as u64,
            });
        }
        Ok(out)
    }
}

fn encode_hex_key(bytes: &[u8; KEY_LEN]) -> Zeroizing<String> {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(KEY_LEN * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    Zeroizing::new(out)
}

fn decode_recurrence(code: u8) -> RecurrenceKind {
    match code {
        1 => RecurrenceKind::Weekly,
        2 => RecurrenceKind::Biweekly,
        _ => RecurrenceKind::None,
    }
}

fn decode_status(code: u8) -> AppointmentStatus {
    match code {
        2 => AppointmentStatus::Completed,
        3 => AppointmentStatus::Cancelled,
        4 => AppointmentStatus::NoShow,
        _ => AppointmentStatus::Scheduled,
    }
}

fn bytes_to_nonce(slice: &[u8]) -> Result<[u8; NONCE_LEN], StoreError> {
    slice.try_into().map_err(|_| StoreError::InvalidKeyOrCorrupt)
}

impl PracticeStore for SqlCipherStore {
    fn upsert_client(&mut self, role: Role, client: ClientRecord) -> Result<(), StoreError> {
        if !can_access(role, DataTier::Tier1Metadata) {
            return Err(StoreError::AccessDenied);
        }
        self.conn
            .execute(
                "INSERT INTO clients (id, display_name, emergency_contact, active)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(id) DO UPDATE SET
                   display_name = excluded.display_name,
                   emergency_contact = excluded.emergency_contact,
                   active = excluded.active",
                params![
                    client.id as i64,
                    client.display_name,
                    client.emergency_contact,
                    i64::from(client.active),
                ],
            )
            .map_err(|_| StoreError::StorageIo)?;
        Ok(())
    }

    fn list_clients(&self, role: Role) -> Result<Vec<ClientRecord>, StoreError> {
        if !can_access(role, DataTier::Tier1Metadata) {
            return Err(StoreError::AccessDenied);
        }
        let mut stmt = self
            .conn
            .prepare("SELECT id, display_name, emergency_contact, active FROM clients ORDER BY id")
            .map_err(|_| StoreError::StorageIo)?;
        let rows = stmt
            .query_map([], |row| {
                let id: i64 = row.get(0)?;
                let active: i64 = row.get(3)?;
                Ok(ClientRecord {
                    id: id as u64,
                    display_name: row.get(1)?,
                    emergency_contact: row.get(2)?,
                    active: active != 0,
                })
            })
            .map_err(|_| StoreError::StorageIo)?;

        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|_| StoreError::StorageIo)?);
        }
        Ok(out)
    }

    fn upsert_appointment(&mut self, role: Role, appointment: Appointment) -> Result<(), StoreError> {
        if !can_access(role, DataTier::Tier1Metadata) {
            return Err(StoreError::AccessDenied);
        }
        self.conn
            .execute(
                "INSERT INTO appointments (id, client_id, start_epoch, end_epoch, recurrence_code, status_code, fee_cents)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT(id) DO UPDATE SET
                   client_id = excluded.client_id,
                   start_epoch = excluded.start_epoch,
                   end_epoch = excluded.end_epoch,
                   recurrence_code = excluded.recurrence_code,
                   status_code = excluded.status_code,
                   fee_cents = excluded.fee_cents",
                params![
                    appointment.id as i64,
                    appointment.client_id as i64,
                    appointment.slot.start_epoch,
                    appointment.slot.end_epoch,
                    i64::from(appointment.recurrence as u8),
                    i64::from(appointment.status as u8),
                    appointment.fee_cents,
                ],
            )
            .map_err(|_| StoreError::StorageIo)?;
        Ok(())
    }

    fn list_appointments(&self, role: Role) -> Result<Vec<Appointment>, StoreError> {
        if !can_access(role, DataTier::Tier1Metadata) {
            return Err(StoreError::AccessDenied);
        }
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, client_id, start_epoch, end_epoch, recurrence_code, status_code, fee_cents
                 FROM appointments ORDER BY start_epoch, id",
            )
            .map_err(|_| StoreError::StorageIo)?;
        let rows = stmt
            .query_map([], |row| {
                let id: i64 = row.get(0)?;
                let client_id: i64 = row.get(1)?;
                let start_epoch: i64 = row.get(2)?;
                let end_epoch: i64 = row.get(3)?;
                let recurrence_code: u8 = row.get(4)?;
                let status_code: u8 = row.get(5)?;
                let fee_cents: i64 = row.get(6)?;
                Ok((id, client_id, start_epoch, end_epoch, recurrence_code, status_code, fee_cents))
            })
            .map_err(|_| StoreError::StorageIo)?;

        let mut out = Vec::new();
        for row in rows {
            let (id, client_id, start, end, rec, status, fee) =
                row.map_err(|_| StoreError::StorageIo)?;
            let slot = TimeSlot::new(start, end).ok_or(StoreError::InvalidKeyOrCorrupt)?;
            out.push(Appointment {
                id: id as u64,
                client_id: client_id as u64,
                slot,
                recurrence: decode_recurrence(rec),
                status: decode_status(status),
                fee_cents: fee,
            });
        }
        Ok(out)
    }

    fn store_clinical_note(
        &mut self,
        role: Role,
        note: ClinicalNoteRecord,
    ) -> Result<(), StoreError> {
        if !can_access(role, DataTier::Tier2Clinical) {
            return Err(StoreError::AccessDenied);
        }
        self.conn
            .execute(
                "INSERT INTO clinical_notes (id, client_id, session_epoch, nonce, ciphertext)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(id) DO UPDATE SET
                   client_id = excluded.client_id,
                   session_epoch = excluded.session_epoch,
                   nonce = excluded.nonce,
                   ciphertext = excluded.ciphertext",
                params![
                    note.id as i64,
                    note.client_id as i64,
                    note.session_epoch,
                    note.envelope.nonce.as_slice(),
                    note.envelope.ciphertext.as_slice(),
                ],
            )
            .map_err(|_| StoreError::StorageIo)?;
        Ok(())
    }

    fn list_clinical_notes(&self, role: Role) -> Result<Vec<ClinicalNoteRecord>, StoreError> {
        if !can_access(role, DataTier::Tier2Clinical) {
            return Err(StoreError::AccessDenied);
        }
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, client_id, session_epoch, nonce, ciphertext
                 FROM clinical_notes ORDER BY id",
            )
            .map_err(|_| StoreError::StorageIo)?;
        let rows = stmt
            .query_map([], |row| {
                let id: i64 = row.get(0)?;
                let client_id: i64 = row.get(1)?;
                let session_epoch: i64 = row.get(2)?;
                let nonce: Vec<u8> = row.get(3)?;
                let ciphertext: Vec<u8> = row.get(4)?;
                Ok((id, client_id, session_epoch, nonce, ciphertext))
            })
            .map_err(|_| StoreError::StorageIo)?;

        let mut out = Vec::new();
        for row in rows {
            let (id, client_id, epoch, nonce_vec, ciphertext) =
                row.map_err(|_| StoreError::StorageIo)?;
            out.push(ClinicalNoteRecord {
                id: id as u64,
                client_id: client_id as u64,
                session_epoch: epoch,
                envelope: EncryptedEnvelope {
                    nonce: bytes_to_nonce(&nonce_vec)?,
                    ciphertext,
                },
            });
        }
        Ok(out)
    }

    fn store_report(&mut self, role: Role, report: ReportRecord) -> Result<(), StoreError> {
        if !can_access(role, DataTier::Tier2Clinical) {
            return Err(StoreError::AccessDenied);
        }
        // Immutable: plain INSERT (no ON CONFLICT UPDATE).
        match self.conn.execute(
            "INSERT INTO reports (id, client_id, created_epoch, title, nonce, ciphertext)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                report.id as i64,
                report.client_id as i64,
                report.created_epoch,
                report.title,
                report.envelope.nonce.as_slice(),
                report.envelope.ciphertext.as_slice(),
            ],
        ) {
            Ok(_) => Ok(()),
            Err(rusqlite::Error::SqliteFailure(err, _))
                if err.code == ErrorCode::ConstraintViolation =>
            {
                Err(StoreError::AlreadyExists)
            }
            Err(_) => Err(StoreError::StorageIo),
        }
    }

    fn list_reports(&self, role: Role) -> Result<Vec<ReportRecord>, StoreError> {
        if !can_access(role, DataTier::Tier2Clinical) {
            return Err(StoreError::AccessDenied);
        }
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, client_id, created_epoch, title, nonce, ciphertext
                 FROM reports ORDER BY id",
            )
            .map_err(|_| StoreError::StorageIo)?;
        let rows = stmt
            .query_map([], |row| {
                let id: i64 = row.get(0)?;
                let client_id: i64 = row.get(1)?;
                let created_epoch: i64 = row.get(2)?;
                let title: String = row.get(3)?;
                let nonce: Vec<u8> = row.get(4)?;
                let ciphertext: Vec<u8> = row.get(5)?;
                Ok((id, client_id, created_epoch, title, nonce, ciphertext))
            })
            .map_err(|_| StoreError::StorageIo)?;

        let mut out = Vec::new();
        for row in rows {
            let (id, client_id, created_epoch, title, nonce_vec, ciphertext) =
                row.map_err(|_| StoreError::StorageIo)?;
            out.push(ReportRecord {
                id: id as u64,
                client_id: client_id as u64,
                created_epoch,
                title,
                envelope: EncryptedEnvelope {
                    nonce: bytes_to_nonce(&nonce_vec)?,
                    ciphertext,
                },
            });
        }
        Ok(out)
    }

    fn upsert_payment(&mut self, role: Role, payment: PaymentRecord) -> Result<(), StoreError> {
        if !can_access(role, DataTier::Tier1Metadata) {
            return Err(StoreError::AccessDenied);
        }
        self.conn
            .execute(
                "INSERT INTO payments (id, appointment_id, client_id, charged_cents, paid_cents)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(id) DO UPDATE SET
                   appointment_id = excluded.appointment_id,
                   client_id = excluded.client_id,
                   charged_cents = excluded.charged_cents,
                   paid_cents = excluded.paid_cents",
                params![
                    payment.id as i64,
                    payment.appointment_id as i64,
                    payment.client_id as i64,
                    payment.charged_cents,
                    payment.paid_cents,
                ],
            )
            .map_err(|_| StoreError::StorageIo)?;
        Ok(())
    }

    fn list_payments(&self, role: Role) -> Result<Vec<PaymentRecord>, StoreError> {
        if !can_access(role, DataTier::Tier1Metadata) {
            return Err(StoreError::AccessDenied);
        }
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, appointment_id, client_id, charged_cents, paid_cents
                 FROM payments ORDER BY id",
            )
            .map_err(|_| StoreError::StorageIo)?;
        let rows = stmt
            .query_map([], |row| {
                let id: i64 = row.get(0)?;
                let appointment_id: i64 = row.get(1)?;
                let client_id: i64 = row.get(2)?;
                let charged_cents: i64 = row.get(3)?;
                let paid_cents: i64 = row.get(4)?;
                Ok(PaymentRecord {
                    id: id as u64,
                    appointment_id: appointment_id as u64,
                    client_id: client_id as u64,
                    charged_cents,
                    paid_cents,
                })
            })
            .map_err(|_| StoreError::StorageIo)?;

        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|_| StoreError::StorageIo)?);
        }
        Ok(out)
    }
}
