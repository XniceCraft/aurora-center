use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::Disableable as _;
use gpui_kit::prelude::*;
use gpui_kit::{App, ClickEvent, SharedString, Window};

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AppButtonVariant {
    #[default]
    Default,
    Primary,
    Outline,
    Ghost,
    Danger,
}

#[derive(IntoElement)]
pub struct AppButton {
    id: SharedString,
    label: SharedString,
    variant: AppButtonVariant,
    icon: Option<IconName>,
    disabled: bool,
    full_width: bool,
    on_click: Option<ClickHandler>,
}

impl AppButton {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            variant: AppButtonVariant::Default,
            icon: None,
            disabled: false,
            full_width: false,
            on_click: None,
        }
    }

    pub fn variant(mut self, variant: AppButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn full_width(mut self, full_width: bool) -> Self {
        self.full_width = full_width;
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

impl RenderOnce for AppButton {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut button = Button::new(self.id).label(self.label);

        button = match self.variant {
            AppButtonVariant::Default => button,
            AppButtonVariant::Primary => button.primary(),
            AppButtonVariant::Outline => button.outline(),
            AppButtonVariant::Ghost => button.ghost(),
            AppButtonVariant::Danger => button.danger(),
        };

        if let Some(icon) = self.icon {
            button = button.icon(icon);
        }

        if let Some(handler) = self.on_click {
            button = button.on_click(move |event, window, cx| handler(event, window, cx));
        }

        if self.full_width {
            button = button.w_full();
        }

        button.disabled(self.disabled)
    }
}
