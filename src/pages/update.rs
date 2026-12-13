mod add_repository_dialog;
mod manage_repository_dialog;

use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{ActiveTheme, Icon, WindowExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{div, Context, Window};

use crate::components::ui::button::{AppButton, AppButtonVariant};
use crate::components::ui::card::AppCard;
use crate::components::ui::page_header::PageHeader;
use crate::components::ui::source_tag::SourceTag;
use crate::format;
use crate::theme::tokens::{font_weight, radius, size, space};
use crate::types::repository::{self, Repository};
use crate::types::update::{self, UpdateFilter, UpdateItem, UpdateKind};

use self::add_repository_dialog::AddRepositoryDialog;
use self::manage_repository_dialog::ManageRepositoryDialog;

pub struct UpdatePage {
    updates: Vec<UpdateItem>,
    repositories: Vec<Repository>,
    filter: UpdateFilter,
    restart_required: bool,
}

impl UpdatePage {
    pub fn new(_window: &mut Window, _cx: &mut Context<Self>) -> Self {
        Self {
            updates: update::sample(),
            repositories: repository::sample(),
            filter: UpdateFilter::All,
            restart_required: false,
        }
    }

    fn security_count(&self) -> usize {
        self.updates
            .iter()
            .filter(|item| item.kind == UpdateKind::Security)
            .count()
    }

    fn source_count(&self, filter: UpdateFilter) -> usize {
        self.updates
            .iter()
            .filter(|item| filter.matches(item.source))
            .count()
    }

    fn selected(&self) -> Vec<&UpdateItem> {
        self.updates.iter().filter(|item| item.selected).collect()
    }

    fn filter_button(&self, filter: UpdateFilter, cx: &mut Context<Self>) -> AppButton {
        let count = self.source_count(filter);
        let variant = if self.filter == filter {
            AppButtonVariant::Primary
        } else {
            AppButtonVariant::Ghost
        };

        AppButton::new(
            format!("filter-{}", filter.label()),
            format!("{} {count}", filter.label()),
        )
        .variant(variant)
        .on_click(cx.listener(move |this, _, _, cx| {
            this.filter = filter;
            cx.notify();
        }))
    }

    fn open_add_repository(window: &mut Window, cx: &mut Context<Self>) {
        let state = cx.new(|cx| AddRepositoryDialog::new(window, cx));
        let page = cx.entity();

        window.open_dialog(cx, move |dialog, _, _| {
            let state_for_add = state.clone();
            let page_for_add = page.clone();

            dialog
                .title("Tambah repositori")
                .w(size::dialog_md())
                .child(state.clone())
                .footer(
                    div()
                        .flex()
                        .justify_end()
                        .gap(space::sm())
                        .child(
                            Button::new("cancel-add-repository")
                                .label("Batal")
                                .on_click(|_, window, cx| window.close_dialog(cx)),
                        )
                        .child(
                            Button::new("confirm-add-repository")
                                .primary()
                                .label("Tambah repositori")
                                .on_click(move |_, window, cx| {
                                    let valid =
                                        state_for_add.update(cx, AddRepositoryDialog::validate);
                                    if !valid {
                                        return;
                                    }

                                    let repository = state_for_add.read(cx).repository(cx);
                                    let refresh = state_for_add.read(cx).refresh_after_add();
                                    page_for_add.update(cx, |this, cx| {
                                        this.repositories.push(repository);
                                        cx.notify();
                                    });
                                    if refresh {
                                        window.push_notification("Daftar paket diperbarui.", cx);
                                    }
                                    window.close_dialog(cx);
                                }),
                        ),
                )
        });
    }

    fn open_manage_repositories(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let state = cx.new(|_| ManageRepositoryDialog::new(self.repositories.clone()));
        let page = cx.entity();

        window.open_dialog(cx, move |dialog, _, _| {
            let state_for_save = state.clone();
            let page_for_save = page.clone();

            dialog
                .title("Kelola repositori")
                .w(size::dialog_lg())
                .child(state.clone())
                .footer(
                    div()
                        .flex()
                        .justify_end()
                        .gap(space::sm())
                        .child(
                            Button::new("cancel-manage-repositories")
                                .label("Batal")
                                .on_click(|_, window, cx| window.close_dialog(cx)),
                        )
                        .child(
                            Button::new("save-manage-repositories")
                                .primary()
                                .label("Simpan perubahan")
                                .on_click(move |_, window, cx| {
                                    let repositories =
                                        state_for_save.read(cx).repositories().to_vec();
                                    page_for_save.update(cx, |this, cx| {
                                        this.repositories = repositories;
                                        cx.notify();
                                    });
                                    window.close_dialog(cx);
                                }),
                        ),
                )
        });
    }

    fn repository_actions(cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap(space::sm())
            .child(
                AppButton::new("add-repository", "Tambah repositori")
                    .variant(AppButtonVariant::Outline)
                    .icon(IconName::Plus)
                    .on_click(cx.listener(|_, _, window, cx| {
                        UpdatePage::open_add_repository(window, cx);
                    })),
            )
            .child(
                AppButton::new("manage-repositories", "Kelola repositori")
                    .variant(AppButtonVariant::Outline)
                    .icon(IconName::Settings)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_manage_repositories(window, cx);
                    })),
            )
    }

    fn filters(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(space::sm())
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(space::xs())
                    .child(self.filter_button(UpdateFilter::All, cx))
                    .child(self.filter_button(UpdateFilter::Apt, cx))
                    .child(self.filter_button(UpdateFilter::Flatpak, cx)),
            )
            .child(
                AppButton::new("check-now", "Periksa sekarang")
                    .variant(AppButtonVariant::Ghost)
                    .icon(IconName::RefreshCw)
                    .on_click(cx.listener(|_, _, window, cx| {
                        window.push_notification("Daftar update sudah diperiksa.", cx);
                    })),
            )
    }

    fn updates_table(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let filter = self.filter;
        let visible: Vec<usize> = self
            .updates
            .iter()
            .enumerate()
            .filter(|(_, item)| filter.matches(item.source))
            .map(|(index, _)| index)
            .collect();
        let all_selected =
            !visible.is_empty() && visible.iter().all(|index| self.updates[*index].selected);
        let any_selected = visible.iter().any(|index| self.updates[*index].selected);

        Table::new()
            .child(
                TableHeader::new().child(
                    TableRow::new()
                        .child(
                            TableHead::new().child(
                                Checkbox::new("select-all")
                                    .accessibility_label("Pilih semua update")
                                    .checked(all_selected)
                                    .indeterminate(any_selected && !all_selected)
                                    .on_change(cx.listener(move |this, checked, _, cx| {
                                        for item in this
                                            .updates
                                            .iter_mut()
                                            .filter(|item| filter.matches(item.source))
                                        {
                                            item.selected = *checked;
                                        }
                                        cx.notify();
                                    })),
                            ),
                        )
                        .child(TableHead::new().child("Paket"))
                        .child(TableHead::new().child("Versi"))
                        .child(TableHead::new().child("Sumber"))
                        .child(TableHead::new().child("Jenis"))
                        .child(TableHead::new().child("Ukuran"))
                        .child(TableHead::new().child("Waktu")),
                ),
            )
            .child(TableBody::new().children(visible.into_iter().map(|index| {
                let item = &self.updates[index];
                let select_id = format!("update-select-{index}");

                TableRow::new()
                    .child(
                        TableCell::new().child(
                            Checkbox::new(select_id)
                                .accessibility_label(format!("Pilih {}", item.package))
                                .checked(item.selected)
                                .on_change(cx.listener(move |this, checked, _, cx| {
                                    this.updates[index].selected = *checked;
                                    cx.notify();
                                })),
                        ),
                    )
                    .child(TableCell::new().child(item.package.clone()))
                    .child(TableCell::new().child(item.version.clone()))
                    .child(TableCell::new().child(SourceTag::new(item.source)))
                    .child(TableCell::new().child(match item.kind {
                        UpdateKind::Security => Tag::danger().child(item.kind.label()),
                        UpdateKind::Normal => Tag::secondary().child(item.kind.label()),
                    }))
                    .child(TableCell::new().child(format::size(item.size_mb)))
                    .child(TableCell::new().child(format::duration(item.estimated_seconds())))
            })))
    }

    fn selection_summary(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let selected = self.selected();
        let count = selected.len();
        let size_mb: f32 = selected.iter().map(|item| item.size_mb).sum();
        let seconds: u64 = selected.iter().map(|item| item.estimated_seconds()).sum();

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
                        .child(
                            div()
                                .font_weight(font_weight::medium())
                                .child(format!("{count} dipilih · {}", format::size(size_mb))),
                        )
                        .child(
                            div()
                                .text_color(cx.theme().muted_foreground)
                                .child(format!("Perkiraan {}", format::duration(seconds))),
                        ),
                )
                .child(
                    AppButton::new("install-selected", "Pasang yang dipilih")
                        .variant(AppButtonVariant::Primary)
                        .icon(IconName::Download)
                        .disabled(count == 0)
                        .on_click(cx.listener(|this, _, window, cx| {
                            let installed =
                                this.updates.iter().filter(|item| item.selected).count();
                            this.updates.retain(|item| !item.selected);
                            this.restart_required = installed > 0;
                            window.push_notification(
                                format!(
                                    "{installed} update dipasang. Mulai ulang untuk menyelesaikan."
                                ),
                                cx,
                            );
                            cx.notify();
                        })),
                ),
        )
    }
}

