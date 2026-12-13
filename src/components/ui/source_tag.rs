use gpui_kit::component::tag::Tag;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{App, Window};

use crate::types::update::PackageSource;

#[derive(IntoElement)]
pub struct SourceTag {
    source: PackageSource,
}

impl SourceTag {
    pub fn new(source: PackageSource) -> Self {
        Self { source }
    }
}

impl RenderOnce for SourceTag {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        match self.source {
            PackageSource::Apt => Tag::secondary().child(self.source.label()),
            PackageSource::Flatpak => Tag::custom(
                cx.theme().accent,
                cx.theme().accent_foreground,
                cx.theme().border,
            )
            .child(self.source.label()),
        }
    }
}
