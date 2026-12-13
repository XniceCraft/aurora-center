use gpui_kit::component::{Theme, ThemeMode};
use gpui_kit::App;

use crate::theme::tokens;

pub fn apply(mode: ThemeMode, cx: &mut App) {
    let semantic = if mode.is_dark() {
        tokens::dark()
    } else {
        tokens::light()
    };

    Theme::change(mode, None, cx);
    Theme::update(cx, |theme| {
        theme.colors.background = semantic.background;
        theme.colors.foreground = semantic.foreground;
        theme.colors.border = semantic.border;
        theme.colors.primary = semantic.primary;
        theme.colors.primary_foreground = semantic.primary_foreground;
        theme.colors.primary_hover = semantic.primary_hover;
        theme.colors.primary_active = semantic.primary_hover;
        theme.colors.accent = semantic.accent;
        theme.colors.accent_foreground = semantic.accent_foreground;
        theme.colors.muted = semantic.muted;
        theme.colors.muted_foreground = semantic.muted_foreground;
        theme.colors.popover = semantic.popover;
        theme.colors.popover_foreground = semantic.popover_foreground;
        theme.colors.secondary = semantic.secondary;
        theme.colors.secondary_foreground = semantic.secondary_foreground;
        theme.colors.sidebar = semantic.sidebar;
        theme.colors.sidebar_foreground = semantic.sidebar_foreground;
        theme.colors.sidebar_accent = semantic.sidebar_accent;
        theme.colors.sidebar_accent_foreground = semantic.sidebar_accent_foreground;
        theme.colors.sidebar_border = semantic.border;
        theme.colors.sidebar_primary = semantic.primary;
        theme.colors.sidebar_primary_foreground = semantic.primary_foreground;
        theme.colors.success = semantic.success;
        theme.colors.warning = semantic.warning;
        theme.colors.danger = semantic.danger;
        theme.colors.info = semantic.info;
        theme.colors.input = semantic.input;
        theme.colors.ring = semantic.ring;
        theme.colors.selection = semantic.accent;
        theme.colors.switch = semantic.primary;
        theme.colors.progress_bar = semantic.primary;
        theme.colors.link = semantic.primary;
        theme.colors.group_box = semantic.card;
        theme.colors.group_box_foreground = semantic.card_foreground;
        theme.colors.table_head = semantic.background;
        theme.colors.table_row_border = semantic.border;
        theme.colors.title_bar = semantic.sidebar;
        theme.colors.title_bar_border = semantic.border;
        theme.colors.tab_active = semantic.popover;
        theme.colors.tab_active_foreground = semantic.foreground;
        theme.radius = tokens::radius::md();
        theme.radius_lg = tokens::radius::lg();
    });
}
