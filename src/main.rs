mod i18n;

use gpui_kit::base::StyledExt;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::sidebar::{Sidebar, SidebarMenu, SidebarMenuItem};
use gpui_kit::component::{h_flex, v_flex, Icon, IconName};
use gpui_kit::component::{ActiveTheme, Root, Sizable, TitleBar};
use gpui_kit::*;
use i18n::{Language, next_region};
use jiff::Timestamp;
use psyapp_core::{Appointment, AppointmentStatus, RecurrenceKind, RegionProfile, Role, TimeSlot};
use psyapp_storage::{
    AuditAction, BACKUP_SALT_LEN, ClinicianKey, ClientRecord, ClinicalNoteRecord, KeyVault,
    MemoryVault, NONCE_LEN, PaymentRecord, PracticeStore, ReportRecord, SqlCipherStore,
    derive_workspace_keys, open_backup, seal_backup,
};
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq)]
enum NavSection {
    Agenda,
    Clients,
    Records,
    Reports,
    Finance,
    Settings,
}

impl NavSection {
    fn label(self) -> &'static str {
        match self {
            Self::Agenda => "Schedule",
            Self::Clients => "Clients",
            Self::Records => "Records",
            Self::Reports => "Reports",
            Self::Finance => "Billing",
            Self::Settings => "Settings",
        }
    }

    fn icon(self) -> IconName {
        match self {
            Self::Agenda => IconName::Calendar,
            Self::Clients => IconName::User,
            Self::Records => IconName::File,
            Self::Reports => IconName::BookOpen,
            Self::Finance => IconName::LayoutDashboard,
            Self::Settings => IconName::Settings,
        }
    }

    fn description(self) -> &'static str {
        match self {
            Self::Agenda => "Appointments, recurrence, and generic Google Calendar sync.",
            Self::Clients => "Client directory, emergency contacts, and history.",
            Self::Records => "Session progress notes and encrypted clinical records.",
            Self::Reports => {
                "Immutable reports and encrypted attachments (ChaCha20-Poly1305 / Argon2id)."
            }
            Self::Finance => "Per-session or package payment tracking.",
            Self::Settings => "Solo / Server mode, active role, language, and keys.",
        }
    }
}

fn format_epoch_utc(epoch: i64) -> String {
    Timestamp::from_second(epoch)
        .map(|ts| ts.strftime("%Y-%m-%d %H:%M UTC").to_string())
        .unwrap_or_else(|_| epoch.to_string())
}

fn format_slot_utc(slot: TimeSlot) -> String {
    let start = Timestamp::from_second(slot.start_epoch)
        .map(|ts| ts.strftime("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_else(|_| slot.start_epoch.to_string());
    let end = Timestamp::from_second(slot.end_epoch)
        .map(|ts| ts.strftime("%H:%M UTC").to_string())
        .unwrap_or_else(|_| slot.end_epoch.to_string());
    format!("{start} – {end}")
}

fn format_cents(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let abs = cents.unsigned_abs();
    format!("{sign}${}.{:02}", abs / 100, abs % 100)
}

fn role_label(role: Role) -> &'static str {
    match role {
        Role::Clinician => "Clinician (Tier 1 + 2)",
        Role::Reception => "Reception (Tier 1 only)",
    }
}

fn default_db_path() -> PathBuf {
    if let Ok(home) = std::env::var("HOME") {
        let dir = PathBuf::from(home).join(".local").join("share").join("psyapp");
        let _ = std::fs::create_dir_all(&dir);
        dir.join("psyapp.db")
    } else {
        PathBuf::from("psyapp.db")
    }
}

fn seed_if_empty(store: &mut SqlCipherStore, key: &ClinicianKey) {
    if !store
        .list_clients(Role::Clinician)
        .unwrap_or_default()
        .is_empty()
    {
        return;
    }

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
        let _ = store.upsert_client(Role::Clinician, client);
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
        let _ = store.upsert_appointment(Role::Clinician, appt);
    }

    if let Ok(note1) = key.encrypt(
        [1u8; NONCE_LEN],
        b"Session #14: improved sleep hygiene, practicing cognitive reframing.",
    ) {
        let _ = store.store_clinical_note(
            Role::Clinician,
            ClinicalNoteRecord {
                id: 1,
                client_id: 101,
                session_epoch: base - 7 * 86_400,
                envelope: note1,
            },
        );
    }
    if let Ok(note2) = key.encrypt(
        [2u8; NONCE_LEN],
        b"Session #08: reviewed work boundaries and weekly grounding exercises.",
    ) {
        let _ = store.store_clinical_note(
            Role::Clinician,
            ClinicalNoteRecord {
                id: 2,
                client_id: 102,
                session_epoch: base - 14 * 86_400,
                envelope: note2,
            },
        );
    }
    if let Ok(report1) = key.encrypt(
        [3u8; NONCE_LEN],
        b"Psychological Evaluation Summary (v1) - Immutable signed record.",
    ) {
        let _ = store.store_report(
            Role::Clinician,
            ReportRecord {
                id: 1,
                client_id: 101,
                created_epoch: base - 30 * 86_400,
                title: "Initial Evaluation Report".into(),
                envelope: report1,
            },
        );
    }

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
        let _ = store.upsert_payment(Role::Clinician, payment);
    }
}

