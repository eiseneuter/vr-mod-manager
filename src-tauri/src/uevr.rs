use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn get_roaming_uevr_dir() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        PathBuf::from(appdata).join("UnrealVRMod")
    } else {
        PathBuf::from(r"C:\Users\eisen\AppData\Roaming\UnrealVRMod")
    }
}

pub fn find_roaming_profile_dir(game_name: &str, folder_path: &Path) -> Option<PathBuf> {
    let roaming = get_roaming_uevr_dir();
    if !roaming.exists() {
        return None;
    }

    let trimmed = game_name.trim();
    if trimmed.is_empty() {
        return None;
    }
    let norm_game = crate::mods::normalize_name(trimmed);
    if norm_game.is_empty() {
        return None;
    }

    let folder_name = folder_path.file_name().unwrap_or_default().to_string_lossy();
    let norm_folder = crate::mods::normalize_name(&folder_name);
    let is_dedicated_folder = !norm_folder.is_empty() && (norm_folder == norm_game || norm_folder.contains(&norm_game));

    // 1. Check zip files in folder_path that match this specific game
    if let Ok(entries) = fs::read_dir(folder_path) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            let lower = name.to_lowercase();
            if lower.ends_with(".zip") {
                let stem = name.trim_end_matches(".zip");
                let orig = if stem.ends_with("_Active_Profile") {
                    stem.replace("_Active_Profile", "")
                } else {
                    stem.to_string()
                };

                let clean_zip = crate::mods::clean_game_name_from_zip(&orig);
                let norm_zip = crate::mods::normalize_name(&clean_zip);

                // Only consider this zip if the folder is dedicated to the game,
                // or if the zip file itself corresponds to this game
                if is_dedicated_folder || norm_zip == norm_game || norm_game.contains(&norm_zip) || norm_zip.contains(&norm_game) {
                    let orig_path = roaming.join(&orig);
                    if orig_path.exists() && orig_path.is_dir() && orig_path != roaming {
                        return Some(orig_path);
                    }
                }
            }
        }
    }

    // 2. Direct match in roaming (e.g. roaming/GameName or roaming/Executable)
    let direct = roaming.join(trimmed);
    if direct.exists() && direct.is_dir() && direct != roaming {
        return Some(direct);
    }

    // 3. Scan roaming folders for clean normalized match
    if let Ok(entries) = fs::read_dir(&roaming) {
        for entry in entries.flatten() {
            if !entry.path().is_dir() {
                continue;
            }
            let dir_name = entry.file_name().to_string_lossy().to_string();
            let clean_dir = crate::mods::clean_game_name_from_zip(&dir_name);
            let norm_dir = crate::mods::normalize_name(&clean_dir);

            if norm_dir == norm_game {
                return Some(entry.path());
            }

            // Also check without Shipping/Win64 suffix
            let without_suffix = dir_name
                .replace("-Win64-Shipping", "")
                .replace("Win64-Shipping", "")
                .replace("-Shipping", "")
                .replace("Shipping", "");
            let norm_without = crate::mods::normalize_name(&without_suffix);
            if norm_without == norm_game {
                return Some(entry.path());
            }
        }
    }

    None
}

