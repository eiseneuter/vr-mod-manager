//! Detects UEVR profiles that exist in %APPDATA%\UnrealVRMod (created by injecting outside the manager)
//! but have no source entry (zip) in the VR Mods folder yet, and backs them up on request.

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

#[derive(Deserialize, Clone, Debug)]
pub struct KnownProfile {
    pub name: String,
    pub active_profile_path: Option<String>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct NewRoamingProfile {
    /// Folder name inside %APPDATA%\UnrealVRMod (also the name of the zip that is created)
    pub roaming_name: String,
    pub roaming_path: String,
    /// Proposed folder name below 1_UEVR\Profiles
    pub suggested_name: String,
    /// suggested_name comes from an installed game (matched by exe name)
    pub matched_game: bool,
    pub modified_timestamp: u64,
}

#[derive(Deserialize, Clone, Debug)]
pub struct ImportItem {
    pub roaming_name: String,
    pub target_name: String,
}

fn is_non_profile_name(name: &str) -> bool {
    name.starts_with('_')
        || name.starts_with('.')
        || matches!(
            name,
            "ExportedConfigs" | "dwm" | "TabTip" | "EADesktop" | "Ferdium" | "WidgetBoard" | "logs"
        )
}

fn is_profile_dir(p: &Path) -> bool {
    p.join("config.txt").exists() || p.join("scripts").exists() || p.join("plugins").exists()
}

fn norm_variants(roaming_name: &str) -> Vec<String> {
    let clean = crate::mods::clean_game_name_from_zip(roaming_name);
    vec![
        crate::mods::normalize_name(&clean),
        crate::mods::normalize_name(roaming_name),
    ]
}

fn path_key(p: &str) -> String {
    p.to_lowercase().replace('/', "\\").trim_end_matches('\\').to_string()
}

fn folder_mtime(folder: &Path) -> u64 {
    walkdir::WalkDir::new(folder)
        .max_depth(3)
        .into_iter()
        .flatten()
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| e.metadata().ok()?.modified().ok())
        .filter_map(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .max()
        .unwrap_or(0)
}

// ---------- exe name -> installed game name (for readable folder names) ----------

static EXE_INDEX: Mutex<Option<(std::time::Instant, HashMap<String, String>)>> = Mutex::new(None);
const EXE_INDEX_TTL: std::time::Duration = std::time::Duration::from_secs(600);

fn build_exe_index() -> HashMap<String, String> {
    let mut games = crate::steam::scan_installed_steam_games();
    games.extend(crate::epic::scan_epic_library());
    games.extend(crate::standalone::scan_standalone_games());
    games.retain(|g| !g.full_path.is_empty() && Path::new(&g.full_path).exists());

    let mut index: HashMap<String, String> = HashMap::new();
    for g in &games {
        let walker = walkdir::WalkDir::new(&g.full_path)
            .max_depth(4)
            .into_iter()
            .filter_entry(|e| {
                if e.depth() == 0 || !e.file_type().is_dir() {
                    return true;
                }
                let d = e.file_name().to_string_lossy().to_lowercase();
                !(d.starts_with('.')
                    || matches!(
                        d.as_str(),
                        "content" | "engine" | "paks" | "data" | "movies" | "saved" | "streamingassets"
                            | "localization" | "redist" | "_commonredist" | "thirdparty" | "dotnet"
                    )
                    || d.ends_with("_data"))
            });
        for e in walker.flatten() {
            if !e.file_type().is_file() {
                continue;
            }
            let name = e.file_name().to_string_lossy().to_lowercase();
            let Some(stem) = name.strip_suffix(".exe") else { continue };
            if crate::exe_kind::is_tool_by_name(&name) || stem.contains("launcher") {
                continue;
            }
            index.entry(stem.to_string()).or_insert_with(|| g.name.clone());
        }
    }
    index
}

fn lookup_game_name(roaming_name: &str, index: &HashMap<String, String>) -> Option<String> {
    let low = roaming_name.to_lowercase();
    let stripped = low
        .trim_end_matches(".exe")
        .trim_end_matches("-win64-shipping")
        .trim_end_matches("_win64_shipping")
        .trim_end_matches("-wingdk-shipping")
        .trim_end_matches("-shipping")
        .to_string();
    index
        .get(&low)
        .or_else(|| index.get(&stripped))
        .or_else(|| index.get(&format!("{}-win64-shipping", stripped)))
        .cloned()
}

pub fn sanitize_folder_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' | '\0' => ' ',
            _ => c,
        })
        .collect();
    cleaned.split_whitespace().collect::<Vec<_>>().join(" ").trim_matches('.').to_string()
}

