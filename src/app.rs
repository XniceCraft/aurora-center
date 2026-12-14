use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::notification::Notification;
use gpui_kit::component::sidebar::{
    Sidebar, SidebarFooter, SidebarHeader, SidebarMenu, SidebarMenuItem,
};
use gpui_kit::component::{ActiveTheme, ThemeMode, WindowExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{AnyView, Context, Entity, Subscription, Window, div, img};

use crate::config::Config;
use crate::providers::app_state::{AppState, NoticeKind};
use crate::providers::router::Router;
use crate::routes::Route;
use crate::theme;
use crate::theme::tokens::{font_weight, size, space};

pub struct AppShell {
    pages: [AnyView; 6],
    router: Entity<Router>,
    mode: ThemeMode,
    config: Config,
    last_notice: u64,
    _router_subscription: Subscription,
    _notice_subscription: Subscription,
}

impl AppShell {
    pub fn new(window: &mut Window, config: Config, cx: &mut Context<Self>) -> Self {
        let router = Router::entity(cx);
        let state = AppState::entity(cx);
        let router_state = state.clone();
        let router_subscription = cx.observe(&router, move |_, _, cx| {
            router_state.update(cx, AppState::route_changed);
            cx.notify();
        });
        let notice_subscription = cx.observe_in(&state, window, |this, state, window, cx| {
            let Some(notice) = state.read(cx).notice.clone() else {
                return;
            };
            if notice.id == this.last_notice {
                return;
            }
            this.last_notice = notice.id;
            match notice.kind {
                NoticeKind::Progress => {}
                NoticeKind::Success => {
                    window.push_notification(Notification::success(notice.message), cx);
                }
                NoticeKind::Error => {
                    window.push_notification(Notification::error(notice.message), cx);
                }
            }
        });
        let pages = Route::ALL.map(|route| route.create(window, cx));
        let mode = config.theme;

        Self {
            pages,
            router,
            mode,
            config,
            last_notice: 0,
            _router_subscription: router_subscription,
            _notice_subscription: notice_subscription,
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
                        .child(img("logo.png").size(size::logo_mark()))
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
                    div().flex().items_center().justify_end().w_full().child(
                        Button::new("toggle-theme")
                            .ghost()
                            .icon(if self.mode.is_dark() {
                                IconName::Sun
                            } else {
                                IconName::Moon
                            })
                            .label(if self.mode.is_dark() {
                                "Mode terang"
                            } else {
                                "Mode gelap"
                            })
                            .on_click(cx.listener(|this, _, window, cx| {
                                let mode = if this.mode.is_dark() {
                                    ThemeMode::Light
                                } else {
                                    ThemeMode::Dark
                                };
                                this.mode = mode;
                                this.config.theme = mode;
                                theme::apply::apply(mode, cx);
                                if this.config.save().is_err() {
                                    window.push_notification(
                                        Notification::error("Pengaturan tema tidak bisa disimpan."),
                                        cx,
                                    );
                                }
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
                    .id("page-scroll")
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .overflow_y_scroll()
                    .p(space::xl())
                    .child(self.pages[current.index()].clone()),
            )
    }
}
