use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use iced::widget::{
    button, column, container, image, mouse_area, pick_list, progress_bar, row, space, stack, text,
};
use iced::{
    Alignment, Color, ContentFit, Element, Length, Size, Subscription, Task, Theme, window,
};

use crate::config::{
    ClientBranch, ClientLocale, CornerRoundness, LauncherTheme, LogoStyle, Preferences, SERVER,
    ServerKind, ThemeMode, TrayIconStyle, is_valid_client_dir, load_preferences, save_preferences,
};
use crate::core::addons::AddonInfo;
use crate::core::artwork::{self, ArtworkItem};
use crate::core::auth::{self, AuthState};
use crate::core::news::NewsItem;
use crate::core::torrent;
use crate::core::updater::UpdateProgress;
use crate::platform::{self, ProtonInstall};
use crate::ui::logo::crest_window_icon;
use crate::ui::modals;
use crate::ui::theme::{self, Palette, icons, tabler_icon};
use crate::ui::tokens;
use crate::ui::tray::AppTray;
use crate::ui::widgets::{accent_text, circle_btn, render_tab_content, resize_handles, seg_tab};

pub(in crate::ui) fn main_window_settings(
    palette: Palette,
    logo_style: LogoStyle,
) -> window::Settings {
    window::Settings {
        size: Size::new(1000.0, 700.0),
        min_size: Some(Size::new(900.0, 620.0)),
        decorations: false,
        icon: crest_window_icon(palette, logo_style, 64),
        #[cfg(target_os = "linux")]
        platform_specific: window::settings::PlatformSpecific {
            application_id: "octolauncher".to_string(),
            ..Default::default()
        },
        ..Default::default()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    News,
    Addons,
    Mods,
    Artworks,
    Theme,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddonTab {
    Recommended,
    Available,
    Installed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModsTab {
    Mods,
    HdPacks,
    Tweaks,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModQueueItem {
    Mod(String),
    HdPack(String),
    HdFile(usize),
}

#[derive(Debug, Clone)]
pub enum Message {
    DragWindow,
    ResizeWindow(window::Direction),
    MinimizeWindow,
    ToggleMaximizeWindow,
    CloseWindow,
    WindowDragReady(Option<window::Id>),
    WindowResizeReady(window::Direction, Option<window::Id>),
    WindowMinimizeReady(Option<window::Id>),
    WindowMaximizeReady(Option<window::Id>),
    WindowIconReady(Option<window::Id>),
    WindowShowReady,
    WindowHideToTrayReady(Option<window::Id>),
    WindowOpened(window::Id),
    PollTray,
    SelectTab(Tab),
    ToggleSettings(bool),
    PickClientDir,
    PickClientDirForInstall,
    ClientDirSelected(Option<PathBuf>),
    OpenClientFolder,
    OpenLogFile,
    ToggleDesktopEntry,
    DesktopEntryDone(Result<bool, String>),
    CheckLauncherUpdate,
    LauncherUpdateProgress(f32),
    LauncherUpdateDone(Result<crate::core::self_update::UpdateOutcome, String>),
    SelectServer(ServerKind),
    SelectClientBranch(ClientBranch),
    SelectLocale(ClientLocale),
    SelectProton(String),
    ToggleCleanWdb(bool),
    ToggleMinimizeToTray(bool),
    ToggleShareDownloads(bool),
    ToggleTorrentDownload(bool),
    ToggleExitOnLaunch(bool),
    ToggleSoftwareRendering(bool),
    ToggleProtonWayland(bool),
    ToggleProtonWow64(bool),
    SetLaunchArgs(String),
    ToggleRaidVisuals(bool),
    ToggleLargeAddress(bool),
    ToggleAutoLoot(bool),
    ToggleSoundInBg(bool),
    SetFov(String),
    SetFarClip(String),
    SetFrillDistance(String),
    SetCameraDistance(String),
    SetNameplateRange(String),
    ResetTweaks,
    SetLauncherTheme(LauncherTheme),
    SetModernThemeMode(ThemeMode),
    SetCornerRoundness(CornerRoundness),
    SetTrayIconStyle(TrayIconStyle),
    SetShortcutIconStyle(TrayIconStyle),
    SetLogoStyle(LogoStyle),
    SetBackgroundArtwork(Option<String>),
    DownloadArtwork(String),
    ArtworkDownloadProgress(String, u8),
    ArtworkLoaded(Result<(String, PathBuf), String>),
    LoadArtworks,
    RefreshArtworks,
    ArtworksLoaded(Result<Vec<ArtworkItem>, String>),
    ArtworkThumbsBatchLoaded(Vec<(String, u32, u32, Vec<u8>)>),
    DownloadAllArtworkThumbs,
    ArtworkAllThumbsProgress(usize, usize),
    ArtworkAllThumbsDone(Result<usize, String>),
    SetArtworkSearch(String),
    SetArtworkPage(usize),
    PollSystemTheme,
    LoadNews,
    NewsLoaded(Result<(Vec<NewsItem>, Vec<NewsItem>), String>),
    OpenUrl(String),
    SignInPriority,
    SignInCompleted(Result<AuthState, String>),
    SignOutPriority,
    StartVerify,
    CancelVerify,
    VerifyProgress(UpdateProgress),
    VerifyFinished(Result<(u64, u64), String>),
    SeedingStarted(Result<(), String>),
    SeedingStopped,
    LaunchGame,
    GameLaunched(Result<(), String>),
    PollGameStatus,
    GameStatusChecked(bool),
    LoadAddons,
    AddonsLoaded(Result<Vec<AddonInfo>, String>),
    SetAddonSearch(String),
    SetAddonTab(AddonTab),
    SetAddonPage(usize),
    SelectAddonDetail(Option<Box<AddonInfo>>),
    ToggleCustomAddonForm,
    SetCustomAddonName(String),
    SetCustomAddonUrl(String),
    SubmitCustomAddon,
    InstallAddon(String, String, Option<String>),
    RemoveAddon(String),
    AddonActionDone(Result<String, String>),
    ToggleMod(String, bool),
    SetModsTab(ModsTab),
    LoadModMetadata,
    ModMetadataLoaded(HashMap<String, (String, String)>, Option<String>),
    OpenCatalogsDir,
    ReloadCatalogs,
    RemoteCatalogsSynced(bool),
    ToggleCustomModForm,
    SetCustomModName(String),
    SetCustomModDll(String),
    SetCustomModUrl(String),
    SubmitCustomMod,
    ToggleHdPack(String, bool),
    DeleteHdPack(String),
    ToggleHdPackConfig(bool),
    ToggleHdFile(usize, bool),
    DeleteHdFile(usize),
    HdPackProgress(crate::core::hd_packs::HdPackProgress),
    HdPackDone(Result<String, String>),
    PickCustomDll,
    CustomDllSelected(Option<PathBuf>),
    ModActionDone(Result<String, String>),
    Noop,
}

pub struct OctoApp {
    pub(super) prefs: Preferences,
    pub(super) auth_state: AuthState,
    pub(super) palette: Palette,
    pub(super) artwork_accent: Option<Color>,
    pub(super) default_bg_accent: Option<Color>,
    pub(super) background_handle: Option<image::Handle>,
    pub(super) default_background_handle: image::Handle,
    pub(super) header_logo_handle: image::Handle,
    pub(super) header_logo_forever_handle: image::Handle,
    pub(super) active_tab: Tab,
    pub(super) show_settings: bool,
    pub(super) pending_install_after_pick: bool,
    pub(super) is_maximized: bool,
    pub(super) main_window: Option<window::Id>,
    pub(super) window_hidden: bool,
    pub(super) tray: Option<AppTray>,
    pub(super) proton_versions: Vec<ProtonInstall>,
    pub(super) announcements: Vec<NewsItem>,
    pub(super) patch_notes: Vec<NewsItem>,
    pub(super) news_loading: bool,
    pub(super) artworks: Vec<ArtworkItem>,
    pub(super) artworks_loading: bool,
    pub(super) artwork_thumbs: HashMap<String, image::Handle>,
    pub(super) cached_artwork_ids: HashSet<String>,
    pub(super) missing_artworks_count: usize,
    pub(super) artwork_search: String,
    pub(super) artwork_page: usize,
    pub(super) downloading_artwork: Option<(String, u8, bool)>,
    pub(super) downloading_all_thumbs: Option<(usize, usize)>,
    pub(super) addons: Vec<AddonInfo>,
    pub(super) recommended_addons: Vec<String>,
    pub(super) selected_addon: Option<AddonInfo>,
    pub(super) addon_search: String,
    pub(super) addon_tab: AddonTab,
    pub(super) addon_page: usize,
    pub(super) mods_tab: ModsTab,
    pub(super) mods_catalog: Vec<crate::core::mods::ModDefinition>,
    pub(super) hd_packs_catalog: Vec<crate::core::hd_packs::HdPackDef>,
    pub(super) hd_files_catalog: Vec<crate::core::hd_packs::HdPackFile>,
    pub(super) mod_releases: HashMap<String, (String, String)>,
    pub(super) hd_release: Option<String>,
    pub(super) custom_dlls: Vec<String>,
    pub(super) has_vanilla_fixes: bool,
    pub(super) hd_disk_state: crate::core::hd_packs::HdDiskState,
    pub(super) mod_download_queue: VecDeque<ModQueueItem>,
    pub(super) desktop_entry_installed: bool,
    pub(super) show_hd_pack_config: bool,
    pub(super) show_custom_addon: bool,
    pub(super) custom_addon_name: String,
    pub(super) custom_addon_url: String,
    pub(super) show_custom_mod: bool,
    pub(super) custom_mod_name: String,
    pub(super) custom_mod_dll: String,
    pub(super) custom_mod_url: String,
    pub(super) fov_input: String,
    pub(super) far_clip_input: String,
    pub(super) frill_input: String,
    pub(super) camera_input: String,
    pub(super) nameplate_input: String,
    pub(super) status_line: String,
    pub(super) progress: Option<f32>,
    pub(super) busy: bool,
    pub(super) game_running: bool,
    pub(super) last_game_launch: Option<std::time::Instant>,
    pub(super) cancel_flag: Arc<AtomicBool>,
}

impl OctoApp {
    pub fn new() -> (Self, Task<Message>) {
        let prefs = load_preferences();
        let (background_handle, artwork_accent, pending_artwork) =
            match prefs.background_artwork.as_deref() {
                Some(id) => match artwork::cached_artwork_path(id) {
                    Some(path) => {
                        let accent = artwork::get_or_extract_artwork_accent(id, &path)
                            .map(|(r, g, b)| Color::from_rgb(r, g, b));
                        let handle = match artwork::decode_background_rgba(&path) {
                            Some((w, h, rgba)) => image::Handle::from_rgba(w, h, rgba),
                            None => image::Handle::from_path(path),
                        };
                        (Some(handle), accent, None)
                    }
                    None => (None, None, Some(id.to_string())),
                },
                None => (None, None, None),
            };
        let default_bg_bytes = include_bytes!("../../assets/backgrounds/default_bg.jpg");
        let default_bg_accent = artwork::extract_dominant_accent_from_bytes(default_bg_bytes)
            .map(|(r, g, b)| Color::from_rgb(r, g, b));
        let palette = Palette::resolve(
            prefs.launcher_theme,
            prefs.modern_theme_mode,
            prefs.corner_roundness,
            artwork_accent.or(default_bg_accent),
        );
        let tray = AppTray::new(palette, prefs.tray_icon_style, prefs.logo_style);
        let proton_versions = platform::list_proton_versions();
        let status_line = match prefs.client_dir.as_deref() {
            Some(dir) => format!("Client: {dir}"),
            None => "No client folder selected — open Settings or click Install".to_string(),
        };
        let (announcements, patch_notes) =
            crate::core::news::load_cached_news().unwrap_or_default();
        let news_loading = announcements.is_empty() && patch_notes.is_empty();
        let (main_id, open_task) = window::open(main_window_settings(palette, prefs.logo_style));
        let addons_catalog = crate::core::catalogs::load_addons_catalog();
        let mods_catalog = crate::core::catalogs::load_mods_catalog();
        let hd_packs_catalog = crate::core::catalogs::load_hd_packs_catalog();
        let hd_files_catalog = crate::core::hd_packs::derive_individual_files(&hd_packs_catalog);

        let mut app = Self {
            fov_input: prefs.config.field_of_view.to_string(),
            far_clip_input: prefs.config.far_clip.to_string(),
            frill_input: prefs.config.frill_distance.to_string(),
            camera_input: prefs.config.camera_distance.to_string(),
            nameplate_input: prefs.config.nameplate_range.to_string(),
            prefs,
            auth_state: auth::load_auth_state(),
            palette,
            artwork_accent,
            default_bg_accent,
            background_handle,
            default_background_handle: image::Handle::from_bytes(default_bg_bytes.as_slice()),
            header_logo_handle: image::Handle::from_bytes(
                include_bytes!("../../assets/icons/header_logo.png").as_slice(),
            ),
            header_logo_forever_handle: image::Handle::from_bytes(
                include_bytes!("../../assets/icons/header_logo_forever.png").as_slice(),
            ),
            active_tab: Tab::News,
            show_settings: false,
            pending_install_after_pick: false,
            is_maximized: false,
            main_window: Some(main_id),
            window_hidden: false,
            tray,
            proton_versions,
            announcements,
            patch_notes,
            news_loading,
            artworks: Vec::new(),
            artworks_loading: false,
            artwork_thumbs: HashMap::new(),
            cached_artwork_ids: HashSet::new(),
            missing_artworks_count: 0,
            artwork_search: String::new(),
            artwork_page: 0,
            downloading_artwork: None,
            downloading_all_thumbs: None,
            addons: Vec::new(),
            recommended_addons: addons_catalog.recommended,
            selected_addon: None,
            addon_search: String::new(),
            addon_tab: AddonTab::Recommended,
            addon_page: 0,
            mods_tab: ModsTab::Mods,
            mods_catalog,
            hd_packs_catalog,
            hd_files_catalog,
            mod_releases: crate::core::mods::load_cached_mod_releases(),
            hd_release: crate::core::hd_packs::load_cached_hd_release(),
            custom_dlls: Vec::new(),
            has_vanilla_fixes: false,
            hd_disk_state: crate::core::hd_packs::HdDiskState::default(),
            mod_download_queue: VecDeque::new(),
            desktop_entry_installed: platform::is_desktop_entry_installed(),
            show_hd_pack_config: false,
            show_custom_addon: false,
            custom_addon_name: String::new(),
            custom_addon_url: String::new(),
            show_custom_mod: false,
            custom_mod_name: String::new(),
            custom_mod_dll: String::new(),
            custom_mod_url: String::new(),
            status_line,
            progress: None,
            busy: false,
            game_running: platform::is_game_running(),
            last_game_launch: None,
            cancel_flag: Arc::new(AtomicBool::new(false)),
        };

        app.refresh_mod_disk_state();
        let mut tasks = vec![
            open_task.map(Message::WindowOpened),
            Task::done(Message::LoadNews),
            Task::perform(
                crate::core::catalogs::sync_remote_catalogs(false),
                Message::RemoteCatalogsSynced,
            ),
            Task::perform(
                async {
                    let _ =
                        tokio::task::spawn_blocking(crate::core::self_update::cleanup_old_binary)
                            .await;
                },
                |_| Message::Noop,
            ),
        ];
        if pending_artwork.is_some() {
            tasks.push(Task::done(Message::LoadArtworks));
        }
        if app.desktop_entry_installed {
            let palette = app.palette;
            let shortcut_style = app.prefs.shortcut_icon_style;
            let logo_style = app.prefs.logo_style;
            tasks.push(Task::perform(
                async move {
                    let _ = tokio::task::spawn_blocking(move || {
                        let _ = platform::refresh_desktop_entry_if_moved(
                            || {
                                crate::ui::logo::render_shortcut_rgba(
                                    palette,
                                    shortcut_style,
                                    logo_style,
                                    256,
                                )
                            },
                            256,
                        );
                    })
                    .await;
                },
                |_| Message::Noop,
            ));
        }
        if app.prefs.use_torrent_download
            && app.prefs.share_downloads
            && let Some(dir) = app.prefs.client_dir.clone()
            && is_valid_client_dir(std::path::Path::new(&dir))
        {
            tasks.push(Task::perform(
                async move {
                    torrent::start_seeding(std::path::Path::new(&dir))
                        .await
                        .map_err(|e| e.to_string())
                },
                Message::SeedingStarted,
            ));
        }
        (app, Task::batch(tasks))
    }

    pub fn title(&self, _id: window::Id) -> String {
        format!("OctoWoW Launcher — {}", self.prefs.server.realm_name())
    }

    pub fn theme(&self, _id: window::Id) -> Theme {
        if self.palette.is_dark {
            Theme::Dark
        } else {
            Theme::Light
        }
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let mut subs = Vec::new();
        if self.tray.is_some() {
            subs.push(iced::time::every(Duration::from_millis(250)).map(|_| Message::PollTray));
        }
        subs.push(iced::time::every(Duration::from_secs(2)).map(|_| Message::PollGameStatus));
        if self.prefs.launcher_theme == LauncherTheme::ModernSolid
            || self.prefs.tray_icon_style == TrayIconStyle::Monochrome
        {
            subs.push(iced::time::every(Duration::from_secs(2)).map(|_| Message::PollSystemTheme));
        }
        Subscription::batch(subs)
    }

    pub(in crate::ui) fn refresh_artwork_disk_state(&mut self) {
        self.cached_artwork_ids = self
            .artworks
            .iter()
            .filter(|item| artwork::cached_thumb_path(&item.id).is_some())
            .map(|item| item.id.clone())
            .collect();
        self.missing_artworks_count = artwork::missing_thumb_count(&self.artworks);
    }

    pub(in crate::ui) fn refresh_mod_disk_state(&mut self) {
        if let Some(dir) = self.prefs.client_dir.as_deref() {
            let path = std::path::Path::new(dir);
            self.custom_dlls = crate::core::mods::list_dlls_txt(path);
            self.has_vanilla_fixes =
                crate::config::resolve_path_ci(path, &["VanillaFixes.exe"]).is_file();
            self.hd_disk_state = crate::core::hd_packs::HdDiskState::scan(path);
        } else {
            self.custom_dlls.clear();
            self.has_vanilla_fixes = false;
            self.hd_disk_state = crate::core::hd_packs::HdDiskState::default();
        }
    }

    pub(in crate::ui) fn persist(&self) {
        if let Err(err) = save_preferences(&self.prefs) {
            tracing::error!("Failed to save preferences: {err}");
        }
    }

    pub(in crate::ui) fn refresh_palette(&mut self) {
        self.palette = Palette::resolve(
            self.prefs.launcher_theme,
            self.prefs.modern_theme_mode,
            self.prefs.corner_roundness,
            self.artwork_accent.or(self.default_bg_accent),
        );
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        if matches!(message, Message::Noop) {
            return Task::none();
        }
        if let Some(task) = self.handle_window_message(message.clone()) {
            return task;
        }
        if let Some(task) = self.handle_settings_message(message.clone()) {
            return task;
        }
        if let Some(task) = self.handle_launcher_message(message.clone()) {
            return task;
        }
        if let Some(task) = self.handle_addons_mods_message(message) {
            return task;
        }
        Task::none()
    }

    pub fn view(&self, _id: window::Id) -> Element<'_, Message> {
        let p = self.palette;

        let is_forever = self.prefs.client_branch == ClientBranch::Forever116;
        let tab_spacing = if p.is_warcraft() {
            tokens::SPACE_MD
        } else {
            4.0
        };
        let mut tabs_row = row![seg_tab("News", self.active_tab == Tab::News, Tab::News, p)]
            .spacing(tab_spacing)
            .align_y(Alignment::Center);
        tabs_row = tabs_row.push(seg_tab(
            "Addons",
            self.active_tab == Tab::Addons,
            Tab::Addons,
            p,
        ));
        if !is_forever {
            tabs_row = tabs_row.push(seg_tab("Mods", self.active_tab == Tab::Mods, Tab::Mods, p));
        }
        let tabs_row = tabs_row
            .push(seg_tab(
                "Artworks",
                self.active_tab == Tab::Artworks,
                Tab::Artworks,
                p,
            ))
            .push(seg_tab(
                "Theme",
                self.active_tab == Tab::Theme,
                Tab::Theme,
                p,
            ));
        let segmented_tabs: Element<'_, Message> = if p.is_warcraft() {
            tabs_row.into()
        } else {
            container(tabs_row.padding(4))
                .style(theme::segmented_bar_style(p))
                .into()
        };

        let locale_picker = pick_list(
            ClientLocale::ALL
                .iter()
                .map(|l| l.tag().to_string())
                .collect::<Vec<_>>(),
            Some(self.prefs.locale.tag().to_string()),
            |tag| {
                let loc = ClientLocale::ALL
                    .iter()
                    .copied()
                    .find(|l| l.tag() == tag)
                    .unwrap_or_default();
                Message::SelectLocale(loc)
            },
        )
        .style(theme::cosmic_pick_list_style(p))
        .menu_style(theme::cosmic_menu_style(p))
        .text_size(tokens::FONT_CAPTION);

        let window_controls = row![
            locale_picker,
            circle_btn(icons::GEAR, p, Message::ToggleSettings(true)),
            circle_btn(icons::MINIMIZE, p, Message::MinimizeWindow),
            circle_btn(
                if self.is_maximized {
                    icons::RESTORE
                } else {
                    icons::MAXIMIZE
                },
                p,
                Message::ToggleMaximizeWindow,
            ),
            circle_btn(icons::CLOSE, p, Message::CloseWindow),
        ]
        .spacing(6)
        .align_y(Alignment::Center);

        let (logo_handle, logo_height) = if is_forever {
            (
                &self.header_logo_forever_handle,
                tokens::HEADER_FOREVER_LOGO_HEIGHT,
            )
        } else {
            (&self.header_logo_handle, tokens::HEADER_LOGO_HEIGHT)
        };
        let header_bar = mouse_area(
            row![
                container(
                    image(logo_handle.clone())
                        .height(logo_height)
                        .content_fit(ContentFit::Contain),
                )
                .width(tokens::HEADER_LOGO_SLOT_WIDTH)
                .align_x(Alignment::Center),
                space::horizontal(),
                segmented_tabs,
                space::horizontal(),
                container(window_controls)
                    .height(logo_height)
                    .align_y(Alignment::Start),
            ]
            .align_y(Alignment::Center)
            .padding([2, 0]),
        )
        .on_press(Message::DragWindow);

        let center_content = render_tab_content(self, self.active_tab, p);

        let is_forever = self.prefs.client_branch == ClientBranch::Forever116;
        let active_dir = if is_forever {
            &self.prefs.forever_dir
        } else {
            &self.prefs.client_dir
        };
        let primary_label = if active_dir.is_none() {
            "Install"
        } else {
            "Play"
        };

        let status_block: Element<'_, Message> = if let Some(val) = self.progress {
            column![
                progress_bar(0.0..=1.0, val)
                    .style(theme::cosmic_progress_bar_style(p))
                    .length(280)
                    .girth(6),
                text(&self.status_line)
                    .size(tokens::FONT_MICRO)
                    .color(p.text_muted),
            ]
            .spacing(tokens::SPACE_XS)
            .into()
        } else {
            let auth_row: Element<'_, Message> = if self.auth_state.is_signed_in() {
                let label = if self.auth_state.eligible {
                    "Signed in (Priority login)"
                } else {
                    "Signed in (Standard login)"
                };
                row![
                    accent_text(label, tokens::FONT_BODY, p),
                    button(
                        text("Sign out")
                            .size(tokens::FONT_CAPTION)
                            .color(p.text_muted),
                    )
                    .style(theme::ghost_button_style(p))
                    .padding([2, 6])
                    .on_press(Message::SignOutPriority),
                ]
                .spacing(tokens::SPACE_SM)
                .align_y(Alignment::Center)
                .into()
            } else {
                button(
                    row![
                        tabler_icon(icons::LINK_EXTERNAL, tokens::ICON_SM).color(p.accent_fg),
                        accent_text("Sign in for priority login", tokens::FONT_BODY, p),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .style(theme::ghost_button_style(p))
                .padding([2, 4])
                .on_press(Message::SignInPriority)
                .into()
            };
            column![
                auth_row,
                text(&self.status_line)
                    .size(tokens::FONT_MICRO)
                    .color(p.text_secondary)
                    .wrapping(text::Wrapping::WordOrGlyph),
            ]
            .spacing(2)
            .into()
        };

        let branch_btn = |label: &'static str, branch: ClientBranch| {
            let active = self.prefs.client_branch == branch;
            if !p.is_warcraft() {
                return button(text(label).size(tokens::FONT_CAPTION).color(if active {
                    p.accent_text
                } else {
                    p.text_secondary
                }))
                .style(theme::segmented_tab_style(p, active))
                .padding([6, 10])
                .on_press_maybe(
                    (!self.busy && !self.game_running)
                        .then_some(Message::SelectClientBranch(branch)),
                );
            }
            let underline = container(space::horizontal())
                .width(tokens::NAV_UNDERLINE_WIDTH)
                .height(tokens::NAV_UNDERLINE_HEIGHT)
                .style(theme::nav_underline_style(p, active));
            button(
                column![
                    text(label).font(theme::WOW_FONT).size(tokens::FONT_SECTION),
                    underline,
                ]
                .spacing(tokens::SPACE_XS)
                .align_x(Alignment::Center),
            )
            .style(theme::nav_tab_style(p, active))
            .padding([4, 8])
            .on_press_maybe(
                (!self.busy && !self.game_running).then_some(Message::SelectClientBranch(branch)),
            )
        };

        let mut footer = row![container(status_block).width(Length::Fill)]
            .spacing(tokens::SPACE_MD)
            .align_y(Alignment::Center);

        if SERVER.features.forever {
            let branch_row = row![
                branch_btn("1.12", ClientBranch::Classic112),
                branch_btn("Forever", ClientBranch::Forever116),
            ];
            let branch_widget: Element<'_, Message> = if p.is_warcraft() {
                branch_row
                    .spacing(tokens::SPACE_SM)
                    .align_y(Alignment::Center)
                    .into()
            } else {
                container(branch_row.spacing(3).padding(3))
                    .style(theme::segmented_bar_style(p))
                    .into()
            };
            footer = footer.push(branch_widget);
        }

        footer = footer
            .push(if self.busy {
                button(text("Cancel").size(tokens::FONT_BODY))
                    .style(theme::outlined_button_style(p))
                    .padding([10, 18])
                    .on_press(Message::CancelVerify)
            } else {
                button(text("Verify").size(tokens::FONT_BODY))
                    .style(theme::outlined_button_style(p))
                    .padding([10, 18])
                    .on_press_maybe(
                        (!self.busy && !self.game_running).then_some(Message::StartVerify),
                    )
            })
            .push(
                button(
                    text(primary_label)
                        .font(p.display_font())
                        .size(if p.is_warcraft() {
                            tokens::FONT_CTA
                        } else {
                            tokens::FONT_HEADING
                        }),
                )
                .style(theme::primary_pill_btn_style(p))
                .padding([12, 34])
                .on_press_maybe((!self.busy && !self.game_running).then_some(Message::LaunchGame)),
            );

        let has_bg = p.is_warcraft();
        let foreground = container(
            column![header_bar, center_content, footer]
                .spacing(tokens::SPACE_LG)
                .padding([10, 22])
                .height(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .style(theme::window_shell_style(p, has_bg));

        let base_view: Element<'_, Message> = if has_bg {
            let bg_handle = self
                .background_handle
                .as_ref()
                .unwrap_or(&self.default_background_handle);
            stack![
                container(
                    image(bg_handle.clone())
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .content_fit(ContentFit::Cover),
                )
                .width(Length::Fill)
                .height(Length::Fill)
                .clip(true),
                foreground,
            ]
            .into()
        } else {
            foreground.into()
        };

        if self.show_settings {
            stack![base_view, resize_handles(), modals::settings::view(self, p)].into()
        } else if self.show_hd_pack_config {
            stack![base_view, resize_handles(), modals::hd_packs::view(self, p)].into()
        } else if let Some(ref addon) = self.selected_addon {
            stack![
                base_view,
                resize_handles(),
                modals::addon_detail::view(addon, p)
            ]
            .into()
        } else {
            stack![base_view, resize_handles()].into()
        }
    }
}
