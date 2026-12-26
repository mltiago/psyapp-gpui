use gpui_kit::base::StyledExt;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::sidebar::{Sidebar, SidebarMenu, SidebarMenuItem};
use gpui_kit::component::{h_flex, v_flex, Icon, IconName};
use gpui_kit::component::{ActiveTheme, Root, Sizable, TitleBar};
use gpui_kit::*;
use jiff::Timestamp;
use psyapp_core::{Appointment, AppointmentStatus, RecurrenceKind, TimeSlot};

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
            Self::Settings => "Solo / Server mode, language, regional profile, and keys.",
        }
    }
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

fn sample_appointments() -> Vec<Appointment> {
    let base = 1_798_376_400_i64; // 2026-12-27 13:00 UTC
    vec![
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
    ]
}

struct PsyAppShell {
    active: NavSection,
    appointments: Vec<Appointment>,
    next_id: u64,
}

impl PsyAppShell {
    fn new(_window: &mut Window, _cx: &mut Context<Self>) -> Self {
        Self {
            active: NavSection::Agenda,
            appointments: sample_appointments(),
            next_id: 4,
        }
    }

    fn select(&mut self, section: NavSection, cx: &mut Context<Self>) {
        self.active = section;
        cx.notify();
    }

    fn cycle_status(&mut self, id: u64, cx: &mut Context<Self>) {
        if let Some(appt) = self.appointments.iter_mut().find(|a| a.id == id) {
            appt.status = appt.status.next();
            cx.notify();
        }
    }

    fn repeat_last_weekly(&mut self, cx: &mut Context<Self>) {
        let candidate = self
            .appointments
            .iter()
            .rev()
            .find(|a| a.recurrence != RecurrenceKind::None)
            .copied()
            .and_then(|a| a.next_occurrence(self.next_id));
        if let Some(next) = candidate {
            self.next_id += 1;
            self.appointments.push(next);
            cx.notify();
        }
    }

    fn conflict_count(&self) -> usize {
        let mut count = 0;
        for i in 0..self.appointments.len() {
            for j in (i + 1)..self.appointments.len() {
                if self.appointments[i].conflicts_with(self.appointments[j]) {
                    count += 1;
                }
            }
        }
        count
    }

    fn render_schedule(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let conflicts = self.conflict_count();
        let total_scheduled = self
            .appointments
            .iter()
            .filter(|a| a.status == AppointmentStatus::Scheduled)
            .count();

        let toolbar = h_flex()
            .justify_between()
            .items_center()
            .child(
                h_flex()
                    .gap_3()
                    .items_center()
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child(format!("{total_scheduled} scheduled · {conflicts} conflicts")),
                    ),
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

        let rows = v_flex().gap_2().children(self.appointments.iter().map(|&appt| {
            let has_conflict = self
                .appointments
                .iter()
                .any(|&other| appt.conflicts_with(other));
            let appt_id = appt.id;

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
                                    "Client #{} · {} · Calendar title: \"Appointment\"",
                                    appt.client_id,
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

        let body: AnyElement = if active == NavSection::Agenda {
            self.render_schedule(cx).into_any_element()
        } else {
            v_flex()
                .flex_1()
                .items_center()
                .justify_center()
                .gap_2()
                .rounded_lg()
                .border_1()
                .border_color(theme.border)
                .child(Icon::new(active.icon()).large())
                .child(
                    div()
                        .text_sm()
                        .font_medium()
                        .child(format!("{} — ready for implementation", active.label())),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child("Select a module in the sidebar to navigate."),
                )
                .into_any_element()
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
                            .child("Solo Mode · Zero-Knowledge"),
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
