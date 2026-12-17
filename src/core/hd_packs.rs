use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};
use futures::StreamExt;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;

use crate::config::resolve_path_ci;

pub const HD_INDEX_URL: &str = "https://pub-a854abaa40ad406a86b1fc6390dd259c.r2.dev/index.html";
pub const HD_README_URL: &str = "https://github.com/fmustafayaman/OctoWoW-HD-Switch#readme";
const HD_MANIFEST_URL: &str =
    "https://github.com/fmustafayaman/OctoWoW-HD-Switch/releases/latest/download/manifest-v3.json";
const HD_SWITCH_ZIP_URL: &str = "https://github.com/fmustafayaman/OctoWoW-HD-Switch/releases/download/v1.2.7/OctoWoW-HD-Switch-v1.2.7.zip";
const HD_CACHE_TTL_SECS: u64 = 6 * 3600;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CachedHdFile {
    url: String,
    sha256: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct HdManifestCache {
    #[serde(default)]
    fetched_at_unix: u64,
    #[serde(default)]
    release: String,
    #[serde(default)]
    switch_zip_url: String,
    #[serde(default)]
    files: HashMap<String, CachedHdFile>,
}

#[derive(Debug, Deserialize)]
struct RemoteManifestFile {
    asset: String,
    #[serde(default)]
    url: Option<String>,
    sha256: String,
}

#[derive(Debug, Deserialize)]
struct RemoteManifestComponent {
    #[serde(default)]
    files: Vec<RemoteManifestFile>,
}

#[derive(Debug, Deserialize)]
struct RemoteManifest {
    release: String,
    #[serde(default)]
    components: Vec<RemoteManifestComponent>,
}

fn hd_cache_path() -> Result<PathBuf> {
    Ok(crate::config::app_config_dir()?.join("hd_packs_cache.toml"))
}

fn load_hd_cache_file() -> HdManifestCache {
    let Ok(path) = hd_cache_path() else {
        return HdManifestCache::default();
    };
    let Ok(raw) = std::fs::read_to_string(path) else {
        return HdManifestCache::default();
    };
    toml::from_str(&raw).unwrap_or_default()
}

fn save_hd_cache_file(cache: &HdManifestCache) {
    let Ok(path) = hd_cache_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(raw) = toml::to_string_pretty(cache) {
        let tmp = path.with_extension("tmp");
        if std::fs::write(&tmp, raw).is_ok() {
            let _ = std::fs::rename(&tmp, &path);
        }
    }
}

pub fn load_cached_hd_release() -> Option<String> {
    let r = load_hd_cache_file().release;
    (!r.is_empty()).then_some(r)
}

pub async fn fetch_latest_hd_manifest() -> Option<String> {
    let cached = load_hd_cache_file();
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    if !cached.release.is_empty() && now.saturating_sub(cached.fetched_at_unix) < HD_CACHE_TTL_SECS
    {
        return Some(cached.release);
    }

    let client = reqwest::Client::builder()
        .user_agent("octo-rs/0.1")
        .timeout(Duration::from_secs(10))
        .build()
        .ok()?;
    let resp = client.get(HD_MANIFEST_URL).send().await.ok()?;
    if !resp.status().is_success() {
        return (!cached.release.is_empty()).then_some(cached.release);
    }
    let manifest: RemoteManifest = resp.json().await.ok()?;
    let mut files = HashMap::new();
    for comp in manifest.components {
        for f in comp.files {
            if let Some(url) = f.url {
                files.insert(
                    f.asset,
                    CachedHdFile {
                        url,
                        sha256: f.sha256,
                    },
                );
            }
        }
    }
    let release = manifest.release;
    let switch_zip_url = format!(
        "https://github.com/fmustafayaman/OctoWoW-HD-Switch/releases/download/{release}/OctoWoW-HD-Switch-{release}.zip"
    );
    let next = HdManifestCache {
        fetched_at_unix: now,
        release: release.clone(),
        switch_zip_url,
        files,
    };
    save_hd_cache_file(&next);
    Some(release)
}

#[derive(Debug, Clone, Copy)]
pub struct HdPackFile {
    pub label: &'static str,
    pub install_as: &'static str,
    pub size_label: &'static str,
    pub url: &'static str,
    pub sha256: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct HdPackDef {
    pub id: &'static str,
    pub name: &'static str,
    pub version: &'static str,
    pub size_label: &'static str,
    pub description: &'static str,
    pub recommended: bool,
    pub includes_hd_switch: bool,
    pub files: &'static [HdPackFile],
}

#[derive(Debug, Clone)]
pub struct HdPackProgress {
    pub pack_name: String,
    pub file_name: String,
    pub file_idx: usize,
    pub file_total: usize,
    pub fraction: f32,
}

const PATCH_A: HdPackFile = HdPackFile {
    label: "Player Characters & NPCs",
    install_as: "patch-A.mpq",
    size_label: "1.75 GB",
    url: "https://pub-0f05631d243e4046993fc02ca7be9542.r2.dev/patches/patch-A.mpq",
    sha256: "d20a2480d322339fc8319d3a6922a895a189c7a9d6a39134d44731cc9e8927bb",
};
const PATCH_B: HdPackFile = HdPackFile {
    label: "Buildings",
    install_as: "patch-B.mpq",
    size_label: "1.61 GB",
    url: "https://pub-0f05631d243e4046993fc02ca7be9542.r2.dev/patches/patch-B.mpq",
    sha256: "82758e1b95eb8fabd5defe7de35ae9babb1102e9d4bbf740dcdcbfd9a2fe1d01",
};
const PATCH_C: HdPackFile = HdPackFile {
    label: "Creatures & Druid Forms",
    install_as: "patch-C.mpq",
    size_label: "2.08 GB",
    url: "https://pub-0f05631d243e4046993fc02ca7be9542.r2.dev/patches/patch-C.mpq",
    sha256: "74557dfc1e82da9b66525a925ff49d36029b1a5612391e529e42c4d7ad0db48b",
};
const PATCH_D: HdPackFile = HdPackFile {
    label: "Doodads",
    install_as: "patch-D.mpq",
    size_label: "1.65 GB",
    url: "https://pub-0f05631d243e4046993fc02ca7be9542.r2.dev/patches/patch-D.mpq",
    sha256: "ab46954bf0bbf0fa83ad0b0a3ab56f4392860b2d526b3275ba584ace420e5b06",
};
const PATCH_E: HdPackFile = HdPackFile {
    label: "Environment",
    install_as: "patch-E.mpq",
    size_label: "686.3 MB",
    url: "https://pub-0f05631d243e4046993fc02ca7be9542.r2.dev/patches/patch-E.mpq",
    sha256: "7944a61ce1a3bd66a46a2eb05ab94ae99887d494092fa8ade0e5b79b66c2855d",
};
const PATCH_F: HdPackFile = HdPackFile {
    label: "Slimmer Female Models (Little Extra Less)",
    install_as: "Patch-F.mpq",
    size_label: "53.4 MB",
    url: "https://pub-a854abaa40ad406a86b1fc6390dd259c.r2.dev/v1.2.7/Patch-F.mpq",
    sha256: "6d63eee2f45794580be33b007d598abf8ae1acca4660eef5f98984db03a67cbd",
};
const PATCH_G: HdPackFile = HdPackFile {
    label: "Gear & Weapons",
    install_as: "patch-G.mpq",
    size_label: "738.7 MB",
    url: "https://pub-0f05631d243e4046993fc02ca7be9542.r2.dev/patches/patch-G.mpq",
    sha256: "6100c54ac0e8729f76d3f276881789175c6cd2899107d6fa3a6e4d0d66937df",
};
const PATCH_H: HdPackFile = HdPackFile {
    label: "OctoWoW HD Fixes",
    install_as: "Patch-H.mpq",
    size_label: "29.0 MB",
    url: "https://pub-a854abaa40ad406a86b1fc6390dd259c.r2.dev/v1.2.7/Patch-H.mpq",
    sha256: "62ea1916602d9b87c9beb3ea1a35ff027193275ebde973a8ffa09694907cb224",
};
const PATCH_I: HdPackFile = HdPackFile {
    label: "Interface",
    install_as: "patch-I.mpq",
    size_label: "154.6 MB",
    url: "https://pub-0f05631d243e4046993fc02ca7be9542.r2.dev/patches/patch-I.mpq",
    sha256: "16f7e45adbcff14dd635d30fc058ce4dca4ea832c66a41aeedc284506870bbd3",
};
const PATCH_M: HdPackFile = HdPackFile {
    label: "Maps & Loading Screens",
    install_as: "patch-M.mpq",
    size_label: "418.2 MB",
    url: "https://pub-0f05631d243e4046993fc02ca7be9542.r2.dev/patches/patch-M.mpq",
    sha256: "088652f39568d9a891679f67c142f35186c483b3ed9984faaf78f8d59c40aabf",
};
const PATCH_O: HdPackFile = HdPackFile {
    label: "Twow Raid Visuals",
    install_as: "patch-O.mpq",
    size_label: "8.9 MB",
    url: "https://pub-a854abaa40ad406a86b1fc6390dd259c.r2.dev/v1.2.7/patch-O.mpq",
    sha256: "6f1f88d688247c1221af478a38651ffd6df8d66c4493ec82824e632f3ac64278",
};
const PATCH_P: HdPackFile = HdPackFile {
    label: "Spell Particle Effects",
    install_as: "patch-P.mpq",
    size_label: "6.9 MB",
    url: "https://pub-0f05631d243e4046993fc02ca7be9542.r2.dev/patches/patch-P.mpq",
    sha256: "7d0f4d22362bc0923f1802980f0c18e09964a2021c79ea604dbdc6d51b550399",
};
const PATCH_S: HdPackFile = HdPackFile {
    label: "Sounds & Music",
    install_as: "patch-S.mpq",
    size_label: "250.6 MB",
    url: "https://pub-0f05631d243e4046993fc02ca7be9542.r2.dev/patches/patch-S.mpq",
    sha256: "328d683683eea6d4237b6c5a86abc0a2049fbf9fe4a05ced8901b9d9e28d5bc5",
};
const PATCH_T: HdPackFile = HdPackFile {
    label: "HD Character Textures & Gear (Standard)",
    install_as: "patch-T.mpq",
    size_label: "516.9 MB",
    url: "https://pub-0f05631d243e4046993fc02ca7be9542.r2.dev/patches/extras/patch-T.mpq",
    sha256: "7a0e46eb84df229bfff2b36f481a08ee62f0f30091fa07e0558ccee0b366c3f4",
};
const PATCH_Z: HdPackFile = HdPackFile {
    label: "Merged Game Tables (DBC)",
    install_as: "patch-Z.mpq",
    size_label: "281 KB",
    url: "https://pub-a854abaa40ad406a86b1fc6390dd259c.r2.dev/v1.2.7/patch-Z.mpq",
    sha256: "505b6fadbbdcde4df0bc04077148eee3ac240798a599095f5c584f0df379db83",
};

const CORE_HD_FILES: &[HdPackFile] = &[PATCH_A, PATCH_C, PATCH_T, PATCH_H, PATCH_Z];
const LITTLE_EXTRA_LESS_FILES: &[HdPackFile] = &[PATCH_F];
const WORLD_HD_FILES: &[HdPackFile] = &[PATCH_B, PATCH_D, PATCH_E];
const GEAR_HD_FILES: &[HdPackFile] = &[PATCH_G];
const UI_MAPS_HD_FILES: &[HdPackFile] = &[PATCH_I, PATCH_M];
const EFFECTS_HD_FILES: &[HdPackFile] = &[PATCH_P, PATCH_O];
const AUDIO_HD_FILES: &[HdPackFile] = &[PATCH_S];

const ULTRA_HD_FILES: &[HdPackFile] = &[
    HdPackFile {
        label: "Ultra-base Character & Gear Textures",
        install_as: "patch-T.mpq",
        size_label: "476.2 MB",
        url: "https://pub-0f05631d243e4046993fc02ca7be9542.r2.dev/patches/patch-T.mpq",
        sha256: "f18553b0e1318b3d3e58c52c24f839bd43a39f86d2798a312256e6c066ece05d",
    },
    HdPackFile {
        label: "Ultra HD 4x Character & Armor Textures",
        install_as: "patch-U.mpq",
        size_label: "1.66 GB",
        url: "https://pub-0f05631d243e4046993fc02ca7be9542.r2.dev/patches/patch-U.mpq",
        sha256: "b768b829d6042dae6928fd95c41704907fe2ce4c952b54b9e8350b37c0537215",
    },
    HdPackFile {
        label: "Ultra HD Fixes (Goblin Faces)",
        install_as: "Patch-V.mpq",
        size_label: "15 KB",
        url: "https://pub-a854abaa40ad406a86b1fc6390dd259c.r2.dev/v1.2.7/Patch-V.mpq",
        sha256: "7408cb6f7cbe76e755737c97cdcacc28b6be6fb153ec2ddf95f7bd4a187d061f",
    },
];

const LITTLE_EXTRA_FILES: &[HdPackFile] = &[HdPackFile {
    label: "Little Extra Female Models",
    install_as: "Patch-X.mpq",
    size_label: "49.3 MB",
    url: "https://pub-a854abaa40ad406a86b1fc6390dd259c.r2.dev/v1.2.7/Patch-X.mpq",
    sha256: "c5b106ac8ef62e0c2f010cb19393a438f46a1cee5b70a5354973c4e3fda95fb6",
}];

const BIKINI_ARMOR_FILES: &[HdPackFile] = &[HdPackFile {
    label: "Bikini Armor 4x Textures",
    install_as: "Patch-W.mpq",
    size_label: "10.0 MB",
    url: "https://pub-a854abaa40ad406a86b1fc6390dd259c.r2.dev/v1.2.7/Patch-W.mpq",
    sha256: "8a6d643851ce5fc0f4fc6526e34bd9596b6be21862a1cd6c8faf44a83012508a",
}];

const NUDE_SKINS_FILES: &[HdPackFile] = &[HdPackFile {
    label: "Nude Skins (18+)",
    install_as: "Patch-Y.mpq",
    size_label: "47.9 MB",
    url: "https://pub-a854abaa40ad406a86b1fc6390dd259c.r2.dev/v1.2.7/Patch-Y.mpq",
    sha256: "03df0aef824fc71c9d9bd7196f90d906807f5d59a738fae0550111f368f55b82",
}];

pub const ALL_INDIVIDUAL_FILES: &[HdPackFile] = &[
    PATCH_A,
    PATCH_C,
    PATCH_T,
    PATCH_F,
    PATCH_H,
    PATCH_Z,
    PATCH_B,
    PATCH_D,
    PATCH_E,
    PATCH_G,
    PATCH_I,
    PATCH_M,
    PATCH_O,
    PATCH_P,
    PATCH_S,
    ULTRA_HD_FILES[0],
    ULTRA_HD_FILES[1],
    ULTRA_HD_FILES[2],
    LITTLE_EXTRA_FILES[0],
    BIKINI_ARMOR_FILES[0],
    NUDE_SKINS_FILES[0],
];

pub const HD_PACKS: &[HdPackDef] = &[
    HdPackDef {
        id: "octowow-hd-core",
        name: "OctoWoW HD Core (Characters & Creatures)",
        version: "v1.2.7",
        size_label: "5 files · 4.4 GB",
        description: "Recommended base: HD character models, creatures/druid forms, textures, defect fixes, merged tables, and HDSwitch.",
        recommended: true,
        includes_hd_switch: true,
        files: CORE_HD_FILES,
    },
    HdPackDef {
        id: "hd-world",
        name: "HD World & Environment",
        version: "v1.2.7",
        size_label: "3 files · 3.9 GB",
        description: "Project Reforged buildings, doodads, and environment textures (patch-B, D, E).",
        recommended: false,
        includes_hd_switch: false,
        files: WORLD_HD_FILES,
    },
    HdPackDef {
        id: "hd-gear",
        name: "HD Gear & Weapons",
        version: "v1.2.7",
        size_label: "1 file · 738.7 MB",
        description: "Project Reforged high-resolution armor and weapon models/textures (patch-G).",
        recommended: false,
        includes_hd_switch: false,
        files: GEAR_HD_FILES,
    },
    HdPackDef {
        id: "hd-ui-maps",
        name: "HD Interface & Maps",
        version: "v1.2.7",
        size_label: "2 files · 572.8 MB",
        description: "Updated UI elements, world maps, and loading screens (patch-I, M).",
        recommended: false,
        includes_hd_switch: false,
        files: UI_MAPS_HD_FILES,
    },
    HdPackDef {
        id: "hd-effects",
        name: "HD Spell & Raid Visuals",
        version: "v1.2.7",
        size_label: "2 files · 15.8 MB",
        description: "Updated spell particle effects and Twow Raid Visuals with OctoWoW spell tables (patch-P, O).",
        recommended: false,
        includes_hd_switch: false,
        files: EFFECTS_HD_FILES,
    },
    HdPackDef {
        id: "hd-audio",
        name: "HD Sounds & Music",
        version: "v1.2.7",
        size_label: "1 file · 250.6 MB",
        description: "Project Reforged updated sound effects and music (patch-S.mpq), toggleable independently of visual packs.",
        recommended: false,
        includes_hd_switch: false,
        files: AUDIO_HD_FILES,
    },
    HdPackDef {
        id: "ultra-hd",
        name: "Ultra HD",
        version: "v1.2.7",
        size_label: "3 files · 2.1 GB",
        description: "Project Reforged 4x character and armor textures (replaces standard T with Ultra-base T; needs more VRAM).",
        recommended: false,
        includes_hd_switch: false,
        files: ULTRA_HD_FILES,
    },
    HdPackDef {
        id: "little-extra-less",
        name: "Little Extra Less",
        version: "v1.2.7",
        size_label: "1 file · 53.4 MB",
        description: "Slimmer A Little Extra Less female body models for Night Elf, Human, Troll, and High Elf women (Patch-F).",
        recommended: false,
        includes_hd_switch: false,
        files: LITTLE_EXTRA_LESS_FILES,
    },
    HdPackDef {
        id: "little-extra",
        name: "Little Extra",
        version: "v1.2.7",
        size_label: "1 file · 49.3 MB",
        description: "Original A Little Extra female body models for Night Elf, Human, Troll, and High Elf women (Patch-X).",
        recommended: false,
        includes_hd_switch: false,
        files: LITTLE_EXTRA_FILES,
    },
    HdPackDef {
        id: "bikini-armor",
        name: "Bikini armor",
        version: "v1.2.7",
        size_label: "1 file · 10.0 MB",
        description: "Revealing 4x versions of chest and leg armor textures (mostly female, plus a few unisex pieces).",
        recommended: false,
        includes_hd_switch: false,
        files: BIKINI_ARMOR_FILES,
    },
    HdPackDef {
        id: "nude-skins",
        name: "Nude skins (18+)",
        version: "v1.2.7",
        size_label: "1 file · 47.9 MB",
        description: "4x nude skins for Night Elf, Human, Troll, and High Elf women.",
        recommended: false,
        includes_hd_switch: false,
        files: NUDE_SKINS_FILES,
    },
];

#[derive(Debug, Default, Clone)]
pub struct HdDiskState {
    active_lower: HashSet<String>,
    parked_lower: HashSet<String>,
}

impl HdDiskState {
    pub fn scan(client_dir: &Path) -> Self {
        let mut state = Self::default();
        let data_dir = resolve_path_ci(client_dir, &["Data"]);
        let Ok(entries) = std::fs::read_dir(data_dir) else {
            return state;
        };
        for entry in entries.flatten() {
            if !entry.path().is_file() {
                continue;
            }
            let lower = entry.file_name().to_string_lossy().to_ascii_lowercase();
            if let Some(base) = lower.strip_suffix(".disabled") {
                state.parked_lower.insert(base.to_string());
            } else {
                state.active_lower.insert(lower);
            }
        }
        state
    }

    pub fn is_file_active(&self, install_as: &str) -> bool {
        self.active_lower.contains(&install_as.to_ascii_lowercase())
    }

    pub fn is_file_parked(&self, install_as: &str) -> bool {
        self.parked_lower.contains(&install_as.to_ascii_lowercase())
    }

    pub fn is_file_on_disk(&self, install_as: &str) -> bool {
        self.is_file_active(install_as) || self.is_file_parked(install_as)
    }

    pub fn is_pack_installed(&self, pack: &HdPackDef) -> bool {
        if pack.id == "ultra-hd" {
            return self.is_file_active("patch-U.mpq") && self.is_file_active("Patch-V.mpq");
        }
        pack.files.iter().all(|f| self.is_file_active(f.install_as))
    }

    pub fn is_pack_on_disk(&self, pack: &HdPackDef) -> bool {
        if pack.id == "ultra-hd" {
            return self.is_file_on_disk("patch-U.mpq") || self.is_file_on_disk("Patch-V.mpq");
        }
        pack.files
            .iter()
            .any(|f| self.is_file_on_disk(f.install_as))
    }
}

pub fn is_file_active(client_dir: &Path, install_as: &str) -> bool {
    resolve_path_ci(client_dir, &["Data", install_as]).is_file()
}

pub fn is_file_parked(client_dir: &Path, install_as: &str) -> bool {
    let disabled = format!("{install_as}.disabled");
    resolve_path_ci(client_dir, &["Data", &disabled]).is_file()
}

pub fn is_file_on_disk(client_dir: &Path, install_as: &str) -> bool {
    is_file_active(client_dir, install_as) || is_file_parked(client_dir, install_as)
}

fn file_sha256(path: &Path) -> Result<String> {
    use std::io::Read;
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}

struct FileSyncCtx<'a> {
    client_dir: &'a Path,
    data_dir: &'a Path,
    client: &'a reqwest::Client,
    cancel: &'a AtomicBool,
    cache: &'a HdManifestCache,
}

fn resolve_file_source<'a>(
    cache: &'a HdManifestCache,
    file_def: &'a HdPackFile,
) -> (&'a str, &'a str) {
    let asset_key = if file_def.install_as == "patch-T.mpq" && file_def.label.contains("Ultra") {
        "patch-T-ultra.mpq"
    } else {
        file_def.install_as
    };
    if let Some(entry) = cache.files.get(asset_key) {
        (entry.url.as_str(), entry.sha256.as_str())
    } else {
        (file_def.url, file_def.sha256)
    }
}

