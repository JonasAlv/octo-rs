use iced::widget::{
    button, container, overlay::menu, pick_list, progress_bar, rule, text, text_input, toggler,
};
use iced::{Background, Border, Color, Font, Shadow, Theme};

use crate::config::theme::{AccentSource, NavStyle, SubTabsStyle, load_theme_spec, parse_hex_rgba};
use crate::config::{CornerRoundness, LauncherTheme, ThemeMode};

pub const TABLER_FONT: Font = Font::with_name("tabler-icons");
pub const WOW_FONT: Font = Font::with_name("Goodmountain");
pub const MONO_FONT: Font = Font::with_name("JetBrains Mono");

const FRAME_SHADOW: Shadow = Shadow {
    color: Color::from_rgba(0.0, 0.0, 0.0, 0.35),
    offset: iced::Vector::new(0.0, 4.0),
    blur_radius: 12.0,
};

const CTA_SHADOW: Shadow = Shadow {
    color: Color::from_rgba(0.0, 0.0, 0.0, 0.45),
    offset: iced::Vector::new(0.0, 3.0),
    blur_radius: 10.0,
};

fn hex_color(hex: &str) -> Color {
    let (r, g, b, a) = parse_hex_rgba(hex).unwrap_or((1.0, 0.0, 1.0, 1.0));
    Color::from_rgba(r, g, b, a)
}

fn font_from_name(name: &str) -> Font {
    match name {
        "system" | "" => Font::DEFAULT,
        "Goodmountain" => WOW_FONT,
        "JetBrains Mono" => MONO_FONT,
        _ => Font::DEFAULT,
    }
}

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
    pub const LINK_EXTERNAL: &str = "\u{ea99}";
    pub const REFRESH: &str = "\u{eb13}";
    pub const HELP_CIRCLE: &str = "\u{f91d}";
    pub const GIT_FORK: &str = "\u{eb8f}";
    pub const STAR: &str = "\u{eb2e}";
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
    pub has_background: bool,
    pub heading_uses_accent: bool,
    pub panel_shadow: bool,
    pub cta_shadow: bool,
    pub borderless_icon_buttons: bool,
    pub nav_style: NavStyle,
    pub sub_tabs_style: SubTabsStyle,
    pub display_font: Font,
    pub mono_font: Font,
    pub cta_border: Color,
    pub cta_hover: Color,
    pub radii: Radii,
    pub canvas: Color,
    pub panel: Color,
    pub card: Color,
    pub elevated: Color,
    pub divider: Color,
    pub frame_border: Color,
    pub card_border: Color,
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

fn mix_color(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}

fn apply_tint(base: Color, tint_color: Option<Color>, strength: f32) -> Color {
    match (tint_color, strength > 0.0) {
        (Some(c), true) => {
            let mut mixed = mix_color(base, c, strength);
            mixed.a = base.a;
            mixed
        }
        _ => base,
    }
}

impl Palette {
    pub const fn is_warcraft(self) -> bool {
        self.has_background
    }

    pub const fn display_font(self) -> Font {
        self.display_font
    }

    pub const fn mono_font(self) -> Font {
        self.mono_font
    }

    pub const fn heading_color(self) -> Color {
        if self.heading_uses_accent {
            self.accent_fg
        } else {
            self.text_primary
        }
    }

    pub fn resolve(
        launcher_theme: LauncherTheme,
        modern_theme_mode: ThemeMode,
        roundness: CornerRoundness,
        bg_accent: Option<Color>,
    ) -> Self {
        let radii = Radii::from_roundness(roundness);
        let spec = load_theme_spec(launcher_theme);
        let is_dark = match &spec.light {
            Some(_) => match modern_theme_mode {
                ThemeMode::Dark => true,
                ThemeMode::Light => false,
                ThemeMode::System => crate::platform::detect_system_dark(),
            },
            None => true,
        };
        let colors = if is_dark {
            &spec.dark
        } else {
            spec.light.as_ref().unwrap_or(&spec.dark)
        };
        let mono = hex_color(&colors.mono_accent);
        let accent = match spec.accent_source {
            AccentSource::Fixed => spec.fixed_accent.as_deref().map(hex_color).unwrap_or(mono),
            AccentSource::System => crate::platform::detect_system_accent()
                .map(|(r, g, b)| Color::from_rgb(r, g, b))
                .unwrap_or(mono),
        };
        let accent_text = on_accent_color(accent);
        let strength = spec.surface_tint_strength;
        let tint = if strength > 0.0 { bg_accent } else { None };

        let canvas = apply_tint(hex_color(&colors.canvas), tint, strength);
        let mut panel = apply_tint(hex_color(&colors.panel), tint, strength);
        panel.a = colors.panel_alpha;
        let mut card = apply_tint(hex_color(&colors.card), tint, strength);
        card.a = colors.card_alpha;
        let mut elevated = apply_tint(hex_color(&colors.elevated), tint, strength);
        elevated.a = colors.elevated_alpha;

        Self {
            is_dark,
            has_background: spec.has_background,
            heading_uses_accent: spec.heading_uses_accent,
            panel_shadow: spec.panel_shadow,
            cta_shadow: spec.cta_shadow,
            borderless_icon_buttons: spec.borderless_icon_buttons,
            nav_style: spec.nav_style,
            sub_tabs_style: spec.sub_tabs_style,
            display_font: font_from_name(&spec.display_font),
            mono_font: font_from_name(&spec.mono_font),
            cta_border: hex_color(&spec.cta_border),
            cta_hover: hex_color(&spec.cta_hover),
            radii,
            canvas,
            panel,
            card,
            elevated,
            divider: apply_tint(hex_color(&colors.divider), tint, strength),
            frame_border: apply_tint(hex_color(&colors.frame_border), tint, strength),
            card_border: apply_tint(hex_color(&colors.card_border), tint, strength),
            window_border: apply_tint(hex_color(&colors.window_border), tint, strength),
            text_primary: hex_color(&colors.text_primary),
            text_secondary: hex_color(&colors.text_secondary),
            text_muted: hex_color(&colors.text_muted),
            accent,
            accent_fg: contrast_accent_fg(accent, card, is_dark),
            accent_text,
            warning: hex_color(&colors.warning),
            danger: hex_color(&colors.danger),
        }
    }
}

