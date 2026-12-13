use gpui_kit::component::ThemeMode;
use gpui_kit::{application, init, open_window, AppContext as _, TaskExt as _, WindowOptions};

mod app;
mod assets;
mod components;
mod format;
mod health;
mod pages;
mod providers;
mod report;
mod routes;
mod theme;
mod types;
mod validators;

fn main() {
    application().with_assets(assets::Assets).run(|cx| {
        init(cx);
        theme::apply::apply(ThemeMode::Light, cx);
        providers::router::Router::init(cx);

        open_window(WindowOptions::default(), cx, |window, cx| {
            window.set_window_title("Aurora Center");
            cx.new(|cx| app::AppShell::new(window, cx))
        })
        .detach_and_log_err(cx);
    });
}
