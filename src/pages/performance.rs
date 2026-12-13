use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::component::progress::Progress;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{div, Context, Subscription, Task, Window};

use crate::components::ui::card::AppCard;
use crate::components::ui::icon_tile::IconTile;
use crate::components::ui::page_header::PageHeader;
use crate::components::ui::status::StatusLabel;
use crate::format;
use crate::providers::router::Router;
use crate::routes::Route;
use crate::theme::tokens::{font_size, font_weight, space};
use crate::types::performance::{self, PerformanceSnapshot};
use crate::types::status::Status;

pub struct PerformancePage {
    performance: PerformanceSnapshot,
    base_cpu: f32,
    ticks: u32,
    active: bool,
    tick_task: Option<Task<()>>,
    _router_subscription: Subscription,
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
        let router = Router::entity(cx);
        let router_subscription = cx.observe(&router, |this, _, cx| {
            this.sync_timer(cx);
            cx.notify();
        });
        let performance = performance::sample();
        let base_cpu = performance.cpu_temp.unwrap_or(50.0);
        let mut page = Self {
            performance,
            base_cpu,
            ticks: 0,
            active: false,
            tick_task: None,
            _router_subscription: router_subscription,
        };
        page.sync_timer(cx);
        page
    }

    fn sync_timer(&mut self, cx: &mut Context<Self>) {
        let active = Router::entity(cx).read(cx).route() == Route::Performance;
        self.active = active;

        if !active {
            self.tick_task = None;
        } else if self.tick_task.is_none() {
            self.tick_task = Some(cx.spawn(async move |this, cx| loop {
                cx.background_executor().timer(Duration::from_secs(3)).await;
                let Ok(keep_going) = this.update(cx, |page, cx| {
                    if !page.active {
                        return false;
                    }
                    page.tick();
                    cx.notify();
                    true
                }) else {
                    break;
                };
                if !keep_going {
                    break;
                }
            }));
        }
    }

    fn tick(&mut self) {
        self.ticks = self.ticks.wrapping_add(1);
        let offset = match self.ticks % 4 {
            0 => 0.0,
            1 => 0.8,
            2 => 1.6,
            _ => 0.4,
        };
        self.performance.cpu_temp = Some((self.base_cpu + offset).min(95.0));
    }

    fn status_text(status: Status) -> &'static str {
        match status {
            Status::Safe => "Normal",
            Status::Attention => "Hangat",
            Status::Problem => "Panas",
            Status::Unavailable => "Tidak tersedia",
        }
    }

    fn metrics(&self) -> [Metric; 4] {
        let cpu_status = self.performance.cpu_status();
        let gpu_status = self.performance.gpu_status();
        let ram_status = self.performance.ram_status();
        let disk_status = self.performance.disk_status();

        [
            Metric {
                id: "metric-cpu",
                icon: IconName::Cpu,
                title: "Suhu CPU",
                value: self
                    .performance
                    .cpu_temp
                    .map_or_else(|| "--".to_string(), |temp| format!("{temp:.0}")),
                unit: "°C",
                ratio: self.performance.cpu_temp.map_or(0.0, |temp| temp / 100.0),
                status: cpu_status,
                caption: Self::status_text(cpu_status).to_string(),
            },
            Metric {
                id: "metric-gpu",
                icon: IconName::Microchip,
                title: "Suhu GPU",
                value: self
                    .performance
                    .gpu_temp
                    .map_or_else(|| "--".to_string(), |temp| format!("{temp:.0}")),
                unit: "°C",
                ratio: self.performance.gpu_temp.map_or(0.0, |temp| temp / 100.0),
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
                value: format::percent(self.performance.ram_ratio()),
                unit: "",
                ratio: self.performance.ram_ratio(),
                status: ram_status,
                caption: format!(
                    "{} · {} dari {}",
                    Self::status_text(ram_status),
                    format::size(self.performance.ram_used_gb * 1024.0),
                    format::size(self.performance.ram_total_gb * 1024.0)
                ),
            },
            Metric {
                id: "metric-disk",
                icon: IconName::HardDrive,
                title: "Penggunaan disk",
                value: format::percent(self.performance.disk_ratio()),
                unit: "",
                ratio: self.performance.disk_ratio(),
                status: disk_status,
                caption: format!(
                    "{} · {} dari {}",
                    Self::status_text(disk_status),
                    format::gigabytes(self.performance.disk_used_gb),
                    format::gigabytes(self.performance.disk_total_gb)
                ),
            },
        ]
    }

    fn metric_card(metric: Metric, cx: &mut Context<Self>) -> impl IntoElement {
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
        let overall = self.performance.overall_status();
        let title = match overall {
            Status::Safe => "Semua dalam batas normal",
            Status::Attention => "Suhu mulai hangat",
            Status::Problem => "Suhu terlalu panas",
            Status::Unavailable => "Data performa tidak tersedia",
        };

        div()
            .flex()
            .flex_col()
            .gap(space::lg())
            .child(
                PageHeader::new("SUHU & PERFORMA", title)
                    .subtitle("Diperbarui setiap 3 detik saat halaman ini terbuka."),
            )
            .child(
                div().grid().grid_cols(2).gap(space::lg()).children(
                    self.metrics()
                        .into_iter()
                        .map(|metric| Self::metric_card(metric, cx)),
                ),
            )
    }
}
