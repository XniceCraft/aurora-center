use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::{ActiveTheme, Icon, WindowExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, Subscription, Window, div};

use crate::components::ui::button::{AppButton, AppButtonVariant};
use crate::components::ui::card::AppCard;
use crate::components::ui::disk_bar::DiskBar;
use crate::components::ui::page_header::PageHeader;
use crate::components::ui::status::{Status, StatusLabel};
use crate::format;
use crate::providers::app_state::{AppState, LoadState, MutationState};
use crate::theme::tokens::{font_size, font_weight, radius, size, space};
use crate::types::disk::{CleanableCategory, CleanupKind, DiskReport};

pub struct DiskCleanerPage {
    state: Entity<AppState>,
    selected: Vec<CleanupKind>,
    expanded: Vec<CleanupKind>,
    _subscription: Subscription,
}

impl DiskCleanerPage {
    pub fn new(_window: &mut Window, cx: &mut Context<Self>) -> Self {
        let state = AppState::entity(cx);
        let subscription = cx.observe(&state, |_, _, cx| cx.notify());
        state.update(cx, AppState::refresh_disk);

        Self {
            state,
            selected: vec![
                CleanupKind::UserCache,
                CleanupKind::Thumbnails,
                CleanupKind::Trash,
            ],
            expanded: Vec::new(),
            _subscription: subscription,
        }
    }

    fn scanning(&self, cx: &Context<Self>) -> bool {
        let state = self.state.read(cx);
        state.disk.load == LoadState::Loading || state.mutation == MutationState::Running
    }

    fn selected_total_mb(&self, categories: &[CleanableCategory]) -> f32 {
        CleanableCategory::selected_total_mb(categories, &self.selected)
    }

