use iced::widget::{button, column, container, row, scrollable, space, text};
use iced::{Alignment, Element, Length};

use crate::core::addons::AddonInfo;
use crate::ui::app::Message;
use crate::ui::theme::{self, Palette, icons, tabler_icon};
use crate::ui::tokens;
use crate::ui::widgets::accent_text;
use crate::ui::widgets::circle_btn;

pub fn view<'a>(addon: &'a AddonInfo, p: Palette) -> Element<'a, Message> {
    let mut deps_col = column![].spacing(tokens::SPACE_XS);
    if addon.required_deps.is_empty() && addon.optional_deps.is_empty() {
        deps_col = deps_col.push(text("None").size(tokens::FONT_CAPTION).color(p.text_muted));
    } else {
        for dep in &addon.required_deps {
            let is_missing = addon
                .missing_deps
                .iter()
                .any(|m| m.eq_ignore_ascii_case(dep));
            deps_col = deps_col.push(
                row![
                    text(format!("• {dep}"))
                        .size(tokens::FONT_CAPTION)
                        .color(if is_missing { p.danger } else { p.text_primary }),
                    if is_missing {
                        text(" (missing)")
                            .size(tokens::FONT_CAPTION)
                            .color(p.danger)
                    } else {
                        text("").size(tokens::FONT_CAPTION)
                    },
                ]
                .spacing(tokens::SPACE_XS),
            );
        }
        for dep in &addon.optional_deps {
            deps_col = deps_col.push(
                row![
                    text(format!("• {dep}"))
                        .size(tokens::FONT_CAPTION)
                        .color(p.text_secondary),
                    text(" (optional)")
                        .size(tokens::FONT_CAPTION)
                        .color(p.text_muted),
                ]
                .spacing(tokens::SPACE_XS),
            );
        }
    }

    let modal_card = container(
        column![
            row![
                text(&addon.display_title)
                    .font(p.display_font())
                    .size(tokens::FONT_MODAL_TITLE)
                    .color(p.heading_color()),
                space::horizontal(),
                circle_btn(icons::CLOSE, p, Message::SelectAddonDetail(None)),
            ]
            .align_y(Alignment::Center),
            theme::subtle_rule(p),
            text(
                addon
                    .description
                    .as_deref()
                    .unwrap_or("No description available.")
            )
            .size(tokens::FONT_BODY)
            .color(p.text_primary),
            column![
                row![
                    text("Source: ")
                        .size(tokens::FONT_CAPTION)
                        .color(p.text_muted),
                    button(
                        row![
                            accent_text("Open repository", tokens::FONT_CAPTION, p),
                            tabler_icon(icons::LINK_EXTERNAL, tokens::ICON_XS).color(p.accent_fg),
                        ]
                        .spacing(tokens::SPACE_XS)
                        .align_y(Alignment::Center)
                    )
                    .style(theme::ghost_button_style(p))
                    .padding([0, 4])
                    .on_press(Message::OpenUrl(addon.git_url.clone())),
                ]
                .align_y(Alignment::Center),
                row![
                    text("Author: ")
                        .size(tokens::FONT_CAPTION)
                        .color(p.text_muted),
                    text(addon.author.as_deref().unwrap_or(&addon.owner))
                        .size(tokens::FONT_CAPTION)
                        .color(p.text_secondary),
                ],
                row![
                    text("Version: ")
                        .size(tokens::FONT_CAPTION)
                        .color(p.text_muted),
                    text(addon.version.as_deref().unwrap_or("Unknown"))
                        .size(tokens::FONT_CAPTION)
                        .color(p.text_secondary),
                ],
            ]
            .spacing(tokens::SPACE_XS),
            text("Dependencies:")
                .size(tokens::FONT_CAPTION)
                .color(p.text_muted),
            scrollable(deps_col).height(Length::Shrink),
        ]
        .spacing(tokens::SPACE_MD)
        .padding(20),
    )
    .width(500)
    .style(theme::surface_card_style(p));

    container(modal_card)
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(theme::modal_backdrop_style)
        .into()
}