async fn ensure_single_file<F>(
    ctx: &FileSyncCtx<'_>,
    file_def: &HdPackFile,
    on_file_progress: F,
) -> Result<()>
where
    F: Fn(f32) + Send + Sync,
{
    let FileSyncCtx {
        client_dir,
        data_dir,
        client,
        cancel,
        cache,
    } = *ctx;
    let (file_url, expected_sha256) = resolve_file_source(cache, file_def);
    if cancel.load(Ordering::Relaxed) {
        bail!("HD pack install cancelled");
    }
    let dest = data_dir.join(file_def.install_as);
    let disabled_name = format!("{}.disabled", file_def.install_as);
    let parked = resolve_path_ci(client_dir, &["Data", &disabled_name]);
    let existing = resolve_path_ci(client_dir, &["Data", file_def.install_as]);

    // Unpark `.mpq.disabled` immediately if it exists and active doesn't
    if parked.is_file() && !existing.is_file() {
        tokio::fs::rename(&parked, &dest).await?;
    }

    let current = resolve_path_ci(client_dir, &["Data", file_def.install_as]);
    if current.is_file() {
        let check_path = current.clone();
        let expected = expected_sha256.to_string();
        let hash_ok = tokio::task::spawn_blocking(move || file_sha256(&check_path))
            .await?
            .is_ok_and(|h| h.eq_ignore_ascii_case(&expected));
        if hash_ok {
            on_file_progress(1.0);
            return Ok(());
        }
    }

    let tmp = PathBuf::from(format!("{}.part", dest.display()));
    let existing_part = tokio::fs::metadata(&tmp)
        .await
        .ok()
        .filter(|m| m.is_file() && m.len() > 0)
        .map(|m| m.len())
        .unwrap_or(0);

    let mut req = client.get(file_url);
    if existing_part > 0 {
        req = req.header(reqwest::header::RANGE, format!("bytes={existing_part}-"));
    }
    let resp = req
        .send()
        .await
        .with_context(|| format!("Failed downloading {}", file_def.install_as))?
        .error_for_status()
        .with_context(|| format!("HTTP error downloading {}", file_def.install_as))?;

    let resuming = existing_part > 0 && resp.status() == reqwest::StatusCode::PARTIAL_CONTENT;
    let total_bytes = resp
        .content_length()
        .map(|len| if resuming { existing_part + len } else { len })
        .unwrap_or(0);
    let mut downloaded = if resuming { existing_part } else { 0 };

    let raw_file = if resuming {
        tokio::fs::OpenOptions::new()
            .append(true)
            .open(&tmp)
            .await?
    } else {
        tokio::fs::File::create(&tmp).await?
    };
    let mut out = tokio::io::BufWriter::with_capacity(256 * 1024, raw_file);
    let mut inline_hasher = (!resuming).then(Sha256::new);

    let mut stream = resp.bytes_stream();
    let mut last_tick = Instant::now();
    while let Some(chunk) = stream.next().await {
        if cancel.load(Ordering::Relaxed) {
            drop(out);
            bail!("HD pack install cancelled");
        }
        let bytes = chunk?;
        if let Some(ref mut hasher) = inline_hasher {
            hasher.update(&bytes);
        }
        out.write_all(&bytes).await?;
        downloaded += bytes.len() as u64;

        if last_tick.elapsed() >= Duration::from_millis(150) {
            last_tick = Instant::now();
            let file_frac = if total_bytes > 0 {
                (downloaded as f32 / total_bytes as f32).clamp(0.0, 1.0)
            } else {
                0.0
            };
            on_file_progress(file_frac);
        }
    }
    out.flush().await?;
    drop(out);

    let actual_hash = if let Some(hasher) = inline_hasher {
        hex::encode(hasher.finalize())
    } else {
        let verify_tmp = tmp.clone();
        tokio::task::spawn_blocking(move || file_sha256(&verify_tmp)).await??
    };
    if !actual_hash.eq_ignore_ascii_case(expected_sha256) {
        let _ = tokio::fs::remove_file(&tmp).await;
        bail!(
            "SHA-256 mismatch for {} (expected {}, got {actual_hash})",
            file_def.install_as,
            expected_sha256
        );
    }

    if current.is_file() && current != dest {
        let _ = tokio::fs::remove_file(&current).await;
    }
    tokio::fs::rename(&tmp, &dest).await?;
    on_file_progress(1.0);
    Ok(())
}

