mod hd_packs;

use iced::widget::{button, column, container, row, scrollable, space, text, toggler};
use iced::{Alignment, Element, Length};

use crate::core::hd_packs::{HD_INDEX_URL, HD_README_URL};
use crate::core::mods::BUILTIN_MODS;
use crate::ui::app::{Message, ModsTab, OctoApp};
use crate::ui::theme::{self, Palette, icons, tabler_icon};
use crate::ui::tokens;
use crate::ui::widgets::accent_text;

pub fn view<'a>(app: &'a OctoApp, p: Palette) -> Element<'a, Message> {
    let tab_btn = |label: &'static str, tab: ModsTab| {
        let active = app.mods_tab == tab;
        button(text(label).size(13).color(if active {
            p.accent_text
        } else {
            p.text_secondary
        }))
        .style(theme::segmented_tab_style(p, active))
        .padding([6, 14])
        .on_press(Message::SetModsTab(tab))
    };

    let mut top_bar = row![
        container(
            row![
                tab_btn("Mods", ModsTab::Mods),
                tab_btn("HD Mod Packs", ModsTab::HdPacks),
            ]
            .spacing(4)
            .align_y(Alignment::Center),
        )
        .style(theme::segmented_bar_style(p))
        .padding(4),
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
                        text("Files").size(12).color(p.text_secondary),
                        tabler_icon(icons::LINK_EXTERNAL, tokens::ICON_XS).color(p.text_secondary),
                    ]
                    .spacing(4)
                    .align_y(Alignment::Center),
                )
                .style(theme::ghost_button_style(p))
                .padding([4, 8])
                .on_press(Message::OpenUrl(HD_INDEX_URL.to_string())),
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
                .on_press(Message::OpenUrl(HD_README_URL.to_string())),
            );
    }

    if app.mods_tab == ModsTab::HdPacks {
        return hd_packs::view(app, p, top_bar.into());
    }

    let mut mod_rows = column![].spacing(0);
    for (idx, m) in BUILTIN_MODS.iter().enumerate() {
        if idx > 0 {
            mod_rows = mod_rows.push(theme::subtle_rule(p));
        }
        let enabled = if m.id == "octoLoader" {
            app.prefs
                .mods
                .get(m.id)
                .map_or(app.prefs.use_octoloader, |s| s.enabled)
        } else if m.id == "vanillaFixes" && app.prefs.use_octoloader {
            false
        } else {
            app.prefs
                .mods
                .get(m.id)
                .map(|s| s.enabled)
                .unwrap_or_else(|| m.id == "vanillaFixes" && app.has_vanilla_fixes)
        };
        let display_version = app
            .mod_releases
            .get(m.id)
            .map_or(m.version, |(v, _)| v.as_str())
            .to_string();
        let title_row = row![
            if m.recommended {
                accent_text(m.name, tokens::FONT_HEADING, p)
            } else {
                text(m.name)
                    .size(tokens::FONT_HEADING)
                    .color(p.text_primary)
                    .into()
            },
            text(display_version)
                .size(tokens::FONT_CAPTION)
                .color(p.text_muted),
        ]
        .spacing(6)
        .align_y(Alignment::Center);

        mod_rows = mod_rows.push(
            row![
                column![
                    title_row,
                    text(m.description)
                        .size(tokens::FONT_CAPTION)
                        .color(p.text_secondary),
                ]
                .spacing(3)
                .width(Length::Fill),
                button(tabler_icon(icons::LINK_EXTERNAL, tokens::ICON_MD).color(p.text_secondary))
                    .style(theme::ghost_button_style(p))
                    .padding(tokens::PAD_ICON_BTN)
                    .on_press(Message::OpenUrl(m.repo_url.to_string())),
                toggler(enabled)
                    .style(theme::cosmic_toggler_style(p))
                    .on_toggle(move |v| Message::ToggleMod(m.id, v)),
            ]
            .spacing(tokens::SPACE_MD)
            .padding(tokens::PAD_CARD)
            .align_y(Alignment::Center),
        );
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

    let content = column![
        top_bar,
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
            accent_text("Highlighted", 12, p),
            text(" mods are recommended.").size(12).color(p.text_muted),
        ],
    ]
    .spacing(12)
    .padding([16, 20]);

    container(scrollable(content).height(Length::Fill))
        .style(theme::surface_card_style(p))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