pub fn find_new_profiles(
    vr_mods_root: &Path,
    known: &[KnownProfile],
    ignored_lower: &HashSet<String>,
) -> Vec<NewRoamingProfile> {
    let roaming = crate::uevr::get_roaming_uevr_dir();
    let Ok(entries) = fs::read_dir(&roaming) else { return Vec::new() };

    // What counts as "already known" (incl. entries the user has hidden: they are still entries)
    let known_paths: HashSet<String> = known
        .iter()
        .filter_map(|k| k.active_profile_path.as_deref())
        .map(path_key)
        .collect();
    let mut known_norms: HashSet<String> =
        known.iter().map(|k| crate::mods::normalize_name(&k.name)).collect();
    // Hidden flags survive even if the source folder was removed later -> still respect them
    for (id, meta) in crate::metadata::load_user_metadata(vr_mods_root) {
        if meta.hidden {
            if let Some(norm) = id.strip_prefix("uevr_") {
                known_norms.insert(norm.to_string());
            }
        }
    }

    let mut found: Vec<NewRoamingProfile> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if is_non_profile_name(&name) || !is_profile_dir(&path) {
            continue;
        }
        if ignored_lower.contains(&name.to_lowercase()) {
            continue;
        }
        if known_paths.contains(&path_key(&path.to_string_lossy())) {
            continue;
        }
        if norm_variants(&name).iter().any(|n| !n.is_empty() && known_norms.contains(n)) {
            continue;
        }
        found.push(NewRoamingProfile {
            suggested_name: sanitize_folder_name(&crate::mods::clean_game_name_from_zip(&name)),
            matched_game: false,
            modified_timestamp: folder_mtime(&path),
            roaming_path: path.to_string_lossy().to_string(),
            roaming_name: name,
        });
    }

    if !found.is_empty() {
        // Readable names from installed games (cached for 10 minutes)
        let mut guard = EXE_INDEX.lock().unwrap_or_else(|p| p.into_inner());
        let rebuild = guard.as_ref().map(|(t, _)| t.elapsed() > EXE_INDEX_TTL).unwrap_or(true);
        if rebuild {
            *guard = Some((std::time::Instant::now(), build_exe_index()));
        }
        if let Some((_, idx)) = guard.as_ref() {
            for p in found.iter_mut() {
                if let Some(game) = lookup_game_name(&p.roaming_name, idx) {
                    let s = sanitize_folder_name(&game);
                    if !s.is_empty() {
                        p.suggested_name = s;
                        p.matched_game = true;
                    }
                }
            }
        }
    }

    found.sort_by(|a, b| b.modified_timestamp.cmp(&a.modified_timestamp));
    found
}

fn profiles_target_dir(vr_mods_root: &Path) -> PathBuf {
    let p = vr_mods_root.join(r"1_UEVR\Profiles");
    if p.exists() {
        p
    } else if vr_mods_root.join("UEVR Profiles").exists() {
        vr_mods_root.join("UEVR Profiles")
    } else {
        p
    }
}