const MAX_CONCURRENT_HD_DOWNLOADS: usize = 3;
const PATCH_T_STANDARD_BACKUP: &str = "patch-T.mpq.standard";
const PATCH_T_ULTRA_BACKUP: &str = "patch-T.mpq.ultra";

fn is_ultra_active(client_dir: &Path) -> bool {
    is_file_active(client_dir, "patch-U.mpq") || is_file_active(client_dir, "Patch-V.mpq")
}

async fn prepare_patch_t_for_pack(
    client_dir: &Path,
    data_dir: &Path,
    pack_id: &str,
    cache: &HdManifestCache,
) -> Result<()> {
    if pack_id == "ultra-hd" {
        let active_t = resolve_path_ci(client_dir, &["Data", "patch-T.mpq"]);
        let (_, ultra_sha) = resolve_file_source(cache, &ULTRA_HD_FILES[0]);
        if active_t.is_file() {
            let check_path = active_t.clone();
            let expected = ultra_sha.to_string();
            let is_already_ultra = tokio::task::spawn_blocking(move || file_sha256(&check_path))
                .await?
                .is_ok_and(|h| h.eq_ignore_ascii_case(&expected));
            if !is_already_ultra {
                let backup = data_dir.join(PATCH_T_STANDARD_BACKUP);
                let _ = tokio::fs::rename(&active_t, &backup).await;
            }
        }
        let parked_ultra = resolve_path_ci(client_dir, &["Data", PATCH_T_ULTRA_BACKUP]);
        let current_t = resolve_path_ci(client_dir, &["Data", "patch-T.mpq"]);
        if parked_ultra.is_file() && !current_t.is_file() {
            let _ = tokio::fs::rename(&parked_ultra, data_dir.join("patch-T.mpq")).await;
        }
    } else if pack_id == "octowow-hd-core" && !is_ultra_active(client_dir) {
        let parked_std = resolve_path_ci(client_dir, &["Data", PATCH_T_STANDARD_BACKUP]);
        let current_t = resolve_path_ci(client_dir, &["Data", "patch-T.mpq"]);
        if parked_std.is_file() && !current_t.is_file() {
            let _ = tokio::fs::rename(&parked_std, data_dir.join("patch-T.mpq")).await;
        }
    }
    Ok(())
}

