use iced::widget::{button, column, container, row, scrollable, space, text, toggler};
use iced::{Alignment, Element, Length};

use crate::core::hd_packs::ALL_INDIVIDUAL_FILES;
use crate::ui::app::{Message, OctoApp};
use crate::ui::theme::{self, Palette, icons, tabler_icon};
use crate::ui::tokens;
use crate::ui::widgets::circle_btn;

pub fn view<'a>(app: &'a OctoApp, p: Palette) -> Element<'a, Message> {
    let mut rows = column![].spacing(0);
    for (idx, file) in ALL_INDIVIDUAL_FILES.iter().enumerate() {
        if idx > 0 {
            rows = rows.push(theme::subtle_rule(p));
        }
        let active = app.hd_disk_state.is_file_active(file.install_as);
        let parked = app.hd_disk_state.is_file_parked(file.install_as);
        let on_disk = active || parked;

        let status_label = if active {
            "Active"
        } else if parked {
            "Disabled (cached on disk)"
        } else {
            "Not downloaded"
        };

        let mut row_el = row![
            column![
                row![
                    text(file.label)
                        .size(tokens::FONT_BODY)
                        .color(p.text_primary),
                    text(format!("{} · {}", file.install_as, file.size_label))
                        .size(tokens::FONT_CAPTION)
                        .color(p.text_muted),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
                text(status_label)
                    .size(tokens::FONT_CAPTION)
                    .color(if active {
                        p.accent_fg
                    } else {
                        p.text_secondary
                    }),
            ]
            .spacing(2)
            .width(Length::Fill),
        ]
        .spacing(tokens::SPACE_SM)
        .padding([10, 14])
        .align_y(Alignment::Center);

        if on_disk {
            row_el = row_el.push(
                button(tabler_icon(icons::TRASH, tokens::ICON_MD).color(p.danger))
                    .style(theme::ghost_button_style(p))
                    .padding(tokens::PAD_ICON_BTN)
                    .on_press(Message::DeleteHdFile(idx)),
            );
        }

        row_el = row_el.push(
            toggler(active)
                .style(theme::cosmic_toggler_style(p))
                .on_toggle(move |v| Message::ToggleHdFile(idx, v)),
        );

        rows = rows.push(row_el);
    }

    let modal_card = container(
        column![
            row![
                column![
                    text("Configure Individual HD Packs")
                        .size(tokens::FONT_TITLE)
                        .color(p.text_primary),
                    text(
                        "Toggling off keeps .mpq.disabled on disk; use Trash icon to delete files."
                    )
                    .size(tokens::FONT_CAPTION)
                    .color(p.text_muted),
                ]
                .spacing(2),
                space::horizontal(),
                circle_btn(icons::CLOSE, p, Message::ToggleHdPackConfig(false)),
            ]
            .align_y(Alignment::Center),
            theme::subtle_rule(p),
            scrollable(container(rows).style(theme::grouped_card_style(p))).height(Length::Fill),
        ]
        .spacing(tokens::SPACE_MD)
        .padding([18, 22]),
    )
    .style(theme::surface_card_style(p))
    .width(680)
    .height(520);

    container(modal_card)
        .style(theme::modal_backdrop_style)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .into()
}
