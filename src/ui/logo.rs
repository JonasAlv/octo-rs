use iced::widget::{container, stack, svg};
use iced::{Color, Element, Padding, window};
use resvg::{tiny_skia, usvg};

use crate::config::{LogoStyle, TrayIconStyle};
use crate::ui::theme::Palette;

const OCTO_LOGO_SVG: &str = include_str!("../../assets/icons/octowow_logo.svg");
const OCTO_SILHOUETTE_SVG: &str = include_str!("../../assets/icons/octopus_silhouette.svg");
const CUTE_OCTO_SVG: &str = include_str!("../../assets/icons/cute_octopus.svg");
const PINK_STICKER_SVG: &str = include_str!("../../assets/icons/pink_octopus_sticker.svg");

fn color_hex(c: Color) -> String {
    let r = (c.r.clamp(0.0, 1.0) * 255.0).round() as u8;
    let g = (c.g.clamp(0.0, 1.0) * 255.0).round() as u8;
    let b = (c.b.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{r:02x}{g:02x}{b:02x}")
}

fn tinted_svg(style: LogoStyle, color: Color) -> String {
    let raw = match style {
        LogoStyle::Octopus => OCTO_LOGO_SVG,
        LogoStyle::Silhouette => OCTO_SILHOUETTE_SVG,
        LogoStyle::Cute => CUTE_OCTO_SVG,
        LogoStyle::Sticker => PINK_STICKER_SVG,
    };
    raw.replace("#8a40d9", &color_hex(color))
}

fn shadow_svg(style: LogoStyle, opacity: f32) -> String {
    let raw = match style {
        LogoStyle::Octopus => OCTO_LOGO_SVG,
        LogoStyle::Silhouette => OCTO_SILHOUETTE_SVG,
        LogoStyle::Cute => CUTE_OCTO_SVG,
        LogoStyle::Sticker => PINK_STICKER_SVG,
    };
    raw.replace("#8a40d9", "#000000").replacen(
        "<svg ",
        &format!("<svg opacity=\"{opacity:.2}\" "),
        1,
    )
}

pub fn crest_logo<'a, Message: 'a>(
    palette: Palette,
    style: LogoStyle,
    size: f32,
) -> Element<'a, Message> {
    let fg_handle = svg::Handle::from_memory(tinted_svg(style, palette.accent_fg).into_bytes());
    let fg = svg(fg_handle).width(size).height(size);
    if palette.panel.a < 0.99 {
        let opacity = if palette.is_dark { 0.65 } else { 0.28 };
        let sh_handle = svg::Handle::from_memory(shadow_svg(style, opacity).into_bytes());
        let sh = svg(sh_handle).width(size).height(size);
        stack![
            container(sh).padding(Padding {
                top: 2.0,
                right: 0.0,
                bottom: 0.0,
                left: 1.5,
            }),
            container(fg).padding(Padding {
                top: 0.0,
                right: 1.5,
                bottom: 2.0,
                left: 0.0,
            }),
        ]
        .into()
    } else {
        fg.into()
    }
}

/// Rasterizes the vector octopus SVG into a straight-RGBA buffer at `size`x`size`.
pub fn render_octopus_rgba(color: Color, style: LogoStyle, size: u32) -> Vec<u8> {
    let svg_markup = tinted_svg(style, color);
    let Ok(tree) = usvg::Tree::from_data(svg_markup.as_bytes(), &usvg::Options::default()) else {
        return vec![0u8; (size * size * 4) as usize];
    };
    let Some(mut pixmap) = tiny_skia::Pixmap::new(size, size) else {
        return vec![0u8; (size * size * 4) as usize];
    };

    let tree_size = tree.size();
    let pad = (size as f32) * 0.06;
    let avail = (size as f32 - pad * 2.0).max(1.0);
    let scale = (avail / tree_size.width()).min(avail / tree_size.height());
    let tx = (size as f32 - tree_size.width() * scale) * 0.5;
    let ty = (size as f32 - tree_size.height() * scale) * 0.5;
    let transform = tiny_skia::Transform::from_scale(scale, scale).post_translate(tx, ty);

    resvg::render(&tree, transform, &mut pixmap.as_mut());

    let mut rgba = pixmap.take();
    // tiny_skia outputs premultiplied RGBA; convert to straight RGBA for window/tray icons.
    for px in rgba.as_chunks_mut::<4>().0 {
        let a = px[3];
        if a > 0 && a < 255 {
            let af = a as f32 / 255.0;
            px[0] = ((px[0] as f32 / af).round()).min(255.0) as u8;
            px[1] = ((px[1] as f32 / af).round()).min(255.0) as u8;
            px[2] = ((px[2] as f32 / af).round()).min(255.0) as u8;
        }
    }
    rgba
}

pub fn crest_window_icon(palette: Palette, style: LogoStyle, size: u32) -> Option<window::Icon> {
    let rgba = render_octopus_rgba(palette.accent, style, size);
    window::icon::from_rgba(rgba, size, size).ok()
}

pub fn render_tray_rgba(
    palette: Palette,
    style: TrayIconStyle,
    logo: LogoStyle,
    size: u32,
) -> Vec<u8> {
    let color = match style {
        TrayIconStyle::Accent => palette.accent,
        TrayIconStyle::Monochrome => {
            if crate::platform::detect_system_dark() {
                Color::from_rgb(0.94, 0.94, 0.96)
            } else {
                Color::from_rgb(0.12, 0.12, 0.15)
            }
        }
    };
    render_octopus_rgba(color, logo, size)
}