async fn ensure_vanilla_helpers_enabled(client_dir: &Path) -> Result<()> {
    let dll = resolve_path_ci(client_dir, &["VanillaHelpers.dll"]);
    if dll.is_file() {
        crate::core::mods::set_dll_enabled(client_dir, "VanillaHelpers.dll", true)?;
        return Ok(());
    }
    if let Some(def) = crate::core::mods::BUILTIN_MODS
        .iter()
        .find(|m| m.id == "vanillaHelpers")
    {
        crate::core::mods::install_mod(client_dir, def).await?;
    }
    Ok(())
}

pub async fn install_pack<F>(
    client_dir: &Path,
    pack: &HdPackDef,
    cancel: Arc<AtomicBool>,
    on_progress: F,
) -> Result<()>
where
    F: FnMut(HdPackProgress) + Send,
{
    let data_dir = resolve_path_ci(client_dir, &["Data"]);
    tokio::fs::create_dir_all(&data_dir).await?;

    let client = reqwest::Client::builder()
        .user_agent("octo-rs/0.1")
        .build()?;
    let cache = load_hd_cache_file();
    prepare_patch_t_for_pack(client_dir, &data_dir, pack.id, &cache).await?;

    let files_to_sync: Vec<HdPackFile> = pack
        .files
        .iter()
        .copied()
        .filter(|f| {
            !(pack.id == "octowow-hd-core"
                && f.install_as.eq_ignore_ascii_case("patch-T.mpq")
                && is_ultra_active(client_dir))
        })
        .collect();
    let total_files = files_to_sync.len();

    let ctx = FileSyncCtx {
        client_dir,
        data_dir: &data_dir,
        client: &client,
        cancel: &cancel,
        cache: &cache,
    };

    let progress_state = std::sync::Mutex::new((vec![0.0_f32; total_files], on_progress));
    let mut stream = futures::stream::iter(files_to_sync.into_iter().enumerate())
        .map(|(idx, file_def)| {
            let ctx = &ctx;
            let progress_state = &progress_state;
            let pack_name = pack.name;
            async move {
                ensure_single_file(ctx, &file_def, |file_frac| {
                    if let Ok(mut guard) = progress_state.lock() {
                        guard.0[idx] = file_frac;
                        let sum: f32 = guard.0.iter().sum();
                        let done = guard.0.iter().filter(|&&f| f >= 1.0).count();
                        let overall = sum / total_files.max(1) as f32;
                        (guard.1)(HdPackProgress {
                            pack_name: pack_name.to_string(),
                            file_name: file_def.install_as.to_string(),
                            file_idx: done.min(total_files),
                            file_total: total_files,
                            fraction: overall.clamp(0.0, 1.0),
                        });
                    }
                })
                .await
            }
        })
        .buffer_unordered(MAX_CONCURRENT_HD_DOWNLOADS);

    while let Some(res) = stream.next().await {
        res?;
    }

    if pack.includes_hd_switch {
        let zip_url = if cache.switch_zip_url.is_empty() {
            HD_SWITCH_ZIP_URL
        } else {
            cache.switch_zip_url.as_str()
        };
        install_hd_switch(client_dir, &client, zip_url).await?;
    }

    if pack.includes_hd_switch || pack.id == "ultra-hd" {
        ensure_vanilla_helpers_enabled(client_dir).await?;
    }

    Ok(())
}

