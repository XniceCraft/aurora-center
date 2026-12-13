use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme, WindowExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{div, Context, Window};

use crate::components::ui::card::AppCard;
use crate::components::ui::page_header::PageHeader;
use crate::components::ui::toggle_row::ToggleRow;
use crate::theme::tokens::space;
use crate::types::security::SecuritySettings;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Protection {
    Firewall,
    AutoUpdate,
    AutoLock,
}

impl Protection {
    const ALL: [Self; 3] = [Self::Firewall, Self::AutoUpdate, Self::AutoLock];

    fn id(self) -> &'static str {
        match self {
            Self::Firewall => "firewall",
            Self::AutoUpdate => "auto-update",
            Self::AutoLock => "auto-lock",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Firewall => "Firewall",
            Self::AutoUpdate => "Update keamanan otomatis",
            Self::AutoLock => "Kunci layar otomatis",
        }
    }

    fn description(self) -> &'static str {
        match self {
            Self::Firewall => "Blokir koneksi masuk yang tidak dikenal.",
            Self::AutoUpdate => "Pasang pembaruan keamanan saat tersedia.",
            Self::AutoLock => "Kunci layar setelah tidak ada aktivitas.",
        }
    }

    fn warning(self) -> &'static str {
        match self {
            Self::Firewall => {
                "Firewall sedang nonaktif. Komputer lebih mudah diakses dari jaringan."
            }
            Self::AutoUpdate => "Update keamanan tidak dipasang otomatis.",
            Self::AutoLock => "Kunci layar otomatis sedang nonaktif.",
        }
    }

    fn enabled(self, page: &SecurityPage) -> bool {
        match self {
            Self::Firewall => page.settings.firewall,
            Self::AutoUpdate => page.settings.auto_update,
            Self::AutoLock => page.settings.auto_lock,
        }
    }

    fn set(self, page: &mut SecurityPage, value: bool) {
        match self {
            Self::Firewall => page.settings.firewall = value,
            Self::AutoUpdate => page.settings.auto_update = value,
            Self::AutoLock => page.settings.auto_lock = value,
        }
    }
}

pub struct SecurityPage {
    settings: SecuritySettings,
}

impl SecurityPage {
    pub fn new(_window: &mut Window, _cx: &mut Context<Self>) -> Self {
        Self {
            settings: SecuritySettings::sample(),
        }
    }

    fn enabled_count(&self) -> usize {
        self.settings.enabled_count()
    }

    fn request_change(
        protection: Protection,
        enable: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let page = cx.entity();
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
            let page = page.clone();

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
                                    page.update(cx, |this, cx| {
                                        protection.set(this, enable);
                                        cx.notify();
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
        first: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let checked = protection.enabled(self);
        let border = cx.theme().border;
        let mut row = ToggleRow::new(protection.id(), protection.label(), checked)
            .description(protection.description())
            .on_change(cx.listener(move |_, checked, window, cx| {
                SecurityPage::request_change(protection, *checked, window, cx);
            }));

        if !checked {
            row = row.warning(protection.warning());
        }

        div()
            .when(!first, |this| this.border_t_1().border_color(border))
            .child(row)
    }
}

impl Render for SecurityPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let enabled = self.enabled_count();
        let title = match Protection::ALL.len() - enabled {
            0 => "Semua perlindungan aktif",
            1 => "Satu pengaturan belum aktif",
            _ => "Hampir semua terlindungi",
        };

        let card = Protection::ALL.iter().enumerate().fold(
            AppCard::new().title("Perlindungan"),
            |card, (index, protection)| {
                card.child(self.protection_row(*protection, index == 0, cx))
            },
        );

        div()
            .flex()
            .flex_col()
            .gap(space::lg())
            .child(PageHeader::new("KEAMANAN", title).subtitle(format!(
                "{enabled} dari {} perlindungan aktif.",
                Protection::ALL.len()
            )))
            .child(card)
    }
}
