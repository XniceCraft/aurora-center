use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Pixels, Window, div};

use crate::theme::layout::grid_columns;
use crate::theme::tokens::{size, space};

#[derive(IntoElement)]
pub struct AppGrid {
    max_columns: u16,
    min_column: Pixels,
    gap: Pixels,
    children: Vec<AnyElement>,
}

impl AppGrid {
    pub fn new(max_columns: u16) -> Self {
        Self {
            max_columns,
            min_column: size::grid_column(),
            gap: space::lg(),
            children: Vec::new(),
        }
    }
}

impl ParentElement for AppGrid {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for AppGrid {
    fn render(self, window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let columns = grid_columns(window, self.min_column, self.gap, self.max_columns);
        div()
            .grid()
            .grid_cols(columns)
            .gap(self.gap)
            .children(self.children)
    }
}
