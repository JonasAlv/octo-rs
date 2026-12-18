use egui::{Align, Layout, RichText, Ui};

use crate::ui::app::{Message, OctoApp};
use crate::ui::theme::{Palette, icons};
use crate::ui::tokens;
use crate::ui::widgets::{accent_label, ghost_icon_button, icon_text, subtle_rule, toggle_switch};

pub fn ui(app: &OctoApp, ui: &mut Ui, p: Palette) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.label(icon_text(icons::WARNING, tokens::ICON_SM, p.text_secondary));
        ui.label(
            RichText::new(
                "Toggling off keeps .mpq.disabled on disk; use Trash icon to delete files. Each file is SHA-256 verified.",
            )
            .size(tokens::FONT_CAPTION)
            .color(p.text_secondary),
        );
    });
    ui.add_space(tokens::SPACE_SM);

    subtle_rule(ui, p);
    for (idx, pack) in app.hd_packs_catalog.iter().enumerate() {
        if idx > 0 {
            subtle_rule(ui, p);
        }
        let installed = app.hd_disk_state.is_pack_installed(pack);
        let on_disk = app.hd_disk_state.is_pack_on_disk(pack);
        let pack_version = app.hd_release.as_deref().unwrap_or(pack.version.as_str());
        let mut val = installed;

        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(16, 11))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.set_max_width((ui.available_width() - 90.0).max(160.0));
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            if installed {
                                accent_label(ui, &pack.name, tokens::FONT_HEADING, p);
                            } else {
                                ui.label(
                                    RichText::new(&pack.name)
                                        .size(tokens::FONT_HEADING)
                                        .color(p.text_primary),
                                );
                            }
                            ui.label(
                                RichText::new(format!("{} · {}", pack_version, pack.size_label))
                                    .font(p.mono_font_id(tokens::FONT_CAPTION))
                                    .color(p.text_muted),
                            );
                            if pack.recommended {
                                ui.label(icon_text(icons::STAR, tokens::ICON_XS, p.accent_fg));
                            }
                            if pack.is_custom {
                                ui.label(
                                    RichText::new("Custom")
                                        .size(tokens::FONT_CAPTION)
                                        .color(p.accent_fg),
                                );
                            }
                        });
                        ui.label(
                            RichText::new(&pack.description)
                                .size(tokens::FONT_CAPTION)
                                .color(p.text_secondary),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        if toggle_switch(ui, &mut val, p).changed() {
                            app.emit(Message::ToggleHdPack(pack.id.clone(), val));
                        }
                        if on_disk
                            && ghost_icon_button(ui, icons::TRASH, tokens::ICON_SM, p.danger, p)
                                .clicked()
                        {
                            app.emit(Message::DeleteHdPack(pack.id.clone()));
                        }
                    });
                });
            });
    }
    subtle_rule(ui, p);

    ui.add_space(tokens::SPACE_SM);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        accent_label(ui, "OctoWoW HD Core", tokens::FONT_CAPTION, p);
        ui.label(
            RichText::new(
                " installs character & creature models + HDSwitch; optional packs stack on top.",
            )
            .size(tokens::FONT_CAPTION)
            .color(p.text_muted),
        );
    });
}