pub async fn enable_single_file<F>(
    client_dir: &Path,
    file_def: &HdPackFile,
    cancel: Arc<AtomicBool>,
    on_progress: F,
) -> Result<()>
where
    F: FnMut(HdPackProgress) + Send,
{
    let data_dir = resolve_path_ci(client_dir, &["Data"]);
    tokio::fs::create_dir_all(&data_dir).await?;
    let client = reqwest::Client::builder()
        .user_agent("octo-rs/0.1")
        .build()?;
    let cache = load_hd_cache_file();
    let ctx = FileSyncCtx {
        client_dir,
        data_dir: &data_dir,
        client: &client,
        cancel: &cancel,
        cache: &cache,
    };
    let cb = std::sync::Mutex::new(on_progress);
    ensure_single_file(&ctx, file_def, |frac| {
        if let Ok(mut guard) = cb.lock() {
            guard(HdPackProgress {
                pack_name: file_def.label.to_string(),
                file_name: file_def.install_as.to_string(),
                file_idx: usize::from(frac >= 1.0),
                file_total: 1,
                fraction: frac,
            });
        }
    })
    .await
}

pub fn disable_single_file(client_dir: &Path, install_as: &str) -> Result<()> {
    let active = resolve_path_ci(client_dir, &["Data", install_as]);
    if active.is_file() {
        let disabled_name = format!("{install_as}.disabled");
        let data_dir = active.parent().unwrap_or(client_dir);
        std::fs::rename(&active, data_dir.join(disabled_name))?;
    }
    Ok(())
}

