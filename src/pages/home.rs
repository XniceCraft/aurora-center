use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{div, Context, Window};

use crate::components::ui::button::{AppButton, AppButtonVariant};
use crate::components::ui::card::AppCard;
use crate::components::ui::health_ring::HealthRing;
use crate::components::ui::page_header::PageHeader;
use crate::components::ui::summary_card::SummaryCard;
use crate::format;
use crate::health;
use crate::providers::router::Router;
use crate::routes::Route;
use crate::theme::tokens::{font_size, font_weight, space};
use crate::types::device::{self, DeviceStatus};
use crate::types::disk::{self, DiskUsage};
use crate::types::performance::{self, PerformanceSnapshot};
use crate::types::security::SecuritySettings;
use crate::types::status::Status;
use crate::types::system::SystemInfo;
use crate::types::update::{self, UpdateItem, UpdateKind};

pub struct HomePage {
    checking: bool,
    updates: Vec<UpdateItem>,
    security: SecuritySettings,
    disk: DiskUsage,
    performance: PerformanceSnapshot,
    devices: Vec<DeviceStatus>,
    system: SystemInfo,
}

impl HomePage {
    pub fn new(_window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut page = Self {
            checking: false,
            updates: update::sample(),
            security: SecuritySettings::sample(),
            disk: disk::usage_sample(),
            performance: performance::sample(),
            devices: device::sample(),
            system: SystemInfo::sample(),
        };
        page.start_check(cx);
        page
    }

