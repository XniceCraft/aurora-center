use std::rc::Rc;

use gpui_kit::component::ActiveTheme;
use gpui_kit::component::Disableable as _;
use gpui_kit::component::switch::Switch;
use gpui_kit::prelude::*;
use gpui_kit::{App, SharedString, Window, div};

use crate::theme::tokens::{font_weight, space};

type ChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct ToggleRow {
    id: SharedString,
    title: SharedString,
    description: Option<SharedString>,
    warning: Option<SharedString>,
    checked: bool,
    disabled: bool,
    on_change: Option<ChangeHandler>,
}

impl ToggleRow {
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>, checked: bool) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: None,
            warning: None,
            checked,
            disabled: false,
            on_change: None,
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn warning(mut self, warning: impl Into<SharedString>) -> Self {
        self.warning = Some(warning.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ToggleRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut switch = Switch::new(self.id)
            .checked(self.checked)
            .disabled(self.disabled)
            .accessibility_label(self.title.clone());

        if let Some(handler) = self.on_change {
            switch = switch.on_change(move |checked, window, cx| handler(checked, window, cx));
        }

        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(space::lg())
            .py(space::md())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .gap(space::xxs())
                    .child(
                        div()
                            .font_weight(font_weight::medium())
                            .text_color(cx.theme().foreground)
                            .child(self.title),
                    )
                    .when_some(self.description, |this, description| {
                        this.child(
                            div()
                                .text_color(cx.theme().muted_foreground)
                                .child(description),
                        )
                    })
                    .when_some(self.warning, |this, warning| {
                        this.child(div().text_color(cx.theme().warning).child(warning))
                    }),
            )
            .child(switch)
    }
}
