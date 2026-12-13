use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, WindowExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{div, Context, Window};

use crate::components::ui::button::{AppButton, AppButtonVariant};
use crate::components::ui::card::AppCard;
use crate::components::ui::icon_tile::IconTile;
use crate::components::ui::page_header::PageHeader;
use crate::components::ui::status::StatusLabel;
use crate::theme::tokens::{font_weight, space};
use crate::types::device::{self, DeviceKind, DeviceStatus};
use crate::types::status::Status;

pub struct DevicesPage {
    devices: Vec<DeviceStatus>,
    checking: bool,
}

impl DevicesPage {
    pub fn new(_window: &mut Window, _cx: &mut Context<Self>) -> Self {
        Self {
            devices: device::sample(),
            checking: false,
        }
    }

    fn icon(kind: DeviceKind) -> IconName {
        match kind {
            DeviceKind::Display => IconName::Monitor,
            DeviceKind::Audio => IconName::Volume2,
            DeviceKind::Camera => IconName::Camera,
            DeviceKind::Network => IconName::Wifi,
            DeviceKind::Bluetooth => IconName::Bluetooth,
            DeviceKind::Printer => IconName::Printer,
            DeviceKind::Usb => IconName::Usb,
        }
    }

    fn recheck_all(&mut self, cx: &mut Context<Self>) {
        if self.checking {
            return;
        }

        self.checking = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(600))
                .await;
            _ = this.update(cx, |page, cx| {
                page.checking = false;
                for device in &mut page.devices {
                    device.detected = true;
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn run_action(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        match self.devices[index].kind {
            DeviceKind::Audio => {
                window.push_notification("Suara percobaan diputar.", cx);
            }
            DeviceKind::Printer => {
                self.devices[index].detected = true;
                window.push_notification("Printer ditemukan.", cx);
                cx.notify();
            }
            _ => {}
        }
    }

    fn device_card(&self, index: usize, cx: &mut Context<Self>) -> impl IntoElement {
        let device = &self.devices[index];
        let action = device.action.clone();
        let status = if device.detected {
            Status::Safe
        } else {
            Status::Attention
        };

        AppCard::new()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(IconTile::new(Self::icon(device.kind)))
                    .child(StatusLabel::new(status, device.status_label())),
            )
            .child(
                div()
                    .font_weight(font_weight::medium())
                    .child(device.name.clone()),
            )
            .child(
                div()
                    .text_color(cx.theme().muted_foreground)
                    .child(device.description.clone()),
            )
            .when_some(action, |this, action| {
                this.child(
                    AppButton::new(format!("device-action-{index}"), action)
                        .variant(AppButtonVariant::Ghost)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.run_action(index, window, cx);
                        })),
                )
            })
    }
}

impl Render for DevicesPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let detected = device::detected_count(&self.devices);
        let total = self.devices.len();

        div()
            .flex()
            .flex_col()
            .gap(space::lg())
            .child(
                PageHeader::new(
                    "PERANGKAT",
                    format!("{detected} dari {total} perangkat terdeteksi"),
                )
                .subtitle("Periksa perangkat yang terhubung ke komputer."),
            )
            .child(
                div()
                    .grid()
                    .grid_cols(4)
                    .gap(space::lg())
                    .children((0..self.devices.len()).map(|index| self.device_card(index, cx))),
            )
            .child(
                AppButton::new(
                    "recheck-devices",
                    if self.checking {
                        "Memeriksa perangkat..."
                    } else {
                        "Periksa ulang semua perangkat"
                    },
                )
                .variant(AppButtonVariant::Primary)
                .full_width(true)
                .disabled(self.checking)
                .on_click(cx.listener(|this, _, _, cx| this.recheck_all(cx))),
            )
    }
}
