use gpui_kit::{hsla, px, rems, Hsla, Pixels, Rems};

mod palette {
    use super::{hsla, Hsla};

    pub fn indigo_50() -> Hsla {
        hsla(226.0 / 360.0, 1.0, 0.97, 1.0)
    }

    pub fn indigo_300() -> Hsla {
        hsla(230.0 / 360.0, 0.94, 0.82, 1.0)
    }

    pub fn indigo_600() -> Hsla {
        hsla(243.0 / 360.0, 0.75, 0.59, 1.0)
    }

    pub fn indigo_700() -> Hsla {
        hsla(244.0 / 360.0, 0.55, 0.51, 1.0)
    }

    pub fn zinc_50() -> Hsla {
        hsla(0.0, 0.0, 0.98, 1.0)
    }

    pub fn zinc_100() -> Hsla {
        hsla(240.0 / 360.0, 0.05, 0.96, 1.0)
    }

    pub fn zinc_200() -> Hsla {
        hsla(240.0 / 360.0, 0.06, 0.90, 1.0)
    }

    pub fn zinc_400() -> Hsla {
        hsla(240.0 / 360.0, 0.05, 0.65, 1.0)
    }

    pub fn zinc_500() -> Hsla {
        hsla(240.0 / 360.0, 0.04, 0.46, 1.0)
    }

    pub fn zinc_600() -> Hsla {
        hsla(240.0 / 360.0, 0.05, 0.34, 1.0)
    }

    pub fn zinc_700() -> Hsla {
        hsla(240.0 / 360.0, 0.05, 0.26, 1.0)
    }

    pub fn zinc_800() -> Hsla {
        hsla(240.0 / 360.0, 0.04, 0.16, 1.0)
    }

    pub fn zinc_900() -> Hsla {
        hsla(240.0 / 360.0, 0.06, 0.10, 1.0)
    }

    pub fn zinc_950() -> Hsla {
        hsla(240.0 / 360.0, 0.10, 0.04, 1.0)
    }

    pub fn green_600() -> Hsla {
        hsla(142.0 / 360.0, 0.76, 0.36, 1.0)
    }

    pub fn orange_600() -> Hsla {
        hsla(21.0 / 360.0, 0.90, 0.48, 1.0)
    }

    pub fn amber_500() -> Hsla {
        hsla(38.0 / 360.0, 0.92, 0.50, 1.0)
    }

    pub fn red_600() -> Hsla {
        hsla(0.0, 0.72, 0.51, 1.0)
    }

    pub fn blue_600() -> Hsla {
        hsla(221.0 / 360.0, 0.83, 0.53, 1.0)
    }

    pub fn white() -> Hsla {
        hsla(0.0, 0.0, 1.0, 1.0)
    }
}

pub struct Semantic {
    pub background: Hsla,
    pub foreground: Hsla,
    pub card: Hsla,
    pub card_foreground: Hsla,
    pub popover: Hsla,
    pub popover_foreground: Hsla,
    pub primary: Hsla,
    pub primary_foreground: Hsla,
    pub primary_hover: Hsla,
    pub secondary: Hsla,
    pub secondary_foreground: Hsla,
    pub muted: Hsla,
    pub muted_foreground: Hsla,
    pub accent: Hsla,
    pub accent_foreground: Hsla,
    pub border: Hsla,
    pub input: Hsla,
    pub ring: Hsla,
    pub sidebar: Hsla,
    pub sidebar_foreground: Hsla,
    pub sidebar_accent: Hsla,
    pub sidebar_accent_foreground: Hsla,
    pub success: Hsla,
    pub warning: Hsla,
    pub danger: Hsla,
    pub info: Hsla,
}