    fn usage_status_label(status: Status) -> &'static str {
        match status {
            Status::Safe => "Ruang penyimpanan aman",
            Status::Attention => "Sisa ruang menipis",
            Status::Problem => "Penyimpanan hampir penuh",
            Status::Unavailable => "Tidak tersedia di perangkat ini",
        }
    }

    fn toggle(&mut self, kind: CleanupKind, checked: bool) {
        if checked {
            if !self.selected.contains(&kind) {
                self.selected.push(kind);
            }
        } else {
            self.selected.retain(|selected| *selected != kind);
        }
    }
    fn toggle_expanded(&mut self, kind: CleanupKind) {
        if let Some(position) = self.expanded.iter().position(|expanded| *expanded == kind) {
            self.expanded.remove(position);
        } else {
            self.expanded.push(kind);
        }
    }

    fn confirm_clean(
        &mut self,
        kinds: Vec<CleanupKind>,
        categories: &[CleanableCategory],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if kinds.is_empty() {
            return;
        }

        let total = categories
            .iter()
            .filter(|category| kinds.contains(&category.kind))
            .map(|category| category.size_mb)
            .sum();

        let state = self.state.clone();
        let names = categories
            .iter()
            .filter(|category| kinds.contains(&category.kind))
            .map(|category| category.name.to_string())
            .collect::<Vec<_>>()
            .join(", ");
        let message = format!(
            "{} akan dihapus permanen: {names}. Dokumen, Unduhan, dan Desktop tidak disentuh.",
            format::size(total)
        );

        window.open_dialog(cx, move |dialog, _, _| {
            let state = state.clone();
            let kinds = kinds.clone();

            dialog
                .title("Bersihkan file sementara?")
                .child(message.clone())
                .footer(
                    div()
                        .flex()
                        .justify_end()
                        .gap(space::sm())
                        .child(
                            Button::new("cancel-clean")
                                .label("Batal")
                                .on_click(|_, window, cx| window.close_dialog(cx)),
                        )
                        .child(
                            Button::new("confirm-clean")
                                .primary()
                                .label("Bersihkan")
                                .on_click(move |_, window, cx| {
                                    state.update(cx, |state, cx| {
                                        state.clean_disk(kinds.clone(), cx);
                                    });
                                    window.close_dialog(cx);
                                }),
                        ),
                )
        });
    }

    fn actions(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let report = self.state.read(cx).disk.value.clone();
        let status = report
            .as_ref()
            .map_or(Status::Unavailable, |report| report.usage.status());
        let disabled = self.scanning(cx);

        div()
            .flex()
            .items_center()
            .gap(space::lg())
            .child(StatusLabel::new(status, Self::usage_status_label(status)))
            .child(
                AppButton::new("rescan-disk", "Pindai ulang")
                    .variant(AppButtonVariant::Ghost)
                    .icon(IconName::RefreshCw)
                    .disabled(disabled)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.update(cx, AppState::refresh_disk);
                    })),
            )
    }

    fn space_card(report: &DiskReport, cx: &Context<Self>) -> impl IntoElement {
        AppCard::new()
            .title("Ruang penyimpanan")
            .child(DiskBar::new(&report.usage))
            .child(div().flex().flex_wrap().gap(space::lg()).children(
                report.usage.segments.iter().map(|segment| {
                    div()
                        .flex()
                        .items_center()
                        .gap(space::xs())
                        .child(
                            div()
                                .size(size::dot())
                                .rounded(radius::full())
                                .bg(segment.kind.color(cx)),
                        )
                        .child(div().text_color(cx.theme().muted_foreground).child(format!(
                            "{} · {}",
                            segment.kind.label(),
                            format::gigabytes(segment.gb)
                        )))
                }),
            ))
    }

    fn section_title(&self, cx: &Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .text_size(font_size::sm())
                    .font_weight(font_weight::semibold())
                    .text_color(cx.theme().muted_foreground)
                    .child("BISA DIBERSIHKAN"),
            )
            .when(self.scanning(cx), |this| {
                this.child(
                    div()
                        .text_color(cx.theme().muted_foreground)
                        .child("Memindai..."),
                )
            })
    }

    fn category_cards(
        &self,
        categories: &[CleanableCategory],
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap(space::sm())
            .children(categories.iter().enumerate().map(|(index, category)| {
                let id = format!("clean-category-{index}");
                let toggle_id = format!("toggle-category-{index}");
                let kind = category.kind;
                let checked = self.selected.contains(&kind);
                let expanded = self.expanded.contains(&kind);

                AppCard::new()
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(space::md())
                            .child(
                                Checkbox::new(id)
                                    .checked(checked)
                                    .accessibility_label(category.name.clone())
                                    .on_change(cx.listener(move |this, checked, _, cx| {
                                        this.toggle(kind, *checked);
                                        cx.notify();
                                    })),
                            )
                            .child(
                                div()
                                    .id(toggle_id)
                                    .flex()
                                    .flex_1()
                                    .min_w_0()
                                    .items_center()
                                    .justify_between()
                                    .gap(space::md())
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.toggle_expanded(kind);
                                        cx.notify();
                                    }))
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .flex_1()
                                            .min_w_0()
                                            .gap(space::xxs())
                                            .child(
                                                div()
                                                    .font_weight(font_weight::medium())
                                                    .child(category.name.clone()),
                                            )
                                            .child(
                                                div()
                                                    .text_color(cx.theme().muted_foreground)
                                                    .child(category.description.clone()),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(space::sm())
                                            .child(
                                                div()
                                                    .font_weight(font_weight::medium())
                                                    .child(format::size(category.size_mb)),
                                            )
                                            .child(
                                                Icon::new(if expanded {
                                                    IconName::ChevronUp
                                                } else {
                                                    IconName::ChevronDown
                                                })
                                                .text_color(cx.theme().muted_foreground),
                                            ),
                                    ),
                            )
                            .when(checked, |this| {
                                this.child(
                                    AppButton::new(format!("clean-kind-{index}"), "Hapus")
                                        .variant(AppButtonVariant::Ghost)
                                        .icon(IconName::Trash)
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            let categories = this
                                                .state
                                                .read(cx)
                                                .disk
                                                .value
                                                .as_ref()
                                                .map_or_default(|report| report.cleanable.clone());
                                            this.confirm_clean(vec![kind], &categories, window, cx);
                                        })),
                                )
                            }),
                    )
                    .when(expanded, |this| {
                        this.child(Self::category_items(category, cx))
                    })
            }))
    }

    fn category_items(category: &CleanableCategory, cx: &Context<Self>) -> impl IntoElement {
        let remaining = category.item_count.saturating_sub(category.items.len());
        div()
            .flex()
            .flex_col()
            .gap(space::xs())
            .border_t_1()
            .border_color(cx.theme().border)
            .pt(space::sm())
            .when(category.items.is_empty(), |this| {
                this.child(
                    div()
                        .text_color(cx.theme().muted_foreground)
                        .child("Tidak ada berkas yang bisa ditampilkan."),
                )
            })
            .children(category.items.iter().map(|item| {
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(space::md())
                    .child(div().min_w_0().child(item.name.clone()))
                    .child(
                        div()
                            .text_color(cx.theme().muted_foreground)
                            .child(format::size(item.size_mb)),
                    )
            }))
            .when(remaining > 0, |this| {
                this.child(
                    div()
                        .text_size(font_size::sm())
                        .text_color(cx.theme().muted_foreground)
                        .child(format!("dan {remaining} berkas lain")),
                )
            })
    }

    fn footer_bar(
        &self,
        categories: &[CleanableCategory],
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let total = self.selected_total_mb(categories);
        let disabled = total <= 0.0 || self.scanning(cx);

        AppCard::new().child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(space::lg())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(space::sm())
                        .text_color(cx.theme().muted_foreground)
                        .child(Icon::new(IconName::Shield))
                        .child("Dokumen, Unduhan, dan Desktop tidak pernah disentuh."),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(space::md())
                        .child(
                            div()
                                .font_weight(font_weight::medium())
                                .child(format!("{} dipilih", format::size(total))),
                        )
                        .child(
                            AppButton::new("clean-selected", "Hapus yang dipilih")
                                .variant(AppButtonVariant::Primary)
                                .disabled(disabled)
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    let categories = this
                                        .state
                                        .read(cx)
                                        .disk
                                        .value
                                        .as_ref()
                                        .map_or_default(|report| report.cleanable.clone());
                                    let kinds = categories
                                        .iter()
                                        .filter(|category| this.selected.contains(&category.kind))
                                        .map(|category| category.kind)
                                        .collect();
                                    this.confirm_clean(kinds, &categories, window, cx);
                                })),
                        ),
                ),
        )
    }
}

impl Render for DiskCleanerPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let report = self.state.read(cx).disk.value.clone();

        div()
            .flex()
            .flex_col()
            .gap(space::lg())
            .when_some(report, |this, report| {
                let categories = report.cleanable.clone();
                let header = PageHeader::new(
                    "PEMBERSIH DISK",
                    format!("{} terpakai", format::gigabytes(report.usage.used_gb)),
                )
                .subtitle(format!(
                    "dari {} · sisa {}",
                    format::gigabytes(report.usage.total_gb),
                    format::gigabytes(report.usage.free_gb())
                ))
                .actions(self.actions(cx));

                this.child(header)
                    .child(Self::space_card(&report, cx))
                    .child(self.section_title(cx))
                    .child(self.category_cards(&categories, cx))
                    .child(self.footer_bar(&categories, cx))
            })
            .when(self.state.read(cx).disk.value.is_none(), |this| {
                this.child(
                    PageHeader::new("PEMBERSIH DISK", "Penyimpanan tidak tersedia")
                        .subtitle("Data penyimpanan tidak bisa dibaca di perangkat ini.")
                        .actions(self.actions(cx)),
                )
            })
    }
}
