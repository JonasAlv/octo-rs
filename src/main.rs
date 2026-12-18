#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

mod config;
mod core;
mod platform;
mod ui;

use tracing_subscriber::EnvFilter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

use config::{Preferences, init_log_file_path, load_preferences, prune_old_logs};
use ui::app::OctoApp;

fn log_system_info(prefs: &Preferences) {
    tracing::info!(
        "OctoWoW Launcher v{} ({} {})",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH
    );

    #[cfg(target_os = "linux")]
    {
        if let Ok(os_rel) = std::fs::read_to_string("/etc/os-release")
            && let Some(pretty) = os_rel.lines().find_map(|l| l.strip_prefix("PRETTY_NAME="))
        {
            tracing::info!("Distro: {}", pretty.trim_matches('"'));
        }
        if let Ok(cpuinfo) = std::fs::read_to_string("/proc/cpuinfo") {
            let cores = cpuinfo
                .lines()
                .filter(|l| l.starts_with("processor"))
                .count();
            let model = cpuinfo
                .lines()
                .find_map(|l| l.strip_prefix("model name"))
                .and_then(|s| s.split_once(':'))
                .map(|(_, v)| v.trim())
                .unwrap_or("Unknown CPU");
            tracing::info!("CPU: {} ({} threads)", model, cores);
        }
        if let Ok(meminfo) = std::fs::read_to_string("/proc/meminfo")
            && let Some(kb_str) = meminfo
                .lines()
                .find_map(|l| l.strip_prefix("MemTotal:"))
                .and_then(|s| s.split_whitespace().next())
            && let Ok(kb) = kb_str.parse::<u64>()
        {
            tracing::info!("RAM: {} MB", kb / 1024);
        }
        if let Ok(entries) = std::fs::read_dir("/sys/class/drm") {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with("card") && !name.contains('-') {
                    let uevent = entry.path().join("device/uevent");
                    if let Ok(raw) = std::fs::read_to_string(uevent) {
                        let driver = raw
                            .lines()
                            .find_map(|l| l.strip_prefix("DRIVER="))
                            .unwrap_or("unknown");
                        let pci_id = raw
                            .lines()
                            .find_map(|l| l.strip_prefix("PCI_ID="))
                            .unwrap_or("unknown");
                        tracing::info!("GPU ({}): driver={}, pci_id={}", name, driver, pci_id);
                    }
                }
            }
        }
        let has_umu = std::env::var_os("PATH")
            .map(|p| std::env::split_paths(&p).any(|d| d.join("umu-run").is_file()))
            .unwrap_or(false);
        tracing::info!(
            "Runners: umu-run={}, wine-cachyOS={}, steam_protons={}",
            has_umu,
            platform::has_wine_cachyos(),
            platform::list_proton_versions().len()
        );
    }

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        let run_ps = |script: &str| -> Option<String> {
            let out = std::process::Command::new("powershell")
                .args(["-NoProfile", "-Command", script])
                .creation_flags(CREATE_NO_WINDOW)
                .output()
                .ok()?;
            let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
            (!s.is_empty()).then_some(s)
        };

        if let Some(os) = run_ps(
            "(Get-CimInstance Win32_OperatingSystem | ForEach-Object { \"$($_.Caption) ($($_.Version))\" })",
        ) {
            tracing::info!("OS: {os}");
        }
        let threads = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(0);
        if let Some(cpu) = run_ps(
            "(Get-CimInstance Win32_Processor | Select-Object -First 1 -ExpandProperty Name)",
        ) {
            tracing::info!("CPU: {cpu} ({threads} threads)");
        }
        if let Some(ram_mb) = run_ps(
            "[math]::Round((Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory / 1MB)",
        ) {
            tracing::info!("RAM: {ram_mb} MB");
        }
        if let Some(gpus) = run_ps(
            "(Get-CimInstance Win32_VideoController | Select-Object -ExpandProperty Name) -join ', '",
        ) {
            tracing::info!("GPU: {gpus}");
        }
    }

    tracing::info!(
        "Config: server={:?}, locale={}, software_rendering={}, client_dir={:?}",
        prefs.server,
        prefs.locale.tag(),
        prefs.software_rendering,
        prefs.client_dir
    );
}

fn main() -> iced::Result {
    let file_layer = init_log_file_path().ok().and_then(|path| {
        let parent = path.parent()?;
        let filename = path.file_name()?.to_str()?;
        std::fs::create_dir_all(parent).ok()?;
        let appender = tracing_appender::rolling::never(parent, filename);
        prune_old_logs(parent, 10);
        Some(
            tracing_subscriber::fmt::layer()
                .with_ansi(false)
                .with_writer(appender),
        )
    });

    tracing_subscriber::registry()
        .with(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("warn,sctk_adwaita=error,octolauncher=debug")),
        )
        .with(tracing_subscriber::fmt::layer())
        .with(file_layer)
        .init();

    tracing::info!("OctoLauncher (octo-rs) starting...");

    let prefs = load_preferences();
    log_system_info(&prefs);
    if prefs.software_rendering {
        // SAFETY: Called once at startup before any background threads or the iced runtime exist.
        unsafe { std::env::set_var("ICED_BACKEND", "tiny-skia") };
    } else {
        #[cfg(target_os = "linux")]
        if std::env::var_os("WGPU_BACKEND").is_none() {
            // Prefer OpenGL/EGL over Vulkan on Linux to avoid large Mesa RADV heap allocations.
            // SAFETY: Called once at startup before any background threads or the iced runtime exist.
            unsafe { std::env::set_var("WGPU_BACKEND", "gl") };
        }
    }
    iced::daemon(OctoApp::new, OctoApp::update, OctoApp::view)
        .title(OctoApp::title)
        .theme(OctoApp::theme)
        .subscription(OctoApp::subscription)
        .antialiasing(true)
        .font(include_bytes!("../assets/fonts/tabler-icons.ttf"))
        .font(include_bytes!("../assets/fonts/Goodmountain-Regular.otf"))
        .font(include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf"))
        .run()
}
