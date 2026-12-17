use iced::widget::{button, column, container, row, scrollable, space, text};
use iced::{Alignment, Element, Length};

use crate::ui::app::{Message, OctoApp};
use crate::ui::theme::{self, Palette};
use crate::ui::tokens;
use crate::ui::widgets::{accent_text, cosmic_input_row, cosmic_toggle_row};

pub fn view(app: &OctoApp, p: Palette) -> Element<'_, Message> {
    let general_group = container(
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
        ]
        .spacing(0),
    )
    .style(theme::grouped_card_style(p));

    let camera_group = container(
        column![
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
        ]
        .spacing(0),
    )
    .style(theme::grouped_card_style(p));

    let sound_group = container(cosmic_toggle_row(
        "Background sounds",
        "Allows game sounds to play while the game is minimized.",
        app.prefs.config.sound_in_background,
        true,
        p,
        Message::ToggleSoundInBg,
    ))
    .style(theme::grouped_card_style(p));

    let content = column![
        text("General")
            .size(tokens::FONT_HEADING)
            .color(p.text_secondary),
        general_group,
        text("Camera")
            .size(tokens::FONT_HEADING)
            .color(p.text_secondary),
        camera_group,
        text("Sounds")
            .size(tokens::FONT_HEADING)
            .color(p.text_secondary),
        sound_group,
        row![
            row![
                accent_text("Highlighted", tokens::FONT_CAPTION, p),
                text(" options are recommended and enabled by default.")
                    .size(tokens::FONT_CAPTION)
                    .color(p.text_muted),
            ],
            space::horizontal(),
            button(text("Reset Defaults").size(tokens::FONT_BODY))
                .style(theme::outlined_button_style(p))
                .padding(tokens::PAD_BTN)
                .on_press(Message::ResetTweaks),
        ]
        .align_y(Alignment::Center),
    ]
    .spacing(tokens::SPACE_MD)
    .padding([16, 20]);

    container(scrollable(content).height(Length::Fill))
        .style(theme::surface_card_style(p))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
