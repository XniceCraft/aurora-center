use gpui_kit::{Pixels, Window};

use crate::theme::tokens::{size, space};

pub fn content_width(window: &Window) -> Pixels {
    let chrome = size::sidebar() + space::xl() * 2.0;
    (window.viewport_size().width - chrome).max(size::grid_column())
}

pub fn grid_columns(window: &Window, min_column: Pixels, gap: Pixels, max_columns: u16) -> u16 {
    let available = content_width(window);
    let mut columns = 1;
    while columns < max_columns
        && available >= min_column * f32::from(columns + 1) + gap * f32::from(columns)
    {
        columns += 1;
    }
    columns
}
