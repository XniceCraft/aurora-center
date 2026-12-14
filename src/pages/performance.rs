use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::progress::Progress;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, Subscription, Window, div};

use crate::components::ui::card::AppCard;
use crate::components::ui::grid::AppGrid;
use crate::components::ui::icon_tile::IconTile;
use crate::components::ui::page_header::PageHeader;
use crate::components::ui::status::StatusLabel;
use crate::format;
use crate::providers::app_state::{AppState, LoadState};
use crate::theme::tokens::{font_size, font_weight, space};
use crate::types::performance::PerformanceSnapshot;
use crate::types::status::Status;

pub struct PerformancePage {
    state: Entity<AppState>,
    _subscription: Subscription,
}

struct Metric {
    id: &'static str,
    icon: IconName,
    title: &'static str,
    value: String,
    unit: &'static str,
    ratio: f32,
    status: Status,
    caption: String,
}

impl PerformancePage {
    pub fn new(_window: &mut Window, cx: &mut Context<Self>) -> Self {
        let state = AppState::entity(cx);
        let subscription = cx.observe(&state, |_, _, cx| cx.notify());

        Self {
            state,
            _subscription: subscription,
        }
    }

    fn status_text(status: Status) -> &'static str {
        match status {
            Status::Safe => "Normal",
            Status::Attention => "Hangat",
            Status::Problem => "Panas",
            Status::Unavailable => "Tidak tersedia",
        }
    }

    fn metrics(snapshot: Option<&PerformanceSnapshot>) -> [Metric; 4] {
        let cpu_temp = snapshot.and_then(|snapshot| snapshot.cpu_temp);
        let gpu_temp = snapshot.and_then(|snapshot| snapshot.gpu_temp);
        let cpu_status = snapshot.map_or(Status::Unavailable, PerformanceSnapshot::cpu_status);
        let gpu_status = snapshot.map_or(Status::Unavailable, PerformanceSnapshot::gpu_status);
        let ram_status = snapshot.map_or(Status::Unavailable, PerformanceSnapshot::ram_status);
        let disk_status = snapshot.map_or(Status::Unavailable, PerformanceSnapshot::disk_status);
        let ram_ratio = snapshot.map_or(0.0, PerformanceSnapshot::ram_ratio);
        let disk_ratio = snapshot.map_or(0.0, PerformanceSnapshot::disk_ratio);
        let ram_used = snapshot.map_or(0.0, |snapshot| snapshot.ram_used_gb);
        let ram_total = snapshot.map_or(0.0, |snapshot| snapshot.ram_total_gb);
        let disk_used = snapshot.map_or(0.0, |snapshot| snapshot.disk_used_gb);
        let disk_total = snapshot.map_or(0.0, |snapshot| snapshot.disk_total_gb);

        [
            Metric {
                id: "metric-cpu",
                icon: IconName::Cpu,
                title: "Suhu CPU",
                value: cpu_temp.map_or_else(|| "--".to_string(), |temp| format!("{temp:.0}")),
                unit: "°C",
                ratio: cpu_temp.map_or(0.0, |temp| temp / 100.0),
                status: cpu_status,
                caption: Self::status_text(cpu_status).to_string(),
            },
            Metric {
                id: "metric-gpu",
                icon: IconName::Microchip,
                title: "Suhu GPU",
                value: gpu_temp.map_or_else(|| "--".to_string(), |temp| format!("{temp:.0}")),
                unit: "°C",
                ratio: gpu_temp.map_or(0.0, |temp| temp / 100.0),
                status: gpu_status,
                caption: if gpu_status == Status::Unavailable {
                    "Tidak tersedia di perangkat ini".to_string()
                } else {
                    Self::status_text(gpu_status).to_string()
                },
            },
            Metric {
                id: "metric-ram",
                icon: IconName::MemoryStick,
                title: "Penggunaan RAM",
                value: format::percent(ram_ratio),
                unit: "",
                ratio: ram_ratio,
                status: ram_status,
                caption: format!(
                    "{} · {} dari {}",
                    Self::status_text(ram_status),
                    format::size(ram_used * 1024.0),
                    format::size(ram_total * 1024.0)
                ),
            },
            Metric {
                id: "metric-disk",
                icon: IconName::HardDrive,
                title: "Penggunaan disk",
                value: format::percent(disk_ratio),
                unit: "",
                ratio: disk_ratio,
                status: disk_status,
                caption: format!(
                    "{} · {} dari {}",
                    Self::status_text(disk_status),
                    format::gigabytes(disk_used),
                    format::gigabytes(disk_total)
                ),
            },
        ]
    }

    fn metric_card(metric: Metric, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        AppCard::new()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(space::sm())
                    .child(IconTile::new(metric.icon))
                    .child(
                        div()
                            .font_weight(font_weight::medium())
                            .text_color(cx.theme().foreground)
                            .child(metric.title),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_baseline()
                    .gap(space::xs())
                    .child(
                        div()
                            .text_size(font_size::display())
                            .font_weight(font_weight::medium())
                            .child(metric.value),
                    )
                    .child(
                        div()
                            .text_color(cx.theme().muted_foreground)
                            .child(metric.unit),
                    ),
            )
            .child(
                Progress::new(metric.id)
                    .value(metric.ratio * 100.0)
                    .color(metric.status.color(cx)),
            )
            .child(StatusLabel::new(metric.status, metric.caption))
    }
}

impl Render for PerformancePage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (snapshot, loading) = {
            let state = self.state.read(cx);
            (
                state.performance.value.clone(),
                state.performance.load == LoadState::Loading,
            )
        };
        let overall = snapshot
            .as_ref()
            .map_or(Status::Unavailable, PerformanceSnapshot::overall_status);
        let title = match overall {
            Status::Safe => "Semua dalam batas normal",
            Status::Attention => "Suhu mulai hangat",
            Status::Problem => "Suhu terlalu panas",
            Status::Unavailable => "Data performa tidak tersedia",
        };
        let subtitle = if loading {
            "Sedang memperbarui data performa."
        } else {
            "Diperbarui setiap 3 detik saat halaman ini terbuka."
        };

        div()
            .flex()
            .flex_col()
            .gap(space::lg())
            .child(PageHeader::new("SUHU & PERFORMA", title).subtitle(subtitle))
            .child(
                AppGrid::new(2).children(
                    Self::metrics(snapshot.as_ref())
                        .into_iter()
                        .map(|metric| Self::metric_card(metric, cx)),
                ),
            )
    }
}
