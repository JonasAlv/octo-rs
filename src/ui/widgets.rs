use iced::widget::{button, column, container, mouse_area, row, space, text, text_input, toggler};
use iced::{Alignment, Element, Length, mouse, window};

use crate::ui::app::{Message, OctoApp, Tab};
use crate::ui::theme::{self, Palette, icons, tabler_icon};
use crate::ui::tokens;

pub fn seg_tab(
    label: &'static str,
    active: bool,
    tab: Tab,
    p: Palette,
) -> Element<'static, Message> {
    if p.nav_style == crate::config::theme::NavStyle::PillBar {
        return button(text(label).size(tokens::FONT_BODY))
            .style(theme::segmented_tab_style(p, active))
            .padding(tokens::PAD_BTN)
            .on_press(Message::SelectTab(tab))
            .into();
    }
    let shadow_alpha = if p.is_dark { 0.65 } else { 0.24 };
    let shadow_color = iced::Color::from_rgba(0.0, 0.0, 0.0, shadow_alpha);
    let label_stack = iced::widget::stack![
        container(
            text(label)
                .font(theme::WOW_FONT)
                .size(tokens::FONT_NAV_TAB)
                .color(shadow_color),
        )
        .padding(iced::Padding {
            top: 1.0,
            right: 0.0,
            bottom: 0.0,
            left: 1.0,
        }),
        container(text(label).font(theme::WOW_FONT).size(tokens::FONT_NAV_TAB)).padding(
            iced::Padding {
                top: 0.0,
                right: 1.0,
                bottom: 1.0,
                left: 0.0,
            },
        ),
    ];
    let underline = container(space::horizontal())
        .width(tokens::NAV_UNDERLINE_WIDTH)
        .height(tokens::NAV_UNDERLINE_HEIGHT)
        .style(theme::nav_underline_style(p, active));

    button(
        column![label_stack, underline]
            .spacing(tokens::SPACE_XS)
            .align_x(Alignment::Center),
    )
    .style(theme::nav_tab_style(p, active))
    .padding(tokens::PAD_NAV_TAB)
    .on_press(Message::SelectTab(tab))
    .into()
}

pub fn sub_tab_title<'a>(
    label: &'static str,
    active: bool,
    p: Palette,
    on_press: Message,
) -> Element<'a, Message> {
    if p.nav_style == crate::config::theme::NavStyle::PillBar {
        return button(text(label).size(tokens::FONT_BODY).color(if active {
            p.accent_text
        } else {
            p.text_secondary
        }))
        .style(theme::segmented_tab_style(p, active))
        .padding(tokens::PAD_BTN)
        .on_press(on_press)
        .into();
    }
    button(
        text(label)
            .font(theme::WOW_FONT)
            .size(tokens::FONT_SECTION)
            .color(if active {
                p.accent_fg
            } else {
                p.text_secondary
            }),
    )
    .style(theme::ghost_button_style(p))
    .padding([4, 6])
    .on_press(on_press)
    .into()
}

pub fn sub_tabs_bar<'a>(tabs: Vec<Element<'a, Message>>, p: Palette) -> Element<'a, Message> {
    if p.sub_tabs_style == crate::config::theme::SubTabsStyle::Titles {
        row(tabs)
            .spacing(tokens::SPACE_MD)
            .align_y(Alignment::Center)
            .into()
    } else {
        container(row(tabs).spacing(4).align_y(Alignment::Center))
            .style(theme::segmented_bar_style(p))
            .padding(4)
            .into()
    }
}

pub fn circle_btn(glyph: &'static str, p: Palette, msg: Message) -> Element<'static, Message> {
    button(tabler_icon(glyph, tokens::ICON_SM).color(p.text_secondary))
        .style(theme::circle_icon_btn_style(p))
        .padding(tokens::PAD_ICON_BTN)
        .on_press(msg)
        .into()
}

pub fn accent_text<'a, Message: 'a>(
    label: impl Into<String>,
    size: u32,
    p: Palette,
) -> Element<'a, Message> {
    let s = label.into();
    let shadow_alpha = if p.is_dark { 0.65 } else { 0.24 };
    let shadow_color = iced::Color::from_rgba(0.0, 0.0, 0.0, shadow_alpha);
    iced::widget::stack![
        container(
            text(s.clone())
                .size(size)
                .color(shadow_color)
                .wrapping(text::Wrapping::WordOrGlyph),
        )
        .padding(iced::Padding {
            top: 1.0,
            right: 0.0,
            bottom: 0.0,
            left: 1.0,
        }),
        container(
            text(s)
                .size(size)
                .color(p.accent_fg)
                .wrapping(text::Wrapping::WordOrGlyph),
        )
        .padding(iced::Padding {
            top: 0.0,
            right: 1.0,
            bottom: 1.0,
            left: 0.0,
        }),
    ]
    .into()
}