const PROTOTYPE_SALT: &[u8] = b"psyapp-local-salt-v1";

struct PsyAppShell {
    active: NavSection,
    role: Role,
    language: Language,
    region: RegionProfile,
    store: Option<SqlCipherStore>,
    key: Option<ClinicianKey>,
    vault: MemoryVault,
    db_path: PathBuf,
    passphrase_hint: &'static str,
    auth_error: Option<String>,
    backup_status: Option<String>,
    next_appt_id: u64,
    next_client_id: u64,
}

impl PsyAppShell {
    fn new(_window: &mut Window, _cx: &mut Context<Self>) -> Self {
        Self {
            active: NavSection::Agenda,
            role: Role::Clinician,
            language: Language::PtBr,
            region: RegionProfile::BrCfpLgpd,
            store: None,
            key: None,
            vault: MemoryVault::new(),
            db_path: default_db_path(),
            passphrase_hint: "psyapp-demo-passphrase",
            auth_error: None,
            backup_status: None,
            next_appt_id: 1,
            next_client_id: 101,
        }
    }

    fn backup_path(&self) -> PathBuf {
        self.db_path.with_extension("psyapp-backup")
    }

    fn unlock(&mut self, passphrase: &[u8], cx: &mut Context<Self>) {
        self.auth_error = None;
        let (db_key, cmk) = match derive_workspace_keys(passphrase, PROTOTYPE_SALT) {
            Ok(pair) => pair,
            Err(_) => {
                self.auth_error = Some("Failed to derive workspace keys.".into());
                cx.notify();
                return;
            }
        };

        let mut store = match SqlCipherStore::open(&self.db_path, &db_key) {
            Ok(s) => s,
            Err(_) => {
                self.auth_error = Some("Invalid passphrase or corrupted database.".into());
                cx.notify();
                return;
            }
        };

        seed_if_empty(&mut store, &cmk);
        let _ = self.vault.store_db_key("solo", &db_key);
        let _ = store.record_audit_event(
            Timestamp::now().as_second(),
            self.role,
            AuditAction::WorkspaceUnlocked,
            0,
        );

        self.next_appt_id = store
            .list_appointments(Role::Clinician)
            .unwrap_or_default()
            .into_iter()
            .map(|a| a.id)
            .max()
            .unwrap_or(0)
            + 1;
        self.next_client_id = store
            .list_clients(Role::Clinician)
            .unwrap_or_default()
            .into_iter()
            .map(|c| c.id)
            .max()
            .unwrap_or(100)
            + 1;

        self.store = Some(store);
        self.key = Some(cmk);
        cx.notify();
    }

    fn lock(&mut self, cx: &mut Context<Self>) {
        if let Some(store) = self.store.as_mut() {
            let _ = store.record_audit_event(
                Timestamp::now().as_second(),
                self.role,
                AuditAction::WorkspaceLocked,
                0,
            );
        }
        let _ = self.vault.delete_db_key("solo");
        // Dropping SqlCipherStore closes SQLite; dropping ClinicianKey zeroizes memory.
        self.store = None;
        self.key = None;
        self.auth_error = None;
        cx.notify();
    }

