use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, SharedString, Window, div};

use crate::theme::tokens::{font_size, font_weight, space};

#[derive(IntoElement)]
pub struct PageHeader {
    eyebrow: SharedString,
    title: SharedString,
    subtitle: Option<SharedString>,
    actions: Option<AnyElement>,
}

impl PageHeader {
    pub fn new(eyebrow: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            eyebrow: eyebrow.into(),
            title: title.into(),
            subtitle: None,
            actions: None,
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn actions(mut self, actions: impl IntoElement) -> Self {
        self.actions = Some(actions.into_any_element());
        self
    }
}

impl RenderOnce for PageHeader {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .flex_wrap()
            .items_start()
            .justify_between()
            .gap(space::lg())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .gap(space::xs())
                    .child(
                        div()
                            .text_size(font_size::sm())
                            .font_weight(font_weight::medium())
                            .text_color(cx.theme().primary)
                            .child(self.eyebrow),
                    )
                    .child(
                        div()
                            .text_size(font_size::display())
                            .font_weight(font_weight::medium())
                            .text_color(cx.theme().foreground)
                            .child(self.title),
                    )
                    .when_some(self.subtitle, |this, subtitle| {
                        this.child(
                            div()
                                .text_size(font_size::sm())
                                .text_color(cx.theme().muted_foreground)
                                .child(subtitle),
                        )
                    }),
            )
            .when_some(self.actions, gpui_kit::ParentElement::child)
    }
}
