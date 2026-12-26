use gpui_kit::base::StyledExt;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::sidebar::{Sidebar, SidebarMenu, SidebarMenuItem};
use gpui_kit::component::{h_flex, v_flex, Icon, IconName};
use gpui_kit::component::{ActiveTheme, Root, Sizable, TitleBar};
use gpui_kit::*;
use jiff::Timestamp;
use psyapp_core::{Appointment, AppointmentStatus, RecurrenceKind, Role, TimeSlot};
use psyapp_storage::{ClinicianKey, ClientRecord, KEY_LEN, MemoryStore, PracticeStore};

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

struct PsyAppShell {
    active: NavSection,
    role: Role,
    store: MemoryStore,
    key: ClinicianKey,
    next_appt_id: u64,
    next_client_id: u64,
}

impl PsyAppShell {
    fn new(_window: &mut Window, _cx: &mut Context<Self>) -> Self {
        let key = ClinicianKey::from_bytes([0x42; KEY_LEN]);
        let store = MemoryStore::with_demo_data(&key).expect("seed demo workspace");
        Self {
            active: NavSection::Agenda,
            role: Role::Clinician,
            store,
            key,
            next_appt_id: 4,
            next_client_id: 104,
        }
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
        if let Ok(appts) = self.store.list_appointments(self.role) {
            if let Some(mut appt) = appts.into_iter().find(|a| a.id == id) {
                appt.status = appt.status.next();
                let _ = self.store.upsert_appointment(self.role, appt);
                cx.notify();
            }
        }
    }

    fn repeat_last_weekly(&mut self, cx: &mut Context<Self>) {
        if let Ok(appts) = self.store.list_appointments(self.role) {
            let candidate = appts
                .into_iter()
                .rev()
                .find(|a| a.recurrence != RecurrenceKind::None)
                .and_then(|a| a.next_occurrence(self.next_appt_id));
            if let Some(next) = candidate {
                self.next_appt_id += 1;
                let _ = self.store.upsert_appointment(self.role, next);
                cx.notify();
            }
        }
    }

    fn add_demo_client(&mut self, cx: &mut Context<Self>) {
        let id = self.next_client_id;
        self.next_client_id += 1;
        let client = ClientRecord {
            id,
            display_name: format!("Client #{id}"),
            emergency_contact: "+55 11 90000-0000".into(),
            active: true,
        };
        let _ = self.store.upsert_client(self.role, client);
        cx.notify();
    }

    fn mark_payment_paid(&mut self, payment_id: u64, cx: &mut Context<Self>) {
        if let Ok(payments) = self.store.list_payments(self.role) {
            if let Some(mut p) = payments.into_iter().find(|p| p.id == payment_id) {
                p.paid_cents = p.charged_cents;
                let _ = self.store.upsert_payment(self.role, p);
                cx.notify();
            }
        }
    }

    fn client_name(&self, client_id: u64) -> String {
        self.store
            .list_clients(self.role)
            .ok()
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
            .list_appointments(self.role)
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
        let clients = self.store.list_clients(self.role).unwrap_or_default();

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
        match self.store.list_clinical_notes(self.role) {
            Err(_) => self.render_tier2_denied("Clinical progress notes (Tier 2)", cx),
            Ok(notes) => {
                let rows = v_flex().gap_2().children(notes.into_iter().map(|note| {
                    let decrypted = self
                        .key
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
        match self.store.list_reports(self.role) {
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
        let payments = self.store.list_payments(self.role).unwrap_or_default();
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
                            .child("Solo Mode · Zero-Knowledge · Argon2id + ChaCha20-Poly1305"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child("Google Calendar sync emits generic \"Appointment\" titles only."),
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
