use iced::widget::{
    button, container, overlay::menu, pick_list, progress_bar, rule, text, text_input, toggler,
};
use iced::{Background, Border, Color, Font, Shadow, Theme};

use crate::config::{AccentMode, CornerRoundness, ThemeMode};

pub const TABLER_FONT: Font = Font::with_name("tabler-icons");

pub const TITLE_FONT_BYTES: &[&[u8]] = &[
    include_bytes!("../../assets/fonts/Obsidia-Regular.ttf"),
    include_bytes!("../../assets/fonts/Runeforge-Regular.ttf"),
    include_bytes!("../../assets/fonts/Thornspire-Regular.ttf"),
    include_bytes!("../../assets/fonts/Vespergoth-Regular.ttf"),
    include_bytes!("../../assets/fonts/Azerothian-Regular.ttf"),
];

pub mod icons {
    pub const ADD: &str = "\u{eb0b}";
    pub const WARNING: &str = "\u{ea06}";
    pub const SEARCH: &str = "\u{eb1c}";
    pub const TRASH: &str = "\u{eb41}";
    pub const CLOSE: &str = "\u{eb55}";
    pub const MAXIMIZE: &str = "\u{eb2c}";
    pub const MINIMIZE: &str = "\u{eaf2}";
    pub const RESTORE: &str = "\u{ea7a}";
    pub const CLOUD_DOWNLOAD: &str = "\u{ea71}";
    pub const GEAR: &str = "\u{eb20}";
    pub const GLOBE: &str = "\u{eb54}";
    pub const LINK_EXTERNAL: &str = "\u{ea99}";
    pub const REFRESH: &str = "\u{eb13}";
    pub const HELP_CIRCLE: &str = "\u{f91d}";
    pub const GIT_FORK: &str = "\u{eb8f}";
}

pub fn tabler_icon<'a>(glyph: &'a str, size: u32) -> text::Text<'a> {
    text(glyph).font(TABLER_FONT).size(size)
}

#[derive(Debug, Clone, Copy)]
pub struct Radii {
    pub surface: f32,
    pub card: f32,
    pub control: f32,
    pub pill: f32,
}

