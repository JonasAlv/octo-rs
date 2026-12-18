use iced::widget::{button, column, container, row, scrollable, space, text};
use iced::{Alignment, Element, Length};

use crate::ui::app::{Message, OctoApp};
use crate::ui::theme::{self, Palette, icons, tabler_icon};
use crate::ui::tokens;
use crate::ui::widgets::{cosmic_input_row, cosmic_toggle_row};

pub fn view<'a>(
    app: &'a OctoApp,
    p: Palette,
    top_bar: Element<'a, Message>,
) -> Element<'a, Message> {
    let tweaks_group = container(
        column![
            cosmic_toggle_row(
                "Always auto-loot",
                "Reverses auto-loot behavior to always auto-loot.",
                app.prefs.config.always_auto_loot,
                false,
                p,
                Message::ToggleAutoLoot,
            ),
            theme::subtle_rule(p),
            cosmic_toggle_row(
                "Updated Raid Visuals",
                "Optional ~9 MB download for clearer raid boss ground markers.",
                app.prefs.config.raid_visuals,
                false,
                p,
                Message::ToggleRaidVisuals,
            ),
            theme::subtle_rule(p),
            cosmic_toggle_row(
                "Large Address Aware",
                "Allows the game to use more than 2GB of memory.",
                app.prefs.config.large_address,
                true,
                p,
                Message::ToggleLargeAddress,
            ),
            theme::subtle_rule(p),
            cosmic_input_row(
                "Nameplate range",
                "Visible nameplate distance. [Vanilla: 20] [Classic: 41]",
                &app.nameplate_input,
                false,
                p,
                Message::SetNameplateRange,
            ),
            theme::subtle_rule(p),
            cosmic_input_row(
                "Field of View",
                "Recommended for widescreen. [Vanilla: 90] [Tweaks: 110]",
                &app.fov_input,
                false,
                p,
                Message::SetFov,
            ),
            theme::subtle_rule(p),
            cosmic_input_row(
                "Render distance",
                "Maximum render distance. [Vanilla: 777] [Tweaks: 1500]",
                &app.far_clip_input,
                true,
                p,
                Message::SetFarClip,
            ),
            theme::subtle_rule(p),
            cosmic_input_row(
                "Ground clutter distance",
                "Ground clutter render distance. [Vanilla: 70] [Tweaks: 300]",
                &app.frill_input,
                false,
                p,
                Message::SetFrillDistance,
            ),
            theme::subtle_rule(p),
            cosmic_input_row(
                "Camera distance",
                "Maximum camera zoom-out distance. [Vanilla: 50] [Max: 100]",
                &app.camera_input,
                false,
                p,
                Message::SetCameraDistance,
            ),
            theme::subtle_rule(p),
            cosmic_toggle_row(
                "Background sounds",
                "Allows game sounds to play while the game is minimized.",
                app.prefs.config.sound_in_background,
                true,
                p,
                Message::ToggleSoundInBg,
            ),
        ]
        .spacing(0),
    )
    .style(theme::grouped_card_style(p));

    let content = column![
        top_bar,
        tweaks_group,
        row![
            row![
                tabler_icon(icons::STAR, tokens::ICON_XS).color(p.accent_fg),
                text("Recommended default.")
                    .size(tokens::FONT_CAPTION)
                    .color(p.text_muted),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
            space::horizontal(),
            button(text("Reset Defaults").size(tokens::FONT_BODY))
                .style(theme::outlined_button_style(p))
                .padding(tokens::PAD_BTN)
                .on_press(Message::ResetTweaks),
        ]
        .align_y(Alignment::Center),
    ]
    .spacing(tokens::SPACE_MD)
    .padding(tokens::PAD_PAGE);

    container(scrollable(content).height(Length::Fill))
        .style(theme::surface_card_style(p))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
