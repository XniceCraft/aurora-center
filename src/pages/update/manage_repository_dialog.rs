use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::switch::Switch;
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{ActiveTheme, WindowExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{div, Context, Window};

use crate::components::ui::button::{AppButton, AppButtonVariant};
use crate::pages::update::add_repository_dialog::AddRepositoryDialog;
use crate::theme::tokens::{font_weight, space};
use crate::types::repository::Repository;

pub struct ManageRepositoryDialog {
    repositories: Vec<Repository>,
}

impl ManageRepositoryDialog {
    pub fn new(repositories: Vec<Repository>) -> Self {
        Self { repositories }
    }

    pub fn repositories(&self) -> &[Repository] {
        &self.repositories
    }

    fn open_add(window: &mut Window, cx: &mut Context<Self>) {
        let state = cx.new(|cx| AddRepositoryDialog::new(window, cx));
        let manage = cx.entity();

        window.open_dialog(cx, move |dialog, _, _| {
            let state_for_add = state.clone();
            let manage_for_add = manage.clone();

            dialog
                .title("Tambah repositori")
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
                                    manage_for_add.update(cx, |this, cx| {
                                        this.repositories.push(repository);
                                        cx.notify();
                                    });
                                    window.close_dialog(cx);
                                }),
                        ),
                )
        });
    }
}

impl Render for ManageRepositoryDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .child(
                div().flex().flex_col().children(
                    self.repositories
                        .iter()
                        .cloned()
                        .enumerate()
                        .map(|(index, repository)| {
                            let enabled_id = format!("repository-enabled-{index}");
                            let delete_id = format!("repository-delete-{index}");

                            div()
                                .flex()
                                .items_center()
                                .gap(space::md())
                                .py(space::sm())
                                .border_b_1()
                                .border_color(cx.theme().border)
                                .child(
                                    Switch::new(enabled_id)
                                        .checked(repository.enabled)
                                        .accessibility_label(repository.name.clone())
                                        .on_change(cx.listener(move |this, checked, _, cx| {
                                            this.repositories[index].enabled = *checked;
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
                                                .child(repository.name.clone()),
                                        )
                                        .child(
                                            div()
                                                .text_color(cx.theme().muted_foreground)
                                                .child(repository.address.clone()),
                                        ),
                                )
                                .child(Tag::secondary().child(repository.kind.label()))
                                .when(repository.system, |this| {
                                    this.child(Tag::secondary().child("Sistem"))
                                })
                                .child(
                                    AppButton::new(delete_id, "Hapus")
                                        .variant(AppButtonVariant::Danger)
                                        .disabled(!repository.can_delete())
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            if !this.repositories[index].can_delete() {
                                                return;
                                            }
                                            this.repositories.remove(index);
                                            cx.notify();
                                        })),
                                )
                        }),
                ),
            )
            .child(
                div().pt(space::sm()).child(
                    AppButton::new("manage-add-repository", "Tambah repositori")
                        .variant(AppButtonVariant::Ghost)
                        .on_click(cx.listener(|_, _, window, cx| {
                            ManageRepositoryDialog::open_add(window, cx);
                        })),
                ),
            )
    }
}
