use std::{fs, io, path::PathBuf};

use gpui_kit::component::ThemeMode;
use thiserror::Error;

const CONFIG_FILE: &str = "config.ini";
const APP_DIR: &str = "aurora-center";
const APPEARANCE_SECTION: &str = "appearance";
const THEME_KEY: &str = "theme";

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("config directory not found")]
    NoConfigDir,
    #[error("io failure: {0}")]
    Io(#[from] io::Error),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Config {
    pub theme: ThemeMode,
}

impl Config {
    pub fn load() -> Self {
        let Some(path) = Self::path() else {
            return Self::default();
        };
        let Ok(text) = fs::read_to_string(path) else {
            return Self::default();
        };
        Self::parse(&text)
    }

    pub fn save(self) -> Result<(), ConfigError> {
        let path = Self::path().ok_or(ConfigError::NoConfigDir)?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, self.render())?;
        Ok(())
    }

    fn path() -> Option<PathBuf> {
        Some(dirs::config_dir()?.join(APP_DIR).join(CONFIG_FILE))
    }

    fn parse(text: &str) -> Self {
        let mut config = Self::default();
        let mut section = "";

        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
                continue;
            }
            if let Some(name) = line
                .strip_prefix('[')
                .and_then(|line| line.strip_suffix(']'))
            {
                section = name.trim();
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            if section.eq_ignore_ascii_case(APPEARANCE_SECTION)
                && key.trim().eq_ignore_ascii_case(THEME_KEY)
                && let Some(theme) = Self::parse_theme(value.trim())
            {
                config.theme = theme;
            }
        }

        config
    }

    fn parse_theme(value: &str) -> Option<ThemeMode> {
        if value.eq_ignore_ascii_case("dark") {
            Some(ThemeMode::Dark)
        } else if value.eq_ignore_ascii_case("light") {
            Some(ThemeMode::Light)
        } else {
            None
        }
    }

    fn render(self) -> String {
        format!(
            "[{APPEARANCE_SECTION}]\n{THEME_KEY} = {}\n",
            match self.theme {
                ThemeMode::Dark => "dark",
                ThemeMode::Light => "light",
            }
        )
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::component::ThemeMode;

    use super::Config;

    #[test]
    fn reads_theme_from_appearance_section() {
        let config = Config::parse("[appearance]\ntheme = dark\n");

        assert_eq!(config.theme, ThemeMode::Dark);
    }

    #[test]
    fn ignores_theme_outside_appearance_section() {
        let config = Config::parse("[other]\ntheme = dark\n");

        assert_eq!(config.theme, ThemeMode::Light);
    }

    #[test]
    fn renders_round_trip_value() {
        let config = Config {
            theme: ThemeMode::Dark,
        };

        assert_eq!(Config::parse(&config.render()), config);
    }

    #[test]
    fn malformed_theme_falls_back_to_light() {
        let config = Config::parse("[appearance]\ntheme = sepia\n");

        assert_eq!(config.theme, ThemeMode::Light);
    }
}
