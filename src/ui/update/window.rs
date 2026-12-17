use iced::{Task, window};

use crate::ui::app::{Message, OctoApp, Tab, main_window_settings};
use crate::ui::logo::crest_window_icon;
use crate::ui::tray::{AppTray, TrayAction};

impl OctoApp {
    pub(in crate::ui) fn handle_window_message(
        &mut self,
        message: Message,
    ) -> Option<Task<Message>> {
        match message {
            Message::DragWindow => Some(window::oldest().map(Message::WindowDragReady)),
            Message::ResizeWindow(dir) => {
                Some(window::oldest().map(move |id| Message::WindowResizeReady(dir, id)))
            }
            Message::MinimizeWindow => Some(window::oldest().map(Message::WindowMinimizeReady)),
            Message::ToggleMaximizeWindow => {
                Some(window::oldest().map(Message::WindowMaximizeReady))
            }
            Message::CloseWindow => Some(iced::exit()),
            Message::WindowDragReady(Some(id)) => Some(window::drag(id)),
            Message::WindowResizeReady(dir, Some(id)) => Some(window::drag_resize(id, dir)),
            Message::WindowMinimizeReady(Some(id)) => Some(window::minimize(id, true)),
            Message::WindowMaximizeReady(Some(id)) => {
                self.is_maximized = !self.is_maximized;
                Some(window::toggle_maximize(id))
            }
            Message::WindowIconReady(Some(id)) => {
                if let Some(icon) = crest_window_icon(self.palette, self.prefs.logo_style, 64) {
                    Some(window::set_icon(id, icon))
                } else {
                    Some(Task::none())
                }
            }
            Message::WindowOpened(id) => {
                self.main_window = Some(id);
                self.window_hidden = false;
                self.is_maximized = false;
                if let Some(ref tray) = self.tray {
                    tray.set_visible(true);
                }
                Some(window::gain_focus(id))
            }
            Message::WindowShowReady => {
                if let Some(id) = self.main_window {
                    self.window_hidden = false;
                    if let Some(ref tray) = self.tray {
                        tray.set_visible(true);
                    }
                    return Some(window::gain_focus(id));
                }
                let (id, open_task) =
                    window::open(main_window_settings(self.palette, self.prefs.logo_style));
                self.main_window = Some(id);
                self.window_hidden = false;
                if let Some(ref tray) = self.tray {
                    tray.set_visible(true);
                }
                Some(open_task.map(Message::WindowOpened))
            }
            Message::WindowHideToTrayReady(opt_id) => {
                let target = opt_id.or(self.main_window);
                self.main_window = None;
                self.window_hidden = true;
                if let Some(ref tray) = self.tray {
                    tray.set_visible(false);
                }
                if let Some(id) = target {
                    Some(window::close(id))
                } else {
                    Some(Task::none())
                }
            }
            Message::PollTray => {
                if let Some(action) = self.tray.as_ref().and_then(AppTray::poll_action) {
                    match action {
                        TrayAction::ToggleVisibility => {
                            if self.window_hidden || self.main_window.is_none() {
                                return self.handle_window_message(Message::WindowShowReady);
                            }
                            return self.handle_window_message(Message::WindowHideToTrayReady(
                                self.main_window,
                            ));
                        }
                        TrayAction::Quit => return Some(iced::exit()),
                    }
                }
                Some(Task::none())
            }
            Message::WindowDragReady(None)
            | Message::WindowResizeReady(_, None)
            | Message::WindowMinimizeReady(None)
            | Message::WindowMaximizeReady(None)
            | Message::WindowIconReady(None) => Some(Task::none()),
            Message::SelectTab(tab) => {
                self.active_tab = tab;
                if tab != Tab::Artworks && !self.artwork_thumbs.is_empty() {
                    self.artwork_thumbs.clear();
                }
                if tab == Tab::Addons && self.addons.is_empty() {
                    return Some(self.update(Message::LoadAddons));
                }
                if tab == Tab::Mods {
                    self.refresh_mod_disk_state();
                    return Some(self.update(Message::LoadModMetadata));
                }
                if tab == Tab::Artworks {
                    self.refresh_artwork_disk_state();
                    if self.artworks.is_empty() || self.artwork_thumbs.is_empty() {
                        return Some(self.update(Message::LoadArtworks));
                    }
                }
                Some(Task::none())
            }
            Message::ToggleSettings(open) => {
                self.show_settings = open;
                Some(Task::none())
            }
            _ => None,
        }
    }
}