    fn toggle_language(&mut self, cx: &mut Context<Self>) {
        self.language = self.language.next();
        cx.notify();
    }

    fn cycle_region(&mut self, cx: &mut Context<Self>) {
        self.region = next_region(self.region);
        cx.notify();
    }

    fn export_backup(&mut self, cx: &mut Context<Self>) {
        let Some(store) = self.store.as_mut() else {
            return;
        };
        let clients = store.list_clients(self.role).unwrap_or_default().len();
        let appts = store.list_appointments(self.role).unwrap_or_default().len();
        let payments = store.list_payments(self.role).unwrap_or_default().len();
        let payload = format!(
            "{{\"region\":\"{}\",\"clients\":{clients},\"appointments\":{appts},\"payments\":{payments}}}",
            self.region.code()
        );
        let salt = [0x11u8; BACKUP_SALT_LEN];
        let nonce = [0x22u8; NONCE_LEN];
        match seal_backup(self.passphrase_hint.as_bytes(), salt, nonce, payload.as_bytes()) {
            Ok(blob) => {
                let path = self.backup_path();
                if std::fs::write(&path, &blob).is_ok() {
                    let _ = store.record_audit_event(
                        Timestamp::now().as_second(),
                        self.role,
                        AuditAction::BackupExported,
                        blob.len() as u64,
                    );
                    self.backup_status = Some(format!("Backup saved ({} bytes)", blob.len()));
                } else {
                    self.backup_status = Some("Failed to write backup file.".into());
                }
            }
            Err(_) => {
                self.backup_status = Some("Failed to encrypt backup.".into());
            }
        }
        cx.notify();
    }

    fn verify_backup(&mut self, cx: &mut Context<Self>) {
        let Some(store) = self.store.as_mut() else {
            return;
        };
        let path = self.backup_path();
        match std::fs::read(&path)
            .ok()
            .and_then(|blob| open_backup(self.passphrase_hint.as_bytes(), &blob).ok())
        {
            Some(plain) => {
                let _ = store.record_audit_event(
                    Timestamp::now().as_second(),
                    self.role,
                    AuditAction::BackupRestored,
                    plain.len() as u64,
                );
                self.backup_status = Some(format!("Backup verified ({} bytes decrypted)", plain.len()));
            }
            None => {
                self.backup_status = Some("No valid backup found to verify.".into());
            }
        }
        cx.notify();
    }

    fn select(&mut self, section: NavSection, cx: &mut Context<Self>) {
        self.active = section;
        cx.notify();
    }

    fn toggle_role(&mut self, cx: &mut Context<Self>) {
        self.role = match self.role {
            Role::Clinician => Role::Reception,
            Role::Reception => Role::Clinician,
        };
        cx.notify();
    }

    fn cycle_status(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(store) = self.store.as_mut() else {
            return;
        };
        if let Ok(appts) = store.list_appointments(self.role) {
            if let Some(mut appt) = appts.into_iter().find(|a| a.id == id) {
                appt.status = appt.status.next();
                let _ = store.upsert_appointment(self.role, appt);
                cx.notify();
            }
        }
    }

    fn repeat_last_weekly(&mut self, cx: &mut Context<Self>) {
        let Some(store) = self.store.as_mut() else {
            return;
        };
        if let Ok(appts) = store.list_appointments(self.role) {
            let candidate = appts
                .into_iter()
                .rev()
                .find(|a| a.recurrence != RecurrenceKind::None)
                .and_then(|a| a.next_occurrence(self.next_appt_id));
            if let Some(next) = candidate {
                self.next_appt_id += 1;
                let _ = store.upsert_appointment(self.role, next);
                cx.notify();
            }
        }
    }

    fn add_demo_client(&mut self, cx: &mut Context<Self>) {
        let Some(store) = self.store.as_mut() else {
            return;
        };
        let id = self.next_client_id;
        self.next_client_id += 1;
        let client = ClientRecord {
            id,
            display_name: format!("Client #{id}"),
            emergency_contact: "+55 11 90000-0000".into(),
            active: true,
        };
        let _ = store.upsert_client(self.role, client);
        cx.notify();
    }

