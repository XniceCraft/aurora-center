use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{div, AnyElement, App, SharedString, Window};

use crate::theme::tokens::{font_weight, radius, space};

#[derive(IntoElement)]
pub struct AppCard {
    title: Option<SharedString>,
    description: Option<SharedString>,
    children: Vec<AnyElement>,
}

impl AppCard {
    pub fn new() -> Self {
        Self {
            title: None,
            description: None,
            children: Vec::new(),
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.children
            .extend(children.into_iter().map(IntoElement::into_any_element));
        self
    }
}

impl Default for AppCard {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for AppCard {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            title,
            description,
            children,
        } = self;

        div()
            .flex()
            .flex_col()
            .gap(space::md())
            .p(space::xl())
            .rounded(radius::lg())
            .border_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().group_box)
            .when_some(title, |this, title| {
                this.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(space::xxs())
                        .child(
                            div()
                                .font_weight(font_weight::semibold())
                                .text_color(cx.theme().foreground)
                                .child(title),
                        )
                        .when_some(description, |this, description| {
                            this.child(
                                div()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(description),
                            )
                        }),
                )
            })
            .children(children)
    }
}