pub fn light() -> Semantic {
    Semantic {
        background: palette::zinc_50(),
        foreground: palette::zinc_950(),
        card: palette::white(),
        card_foreground: palette::zinc_950(),
        popover: palette::white(),
        popover_foreground: palette::zinc_950(),
        primary: palette::indigo_600(),
        primary_foreground: palette::zinc_50(),
        primary_hover: palette::indigo_700(),
        secondary: palette::zinc_100(),
        secondary_foreground: palette::zinc_900(),
        muted: palette::zinc_100(),
        muted_foreground: palette::zinc_500(),
        accent: palette::indigo_50(),
        accent_foreground: palette::indigo_700(),
        border: palette::zinc_200(),
        input: palette::zinc_200(),
        ring: palette::indigo_600(),
        sidebar: palette::white(),
        sidebar_foreground: palette::zinc_600(),
        sidebar_accent: palette::indigo_50(),
        sidebar_accent_foreground: palette::indigo_700(),
        success: palette::green_600(),
        warning: palette::orange_600(),
        danger: palette::red_600(),
        info: palette::blue_600(),
    }
}

pub fn dark() -> Semantic {
    Semantic {
        background: palette::zinc_950(),
        foreground: palette::zinc_50(),
        card: palette::zinc_900(),
        card_foreground: palette::zinc_50(),
        popover: palette::zinc_900(),
        popover_foreground: palette::zinc_50(),
        primary: palette::indigo_600(),
        primary_foreground: palette::zinc_50(),
        primary_hover: palette::indigo_300(),
        secondary: palette::zinc_800(),
        secondary_foreground: palette::zinc_50(),
        muted: palette::zinc_800(),
        muted_foreground: palette::zinc_400(),
        accent: palette::zinc_800(),
        accent_foreground: palette::indigo_300(),
        border: palette::zinc_800(),
        input: palette::zinc_700(),
        ring: palette::indigo_300(),
        sidebar: palette::zinc_950(),
        sidebar_foreground: palette::zinc_400(),
        sidebar_accent: palette::zinc_800(),
        sidebar_accent_foreground: palette::indigo_300(),
        success: palette::green_600(),
        warning: palette::amber_500(),
        danger: palette::red_600(),
        info: palette::blue_600(),
    }
}

pub mod space {
    use super::{px, Pixels};

    pub fn xxs() -> Pixels {
        px(2.0)
    }

    pub fn xs() -> Pixels {
        px(4.0)
    }

    pub fn sm() -> Pixels {
        px(8.0)
    }

    pub fn md() -> Pixels {
        px(12.0)
    }

    pub fn lg() -> Pixels {
        px(16.0)
    }

    pub fn xl() -> Pixels {
        px(24.0)
    }
}

pub mod radius {
    use super::{px, Pixels};

    pub fn md() -> Pixels {
        px(8.0)
    }

    pub fn lg() -> Pixels {
        px(12.0)
    }

    pub fn full() -> Pixels {
        px(9999.0)
    }
}

pub mod size {
    use super::{px, Pixels};

    pub fn sidebar() -> Pixels {
        px(260.0)
    }

    pub fn logo() -> Pixels {
        px(56.0)
    }

    pub fn logo_mark() -> Pixels {
        px(36.0)
    }

    pub fn dialog_md() -> Pixels {
        px(520.0)
    }

    pub fn dialog_lg() -> Pixels {
        px(640.0)
    }

    pub fn disk_bar() -> Pixels {
        px(12.0)
    }

    pub fn dot() -> Pixels {
        px(8.0)
    }

    pub fn icon_tile() -> Pixels {
        px(40.0)
    }

    pub fn health_ring() -> Pixels {
        px(168.0)
    }
}

pub mod font_size {
    use super::{rems, Rems};

    pub fn sm() -> Rems {
        rems(0.875)
    }

    pub fn lg() -> Rems {
        rems(1.125)
    }

    pub fn xl() -> Rems {
        rems(1.5)
    }

    pub fn display() -> Rems {
        rems(2.0)
    }
}

pub mod font_weight {
    use gpui_kit::FontWeight;

    pub fn medium() -> FontWeight {
        FontWeight::MEDIUM
    }

    pub fn semibold() -> FontWeight {
        FontWeight::SEMIBOLD
    }
}
