use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use regex::Regex;
use crate::models::SteamGame;

#[derive(Default, Debug, Clone)]
pub struct SteamUserData {
    pub owned_app_ids: HashSet<String>,
    pub launch_options: HashMap<String, String>,
}

pub fn find_steam_libraries() -> Vec<PathBuf> {
    let mut libraries = Vec::new();
    let default_path = PathBuf::from(r"C:\Program Files (x86)\Steam");
    
    let vdf_path = default_path.join(r"steamapps\libraryfolders.vdf");
    if vdf_path.exists() {
        if let Ok(content) = fs::read_to_string(&vdf_path) {
            let re_path = Regex::new(r#""path"\s+"([^"]+)""#).unwrap();
            for cap in re_path.captures_iter(&content) {
                let raw_path = &cap[1];
                let clean_path = raw_path.replace(r"\\", r"\");
                let pb = PathBuf::from(clean_path);
                if pb.exists() && !libraries.contains(&pb) {
                    libraries.push(pb);
                }
            }
        }
    }

    if libraries.is_empty() && default_path.exists() {
        libraries.push(default_path);
    }

    libraries
}

pub fn scan_installed_steam_games() -> Vec<SteamGame> {
    let mut games = Vec::new();
    let libraries = find_steam_libraries();
    let re_appid = Regex::new(r#""appid"\s+"(\d+)""#).unwrap();
    let re_name = Regex::new(r#""name"\s+"([^"]+)""#).unwrap();
    let re_dir = Regex::new(r#""installdir"\s+"([^"]+)""#).unwrap();
    let re_last_played = Regex::new(r#""LastPlayed"\s+"(\d+)""#).unwrap();

    for lib in libraries {
        let steamapps = lib.join("steamapps");
        if !steamapps.exists() {
            continue;
        }

        if let Ok(entries) = fs::read_dir(&steamapps) {
            for entry in entries.flatten() {
                let file_name = entry.file_name().to_string_lossy().to_string();
                if file_name.starts_with("appmanifest_") && file_name.ends_with(".acf") {
                    if let Ok(content) = fs::read_to_string(entry.path()) {
                        let app_id = re_appid.captures(&content).map(|c| c[1].to_string()).unwrap_or_default();
                        let name = re_name.captures(&content).map(|c| c[1].to_string()).unwrap_or_default();
                        let install_dir = re_dir.captures(&content).map(|c| c[1].to_string()).unwrap_or_default();
                        let last_played: u64 = re_last_played.captures(&content).and_then(|c| c[1].parse().ok()).unwrap_or(0);

                        if !app_id.is_empty() && !name.is_empty() && !install_dir.is_empty() {
                            let full_path = steamapps.join("common").join(&install_dir);
                            games.push(SteamGame {
                                app_id,
                                name,
                                install_dir,
                                full_path: full_path.to_string_lossy().to_string(),
                                last_played,
                            });
                        }
                    }
                }
            }
        }
    }

    games
}

pub fn scan_steam_user_data() -> SteamUserData {
    let mut data = SteamUserData::default();
    let steam_path = PathBuf::from(r"C:\Program Files (x86)\Steam");

    // 1. Scan libraryfolders.vdf for all library app IDs across all libraries
    let libraries = find_steam_libraries();
    let re_vdf_app = Regex::new(r#""(\d{3,8})"\s+"\d+""#).unwrap();
    for lib in &libraries {
        let vdf_path = lib.join(r"steamapps\libraryfolders.vdf");
        if vdf_path.exists() {
            if let Ok(content) = fs::read_to_string(&vdf_path) {
                for cap in re_vdf_app.captures_iter(&content) {
                    data.owned_app_ids.insert(cap[1].to_string());
                }
            }
        }
        // Also add any appmanifest appids
        let steamapps = lib.join("steamapps");
        if let Ok(entries) = fs::read_dir(&steamapps) {
            for entry in entries.flatten() {
                let fname = entry.file_name().to_string_lossy().to_string();
                if fname.starts_with("appmanifest_") && fname.ends_with(".acf") {
                    let aid = fname.trim_start_matches("appmanifest_").trim_end_matches(".acf");
                    if aid.chars().all(|c| c.is_ascii_digit()) && !aid.is_empty() {
                        data.owned_app_ids.insert(aid.to_string());
                    }
                }
            }
        }
    }

    // 2. Scan userdata
    let userdata_path = steam_path.join("userdata");
    if userdata_path.exists() {
        if let Ok(users) = fs::read_dir(&userdata_path) {
            for user in users.flatten() {
                if !user.path().is_dir() {
                    continue;
                }

                // 2a. Scan librarycache JSON files (Steam client downloads one JSON file per owned library game!)
                let libcache_path = user.path().join(r"config\librarycache");
                if libcache_path.exists() {
                    if let Ok(entries) = fs::read_dir(&libcache_path) {
                        for entry in entries.flatten() {
                            let fname = entry.file_name().to_string_lossy().to_string();
                            if fname.ends_with(".json") {
                                let aid = fname.trim_end_matches(".json");
                                if aid.chars().all(|c| c.is_ascii_digit()) && !aid.is_empty() {
                                    data.owned_app_ids.insert(aid.to_string());
                                }
                            }
                        }
                    }
                }

                // 2b. Scan subfolders named with numbers (cloud app ids with actual remote data)
                if let Ok(apps) = fs::read_dir(user.path()) {
                    for app in apps.flatten() {
                        let name = app.file_name().to_string_lossy().to_string();
                        if name.chars().all(|c| c.is_ascii_digit()) && name.len() >= 3 {
                            let remote = app.path().join("remote");
                            if remote.exists() && fs::read_dir(&remote).map(|mut d| d.next().is_some()).unwrap_or(false) {
                                data.owned_app_ids.insert(name);
                            }
                        }
                    }
                }

                // 2c. Scan localconfig.vdf
                let localconfig_path = user.path().join(r"config\localconfig.vdf");
                if localconfig_path.exists() {
                    if let Ok(content) = fs::read_to_string(&localconfig_path) {
                        // Extract all app tickets
                        if let Some(ticket_start) = content.find("\"apptickets\"") {
                            let slice = &content[ticket_start..];
                            let ticket_end = slice.find('}').unwrap_or(slice.len());
                            let re_ticket = Regex::new(r#""(\d{3,8})"\s*""#).unwrap();
                            for cap in re_ticket.captures_iter(&slice[..ticket_end]) {
                                data.owned_app_ids.insert(cap[1].to_string());
                            }
                        }

                        // Parse apps and launch options
                        let re_app = Regex::new(r#"^\s*"(\d+)"\s*$"#).unwrap();
                        let re_opts = Regex::new(r#""LaunchOptions"\s*"([^"]*)""#).unwrap();

                        let mut in_apps = false;
                        let mut depth = 0;
                        let mut cur_app: Option<String> = None;

                        for line in content.lines() {
                            let trimmed = line.trim();
                            if trimmed == "\"apps\"" {
                                in_apps = true;
                                depth = 0;
                                continue;
                            }
                            if in_apps {
                                if trimmed.contains('{') {
                                    depth += 1;
                                }
                                if trimmed.contains('}') {
                                    depth -= 1;
                                    if depth <= 0 {
                                        in_apps = false;
                                        cur_app = None;
                                        continue;
                                    }
                                }

                                if depth == 1 {
                                    if let Some(cap) = re_app.captures(trimmed) {
                                        let aid = cap[1].to_string();
                                        data.owned_app_ids.insert(aid.clone());
                                        cur_app = Some(aid);
                                    }
                                } else if depth >= 2 {
                                    if let Some(ref app_id) = cur_app {
                                        if let Some(cap) = re_opts.captures(trimmed) {
                                            let opts = cap[1].trim().to_string();
                                            if !opts.is_empty() {
                                                data.launch_options.insert(app_id.clone(), opts);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    data
}
