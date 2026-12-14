use gpui_kit::assets::IconName;
use gpui_kit::component::clipboard::Clipboard;
use gpui_kit::component::{ActiveTheme, WindowExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, Subscription, Window, div, img};

use crate::components::ui::button::{AppButton, AppButtonVariant};
use crate::components::ui::card::AppCard;
use crate::components::ui::grid::AppGrid;
use crate::components::ui::kv_row::KvRow;
use crate::components::ui::page_header::PageHeader;
use crate::providers::app_state::AppState;
use crate::theme::tokens::{font_size, font_weight, size, space};
use crate::types::system::SystemInfo;

pub struct SystemInfoPage {
    state: Entity<AppState>,
    _subscription: Subscription,
}

impl SystemInfoPage {
    pub fn new(_window: &mut Window, cx: &mut Context<Self>) -> Self {
        let state = AppState::entity(cx);
        let subscription = cx.observe(&state, |_, _, cx| cx.notify());
        state.update(cx, AppState::refresh_system);

        Self {
            state,
            _subscription: subscription,
        }
    }

    fn main_card(info: &SystemInfo, cx: &mut Context<Self>) -> impl IntoElement {
        AppCard::new().child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(space::lg())
                .child(img("logo.png").size(size::logo()))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .min_w_0()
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
                        .flex_wrap()
                        .items_center()
                        .gap(space::sm())
                        .child(
                            AppButton::new("report", "Buat laporan untuk admin IT")
                                .variant(AppButtonVariant::Primary)
                                .icon(IconName::FileText)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    let text = this.state.read(cx).report_text();
                                    match text.map(|text| crate::report::write_text(&text)) {
                                        Some(Ok(path)) => window.push_notification(
                                            format!("Laporan disimpan di {}", path.display()),
                                            cx,
                                        ),
                                        Some(Err(error)) => window.push_notification(
                                            format!("Gagal menyimpan laporan: {error}"),
                                            cx,
                                        ),
                                        None => window.push_notification(
                                            "Data belum lengkap untuk membuat laporan.",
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

    fn software_card(info: &SystemInfo) -> impl IntoElement {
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

    fn hardware_card(info: &SystemInfo) -> impl IntoElement {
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
        let info = self.state.read(cx).system.value.clone();

        div()
            .flex()
            .flex_col()
            .gap(space::lg())
            .child(
                PageHeader::new("INFO SISTEM", "Info Sistem")
                    .subtitle("Identitas dan spesifikasi komputer."),
            )
            .when_some(info, |this, info| {
                this.child(Self::main_card(&info, cx)).child(
                    AppGrid::new(2)
                        .child(Self::software_card(&info))
                        .child(Self::hardware_card(&info)),
                )
            })
            .when(self.state.read(cx).system.value.is_none(), |this| {
                this.child(
                    AppCard::new()
                        .title("Info sistem")
                        .description("Info sistem tidak bisa dibaca di perangkat ini."),
                )
            })
    }
}
