use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{App, SharedString, Window, div};

use crate::theme::tokens::{font_weight, space};
use crate::types::system::UNAVAILABLE;

#[derive(IntoElement)]
pub struct KvRow {
    label: SharedString,
    value: Option<SharedString>,
}

impl KvRow {
    pub fn new(label: impl Into<SharedString>, value: Option<SharedString>) -> Self {
        Self {
            label: label.into(),
            value,
        }
    }
}

impl RenderOnce for KvRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(space::lg())
            .py(space::sm())
            .border_b_1()
            .border_color(cx.theme().border)
            .child(
                div()
                    .text_color(cx.theme().muted_foreground)
                    .child(self.label),
            )
            .child(
                div()
                    .font_weight(font_weight::medium())
                    .min_w_0()
                    .text_color(cx.theme().foreground)
                    .child(self.value.unwrap_or_else(|| UNAVAILABLE.into())),
            )
    }
}
