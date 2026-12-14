use gpui_kit::component::ActiveTheme;
use gpui_kit::component::progress::ProgressCircle;
use gpui_kit::prelude::*;
use gpui_kit::{App, Window, div};

use crate::theme::tokens::{font_size, font_weight, size, space};

#[derive(IntoElement)]
pub struct HealthRing {
    value: f32,
    loading: bool,
}

impl HealthRing {
    pub fn new(value: f32) -> Self {
        Self {
            value,
            loading: false,
        }
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }
}

impl RenderOnce for HealthRing {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = if self.loading {
            cx.theme().muted_foreground
        } else if self.value >= 85.0 {
            cx.theme().success
        } else if self.value >= 60.0 {
            cx.theme().warning
        } else {
            cx.theme().danger
        };

        ProgressCircle::new("health-ring")
            .value(self.value)
            .loading(self.loading)
            .size(size::health_ring())
            .color(color)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(space::xxs())
                    .size_full()
                    .child(
                        div()
                            .text_size(font_size::display())
                            .font_weight(font_weight::medium())
                            .text_color(cx.theme().foreground)
                            .child(if self.loading {
                                "--".to_string()
                            } else {
                                format!("{:.0}%", self.value)
                            }),
                    )
                    .child(
                        div()
                            .text_size(font_size::sm())
                            .text_color(cx.theme().muted_foreground)
                            .child("Kesehatan sistem"),
                    ),
            )
    }
}
