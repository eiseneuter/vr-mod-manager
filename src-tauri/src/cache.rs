use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{OnceLock, RwLock};
use std::time::SystemTime;
use serde::{Deserialize, Serialize};
use crate::DashboardData;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct SystemFingerprint {
    pub metadata_mtime: u64,
    pub standalone_mtime: u64,
    pub standalone_count: usize,
    pub uevr_profiles_mtime: u64,
    pub uevr_profiles_count: usize,
    pub steam_vdf_mtime: u64,
    pub epic_manifests_mtime: u64,
    pub epic_manifests_count: usize,
    pub epic_leveldb_mtime: u64,
    pub uevr_roaming_mtime: u64,
    /// Bumped whenever the scan output format/logic changes -> old disk caches are rebuilt once
    #[serde(default)]
    pub cache_version: u32,
}

pub const CACHE_VERSION: u32 = 4;

#[derive(Serialize, Deserialize, Clone, Debug)]
struct DiskCache {
    fingerprint: SystemFingerprint,
    data: DashboardData,
}

static MEMORY_CACHE: OnceLock<RwLock<Option<(SystemFingerprint, DashboardData)>>> = OnceLock::new();

fn get_mem_cache() -> &'static RwLock<Option<(SystemFingerprint, DashboardData)>> {
    MEMORY_CACHE.get_or_init(|| RwLock::new(None))
}

fn get_dir_mtime_and_count(dir: &Path) -> (u64, usize) {
    let mut max_mtime = 0u64;
    let mut count = 0usize;

    if let Ok(meta) = fs::metadata(dir) {
        if let Ok(m) = meta.modified() {
            max_mtime = m.duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default().as_secs();
        }
    }

    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            count += 1;
            if let Ok(meta) = entry.metadata() {
                if let Ok(m) = meta.modified() {
                    let s = m.duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default().as_secs();
                    if s > max_mtime {
                        max_mtime = s;
                    }
                }
            }
        }
    }

    (max_mtime, count)
}

