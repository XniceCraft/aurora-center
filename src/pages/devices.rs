use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, Subscription, Window, div};

use crate::components::ui::button::{AppButton, AppButtonVariant};
use crate::components::ui::card::AppCard;
use crate::components::ui::grid::AppGrid;
use crate::components::ui::icon_tile::IconTile;
use crate::components::ui::page_header::PageHeader;
use crate::components::ui::status::StatusLabel;
use crate::providers::app_state::{AppState, LoadState, MutationState};
use crate::theme::tokens::{font_weight, space};
use crate::types::device::{self, DeviceKind, DeviceStatus};

pub struct DevicesPage {
    state: Entity<AppState>,
    _subscription: Subscription,
}

impl DevicesPage {
    pub fn new(_window: &mut Window, cx: &mut Context<Self>) -> Self {
        let state = AppState::entity(cx);
        let subscription = cx.observe(&state, |_, _, cx| cx.notify());
        state.update(cx, AppState::refresh_devices);

        Self {
            state,
            _subscription: subscription,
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

    fn run_action(&mut self, kind: DeviceKind, cx: &mut Context<Self>) {
        match kind {
            DeviceKind::Audio => self.state.update(cx, AppState::test_audio),
            DeviceKind::Printer => self.state.update(cx, AppState::recheck_printer),
            _ => {}
        }
    }

    fn device_card(device: &DeviceStatus, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let action = device.action.clone();
        let kind = device.kind;
        let status = device.status();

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
                    AppButton::new(format!("device-action-{}", kind as usize), action)
                        .variant(AppButtonVariant::Ghost)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.run_action(kind, cx);
                        })),
                )
            })
    }
}

impl Render for DevicesPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (devices, checking) = {
            let state = self.state.read(cx);
            (
                state.devices.value.clone(),
                state.devices.load == LoadState::Loading
                    || state.mutation == MutationState::Running,
            )
        };

        let title = devices.as_ref().map_or_else(
            || "Data perangkat tidak tersedia".to_string(),
            |devices| {
                format!(
                    "{} dari {} perangkat terdeteksi",
                    device::detected_count(devices),
                    devices.len()
                )
            },
        );

        div()
            .flex()
            .flex_col()
            .gap(space::lg())
            .child(
                PageHeader::new("PERANGKAT", title)
                    .subtitle("Periksa perangkat yang terhubung ke komputer."),
            )
            .when_some(devices, |this, devices| {
                this.child(
                    AppGrid::new(4).children(
                        devices
                            .into_iter()
                            .map(|device| Self::device_card(&device, cx)),
                    ),
                )
            })
            .child(
                AppButton::new(
                    "recheck-devices",
                    if checking {
                        "Memeriksa perangkat..."
                    } else {
                        "Periksa ulang semua perangkat"
                    },
                )
                .variant(AppButtonVariant::Primary)
                .full_width(true)
                .disabled(checking)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.update(cx, AppState::refresh_devices);
                })),
            )
    }
}
