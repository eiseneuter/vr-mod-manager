use std::collections::HashSet;
use std::path::{Path, PathBuf};
use winreg::enums::*;
use winreg::RegKey;
use crate::models::SteamGame;

pub fn scan_standalone_games() -> Vec<SteamGame> {
    let mut games = Vec::new();
    let mut seen_paths = HashSet::new();

    let hives = [
        (HKEY_LOCAL_MACHINE, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall"),
        (HKEY_LOCAL_MACHINE, r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall"),
        (HKEY_CURRENT_USER, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall"),
    ];

    for (hive, subkey_path) in hives {
        let root = RegKey::predef(hive);
        if let Ok(key) = root.open_subkey(subkey_path) {
            for subkey_name in key.enum_keys().flatten() {
                if let Ok(sub) = key.open_subkey(&subkey_name) {
                    let display_name: String = match sub.get_value("DisplayName") {
                        Ok(val) => val,
                        Err(_) => continue,
                    };

                    let mut install_loc: String = sub.get_value("InstallLocation").unwrap_or_default();
                    if install_loc.is_empty() {
                        if let Ok(icon) = sub.get_value::<String, _>("DisplayIcon") {
                            let icon_path = Path::new(&icon);
                            if icon_path.exists() {
                                if icon_path.is_file() {
                                    if let Some(parent) = icon_path.parent() {
                                        install_loc = parent.to_string_lossy().to_string();
                                    }
                                } else if icon_path.is_dir() {
                                    install_loc = icon.clone();
                                }
                            }
                        }
                    }

                    if !install_loc.is_empty() {
                        let path = PathBuf::from(&install_loc);
                        if path.exists() {
                            let norm_p = path.to_string_lossy().to_lowercase();
                            if !seen_paths.contains(&norm_p) {
                                seen_paths.insert(norm_p);
                                let dir_name = path
                                    .file_name()
                                    .map(|s| s.to_string_lossy().to_string())
                                    .unwrap_or_default();
                                games.push(SteamGame {
                                    app_id: subkey_name,
                                    name: display_name,
                                    install_dir: dir_name,
                                    full_path: install_loc,
                                    last_played: 0,
                                });
                            }
                        }
                    }
                }
            }
        }
    }

    // Common standalone games folders
    let standalone_dirs = [
        r"E:\_Cracked Games",
        r"E:\Games",
        r"D:\Games",
        r"C:\Games",
    ];
    for base in standalone_dirs {
        let base_path = Path::new(base);
        if base_path.exists() {
            if let Ok(entries) = std::fs::read_dir(base_path) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.is_dir() {
                        let norm_p = p.to_string_lossy().to_lowercase();
                        if !seen_paths.contains(&norm_p) {
                            seen_paths.insert(norm_p);
                            let folder_name = p
                                .file_name()
                                .map(|s| s.to_string_lossy().to_string())
                                .unwrap_or_default();
                            games.push(SteamGame {
                                app_id: String::new(),
                                name: folder_name.clone(),
                                install_dir: folder_name,
                                full_path: p.to_string_lossy().to_string(),
                                last_played: 0,
                            });
                        }
                    }
                }
            }
        }
    }

    games
}