impl Radii {
    pub fn from_roundness(roundness: CornerRoundness) -> Self {
        match roundness {
            CornerRoundness::Square => Self {
                surface: 0.0,
                card: 0.0,
                control: 0.0,
                pill: 0.0,
            },
            CornerRoundness::SlightlySquare => Self {
                surface: 6.0,
                card: 5.0,
                control: 4.0,
                pill: 4.0,
            },
            CornerRoundness::SlightlyRound => Self {
                surface: 12.0,
                card: 10.0,
                control: 8.0,
                pill: 8.0,
            },
            CornerRoundness::Round => Self {
                surface: 16.0,
                card: 14.0,
                control: 10.0,
                pill: 999.0,
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub is_dark: bool,
    pub radii: Radii,
    pub canvas: Color,
    pub panel: Color,
    pub card: Color,
    pub elevated: Color,
    pub divider: Color,
    pub window_border: Color,
    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_muted: Color,
    pub accent: Color,
    pub accent_fg: Color,
    pub accent_text: Color,
    pub warning: Color,
    pub danger: Color,
}

fn to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn relative_luminance(c: Color) -> f32 {
    0.2126 * to_linear(c.r) + 0.7152 * to_linear(c.g) + 0.0722 * to_linear(c.b)
}

fn contrast_ratio(a: Color, b: Color) -> f32 {
    let la = relative_luminance(a);
    let lb = relative_luminance(b);
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// Ensures accent-colored text/icons meet WCAG AA (>= 4.5:1) against the card/canvas background
/// by darkening bright accents in light mode and lightening dark accents in dark mode.
fn contrast_accent_fg(accent: Color, bg: Color, is_dark: bool) -> Color {
    if contrast_ratio(accent, bg) >= 4.5 {
        return accent;
    }
    let target = if is_dark { Color::WHITE } else { Color::BLACK };
    let mut lo = 0.0_f32;
    let mut hi = 1.0_f32;
    for _ in 0..24 {
        let mid = (lo + hi) * 0.5;
        let cand = Color::from_rgb(
            accent.r + (target.r - accent.r) * mid,
            accent.g + (target.g - accent.g) * mid,
            accent.b + (target.b - accent.b) * mid,
        );
        if contrast_ratio(cand, bg) >= 4.5 {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    Color::from_rgb(
        accent.r + (target.r - accent.r) * hi,
        accent.g + (target.g - accent.g) * hi,
        accent.b + (target.b - accent.b) * hi,
    )
}

/// WCAG relative luminance contrast check (same threshold COSMIC uses for `on_accent`):
/// picks dark ink on bright/vivid accents and white ink on darker accents.
fn on_accent_color(accent: Color) -> Color {
    if relative_luminance(accent) > 0.179 {
        Color::from_rgb(0.08, 0.08, 0.10)
    } else {
        Color::WHITE
    }
}

impl Palette {
    pub fn resolve(
        theme_mode: ThemeMode,
        accent_mode: AccentMode,
        roundness: CornerRoundness,
        artwork_accent: Option<Color>,
        has_artwork: bool,
    ) -> Self {
        let radii = Radii::from_roundness(roundness);
        let is_dark = if has_artwork {
            true
        } else {
            match theme_mode {
                ThemeMode::Dark => true,
                ThemeMode::Light => false,
                ThemeMode::System => crate::platform::detect_system_dark(),
            }
        };

        let octo_purple = Color::from_rgb(0.54, 0.25, 0.85); // Official OctoWoW purple
        let accent = match accent_mode {
            AccentMode::Octo => octo_purple,
            AccentMode::System => crate::platform::detect_system_accent()
                .map(|(r, g, b)| Color::from_rgb(r, g, b))
                .unwrap_or(Color::from_rgb(0.20, 0.72, 0.72)),
            AccentMode::Artwork => artwork_accent.unwrap_or(octo_purple),
            AccentMode::Amber => Color::from_rgb(0.90, 0.59, 0.22),
            AccentMode::CosmicTeal => Color::from_rgb(0.20, 0.72, 0.72),
            AccentMode::Blue => Color::from_rgb(0.25, 0.55, 0.95),
            AccentMode::Green => Color::from_rgb(0.35, 0.65, 0.30),
            AccentMode::Rose => Color::from_rgb(0.88, 0.35, 0.48),
        };

        let accent_text = on_accent_color(accent);

        if is_dark {
            let panel_a = if has_artwork { 0.68 } else { 1.0 };
            let card_a = if has_artwork { 0.74 } else { 1.0 };
            let elev_a = if has_artwork { 0.80 } else { 1.0 };
            let card = Color::from_rgba(0.137, 0.137, 0.161, card_a); // #232329
            Self {
                is_dark: true,
                radii,
                canvas: Color::from_rgb(0.078, 0.078, 0.094), // #141418
                panel: Color::from_rgba(0.106, 0.106, 0.125, panel_a), // #1B1B20
                card,
                elevated: Color::from_rgba(0.173, 0.173, 0.204, elev_a), // #2C2C34
                divider: Color::from_rgba(1.0, 1.0, 1.0, 0.12),
                window_border: Color::from_rgba(1.0, 1.0, 1.0, 0.18),
                text_primary: Color::from_rgb(0.94, 0.94, 0.96),
                text_secondary: Color::from_rgb(0.68, 0.68, 0.74),
                text_muted: Color::from_rgb(0.48, 0.48, 0.55),
                accent,
                accent_fg: contrast_accent_fg(accent, card, true),
                accent_text,
                warning: Color::from_rgb(0.90, 0.65, 0.20),
                danger: Color::from_rgb(0.88, 0.34, 0.32),
            }
        } else {
            let panel_a = if has_artwork { 0.74 } else { 1.0 };
            let card_a = if has_artwork { 0.80 } else { 1.0 };
            let elev_a = if has_artwork { 0.86 } else { 1.0 };
            let card = Color::from_rgba(1.0, 1.0, 1.0, card_a); // #FFFFFF
            Self {
                is_dark: false,
                radii,
                canvas: Color::from_rgb(0.95, 0.95, 0.97), // #F2F2F7
                panel: Color::from_rgba(0.98, 0.98, 0.99, panel_a), // #FAFAFC
                card,
                elevated: Color::from_rgba(0.91, 0.91, 0.94, elev_a), // #E8E8F0
                divider: Color::from_rgba(0.0, 0.0, 0.0, 0.15),
                window_border: Color::from_rgba(0.0, 0.0, 0.0, 0.26),
                text_primary: Color::from_rgb(0.11, 0.11, 0.14),
                text_secondary: Color::from_rgb(0.36, 0.36, 0.42),
                text_muted: Color::from_rgb(0.55, 0.55, 0.62),
                accent,
                accent_fg: contrast_accent_fg(accent, card, false),
                accent_text,
                warning: Color::from_rgb(0.74, 0.48, 0.05),
                danger: Color::from_rgb(0.80, 0.20, 0.20),
            }
        }
    }
}

// --- COSMIC Container Styles ---

pub fn surface_card_style(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.panel)),
        border: Border {
            color: p.divider,
            width: 1.0,
            radius: p.radii.surface.into(),
        },
        text_color: Some(p.text_primary),
        ..Default::default()
    }
}

pub fn grouped_card_style(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.card)),
        border: Border {
            color: p.divider,
            width: 1.0,
            radius: p.radii.card.into(),
        },
        text_color: Some(p.text_primary),
        ..Default::default()
    }
}