// --- COSMIC Container Styles ---

pub fn surface_card_style(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.panel)),
        border: Border {
            color: p.frame_border,
            width: 1.0,
            radius: p.radii.surface.into(),
        },
        shadow: if p.panel_shadow {
            FRAME_SHADOW
        } else {
            Shadow::default()
        },
        text_color: Some(p.text_primary),
        ..Default::default()
    }
}

pub fn grouped_card_style(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.card)),
        border: Border {
            color: p.card_border,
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
        if !p.borderless_icon_buttons {
            let bg = match status {
                button::Status::Hovered => Background::Color(p.elevated),
                button::Status::Pressed => Background::Color(p.divider),
                _ => Background::Color(p.panel),
            };
            return button::Style {
                background: Some(bg),
                text_color: p.text_secondary,
                border: Border {
                    color: p.divider,
                    width: 1.0,
                    radius: p.radii.pill.into(),
                },
                ..Default::default()
            };
        }
        let (bg, border_color, fg) = match status {
            button::Status::Hovered => (
                Some(Background::Color(p.elevated)),
                p.card_border,
                p.accent_fg,
            ),
            button::Status::Pressed => {
                (Some(Background::Color(p.divider)), p.accent_fg, p.accent_fg)
            }
            _ => (None, Color::TRANSPARENT, p.text_secondary),
        };
        button::Style {
            background: bg,
            text_color: fg,
            border: Border {
                color: border_color,
                width: 1.0,
                radius: p.radii.pill.into(),
            },
            ..Default::default()
        }
    }
}

pub fn nav_tab_style(p: Palette, active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let fg = if active || matches!(status, button::Status::Hovered | button::Status::Pressed) {
            p.accent_fg
        } else {
            p.text_primary
        };
        button::Style {
            background: None,
            text_color: fg,
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 0.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn nav_underline_style(p: Palette, active: bool) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: if active {
            Some(Background::Color(p.accent_fg))
        } else {
            None
        },
        border: Border {
            radius: 1.0.into(),
            ..Default::default()
        },
        ..Default::default()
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
        let hover_fg = if p.is_warcraft() {
            p.accent_fg
        } else {
            p.text_primary
        };
        let hover_border = if p.is_warcraft() {
            p.accent_fg
        } else {
            p.divider
        };
        let (bg, fg, border_color) = match status {
            button::Status::Disabled => (Background::Color(p.panel), p.text_muted, p.divider),
            button::Status::Hovered => (Background::Color(p.elevated), hover_fg, hover_border),
            button::Status::Pressed => (Background::Color(p.divider), hover_fg, hover_border),
            _ => (Background::Color(p.card), p.text_primary, p.card_border),
        };
        button::Style {
            background: Some(bg),
            text_color: fg,
            border: Border {
                color: border_color,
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
        if !p.cta_shadow {
            let bg = match status {
                button::Status::Hovered => Color {
                    r: (p.accent.r + 0.06).min(1.0),
                    g: (p.accent.g + 0.06).min(1.0),
                    b: (p.accent.b + 0.06).min(1.0),
                    a: 1.0,
                },
                _ => p.accent,
            };
            return button::Style {
                background: Some(Background::Color(bg)),
                text_color: p.accent_text,
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: p.radii.control.into(),
                },
                ..Default::default()
            };
        }
        let bg = match status {
            button::Status::Hovered => p.cta_hover,
            _ => p.accent,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: p.accent_text,
            border: Border {
                color: p.cta_border,
                width: 1.5,
                radius: p.radii.control.into(),
            },
            shadow: CTA_SHADOW,
            snap: true,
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
