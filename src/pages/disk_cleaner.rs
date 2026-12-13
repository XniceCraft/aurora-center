use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::{ActiveTheme, Icon, WindowExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{div, Context, Window};

use crate::components::ui::button::{AppButton, AppButtonVariant};
use crate::components::ui::card::AppCard;
use crate::components::ui::disk_bar::DiskBar;
use crate::components::ui::page_header::PageHeader;
use crate::components::ui::status::{Status, StatusLabel};
use crate::format;
use crate::theme::tokens::{font_size, font_weight, radius, size, space};
use crate::types::disk::{self, CleanableCategory, DiskUsage, SegmentKind};

pub struct DiskCleanerPage {
    usage: DiskUsage,
    categories: Vec<CleanableCategory>,
    scanning: bool,
}

impl DiskCleanerPage {
    pub fn new(_window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut page = Self {
            usage: disk::usage_sample(),
            categories: disk::cleanable_sample(),
            scanning: false,
        };
        page.start_scan(cx);
        page
    }

    fn start_scan(&mut self, cx: &mut Context<Self>) {
        if self.scanning {
            return;
        }

        self.scanning = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(600))
                .await;
            _ = this.update(cx, |page, cx| {
                page.scanning = false;
                cx.notify();
            });
        })
        .detach();
    }

    fn selected_total_mb(&self) -> f32 {
        self.categories
            .iter()
            .filter(|category| category.selected)
            .map(|category| category.size_mb)
            .sum()
    }

    fn usage_status(&self) -> Status {
        self.usage.status()
    }

    fn usage_status_label(&self) -> &'static str {
        match self.usage_status() {
            Status::Safe => "Ruang penyimpanan aman",
            Status::Attention => "Sisa ruang menipis",
            Status::Problem => "Penyimpanan hampir penuh",
            Status::Unavailable => "Tidak tersedia di perangkat ini",
        }
    }

    fn confirm_clean(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let total = self.selected_total_mb();
        if total <= 0.0 {
            return;
        }

        let page = cx.entity();
        let names = self
            .categories
            .iter()
            .filter(|category| category.selected)
            .map(|category| category.name.to_string())
            .collect::<Vec<_>>()
            .join(", ");
        let message = format!(
            "{} akan dihapus permanen: {names}. Dokumen, Unduhan, dan Desktop tidak disentuh.",
            format::size(total)
        );

        window.open_dialog(cx, move |dialog, _, _| {
            let page = page.clone();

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
                                    page.update(cx, |this, cx| {
                                        this.clean();
                                        cx.notify();
                                    });
                                    window.push_notification(
                                        format!("{} dibebaskan.", format::size(total)),
                                        cx,
                                    );
                                    window.close_dialog(cx);
                                }),
                        ),
                )
        });
    }

    fn clean(&mut self) {
        let freed_mb: f32 = self
            .categories
            .iter()
            .filter(|category| category.selected)
            .map(|category| category.size_mb)
            .sum();
        let freed_gigabytes = freed_mb / 1024.0;

        self.categories.retain(|category| !category.selected);
        self.usage.used_gb = (self.usage.used_gb - freed_gigabytes).max(0.0);
        if let Some(cache) = self
            .usage
            .segments
            .iter_mut()
            .find(|segment| segment.kind == SegmentKind::Cache)
        {
            cache.gb = (cache.gb - freed_gigabytes).max(0.0);
        }
    }

    fn actions(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap(space::lg())
            .child(StatusLabel::new(
                self.usage_status(),
                self.usage_status_label(),
            ))
            .child(
                AppButton::new("rescan-disk", "Pindai ulang")
                    .variant(AppButtonVariant::Ghost)
                    .icon(IconName::RefreshCw)
                    .disabled(self.scanning)
                    .on_click(cx.listener(|this, _, _, cx| this.start_scan(cx))),
            )
    }

    fn space_card(&self, cx: &mut Context<Self>) -> impl IntoElement {
        AppCard::new()
            .title("Ruang penyimpanan")
            .child(DiskBar::new(&self.usage))
            .child(div().flex().flex_wrap().gap(space::lg()).children(
                self.usage.segments.iter().map(|segment| {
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
            .when(self.scanning, |this| {
                this.child(
                    div()
                        .text_color(cx.theme().muted_foreground)
                        .child("Memindai..."),
                )
            })
    }

    fn category_rows(&self, cx: &mut Context<Self>) -> impl IntoElement {
        AppCard::new().children(self.categories.iter().enumerate().map(|(index, category)| {
            let border = cx.theme().border;
            let id = format!("clean-category-{index}");

            div()
                .flex()
                .items_center()
                .gap(space::md())
                .py(space::md())
                .when(index > 0, |this| this.border_t_1().border_color(border))
                .child(
                    Checkbox::new(id)
                        .checked(category.selected)
                        .accessibility_label(category.name.clone())
                        .on_change(cx.listener(move |this, checked, _, cx| {
                            this.categories[index].selected = *checked;
                            cx.notify();
                        })),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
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
                        .font_weight(font_weight::medium())
                        .child(format::size(category.size_mb)),
                )
        }))
    }

    fn footer_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let total = self.selected_total_mb();

        AppCard::new().child(
            div()
                .flex()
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
                            AppButton::new("clean-selected", "Bersihkan")
                                .variant(AppButtonVariant::Primary)
                                .disabled(total <= 0.0)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.confirm_clean(window, cx);
                                })),
                        ),
                ),
        )
    }
}

impl Render for DiskCleanerPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap(space::lg())
            .child(
                PageHeader::new(
                    "PEMBERSIH DISK",
                    format!("{} terpakai", format::gigabytes(self.usage.used_gb)),
                )
                .subtitle(format!(
                    "dari {} · sisa {}",
                    format::gigabytes(self.usage.total_gb),
                    format::gigabytes(self.usage.free_gb())
                ))
                .actions(self.actions(cx)),
            )
            .child(self.space_card(cx))
            .child(self.section_title(cx))
            .child(self.category_rows(cx))
            .child(self.footer_bar(cx))
    }
}