/// Backs the selected Roaming profiles up as "<Profiles>\<target_name>\<roaming_name>.zip".
/// The zip name equals the Roaming folder name so install/launch map the entry back to that folder.
pub fn import_profiles(vr_mods_root: &Path, items: &[ImportItem]) -> Result<String, String> {
    let roaming = crate::uevr::get_roaming_uevr_dir();
    let base = profiles_target_dir(vr_mods_root);
    fs::create_dir_all(&base).map_err(|e| tr!("Zielordner konnte nicht erstellt werden: {}", "Could not create the target folder: {}", e))?;

    let mut done = 0usize;
    let mut errors: Vec<String> = Vec::new();
    for it in items {
        if it.roaming_name.contains(['/', '\\']) || it.roaming_name.contains("..") || it.roaming_name.trim().is_empty() {
            errors.push(tr!("{}: ungültiger Ordnername", "{}: invalid folder name", it.roaming_name));
            continue;
        }
        let src = roaming.join(&it.roaming_name);
        if !src.is_dir() || !is_profile_dir(&src) {
            errors.push(tr!("{}: Roaming-Profil nicht gefunden", "{}: Roaming profile not found", it.roaming_name));
            continue;
        }
        let mut target_name = sanitize_folder_name(&it.target_name);
        if target_name.is_empty() {
            target_name = sanitize_folder_name(&crate::mods::clean_game_name_from_zip(&it.roaming_name));
        }
        if target_name.is_empty() || target_name.starts_with('_') {
            errors.push(tr!("{}: ungültiger Zielname", "{}: invalid target name", it.roaming_name));
            continue;
        }

        let mut dir = base.join(&target_name);
        let zip_name = format!("{}.zip", it.roaming_name);
        // A different profile already lives in that folder -> keep both apart
        if dir.exists() {
            let same_profile = dir.join(&zip_name).exists();
            let has_other_zip = fs::read_dir(&dir)
                .map(|rd| rd.flatten().any(|e| e.file_name().to_string_lossy().to_lowercase().ends_with(".zip")))
                .unwrap_or(false);
            if !same_profile && has_other_zip {
                dir = base.join(format!("{} ({})", target_name, it.roaming_name));
            }
        }
        if let Err(e) = fs::create_dir_all(&dir) {
            errors.push(format!("{}: {}", it.roaming_name, e));
            continue;
        }
        let zip_path = dir.join(&zip_name);
        if zip_path.exists() {
            let _ = fs::remove_file(&zip_path);
        }
        match crate::installer::create_zip_archive(&src, &zip_path) {
            Ok(()) if zip_path.exists() => {
                done += 1;
                // Without a stored record the UI shows "UEVR defaults" (Motion + 6DOF) for the new entry.
                // Store an explicit, untagged record instead. Existing records (notes, favorites ...) stay untouched.
                let dir_name = dir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                let id = format!("uevr_{}", crate::mods::normalize_name(&dir_name));
                if !crate::metadata::load_user_metadata(vr_mods_root).contains_key(&id) {
                    let _ = crate::metadata::save_user_metadata(
                        vr_mods_root,
                        id,
                        crate::models::GameUserMetadata::default(),
                    );
                }
            }
            Ok(()) => errors.push(tr!("{}: ZIP wurde nicht erstellt", "{}: ZIP was not created", it.roaming_name)),
            Err(e) => errors.push(format!("{}: {}", it.roaming_name, e)),
        }
    }

    crate::cache::invalidate_cache(vr_mods_root);
    if done == 0 && !errors.is_empty() {
        return Err(errors.join("\n"));
    }
    let mut msg = tr!("{} UEVR-Profil(e) im Mod-Ordner gesichert.", "Backed up {} UEVR profile(s) to the mod folder.", done);
    if !errors.is_empty() {
        msg.push_str(&tr!("\nNicht gesichert: {}", "\nNot backed up: {}", errors.join("; ")));
    }
    Ok(msg)
}

