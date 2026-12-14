use std::borrow::Cow;

use gpui_kit::assets::AllAssets as IconAssets;
use gpui_kit::{AssetSource, Result, SharedString};

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        match path {
            "logo.png" => Ok(Some(Cow::Borrowed(include_bytes!("../assets/logo.png")))),
            _ => IconAssets::new("").load(path),
        }
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        IconAssets::new("").list(path)
    }
}