fn get_file_mtime(file: &Path) -> u64 {
    fs::metadata(file)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|m| m.duration_since(SystemTime::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn compute_fingerprint(vr_mods_root: &Path) -> SystemFingerprint {
    let metadata_file = vr_mods_root.join("vr_user_metadata.json");
    let metadata_mtime = get_file_mtime(&metadata_file);

    let (root_mtime, root_count) = get_dir_mtime_and_count(vr_mods_root);

    let standalone_dir = vr_mods_root.join(r"2_Game_Mods\Standalone Games");
    let (standalone_mtime, standalone_count) = if standalone_dir.exists() {
        get_dir_mtime_and_count(&standalone_dir)
    } else {
        (root_mtime, root_count)
    };

    let uevr_dir = vr_mods_root.join(r"1_UEVR\Profiles");
    let (uevr_profiles_mtime, uevr_profiles_count) = if uevr_dir.exists() {
        get_dir_mtime_and_count(&uevr_dir)
    } else {
        let alt = vr_mods_root.join("UEVR Profiles");
        if alt.exists() {
            get_dir_mtime_and_count(&alt)
        } else {
            (0, 0)
        }
    };

    let steam_vdf = PathBuf::from(r"C:\Program Files (x86)\Steam\steamapps\libraryfolders.vdf");
    let steam_vdf_mtime = get_file_mtime(&steam_vdf);

    let epic_dir = PathBuf::from(r"C:\ProgramData\Epic\EpicGamesLauncher\Data\Manifests");
    let (epic_manifests_mtime, epic_manifests_count) = get_dir_mtime_and_count(&epic_dir);

    let mut epic_leveldb_mtime = 0u64;
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let leveldb_dir = PathBuf::from(local)
            .join(r"EpicGamesLauncher\Saved\webcache_4430\IndexedDB\https_launcher.store.epicgames.com_0.indexeddb.leveldb");
        if leveldb_dir.exists() {
            let (m, _) = get_dir_mtime_and_count(&leveldb_dir);
            epic_leveldb_mtime = m;
        }
    }

    let uevr_roaming = crate::uevr::get_roaming_uevr_dir();
    let (uevr_roaming_mtime, _) = get_dir_mtime_and_count(&uevr_roaming);

    SystemFingerprint {
        cache_version: CACHE_VERSION,
        metadata_mtime,
        standalone_mtime,
        standalone_count,
        uevr_profiles_mtime,
        uevr_profiles_count,
        steam_vdf_mtime,
        epic_manifests_mtime,
        epic_manifests_count,
        epic_leveldb_mtime,
        uevr_roaming_mtime,
    }
}

pub fn get_cached_data(vr_mods_root: &Path, current_fp: &SystemFingerprint) -> Option<DashboardData> {
    // 1. Check in-memory cache first (sub-millisecond)
    {
        if let Ok(guard) = get_mem_cache().read() {
            if let Some((ref fp, ref data)) = *guard {
                if fp == current_fp {
                    return Some(data.clone());
                }
            }
        }
    }

    // 2. Check disk cache
    let cache_file = vr_mods_root.join(".manager_cache.json");
    if cache_file.exists() {
        if let Ok(content) = fs::read_to_string(&cache_file) {
            if let Ok(disk_cache) = serde_json::from_str::<DiskCache>(&content) {
                if &disk_cache.fingerprint == current_fp {
                    // Populate memory cache
                    if let Ok(mut guard) = get_mem_cache().write() {
                        *guard = Some((disk_cache.fingerprint, disk_cache.data.clone()));
                    }
                    return Some(disk_cache.data);
                }
            }
        }
    }

    None
}

pub fn save_cached_data(vr_mods_root: &Path, fp: &SystemFingerprint, data: &DashboardData) {
    // Update memory cache
    if let Ok(mut guard) = get_mem_cache().write() {
        *guard = Some((fp.clone(), data.clone()));
    }

    // Update disk cache
    let cache_file = vr_mods_root.join(".manager_cache.json");
    let disk_cache = DiskCache {
        fingerprint: fp.clone(),
        data: data.clone(),
    };
    if let Ok(json) = serde_json::to_string(&disk_cache) {
        let _ = fs::write(&cache_file, json);
    }
}

pub fn invalidate_cache(vr_mods_root: &Path) {
    if let Ok(mut guard) = get_mem_cache().write() {
        *guard = None;
    }
    let cache_file = vr_mods_root.join(".manager_cache.json");
    if cache_file.exists() {
        let _ = fs::remove_file(&cache_file);
    }
}

pub fn remove_game_from_cache(vr_mods_root: &Path, game_name: &str, category: &str) {
    let current_data = {
        let guard = get_mem_cache().read().ok();
        guard.as_ref().and_then(|g| g.as_ref().map(|(_, data)| data.clone()))
    }.or_else(|| {
        let cache_file = vr_mods_root.join(".manager_cache.json");
        if cache_file.exists() {
            fs::read_to_string(&cache_file).ok()
                .and_then(|c| serde_json::from_str::<DiskCache>(&c).ok())
                .map(|dc| dc.data)
        } else {
            None
        }
    });

    if let Some(mut data) = current_data {
        let norm_target = crate::mods::normalize_name(game_name);
        data.games.retain(|g| {
            let norm_g = crate::mods::normalize_name(&g.name);
            !((norm_g == norm_target || g.name.eq_ignore_ascii_case(game_name)) && g.category == category)
        });
        let new_fp = compute_fingerprint(vr_mods_root);
        save_cached_data(vr_mods_root, &new_fp, &data);
    }
}

pub fn update_cache_after_delete(
    vr_mods_root: &Path,
    game_name: &str,
    category: &str,
    deleted_source_files: &[String],
    appdata_deleted: bool,
) {
    let current_data = {
        let guard = get_mem_cache().read().ok();
        guard.as_ref().and_then(|g| g.as_ref().map(|(_, data)| data.clone()))
    }.or_else(|| {
        let cache_file = vr_mods_root.join(".manager_cache.json");
        if cache_file.exists() {
            fs::read_to_string(&cache_file).ok()
                .and_then(|c| serde_json::from_str::<DiskCache>(&c).ok())
                .map(|dc| dc.data)
        } else {
            None
        }
    });

    if let Some(mut data) = current_data {
        let norm_target = crate::mods::normalize_name(game_name);
        let mut remove_game = false;

        for game in &mut data.games {
            let norm_g = crate::mods::normalize_name(&game.name);
            if (norm_g == norm_target || game.name.eq_ignore_ascii_case(game_name)) && g_category_matches(&game.category, category) {
                let remaining_mods: Vec<String> = game
                    .mod_files
                    .iter()
                    .filter(|f| {
                        !deleted_source_files.iter().any(|d| {
                            d.eq_ignore_ascii_case(f)
                                || Path::new(d).file_name() == Path::new(f).file_name()
                        })
                    })
                    .cloned()
                    .collect();

                if remaining_mods.is_empty() {
                    remove_game = true;
                } else {
                    game.mod_files = remaining_mods;
                    if appdata_deleted {
                        game.is_mod_installed = false;
                        game.active_profile_path = None;
                    }
                }
                break;
            }
        }

        if remove_game {
            data.games.retain(|g| {
                let norm_g = crate::mods::normalize_name(&g.name);
                !((norm_g == norm_target || g.name.eq_ignore_ascii_case(game_name)) && g_category_matches(&g.category, category))
            });
        }

        let new_fp = compute_fingerprint(vr_mods_root);
        save_cached_data(vr_mods_root, &new_fp, &data);
    }
}

fn g_category_matches(c1: &str, c2: &str) -> bool {
    c1.eq_ignore_ascii_case(c2)
}