impl Render for UpdatePage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let security = self.security_count();
        let count = self.updates.len();

        div()
            .flex()
            .flex_col()
            .gap(space::lg())
            .child(
                PageHeader::new(
                    "UPDATE",
                    if count == 0 {
                        "Semua update terpasang".to_string()
                    } else {
                        format!("{count} update tertunda")
                    },
                )
                .subtitle(if security == 0 {
                    "Tidak ada update keamanan tertunda. Update otomatis aktif.".to_string()
                } else {
                    format!("{security} di antaranya update keamanan. Update otomatis aktif.")
                })
                .actions(Self::repository_actions(cx)),
            )
            .when(self.restart_required, |this| {
                this.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(space::sm())
                        .p(space::md())
                        .rounded(radius::md())
                        .bg(cx.theme().warning.opacity(0.12))
                        .text_color(cx.theme().warning)
                        .child(Icon::new(IconName::TriangleAlert))
                        .child("Komputer perlu dimulai ulang untuk menyelesaikan update."),
                )
            })
            .child(self.filters(cx))
            .when(count == 0, |this| {
                this.child(
                    AppCard::new()
                        .title("Tidak ada update")
                        .description("Sistem dan aplikasi sudah menggunakan versi terbaru."),
                )
            })
            .when(count > 0, |this| {
                this.child(self.updates_table(cx))
                    .child(self.selection_summary(cx))
            })
    }
}