pub fn segmented_bar_style(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.panel)),
        border: Border {
            color: p.divider,
            width: 1.0,
            radius: p.radii.pill.into(),
        },
        ..Default::default()
    }
}

pub fn modal_backdrop_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.65))),
        ..Default::default()
    }
}

pub fn elevated_placeholder_style(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.elevated)),
        ..Default::default()
    }
}

pub fn window_shell_style(p: Palette, has_background: bool) -> impl Fn(&Theme) -> container::Style {
    let bg = if has_background {
        Color {
            a: 0.52,
            ..p.canvas
        }
    } else {
        p.canvas
    };
    move |_| container::Style {
        background: Some(Background::Color(bg)),
        border: Border {
            color: p.window_border,
            width: 1.0,
            radius: 0.0.into(),
        },
        text_color: Some(p.text_primary),
        ..Default::default()
    }
}

// --- COSMIC Button Styles ---

pub fn segmented_tab_style(
    p: Palette,
    active: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let bg = if active {
            Some(Background::Color(p.accent))
        } else if matches!(status, button::Status::Hovered) {
            Some(Background::Color(p.elevated))
        } else {
            None
        };
        let text_color = if active {
            p.accent_text
        } else {
            p.text_secondary
        };
        button::Style {
            background: bg,
            text_color,
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: p.radii.pill.into(),
            },
            ..Default::default()
        }
    }
}

pub fn circle_icon_btn_style(p: Palette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let bg = match status {
            button::Status::Hovered => Background::Color(p.elevated),
            button::Status::Pressed => Background::Color(p.divider),
            _ => Background::Color(p.panel),
        };
        button::Style {
            background: Some(bg),
            text_color: p.text_secondary,
            border: Border {
                color: p.divider,
                width: 1.0,
                radius: p.radii.pill.into(),
            },
            ..Default::default()
        }
    }
}

pub fn ghost_button_style(p: Palette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let bg = match status {
            button::Status::Hovered => Some(Background::Color(p.elevated)),
            button::Status::Pressed => Some(Background::Color(p.divider)),
            _ => None,
        };
        button::Style {
            background: bg,
            text_color: p.text_secondary,
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: p.radii.control.into(),
            },
            ..Default::default()
        }
    }
}

pub fn outlined_button_style(p: Palette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (bg, fg) = match status {
            button::Status::Disabled => (Background::Color(p.panel), p.text_muted),
            button::Status::Hovered => (Background::Color(p.elevated), p.text_primary),
            button::Status::Pressed => (Background::Color(p.divider), p.text_primary),
            _ => (Background::Color(p.card), p.text_primary),
        };
        button::Style {
            background: Some(bg),
            text_color: fg,
            border: Border {
                color: p.divider,
                width: 1.0,
                radius: p.radii.control.into(),
            },
            ..Default::default()
        }
    }
}

