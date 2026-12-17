use iced::Task;

use crate::core::addons;
use crate::core::hd_packs::{self, ALL_INDIVIDUAL_FILES, HD_PACKS};
use crate::core::mods::{self, BUILTIN_MODS};
use crate::ui::app::{Message, ModQueueItem, OctoApp};

impl OctoApp {
    fn drain_mod_download_queue(&mut self) -> Task<Message> {
        if self.busy || self.cancel_flag.load(std::sync::atomic::Ordering::Relaxed) {
            return Task::none();
        }
        let Some(next) = self.mod_download_queue.pop_front() else {
            return Task::none();
        };
        let msg = match next {
            ModQueueItem::Mod(id) => Message::ToggleMod(id, true),
            ModQueueItem::HdPack(id) => Message::ToggleHdPack(id, true),
            ModQueueItem::HdFile(idx) => Message::ToggleHdFile(idx, true),
        };
        self.handle_addons_mods_message(msg)
            .unwrap_or_else(Task::none)
    }

    pub(in crate::ui) fn handle_addons_mods_message(
        &mut self,
        message: Message,
    ) -> Option<Task<Message>> {
        match message {
            Message::LoadAddons => {
                self.status_line = "Fetching addon catalog...".to_string();
                let dir = self.prefs.client_dir.clone();
                Some(Task::perform(
                    async move {
                        addons::fetch_addon_catalog(dir.as_deref().map(std::path::Path::new))
                            .await
                            .map_err(|e| e.to_string())
                    },
                    Message::AddonsLoaded,
                ))
            }
            Message::AddonsLoaded(res) => {
                match res {
                    Ok(list) => {
                        self.status_line = format!("Loaded {} addons.", list.len());
                        self.addons = list;
                    }
                    Err(err) => self.status_line = format!("Failed to load addons: {err}"),
                }
                Some(Task::none())
            }
            Message::SetAddonSearch(q) => {
                self.addon_search = q;
                self.addon_page = 0;
                Some(Task::none())
            }
            Message::SetAddonTab(tab) => {
                self.addon_tab = tab;
                self.addon_page = 0;
                Some(Task::none())
            }
            Message::SetAddonPage(page) => {
                self.addon_page = page;
                Some(Task::none())
            }
            Message::SelectAddonDetail(addon) => {
                self.selected_addon = addon.map(|b| *b);
                Some(Task::none())
            }
            Message::ToggleCustomAddonForm => {
                self.show_custom_addon = !self.show_custom_addon;
                Some(Task::none())
            }
            Message::SetCustomAddonName(n) => {
                self.custom_addon_name = n;
                Some(Task::none())
            }
            Message::SetCustomAddonUrl(u) => {
                self.custom_addon_url = u;
                Some(Task::none())
            }
            Message::SubmitCustomAddon => {
                let name = self.custom_addon_name.trim().to_string();
                let url = self.custom_addon_url.trim().to_string();
                if name.is_empty() || url.is_empty() {
                    self.status_line = "Enter both addon folder name and git URL.".to_string();
                    return Some(Task::none());
                }
                self.show_custom_addon = false;
                self.custom_addon_name.clear();
                self.custom_addon_url.clear();
                Some(self.update(Message::InstallAddon(name, url, None)))
            }
            Message::InstallAddon(name, url, branch) => {
                let Some(dir) = self.prefs.client_dir.clone() else {
                    self.status_line = "Set a client directory first.".to_string();
                    return Some(Task::none());
                };
                self.busy = true;
                self.status_line = format!("Cloning {name} via gix...");
                Some(Task::perform(
                    async move {
                        addons::clone_addon(
                            std::path::Path::new(&dir),
                            &name,
                            &url,
                            branch.as_deref(),
                        )
                        .await
                        .map(|_| format!("Installed addon {name}"))
                        .map_err(|e| e.to_string())
                    },
                    Message::AddonActionDone,
                ))
            }
            Message::RemoveAddon(name) => {
                let Some(dir) = self.prefs.client_dir.as_deref() else {
                    return Some(Task::none());
                };
                match addons::remove_addon(std::path::Path::new(dir), &name) {
                    Ok(()) => {
                        self.status_line = format!("Removed addon {name}");
                        return Some(self.update(Message::LoadAddons));
                    }
                    Err(err) => self.status_line = format!("Failed to remove {name}: {err}"),
                }
                Some(Task::none())
            }
            Message::AddonActionDone(res) => {
                self.busy = false;
                match res {
                    Ok(msg) => {
                        self.status_line = msg;
                        return Some(self.update(Message::LoadAddons));
                    }
                    Err(err) => self.status_line = format!("Addon error: {err}"),
                }
                Some(Task::none())
            }
            Message::ToggleMod(id, enable) => {
                let Some(dir) = self.prefs.client_dir.clone() else {
                    self.status_line = "Set a client directory first.".to_string();
                    return Some(Task::none());
                };
                let Some(def) = BUILTIN_MODS.iter().find(|m| m.id == id) else {
                    return Some(Task::none());
                };
                let state = self.prefs.mods.entry(id.to_string()).or_default();
                state.enabled = enable;
                if id == "octoLoader" {
                    self.prefs.use_octoloader = enable;
                    if enable {
                        self.prefs
                            .mods
                            .entry("vanillaFixes".to_string())
                            .or_default()
                            .enabled = false;
                    }
                } else if id == "vanillaFixes" && enable {
                    self.prefs.use_octoloader = false;
                    self.prefs
                        .mods
                        .entry("octoLoader".to_string())
                        .or_default()
                        .enabled = false;
                }
                self.persist();

                if enable {
                    if self.busy {
                        let item = ModQueueItem::Mod(id);
                        if !self.mod_download_queue.contains(&item) {
                            self.mod_download_queue.push_back(item);
                        }
                        self.status_line = format!(
                            "Queued {} ({} in queue)...",
                            def.name,
                            self.mod_download_queue.len()
                        );
                        return Some(Task::none());
                    }
                    let needs_vf = !self.prefs.use_octoloader
                        && def.dll_name.is_some()
                        && !std::path::Path::new(&dir)
                            .join("VanillaFixes.exe")
                            .is_file();
                    if needs_vf {
                        self.prefs
                            .mods
                            .entry("vanillaFixes".to_string())
                            .or_default()
                            .enabled = true;
                        self.persist();
                    }
                    self.busy = true;
                    self.status_line = format!("Installing {}...", def.name);
                    let mod_url = self.mod_releases.get(id).map(|(_, u)| u.clone());
                    let vf_url = self
                        .mod_releases
                        .get("vanillaFixes")
                        .map(|(_, u)| u.clone());
                    return Some(Task::perform(
                        async move {
                            let client_path = std::path::Path::new(&dir);
                            if needs_vf
                                && let Some(vf) =
                                    BUILTIN_MODS.iter().find(|m| m.id == "vanillaFixes")
                            {
                                mods::install_mod_with_url(client_path, vf, vf_url.as_deref())
                                    .await
                                    .map_err(|e| e.to_string())?;
                            }
                            mods::install_mod_with_url(client_path, def, mod_url.as_deref())
                                .await
                                .map(|_| format!("Installed {}", def.name))
                                .map_err(|e| e.to_string())
                        },
                        Message::ModActionDone,
                    ));
                }
                match mods::remove_mod(std::path::Path::new(&dir), def) {
                    Ok(()) => self.status_line = format!("Disabled {}", def.name),
                    Err(err) => self.status_line = format!("Failed to remove {}: {err}", def.name),
                }
                self.refresh_mod_disk_state();
                Some(Task::none())
            }
            Message::PickCustomDll => {
                if self.prefs.client_dir.is_none() {
                    self.status_line = "Set a client directory first.".to_string();
                    return Some(Task::none());
                }
                Some(Task::perform(
                    async {
                        rfd::AsyncFileDialog::new()
                            .add_filter("DLL Mod", &["dll"])
                            .set_title("Select Custom DLL Mod")
                            .pick_file()
                            .await
                            .map(|h| h.path().to_path_buf())
                    },
                    Message::CustomDllSelected,
                ))
            }
            Message::CustomDllSelected(Some(src)) => {
                if let Some(dir) = self.prefs.client_dir.as_deref()
                    && let Some(name) = src.file_name().and_then(|n| n.to_str())
                {
                    let dest = std::path::Path::new(dir).join(name);
                    if src != dest {
                        let _ = std::fs::copy(&src, &dest);
                    }
                    match mods::set_dll_enabled(std::path::Path::new(dir), name, true) {
                        Ok(()) => self.status_line = format!("Added custom DLL {name}"),
                        Err(err) => self.status_line = format!("Failed to add DLL {name}: {err}"),
                    }
                    self.refresh_mod_disk_state();
                }
                Some(Task::none())
            }
            Message::CustomDllSelected(None) => Some(Task::none()),
            Message::ModActionDone(res) => {
                self.busy = false;
                self.refresh_mod_disk_state();
                match res {
                    Ok(msg) => self.status_line = msg,
                    Err(err) => self.status_line = format!("Mod error: {err}"),
                }
                Some(self.drain_mod_download_queue())
            }
            Message::SetModsTab(tab) => {
                self.mods_tab = tab;
                Some(Task::none())
            }
            Message::LoadModMetadata => Some(Task::perform(
                async {
                    let (mods_map, hd_rel) = tokio::join!(
                        mods::fetch_latest_mod_releases(),
                        hd_packs::fetch_latest_hd_manifest()
                    );
                    (mods_map, hd_rel)
                },
                |(m, h)| Message::ModMetadataLoaded(m, h),
            )),
            Message::ModMetadataLoaded(mods_map, hd_rel) => {
                if !mods_map.is_empty() {
                    self.mod_releases = mods_map;
                }
                if hd_rel.is_some() {
                    self.hd_release = hd_rel;
                }
                Some(Task::none())
            }
            Message::ToggleHdPackConfig(open) => {
                self.show_hd_pack_config = open;
                if open {
                    self.refresh_mod_disk_state();
                }
                Some(Task::none())
            }
            Message::ToggleHdPack(id, enable) => {
                let Some(dir) = self.prefs.client_dir.clone() else {
                    self.status_line = "Set a client directory first.".to_string();
                    return Some(Task::none());
                };
                let Some(pack) = HD_PACKS.iter().find(|p| p.id == id) else {
                    return Some(Task::none());
                };
                if !enable {
                    match hd_packs::disable_pack(std::path::Path::new(&dir), pack) {
                        Ok(()) => {
                            self.status_line =
                                format!("Disabled {} (files kept on disk)", pack.name);
                        }
                        Err(err) => {
                            self.status_line = format!("Failed to disable {}: {err}", pack.name);
                        }
                    }
                    self.refresh_mod_disk_state();
                    return Some(Task::none());
                }
                if self.busy {
                    let item = ModQueueItem::HdPack(id);
                    if !self.mod_download_queue.contains(&item) {
                        self.mod_download_queue.push_back(item);
                    }
                    self.status_line = format!(
                        "Queued {} ({} in queue)...",
                        pack.name,
                        self.mod_download_queue.len()
                    );
                    return Some(Task::none());
                }
                self.busy = true;
                self.progress = Some(0.0);
                self.cancel_flag
                    .store(false, std::sync::atomic::Ordering::Relaxed);
                let cancel = self.cancel_flag.clone();
                self.status_line = format!("Installing {}...", pack.name);
                Some(Task::stream(iced::stream::channel(
                    32,
                    move |mut output: futures::channel::mpsc::Sender<Message>| async move {
                        use futures::SinkExt;
                        let res = hd_packs::install_pack(
                            std::path::Path::new(&dir),
                            pack,
                            cancel,
                            |prog| {
                                let _ = output.try_send(Message::HdPackProgress(prog));
                            },
                        )
                        .await
                        .map(|_| format!("Installed {}", pack.name))
                        .map_err(|e| e.to_string());
                        let _ = output.send(Message::HdPackDone(res)).await;
                    },
                )))
            }
            Message::DeleteHdPack(id) => {
                let Some(dir) = self.prefs.client_dir.clone() else {
                    self.status_line = "Set a client directory first.".to_string();
                    return Some(Task::none());
                };
                let Some(pack) = HD_PACKS.iter().find(|p| p.id == id) else {
                    return Some(Task::none());
                };
                match hd_packs::delete_pack(std::path::Path::new(&dir), pack) {
                    Ok(()) => self.status_line = format!("Deleted {} from disk", pack.name),
                    Err(err) => {
                        self.status_line = format!("Failed to delete {}: {err}", pack.name);
                    }
                }
                self.refresh_mod_disk_state();
                Some(Task::none())
            }
            Message::ToggleHdFile(idx, enable) => {
                let Some(dir) = self.prefs.client_dir.clone() else {
                    self.status_line = "Set a client directory first.".to_string();
                    return Some(Task::none());
                };
                let Some(file_def) = ALL_INDIVIDUAL_FILES.get(idx) else {
                    return Some(Task::none());
                };
                if !enable {
                    match hd_packs::disable_single_file(
                        std::path::Path::new(&dir),
                        file_def.install_as,
                    ) {
                        Ok(()) => {
                            self.status_line = format!("Disabled {}", file_def.install_as);
                        }
                        Err(err) => {
                            self.status_line =
                                format!("Failed to disable {}: {err}", file_def.install_as);
                        }
                    }
                    self.refresh_mod_disk_state();
                    return Some(Task::none());
                }
                if self.busy {
                    let item = ModQueueItem::HdFile(idx);
                    if !self.mod_download_queue.contains(&item) {
                        self.mod_download_queue.push_back(item);
                    }
                    self.status_line = format!(
                        "Queued {} ({} in queue)...",
                        file_def.install_as,
                        self.mod_download_queue.len()
                    );
                    return Some(Task::none());
                }
                self.busy = true;
                self.progress = Some(0.0);
                self.cancel_flag
                    .store(false, std::sync::atomic::Ordering::Relaxed);
                let cancel = self.cancel_flag.clone();
                self.status_line = format!("Enabling {}...", file_def.install_as);
                Some(Task::stream(iced::stream::channel(
                    32,
                    move |mut output: futures::channel::mpsc::Sender<Message>| async move {
                        use futures::SinkExt;
                        let res = hd_packs::enable_single_file(
                            std::path::Path::new(&dir),
                            file_def,
                            cancel,
                            |prog| {
                                let _ = output.try_send(Message::HdPackProgress(prog));
                            },
                        )
                        .await
                        .map(|_| format!("Enabled {}", file_def.install_as))
                        .map_err(|e| e.to_string());
                        let _ = output.send(Message::HdPackDone(res)).await;
                    },
                )))
            }
            Message::DeleteHdFile(idx) => {
                let Some(dir) = self.prefs.client_dir.clone() else {
                    self.status_line = "Set a client directory first.".to_string();
                    return Some(Task::none());
                };
                let Some(file_def) = ALL_INDIVIDUAL_FILES.get(idx) else {
                    return Some(Task::none());
                };
                match hd_packs::delete_single_file(std::path::Path::new(&dir), file_def.install_as)
                {
                    Ok(()) => self.status_line = format!("Deleted {}", file_def.install_as),
                    Err(err) => {
                        self.status_line =
                            format!("Failed to delete {}: {err}", file_def.install_as);
                    }
                }
                self.refresh_mod_disk_state();
                Some(Task::none())
            }
            Message::HdPackProgress(p) => {
                self.progress = Some(p.fraction);
                self.status_line = format!(
                    "Installing {} ({}/{}): {} ({:.0}%)",
                    p.pack_name,
                    p.file_idx,
                    p.file_total,
                    p.file_name,
                    p.fraction * 100.0
                );
                Some(Task::none())
            }
            Message::HdPackDone(res) => {
                self.busy = false;
                self.progress = None;
                self.refresh_mod_disk_state();
                if res.is_ok()
                    && self
                        .custom_dlls
                        .iter()
                        .any(|d| d.eq_ignore_ascii_case("VanillaHelpers.dll"))
                    && !self
                        .prefs
                        .mods
                        .get("vanillaHelpers")
                        .is_some_and(|m| m.enabled)
                {
                    self.prefs
                        .mods
                        .entry("vanillaHelpers".to_string())
                        .or_default()
                        .enabled = true;
                    self.persist();
                }
                match res {
                    Ok(msg) => self.status_line = msg,
                    Err(err) => self.status_line = format!("HD pack error: {err}"),
                }
                Some(self.drain_mod_download_queue())
            }
            _ => None,
        }
    }
}
