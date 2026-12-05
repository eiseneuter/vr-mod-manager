use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use serde::Deserialize;
use crate::models::SteamGame;

#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase")]
struct EpicManifest {
    display_name: Option<String>,
    install_location: Option<String>,
    app_name: Option<String>,
}

pub fn scan_installed_epic_games() -> Vec<SteamGame> {
    let mut games = Vec::new();
    let manifests_dir = PathBuf::from(r"C:\ProgramData\Epic\EpicGamesLauncher\Data\Manifests");
    if !manifests_dir.exists() {
        return games;
    }

    if let Ok(entries) = fs::read_dir(&manifests_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("item") {
                if let Ok(content) = fs::read_to_string(&path) {
                    if let Ok(manifest) = serde_json::from_str::<EpicManifest>(&content) {
                        if let (Some(name), Some(loc), Some(app_id)) = (
                            manifest.display_name,
                            manifest.install_location,
                            manifest.app_name,
                        ) {
                            let loc_path = PathBuf::from(&loc);
                            if loc_path.exists() {
                                let dir_name = loc_path
                                    .file_name()
                                    .unwrap_or_default()
                                    .to_string_lossy()
                                    .to_string();
                                games.push(SteamGame {
                                    app_id,
                                    name,
                                    install_dir: dir_name,
                                    full_path: loc,
                                    last_played: 0,
                                });
                            }
                        }
                    }
                }
            }
        }
    }

    games
}

fn find_subsequence(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|window| window == needle)
}

fn extract_app_id_from_window(window: &[u8]) -> Option<String> {
    let pattern = b"appId\"";
    if let Some(pos) = find_subsequence(window, pattern) {
        let mut start = pos + pattern.len();
        while start < window.len() && !window[start].is_ascii_alphanumeric() {
            start += 1;
        }
        let mut end = start;
        while end < window.len() && window[end].is_ascii_alphanumeric() {
            end += 1;
        }
        if end - start >= 15 && end - start <= 45 {
            if let Ok(s) = std::str::from_utf8(&window[start..end]) {
                return Some(s.to_string());
            }
        }
    }
    None
}

fn extract_namespace_from_window(window: &[u8]) -> Option<String> {
    let pattern = b"namespace\"";
    if let Some(pos) = find_subsequence(window, pattern) {
        let mut start = pos + pattern.len();
        while start < window.len() && !window[start].is_ascii_alphanumeric() {
            start += 1;
        }
        let mut end = start;
        while end < window.len() && window[end].is_ascii_alphanumeric() {
            end += 1;
        }
        if end - start >= 15 && end - start <= 45 {
            if let Ok(s) = std::str::from_utf8(&window[start..end]) {
                return Some(s.to_string());
            }
        }
    }
    None
}

fn collect_files_recursive(dir: &std::path::Path, out: &mut Vec<PathBuf>) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                collect_files_recursive(&p, out);
            } else {
                out.push(p);
            }
        }
    }
}

