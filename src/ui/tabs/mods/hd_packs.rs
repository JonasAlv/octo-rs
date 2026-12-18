use iced::widget::{button, column, container, row, scrollable, text, toggler};
use iced::{Alignment, Element, Length};

use crate::ui::app::{Message, OctoApp};
use crate::ui::theme::{self, Palette, icons, tabler_icon};
use crate::ui::tokens;
use crate::ui::widgets::accent_text;

pub fn view<'a>(
    app: &'a OctoApp,
    p: Palette,
    top_bar: Element<'a, Message>,
) -> Element<'a, Message> {
    let mut pack_rows = column![].spacing(0);
    for (idx, pack) in app.hd_packs_catalog.iter().enumerate() {
        if idx > 0 {
            pack_rows = pack_rows.push(theme::subtle_rule(p));
        }
        let installed = app.hd_disk_state.is_pack_installed(pack);
        let on_disk = app.hd_disk_state.is_pack_on_disk(pack);
        let pack_version = app.hd_release.as_deref().unwrap_or(pack.version.as_str());
        let mut title_row = row![
            if installed {
                accent_text(pack.name.clone(), tokens::FONT_HEADING, p)
            } else {
                text(pack.name.clone())
                    .size(tokens::FONT_HEADING)
                    .color(p.text_primary)
                    .into()
            },
            text(format!("{} · {}", pack_version, pack.size_label))
                .font(p.mono_font())
                .size(tokens::FONT_CAPTION)
                .color(p.text_muted),
        ]
        .spacing(6)
        .align_y(Alignment::Center);
        if pack.recommended {
            title_row =
                title_row.push(tabler_icon(icons::STAR, tokens::ICON_XS).color(p.accent_fg));
        }
        if pack.is_custom {
            title_row =
                title_row.push(text("Custom").size(tokens::FONT_CAPTION).color(p.accent_fg));
        }

        let mut row_el = row![
            column![
                title_row,
                text(pack.description.clone())
                    .size(tokens::FONT_CAPTION)
                    .color(p.text_secondary),
            ]
            .spacing(3)
            .width(Length::Fill),
        ]
        .spacing(tokens::SPACE_MD)
        .padding(tokens::PAD_CARD)
        .align_y(Alignment::Center);

        if on_disk {
            let del_id = pack.id.clone();
            row_el = row_el.push(
                button(tabler_icon(icons::TRASH, tokens::ICON_MD).color(p.danger))
                    .style(theme::ghost_button_style(p))
                    .padding(tokens::PAD_ICON_BTN)
                    .on_press(Message::DeleteHdPack(del_id)),
            );
        }

        let toggle_id = pack.id.clone();
        row_el = row_el.push(
            toggler(installed)
                .style(theme::cosmic_toggler_style(p))
                .on_toggle(move |v| Message::ToggleHdPack(toggle_id.clone(), v)),
        );

        pack_rows = pack_rows.push(row_el);
    }

    let content = column![
        top_bar,
        row![
            tabler_icon(icons::WARNING, 14).color(p.text_secondary),
            text("Toggling off keeps .mpq.disabled on disk; use Trash icon to delete files. Each file is SHA-256 verified.")
                .size(12)
                .color(p.text_secondary),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        container(pack_rows).style(theme::grouped_card_style(p)),
        row![
            accent_text("OctoWoW HD Core", 12, p),
            text(" installs character & creature models + HDSwitch; optional packs stack on top.")
                .size(12)
                .color(p.text_muted),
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