pub fn delete_single_file(client_dir: &Path, install_as: &str) -> Result<()> {
    let active = resolve_path_ci(client_dir, &["Data", install_as]);
    if active.is_file() {
        std::fs::remove_file(&active)?;
    }
    let disabled_name = format!("{install_as}.disabled");
    let parked = resolve_path_ci(client_dir, &["Data", &disabled_name]);
    if parked.is_file() {
        std::fs::remove_file(&parked)?;
    }
    Ok(())
}

async fn install_hd_switch(
    client_dir: &Path,
    client: &reqwest::Client,
    zip_url: &str,
) -> Result<()> {
    let bytes = client
        .get(zip_url)
        .send()
        .await
        .context("Failed downloading OctoWoW-HD-Switch")?
        .error_for_status()
        .context("HTTP error downloading OctoWoW-HD-Switch")?
        .bytes()
        .await?;

    let client_dir_owned = client_dir.to_path_buf();
    tokio::task::spawn_blocking(move || -> Result<()> {
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(&bytes))
            .context("Failed to open OctoWoW-HD-Switch zip")?;
        let addon_dir = crate::core::addons::addons_dir(&client_dir_owned).join("HDSwitch");
        std::fs::create_dir_all(&addon_dir)?;

        for i in 0..archive.len() {
            let mut entry = archive.by_index(i)?;
            if entry.is_dir() {
                continue;
            }
            let name = entry.name().replace('\\', "/");
            if let Some((_, rel_addon)) = name.split_once("/Interface/AddOns/HDSwitch/")
                && !rel_addon.is_empty()
                && !rel_addon.contains("..")
            {
                let out_path = addon_dir.join(rel_addon);
                if let Some(parent) = out_path.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                let mut out = std::fs::File::create(&out_path)?;
                std::io::copy(&mut entry, &mut out)?;
            } else if name.ends_with("/mods/HDToggle.dll") {
                let mut out = std::fs::File::create(client_dir_owned.join("HDToggle.dll"))?;
                std::io::copy(&mut entry, &mut out)?;
            }
        }
        crate::core::mods::set_dll_enabled(&client_dir_owned, "HDToggle.dll", true)?;
        Ok(())
    })
    .await??;

    Ok(())
}

