use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme, WindowExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, Subscription, Window, div};

use crate::components::ui::card::AppCard;
use crate::components::ui::page_header::PageHeader;
use crate::components::ui::toggle_row::ToggleRow;
use crate::providers::app_state::{AppState, MutationState};
use crate::theme::tokens::space;
use crate::types::security::{SecuritySetting, SecuritySettings};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Protection {
    Firewall,
    AutoLock,
}

impl Protection {
    const ALL: [Self; 2] = [Self::Firewall, Self::AutoLock];

    fn id(self) -> &'static str {
        match self {
            Self::Firewall => "firewall",
            Self::AutoLock => "auto-lock",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Firewall => "Firewall",
            Self::AutoLock => "Kunci layar otomatis",
        }
    }

    fn description(self) -> &'static str {
        match self {
            Self::Firewall => "Blokir koneksi masuk yang tidak dikenal.",
            Self::AutoLock => "Kunci layar setelah tidak ada aktivitas.",
        }
    }

    fn warning(self) -> &'static str {
        match self {
            Self::Firewall => {
                "Firewall sedang nonaktif. Komputer lebih mudah diakses dari jaringan."
            }
            Self::AutoLock => "Kunci layar otomatis sedang nonaktif.",
        }
    }

    fn value(self, settings: SecuritySettings) -> SecuritySetting {
        match self {
            Self::Firewall => settings.firewall,
            Self::AutoLock => settings.auto_lock,
        }
    }

    fn apply(self, enabled: bool, state: &mut AppState, cx: &mut Context<AppState>) {
        match self {
            Self::Firewall => state.set_firewall(enabled, cx),
            Self::AutoLock => state.set_auto_lock(enabled, cx),
        }
    }
}

pub struct SecurityPage {
    state: Entity<AppState>,
    _subscription: Subscription,
}

impl SecurityPage {
    pub fn new(_window: &mut Window, cx: &mut Context<Self>) -> Self {
        let state = AppState::entity(cx);
        let subscription = cx.observe(&state, |_, _, cx| cx.notify());
        state.update(cx, AppState::refresh_security);

        Self {
            state,
            _subscription: subscription,
        }
    }

    fn request_change(
        protection: Protection,
        enable: bool,
        state: Entity<AppState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let action = if enable {
            "mengaktifkan"
        } else {
            "menonaktifkan"
        };
        let confirm = if enable { "Aktifkan" } else { "Nonaktifkan" };
        let message = format!(
            "Anda akan {action} {}. Perubahan ini mengubah pengaturan sistem.",
            protection.label()
        );

        window.open_dialog(cx, move |dialog, _, _| {
            let state = state.clone();

            dialog
                .title("Ubah pengaturan keamanan?")
                .child(message.clone())
                .footer(
                    div()
                        .flex()
                        .justify_end()
                        .gap(space::sm())
                        .child(
                            Button::new("cancel-security-change")
                                .label("Batal")
                                .on_click(|_, window, cx| window.close_dialog(cx)),
                        )
                        .child(
                            Button::new("confirm-security-change")
                                .primary()
                                .label(confirm)
                                .on_click(move |_, window, cx| {
                                    state.update(cx, |state, cx| {
                                        protection.apply(enable, state, cx);
                                    });
                                    window.close_dialog(cx);
                                }),
                        ),
                )
        });
    }

    fn protection_row(
        &self,
        protection: Protection,
        settings: SecuritySettings,
        disabled: bool,
        first: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let value = protection.value(settings);
        let checked = value.is_enabled();
        let border = cx.theme().border;
        let state = self.state.clone();
        let mut row = ToggleRow::new(protection.id(), protection.label(), checked)
            .description(protection.description())
            .disabled(disabled)
            .on_change(cx.listener(move |_, checked, window, cx| {
                SecurityPage::request_change(protection, *checked, state.clone(), window, cx);
            }));

        if value.is_disabled() {
            row = row.warning(protection.warning());
        }

        div()
            .when(!first, |this| this.border_t_1().border_color(border))
            .child(row)
    }
}

impl Render for SecurityPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (settings, busy) = {
            let state = self.state.read(cx);
            (
                state.security.value,
                state.mutation == MutationState::Running,
            )
        };

        let header = match settings {
            Some(settings) => {
                let enabled = settings.enabled_count();
                let title = match Protection::ALL.len() - enabled {
                    0 => "Semua perlindungan aktif",
                    1 => "Satu pengaturan belum aktif",
                    _ => "Hampir semua terlindungi",
                };
                PageHeader::new("KEAMANAN", title).subtitle(format!(
                    "{enabled} dari {} perlindungan aktif.",
                    Protection::ALL.len()
                ))
            }
            None => PageHeader::new("KEAMANAN", "Keamanan tidak tersedia")
                .subtitle("Pengaturan keamanan tidak bisa dibaca di perangkat ini."),
        };

        let card = match settings {
            Some(settings) => Protection::ALL.iter().enumerate().fold(
                AppCard::new().title("Perlindungan"),
                |card, (index, protection)| {
                    card.child(self.protection_row(*protection, settings, busy, index == 0, cx))
                },
            ),
            None => AppCard::new().title("Perlindungan").description(
                self.state.read(cx).security.error_message().map_or(
                    "Pengaturan keamanan tidak bisa dibaca.".to_string(),
                    str::to_owned,
                ),
            ),
        };

        div()
            .flex()
            .flex_col()
            .gap(space::lg())
            .child(header)
            .child(card)
    }
}
