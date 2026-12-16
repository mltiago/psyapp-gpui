use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::sidebar::{Sidebar, SidebarMenu, SidebarMenuItem};
use gpui_kit::component::{ActiveTheme, Root, Sizable, TitleBar};
use gpui_kit::component::{h_flex, v_flex, Icon, IconName};
use gpui_kit::base::StyledExt;
use gpui_kit::*;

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
            Self::Agenda => "Agenda",
            Self::Clients => "Clientes",
            Self::Records => "Prontuário",
            Self::Reports => "Laudos",
            Self::Finance => "Financeiro",
            Self::Settings => "Configurações",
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
            Self::Agenda => "Horários, recorrência e sincronização genérica com Google Calendar.",
            Self::Clients => "Cadastro de Clients, contatos de emergência e histórico.",
            Self::Records => "Evolução de sessões e notas clínicas criptografadas.",
            Self::Reports => "Laudos imutáveis e anexos criptografados (AES-256-GCM).",
            Self::Finance => "Controle de pagamentos por sessão ou pacote.",
            Self::Settings => "Modo Solo / Servidor, idioma, perfil regional (CFP) e chaves.",
        }
    }
}

struct PsyAppShell {
    active: NavSection,
}

impl PsyAppShell {
    fn new(_window: &mut Window, _cx: &mut Context<Self>) -> Self {
        Self {
            active: NavSection::Agenda,
        }
    }

    fn select(&mut self, section: NavSection, cx: &mut Context<Self>) {
        self.active = section;
        cx.notify();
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
                            .child("Modo Solo · Zero-Knowledge"),
                    ),
            )
            .child(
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
                            .child(format!("{} — pronto para implementação", active.label())),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child("Selecione um módulo na barra lateral para navegar."),
                    ),
            );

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