/// Moves the selected Roaming profile folders to "<VR Mods>\Trash\06_Deleted_UEVR_Profiles" (recoverable),
/// the same place the manager's "Profil löschen" uses.
pub fn delete_profiles(vr_mods_root: &Path, names: &[String]) -> Result<String, String> {
    let roaming = crate::uevr::get_roaming_uevr_dir();
    let trash = vr_mods_root.join(r"Trash\06_Deleted_UEVR_Profiles");
    fs::create_dir_all(&trash).map_err(|e| tr!("Trash-Ordner konnte nicht erstellt werden: {}", "Could not create the Trash folder: {}", e))?;
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    let mut done = 0usize;
    let mut errors: Vec<String> = Vec::new();
    for n in names {
        if n.trim().is_empty() || n.contains(['/', '\\']) || n.contains("..") || is_non_profile_name(n) {
            errors.push(tr!("{}: ungültiger Ordnername", "{}: invalid folder name", n));
            continue;
        }
        let src = roaming.join(n);
        if !src.is_dir() || !is_profile_dir(&src) {
            errors.push(tr!("{}: Roaming-Profil nicht gefunden", "{}: Roaming profile not found", n));
            continue;
        }
        let dest = trash.join(format!("{}_Roaming_{}", n, ts));
        match crate::installer::move_path_to_trash(&src, &dest) {
            Ok(()) if !src.exists() => done += 1,
            Ok(()) => errors.push(tr!("{}: Ordner konnte nicht entfernt werden", "{}: could not remove the folder", n)),
            Err(e) => errors.push(format!("{}: {}", n, e)),
        }
    }

    crate::cache::invalidate_cache(vr_mods_root);
    if done == 0 && !errors.is_empty() {
        return Err(errors.join("\n"));
    }
    let mut msg = tr!("{} Profil-Ordner aus AppData nach Trash\\06_Deleted_UEVR_Profiles verschoben.", "Moved {} profile folder(s) from AppData to Trash\\06_Deleted_UEVR_Profiles.", done);
    if !errors.is_empty() {
        msg.push_str(&tr!("\nNicht gelöscht: {}", "\nNot deleted: {}", errors.join("; ")));
    }
    Ok(msg)
}

/// Existing entries of "<root>\1_UEVR\Profiles" (so onboarding into an existing mod folder doesn't duplicate them).
pub fn known_from_profiles_dir(vr_mods_root: &Path) -> Vec<KnownProfile> {
    let dir = profiles_target_dir(vr_mods_root);
    let Ok(entries) = fs::read_dir(&dir) else { return Vec::new() };
    entries
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            let active = crate::uevr::find_roaming_profile_dir(&name, &e.path())
                .map(|p| p.to_string_lossy().to_string());
            KnownProfile { name, active_profile_path: active }
        })
        .collect()
}

/// Names of all profile folders currently in the Roaming UEVR folder.
pub fn list_roaming_profile_names() -> Vec<String> {
    let roaming = crate::uevr::get_roaming_uevr_dir();
    let Ok(entries) = fs::read_dir(&roaming) else { return Vec::new() };
    entries
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| !is_non_profile_name(n) && is_profile_dir(&roaming.join(n)))
        .collect()
}

/// Onboarding option "back up": every Roaming profile without an entry gets one (zip + untagged record).
pub fn backup_all_new_profiles(vr_mods_root: &Path) -> Result<String, String> {
    let known = known_from_profiles_dir(vr_mods_root);
    let list = find_new_profiles(vr_mods_root, &known, &HashSet::new());
    if list.is_empty() {
        return Ok(tr!("Keine neuen UEVR-Profile zum Sichern gefunden.", "No new UEVR profiles to back up found."));
    }
    let items: Vec<ImportItem> = list
        .into_iter()
        .map(|p| ImportItem { roaming_name: p.roaming_name, target_name: p.suggested_name })
        .collect();
    import_profiles(vr_mods_root, &items)
}