/// Scans both installed Epic games and owned games cached in Epic Games Launcher IndexedDB (LevelDB & Blob)
pub fn scan_epic_library() -> Vec<SteamGame> {
    let mut games = scan_installed_epic_games();
    let mut known_names: HashSet<String> = games.iter().map(|g| g.name.to_lowercase()).collect();
    let mut known_ids: HashSet<String> = games.iter().map(|g| g.app_id.to_lowercase()).collect();

    let local_app_data = match std::env::var("LOCALAPPDATA") {
        Ok(v) => PathBuf::from(v),
        Err(_) => return games,
    };

    let epic_saved = local_app_data.join("EpicGamesLauncher").join("Saved");
    if !epic_saved.exists() {
        return games;
    }

    let mut db_dirs = Vec::new();
    if let Ok(entries) = fs::read_dir(&epic_saved) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with("webcache") {
                let idb = entry.path().join("IndexedDB");
                let db_path = idb.join("https_launcher.store.epicgames.com_0.indexeddb.leveldb");
                if db_path.exists() {
                    db_dirs.push(db_path);
                }
                let blob_path = idb.join("https_launcher.store.epicgames.com_0.indexeddb.blob");
                if blob_path.exists() {
                    db_dirs.push(blob_path);
                }
            }
        }
    }

    let mut files_to_scan = Vec::new();
    for db_dir in db_dirs {
        collect_files_recursive(&db_dir, &mut files_to_scan);
    }

    let title_pattern = b"title\"";
    let titlec_pattern = b"titlec";
    let folder_pattern = b"FolderName\"";
    let value_pattern = b"value\"";
    let sandbox_pattern = b"sandboxName\"";

    for p in files_to_scan {
        if let Ok(buf) = fs::read(&p) {
            // 1. Scan UTF-8 title"
            let mut idx = 0;
            while let Some(pos) = find_subsequence(&buf[idx..], title_pattern) {
                let absolute_pos = idx + pos;
                let len_pos = absolute_pos + title_pattern.len();
                if len_pos < buf.len() {
                    let len = buf[len_pos] as usize;
                    if (2..=80).contains(&len) && len_pos + 1 + len <= buf.len() {
                        let title_bytes = &buf[len_pos + 1..len_pos + 1 + len];
                        if let Ok(title_str) = std::str::from_utf8(title_bytes) {
                            let clean_title = title_str.trim();
                            if clean_title.len() >= 2
                                && !clean_title.starts_with("http")
                                && !clean_title.contains('{')
                                && !clean_title.contains('}')
                                && clean_title.chars().all(|c| {
                                    c.is_alphanumeric()
                                        || c.is_whitespace()
                                        || "-:–—'!.™®()?,&".contains(c)
                                })
                            {
                                let title_lower = clean_title.to_lowercase();
                                if !known_names.contains(&title_lower) {
                                    // Search window for appId
                                    let win_start = absolute_pos.saturating_sub(500);
                                    let win_end = (absolute_pos + 800).min(buf.len());
                                    let window = &buf[win_start..win_end];

                                    let mut app_id = extract_app_id_from_window(window);
                                    if app_id.is_none() {
                                        app_id = extract_namespace_from_window(window);
                                    }

                                    let final_id = app_id.unwrap_or_else(|| clean_title.to_string());
                                    let id_lower = final_id.to_lowercase();

                                    if !known_ids.contains(&id_lower) {
                                        known_names.insert(title_lower);
                                        known_ids.insert(id_lower);
                                        games.push(SteamGame {
                                            app_id: final_id,
                                            name: clean_title.to_string(),
                                            install_dir: clean_title.to_string(),
                                            full_path: String::new(),
                                            last_played: 0,
                                        });
                                    }
                                }
                            }
                        }
                    }
                }
                idx = absolute_pos + title_pattern.len();
            }

            // 2. Scan UTF-16-LE titlec (V8 serialized Unicode strings, e.g. Return to Moria)
            let mut c_idx = 0;
            while let Some(pos) = find_subsequence(&buf[c_idx..], titlec_pattern) {
                let abs_pos = c_idx + pos;
                let start = abs_pos + titlec_pattern.len() + 1;
                let mut end = start;
                while end + 1 < buf.len() && buf[end + 1] == 0 && (32..=126).contains(&buf[end]) {
                    end += 2;
                }
                if end - start >= 6 {
                    let u16_chars: Vec<u16> = buf[start..end]
                        .chunks_exact(2)
                        .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
                        .collect();
                    if let Ok(s) = String::from_utf16(&u16_chars) {
                        let clean = s.trim();
                        if clean.len() >= 2 && !clean.starts_with("http") {
                            let title_lower = clean.to_lowercase();
                            if !known_names.contains(&title_lower) {
                                known_names.insert(title_lower);
                                games.push(SteamGame {
                                    app_id: clean.to_string(),
                                    name: clean.to_string(),
                                    install_dir: clean.to_string(),
                                    full_path: String::new(),
                                    last_played: 0,
                                });
                            }
                        }
                    }
                }
                c_idx = abs_pos + titlec_pattern.len();
            }

            // 3. Scan FolderName" (maps directly to catalog folders like ReturnToMoria)
            let mut f_idx = 0;
            while let Some(pos) = find_subsequence(&buf[f_idx..], folder_pattern) {
                let abs_pos = f_idx + pos;
                let window_len = (buf.len() - abs_pos).min(70);
                let search_window = &buf[abs_pos..abs_pos + window_len];
                if let Some(v_pos) = find_subsequence(search_window, value_pattern) {
                    let mut start = abs_pos + v_pos + value_pattern.len();
                    while start < buf.len() && (buf[start] <= 32 || buf[start] == b'"' || buf[start] == b'\\') {
                        start += 1;
                    }
                    let mut end = start;
                    while end < buf.len() && (buf[end].is_ascii_alphanumeric() || buf[end] == b' ' || buf[end] == b'_') {
                        end += 1;
                    }
                    if end - start >= 3 && end - start <= 50 {
                        if let Ok(s) = std::str::from_utf8(&buf[start..end]) {
                            let clean = s.trim();
                            if !clean.is_empty() && !clean.starts_with("http") {
                                let lower = clean.to_lowercase();
                                if !known_names.contains(&lower) {
                                    known_names.insert(lower);
                                    games.push(SteamGame {
                                        app_id: clean.to_string(),
                                        name: clean.to_string(),
                                        install_dir: clean.to_string(),
                                        full_path: String::new(),
                                        last_played: 0,
                                    });
                                }
                            }
                        }
                    }
                }
                f_idx = abs_pos + folder_pattern.len();
            }

            // 4. Scan sandboxName" (Epic IndexedDB Blobs)
            let mut s_idx = 0;
            while let Some(pos) = find_subsequence(&buf[s_idx..], sandbox_pattern) {
                let abs_pos = s_idx + pos;
                let len_pos = abs_pos + sandbox_pattern.len();
                if len_pos < buf.len() {
                    let len = buf[len_pos] as usize;
                    if (2..=80).contains(&len) && len_pos + 1 + len <= buf.len() {
                        let bytes = &buf[len_pos + 1..len_pos + 1 + len];
                        if let Ok(name_str) = std::str::from_utf8(bytes) {
                            let clean = name_str.trim();
                            if clean.len() >= 2
                                && !clean.starts_with("http")
                                && !clean.contains('{')
                                && !clean.contains('}')
                            {
                                let lower = clean.to_lowercase();
                                if !known_names.contains(&lower) {
                                    known_names.insert(lower);
                                    games.push(SteamGame {
                                        app_id: clean.to_string(),
                                        name: clean.to_string(),
                                        install_dir: clean.to_string(),
                                        full_path: String::new(),
                                        last_played: 0,
                                    });
                                }
                            }
                        }
                    }
                }
                s_idx = abs_pos + sandbox_pattern.len();
            }
        }
    }

    games
}
