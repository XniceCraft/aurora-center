use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, Icon};
use gpui_kit::prelude::*;
use gpui_kit::{App, Window, div};

use crate::theme::tokens::{radius, size};

#[derive(IntoElement)]
pub struct IconTile {
    icon: IconName,
}

impl IconTile {
    pub fn new(icon: IconName) -> Self {
        Self { icon }
    }
}

impl RenderOnce for IconTile {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .justify_center()
            .size(size::icon_tile())
            .rounded(radius::md())
            .bg(cx.theme().accent)
            .text_color(cx.theme().accent_foreground)
            .child(Icon::new(self.icon))
    }
}