    fn start_check(&mut self, cx: &mut Context<Self>) {
        if self.checking {
            return;
        }

        self.checking = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(700))
                .await;
            _ = this.update(cx, |page, cx| {
                page.checking = false;
                cx.notify();
            });
        })
        .detach();
    }

    fn statuses(&self) -> [Status; 6] {
        let update = if self.updates.is_empty() {
            Status::Safe
        } else {
            Status::Attention
        };
        let security = if self.security.all_enabled() {
            Status::Safe
        } else {
            Status::Attention
        };
        let devices = if device::detected_count(&self.devices) == self.devices.len() {
            Status::Safe
        } else {
            Status::Attention
        };

        [
            update,
            security,
            self.disk.status(),
            self.performance.overall_status(),
            devices,
            Status::Safe,
        ]
    }

    fn status_text(status: Status) -> &'static str {
        match status {
            Status::Safe => "Aman",
            Status::Attention => "Perlu perhatian",
            Status::Problem => "Bermasalah",
            Status::Unavailable => "Tidak tersedia",
        }
    }

    fn entries(&self, statuses: [Status; 6]) -> [SummaryEntry; 6] {
        let pending = self.updates.len();
        let security_updates = self
            .updates
            .iter()
            .filter(|item| item.kind == UpdateKind::Security)
            .count();
        let detected = device::detected_count(&self.devices);
        let total_devices = self.devices.len();
        let temperature = self.performance.hottest_temp().map_or_else(
            || "Suhu tidak tersedia".to_string(),
            |temp| format!("{temp:.0}°C"),
        );

        [
            SummaryEntry {
                icon: IconName::Download,
                title: "Update",
                summary: format!("{pending} update · {security_updates} keamanan"),
                status: statuses[0],
                status_text: Self::status_text(statuses[0]),
                route: Route::Update,
            },
            SummaryEntry {
                icon: IconName::Shield,
                title: "Keamanan",
                summary: format!(
                    "{} dari {} perlindungan aktif",
                    self.security.enabled_count(),
                    SecuritySettings::TOTAL
                ),
                status: statuses[1],
                status_text: Self::status_text(statuses[1]),
                route: Route::Security,
            },
            SummaryEntry {
                icon: IconName::Database,
                title: "Penyimpanan",
                summary: format!(
                    "{} tersedia dari {}",
                    format::gigabytes(self.disk.free_gb()),
                    format::gigabytes(self.disk.total_gb)
                ),
                status: statuses[2],
                status_text: Self::status_text(statuses[2]),
                route: Route::DiskCleaner,
            },
            SummaryEntry {
                icon: IconName::Thermometer,
                title: "Suhu dan performa",
                summary: format!(
                    "{temperature} · RAM {}",
                    format::percent(self.performance.ram_ratio())
                ),
                status: statuses[3],
                status_text: Self::status_text(statuses[3]),
                route: Route::Performance,
            },
            SummaryEntry {
                icon: IconName::Monitor,
                title: "Perangkat",
                summary: format!("{detected} dari {total_devices} perangkat terdeteksi"),
                status: statuses[4],
                status_text: Self::status_text(statuses[4]),
                route: Route::Devices,
            },
            SummaryEntry {
                icon: IconName::Info,
                title: "Info Sistem",
                summary: format!("{} · Basis {}", self.system.name, self.system.ubuntu_base),
                status: statuses[5],
                status_text: Self::status_text(statuses[5]),
                route: Route::SystemInfo,
            },
        ]
    }

    fn overview_card(
        &self,
        score: f32,
        all_safe: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let pending = self.updates.len();

        AppCard::new().child(
            div()
                .flex()
                .items_center()
                .gap(space::xl())
                .child(HealthRing::new(score).loading(self.checking))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .gap(space::md())
                        .child(
                            div()
                                .text_size(font_size::xl())
                                .font_weight(font_weight::semibold())
                                .child(if all_safe {
                                    "Semua sistem siap kerja".to_string()
                                } else {
                                    "Beberapa hal perlu perhatian".to_string()
                                }),
                        )
                        .child(div().text_color(cx.theme().muted_foreground).child(format!(
                            "Kesehatan sistem {score:.0}% · diperiksa {}",
                            if self.checking {
                                "sekarang"
                            } else {
                                "baru saja"
                            }
                        )))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(space::sm())
                                .when(pending > 0 && !all_safe, |this| {
                                    this.child(
                                        AppButton::new(
                                            "install-from-home",
                                            format!("Pasang {pending} update"),
                                        )
                                        .variant(AppButtonVariant::Primary)
                                        .icon(IconName::Download)
                                        .on_click(
                                            |_, window, cx| {
                                                Router::navigate(Route::Update, cx);
                                                window.set_window_title(Route::Update.title());
                                            },
                                        ),
                                    )
                                })
                                .child(
                                    AppButton::new("recheck-home", "Periksa ulang")
                                        .variant(AppButtonVariant::Ghost)
                                        .icon(IconName::RefreshCw)
                                        .disabled(self.checking)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.start_check(cx);
                                        })),
                                ),
                        ),
                ),
        )
    }
}

struct SummaryEntry {
    icon: IconName,
    title: &'static str,
    summary: String,
    status: Status,
    status_text: &'static str,
    route: Route,
}

impl Render for HomePage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let statuses = self.statuses();
        let score = health::score(statuses);
        let all_safe = statuses.iter().all(|status| status.is_healthy());
        let entries = self.entries(statuses);
        let loading = self.checking;

        div()
            .flex()
            .flex_col()
            .gap(space::lg())
            .child(
                PageHeader::new("BERANDA", "Beranda")
                    .subtitle("Gambaran kondisi komputer dalam sekali lihat."),
            )
            .child(self.overview_card(score, all_safe, cx))
            .child(
                div()
                    .grid()
                    .grid_cols(3)
                    .gap(space::lg())
                    .children(entries.into_iter().map(|entry| {
                        let SummaryEntry {
                            icon,
                            title,
                            summary,
                            status,
                            status_text,
                            route,
                        } = entry;

                        SummaryCard::new(format!("summary-{}", route.key()), title, icon)
                            .summary(summary)
                            .status(status, status_text)
                            .loading(loading)
                            .on_click(move |_, window, cx| {
                                Router::navigate(route, cx);
                                window.set_window_title(route.title());
                            })
                    })),
            )
    }
}
