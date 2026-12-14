use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, Subscription, Window, div};

use crate::components::ui::button::{AppButton, AppButtonVariant};
use crate::components::ui::card::AppCard;
use crate::components::ui::grid::AppGrid;
use crate::components::ui::health_ring::HealthRing;
use crate::components::ui::page_header::PageHeader;
use crate::components::ui::summary_card::SummaryCard;
use crate::format;
use crate::health;
use crate::providers::app_state::AppState;
use crate::providers::router::Router;
use crate::routes::Route;
use crate::theme::tokens::{font_size, font_weight, space};
use crate::types::device;
use crate::types::performance::PerformanceSnapshot;
use crate::types::security::SecuritySettings;
use crate::types::status::Status;

pub struct HomePage {
    state: Entity<AppState>,
    _subscription: Subscription,
}

struct SummaryEntry {
    icon: IconName,
    title: &'static str,
    summary: String,
    status: Status,
    status_text: &'static str,
    route: Route,
}

impl HomePage {
    pub fn new(_window: &mut Window, cx: &mut Context<Self>) -> Self {
        let state = AppState::entity(cx);
        let subscription = cx.observe(&state, |_, _, cx| cx.notify());
        state.update(cx, AppState::refresh_all);

        Self {
            state,
            _subscription: subscription,
        }
    }

    fn statuses(state: &AppState) -> [Status; 5] {
        let security = match state.security.value {
            None => Status::Unavailable,
            Some(settings) if settings.all_enabled() => Status::Safe,
            Some(_) => Status::Attention,
        };
        let disk = state
            .disk
            .value
            .as_ref()
            .map_or(Status::Unavailable, |report| report.usage.status());
        let performance = state
            .performance
            .value
            .as_ref()
            .map_or(Status::Unavailable, PerformanceSnapshot::overall_status);
        let devices = state
            .devices
            .value
            .as_deref()
            .map_or(Status::Unavailable, device::overall_status);
        let system = if state.system.value.is_some() {
            Status::Safe
        } else {
            Status::Unavailable
        };

        [security, disk, performance, devices, system]
    }

    fn entries(state: &AppState, statuses: [Status; 5]) -> [SummaryEntry; 5] {
        let security = state.security.value.map_or_else(
            || "Data keamanan tidak tersedia".to_string(),
            |settings| {
                format!(
                    "{} dari {} perlindungan aktif",
                    settings.enabled_count(),
                    SecuritySettings::TOTAL
                )
            },
        );
        let disk = state.disk.value.as_ref().map_or_else(
            || "Data penyimpanan tidak tersedia".to_string(),
            |report| {
                format!(
                    "{} tersedia dari {}",
                    format::gigabytes(report.usage.free_gb()),
                    format::gigabytes(report.usage.total_gb)
                )
            },
        );
        let performance = state.performance.value.as_ref().map_or_else(
            || "Data performa tidak tersedia".to_string(),
            |snapshot| {
                let temperature = snapshot.hottest_temp().map_or_else(
                    || "Suhu tidak tersedia".to_string(),
                    |temp| format!("{temp:.0}°C"),
                );
                format!(
                    "{temperature} · RAM {}",
                    format::percent(snapshot.ram_ratio())
                )
            },
        );
        let devices = state.devices.value.as_ref().map_or_else(
            || "Data perangkat tidak tersedia".to_string(),
            |devices| {
                format!(
                    "{} dari {} perangkat terdeteksi",
                    device::detected_count(devices),
                    devices.len()
                )
            },
        );
        let system = state.system.value.as_ref().map_or_else(
            || "Info sistem tidak tersedia".to_string(),
            |info| format!("{} · Basis {}", info.name, info.ubuntu_base),
        );

        [
            SummaryEntry {
                icon: IconName::Shield,
                title: "Keamanan",
                summary: security,
                status: statuses[0],
                status_text: statuses[0].label(),
                route: Route::Security,
            },
            SummaryEntry {
                icon: IconName::Database,
                title: "Penyimpanan",
                summary: disk,
                status: statuses[1],
                status_text: statuses[1].label(),
                route: Route::DiskCleaner,
            },
            SummaryEntry {
                icon: IconName::Thermometer,
                title: "Suhu dan performa",
                summary: performance,
                status: statuses[2],
                status_text: statuses[2].label(),
                route: Route::Performance,
            },
            SummaryEntry {
                icon: IconName::Monitor,
                title: "Perangkat",
                summary: devices,
                status: statuses[3],
                status_text: statuses[3].label(),
                route: Route::Devices,
            },
            SummaryEntry {
                icon: IconName::Info,
                title: "Info Sistem",
                summary: system,
                status: statuses[4],
                status_text: statuses[4].label(),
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
        let loading = self.state.read(cx).is_loading();

        AppCard::new().child(
            div()
                .flex()
                .items_center()
                .gap(space::xl())
                .child(HealthRing::new(score).loading(loading))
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
                            "Kesehatan sistem {score:.0}% · {}",
                            if loading {
                                "sedang diperiksa"
                            } else {
                                "diperiksa baru saja"
                            }
                        )))
                        .child(
                            AppButton::new("recheck-home", "Periksa ulang")
                                .variant(AppButtonVariant::Ghost)
                                .icon(IconName::RefreshCw)
                                .disabled(loading)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.state.update(cx, AppState::refresh_all);
                                })),
                        ),
                ),
        )
    }
}

impl Render for HomePage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (statuses, entries, loading) = {
            let state = self.state.read(cx);
            let statuses = Self::statuses(state);
            (statuses, Self::entries(state, statuses), state.is_loading())
        };
        let score = health::score(statuses);
        let all_safe = statuses.iter().all(|status| status.is_healthy());

        div()
            .flex()
            .flex_col()
            .gap(space::lg())
            .child(
                PageHeader::new("BERANDA", "Beranda")
                    .subtitle("Gambaran kondisi komputer dalam sekali lihat."),
            )
            .child(self.overview_card(score, all_safe, cx))
            .child(AppGrid::new(3).children(entries.into_iter().map(|entry| {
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
            })))
    }
}