pub fn find_target_executable(
    game_name: &str,
    folder_path: &Path,
    matched_game_path: Option<&Path>,
) -> String {
    // 1. First priority: Check matched game path on PC for Unreal Shipping executable
    if let Some(game_path) = matched_game_path {
        if game_path.exists() {
            let win64_dir = game_path.join("Binaries").join("Win64");
            if win64_dir.exists() {
                if let Ok(entries) = fs::read_dir(&win64_dir) {
                    for entry in entries.flatten() {
                        let path = entry.path();
                        if path.extension().map(|e| e == "exe").unwrap_or(false) {
                            let fname = entry.file_name().to_string_lossy().to_string();
                            let f_low = fname.to_lowercase();
                            if !f_low.contains("crash") && !f_low.contains("prereq") {
                                return fname;
                            }
                        }
                    }
                }
            }
            // Check subfolders for Binaries/Win64 or *Shipping*.exe
            for entry in walkdir::WalkDir::new(game_path).max_depth(4).into_iter().flatten() {
                if entry.file_type().is_file() {
                    let path = entry.path();
                    if path.extension().map(|e| e == "exe").unwrap_or(false) {
                        let fname = entry.file_name().to_string_lossy().to_string();
                        let f_low = fname.to_lowercase();
                        if f_low.contains("shipping") && !f_low.contains("crash") {
                            return fname;
                        }
                    }
                }
            }
        }
    }

    let folder_name = folder_path.file_name().unwrap_or_default().to_string_lossy();
    let norm_folder = crate::mods::normalize_name(&folder_name);
    let norm_game = crate::mods::normalize_name(game_name);
    let is_dedicated_folder = !norm_folder.is_empty() && (norm_folder == norm_game || norm_folder.contains(&norm_game));

    // 2. Second priority: Check for *_Active_Profile.zip in folder_path
    if let Ok(entries) = fs::read_dir(folder_path) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.ends_with("_Active_Profile.zip") {
                let stem = name.replace("_Active_Profile.zip", "");
                let clean_zip = crate::mods::clean_game_name_from_zip(&stem);
                let norm_zip = crate::mods::normalize_name(&clean_zip);
                if is_dedicated_folder || norm_zip == norm_game || norm_game.contains(&norm_zip) || norm_zip.contains(&norm_game) {
                    if stem.to_lowercase().ends_with(".exe") {
                        return stem;
                    } else {
                        return format!("{}.exe", stem);
                    }
                }
            }
        }
    }

    // 3. Third priority: Check for any .zip with "shipping" in folder_path
    if let Ok(entries) = fs::read_dir(folder_path) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.ends_with(".zip") && name.to_lowercase().contains("shipping") {
                let stem = name.replace(".zip", "");
                let clean_zip = crate::mods::clean_game_name_from_zip(&stem);
                let norm_zip = crate::mods::normalize_name(&clean_zip);
                if is_dedicated_folder || norm_zip == norm_game || norm_game.contains(&norm_zip) || norm_zip.contains(&norm_game) {
                    if stem.to_lowercase().ends_with(".exe") {
                        return stem;
                    } else {
                        return format!("{}.exe", stem);
                    }
                }
            }
        }
    }

    // 4. Fourth priority: Check if an active roaming profile exists
    if let Some(roaming_dir) = find_roaming_profile_dir(game_name, folder_path) {
        if let Some(name) = roaming_dir.file_name() {
            let n = name.to_string_lossy().to_string();
            if !n.is_empty() {
                if n.to_lowercase().ends_with(".exe") {
                    return n;
                } else {
                    return format!("{}.exe", n);
                }
            }
        }
    }

    // 5. Fifth priority: Check for any other .zip in folder_path
    if let Ok(entries) = fs::read_dir(folder_path) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.ends_with(".zip") && !name.starts_with('_') {
                let mut prefix = name.replace(".zip", "");
                if let Some(idx) = prefix.find(')') {
                    prefix = prefix[idx + 1..].trim().to_string();
                }
                if prefix.to_lowercase().ends_with(".exe") {
                    return prefix;
                } else {
                    return format!("{}.exe", prefix);
                }
            }
        }
    }

    // 6. Fallback: game_name.exe
    if game_name.to_lowercase().ends_with(".exe") {
        game_name.to_string()
    } else {
        format!("{}.exe", game_name)
    }
}