    fn mark_payment_paid(&mut self, payment_id: u64, cx: &mut Context<Self>) {
        let Some(store) = self.store.as_mut() else {
            return;
        };
        if let Ok(payments) = store.list_payments(self.role) {
            if let Some(mut p) = payments.into_iter().find(|p| p.id == payment_id) {
                p.paid_cents = p.charged_cents;
                let _ = store.upsert_payment(self.role, p);
                cx.notify();
            }
        }
    }

    fn client_name(&self, client_id: u64) -> String {
        self.store
            .as_ref()
            .and_then(|s| s.list_clients(self.role).ok())
            .and_then(|list| list.into_iter().find(|c| c.id == client_id))
            .map(|c| c.display_name)
            .unwrap_or_else(|| format!("Client #{client_id}"))
    }

    fn conflict_count(appointments: &[Appointment]) -> usize {
        let mut count = 0;
        for i in 0..appointments.len() {
            for j in (i + 1)..appointments.len() {
                if appointments[i].conflicts_with(appointments[j]) {
                    count += 1;
                }
            }
        }
        count
    }

    fn render_schedule(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let appointments = self
            .store
            .as_ref()
            .and_then(|s| s.list_appointments(self.role).ok())
            .unwrap_or_default();
        let conflicts = Self::conflict_count(&appointments);
        let total_scheduled = appointments
            .iter()
            .filter(|a| a.status == AppointmentStatus::Scheduled)
            .count();

        let toolbar = h_flex()
            .justify_between()
            .items_center()
            .child(
                div()
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .child(format!("{total_scheduled} scheduled · {conflicts} conflicts")),
            )
            .child(
                Button::new("schedule-repeat-next")
                    .primary()
                    .small()
                    .icon(IconName::Calendar)
                    .label("Add next recurrence")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.repeat_last_weekly(cx);
                    })),
            );

        let rows = v_flex().gap_2().children(appointments.iter().map(|&appt| {
            let has_conflict = appointments.iter().any(|&other| appt.conflicts_with(other));
            let appt_id = appt.id;
            let client_label = self.client_name(appt.client_id);

            h_flex()
                .justify_between()
                .items_center()
                .p_3()
                .rounded_md()
                .border_1()
                .border_color(theme.border)
                .child(
                    v_flex()
                        .gap_1()
                        .child(
                            h_flex()
                                .gap_2()
                                .items_center()
                                .child(
                                    div()
                                        .text_sm()
                                        .font_medium()
                                        .child(format_slot_utc(appt.slot)),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .child(appt.recurrence.label()),
                                )
                                .when(has_conflict, |el| {
                                    el.child(
                                        div()
                                            .px_2()
                                            .py_0p5()
                                            .rounded_sm()
                                            .border_1()
                                            .border_color(theme.border)
                                            .text_xs()
                                            .child("Conflict"),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.muted_foreground)
                                .child(format!(
                                    "{client_label} · {} · Calendar title: \"Appointment\"",
                                    format_cents(appt.fee_cents)
                                )),
                        ),
                )
                .child(
                    Button::new(("status-btn", appt_id))
                        .ghost()
                        .small()
                        .label(appt.status.label())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.cycle_status(appt_id, cx);
                        })),
                )
        }));

        v_flex()
            .flex_1()
            .gap_4()
            .overflow_hidden()
            .child(toolbar)
            .child(rows)
    }

    fn render_clients(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let clients = self
            .store
            .as_ref()
            .and_then(|s| s.list_clients(self.role).ok())
            .unwrap_or_default();

        let toolbar = h_flex()
            .justify_between()
            .items_center()
            .child(
                div()
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .child(format!("{} active clients (Tier 1)", clients.len())),
            )
            .child(
                Button::new("clients-add-demo")
                    .primary()
                    .small()
                    .icon(IconName::User)
                    .label("Add client")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.add_demo_client(cx);
                    })),
            );

        let rows = v_flex().gap_2().children(clients.into_iter().map(|client| {
            h_flex()
                .justify_between()
                .items_center()
                .p_3()
                .rounded_md()
                .border_1()
                .border_color(theme.border)
                .child(
                    v_flex()
                        .gap_1()
                        .child(
                            div()
                                .text_sm()
                                .font_medium()
                                .child(format!("{} (#{})", client.display_name, client.id)),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.muted_foreground)
                                .child(format!("Emergency contact: {}", client.emergency_contact)),
                        ),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(if client.active { "Active" } else { "Inactive" }),
                )
        }));

        v_flex().flex_1().gap_4().child(toolbar).child(rows)
    }

    fn render_records(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let (Some(store), Some(key)) = (self.store.as_ref(), self.key.as_ref()) else {
            return self.render_tier2_denied("Workspace locked", cx);
        };
        match store.list_clinical_notes(self.role) {
            Err(_) => self.render_tier2_denied("Clinical progress notes (Tier 2)", cx),
            Ok(notes) => {
                let rows = v_flex().gap_2().children(notes.into_iter().map(|note| {
                    let decrypted = key
                        .decrypt(&note.envelope)
                        .ok()
                        .and_then(|buf| String::from_utf8(buf.to_vec()).ok())
                        .unwrap_or_else(|| "<decryption failed>".into());
                    let client_label = self.client_name(note.client_id);

                    v_flex()
                        .gap_1()
                        .p_3()
                        .rounded_md()
                        .border_1()
                        .border_color(theme.border)
                        .child(
                            h_flex()
                                .justify_between()
                                .child(
                                    div()
                                        .text_sm()
                                        .font_medium()
                                        .child(format!("{client_label} · Note #{}", note.id)),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .child(format_epoch_utc(note.session_epoch)),
                                ),
                        )
                        .child(div().text_sm().child(decrypted))
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.muted_foreground)
                                .child(format!(
                                    "Encrypted envelope: {} bytes (ChaCha20-Poly1305)",
                                    note.envelope.ciphertext.len()
                                )),
                        )
                }));
                v_flex().flex_1().gap_3().child(rows).into_any_element()
            }
        }
    }

    fn render_reports(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let Some(store) = self.store.as_ref() else {
            return self.render_tier2_denied("Workspace locked", cx);
        };
        match store.list_reports(self.role) {
            Err(_) => self.render_tier2_denied("Immutable reports (Tier 2)", cx),
            Ok(reports) => {
                let rows = v_flex().gap_2().children(reports.into_iter().map(|report| {
                    let client_label = self.client_name(report.client_id);
                    v_flex()
                        .gap_1()
                        .p_3()
                        .rounded_md()
                        .border_1()
                        .border_color(theme.border)
                        .child(
                            h_flex()
                                .justify_between()
                                .child(div().text_sm().font_medium().child(report.title))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .child("Immutable"),
                                ),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.muted_foreground)
                                .child(format!(
                                    "{client_label} · {} · {} bytes encrypted",
                                    format_epoch_utc(report.created_epoch),
                                    report.envelope.ciphertext.len()
                                )),
                        )
                }));
                v_flex().flex_1().gap_3().child(rows).into_any_element()
            }
        }
    }

    fn render_billing(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let payments = self
            .store
            .as_ref()
            .and_then(|s| s.list_payments(self.role).ok())
            .unwrap_or_default();
        let total_charged: i64 = payments.iter().map(|p| p.charged_cents).sum();
        let total_paid: i64 = payments.iter().map(|p| p.paid_cents).sum();
        let total_due: i64 = payments.iter().map(|p| p.remaining_cents()).sum();

        let summary = h_flex()
            .gap_4()
            .p_3()
            .rounded_md()
            .border_1()
            .border_color(theme.border)
            .child(div().text_xs().child(format!("Charged: {}", format_cents(total_charged))))
            .child(div().text_xs().child(format!("Paid: {}", format_cents(total_paid))))
            .child(div().text_xs().child(format!("Balance due: {}", format_cents(total_due))));

        let rows = v_flex().gap_2().children(payments.into_iter().map(|p| {
            let due = p.remaining_cents();
            let pid = p.id;
            let client_label = self.client_name(p.client_id);

            h_flex()
                .justify_between()
                .items_center()
                .p_3()
                .rounded_md()
                .border_1()
                .border_color(theme.border)
                .child(
                    v_flex()
                        .gap_1()
                        .child(
                            div()
                                .text_sm()
                                .font_medium()
                                .child(format!("{client_label} · Appt #{}", p.appointment_id)),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.muted_foreground)
                                .child(format!(
                                    "Charged {} · Paid {} · Due {}",
                                    format_cents(p.charged_cents),
                                    format_cents(p.paid_cents),
                                    format_cents(due)
                                )),
                        ),
                )
                .when(due > 0, |el| {
                    el.child(
                        Button::new(("pay-btn", pid))
                            .ghost()
                            .small()
                            .label("Mark paid")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.mark_payment_paid(pid, cx);
                            })),
                    )
                })
                .when(due == 0, |el| {
                    el.child(
                        div()
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child("Settled"),
                    )
                })
        }));

        v_flex().flex_1().gap_4().child(summary).child(rows)
    }

    fn render_settings(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        v_flex()
            .flex_1()
            .gap_3()
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .p_3()
                    .rounded_md()
                    .border_1()
                    .border_color(theme.border)
                    .child(
                        v_flex()
                            .gap_1()
                            .child(div().text_sm().font_medium().child("Active RBAC Role"))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme.muted_foreground)
                                    .child(format!("Current: {}", role_label(self.role))),
                            ),
                    )
                    .child(
                        Button::new("settings-toggle-role")
                            .primary()
                            .small()
                            .label("Switch role")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.toggle_role(cx);
                            })),
                    ),
            )
            .child(
                v_flex()
                    .gap_1()
                    .p_3()
                    .rounded_md()
                    .border_1()
                    .border_color(theme.border)
                    .child(div().text_sm().font_medium().child("Security & Topology"))
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child(format!(
                                "Solo Mode · SQLCipher (AES-256) · Argon2id + ChaCha20-Poly1305"
                            )),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child(format!("Database: {}", self.db_path.display())),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child("Google & Outlook Calendar: anonymous or initials only."),
                    ),
            )
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .p_3()
                    .rounded_md()
                    .border_1()
                    .border_color(theme.border)
                    .child(
                        v_flex()
                            .gap_1()
                            .child(div().text_sm().font_medium().child("Workspace Lock"))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme.muted_foreground)
                                    .child("Closes SQLCipher and zeroizes keys from memory."),
                            ),
                    )
                    .child(
                        Button::new("settings-lock-workspace")
                            .ghost()
                            .small()
                            .label("Lock now")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.lock(cx);
                            })),
                    ),
            )
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .p_3()
                    .rounded_md()
                    .border_1()
                    .border_color(theme.border)
                    .child(
                        v_flex()
                            .gap_1()
                            .child(div().text_sm().font_medium().child("Language & Region Profile"))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme.muted_foreground)
                                    .child(format!(
                                        "{} · {} ({}, {}y retention)",
                                        self.language.label(),
                                        self.region.code(),
                                        self.region.currency_code(),
                                        self.region.min_retention_years()
                                    )),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .child(
                                Button::new("settings-toggle-lang")
                                    .ghost()
                                    .small()
                                    .label("Switch language")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.toggle_language(cx);
                                    })),
                            )
                            .child(
                                Button::new("settings-cycle-region")
                                    .ghost()
                                    .small()
                                    .label("Switch region")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.cycle_region(cx);
                                    })),
                            ),
                    ),
            )
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .p_3()
                    .rounded_md()
                    .border_1()
                    .border_color(theme.border)
                    .child(
                        v_flex()
                            .gap_1()
                            .child(div().text_sm().font_medium().child("Encrypted Backup (.psyapp-backup)"))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme.muted_foreground)
                                    .child(
                                        self.backup_status
                                            .clone()
                                            .unwrap_or_else(|| "No backup run in this session.".into()),
                                    ),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .child(
                                Button::new("settings-export-backup")
                                    .primary()
                                    .small()
                                    .label("Export backup")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.export_backup(cx);
                                    })),
                            )
                            .child(
                                Button::new("settings-verify-backup")
                                    .ghost()
                                    .small()
                                    .label("Verify restore")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.verify_backup(cx);
                                    })),
                            ),
                    ),
            )
    }

    fn render_lock_screen(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let passphrase = self.passphrase_hint;
        v_flex()
            .size_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(TitleBar::new().child("PsyApp — Locked"))
            .child(
                v_flex()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .p_6()
                    .child(
                        v_flex()
                            .w_96()
                            .gap_4()
                            .p_6()
                            .rounded_lg()
                            .border_1()
                            .border_color(theme.border)
                            .child(
                                v_flex()
                                    .gap_1()
                                    .child(div().text_xl().font_semibold().child("PsyApp"))
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(theme.muted_foreground)
                                            .child("Zero-Knowledge · SQLCipher (AES-256) · Argon2id"),
                                    ),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme.muted_foreground)
                                    .child(format!("Database: {}", self.db_path.display())),
                            )
                            .when_some(self.auth_error.clone(), |el, err| {
                                el.child(div().text_xs().child(err))
                            })
                            .child(
                                Button::new("lock-unlock-btn")
                                    .primary()
                                    .w_full()
                                    .label("Unlock workspace")
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.unlock(passphrase.as_bytes(), cx);
                                    })),
                            ),
                    ),
            )
    }

    fn render_tier2_denied(&self, label: &str, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme();
        v_flex()
            .flex_1()
            .items_center()
            .justify_center()
            .gap_2()
            .rounded_lg()
            .border_1()
            .border_color(theme.border)
            .child(Icon::new(IconName::Settings).large())
            .child(
                div()
                    .text_sm()
                    .font_medium()
                    .child(format!("Access Denied — {label}")),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .child("Reception role cannot decrypt Tier 2 clinical data (Zero-Knowledge RBAC)."),
            )
            .child(
                Button::new("unlock-clinician")
                    .primary()
                    .small()
                    .label("Switch to Clinician role")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.toggle_role(cx);
                    })),
            )
            .into_any_element()
    }
}