pub fn primary_pill_btn_style(p: Palette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        if matches!(status, button::Status::Disabled) {
            return button::Style {
                background: Some(Background::Color(p.elevated)),
                text_color: p.text_muted,
                border: Border {
                    color: p.divider,
                    width: 1.0,
                    radius: p.radii.control.into(),
                },
                ..Default::default()
            };
        }
        let bg = match status {
            button::Status::Hovered => Color {
                r: (p.accent.r + 0.06).min(1.0),
                g: (p.accent.g + 0.06).min(1.0),
                b: (p.accent.b + 0.06).min(1.0),
                a: 1.0,
            },
            _ => p.accent,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: p.accent_text,
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: p.radii.control.into(),
            },
            ..Default::default()
        }
    }
}

pub fn cosmic_toggler_style(p: Palette) -> impl Fn(&Theme, toggler::Status) -> toggler::Style {
    move |_theme, status| {
        let is_toggled = matches!(
            status,
            toggler::Status::Active { is_toggled: true }
                | toggler::Status::Hovered { is_toggled: true }
        );
        toggler::Style {
            background: Background::Color(if is_toggled { p.accent } else { p.elevated }),
            background_border_width: 1.0,
            background_border_color: p.divider,
            foreground: Background::Color(if is_toggled {
                p.accent_text
            } else {
                p.text_secondary
            }),
            foreground_border_width: 0.0,
            foreground_border_color: Color::TRANSPARENT,
            text_color: Some(p.text_primary),
            border_radius: Some(p.radii.pill.into()),
            padding_ratio: 0.18,
        }
    }
}

pub fn cosmic_input_style(p: Palette) -> impl Fn(&Theme, text_input::Status) -> text_input::Style {
    move |_theme, status| {
        let border_color = match status {
            text_input::Status::Focused { .. } => p.accent,
            _ => p.divider,
        };
        text_input::Style {
            background: Background::Color(p.elevated),
            border: Border {
                color: border_color,
                width: 1.0,
                radius: p.radii.control.into(),
            },
            icon: p.text_secondary,
            placeholder: p.text_muted,
            value: p.text_primary,
            selection: p.accent,
        }
    }
}

pub fn subtle_rule(p: Palette) -> rule::Rule<'static> {
    rule::horizontal(1).style(move |_| rule::Style {
        color: p.divider,
        radius: 0.0.into(),
        fill_mode: rule::FillMode::Full,
        snap: true,
    })
}

pub fn cosmic_pick_list_style(
    p: Palette,
) -> impl Fn(&Theme, pick_list::Status) -> pick_list::Style {
    move |_theme, status| {
        let (bg, border_color) = match status {
            pick_list::Status::Hovered => (p.elevated, p.divider),
            pick_list::Status::Opened { .. } => (p.elevated, p.accent),
            _ => (p.panel, p.divider),
        };
        pick_list::Style {
            text_color: p.text_primary,
            placeholder_color: p.text_muted,
            handle_color: p.text_secondary,
            background: Background::Color(bg),
            border: Border {
                color: border_color,
                width: 1.0,
                radius: p.radii.control.into(),
            },
        }
    }
}

pub fn cosmic_menu_style(p: Palette) -> impl Fn(&Theme) -> menu::Style {
    move |_theme| menu::Style {
        background: Background::Color(p.card),
        border: Border {
            color: p.divider,
            width: 1.0,
            radius: p.radii.card.into(),
        },
        text_color: p.text_primary,
        selected_text_color: p.accent_text,
        selected_background: Background::Color(p.accent),
        shadow: Shadow::default(),
    }
}

pub fn cosmic_progress_bar_style(p: Palette) -> impl Fn(&Theme) -> progress_bar::Style {
    move |_theme| progress_bar::Style {
        background: Background::Color(p.elevated),
        bar: Background::Color(p.accent),
        border: Border {
            color: p.divider,
            width: 1.0,
            radius: p.radii.pill.into(),
        },
    }
}