pub fn read_uevr_config(folder_path: &str, game_name: &str) -> Result<String, String> {
    let f_path = Path::new(folder_path);

    // 1. Check Roaming FIRST: This is the active, live configuration UEVR uses at runtime!
    if let Some(roaming_dir) = find_roaming_profile_dir(game_name, f_path) {
        let r_cfg = roaming_dir.join("config.txt");
        if r_cfg.exists() {
            if let Ok(text) = fs::read_to_string(&r_cfg) {
                return Ok(text);
            }
        }
    }

    // 2. Check local folder_path/config.txt (fallback if not yet deployed to Roaming)
    let local_cfg = f_path.join("config.txt");
    if local_cfg.exists() {
        if let Ok(text) = fs::read_to_string(&local_cfg) {
            return Ok(text);
        }
    }

    // 3. Fallback: Check if there is a profile zip in folder_path and stream config.txt to stdout in-memory
    if let Ok(entries) = fs::read_dir(f_path) {
        let norm_game = crate::mods::normalize_name(game_name);
        for entry in entries.flatten() {
            let p = entry.path();
            if p.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase() == "zip" {
                let name = p.file_name().unwrap_or_default().to_string_lossy().to_string();
                let stem = name.trim_end_matches(".zip");
                let clean = crate::mods::clean_game_name_from_zip(stem);
                let norm_zip = crate::mods::normalize_name(&clean);

                let is_dedicated = !folder_path.to_lowercase().contains("uevr profiles");
                if is_dedicated || norm_zip == norm_game || norm_zip.contains(&norm_game) || norm_game.contains(&norm_zip) {
                    let seven_zip = Path::new(r"C:\Program Files\7-Zip\7z.exe");
                    if seven_zip.exists() {
                        let mut cmd = std::process::Command::new(seven_zip);
                        cmd.args(["e", "-so", &p.to_string_lossy(), "config.txt"]);
                        #[cfg(windows)]
                        {
                            use std::os::windows::process::CommandExt;
                            cmd.creation_flags(0x08000000);
                        }
                        if let Ok(output) = cmd.output() {
                            if output.status.success() && !output.stdout.is_empty() {
                                if let Ok(text) = String::from_utf8(output.stdout) {
                                    return Ok(text);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    Err(tr!("Keine config.txt für dieses UEVR-Profil gefunden.", "No config.txt found for this UEVR profile."))
}

pub fn write_uevr_config(folder_path: &str, game_name: &str, config_text: &str) -> Result<(), String> {
    let f_path = Path::new(folder_path);

    // Strictly verify AppData profile exists: backups in folder_path are NEVER modified!
    let Some(roaming_dir) = find_roaming_profile_dir(game_name, f_path) else {
        return Err(tr!("Kein aktives UEVR-Profil in AppData gefunden. Backups im Mod-Ordner können nicht direkt editiert werden.", "No active UEVR profile found in AppData. Backups in the mod folder cannot be edited directly."));
    };

    let r_cfg = roaming_dir.join("config.txt");
    fs::write(&r_cfg, config_text).map_err(|e| tr!("Fehler beim Schreiben der config.txt: {}", "Failed to write config.txt: {}", e))?;

    Ok(())
}

pub fn get_uevr_config_mtime(folder_path: &str, game_name: &str) -> Option<u64> {
    let f_path = Path::new(folder_path);
    if let Some(roaming_dir) = find_roaming_profile_dir(game_name, f_path) {
        let r_cfg = roaming_dir.join("config.txt");
        if r_cfg.exists() {
            if let Ok(meta) = fs::metadata(&r_cfg) {
                if let Ok(mtime) = meta.modified() {
                    if let Ok(duration) = mtime.duration_since(std::time::UNIX_EPOCH) {
                        return Some(duration.as_millis() as u64);
                    }
                }
            }
        }
    }
    let local_cfg = f_path.join("config.txt");
    if local_cfg.exists() {
        if let Ok(meta) = fs::metadata(&local_cfg) {
            if let Ok(mtime) = meta.modified() {
                if let Ok(duration) = mtime.duration_since(std::time::UNIX_EPOCH) {
                    return Some(duration.as_millis() as u64);
                }
            }
        }
    }
    None
}

pub fn delete_uevr_profile_to_trash(vr_mods_root: &Path, folder_path: &str, game_name: &str) -> Result<(), String> {
    let trash_dir = vr_mods_root.join(r"Trash\06_Deleted_UEVR_Profiles");
    if !trash_dir.exists() {
        let _ = fs::create_dir_all(&trash_dir);
    }

    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    let f_path = Path::new(folder_path);
    if f_path.exists() {
        let folder_name = f_path.file_name().unwrap_or_default().to_string_lossy();
        let norm_folder = crate::mods::normalize_name(&folder_name);
        let norm_game = crate::mods::normalize_name(game_name);

        if !norm_folder.is_empty() && (norm_folder == norm_game || norm_folder.contains(&norm_game)) {
            // Dedicated game folder
            let target_name = format!("{}_{}", folder_name, timestamp);
            let target_path = trash_dir.join(&target_name);
            let _ = fs::rename(f_path, &target_path);
        } else {
            // Shared folder: only move the zip belonging to this game!
            if let Ok(entries) = fs::read_dir(f_path) {
                for entry in entries.flatten() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if name.to_lowercase().ends_with(".zip") {
                        let stem = name.trim_end_matches(".zip");
                        let clean = crate::mods::clean_game_name_from_zip(stem);
                        let norm_zip = crate::mods::normalize_name(&clean);
                        if norm_zip == norm_game || norm_game.contains(&norm_zip) || norm_zip.contains(&norm_game) {
                            let target_zip = trash_dir.join(format!("{}_{}.zip", stem, timestamp));
                            let _ = fs::rename(entry.path(), target_zip);
                        }
                    }
                }
            }
        }
    }

    // Also move Roaming folder to Trash if exists
    if let Some(roaming_dir) = find_roaming_profile_dir(game_name, f_path) {
        let roaming_root = get_roaming_uevr_dir();
        if roaming_dir.exists() && roaming_dir != roaming_root {
            let roaming_name = roaming_dir.file_name().unwrap_or_default().to_string_lossy();
            let target_roaming = trash_dir.join(format!("{}_Roaming_{}", roaming_name, timestamp));
            let _ = fs::rename(&roaming_dir, &target_roaming);
        }
    }

    Ok(())
}
