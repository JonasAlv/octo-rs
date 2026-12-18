use iced::widget::{button, column, container, pick_list, row, scrollable, space, text};
use iced::{Alignment, Element, Length};

use crate::config::{CornerRoundness, LauncherTheme, LogoStyle, ThemeMode, TrayIconStyle};
use crate::ui::app::{Message, OctoApp};
use crate::ui::theme::{self, Palette};
use crate::ui::tokens;

pub fn view(app: &OctoApp, p: Palette) -> Element<'_, Message> {
    let mut rows = column![
        row![
            column![
                text("Theme").size(14).color(p.text_primary),
                text("Warcraft style with artwork tinting, or stock COSMIC Modern Solid.")
                    .size(12)
                    .color(p.text_secondary),
            ]
            .spacing(2),
            space::horizontal(),
            container(
                row![
                    launcher_theme_pill(
                        "Warcraft",
                        app.prefs.launcher_theme == LauncherTheme::Warcraft,
                        LauncherTheme::Warcraft,
                        p
                    ),
                    launcher_theme_pill(
                        "Modern Solid",
                        app.prefs.launcher_theme == LauncherTheme::ModernSolid,
                        LauncherTheme::ModernSolid,
                        p
                    ),
                ]
                .spacing(4)
                .padding(4)
            )
            .style(theme::segmented_bar_style(p)),
        ]
        .padding([14, 16])
        .align_y(Alignment::Center),
    ]
    .spacing(0);

    if app.prefs.launcher_theme == LauncherTheme::ModernSolid {
        rows = rows.push(theme::subtle_rule(p)).push(
            row![
                column![
                    text("Appearance").size(14).color(p.text_primary),
                    text("Follow your OS theme or choose Dark / Light.")
                        .size(12)
                        .color(p.text_secondary),
                ]
                .spacing(2),
                space::horizontal(),
                container(
                    row![
                        mode_pill(
                            "System",
                            app.prefs.modern_theme_mode == ThemeMode::System,
                            ThemeMode::System,
                            p
                        ),
                        mode_pill(
                            "Dark",
                            app.prefs.modern_theme_mode == ThemeMode::Dark,
                            ThemeMode::Dark,
                            p
                        ),
                        mode_pill(
                            "Light",
                            app.prefs.modern_theme_mode == ThemeMode::Light,
                            ThemeMode::Light,
                            p
                        ),
                    ]
                    .spacing(4)
                    .padding(4)
                )
                .style(theme::segmented_bar_style(p)),
            ]
            .padding([14, 16])
            .align_y(Alignment::Center),
        );
    }

    let appearance_group = container(
        rows.push(theme::subtle_rule(p)).push(
            row![
                column![
                    text("Roundness").size(14).color(p.text_primary),
                    text("Adjust corner radius across cards, tabs, and controls.")
                        .size(12)
                        .color(p.text_secondary),
                ]
                .spacing(2),
                space::horizontal(),
                container(
                    row![
                        roundness_pill(
                            "Square",
                            app.prefs.corner_roundness == CornerRoundness::Square,
                            CornerRoundness::Square,
                            p
                        ),
                        roundness_pill(
                            "Slightly Square",
                            app.prefs.corner_roundness == CornerRoundness::SlightlySquare,
                            CornerRoundness::SlightlySquare,
                            p
                        ),
                        roundness_pill(
                            "Slightly Round",
                            app.prefs.corner_roundness == CornerRoundness::SlightlyRound,
                            CornerRoundness::SlightlyRound,
                            p
                        ),
                        roundness_pill(
                            "Round",
                            app.prefs.corner_roundness == CornerRoundness::Round,
                            CornerRoundness::Round,
                            p
                        ),
                    ]
                    .spacing(4)
                    .padding(4)
                )
                .style(theme::segmented_bar_style(p)),
            ]
                .padding([14, 16])
                .align_y(Alignment::Center),
            )
            .push(theme::subtle_rule(p))
            .push(
                row![
                    column![
                        text("Tray Icon").size(14).color(p.text_primary),
                    text("Follow accent color or use a basic dark/light monochrome icon.")
                        .size(12)
                        .color(p.text_secondary),
                ]
                .spacing(2),
                space::horizontal(),
                container(
                    row![
                        tray_pill(
                            "Accent",
                            app.prefs.tray_icon_style == TrayIconStyle::Accent,
                            TrayIconStyle::Accent,
                            p
                        ),
                        tray_pill(
                            "Monochrome",
                            app.prefs.tray_icon_style == TrayIconStyle::Monochrome,
                            TrayIconStyle::Monochrome,
                            p
                        ),
                    ]
                    .spacing(4)
                    .padding(4)
                )
                .style(theme::segmented_bar_style(p)),
            ]
                .padding([14, 16])
                .align_y(Alignment::Center),
            )
            .push(theme::subtle_rule(p))
            .push(
                row![
                    column![
                        text("Shortcut Icon").size(14).color(p.text_primary),
                    text("Follow OS dark/light monochrome or accent color (Note: desktop icon syncs at startup).")
                        .size(12)
                        .color(p.text_secondary),
                ]
                .spacing(2),
                space::horizontal(),
                container(
                    row![
                        button(text("Accent").size(12).color(
                            if app.prefs.shortcut_icon_style == TrayIconStyle::Accent {
                                p.accent_text
                            } else {
                                p.text_secondary
                            }
                        ))
                        .style(theme::segmented_tab_style(
                            p,
                            app.prefs.shortcut_icon_style == TrayIconStyle::Accent,
                        ))
                        .padding([6, 12])
                        .on_press(Message::SetShortcutIconStyle(TrayIconStyle::Accent)),
                        button(text("Monochrome").size(12).color(
                            if app.prefs.shortcut_icon_style == TrayIconStyle::Monochrome {
                                p.accent_text
                            } else {
                                p.text_secondary
                            }
                        ))
                        .style(theme::segmented_tab_style(
                            p,
                            app.prefs.shortcut_icon_style == TrayIconStyle::Monochrome,
                        ))
                        .padding([6, 12])
                        .on_press(Message::SetShortcutIconStyle(TrayIconStyle::Monochrome)),
                    ]
                    .spacing(4)
                    .padding(4)
                )
                .style(theme::segmented_bar_style(p)),
            ]
                .padding([14, 16])
                .align_y(Alignment::Center),
            )
            .push(theme::subtle_rule(p))
            .push(
                row![
                    column![
                        text("Logo Style").size(14).color(p.text_primary),
                    text("Choose the octopus icon for the tray and desktop shortcut (shortcut updates on next launch).")
                        .size(12)
                        .color(p.text_secondary),
                ]
                .spacing(2),
                space::horizontal(),
                pick_list(
                    LogoStyle::ALL,
                    Some(app.prefs.logo_style),
                    Message::SetLogoStyle,
                )
                .style(theme::cosmic_pick_list_style(p))
                .menu_style(theme::cosmic_menu_style(p))
                .text_size(12)
                .padding([6, 12]),
            ]
                .padding([14, 16])
                .align_y(Alignment::Center),
            ),
    )
    .style(theme::grouped_card_style(p));

    let content = column![
        text("Theme & Appearance")
            .font(p.display_font())
            .size(if p.is_warcraft() {
                tokens::FONT_SECTION
            } else {
                tokens::FONT_HEADING
            })
            .color(p.heading_color()),
        appearance_group,
    ]
    .spacing(tokens::SPACE_MD)
    .padding(tokens::PAD_PAGE);

    container(scrollable(content).height(Length::Fill))
        .style(theme::surface_card_style(p))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn launcher_theme_pill(
    label: &'static str,
    active: bool,
    theme_val: LauncherTheme,
    p: Palette,
) -> Element<'static, Message> {
    button(text(label).size(12))
        .style(theme::segmented_tab_style(p, active))
        .padding([5, 12])
        .on_press(Message::SetLauncherTheme(theme_val))
        .into()
}

fn mode_pill(
    label: &'static str,
    active: bool,
    mode: ThemeMode,
    p: Palette,
) -> Element<'static, Message> {
    button(text(label).size(12))
        .style(theme::segmented_tab_style(p, active))
        .padding([5, 12])
        .on_press(Message::SetModernThemeMode(mode))
        .into()
}

fn roundness_pill(
    label: &'static str,
    active: bool,
    roundness: CornerRoundness,
    p: Palette,
) -> Element<'static, Message> {
    button(text(label).size(12))
        .style(theme::segmented_tab_style(p, active))
        .padding([5, 10])
        .on_press(Message::SetCornerRoundness(roundness))
        .into()
}

fn tray_pill(
    label: &'static str,
    active: bool,
    style: TrayIconStyle,
    p: Palette,
) -> Element<'static, Message> {
    button(text(label).size(12))
        .style(theme::segmented_tab_style(p, active))
        .padding([5, 12])
        .on_press(Message::SetTrayIconStyle(style))
        .into()
}
