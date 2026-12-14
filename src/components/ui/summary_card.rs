use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, Icon};
use gpui_kit::prelude::*;
use gpui_kit::{App, ClickEvent, Role, SharedString, Window, div, relative};

use crate::components::ui::icon_tile::IconTile;
use crate::components::ui::status::StatusLabel;
use crate::theme::tokens::{font_weight, radius, space};
use crate::types::status::Status;

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct SummaryCard {
    id: SharedString,
    title: SharedString,
    icon: IconName,
    summary: SharedString,
    status: Status,
    status_text: SharedString,
    loading: bool,
    on_click: Option<ClickHandler>,
}

impl SummaryCard {
    pub fn new(
        id: impl Into<SharedString>,
        title: impl Into<SharedString>,
        icon: IconName,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            icon,
            summary: SharedString::default(),
            status: Status::Safe,
            status_text: SharedString::default(),
            loading: false,
            on_click: None,
        }
    }

    pub fn summary(mut self, summary: impl Into<SharedString>) -> Self {
        self.summary = summary.into();
        self
    }

    pub fn status(mut self, status: Status, text: impl Into<SharedString>) -> Self {
        self.status = status;
        self.status_text = text.into();
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for SummaryCard {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let hover = cx.theme().accent;
        let muted = cx.theme().muted;
        let accessibility_label = format!("Buka halaman {}", self.title);

        let mut card = div()
            .id(self.id)
            .flex()
            .flex_col()
            .gap(space::md())
            .p(space::lg())
            .min_w_0()
            .rounded(radius::lg())
            .border_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().group_box)
            .hover(move |style| style.bg(hover))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(IconTile::new(self.icon))
                    .child(
                        Icon::new(IconName::ChevronRight).text_color(cx.theme().muted_foreground),
                    ),
            )
            .child(
                div()
                    .font_weight(font_weight::semibold())
                    .text_color(cx.theme().foreground)
                    .child(self.title),
            );

        if self.loading {
            card = card
                .child(
                    div()
                        .h(space::sm())
                        .w_full()
                        .rounded(radius::md())
                        .bg(muted),
                )
                .child(
                    div()
                        .h(space::sm())
                        .w(relative(0.66))
                        .rounded(radius::md())
                        .bg(muted),
                );
        } else {
            card = card
                .child(
                    div()
                        .text_color(cx.theme().muted_foreground)
                        .child(self.summary),
                )
                .child(StatusLabel::new(self.status, self.status_text));
        }

        if let Some(handler) = self.on_click {
            card = card
                .cursor_pointer()
                .role(Role::Button)
                .aria_label(accessibility_label)
                .on_click(move |event, window, cx| handler(event, window, cx));
        }

        card
    }
}
