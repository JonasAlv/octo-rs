mod hd_packs;

use iced::widget::{button, column, container, row, scrollable, space, text, text_input, toggler};
use iced::{Alignment, Element, Length};

use crate::config::SERVER;
use crate::ui::app::{Message, ModsTab, OctoApp};
use crate::ui::theme::{self, Palette, icons, tabler_icon};
use crate::ui::tokens;
use crate::ui::widgets::{accent_text, sub_tab_title, sub_tabs_bar};

pub fn view<'a>(app: &'a OctoApp, p: Palette) -> Element<'a, Message> {
    let mut top_bar = row![
        sub_tabs_bar(
            vec![
                sub_tab_title(
                    "Mods",
                    app.mods_tab == ModsTab::Mods,
                    p,
                    Message::SetModsTab(ModsTab::Mods),
                ),
                sub_tab_title(
                    "HD Mods",
                    app.mods_tab == ModsTab::HdPacks,
                    p,
                    Message::SetModsTab(ModsTab::HdPacks),
                ),
                sub_tab_title(
                    "Tweaks",
                    app.mods_tab == ModsTab::Tweaks,
                    p,
                    Message::SetModsTab(ModsTab::Tweaks),
                ),
            ],
            p,
        ),
        space::horizontal(),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    if app.mods_tab == ModsTab::HdPacks {
        top_bar = top_bar
            .push(
                button(text("Configure Packs").size(12))
                    .style(theme::outlined_button_style(p))
                    .padding([5, 12])
                    .on_press(Message::ToggleHdPackConfig(true)),
            )
            .push(
                button(
                    row![
                        tabler_icon(icons::LINK_EXTERNAL, tokens::ICON_XS).color(p.text_secondary),
                        text("Catalogs").size(12).color(p.text_secondary),
                    ]
                    .spacing(4)
                    .align_y(Alignment::Center),
                )
                .style(theme::ghost_button_style(p))
                .padding([4, 8])
                .on_press(Message::OpenCatalogsDir),
            )
            .push(
                button(tabler_icon(icons::REFRESH, tokens::ICON_SM).color(p.text_secondary))
                    .style(theme::ghost_button_style(p))
                    .padding([4, 8])
                    .on_press(Message::ReloadCatalogs),
            )
            .push(
                button(
                    row![
                        text("Files").size(12).color(p.text_secondary),
                        tabler_icon(icons::LINK_EXTERNAL, tokens::ICON_XS).color(p.text_secondary),
                    ]
                    .spacing(4)
                    .align_y(Alignment::Center),
                )
                .style(theme::ghost_button_style(p))
                .padding([4, 8])
                .on_press(Message::OpenUrl(SERVER.endpoints.hd_index_url.clone())),
            )
            .push(
                button(
                    row![
                        text("README").size(12).color(p.accent_fg),
                        tabler_icon(icons::LINK_EXTERNAL, tokens::ICON_XS).color(p.accent_fg),
                    ]
                    .spacing(4)
                    .align_y(Alignment::Center),
                )
                .style(theme::ghost_button_style(p))
                .padding([4, 8])
                .on_press(Message::OpenUrl(SERVER.endpoints.hd_readme_url.clone())),
            );
    } else if app.mods_tab == ModsTab::Mods {
        top_bar = top_bar
            .push(
                button(
                    row![
                        tabler_icon(icons::ADD, tokens::ICON_XS).color(p.accent_fg),
                        accent_text("Add custom mod", 12, p),
                    ]
                    .spacing(4)
                    .align_y(Alignment::Center),
                )
                .style(theme::ghost_button_style(p))
                .padding([4, 8])
                .on_press(Message::ToggleCustomModForm),
            )
            .push(
                button(
                    row![
                        tabler_icon(icons::LINK_EXTERNAL, tokens::ICON_XS).color(p.text_secondary),
                        text("Catalogs").size(12).color(p.text_secondary),
                    ]
                    .spacing(4)
                    .align_y(Alignment::Center),
                )
                .style(theme::ghost_button_style(p))
                .padding([4, 8])
                .on_press(Message::OpenCatalogsDir),
            )
            .push(
                button(tabler_icon(icons::REFRESH, tokens::ICON_SM).color(p.text_secondary))
                    .style(theme::ghost_button_style(p))
                    .padding([4, 8])
                    .on_press(Message::ReloadCatalogs),
            );
    }

    match app.mods_tab {
        ModsTab::HdPacks => return hd_packs::view(app, p, top_bar.into()),
        ModsTab::Tweaks => return super::tweaks::view(app, p, top_bar.into()),
        ModsTab::Mods => {}
    }

    let mut mod_rows = column![].spacing(0);
    for (idx, m) in app.mods_catalog.iter().enumerate() {
        if idx > 0 {
            mod_rows = mod_rows.push(theme::subtle_rule(p));
        }
        let enabled = if m.id == "octoLoader" {
            app.prefs
                .mods
                .get(&m.id)
                .map_or(app.prefs.use_octoloader, |s| s.enabled)
        } else if m.id == "vanillaFixes" && app.prefs.use_octoloader {
            false
        } else {
            app.prefs
                .mods
                .get(&m.id)
                .map(|s| s.enabled)
                .unwrap_or_else(|| m.id == "vanillaFixes" && app.has_vanilla_fixes)
        };
        let display_version = app
            .mod_releases
            .get(&m.id)
            .map_or(m.version.as_str(), |(v, _)| v.as_str())
            .to_string();
        let mut title_row = row![
            if enabled {
                accent_text(m.name.clone(), tokens::FONT_HEADING, p)
            } else {
                text(m.name.clone())
                    .size(tokens::FONT_HEADING)
                    .color(p.text_primary)
                    .into()
            },
            text(display_version)
                .font(p.mono_font())
                .size(tokens::FONT_CAPTION)
                .color(p.text_muted),
        ]
        .spacing(6)
        .align_y(Alignment::Center);
        if m.recommended {
            title_row =
                title_row.push(tabler_icon(icons::STAR, tokens::ICON_XS).color(p.accent_fg));
        }
        if m.is_custom {
            title_row =
                title_row.push(text("Custom").size(tokens::FONT_CAPTION).color(p.accent_fg));
        }

        let mod_id = m.id.clone();
        let mut row_el = row![
            column![
                title_row,
                text(m.description.clone())
                    .size(tokens::FONT_CAPTION)
                    .color(p.text_secondary),
            ]
            .spacing(3)
            .width(Length::Fill),
        ]
        .spacing(tokens::SPACE_MD)
        .padding(tokens::PAD_CARD)
        .align_y(Alignment::Center);

        if !m.repo_url.is_empty() {
            row_el = row_el.push(
                button(tabler_icon(icons::LINK_EXTERNAL, tokens::ICON_MD).color(p.text_secondary))
                    .style(theme::ghost_button_style(p))
                    .padding(tokens::PAD_ICON_BTN)
                    .on_press(Message::OpenUrl(m.repo_url.clone())),
            );
        }
        row_el = row_el.push(
            toggler(enabled)
                .style(theme::cosmic_toggler_style(p))
                .on_toggle(move |v| Message::ToggleMod(mod_id.clone(), v)),
        );
        mod_rows = mod_rows.push(row_el);
    }

    let dll_group = container(
        column![
            row![
                text("Custom DLL Mods")
                    .size(tokens::FONT_HEADING)
                    .color(p.text_primary),
                space::horizontal(),
                button(text("Add DLL").size(tokens::FONT_BODY))
                    .style(theme::outlined_button_style(p))
                    .padding(tokens::PAD_BTN)
                    .on_press(Message::PickCustomDll),
            ]
            .align_y(Alignment::Center),
            if app.custom_dlls.is_empty() {
                text("Drop a .dll into your game folder or add one above.")
                    .size(tokens::FONT_CAPTION)
                    .color(p.text_muted)
            } else {
                text(app.custom_dlls.join(", "))
                    .size(tokens::FONT_BODY)
                    .color(p.text_secondary)
            },
        ]
        .spacing(tokens::SPACE_SM)
        .padding(tokens::PAD_CARD),
    )
    .style(theme::grouped_card_style(p));

    let custom_mod_form: Element<'_, Message> = if app.show_custom_mod {
        container(
            row![
                text_input("Mod name", &app.custom_mod_name)
                    .style(theme::cosmic_input_style(p))
                    .on_input(Message::SetCustomModName)
                    .width(150)
                    .size(13),
                text_input("DLL (e.g. MyMod.dll)", &app.custom_mod_dll)
                    .style(theme::cosmic_input_style(p))
                    .on_input(Message::SetCustomModDll)
                    .width(170)
                    .size(13),
                text_input("Direct DLL URL (https://...)", &app.custom_mod_url)
                    .style(theme::cosmic_input_style(p))
                    .on_input(Message::SetCustomModUrl)
                    .width(Length::Fill)
                    .size(13),
                button(text("Save").size(13))
                    .style(theme::primary_pill_btn_style(p))
                    .padding([8, 16])
                    .on_press(Message::SubmitCustomMod),
            ]
            .spacing(8)
            .padding(tokens::PAD_CARD)
            .align_y(Alignment::Center),
        )
        .style(theme::grouped_card_style(p))
        .into()
    } else {
        column![].into()
    };

    let content = column![
        top_bar,
        custom_mod_form,
        row![
            tabler_icon(icons::WARNING, 14).color(p.text_secondary),
            text("Enabling custom mods may cause instability depending on your system.")
                .size(12)
                .color(p.text_secondary),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        container(mod_rows).style(theme::grouped_card_style(p)),
        dll_group,
        row![
            tabler_icon(icons::STAR, tokens::ICON_XS).color(p.accent_fg),
            text("Recommended").size(12).color(p.text_muted),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    ]
    .spacing(12)
    .padding([16, 20]);

    container(scrollable(content).height(Length::Fill))
        .style(theme::surface_card_style(p))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
