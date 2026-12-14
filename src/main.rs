use gpui_kit::{AppContext as _, TaskExt as _, WindowOptions, application, init, open_window};
use image::RgbaImage;
use std::sync::Arc;

mod app;
mod assets;
mod components;
mod config;
mod format;
mod health;
mod pages;
mod providers;
mod report;
mod routes;
mod services;
mod theme;
mod types;

fn main() {
    if std::env::args().nth(1).as_deref() == Some(services::privileged::HELPER_FLAG) {
        services::privileged::run_helper();
    }

    application().with_assets(assets::Assets).run(|cx| {
        init(cx);
        let config = config::Config::load();
        theme::apply::apply(config.theme, cx);
        providers::router::Router::init(cx);
        providers::app_state::AppState::init(cx);

        open_window(
            WindowOptions {
                icon: window_icon(),
                app_id: Some("org.aurora.center".to_string()),
                ..WindowOptions::default()
            },
            cx,
            move |window, cx| {
                window.set_window_title("Aurora Center");
                cx.new(|cx| app::AppShell::new(window, config, cx))
            },
        )
        .detach_and_log_err(cx);
    });
}

fn window_icon() -> Option<Arc<RgbaImage>> {
    let bytes = include_bytes!("../assets/logo.png");
    let image = image::load_from_memory(bytes).ok()?.into_rgba8();
    Some(Arc::new(image))
}
