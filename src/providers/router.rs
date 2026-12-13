use gpui_kit::{App, AppContext as _, Entity, Global};

use crate::routes::Route;

pub struct Router {
    current: Route,
}

pub struct GlobalRouter(pub Entity<Router>);

impl Global for GlobalRouter {}

impl Router {
    pub fn init(cx: &mut App) {
        let router = cx.new(|_| Self {
            current: Route::Home,
        });
        cx.set_global(GlobalRouter(router));
    }

    pub fn navigate(route: Route, cx: &mut App) {
        let router = cx.global::<GlobalRouter>().0.clone();
        router.update(cx, |this, cx| {
            this.current = route;
            cx.notify();
        });
    }

    pub fn entity(cx: &App) -> Entity<Self> {
        cx.global::<GlobalRouter>().0.clone()
    }

    pub fn route(&self) -> Route {
        self.current
    }
}
