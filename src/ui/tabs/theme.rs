use iced::widget::{button, column, container, pick_list, row, scrollable, space, text};
use iced::{Alignment, Element, Length};

use crate::config::{AccentMode, CornerRoundness, LogoStyle, ThemeMode, TitleStyle, TrayIconStyle};
use crate::ui::app::{Message, OctoApp};
use crate::ui::theme::{self, Palette};

pub fn view(app: &OctoApp, p: Palette) -> Element<'_, Message> {
    let appearance_group = container(
        column![
            row![
                column![
                    text("Appearance").size(14).color(p.text_primary),
                    text(if app.background_handle.is_some() {
                        "Dark theme is used while a background artwork is active."
                    } else {
                        "Choose Pure Dark, Light, or follow your OS theme."
                    })
                    .size(12)
                    .color(p.text_secondary),
                ]
                .spacing(2),
                space::horizontal(),
                container(
                    row![
                        mode_pill(
                            "System",
                            app.prefs.theme_mode == ThemeMode::System,
                            ThemeMode::System,
                            p
                        ),
                        mode_pill(
                            "Dark",
                            app.prefs.theme_mode == ThemeMode::Dark,
                            ThemeMode::Dark,
                            p
                        ),
                        mode_pill(
                            "Light",
                            app.prefs.theme_mode == ThemeMode::Light,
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
            theme::subtle_rule(p),
            row![
                column![
                    text("Accent Color").size(14).color(p.text_primary),
                    text("Follows your system accent, active artwork, or pick a preset.")
                        .size(12)
                        .color(p.text_secondary),
                ]
                .spacing(2),
                space::horizontal(),
                row![
                    accent_pill(
                        "Octo",
                        app.prefs.accent_mode == AccentMode::Octo,
                        AccentMode::Octo,
                        p
                    ),
                    accent_pill(
                        "System",
                        app.prefs.accent_mode == AccentMode::System,
                        AccentMode::System,
                        p
                    ),
                    accent_pill(
                        "Artwork",
                        app.prefs.accent_mode == AccentMode::Artwork,
                        AccentMode::Artwork,
                        p
                    ),
                    accent_pill(
                        "Amber",
                        app.prefs.accent_mode == AccentMode::Amber,
                        AccentMode::Amber,
                        p
                    ),
                    accent_pill(
                        "Teal",
                        app.prefs.accent_mode == AccentMode::CosmicTeal,
                        AccentMode::CosmicTeal,
                        p
                    ),
                    accent_pill(
                        "Blue",
                        app.prefs.accent_mode == AccentMode::Blue,
                        AccentMode::Blue,
                        p
                    ),
                    accent_pill(
                        "Green",
                        app.prefs.accent_mode == AccentMode::Green,
                        AccentMode::Green,
                        p
                    ),
                    accent_pill(
                        "Rose",
                        app.prefs.accent_mode == AccentMode::Rose,
                        AccentMode::Rose,
                        p
                    ),
                ]
                .spacing(6),
            ]
            .padding([14, 16])
            .align_y(Alignment::Center),
            theme::subtle_rule(p),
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
            theme::subtle_rule(p),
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
            theme::subtle_rule(p),
            row![
                column![
                    text("Logo Style").size(14).color(p.text_primary),
                    text("Choose the octopus silhouette shown in the header, window, and tray.")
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
            theme::subtle_rule(p),
            row![
                column![
                    text("Title Style").size(14).color(p.text_primary),
                    text("Font style and accent tint for the OctoWoW header title.")
                        .size(12)
                        .color(p.text_secondary),
                ]
                .spacing(2),
                space::horizontal(),
                pick_list(
                    TitleStyle::ALL,
                    Some(app.prefs.title_style),
                    Message::SetTitleStyle,
                )
                .style(theme::cosmic_pick_list_style(p))
                .menu_style(theme::cosmic_menu_style(p))
                .text_size(12)
                .padding([6, 12]),
            ]
            .padding([14, 16])
            .align_y(Alignment::Center),
        ]
        .spacing(0),
    )
    .style(theme::grouped_card_style(p));

    let content = column![
        text("Theme & Appearance").size(15).color(p.text_primary),
        appearance_group,
    ]
    .spacing(12)
    .padding([16, 20]);

    container(scrollable(content).height(Length::Fill))
        .style(theme::surface_card_style(p))
        .width(Length::Fill)
        .height(Length::Fill)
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
        .on_press(Message::SetThemeMode(mode))
        .into()
}

fn accent_pill(
    label: &'static str,
    active: bool,
    accent: AccentMode,
    p: Palette,
) -> Element<'static, Message> {
    button(text(label).size(12))
        .style(theme::segmented_tab_style(p, active))
        .padding([5, 10])
        .on_press(Message::SetAccentMode(accent))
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
