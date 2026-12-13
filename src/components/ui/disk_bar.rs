use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{div, relative, App, Hsla, Window};

use crate::theme::tokens::{radius, size};
use crate::types::disk::{DiskUsage, SegmentKind};

impl SegmentKind {
    pub fn color(self, cx: &App) -> Hsla {
        match self {
            Self::System => cx.theme().primary,
            Self::Documents => cx.theme().info,
            Self::Applications => cx.theme().success,
            Self::Cache => cx.theme().warning,
        }
    }
}

#[derive(IntoElement)]
pub struct DiskBar {
    usage: DiskUsage,
}

impl DiskBar {
    pub fn new(usage: &DiskUsage) -> Self {
        Self {
            usage: usage.clone(),
        }
    }
}

impl RenderOnce for DiskBar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let total = self
            .usage
            .segments
            .iter()
            .map(|segment| segment.gb)
            .sum::<f32>()
            .max(f32::EPSILON);

        div()
            .flex()
            .h(size::disk_bar())
            .w_full()
            .rounded(radius::full())
            .overflow_hidden()
            .children(self.usage.segments.iter().map(|segment| {
                div()
                    .h_full()
                    .w(relative(segment.gb / total))
                    .bg(segment.kind.color(cx))
            }))
    }
}