fn labeled_row_title<'a>(
    label: &'static str,
    highlighted: bool,
    recommended: bool,
    p: Palette,
) -> Element<'a, Message> {
    let label_el: Element<'a, Message> = if highlighted {
        accent_text(label, tokens::FONT_BODY, p)
    } else {
        text(label)
            .size(tokens::FONT_BODY)
            .color(p.text_primary)
            .into()
    };
    if recommended {
        row![
            label_el,
            tabler_icon(icons::STAR, tokens::ICON_XS).color(p.accent_fg),
        ]
        .spacing(6)
        .align_y(Alignment::Center)
        .into()
    } else {
        label_el
    }
}

pub fn cosmic_toggle_row<'a, F>(
    label: &'static str,
    desc: &'static str,
    checked: bool,
    recommended: bool,
    p: Palette,
    on_toggle: F,
) -> Element<'a, Message>
where
    F: Fn(bool) -> Message + 'a,
{
    row![
        column![
            labeled_row_title(label, checked, recommended, p),
            text(desc)
                .size(tokens::FONT_CAPTION)
                .color(p.text_secondary),
        ]
        .spacing(2)
        .width(Length::Fill),
        toggler(checked)
            .style(theme::cosmic_toggler_style(p))
            .on_toggle(on_toggle),
    ]
    .spacing(tokens::SPACE_MD)
    .padding(tokens::PAD_ROW)
    .align_y(Alignment::Center)
    .into()
}

pub fn cosmic_input_row<'a, F>(
    label: &'static str,
    desc: &'static str,
    value: &str,
    recommended: bool,
    p: Palette,
    on_input: F,
) -> Element<'a, Message>
where
    F: Fn(String) -> Message + 'a,
{
    row![
        column![
            labeled_row_title(label, false, recommended, p),
            text(desc)
                .size(tokens::FONT_CAPTION)
                .color(p.text_secondary),
        ]
        .spacing(2)
        .width(Length::Fill),
        text_input("", value)
            .style(theme::cosmic_input_style(p))
            .font(p.mono_font())
            .on_input(on_input)
            .size(tokens::FONT_BODY)
            .width(tokens::INPUT_NUMERIC_WIDTH),
    ]
    .spacing(tokens::SPACE_MD)
    .padding(tokens::PAD_ROW)
    .align_y(Alignment::Center)
    .into()
}

fn resize_edge(
    dir: window::Direction,
    cursor: mouse::Interaction,
    width: Length,
    height: Length,
) -> Element<'static, Message> {
    mouse_area(container(space::horizontal()).width(width).height(height))
        .interaction(cursor)
        .on_press(Message::ResizeWindow(dir))
        .into()
}

pub fn resize_handles() -> Element<'static, Message> {
    let e = tokens::RESIZE_EDGE;
    column![
        row![
            resize_edge(
                window::Direction::NorthWest,
                mouse::Interaction::ResizingDiagonallyDown,
                Length::Fixed(e),
                Length::Fixed(e)
            ),
            resize_edge(
                window::Direction::North,
                mouse::Interaction::ResizingVertically,
                Length::Fill,
                Length::Fixed(e)
            ),
            resize_edge(
                window::Direction::NorthEast,
                mouse::Interaction::ResizingDiagonallyUp,
                Length::Fixed(e),
                Length::Fixed(e)
            ),
        ],
        row![
            resize_edge(
                window::Direction::West,
                mouse::Interaction::ResizingHorizontally,
                Length::Fixed(e),
                Length::Fill
            ),
            space::horizontal(),
            resize_edge(
                window::Direction::East,
                mouse::Interaction::ResizingHorizontally,
                Length::Fixed(e),
                Length::Fill
            ),
        ]
        .height(Length::Fill),
        row![
            resize_edge(
                window::Direction::SouthWest,
                mouse::Interaction::ResizingDiagonallyUp,
                Length::Fixed(e),
                Length::Fixed(e)
            ),
            resize_edge(
                window::Direction::South,
                mouse::Interaction::ResizingVertically,
                Length::Fill,
                Length::Fixed(e)
            ),
            resize_edge(
                window::Direction::SouthEast,
                mouse::Interaction::ResizingDiagonallyDown,
                Length::Fixed(e),
                Length::Fixed(e)
            ),
        ],
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

pub fn render_tab_content(app: &OctoApp, tab: Tab, p: Palette) -> Element<'_, Message> {
    match tab {
        Tab::News => super::tabs::news::view(app, p),
        Tab::Addons => super::tabs::addons::view(app, p),
        Tab::Mods => super::tabs::mods::view(app, p),
        Tab::Artworks => super::tabs::artworks::view(app, p),
        Tab::Theme => super::tabs::theme::view(app, p),
    }
}
