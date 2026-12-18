use iced::widget::{button, column, container, row, scrollable, space, text, text_input};
use iced::{Alignment, Element, Length};

use crate::core::addons::AddonInfo;
use crate::ui::app::{AddonTab, Message, OctoApp};
use crate::ui::theme::{self, Palette, icons, tabler_icon};
use crate::ui::tokens;
use crate::ui::widgets::{accent_text, sub_tab_title, sub_tabs_bar};

const ADDONS_PER_PAGE: usize = 8;

pub fn view<'a>(app: &'a OctoApp, p: Palette) -> Element<'a, Message> {
    let section_tabs = sub_tabs_bar(
        vec![
            sub_tab_title(
                "Recommended",
                app.addon_tab == AddonTab::Recommended,
                p,
                Message::SetAddonTab(AddonTab::Recommended),
            ),
            sub_tab_title(
                "Available",
                app.addon_tab == AddonTab::Available,
                p,
                Message::SetAddonTab(AddonTab::Available),
            ),
            sub_tab_title(
                "Installed",
                app.addon_tab == AddonTab::Installed,
                p,
                Message::SetAddonTab(AddonTab::Installed),
            ),
        ],
        p,
    );

    let top_bar = row![
        section_tabs,
        space::horizontal(),
        row![
            tabler_icon(icons::SEARCH, 15).color(p.text_secondary),
            text_input("Search addons...", &app.addon_search)
                .style(theme::cosmic_input_style(p))
                .on_input(Message::SetAddonSearch)
                .width(200)
                .size(tokens::FONT_BODY),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
        button(
            row![
                tabler_icon(icons::ADD, tokens::ICON_XS).color(p.accent_fg),
                accent_text("Add custom", tokens::FONT_CAPTION, p),
            ]
            .spacing(4)
            .align_y(Alignment::Center),
        )
        .style(theme::ghost_button_style(p))
        .padding([4, 8])
        .on_press(Message::ToggleCustomAddonForm),
        button(
            row![
                tabler_icon(icons::LINK_EXTERNAL, tokens::ICON_XS).color(p.text_secondary),
                text("Catalogs")
                    .size(tokens::FONT_CAPTION)
                    .color(p.text_secondary),
            ]
            .spacing(4)
            .align_y(Alignment::Center),
        )
        .style(theme::ghost_button_style(p))
        .padding([4, 8])
        .on_press(Message::OpenCatalogsDir),
        button(tabler_icon(icons::REFRESH, tokens::ICON_SM).color(p.text_secondary))
            .style(theme::ghost_button_style(p))
            .padding([4, 8])
            .on_press(Message::LoadAddons),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let q = app.addon_search.trim().to_ascii_lowercase();
    let matches = |a: &&AddonInfo| q.is_empty() || a.name.to_ascii_lowercase().contains(&q);
    let is_rec = |a: &AddonInfo| app.recommended_addons.iter().any(|r| a.name.contains(r));

    let visible_addons: Vec<&AddonInfo> = app
        .addons
        .iter()
        .filter(|a| {
            let in_tab = match app.addon_tab {
                AddonTab::Recommended => is_rec(a),
                AddonTab::Available => !a.installed && !is_rec(a),
                AddonTab::Installed => a.installed,
            };
            in_tab && matches(a)
        })
        .collect();
    let visible_count = visible_addons.len();
    let total_pages = visible_count.div_ceil(ADDONS_PER_PAGE).max(1);
    let page = app.addon_page.min(total_pages - 1);
    let page_addons: Vec<&AddonInfo> = if app.addon_tab == AddonTab::Available {
        let start = page * ADDONS_PER_PAGE;
        visible_addons
            .into_iter()
            .skip(start)
            .take(ADDONS_PER_PAGE)
            .collect()
    } else {
        visible_addons
    };

    let mut list = column![].spacing(0);

    if page_addons.is_empty() {
        let empty_msg = if !q.is_empty() {
            "No addons match your search."
        } else if app.addon_tab == AddonTab::Installed {
            "No addons installed yet."
        } else {
            "No addons available."
        };
        list = list.push(
            container(text(empty_msg).size(tokens::FONT_BODY).color(p.text_muted))
                .padding(tokens::PAD_ROW),
        );
    } else {
        for (idx, addon) in page_addons.iter().enumerate() {
            if idx > 0 {
                list = list.push(theme::subtle_rule(p));
            }
            list = list.push(addon_row(addon, is_rec(addon), p));
        }
    }

    let custom_form: Element<'_, Message> = if app.show_custom_addon {
        container(
            row![
                text_input("Folder name (e.g. MyAddon)", &app.custom_addon_name)
                    .style(theme::cosmic_input_style(p))
                    .on_input(Message::SetCustomAddonName)
                    .width(200)
                    .size(tokens::FONT_BODY),
                text_input("Git URL (https://...)", &app.custom_addon_url)
                    .style(theme::cosmic_input_style(p))
                    .on_input(Message::SetCustomAddonUrl)
                    .width(Length::Fill)
                    .size(tokens::FONT_BODY),
                button(text("Clone").size(tokens::FONT_BODY))
                    .style(theme::primary_pill_btn_style(p))
                    .padding([8, 16])
                    .on_press(Message::SubmitCustomAddon),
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

    let mut bottom_bar = row![
        text(format!("{visible_count} addons"))
            .size(tokens::FONT_CAPTION)
            .color(p.text_muted),
        space::horizontal(),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    if app.addon_tab == AddonTab::Available {
        bottom_bar = bottom_bar
            .push(
                text(format!("Page {} of {}", page + 1, total_pages))
                    .size(12)
                    .color(p.text_muted),
            )
            .push(
                button(text("Prev").size(12))
                    .style(theme::outlined_button_style(p))
                    .padding([4, 10])
                    .on_press_maybe(
                        (page > 0).then_some(Message::SetAddonPage(page.saturating_sub(1))),
                    ),
            )
            .push(
                button(text("Next").size(12))
                    .style(theme::outlined_button_style(p))
                    .padding([4, 10])
                    .on_press_maybe(
                        (page + 1 < total_pages).then_some(Message::SetAddonPage(page + 1)),
                    ),
            );
    }

    let content = column![
        top_bar,
        custom_form,
        scrollable(container(list).style(theme::grouped_card_style(p))).height(Length::Fill),
        bottom_bar,
    ]
    .spacing(tokens::SPACE_MD)
    .padding(tokens::PAD_PAGE);

    container(content)
        .style(theme::surface_card_style(p))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn addon_row(addon: &AddonInfo, recommended: bool, p: Palette) -> Element<'static, Message> {
    let has_missing_deps = !addon.missing_deps.is_empty();
    let info_icon = if has_missing_deps {
        tabler_icon(icons::WARNING, tokens::ICON_LG).color(p.warning)
    } else {
        tabler_icon(icons::HELP_CIRCLE, tokens::ICON_LG).color(p.text_muted)
    };

    let action_btn = if addon.installed {
        button(tabler_icon(icons::TRASH, tokens::ICON_LG).color(p.danger))
            .style(theme::ghost_button_style(p))
            .padding(tokens::PAD_ICON_BTN)
            .on_press(Message::RemoveAddon(addon.name.clone()))
    } else {
        button(tabler_icon(icons::CLOUD_DOWNLOAD, tokens::ICON_LG).color(p.accent_fg))
            .style(theme::ghost_button_style(p))
            .padding(tokens::PAD_ICON_BTN)
            .on_press(Message::InstallAddon(
                addon.name.clone(),
                addon.git_url.clone(),
                addon.branch.clone(),
            ))
    };

    let missing_label: Element<'_, Message> = if has_missing_deps {
        text("Missing dependencies")
            .size(tokens::FONT_CAPTION)
            .color(p.warning)
            .into()
    } else {
        space::horizontal().width(0).into()
    };

    row![
        button(info_icon)
            .style(theme::ghost_button_style(p))
            .padding([4, 6])
            .on_press(Message::SelectAddonDetail(Some(Box::new(addon.clone())))),
        row![
            if addon.installed {
                accent_text(addon.display_title.clone(), tokens::FONT_HEADING, p)
            } else {
                text(addon.display_title.clone())
                    .size(tokens::FONT_HEADING)
                    .color(p.text_primary)
                    .into()
            },
            if recommended {
                Element::from(tabler_icon(icons::STAR, tokens::ICON_XS).color(p.accent_fg))
            } else {
                space::horizontal().width(0).into()
            },
            button(tabler_icon(icons::GIT_FORK, tokens::ICON_SM).color(p.text_muted))
                .style(theme::ghost_button_style(p))
                .padding([2, 4])
                .on_press(Message::OpenUrl(addon.git_url.clone())),
        ]
        .spacing(tokens::SPACE_XS)
        .align_y(Alignment::Center)
        .width(Length::FillPortion(3)),
        text(addon.description.clone().unwrap_or_default())
            .size(tokens::FONT_CAPTION)
            .color(p.text_secondary)
            .width(Length::FillPortion(5)),
        missing_label,
        action_btn,
    ]
    .spacing(10)
    .padding(tokens::PAD_ROW)
    .align_y(Alignment::Center)
    .into()
}
