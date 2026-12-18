use iced::widget::{
    button, column, container, image, responsive, row, scrollable, space, text, text_input,
};
use iced::{Alignment, ContentFit, Element, Length};

use crate::config::SERVER;
use crate::core::artwork::ArtworkItem;
use crate::ui::app::{Message, OctoApp};
use crate::ui::theme::{self, Palette, icons, tabler_icon};
use crate::ui::tokens;
use crate::ui::widgets::accent_text;

pub const ARTWORKS_PER_PAGE: usize = 6;

pub fn filtered_artworks(app: &OctoApp) -> Vec<&ArtworkItem> {
    let q = app.artwork_search.trim().to_ascii_lowercase();
    app.artworks
        .iter()
        .filter(|item| {
            q.is_empty()
                || item.title.to_ascii_lowercase().contains(&q)
                || item.artist_name.to_ascii_lowercase().contains(&q)
        })
        .collect()
}

pub fn view(app: &OctoApp, p: Palette) -> Element<'_, Message> {
    let filtered = filtered_artworks(app);
    let total_items = filtered.len();
    let total_pages = total_items.div_ceil(ARTWORKS_PER_PAGE).max(1);
    let page = app.artwork_page.min(total_pages - 1);
    let start = page * ARTWORKS_PER_PAGE;
    let page_items: Vec<&ArtworkItem> = filtered
        .into_iter()
        .skip(start)
        .take(ARTWORKS_PER_PAGE)
        .collect();

    let mut header = row![
        text("Official Artworks")
            .font(p.display_font())
            .size(if p.is_warcraft() {
                tokens::FONT_SECTION
            } else {
                tokens::FONT_HEADING
            })
            .color(p.heading_color()),
        button(tabler_icon(icons::LINK_EXTERNAL, 14).color(p.accent_fg))
            .style(theme::ghost_button_style(p))
            .padding([4, 6])
            .on_press(Message::OpenUrl(SERVER.endpoints.artworks_url.clone())),
        space::horizontal(),
        row![
            tabler_icon(icons::SEARCH, 15).color(p.text_secondary),
            text_input("Search title or artist...", &app.artwork_search)
                .style(theme::cosmic_input_style(p))
                .on_input(Message::SetArtworkSearch)
                .width(210)
                .size(13),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let missing_thumbs = app.missing_artworks_count;
    if let Some((done, total)) = app.downloading_all_thumbs {
        header = header.push(
            button(text(format!("Downloading {done}/{total}")).size(12))
                .style(theme::outlined_button_style(p))
                .padding([5, 12]),
        );
    } else if missing_thumbs > 0 {
        header = header.push(
            button(text("Download Artworks").size(12))
                .style(theme::outlined_button_style(p))
                .padding([5, 12])
                .on_press(Message::DownloadAllArtworkThumbs),
        );
    }

    if app.prefs.background_artwork.is_some() {
        header = header.push(
            button(text("Clear Background").size(12))
                .style(theme::outlined_button_style(p))
                .padding([5, 12])
                .on_press(Message::SetBackgroundArtwork(None)),
        );
    }

    header = header.push(
        button(tabler_icon(icons::REFRESH, 14).color(p.text_secondary))
            .style(theme::ghost_button_style(p))
            .padding([4, 8])
            .on_press(Message::RefreshArtworks),
    );

    let body: Element<'_, Message> = if app.artworks_loading {
        container(
            text("Loading official artworks...")
                .size(13)
                .color(p.text_muted),
        )
        .padding(20)
        .into()
    } else if app.artworks.is_empty() {
        container(
            text("No artworks loaded. Click refresh to fetch from octowow.st/artworks.")
                .size(13)
                .color(p.text_muted),
        )
        .padding(20)
        .into()
    } else if page_items.is_empty() {
        container(
            text("No artworks match your search.")
                .size(13)
                .color(p.text_muted),
        )
        .padding(20)
        .into()
    } else {
        responsive(move |size| {
            let cols = if size.width < 560.0 {
                1
            } else if size.width < 820.0 {
                2
            } else {
                3
            };
            let mut grid = column![].spacing(14).padding(iced::Padding {
                top: 0.0,
                right: 10.0,
                bottom: 4.0,
                left: 0.0,
            });
            for chunk in page_items.chunks(cols) {
                let mut r = row![].spacing(14);
                for item in chunk {
                    r = r.push(artwork_card(app, item, p));
                }
                for _ in 0..(cols - chunk.len()) {
                    r = r.push(space().width(Length::Fill));
                }
                grid = grid.push(r);
            }
            scrollable(grid).height(Length::Fill).into()
        })
        .into()
    };

    let footer = row![
        text(format!(
            "Page {} of {} ({} illustrations)",
            page + 1,
            total_pages,
            total_items
        ))
        .size(12)
        .color(p.text_muted),
        space::horizontal(),
        button(text("Prev").size(12))
            .style(theme::outlined_button_style(p))
            .padding([5, 12])
            .on_press_maybe((page > 0).then_some(Message::SetArtworkPage(page.saturating_sub(1)))),
        button(text("Next").size(12))
            .style(theme::outlined_button_style(p))
            .padding([5, 12])
            .on_press_maybe((page + 1 < total_pages).then_some(Message::SetArtworkPage(page + 1))),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let content = column![header, body, footer]
        .spacing(12)
        .padding([16, 20])
        .height(Length::Fill);

    container(content)
        .style(theme::surface_card_style(p))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn artwork_card<'a>(app: &'a OctoApp, item: &'a ArtworkItem, p: Palette) -> Element<'a, Message> {
    let downloading_pct = app
        .downloading_artwork
        .as_ref()
        .filter(|(id, _, _)| id == &item.id)
        .map(|(_, pct, _)| *pct);
    let is_cached = app.cached_artwork_ids.contains(&item.id);
    let is_active = downloading_pct.is_none()
        && app.background_handle.is_some()
        && app.prefs.background_artwork.as_deref() == Some(item.id.as_str());

    let preview_inner: Element<'a, Message> = if let Some(handle) = app.artwork_thumbs.get(&item.id)
    {
        container(
            image(handle.clone())
                .width(Length::Fill)
                .height(Length::Fill)
                .content_fit(ContentFit::Contain),
        )
        .width(Length::Fill)
        .height(108)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .clip(true)
        .into()
    } else {
        let placeholder_label = if let Some(pct) = downloading_pct {
            format!("Downloading {pct}%...")
        } else if is_cached {
            "Loading...".to_string()
        } else {
            "Click to download".to_string()
        };
        container(text(placeholder_label).size(11).color(p.text_muted))
            .width(Length::Fill)
            .height(108)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .style(theme::elevated_placeholder_style(p))
            .into()
    };

    let preview = container(
        button(preview_inner)
            .style(theme::ghost_button_style(p))
            .padding(0)
            .width(Length::Fill)
            .on_press_maybe(
                (downloading_pct.is_none() && !is_cached)
                    .then(|| Message::DownloadArtwork(item.id.clone())),
            ),
    )
    .padding(iced::Padding {
        top: 10.0,
        right: 10.0,
        bottom: 0.0,
        left: 10.0,
    });

    let artist_el: Element<'a, Message> = if let Some(ref url) = item.artist_url {
        container(
            button(
                row![
                    accent_text(&item.artist_name, tokens::FONT_CAPTION, p),
                    tabler_icon(icons::LINK_EXTERNAL, tokens::ICON_XS).color(p.accent_fg),
                ]
                .spacing(4)
                .align_y(Alignment::Center),
            )
            .style(theme::ghost_button_style(p))
            .padding([2, 0])
            .on_press(Message::OpenUrl(url.clone())),
        )
        .width(Length::Fill)
        .into()
    } else {
        container(
            text(&item.artist_name)
                .size(tokens::FONT_CAPTION)
                .color(p.text_secondary)
                .wrapping(text::Wrapping::WordOrGlyph),
        )
        .width(Length::Fill)
        .into()
    };

    let action_btn = if let Some(pct) = downloading_pct {
        button(
            text(format!("{pct}%"))
                .size(12)
                .wrapping(text::Wrapping::None),
        )
        .style(theme::outlined_button_style(p))
        .padding([5, 10])
    } else if is_active {
        button(text("Active").size(12).wrapping(text::Wrapping::None))
            .style(theme::primary_pill_btn_style(p))
            .padding([5, 10])
            .on_press(Message::SetBackgroundArtwork(None))
    } else {
        button(
            text("Set Background")
                .size(12)
                .wrapping(text::Wrapping::None),
        )
        .style(theme::outlined_button_style(p))
        .padding([5, 10])
        .on_press(Message::SetBackgroundArtwork(Some(item.id.clone())))
    };

    container(
        column![
            preview,
            column![
                text(&item.title)
                    .size(tokens::FONT_HEADING)
                    .color(p.text_primary)
                    .wrapping(text::Wrapping::WordOrGlyph),
                row![artist_el, action_btn]
                    .spacing(8)
                    .align_y(Alignment::Center),
            ]
            .spacing(6)
            .padding([10, 12]),
        ]
        .spacing(0),
    )
    .width(Length::Fill)
    .style(theme::grouped_card_style(p))
    .into()
}
