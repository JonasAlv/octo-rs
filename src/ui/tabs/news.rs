use iced::widget::{button, column, container, row, scrollable, space, stack, text};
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
    let header = container(stack![
        container(
            text(heading)
                .font(p.display_font())
                .size(if p.is_warcraft() {
                    tokens::FONT_PANEL_TITLE
                } else {
                    tokens::FONT_HEADING
                })
                .color(p.heading_color()),
        )
        .width(Length::Fill)
        .align_x(Alignment::Center)
        .padding([2, 0]),
        container(
            button(tabler_icon(icons::REFRESH, tokens::ICON_MD).color(p.text_secondary))
                .style(theme::ghost_button_style(p))
                .padding([4, 6])
                .on_press(Message::LoadNews),
        )
        .width(Length::Fill)
        .align_x(Alignment::End),
    ])
    .padding([14, 18]);

    let mut body = column![].spacing(0);
    if loading && items.is_empty() {
        body = body.push(
            container(
                text("Loading...")
                    .size(tokens::FONT_BODY)
                    .color(p.text_muted),
            )
            .padding([14, 18]),
        );
    } else if items.is_empty() {
        body = body.push(
            container(
                text("No posts available.")
                    .size(tokens::FONT_BODY)
                    .color(p.text_muted),
            )
            .padding([14, 18]),
        );
    } else {
        for (idx, item) in items.iter().enumerate() {
            if idx > 0 {
                body = body.push(theme::subtle_rule(p));
            }
            let mut card_col = column![
                row![
                    text(item.title.clone())
                        .size(tokens::FONT_HEADING)
                        .color(p.text_primary)
                        .wrapping(text::Wrapping::WordOrGlyph),
                    space::horizontal(),
                    text(format_simple_date(&item.date))
                        .font(p.mono_font())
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
                text(clean_snippet(&item.body))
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
            body = body.push(container(card_col).padding([14, 18]));
        }
    }

    container(column![
        header,
        theme::subtle_rule(p),
        scrollable(body)
            .direction(scrollable::Direction::Vertical(
                scrollable::Scrollbar::new().width(4).scroller_width(4),
            ))
            .height(Length::Fill),
    ])
    .style(theme::surface_card_style(p))
    .width(Length::FillPortion(1))
    .height(Length::Fill)
    .into()
}

fn clean_snippet(raw: &str) -> String {
    raw.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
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
