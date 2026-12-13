use gpui_kit::assets::IconName;
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::radio::{Radio, RadioGroup};
use gpui_kit::component::{ActiveTheme, Icon};
use gpui_kit::prelude::*;
use gpui_kit::{div, App, Context, Entity, PathPromptOptions, SharedString, Window};

use crate::components::ui::button::{AppButton, AppButtonVariant};
use crate::theme::tokens::{font_weight, radius, space};
use crate::types::repository::{Repository, RepositoryKind};
use crate::validators;

pub struct AddRepositoryDialog {
    kind_index: usize,
    address: Entity<InputState>,
    signing_key: Entity<InputState>,
    refresh_after_add: bool,
    error: Option<SharedString>,
}

impl AddRepositoryDialog {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let address =
            cx.new(|cx| InputState::new(window, cx).placeholder("ppa:nama-pengguna/nama-ppa"));
        let signing_key =
            cx.new(|cx| InputState::new(window, cx).placeholder("URL kunci atau isi kunci GPG"));

        Self {
            kind_index: 0,
            address,
            signing_key,
            refresh_after_add: true,
            error: None,
        }
    }

    pub fn validate(&mut self, cx: &mut Context<Self>) -> bool {
        let address = self.address.read(cx).value();
        let error = validators::repository::validate(self.kind_index, address.as_str()).err();

        self.error = error.map(Into::into);
        cx.notify();
        self.error.is_none()
    }

    pub fn repository(&self, cx: &App) -> Repository {
        let address = self.address.read(cx).value().trim().to_string();
        let name = match address.strip_prefix("ppa:") {
            Some(name) => name.to_string(),
            None => address.clone(),
        };

        Repository {
            name: name.into(),
            address: address.into(),
            kind: RepositoryKind::Apt,
            enabled: true,
            system: false,
        }
    }

    pub fn refresh_after_add(&self) -> bool {
        self.refresh_after_add
    }

    fn pick_signing_key(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let signing_key = self.signing_key.clone();
        let receiver = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Pilih berkas kunci GPG".into()),
        });

        cx.spawn_in(window, async move |_this, cx| {
            let Ok(Ok(Some(paths))) = receiver.await else {
                return;
            };
            let Some(path) = paths.first() else {
                return;
            };
            _ = signing_key.update_in(cx, |state, window, cx| {
                state.set_value(path.display().to_string(), window, cx);
            });
        })
        .detach();
    }
}

fn field(cx: &App, label: &'static str, control: impl IntoElement) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(space::xs())
        .child(div().text_color(cx.theme().muted_foreground).child(label))
        .child(control)
}

impl Render for AddRepositoryDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let placeholder_hint = match self.kind_index {
            0 => "Contoh: ppa:nama-pengguna/nama-ppa",
            _ => "Contoh: deb http://arsip.contoh/ubuntu noble main",
        };

        div()
            .flex()
            .flex_col()
            .gap(space::lg())
            .child(field(
                cx,
                "Tipe repositori",
                RadioGroup::horizontal("repository-kind")
                    .selected_index(Some(self.kind_index))
                    .child(Radio::new("ppa").label("PPA"))
                    .child(Radio::new("apt-line").label("Baris apt"))
                    .on_click(cx.listener(|this, index, _, cx| {
                        this.kind_index = *index;
                        cx.notify();
                    })),
            ))
            .child(field(
                cx,
                "Alamat repositori",
                div()
                    .flex()
                    .flex_col()
                    .gap(space::xs())
                    .child(Input::new(&self.address))
                    .child(
                        div()
                            .text_color(cx.theme().muted_foreground)
                            .child(placeholder_hint),
                    ),
            ))
            .child(field(
                cx,
                "Kunci penandatangan (GPG)",
                div()
                    .flex()
                    .items_center()
                    .gap(space::sm())
                    .child(div().flex_1().child(Input::new(&self.signing_key)))
                    .child(
                        AppButton::new("pick-signing-key", "Pilih berkas")
                            .variant(AppButtonVariant::Outline)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.pick_signing_key(window, cx);
                            })),
                    ),
            ))
            .child(
                Checkbox::new("refresh-after-add")
                    .label("Perbarui daftar paket setelah ditambahkan")
                    .checked(self.refresh_after_add)
                    .on_change(cx.listener(|this, checked, _, cx| {
                        this.refresh_after_add = *checked;
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .flex()
                    .gap(space::sm())
                    .p(space::md())
                    .rounded(radius::md())
                    .bg(cx.theme().warning.opacity(0.12))
                    .text_color(cx.theme().warning)
                    .child(Icon::new(IconName::TriangleAlert))
                    .child(div().font_weight(font_weight::medium()).child(
                        "Repositori pihak ketiga dapat memengaruhi keamanan sistem. \
                                 Tambahkan hanya dari sumber tepercaya.",
                    )),
            )
            .when_some(self.error.clone(), |this, error| {
                this.child(div().text_color(cx.theme().danger).child(error))
            })
    }
}