pub fn disable_pack(client_dir: &Path, pack: &HdPackDef) -> Result<()> {
    if pack.id == "ultra-hd" {
        disable_single_file(client_dir, "patch-U.mpq")?;
        disable_single_file(client_dir, "Patch-V.mpq")?;
        let active_t = resolve_path_ci(client_dir, &["Data", "patch-T.mpq"]);
        let data_dir = resolve_path_ci(client_dir, &["Data"]);
        if active_t.is_file() {
            std::fs::rename(&active_t, data_dir.join(PATCH_T_ULTRA_BACKUP))?;
        }
        let parked_std = resolve_path_ci(client_dir, &["Data", PATCH_T_STANDARD_BACKUP]);
        if parked_std.is_file() {
            std::fs::rename(&parked_std, data_dir.join("patch-T.mpq"))?;
        }
        return Ok(());
    }
    let ultra_on = is_ultra_active(client_dir);
    for file_def in pack.files {
        if pack.id == "octowow-hd-core"
            && ultra_on
            && file_def.install_as.eq_ignore_ascii_case("patch-T.mpq")
        {
            continue;
        }
        disable_single_file(client_dir, file_def.install_as)?;
    }
    if pack.includes_hd_switch {
        let _ = crate::core::mods::set_dll_enabled(client_dir, "HDToggle.dll", false);
    }
    Ok(())
}

