#[cfg(target_os = "linux")]
use iced::widget::pick_list;
use iced::widget::{button, column, container, row, space, text, text_input};
use iced::{Alignment, Element, Length};

use crate::config::ServerKind;
#[cfg(target_os = "linux")]
use crate::platform;
use crate::ui::app::{Message, OctoApp};
use crate::ui::theme::{self, Palette, icons};
use crate::ui::tokens;
use crate::ui::widgets::{accent_text, circle_btn, cosmic_toggle_row};

pub fn view(app: &OctoApp, p: Palette) -> Element<'_, Message> {
    #[cfg(target_os = "linux")]
    let (proton_names, selected_proton) = {
        let mut names = vec!["Auto (UMU GE-Proton)".to_string()];
        names.extend(app.proton_versions.iter().map(|v| v.name.clone()));
        if platform::has_wine_cachyos() {
            names.push("wine-cachyOS".to_string());
        }
        names.push("System Wine".to_string());

        let selected = if !app.prefs.use_proton {
            if app.prefs.proton_path.as_deref() == Some(platform::WINE_CACHYOS_BIN) {
                Some("wine-cachyOS".to_string())
            } else {
                Some("System Wine".to_string())
            }
        } else {
            app.prefs
                .proton_path
                .as_deref()
                .and_then(|path| {
                    app.proton_versions
                        .iter()
                        .find(|v| v.path.to_string_lossy() == path)
                        .map(|v| v.name.clone())
                })
                .or_else(|| Some("Auto (UMU GE-Proton)".to_string()))
        };
        (names, selected)
    };

    let general_col = container(
        column![
            cosmic_toggle_row(
                "Clean WDB on launch",
                "Clears client cache before starting WoW.",
                app.prefs.clean_wdb,
                false,
                p,
                Message::ToggleCleanWdb,
            ),
            theme::subtle_rule(p),
            cosmic_toggle_row(
                "Minimize to tray",
                "Hide launcher to tray when WoW starts.",
                app.prefs.minimize_to_tray_on_play,
                false,
                p,
                Message::ToggleMinimizeToTray,
            ),
            theme::subtle_rule(p),
            cosmic_toggle_row(
                "Share downloads (P2P)",
                "Seed client files via BitTorrent.",
                app.prefs.share_downloads,
                false,
                p,
                Message::ToggleShareDownloads,
            ),
            theme::subtle_rule(p),
            cosmic_toggle_row(
                "BitTorrent download",
                "Use P2P BitTorrent instead of HTTPS CDN.",
                app.prefs.use_torrent_download,
                false,
                p,
                Message::ToggleTorrentDownload,
            ),
            theme::subtle_rule(p),
            cosmic_toggle_row(
                "Exit launcher on play",
                "Frees 100% RAM once WoW launches.",
                app.prefs.exit_on_launch,
                false,
                p,
                Message::ToggleExitOnLaunch,
            ),
            theme::subtle_rule(p),
            cosmic_toggle_row(
                "Software rendering",
                "Use tiny-skia CPU (restart to apply).",
                app.prefs.software_rendering,
                false,
                p,
                Message::ToggleSoftwareRendering,
            ),
        ]
        .spacing(0),
    )
    .style(theme::grouped_card_style(p))
    .width(Length::FillPortion(1));

    let mut runner_items = column![].spacing(0);

    #[cfg(target_os = "linux")]
    {
        runner_items = runner_items
            .push(cosmic_toggle_row(
                "Proton Wayland",
                "Sets PROTON_ENABLE_WAYLAND=1.",
                app.prefs.proton_wayland,
                false,
                p,
                Message::ToggleProtonWayland,
            ))
            .push(theme::subtle_rule(p))
            .push(cosmic_toggle_row(
                "Proton WOW64",
                "Sets PROTON_USE_WOW64=1.",
                app.prefs.proton_wow64,
                false,
                p,
                Message::ToggleProtonWow64,
            ))
            .push(theme::subtle_rule(p))
            .push(
                row![
                    text("Runner / Proton")
                        .size(13)
                        .color(p.text_primary)
                        .width(Length::Fill),
                    pick_list(proton_names, selected_proton, Message::SelectProton)
                        .placeholder("Auto-detect latest")
                        .style(theme::cosmic_pick_list_style(p))
                        .menu_style(theme::cosmic_menu_style(p))
                        .text_size(12),
                ]
                .padding([11, 14])
                .align_y(Alignment::Center),
            )
            .push(theme::subtle_rule(p));
    }

    runner_items = runner_items.push(
        column![
            text("Launch Arguments").size(13).color(p.text_primary),
            text_input("e.g. MANGOHUD=1, -opengl", &app.prefs.launch_args)
                .style(theme::cosmic_input_style(p))
                .on_input(Message::SetLaunchArgs)
                .size(12),
        ]
        .spacing(6)
        .padding([10, 14]),
    );

    let runner_col = container(runner_items)
        .style(theme::grouped_card_style(p))
        .width(Length::FillPortion(1));

    let modal_card = container(
        column![
            row![
                text("Settings")
                    .font(p.display_font())
                    .size(tokens::FONT_MODAL_TITLE)
                    .color(p.heading_color()),
                text(format!("v{}", crate::core::self_update::CURRENT_VERSION))
                    .size(12)
                    .color(p.text_muted),
                space::horizontal(),
                button(text("Update launcher").size(12))
                    .style(theme::outlined_button_style(p))
                    .padding([6, 12])
                    .on_press_maybe((!app.busy).then_some(Message::CheckLauncherUpdate)),
                circle_btn(icons::CLOSE, p, Message::ToggleSettings(false)),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            container({
                let is_forever = app.prefs.client_branch == crate::config::ClientBranch::Forever116;
                let loc_label = if is_forever {
                    "Install Location (Forever 1.16)"
                } else {
                    "Install Location (1.12)"
                };
                let loc_path = if is_forever {
                    app.prefs.forever_dir.as_deref()
                } else {
                    app.prefs.client_dir.as_deref()
                };
                row![
                    column![
                        text(loc_label).size(12).color(p.text_secondary),
                        text(loc_path.unwrap_or("Not selected"))
                            .size(13)
                            .color(p.text_primary),
                    ]
                    .spacing(2)
                    .width(Length::Fill),
                    button(accent_text("Open folder", 12, p))
                        .style(theme::ghost_button_style(p))
                        .padding([6, 10])
                        .on_press(Message::OpenClientFolder),
                    button(text("Change").size(13))
                        .style(theme::outlined_button_style(p))
                        .padding([6, 12])
                        .on_press(Message::PickClientDir),
                ]
                .spacing(8)
                .align_y(Alignment::Center)
                .padding([10, 14])
            })
            .style(theme::grouped_card_style(p)),
            row![general_col, runner_col].spacing(14),
            row![
                button(text("Verify game files").size(13))
                    .style(theme::outlined_button_style(p))
                    .padding([8, 14])
                    .on_press(Message::StartVerify),
                button(text("Open log file").size(13))
                    .style(theme::outlined_button_style(p))
                    .padding([8, 14])
                    .on_press(Message::OpenLogFile),
                button(
                    text(if app.desktop_entry_installed {
                        "Remove shortcut"
                    } else {
                        "Install shortcut"
                    })
                    .size(13),
                )
                .style(theme::outlined_button_style(p))
                .padding([8, 14])
                .on_press(Message::ToggleDesktopEntry),
                container(
                    row![
                        button(text("Live").size(12))
                            .style(theme::segmented_tab_style(
                                p,
                                app.prefs.server == ServerKind::Live,
                            ))
                            .padding([6, 12])
                            .on_press(Message::SelectServer(ServerKind::Live)),
                        button(text("PTR").size(12))
                            .style(theme::segmented_tab_style(
                                p,
                                app.prefs.server == ServerKind::Ptr,
                            ))
                            .padding([6, 12])
                            .on_press(Message::SelectServer(ServerKind::Ptr)),
                    ]
                    .spacing(4)
                    .padding(3)
                )
                .style(theme::segmented_bar_style(p)),
                space::horizontal(),
                button(text("Done").size(13))
                    .style(theme::primary_pill_btn_style(p))
                    .padding([8, 18])
                    .on_press(Message::ToggleSettings(false)),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        ]
        .spacing(12)
        .padding(20),
    )
    .width(780)
    .style(theme::surface_card_style(p));

    container(modal_card)
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(theme::modal_backdrop_style)
        .into()
}
