use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, Icon};
use gpui_kit::prelude::*;
use gpui_kit::{div, App, Hsla, SharedString, Window};

pub use crate::types::status::Status;

use crate::theme::tokens::{font_size, font_weight, space};

impl Status {
    pub fn color(self, cx: &App) -> Hsla {
        match self {
            Self::Safe => cx.theme().success,
            Self::Attention => cx.theme().warning,
            Self::Problem => cx.theme().danger,
            Self::Unavailable => cx.theme().muted_foreground,
        }
    }

    fn icon(self) -> IconName {
        match self {
            Self::Safe => IconName::CircleCheck,
            Self::Attention => IconName::TriangleAlert,
            Self::Problem => IconName::CircleX,
            Self::Unavailable => IconName::Info,
        }
    }
}

#[derive(IntoElement)]
pub struct StatusLabel {
    status: Status,
    label: SharedString,
}

impl StatusLabel {
    pub fn new(status: Status, label: impl Into<SharedString>) -> Self {
        Self {
            status,
            label: label.into(),
        }
    }
}

impl RenderOnce for StatusLabel {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self.status.color(cx);

        div()
            .flex()
            .items_center()
            .gap(space::xs())
            .text_size(font_size::sm())
            .font_weight(font_weight::medium())
            .text_color(color)
            .child(Icon::new(self.status.icon()).text_color(color))
            .child(self.label)
    }
}