pub fn delete_pack(client_dir: &Path, pack: &HdPackDef) -> Result<()> {
    if pack.id == "ultra-hd" {
        delete_single_file(client_dir, "patch-U.mpq")?;
        delete_single_file(client_dir, "Patch-V.mpq")?;
        let parked_ultra = resolve_path_ci(client_dir, &["Data", PATCH_T_ULTRA_BACKUP]);
        if parked_ultra.is_file() {
            std::fs::remove_file(&parked_ultra)?;
        }
        let active_t = resolve_path_ci(client_dir, &["Data", "patch-T.mpq"]);
        let parked_std = resolve_path_ci(client_dir, &["Data", PATCH_T_STANDARD_BACKUP]);
        let data_dir = resolve_path_ci(client_dir, &["Data"]);
        if parked_std.is_file() {
            if active_t.is_file() {
                std::fs::remove_file(&active_t)?;
            }
            std::fs::rename(&parked_std, data_dir.join("patch-T.mpq"))?;
        } else if active_t.is_file() {
            let cache = load_hd_cache_file();
            let (_, ultra_sha) = resolve_file_source(&cache, &ULTRA_HD_FILES[0]);
            if file_sha256(&active_t).is_ok_and(|h| h.eq_ignore_ascii_case(ultra_sha)) {
                std::fs::remove_file(&active_t)?;
            }
        }
        return Ok(());
    }
    let ultra_on = is_ultra_active(client_dir);
    for file_def in pack.files {
        if pack.id == "octowow-hd-core"
            && ultra_on
            && file_def.install_as.eq_ignore_ascii_case("patch-T.mpq")
        {
            let parked_std = resolve_path_ci(client_dir, &["Data", PATCH_T_STANDARD_BACKUP]);
            if parked_std.is_file() {
                std::fs::remove_file(&parked_std)?;
            }
            continue;
        }
        delete_single_file(client_dir, file_def.install_as)?;
    }
    if pack.includes_hd_switch {
        let _ = crate::core::mods::set_dll_enabled(client_dir, "HDToggle.dll", false);
        let dll = resolve_path_ci(client_dir, &["HDToggle.dll"]);
        if dll.is_file() {
            std::fs::remove_file(&dll)?;
        }
        crate::core::addons::remove_addon(client_dir, "HDSwitch")?;
    }
    Ok(())
}