impl Render for PsyAppShell {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.store.is_none() {
            return self.render_lock_screen(cx).into_any_element();
        }
        let theme = cx.theme();
        let active = self.active;

        let nav_items = [
            NavSection::Agenda,
            NavSection::Clients,
            NavSection::Records,
            NavSection::Reports,
            NavSection::Finance,
        ];

        let primary_menu = SidebarMenu::new().children(nav_items.into_iter().map(|section| {
            SidebarMenuItem::new(section.label())
                .icon(section.icon())
                .active(active == section)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.select(section, cx);
                }))
        }));

        let footer_button = Button::new("nav-settings")
            .ghost()
            .w_full()
            .icon(IconName::Settings)
            .label(NavSection::Settings.label())
            .on_click(cx.listener(|this, _, _, cx| {
                this.select(NavSection::Settings, cx);
            }));

        let sidebar = Sidebar::new("psyapp-sidebar")
            .header(
                h_flex()
                    .gap_2()
                    .items_center()
                    .px_2()
                    .py_1()
                    .child(Icon::new(IconName::Folder).small())
                    .child(div().text_sm().font_semibold().child("PsyApp")),
            )
            .child(primary_menu)
            .footer(footer_button);

        let body: AnyElement = match active {
            NavSection::Agenda => self.render_schedule(cx).into_any_element(),
            NavSection::Clients => self.render_clients(cx).into_any_element(),
            NavSection::Records => self.render_records(cx).into_any_element(),
            NavSection::Reports => self.render_reports(cx).into_any_element(),
            NavSection::Finance => self.render_billing(cx).into_any_element(),
            NavSection::Settings => self.render_settings(cx).into_any_element(),
        };

        let content = v_flex()
            .flex_1()
            .h_full()
            .bg(theme.background)
            .p_6()
            .gap_4()
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .pb_3()
                    .border_b_1()
                    .border_color(theme.border)
                    .child(
                        v_flex()
                            .gap_1()
                            .child(div().text_xl().font_semibold().child(active.label()))
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(theme.muted_foreground)
                                    .child(active.description()),
                            ),
                    )
                    .child(
                        div()
                            .px_3()
                            .py_1()
                            .rounded_md()
                            .border_1()
                            .border_color(theme.border)
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child(role_label(self.role)),
                    ),
            )
            .child(body);

        v_flex()
            .size_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(TitleBar::new().child("PsyApp"))
            .child(h_flex().flex_1().overflow_hidden().child(sidebar).child(content))
    }
}

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            gpui_kit::init(cx);
            gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
                let view = cx.new(|cx| PsyAppShell::new(window, cx));
                cx.new(|cx| Root::new(view, window, cx))
            })
            .expect("open window");
        });
}
