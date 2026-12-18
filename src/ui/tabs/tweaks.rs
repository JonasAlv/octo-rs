use egui::{Align, Layout, RichText, Ui};

use crate::ui::app::{Message, OctoApp};
use crate::ui::theme::{Palette, icons};
use crate::ui::tokens;
use crate::ui::widgets::{icon_text, input_row, outlined_button, subtle_rule, toggle_row};

pub fn ui(app: &mut OctoApp, ui: &mut Ui, p: Palette) {
    subtle_rule(ui, p);
    if let Some(v) = toggle_row(
        ui,
        "Always auto-loot",
        "Reverses auto-loot behavior to always auto-loot.",
        app.prefs.config.always_auto_loot,
        false,
        p,
    ) {
        app.emit(Message::ToggleAutoLoot(v));
    }
    subtle_rule(ui, p);
    if let Some(v) = toggle_row(
        ui,
        "Updated Raid Visuals",
        "Optional ~9 MB download for clearer raid boss ground markers.",
        app.prefs.config.raid_visuals,
        false,
        p,
    ) {
        app.emit(Message::ToggleRaidVisuals(v));
    }
    subtle_rule(ui, p);
    if let Some(v) = toggle_row(
        ui,
        "Large Address Aware",
        "Allows the game to use more than 2GB of memory.",
        app.prefs.config.large_address,
        true,
        p,
    ) {
        app.emit(Message::ToggleLargeAddress(v));
    }
    subtle_rule(ui, p);
    let mut nameplate = app.nameplate_input.clone();
    if input_row(
        ui,
        "Nameplate range",
        "Visible nameplate distance. [Vanilla: 20] [Classic: 41]",
        &mut nameplate,
        false,
        p,
    ) {
        app.emit(Message::SetNameplateRange(nameplate));
    }
    subtle_rule(ui, p);
    let mut fov = app.fov_input.clone();
    if input_row(
        ui,
        "Field of View",
        "Recommended for widescreen. [Vanilla: 90] [Tweaks: 110]",
        &mut fov,
        false,
        p,
    ) {
        app.emit(Message::SetFov(fov));
    }
    subtle_rule(ui, p);
    let mut far_clip = app.far_clip_input.clone();
    if input_row(
        ui,
        "Render distance",
        "Maximum render distance. [Vanilla: 777] [Tweaks: 1500]",
        &mut far_clip,
        true,
        p,
    ) {
        app.emit(Message::SetFarClip(far_clip));
    }
    subtle_rule(ui, p);
    let mut frill = app.frill_input.clone();
    if input_row(
        ui,
        "Ground clutter distance",
        "Ground clutter render distance. [Vanilla: 70] [Tweaks: 300]",
        &mut frill,
        false,
        p,
    ) {
        app.emit(Message::SetFrillDistance(frill));
    }
    subtle_rule(ui, p);
    let mut camera = app.camera_input.clone();
    if input_row(
        ui,
        "Camera distance",
        "Maximum camera zoom-out distance. [Vanilla: 50] [Max: 100]",
        &mut camera,
        false,
        p,
    ) {
        app.emit(Message::SetCameraDistance(camera));
    }
    subtle_rule(ui, p);
    if let Some(v) = toggle_row(
        ui,
        "Background sounds",
        "Allows game sounds to play while the game is minimized.",
        app.prefs.config.sound_in_background,
        true,
        p,
    ) {
        app.emit(Message::ToggleSoundInBg(v));
    }
    subtle_rule(ui, p);

    ui.add_space(tokens::SPACE_SM);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.label(icon_text(icons::STAR, tokens::ICON_XS, p.accent_fg));
        ui.label(
            RichText::new("Recommended default.")
                .size(tokens::FONT_CAPTION)
                .color(p.text_muted),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if outlined_button(ui, "Reset Defaults", p, true).clicked() {
                app.emit(Message::ResetTweaks);
            }
        });
    });
}
