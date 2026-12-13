use gpui_kit::assets::IconName;
use gpui_kit::component::clipboard::Clipboard;
use gpui_kit::component::{ActiveTheme, WindowExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{div, img, Context, Window};

use crate::components::ui::button::{AppButton, AppButtonVariant};
use crate::components::ui::card::AppCard;
use crate::components::ui::kv_row::KvRow;
use crate::components::ui::page_header::PageHeader;
use crate::report;
use crate::theme::tokens::{font_size, font_weight, size, space};
use crate::types::system::SystemInfo;

pub struct SystemInfoPage {
    info: SystemInfo,
}

impl SystemInfoPage {
    pub fn new(_window: &mut Window, _cx: &mut Context<Self>) -> Self {
        Self {
            info: SystemInfo::sample(),
        }
    }

    fn main_card(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let info = &self.info;

        AppCard::new().child(
            div()
                .flex()
                .items_center()
                .gap(space::lg())
                .child(img("logo.png").size(size::logo()))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(space::xxs())
                        .child(
                            div()
                                .text_size(font_size::lg())
                                .font_weight(font_weight::semibold())
                                .child(info.name.clone()),
                        )
                        .child(div().text_color(cx.theme().muted_foreground).child(format!(
                            "Versi {} · Basis {}",
                            info.version, info.ubuntu_base
                        ))),
                )
                .child(div().flex_1())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(space::sm())
                        .child(
                            AppButton::new("report", "Buat laporan untuk admin IT")
                                .variant(AppButtonVariant::Primary)
                                .icon(IconName::FileText)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    match report::write(&this.info) {
                                        Ok(path) => window.push_notification(
                                            format!("Laporan disimpan di {}", path.display()),
                                            cx,
                                        ),
                                        Err(error) => window.push_notification(
                                            format!("Gagal menyimpan laporan: {error}"),
                                            cx,
                                        ),
                                    }
                                })),
                        )
                        .child(Clipboard::new("copy-info").label("Salin info").value_fn({
                            let info = info.clone();
                            move |_, _| info.report().into()
                        })),
                ),
        )
    }

    fn software_card(&self) -> impl IntoElement {
        let info = &self.info;

        AppCard::new()
            .title("Perangkat lunak")
            .child(KvRow::new(
                "Sistem operasi",
                info.software.operating_system.clone(),
            ))
            .child(KvRow::new("Basis Ubuntu", Some(info.ubuntu_base.clone())))
            .child(KvRow::new(
                "KDE Plasma",
                info.software.plasma_version.clone(),
            ))
            .child(KvRow::new(
                "KDE Frameworks",
                info.software.frameworks_version.clone(),
            ))
            .child(KvRow::new("Qt", info.software.qt_version.clone()))
            .child(KvRow::new("Kernel", info.software.kernel.clone()))
            .child(KvRow::new(
                "Sistem jendela",
                info.software.window_system.clone(),
            ))
    }

    fn hardware_card(&self) -> impl IntoElement {
        let info = &self.info;

        AppCard::new()
            .title("Perangkat keras")
            .child(KvRow::new("Nama host", info.hardware.hostname.clone()))
            .child(KvRow::new("Prosesor", info.hardware.processor.clone()))
            .child(KvRow::new("Memori", info.hardware.memory.clone()))
            .child(KvRow::new("Kartu grafis", info.hardware.graphics.clone()))
            .child(KvRow::new("Penyimpanan", info.hardware.storage.clone()))
            .child(KvRow::new("Produsen", info.hardware.vendor.clone()))
            .child(KvRow::new("Model perangkat", info.hardware.model.clone()))
    }
}

impl Render for SystemInfoPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap(space::lg())
            .child(
                PageHeader::new("INFO SISTEM", "Info Sistem")
                    .subtitle("Identitas dan spesifikasi komputer."),
            )
            .child(self.main_card(cx))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(space::lg())
                    .child(div().flex_1().child(self.software_card()))
                    .child(div().flex_1().child(self.hardware_card())),
            )
    }
}
