use gpui_kit::component::sidebar::{
    Sidebar, SidebarFooter, SidebarHeader, SidebarMenu, SidebarMenuItem,
};
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{ActiveTheme, ThemeMode};
use gpui_kit::prelude::*;
use gpui_kit::{div, AnyView, Context, Entity, Subscription, Window};

use crate::providers::router::Router;
use crate::routes::Route;
use crate::theme;
use crate::theme::tokens::{font_weight, radius, size, space};

pub struct AppShell {
    pages: [AnyView; 7],
    router: Entity<Router>,
    mode: ThemeMode,
    _router_subscription: Subscription,
}

impl AppShell {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let router = Router::entity(cx);
        let router_subscription = cx.observe(&router, |_, _, cx| cx.notify());
        let pages = Route::ALL.map(|route| route.create(window, cx));
        let mode = cx.theme().mode;

        Self {
            pages,
            router,
            mode,
            _router_subscription: router_subscription,
        }
    }

    fn nav_item(route: Route, current: Route) -> SidebarMenuItem {
        SidebarMenuItem::new(route.title())
            .id(route.key())
            .icon(route.icon())
            .active(route == current)
            .on_click(move |_, window, cx| {
                Router::navigate(route, cx);
                window.set_window_title(route.title());
            })
    }

    fn sidebar(&self, current: Route, cx: &mut Context<Self>) -> impl IntoElement {
        Sidebar::new("app-shell")
            .w(size::sidebar())
            .header(
                SidebarHeader::new().child(
                    div()
                        .flex()
                        .items_center()
                        .gap(space::sm())
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_center()
                                .size(size::logo_mark())
                                .rounded(radius::md())
                                .bg(cx.theme().primary)
                                .text_color(cx.theme().primary_foreground)
                                .font_weight(font_weight::medium())
                                .child("A"),
                        )
                        .child(
                            div()
                                .flex()
                                .items_baseline()
                                .gap(space::xs())
                                .child(
                                    div()
                                        .font_weight(font_weight::medium())
                                        .text_color(cx.theme().foreground)
                                        .child("Aurora"),
                                )
                                .child(
                                    div()
                                        .text_color(cx.theme().muted_foreground)
                                        .child("Center"),
                                ),
                        ),
                ),
            )
            .child(
                SidebarMenu::new().children(Route::ALL.map(|route| Self::nav_item(route, current))),
            )
            .footer(
                SidebarFooter::new().child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .w_full()
                        .child(
                            div()
                                .text_color(cx.theme().muted_foreground)
                                .child("Mode gelap"),
                        )
                        .child(
                            Switch::new("dark-mode")
                                .checked(self.mode.is_dark())
                                .accessibility_label("Mode gelap")
                                .on_change(cx.listener(|this, checked: &bool, _, cx| {
                                    this.mode = if *checked {
                                        ThemeMode::Dark
                                    } else {
                                        ThemeMode::Light
                                    };
                                    theme::apply::apply(this.mode, cx);
                                    cx.notify();
                                })),
                        ),
                ),
            )
    }
}

impl Render for AppShell {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let current = self.router.read(cx).route();

        div()
            .flex()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(self.sidebar(current, cx))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .p(space::xl())
                    .child(self.pages[current.index()].clone()),
            )
    }
}
