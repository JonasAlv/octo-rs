use iced::widget::{button, column, container, row, scrollable, space, text};
use iced::{Alignment, Element, Length};

use crate::core::news::NewsItem;
use crate::ui::app::{Message, OctoApp};
use crate::ui::theme::{self, Palette, icons, tabler_icon};
use crate::ui::tokens;
use crate::ui::widgets::accent_text;

pub fn view(app: &OctoApp, p: Palette) -> Element<'_, Message> {
    let left_card = news_column_card("Announcements", &app.announcements, app.news_loading, p);
    let right_card = news_column_card("Patch Notes", &app.patch_notes, app.news_loading, p);

    row![left_card, right_card]
        .spacing(tokens::SPACE_LG)
        .height(Length::Fill)
        .into()
}

fn news_column_card<'a>(
    heading: &'static str,
    items: &'a [NewsItem],
    loading: bool,
    p: Palette,
) -> Element<'a, Message> {
    let header = row![
        text(heading).size(tokens::FONT_TITLE).color(p.text_primary),
        space::horizontal(),
        button(tabler_icon(icons::REFRESH, tokens::ICON_MD).color(p.text_secondary))
            .style(theme::ghost_button_style(p))
            .padding([4, 6])
            .on_press(Message::LoadNews),
    ]
    .align_y(Alignment::Center)
    .padding([14, 18]);

    let mut body = column![].spacing(tokens::SPACE_MD).padding([14, 18]);
    if loading && items.is_empty() {
        body = body.push(
            text("Loading...")
                .size(tokens::FONT_BODY)
                .color(p.text_muted),
        );
    } else if items.is_empty() {
        body = body.push(
            text("No posts available.")
                .size(tokens::FONT_BODY)
                .color(p.text_muted),
        );
    } else {
        for item in items {
            let mut card_col = column![
                row![
                    accent_text(&item.title, tokens::FONT_HEADING, p),
                    space::horizontal(),
                    text(format_simple_date(&item.date))
                        .size(tokens::FONT_CAPTION)
                        .color(p.text_muted),
                ]
                .align_y(Alignment::Center),
            ]
            .spacing(tokens::SPACE_XS);

            if let Some(author) = &item.author {
                card_col = card_col.push(
                    text(format!("by {author}"))
                        .size(tokens::FONT_CAPTION)
                        .color(p.text_muted),
                );
            }
            card_col = card_col.push(
                text(&item.body)
                    .size(tokens::FONT_BODY)
                    .color(p.text_primary),
            );
            if let Some(url) = &item.url {
                card_col = card_col.push(
                    button(
                        row![
                            tabler_icon(icons::LINK_EXTERNAL, tokens::ICON_SM).color(p.accent_fg),
                            accent_text("Read more", tokens::FONT_CAPTION, p),
                        ]
                        .spacing(5)
                        .align_y(Alignment::Center),
                    )
                    .style(theme::ghost_button_style(p))
                    .padding([2, 0])
                    .on_press(Message::OpenUrl(url.clone())),
                );
            }
            body = body.push(
                container(card_col)
                    .padding([12, 14])
                    .style(theme::grouped_card_style(p)),
            );
        }
    }

    container(column![
        header,
        theme::subtle_rule(p),
        scrollable(body).height(Length::Fill),
    ])
    .style(theme::surface_card_style(p))
    .width(Length::FillPortion(1))
    .height(Length::Fill)
    .into()
}

fn format_simple_date(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(trimmed) {
        return dt.format("%b %d, %Y").to_string();
    }
    if let Ok(dt) = chrono::DateTime::parse_from_rfc2822(trimmed) {
        return dt.format("%b %d, %Y").to_string();
    }
    trimmed.split('T').next().unwrap_or(trimmed).to_string()
}
