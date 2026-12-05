#[macro_use]
mod i18n;
mod cache;
mod models;
mod steam;
mod epic;
mod standalone;
mod mods;
mod github;
mod uevr;
mod metadata;
mod installer;
mod dialog;
mod uevr_manager;
mod exe_kind;
mod hints;
mod uevr_import;
mod uevr_watch;

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use serde::Serialize;
use sysinfo::System;
use models::{GameUserMetadata, GitHubReleaseInfo, ModGame, SteamGame, UevrStatus};

#[derive(Serialize, serde::Deserialize, Clone, Debug)]
pub struct DashboardData {
    pub games: Vec<ModGame>,
    pub steam_games: Vec<SteamGame>,
    pub uevr_status: UevrStatus,
    pub vr_mods_root: String,
    pub user_metadata: HashMap<String, GameUserMetadata>,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, Default)]
pub struct AppConfig {
    pub custom_vr_mods_root: Option<String>,
    pub custom_uevr_path: Option<String>,
    #[serde(default)]
    pub uevr_run_as_admin: Option<bool>,
    #[serde(default)]
    pub uevr_github_repo: Option<String>,
    #[serde(default)]
    pub uevr_notes: Option<String>,
    /// Roaming profile folders the user chose to ignore (lowercase names)
    #[serde(default)]
    pub uevr_ignored_profiles: Vec<String>,
    /// UI language: "de" or "en"
    #[serde(default)]
    pub language: Option<String>,
}

/// Command without a console window (prevents cmd/powershell windows flashing up).
/// For `cmd /c start ...` the started target still opens its own window as usual.
fn hidden_command<S: AsRef<std::ffi::OsStr>>(program: S) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
    cmd
}

/// Runs blocking work (filesystem scans, process queries, zipping) off the UI thread.
/// Sync Tauri commands run on the main thread and freeze the window while they work.
async fn run_blocking<T: Send + 'static>(
    f: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|e| tr!("Hintergrund-Task fehlgeschlagen: {}", "Background task failed: {}", e))?
}

pub fn get_app_config_path() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        let dir = PathBuf::from(appdata).join("VRModManager");
        let _ = fs::create_dir_all(&dir);
        dir.join("app_config.json")
    } else {
        PathBuf::from("app_config.json")
    }
}

pub fn load_app_config() -> AppConfig {
    let p = get_app_config_path();
    if p.exists() {
        if let Ok(text) = fs::read_to_string(&p) {
            if let Ok(cfg) = serde_json::from_str(&text) {
                return cfg;
            }
        }
    }
    AppConfig::default()
}

pub fn save_app_config(cfg: &AppConfig) -> Result<(), String> {
    let p = get_app_config_path();
    let text = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    fs::write(&p, text).map_err(|e| e.to_string())?;
    Ok(())
}

/// Sandbox mode (env `VRMM_SANDBOX=<folder>`): everything the manager reads/writes about itself lives
/// in that folder – app config, "VR Mods" folder and the UEVR AppData folder. Used to test the onboarding
/// dialog without touching real settings.
pub fn sandbox_dir() -> Option<PathBuf> {
    std::env::var("VRMM_SANDBOX")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
}

/// Must run before any thread is started: points APPDATA (config, UEVR profiles, crash log) into the sandbox.
fn apply_sandbox_env() {
    if let Some(sb) = sandbox_dir() {
        let appdata = sb.join("AppData");
        let _ = fs::create_dir_all(&appdata);
        // SAFETY: called at the very beginning of run(), before the runtime spawns threads.
        unsafe { std::env::set_var("APPDATA", &appdata) };
    }
}

fn get_vr_mods_root() -> PathBuf {
    let cfg = load_app_config();
    if let Some(custom) = cfg.custom_vr_mods_root {
        let p = PathBuf::from(&custom);
        if p.exists() {
            return p;
        }
    }
    if let Some(sb) = sandbox_dir() {
        let root = sb.join("VR Mods");
        let _ = fs::create_dir_all(&root);
        return root;
    }
    let current = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    if current.join(r"2_Game_Mods").exists() || current.join(r"1_UEVR").exists() {
        current
    } else if let Some(parent) = current.parent() {
        if parent.join(r"2_Game_Mods").exists() || parent.join(r"1_UEVR").exists() {
            parent.to_path_buf()
        } else {
            let default_dir = PathBuf::from(r"c:\Users\eisen\Downloads\VR Mods");
            if default_dir.exists() {
                default_dir
            } else {
                current
            }
        }
    } else {
        let default_dir = PathBuf::from(r"c:\Users\eisen\Downloads\VR Mods");
        if default_dir.exists() {
            default_dir
        } else {
            current
        }
    }
}


#[tauri::command]
async fn delete_mod_entry(category: String, folder_path: String, game_name: String) -> Result<String, String> {
    run_blocking(move || {
        let res = installer::delete_mod_entry(&category, &folder_path, &game_name)?;
        cache::remove_game_from_cache(&get_vr_mods_root(), &game_name, &category);
        Ok(res)
    })
    .await
}

#[derive(serde::Deserialize)]
pub struct DeleteMultipleFilesItem {
    pub category: String,
    pub source_folder: String,
    pub selected_source_files: Vec<String>,
    pub appdata_folder: Option<String>,
    pub selected_appdata_files: Vec<String>,
    pub game_name: String,
}

#[tauri::command]
async fn execute_delete_multiple_selected_files(
    items: Vec<DeleteMultipleFilesItem>,
) -> Result<String, String> {
    run_blocking(move || {
        let mut total_deleted_files = 0;
        let mut games_count = 0;
        let vr_mods_root = get_vr_mods_root();

        for item in &items {
            if item.selected_source_files.is_empty() && item.selected_appdata_files.is_empty() {
                continue;
            }
            let res = installer::delete_selected_mod_files(
                &item.category,
                &item.source_folder,
                &item.selected_source_files,
                item.appdata_folder.as_deref(),
                &item.selected_appdata_files,
                &item.game_name,
            );
            if res.is_ok() {
                total_deleted_files += item.selected_source_files.len() + item.selected_appdata_files.len();
                games_count += 1;
                cache::update_cache_after_delete(
                    &vr_mods_root,
                    &item.game_name,
                    &item.category,
                    &item.selected_source_files,
                    item.appdata_folder.is_some() && !item.selected_appdata_files.is_empty(),
                );
            }
        }
        cache::invalidate_cache(&vr_mods_root);
        Ok(tr!(
            "{} Datei(en) in {} Spiel(en) wurden erfolgreich gelöscht.",
            "Deleted {} file(s) in {} game(s).",
            total_deleted_files, games_count
        ))
    })
    .await
}

#[derive(serde::Deserialize)]
struct DeleteTarget {
    category: String,
    folder_path: String,
    game_name: String,
}

#[tauri::command]
async fn delete_multiple_mod_entries(targets: Vec<DeleteTarget>) -> Result<String, String> {
    run_blocking(move || {
        let mut deleted_count = 0;
        for t in &targets {
            if installer::delete_mod_entry(&t.category, &t.folder_path, &t.game_name).is_ok() {
                deleted_count += 1;
            }
        }
        cache::invalidate_cache(&get_vr_mods_root());
        Ok(tr!("{} Mod-Einträge und alle zugehörigen Dateien wurden erfolgreich gelöscht.", "Deleted {} mod entries and all their files.", deleted_count))
    })
    .await
}

#[tauri::command]
async fn get_delete_preview(
    category: String,
    folder_path: String,
    game_name: String,
    mod_files: Option<Vec<String>>,
    guide_files: Option<Vec<String>>,
    active_profile_path: Option<String>,
) -> Result<models::DeletePreview, String> {
    run_blocking(move || {
        installer::get_delete_preview(
            &category,
            &folder_path,
            &game_name,
            mod_files,
            guide_files,
            active_profile_path,
        )
    })
    .await
}

#[tauri::command]
async fn execute_delete_selected_files(
    category: String,
    source_folder: String,
    selected_source_files: Vec<String>,
    appdata_folder: Option<String>,
    selected_appdata_files: Vec<String>,
    game_name: String,
) -> Result<String, String> {
    run_blocking(move || {
        let res = installer::delete_selected_mod_files(
            &category,
            &source_folder,
            &selected_source_files,
            appdata_folder.as_deref(),
            &selected_appdata_files,
            &game_name,
        )?;

        cache::update_cache_after_delete(
            &get_vr_mods_root(),
            &game_name,
            &category,
            &selected_source_files,
            appdata_folder.is_some() && !selected_appdata_files.is_empty(),
        );
        cache::invalidate_cache(&get_vr_mods_root());

        Ok(res)
    })
    .await
}

/// Serializes scans: focus-refresh and manual refresh may now overlap (they run off the UI thread),
/// and both write the cache / metadata files.
static SCAN_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[tauri::command]
async fn scan_all(force_refresh: Option<bool>) -> Result<DashboardData, String> {
    run_blocking(move || scan_all_impl(force_refresh)).await
}

fn scan_all_impl(force_refresh: Option<bool>) -> Result<DashboardData, String> {
    let _guard = SCAN_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let vr_mods_root = get_vr_mods_root();
    let current_fp = cache::compute_fingerprint(&vr_mods_root);

    if force_refresh != Some(true) {
        if let Some(mut cached) = cache::get_cached_data(&vr_mods_root, &current_fp) {
            let mut user_metadata = metadata::load_user_metadata(&vr_mods_root);
            let meta_changed = mods::refresh_live_game_states(&mut cached.games, &vr_mods_root, &mut user_metadata);
            if meta_changed {
                let _ = metadata::save_all_user_metadata(&vr_mods_root, &user_metadata);
            }
            cached.uevr_status = mods::get_uevr_status(&vr_mods_root);
            cached.user_metadata = user_metadata;
            return Ok(cached);
        }
    }

    let mut user_metadata = metadata::load_user_metadata(&vr_mods_root);
    let steam_games = steam::scan_installed_steam_games();
    let epic_games = epic::scan_epic_library();
    let standalone_games = standalone::scan_standalone_games();
    let steam_user_data = steam::scan_steam_user_data();
    let mut games = mods::scan_mod_games(&vr_mods_root, &steam_games, &epic_games, &standalone_games, &steam_user_data, &user_metadata);
    let meta_changed = mods::refresh_live_game_states(&mut games, &vr_mods_root, &mut user_metadata);
    if meta_changed {
        let _ = metadata::save_all_user_metadata(&vr_mods_root, &user_metadata);
    }
    let uevr_status = mods::get_uevr_status(&vr_mods_root);

    let data = DashboardData {
        games,
        steam_games,
        uevr_status,
        vr_mods_root: vr_mods_root.to_string_lossy().to_string(),
        user_metadata,
    };

    cache::save_cached_data(&vr_mods_root, &current_fp, &data);

    Ok(data)
}

#[tauri::command]
async fn open_path(path: String) -> Result<(), String> {
    run_blocking(move || {
        if path.starts_with("http://")
            || path.starts_with("https://")
            || path.starts_with("steam://")
            || path.starts_with("com.epicgames.launcher://")
        {
            Command::new("rundll32")
                .args(["url.dll,FileProtocolHandler", &path])
                .spawn()
                .map_err(|e| tr!("Fehler beim Öffnen des Links: {}", "Failed to open the link: {}", e))?;
            return Ok(());
        }

        let p = Path::new(&path);
        if !p.exists() {
            return Err(tr!("Pfad existiert nicht: {}", "Path does not exist: {}", path));
        }

        // Open file with default application, or folder in File Explorer
        let res = hidden_command("cmd")
            .args(["/c", "start", "", &path])
            .spawn();

        if res.is_err() {
            Command::new("explorer")
                .arg(&path)
                .spawn()
                .map_err(|e| tr!("Fehler beim Öffnen des Pfads: {}", "Failed to open the path: {}", e))?;
        }

        Ok(())
    })
    .await
}

#[tauri::command]
fn launch_steam_game(app_id: String, launch_args: Option<String>) -> Result<(), String> {
    let steam_exe = Path::new(r"C:\Program Files (x86)\Steam\steam.exe");

    if let Some(args) = launch_args.filter(|s| !s.trim().is_empty()) {
        if steam_exe.exists() {
            let mut cmd = Command::new(steam_exe);
            cmd.arg("-applaunch").arg(&app_id);
            for arg in args.split_whitespace() {
                cmd.arg(arg);
            }
            cmd.spawn().map_err(|e| tr!("Fehler beim Spielstart mit Argumenten: {}", "Failed to start the game with arguments: {}", e))?;
            return Ok(());
        }
    }

    let uri = format!("steam://rungameid/{}", app_id);
    Command::new("rundll32")
        .args(["url.dll,FileProtocolHandler", &uri])
        .spawn()
        .map_err(|e| tr!("Fehler beim Spielstart über Steam: {}", "Failed to start the game via Steam: {}", e))?;

    Ok(())
}

#[tauri::command]
fn launch_store_game(store: String, app_id: String, launch_args: Option<String>) -> Result<(), String> {
    if store == "Epic" {
        let uri = format!("com.epicgames.launcher://apps/{}?action=launch&silent=true", app_id);
        Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", &uri])
            .spawn()
            .map_err(|e| tr!("Fehler beim Spielstart über Epic Games: {}", "Failed to start the game via Epic Games: {}", e))?;
        return Ok(());
    }

    // Default to Steam
    launch_steam_game(app_id, launch_args)
}

#[tauri::command]
fn launch_steam_install(app_id: String) -> Result<(), String> {
    let uri = format!("steam://install/{}", app_id);
    Command::new("rundll32")
        .args(["url.dll,FileProtocolHandler", &uri])
        .spawn()
        .map_err(|e| tr!("Fehler beim Aufruf der Steam-Installation: {}", "Failed to open the Steam install: {}", e))?;

    Ok(())
}

#[tauri::command]
fn launch_steam_uninstall(app_id: String) -> Result<(), String> {
    let uri = format!("steam://uninstall/{}", app_id);
    Command::new("rundll32")
        .args(["url.dll,FileProtocolHandler", &uri])
        .spawn()
        .map_err(|e| tr!("Fehler beim Aufruf der Steam-Deinstallation: {}", "Failed to open the Steam uninstall: {}", e))?;

    Ok(())
}

fn is_process_running(proc_name: &str) -> bool {
    let mut sys = System::new();
    sys.refresh_processes_specifics(sysinfo::ProcessesToUpdate::All, true, sysinfo::ProcessRefreshKind::nothing());
    let target = proc_name.to_lowercase();
    let target_exe = format!("{}.exe", target);
    for (_pid, proc) in sys.processes() {
        let name = proc.name().to_string_lossy().to_lowercase();
        if name == target || name == target_exe {
            return true;
        }
    }
    false
}

fn slugify_epic(title: &str) -> String {
    let mut slug = String::new();
    let mut prev_is_dash = false;

    for ch in title.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            prev_is_dash = false;
        } else if ch == '&' {
            if !prev_is_dash && !slug.is_empty() {
                slug.push('-');
            }
            slug.push_str("and");
            prev_is_dash = false;
        } else if ch == '+' {
            if !prev_is_dash && !slug.is_empty() {
                slug.push('-');
            }
            slug.push_str("plus");
            prev_is_dash = false;
        } else if ch == ' ' || ch == '-' || ch == '_' || ch == ':' || ch == '/' || ch == '\\' {
            if !prev_is_dash && !slug.is_empty() {
                slug.push('-');
                prev_is_dash = true;
            }
        }
    }

    while slug.ends_with('-') {
        slug.pop();
    }

    slug
}

#[tauri::command]
async fn open_store_page(store: String, app_id: Option<String>, game_name: String) -> Result<(), String> {
    run_blocking(move || {
        let query = game_name.replace(' ', "+").replace('&', "%26");

        if store == "Epic" {
            let slug = slugify_epic(&game_name);
            let epic_running = is_process_running("epicgameslauncher");

            if epic_running && !slug.is_empty() {
                let uri = format!("com.epicgames.launcher://store/product/{}", slug);
                let res = hidden_command("cmd")
                    .args(["/c", "start", "", &uri])
                    .spawn();
                if res.is_err() {
                    let _ = Command::new("rundll32")
                        .args(["url.dll,FileProtocolHandler", &uri])
                        .spawn();
                }
                return Ok(());
            }

            // Fallback or when Epic client is closed: open product page in browser
            let url = if !slug.is_empty() {
                format!("https://store.epicgames.com/p/{}", slug)
            } else {
                format!("https://store.epicgames.com/de/browse?q={}", query)
            };
            let _ = Command::new("rundll32").args(["url.dll,FileProtocolHandler", &url]).spawn();
            return Ok(());
        }

        // Steam store: only use steam:// protocol if Steam client is actively running!
        // If Steam is closed, do NOT start the client; open the web store page in browser instead.
        let steam_running = is_process_running("steam");

        if steam_running {
            if let Some(ref id) = app_id.filter(|s| !s.trim().is_empty()) {
                let steam_uri = format!("steam://store/{}", id);
                let _ = Command::new("rundll32")
                    .args(["url.dll,FileProtocolHandler", &steam_uri])
                    .spawn();
            } else {
                let steam_search_uri = format!("steam://store/search/?term={}", query);
                let _ = Command::new("rundll32")
                    .args(["url.dll,FileProtocolHandler", &steam_search_uri])
                    .spawn();
            }
        } else {
            // Steam client is closed: open in default browser
            if let Some(ref id) = app_id.filter(|s| !s.trim().is_empty()) {
                let web_url = format!("https://store.steampowered.com/app/{}", id);
                let _ = Command::new("rundll32")
                    .args(["url.dll,FileProtocolHandler", &web_url])
                    .spawn();
            } else {
                let web_url = format!("https://store.steampowered.com/search/?term={}", query);
                let _ = Command::new("rundll32")
                    .args(["url.dll,FileProtocolHandler", &web_url])
                    .spawn();
            }
        }

        Ok(())
    })
    .await
}

#[tauri::command]
async fn launch_vr_launcher(path: String, launch_args: Option<String>) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let raw_p = Path::new(&path);
        if !raw_p.exists() {
            return Err(tr!("Starter-Datei oder Spielordner nicht gefunden: {}", "Launcher file or game folder not found: {}", path));
        }

        let resolved_path: PathBuf = if raw_p.is_dir() {
            find_main_game_executable(raw_p)
                .or_else(|| find_game_executable(raw_p))
                .ok_or_else(|| tr!("Keine ausführbare Spieldatei (.exe) im Ordner gefunden: {}", "No game executable (.exe) found in the folder: {}", path))?
        } else {
            raw_p.to_path_buf()
        };

        let p = resolved_path.as_path();
        let parent = p.parent().unwrap_or(p);
        let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
        let path_str = p.to_string_lossy().to_string();

        if ext == "bat" || ext == "cmd" || ext == "lnk" {
            hidden_command("cmd.exe")
                .args(["/c", "start", "", &path_str])
                .current_dir(parent)
                .spawn()
                .map_err(|e| tr!("Fehler beim Ausführen des Launchers: {}", "Failed to run the launcher: {}", e))?;
        } else if ext == "ps1" {
            Command::new("powershell.exe")
                .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", &path_str])
                .current_dir(parent)
                .spawn()
                .map_err(|e| tr!("Fehler beim Ausführen des PowerShell-Launchers: {}", "Failed to run the PowerShell launcher: {}", e))?;
        } else {
            dialog::spawn_executable_with_uac_fallback(
                p,
                parent,
                launch_args.as_deref(),
                false,
            )?;
        }

        Ok(())
    })
    .await
    .map_err(|e| tr!("Hintergrund-Task fehlgeschlagen: {}", "Background task failed: {}", e))?
}

fn find_main_game_executable(dir: &Path) -> Option<PathBuf> {
    if let Ok(entries) = fs::read_dir(dir) {
        let mut fallback: Option<PathBuf> = None;
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file() {
                let name = p.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
                if name.ends_with(".exe") && !exe_kind::is_non_launcher(&p) {
                    let looks_like_vr_launcher = name.contains("launcher")
                        || name.contains("argent")
                        || name.contains("kharvox")
                        || name.contains("_vr")
                        || name.contains("vr_");
                    if !looks_like_vr_launcher {
                        return Some(p);
                    } else if fallback.is_none() {
                        fallback = Some(p);
                    }
                }
            } else if p.is_dir() {
                let d_name = p.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
                if d_name == "binaries" || d_name == "win64" || d_name.contains("game") {
                    if let Some(sub) = find_main_game_executable(&p) {
                        return Some(sub);
                    }
                }
            }
        }
        return fallback;
    }
    None
}

#[tauri::command]
async fn pick_folder_dialog(
    window: tauri::WebviewWindow,
    title: Option<String>,
    initial_dir: Option<String>,
) -> Result<Option<String>, String> {
    let owner_hwnd = window.hwnd().ok().map(|h| h.0 as isize).unwrap_or(0);
    tauri::async_runtime::spawn_blocking(move || {
        dialog::show_folder_picker(owner_hwnd, title, initial_dir)
    })
    .await
    .map_err(|e| tr!("Fehler beim Öffnen des Ordnerdialogs: {}", "Failed to open the folder dialog: {}", e))?
}

#[tauri::command]
async fn pick_file_dialog(
    window: tauri::WebviewWindow,
    title: Option<String>,
    initial_dir: Option<String>,
    filter_name: Option<String>,
    filter_spec: Option<String>,
) -> Result<Option<String>, String> {
    let owner_hwnd = window.hwnd().ok().map(|h| h.0 as isize).unwrap_or(0);
    let mut filters = Vec::new();
    if let (Some(name), Some(spec)) = (filter_name, filter_spec) {
        if !name.trim().is_empty() && !spec.trim().is_empty() {
            let trimmed_spec = spec.trim().to_string();
            filters.push((name.trim().to_string(), trimmed_spec.clone()));
            if trimmed_spec != "*.*" {
                filters.push((tr!("Alle Dateien (*.*)", "All files (*.*)"), "*.*".to_string()));
            }
        }
    } else {
        filters.push((tr!("Alle Dateien (*.*)", "All files (*.*)"), "*.*".to_string()));
    }
    tauri::async_runtime::spawn_blocking(move || {
        dialog::show_file_picker(owner_hwnd, title, initial_dir, filters)
    })
    .await
    .map_err(|e| tr!("Fehler beim Öffnen des Dateidialogs: {}", "Failed to open the file dialog: {}", e))?
}

fn find_game_executable(dir: &Path) -> Option<PathBuf> {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file() {
                let name = p.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
                if name.ends_with(".exe") && !exe_kind::is_non_launcher(&p) {
                    return Some(p);
                }
            } else if p.is_dir() {
                let d_name = p.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
                if d_name == "binaries" || d_name == "win64" || d_name.contains("game") {
                    if let Some(sub) = find_game_executable(&p) {
                        return Some(sub);
                    }
                }
            }
        }
    }
    None
}

/// Starts the watcher process (this exe with `--uevr-watch`): it waits `delay_secs`, starts the UEVR injector
/// attached to `target_exe` and closes it again when the game has ended. With "Als Admin ausführen" the
/// watcher is started elevated (one UAC prompt, right at launch) so it is allowed to end the elevated injector.
/// Ok(true) = watcher started, Ok(false) = the user declined the UAC prompt.
fn start_uevr_watcher(
    injector_path: &Path,
    target_exe: &str,
    game_dir: Option<&str>,
    delay_secs: u64,
) -> Result<bool, String> {
    let exe = std::env::current_exe().map_err(|e| tr!("Eigener Programmpfad nicht ermittelbar: {}", "Could not determine the program's own path: {}", e))?;
    let dir = exe.parent().unwrap_or(Path::new(".")).to_path_buf();
    let params = uevr_watch::helper_params(injector_path, target_exe, game_dir, delay_secs);

    if uevr_manager::run_as_admin_enabled() {
        dialog::shell_execute_runas(&exe, &dir, Some(params.as_str()), false)
            .map_err(|e| tr!("Fehler beim Start des UEVR-Wächters: {}", "Failed to start the UEVR watcher: {}", e))
    } else {
        let mut cmd = Command::new(&exe);
        cmd.current_dir(&dir);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.raw_arg(&params);
        }
        cmd.spawn()
            .map(|_| true)
            .map_err(|e| tr!("Fehler beim Start des UEVR-Wächters: {}", "Failed to start the UEVR watcher: {}", e))
    }
}

/// Starts the injector elevated. Ok(true) = started, Ok(false) = user declined the UAC prompt
/// (no second attempt!), Err = real failure.
pub(crate) fn spawn_injector_as_admin(injector_path: &Path, attach_target: Option<&str>) -> Result<bool, String> {
    let parent = injector_path.parent().unwrap_or(injector_path);
    #[cfg(target_os = "windows")]
    {
        let args_str = if let Some(target) = attach_target {
            let clean_target = if target.to_lowercase().ends_with(".exe") {
                target.to_string()
            } else {
                format!("{}.exe", target)
            };
            if clean_target.contains(' ') {
                format!("--attach=\"{}\"", clean_target)
            } else {
                format!("--attach={}", clean_target)
            }
        } else {
            String::new()
        };

        dialog::shell_execute_runas(
            injector_path,
            parent,
            if args_str.is_empty() { None } else { Some(args_str.as_str()) },
            false,
        )
        .map_err(|e| tr!("Fehler beim Admin-Start von UEVR Injector: {}", "Failed to start UEVR Injector as administrator: {}", e))
    }
    #[cfg(not(target_os = "windows"))]
    {
        let mut cmd = Command::new(injector_path);
        cmd.current_dir(parent);
        if let Some(target) = attach_target {
            cmd.arg(format!("--attach={}", target));
        }
        cmd.spawn().map_err(|e| tr!("Fehler beim Starten von UEVR Injector: {}", "Failed to start UEVR Injector: {}", e))?;
        Ok(true)
    }
}

#[tauri::command]
async fn launch_uevr_injector() -> Result<bool, String> {
    run_blocking(move || {
        let vr_mods_root = get_vr_mods_root();
        let (latest_opt, _) = mods::get_latest_uevr_injector(&vr_mods_root);
        if let Some(injector) = latest_opt {
            return uevr_manager::spawn_injector(&injector, None, uevr_manager::run_as_admin_enabled());
        }

        Err(tr!("Kein UEVR Injector gefunden.", "No UEVR Injector found."))
    })
    .await
}

/// Move a single source file or folder (inside the VR Mods root) to VR Mods\Trash\08_Deleted_Sources.
#[tauri::command]
async fn move_source_to_trash(path: String) -> Result<String, String> {
    run_blocking(move || {
        let root = get_vr_mods_root();
        let target = PathBuf::from(&path);
        if !target.exists() {
            return Err(tr!("Pfad existiert nicht: {}", "Path does not exist: {}", path));
        }
        let norm = |p: &Path| p.to_string_lossy().to_lowercase().replace('/', "\\").trim_end_matches('\\').to_string();
        let root_n = norm(&root);
        let target_n = norm(&target);
        let trash_root = root.join("Trash");
        if !target_n.starts_with(&format!("{}\\", root_n)) || target_n.starts_with(&format!("{}\\", norm(&trash_root))) {
            return Err(tr!("Nur Dateien innerhalb des VR Mods Ordners (außerhalb von Trash) können gelöscht werden.", "Only files inside the VR Mods folder (outside Trash) can be deleted."));
        }
        // Never trash the currently active UEVR injector (or its folder)
        if let (Some(active), _) = mods::get_latest_uevr_injector(&root) {
            if norm(&active).starts_with(&target_n) {
                return Err(tr!("Die aktive UEVR-Version kann nicht gelöscht werden. Bitte zuerst eine andere Version aktivieren.", "The active UEVR version cannot be deleted. Please activate another version first."));
            }
        }

        let trash_dir = trash_root.join("08_Deleted_Sources");
        fs::create_dir_all(&trash_dir).map_err(|e| tr!("Trash-Ordner konnte nicht erstellt werden: {}", "Could not create the Trash folder: {}", e))?;
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let name = target.file_name().unwrap_or_default().to_string_lossy().to_string();
        let dest = trash_dir.join(format!("{}_{}", ts, name));
        fs::rename(&target, &dest).map_err(|e| tr!("Verschieben in den Papierkorb fehlgeschlagen: {}", "Moving to Trash failed: {}", e))?;

        cache::invalidate_cache(&root);
        Ok(tr!("'{}' wurde nach Trash\\08_Deleted_Sources verschoben.", "'{}' was moved to Trash\\08_Deleted_Sources.", name))
    })
    .await
}

#[tauri::command]
async fn get_new_roaming_profiles(
    known: Vec<uevr_import::KnownProfile>,
) -> Result<Vec<uevr_import::NewRoamingProfile>, String> {
    run_blocking(move || {
        let ignored: std::collections::HashSet<String> =
            load_app_config().uevr_ignored_profiles.into_iter().map(|s| s.to_lowercase()).collect();
        Ok(uevr_import::find_new_profiles(&get_vr_mods_root(), &known, &ignored))
    })
    .await
}

#[tauri::command]
async fn delete_roaming_profiles(names: Vec<String>) -> Result<String, String> {
    run_blocking(move || uevr_import::delete_profiles(&get_vr_mods_root(), &names)).await
}

#[tauri::command]
async fn list_ignored_roaming_profiles() -> Result<Vec<String>, String> {
    run_blocking(move || Ok(load_app_config().uevr_ignored_profiles)).await
}

#[tauri::command]
async fn get_ignored_roaming_count() -> Result<usize, String> {
    run_blocking(move || {
        let ignored: std::collections::HashSet<String> =
            load_app_config().uevr_ignored_profiles.into_iter().map(|s| s.to_lowercase()).collect();
        Ok(uevr_import::list_roaming_profile_names()
            .into_iter()
            .filter(|n| ignored.contains(&n.to_lowercase()))
            .count())
    })
    .await
}

#[tauri::command]
async fn reset_ignored_roaming_profiles() -> Result<usize, String> {
    run_blocking(move || {
        let mut cfg = load_app_config();
        let n = cfg.uevr_ignored_profiles.len();
        cfg.uevr_ignored_profiles.clear();
        save_app_config(&cfg)?;
        Ok(n)
    })
    .await
}

#[tauri::command]
async fn import_roaming_profiles(items: Vec<uevr_import::ImportItem>) -> Result<String, String> {
    run_blocking(move || uevr_import::import_profiles(&get_vr_mods_root(), &items)).await
}

#[tauri::command]
async fn ignore_roaming_profiles(names: Vec<String>) -> Result<(), String> {
    run_blocking(move || {
        let mut cfg = load_app_config();
        for n in names {
            let low = n.to_lowercase();
            if !cfg.uevr_ignored_profiles.iter().any(|x| x.to_lowercase() == low) {
                cfg.uevr_ignored_profiles.push(low);
            }
        }
        save_app_config(&cfg)
    })
    .await
}

#[tauri::command]
async fn set_language(lang: String) -> Result<(), String> {
    run_blocking(move || {
        let lang = if lang.eq_ignore_ascii_case("en") { "en" } else { "de" };
        i18n::set_lang(lang);
        let mut cfg = load_app_config();
        if cfg.language.as_deref() != Some(lang) {
            cfg.language = Some(lang.to_string());
            save_app_config(&cfg)?;
        }
        Ok(())
    })
    .await
}

#[tauri::command]
async fn get_mod_hints(folder_path: String, extra_text: Option<String>) -> Result<hints::ModHints, String> {
    run_blocking(move || Ok(hints::get_hints(Path::new(&folder_path), extra_text.as_deref()))).await
}

#[tauri::command]
async fn get_uevr_manager_info() -> Result<uevr_manager::UevrManagerInfo, String> {
    run_blocking(move || {
        Ok(uevr_manager::get_info(&get_vr_mods_root()))
    })
    .await
}

#[tauri::command]
async fn save_uevr_manager_settings(
    run_as_admin: Option<bool>,
    github_repo: Option<String>,
    notes: Option<String>,
) -> Result<(), String> {
    run_blocking(move || {
        let mut cfg = load_app_config();
        if let Some(v) = run_as_admin {
            cfg.uevr_run_as_admin = Some(v);
        }
        if let Some(repo) = github_repo {
            let clean = github::clean_repo_slug(&repo);
            cfg.uevr_github_repo = if clean.trim().is_empty() { None } else { Some(clean) };
        }
        if let Some(n) = notes {
            cfg.uevr_notes = Some(n);
        }
        save_app_config(&cfg)
    })
    .await
}

#[tauri::command]
async fn get_github_releases(
    repo: String,
    per_page: Option<u32>,
    force_refresh: Option<bool>,
) -> Result<Vec<GitHubReleaseInfo>, String> {
    github::fetch_releases(&repo, per_page.unwrap_or(10), force_refresh.unwrap_or(false)).await
}

#[tauri::command]
async fn download_uevr_release(
    download_url: String,
    file_name: String,
    tag_name: String,
) -> Result<String, String> {
    let root = get_vr_mods_root();
    let res = uevr_manager::download_and_extract(&root, &download_url, &file_name, &tag_name).await;
    cache::invalidate_cache(&root);
    res
}

#[tauri::command]
async fn extract_uevr_archive(archive_path: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let root = get_vr_mods_root();
        let res = uevr_manager::extract_local_archive(&root, &archive_path);
        cache::invalidate_cache(&root);
        res
    })
    .await
    .map_err(|e| tr!("Entpacken fehlgeschlagen: {}", "Extraction failed: {}", e))?
}

#[tauri::command]
async fn launch_uevr_game(
    game_folder_path: String,
    game_name: String,
    matched_steam_app_id: Option<String>,
    matched_steam_path: Option<String>,
    store: String,
    launch_args: Option<String>,
    delay_seconds: Option<u64>,
) -> Result<String, String> {
    run_blocking(move || {
        let vr_mods_root = get_vr_mods_root();

        // Verify AppData profile exists: we never launch or inject without an active profile in AppData!
        if crate::uevr::find_roaming_profile_dir(&game_name, Path::new(&game_folder_path)).is_none() {
            return Err(tr!("Für dieses Spiel ist noch kein UEVR-Profil in AppData installiert. Bitte installiere zuerst das Profil über den Button 'Profil installieren'.", "No UEVR profile is installed in AppData for this game yet. Please install the profile first with the 'Install profile' button."));
        }

        // 1. Start the game (uses existing AppData profile directly)
        let mut game_launched = false;
        if store == "Steam" {
            if let Some(ref app_id) = matched_steam_app_id {
                launch_steam_game(app_id.clone(), launch_args.clone())?;
                game_launched = true;
            }
        } else if store == "Epic" {
            if let Some(ref app_id) = matched_steam_app_id {
                launch_store_game("Epic".to_string(), app_id.clone(), launch_args.clone())?;
                game_launched = true;
            }
        }

        // Fallback: If not launched via store, try finding executable in matched_steam_path
        if !game_launched {
            if let Some(ref p) = matched_steam_path {
                let path = Path::new(p);
                if path.exists() {
                    if let Some(exe) = find_game_executable(path) {
                        let parent = exe.parent().unwrap_or(&exe);
                        let started = dialog::spawn_executable_with_uac_fallback(
                            &exe,
                            parent,
                            launch_args.as_deref(),
                            false,
                        )?;
                        game_launched = started;
                    }
                }
            }
        }

        // 3. Determine target executable for auto-injection
        let target_exe = crate::uevr::find_target_executable(
            &game_name,
            Path::new(&game_folder_path),
            matched_steam_path.as_deref().map(Path::new),
        );

        // Check if target process is already running right now
        let mut sys = sysinfo::System::new();
        sys.refresh_processes_specifics(sysinfo::ProcessesToUpdate::All, true, sysinfo::ProcessRefreshKind::nothing());
        let mut is_already_running = false;
        let target_low = target_exe.to_lowercase();
        let target_base = target_low.replace(".exe", "");
        for (_pid, proc) in sys.processes() {
            let name = proc.name().to_string_lossy().to_lowercase();
            if name == target_low || name.replace(".exe", "") == target_base {
                is_already_running = true;
                break;
            }
        }

        let effective_delay = if is_already_running {
            2
        } else {
            delay_seconds.unwrap_or(20)
        };

        // 4. Find latest UEVR Injector
        let (latest_injector, version_name) = mods::get_latest_uevr_injector(&vr_mods_root);
        let v_name = version_name.unwrap_or_else(|| "UEVR Nightly".to_string());

        if let Some(injector_path) = latest_injector {
            let started = start_uevr_watcher(
                &injector_path,
                &target_exe,
                matched_steam_path.as_deref(),
                effective_delay,
            )?;
            if !started {
                return Ok(tr!(
                    "'{}' gestartet – UEVR wurde NICHT gestartet (Administrator-Freigabe abgelehnt).",
                    "'{}' started – UEVR was NOT started (administrator permission denied).",
                    game_name
                ));
            }

            if game_launched {
                Ok(tr!("'{}' gestartet! UEVR ({}) injiziert automatisch in '{}' (nach {}s) und schließt sich nach Spielende.", "'{}' started! UEVR ({}) injects automatically into '{}' (after {}s) and closes when the game exits.", game_name, v_name, target_exe, effective_delay))
            } else {
                Ok(tr!("UEVR-Profil aktiviert! UEVR ({}) injiziert automatisch in '{}' (nach {}s).", "UEVR profile activated! UEVR ({}) injects automatically into '{}' (after {}s).", v_name, target_exe, effective_delay))
            }
        } else {
            Err(tr!("Kein UEVR Injector gefunden.", "No UEVR Injector found."))
        }
    })
    .await
}

#[tauri::command]
async fn get_github_release(repo: String, force_refresh: Option<bool>) -> Result<GitHubReleaseInfo, String> {
    github::fetch_latest_release(&repo, force_refresh.unwrap_or(false)).await
}

#[tauri::command]
async fn download_github_release(
    download_url: String,
    file_name: String,
    tag_name: Option<String>,
    folder_path: String,
    matched_steam_path: Option<String>,
    game_name: String,
    category: String,
) -> Result<String, String> {
    let vr_mods_root = get_vr_mods_root();

    // If folder_path points to the Steam/Store game install directory (in-place discovered mod),
    // create a dedicated local Mod folder inside vr_mods_root instead of saving the archive into the game dir.
    let target_dir = if let Some(ref sp) = matched_steam_path {
        let fp_clean = folder_path.trim_end_matches(&['/', '\\'][..]).to_lowercase();
        let sp_clean = sp.trim_end_matches(&['/', '\\'][..]).to_lowercase();
        if !sp_clean.is_empty() && fp_clean == sp_clean {
            let safe_game: String = game_name
                .chars()
                .map(|c| match c {
                    '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
                    _ => c,
                })
                .collect();
            let sub = if category == "UEVR" {
                r"1_UEVR\Profiles"
            } else {
                r"2_Game_Mods\Standalone Games"
            };
            vr_mods_root.join(sub).join(safe_game.trim())
        } else {
            PathBuf::from(&folder_path)
        }
    } else {
        PathBuf::from(&folder_path)
    };

    let saved_file = github::download_release_asset(
        &download_url,
        &file_name,
        tag_name.as_deref().unwrap_or(""),
        &target_dir,
    )
    .await?;

    cache::invalidate_cache(&vr_mods_root);
    Ok(saved_file)
}

#[tauri::command]
async fn get_github_readme(repo: String) -> Result<String, String> {
    github::fetch_readme(&repo).await
}

#[tauri::command]
async fn read_file_text(path: String) -> Result<String, String> {
    run_blocking(move || {
        std::fs::read_to_string(&path).map_err(|e| format!("Failed to read file: {}", e))
    })
    .await
}

#[tauri::command]
async fn save_user_metadata(game_id: String, metadata: GameUserMetadata) -> Result<(), String> {
    run_blocking(move || {
        cache::invalidate_cache(&get_vr_mods_root());
        let vr_mods_root = get_vr_mods_root();
        metadata::save_user_metadata(&vr_mods_root, game_id, metadata)
    })
    .await
}

#[tauri::command]
async fn get_uevr_config_mtime(folder_path: String, game_name: String) -> Option<u64> {
    tauri::async_runtime::spawn_blocking(move || uevr::get_uevr_config_mtime(&folder_path, &game_name))
        .await
        .ok()
        .flatten()
}

#[tauri::command]
async fn get_uevr_config(folder_path: String, game_name: String) -> Result<String, String> {
    run_blocking(move || {
        uevr::read_uevr_config(&folder_path, &game_name)
    })
    .await
}

#[tauri::command]
async fn save_uevr_config(folder_path: String, game_name: String, config_text: String) -> Result<(), String> {
    run_blocking(move || {
        uevr::write_uevr_config(&folder_path, &game_name, &config_text)
    })
    .await
}

#[tauri::command]
async fn delete_uevr_profile(folder_path: String, game_name: String) -> Result<(), String> {
    run_blocking(move || {
        let vr_mods_root = get_vr_mods_root();
        uevr::delete_uevr_profile_to_trash(&vr_mods_root, &folder_path, &game_name)
    })
    .await
}

#[tauri::command]
async fn check_mod_already_present(
    category: String,
    folder_path: String,
    steam_path: Option<String>,
    game_name: String,
    archive_rel_path: Option<String>,
) -> Result<bool, String> {
    tauri::async_runtime::spawn_blocking(move || {
        Ok(installer::check_mod_files_already_present(
            &category,
            &folder_path,
            steam_path.as_deref(),
            &game_name,
            archive_rel_path.as_deref(),
        ))
    })
    .await
    .map_err(|e| tr!("Prüfung fehlgeschlagen: {}", "Check failed: {}", e))?
}

#[tauri::command]
async fn install_mod(
    category: String,
    folder_path: String,
    steam_path: Option<String>,
    game_name: String,
    archive_rel_path: Option<String>,
    doc_text: Option<String>,
) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let vr_mods_root = get_vr_mods_root();
        cache::invalidate_cache(&vr_mods_root);
        let res = installer::install_game_mod(
            &category,
            &folder_path,
            steam_path.as_deref(),
            &game_name,
            archive_rel_path.as_deref(),
            doc_text.as_deref(),
        );
        cache::invalidate_cache(&vr_mods_root);
        res
    })
    .await
    .map_err(|e| tr!("Hintergrund-Task bei Mod-Installation fehlgeschlagen: {}", "Background task failed during mod installation: {}", e))?
}

#[tauri::command]
async fn uninstall_mod(
    category: String,
    folder_path: String,
    steam_path: Option<String>,
    game_name: String,
) -> Result<String, String> {
    run_blocking(move || {
        let vr_mods_root = get_vr_mods_root();
        let res = installer::uninstall_game_mod(&vr_mods_root, &category, &folder_path, steam_path.as_deref(), &game_name)?;
        cache::invalidate_cache(&vr_mods_root);
        Ok(res)
    })
    .await
}

#[tauri::command]
async fn update_uevr_source_zip(folder_path: String, game_name: String) -> Result<String, String> {
    run_blocking(move || {
        let root = get_vr_mods_root();
        let res = installer::update_uevr_source_zip(&root, &folder_path, &game_name);
        // the source folder changed -> the next scan must not come from the cache
        cache::invalidate_cache(&root);
        res
    })
    .await
}

#[tauri::command]
async fn export_uevr_profile(folder_path: String, game_name: String) -> Result<String, String> {
    run_blocking(move || {
        let vr_mods_root = get_vr_mods_root();
        installer::export_uevr_profile_as_zip(&vr_mods_root, &folder_path, &game_name)
    })
    .await
}

#[tauri::command]
async fn import_uevr_profile(zip_path: String, game_name: Option<String>) -> Result<String, String> {
    run_blocking(move || {
        let vr_mods_root = get_vr_mods_root();
        installer::import_uevr_profile_from_zip(&vr_mods_root, &zip_path, game_name.as_deref())
    })
    .await
}

#[tauri::command]
async fn set_custom_vr_mods_root(path: String) -> Result<String, String> {
    run_blocking(move || {
        let p = PathBuf::from(&path);
        if !p.exists() {
            return Err(tr!("Der angegebene Ordner existiert nicht.", "The specified folder does not exist."));
        }
        let mut cfg = load_app_config();
        cfg.custom_vr_mods_root = Some(path.clone());
        save_app_config(&cfg)?;
        cache::invalidate_cache(&p);
        Ok(tr!("VR Mods Ordner erfolgreich auf '{}' gesetzt.", "VR Mods folder set to '{}'.", path))
    })
    .await
}


#[derive(Serialize, serde::Deserialize, Clone, Debug)]
pub struct InitialSetupInfo {
    pub is_configured: bool,
    pub current_vr_mods_root: String,
    pub current_uevr_path: Option<String>,
    pub appdata_profiles_count: usize,
    pub appdata_path: String,
    pub appdata_found: bool,
}

fn count_appdata_profiles() -> usize {
    let roaming = crate::uevr::get_roaming_uevr_dir();
    if !roaming.exists() {
        return 0;
    }
    let mut count = 0;
    if let Ok(entries) = fs::read_dir(&roaming) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with('_')
                    || name.starts_with('.')
                    || name == "ExportedConfigs"
                    || name == "dwm"
                    || name == "TabTip"
                    || name == "EADesktop"
                    || name == "Ferdium"
                    || name == "WidgetBoard"
                    || name == "logs"
                {
                    continue;
                }
                if p.join("config.txt").exists() || p.join("scripts").exists() || p.join("plugins").exists() {
                    count += 1;
                }
            }
        }
    }
    count
}

#[tauri::command]
async fn get_setup_status() -> Result<InitialSetupInfo, String> {
    run_blocking(move || {
        let cfg = load_app_config();
        let is_configured = cfg.custom_vr_mods_root.is_some();
        let current_root = get_vr_mods_root().to_string_lossy().to_string();
        let appdata_profiles_count = count_appdata_profiles();
        let roaming = uevr::get_roaming_uevr_dir();

        Ok(InitialSetupInfo {
            is_configured,
            current_vr_mods_root: current_root,
            current_uevr_path: cfg.custom_uevr_path,
            appdata_profiles_count,
            appdata_path: roaming.to_string_lossy().to_string(),
            appdata_found: roaming.exists(),
        })
    })
    .await
}

#[tauri::command]
async fn complete_initial_setup(
    mods_root: String,
    uevr_path: Option<String>,
    appdata_mode: String,
) -> Result<String, String> {
    run_blocking(move || {
        let p = PathBuf::from(&mods_root);
        if !p.exists() {
            fs::create_dir_all(&p).map_err(|e| tr!("Konnte Mod-Ordner nicht erstellen: {}", "Could not create the mod folder: {}", e))?;
        }

        let mut cfg = load_app_config();
        cfg.custom_vr_mods_root = Some(mods_root.clone());

        if let Some(ref up) = uevr_path {
            let trimmed = up.trim();
            if !trimmed.is_empty() {
                let uevr_p = PathBuf::from(trimmed);
                if uevr_p.exists() {
                    cfg.custom_uevr_path = Some(trimmed.to_string());
                }
            }
        }

        save_app_config(&cfg)?;

        let mut msg = tr!("Mod-Ordner erfolgreich eingerichtet: {}", "Mod folder set up: {}", mods_root);

        // UEVR profiles found in AppData: "backup" = create entries (zip + record).
        // Anything else leaves them untouched - the manager keeps detecting them and offers
        // backup / hide / delete later. Only the user's explicit "hide" puts a profile on the ignore list.
        if appdata_mode == "backup" {
            match uevr_import::backup_all_new_profiles(&p) {
                Ok(m) => msg.push_str(&format!("\n{}", m)),
                Err(e) => msg.push_str(&tr!("\nHinweis beim Sichern der Profile: {}", "\nNote while backing up the profiles: {}", e)),
            }
        }

        cache::invalidate_cache(&p);

        Ok(msg)
    })
    .await
}

#[tauri::command]
async fn set_custom_uevr_path(path: String) -> Result<String, String> {
    run_blocking(move || {
        let p = PathBuf::from(&path);
        if !p.exists() {
            return Err(tr!("Der angegebene UEVR-Pfad existiert nicht.", "The specified UEVR path does not exist."));
        }
        let mut cfg = load_app_config();
        cfg.custom_uevr_path = Some(path.clone());
        save_app_config(&cfg)?;
        cache::invalidate_cache(&get_vr_mods_root());
        Ok(tr!("UEVR-Pfad erfolgreich auf '{}' gesetzt.", "UEVR path set to '{}'.", path))
    })
    .await
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Watcher mode (`--uevr-watch ...`): no window, no single-instance check - do the job and exit.
    if let Some(code) = uevr_watch::maybe_run_helper() {
        std::process::exit(code);
    }
    apply_sandbox_env();
    if let Some(l) = load_app_config().language {
        i18n::set_lang(&l);
    }
    tauri::Builder::default()
        .setup(|app| {
            use tauri::Manager;
            if sandbox_dir().is_some() {
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.set_title(&tr!(
                        "VR Mod Manager  [SANDBOX – echte Einstellungen werden nicht verwendet]",
                        "VR Mod Manager  [SANDBOX – real settings are not used]"
                    ));
                }
            }
            Ok(())
        })
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            use tauri::Manager;
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.show();
                let _ = w.set_focus();
            }
        }))
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            scan_all,
            open_path,
            launch_steam_game,
            launch_store_game,
            launch_steam_install,
            launch_steam_uninstall,
            open_store_page,
            launch_vr_launcher,
            launch_uevr_injector,
            launch_uevr_game,
            get_uevr_manager_info,
            get_mod_hints,
            set_language,
            get_new_roaming_profiles,
            import_roaming_profiles,
            list_ignored_roaming_profiles,
            delete_roaming_profiles,
            reset_ignored_roaming_profiles,
            get_ignored_roaming_count,
            ignore_roaming_profiles,
            move_source_to_trash,
            save_uevr_manager_settings,
            get_github_releases,
            download_uevr_release,
            extract_uevr_archive,
            get_github_release,
            download_github_release,
            get_github_readme,
            read_file_text,
            save_user_metadata,
            get_uevr_config,
            get_uevr_config_mtime,
            set_custom_vr_mods_root,
            set_custom_uevr_path,
            save_uevr_config,
            delete_uevr_profile,
            check_mod_already_present,
            install_mod,
            uninstall_mod,
            export_uevr_profile,
            import_uevr_profile,
            update_uevr_source_zip,
            delete_mod_entry,
            delete_multiple_mod_entries,
            get_delete_preview,
            execute_delete_selected_files,
            execute_delete_multiple_selected_files,
            get_setup_status,
            complete_initial_setup,
            pick_folder_dialog,
            pick_file_dialog,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portable_with_github_readmes() {
        let sp = r"C:/Users/eisen/AppData/Local/Temp/claude/84f50d51b922b9ad/ae9e7470-4979-4753-be2a-1bdfc75c231c/scratchpad";
        let fake_game = std::path::Path::new(sp).join("fake_game_dir");
        let _ = std::fs::create_dir_all(&fake_game);
        let sg = r"C:/Users/eisen/Downloads/VR Mods/2_Game_Mods/Standalone Games";
        let cases = [
            ("Doom", "KHARVOX-v1.4a.zip", "gh_CactusVRStudios_KHARVOX-ARGENT.md"),
            ("DOOM Eternal", "ARGENT-1.2.zip", "gh_CactusVRStudios_KHARVOX-ARGENT.md"),
            ("Brutal Legend", "BrutalLegendVR-0.1.0-preview.6-windows.zip", "gh_nikamigaming-create_BrutalLegendVR.md"),
            ("Assassins Creed Unity", "ACUnityVR-0.1.0.zip", "gh_farmerarmor_ACUnityVR.md"),
            ("Batman Arkham Knight", "AKVR-ArkhamKnight.zip", "gh_junglejuz_Batman-Arkham-Knight-VR.md"),
        ];
        for (game, arch, md) in cases {
            let mod_dir = std::path::Path::new(sg).join(game);
            let doc = std::fs::read_to_string(std::path::Path::new(sp).join(md)).unwrap_or_default();
            let v = installer::portable_verdict_with_doc(&mod_dir.join(arch), &fake_game, &mod_dir, &doc);
            let h = hints::get_hints(&mod_dir, Some(&doc));
            println!("CASE | {:<22} | portable={} | args={:?}", game, v, h.launch_args);
        }
    }

    #[test]
    fn delete_roaming_profiles_fake_appdata() {
        let tmp = std::path::PathBuf::from(r"C:/Users/eisen/AppData/Local/Temp/claude/84f50d51b922b9ad/ae9e7470-4979-4753-be2a-1bdfc75c231c/scratchpad/fake_appdata");
        let _ = std::fs::remove_dir_all(&tmp);
        let roaming = tmp.join("UnrealVRMod");
        for n in ["Fake-Win64-Shipping", "Other-Win64-Shipping", "dwm"] {
            std::fs::create_dir_all(roaming.join(n)).unwrap();
            std::fs::write(roaming.join(n).join("config.txt"), "VR_x=1").unwrap();
        }
        unsafe { std::env::set_var("APPDATA", &tmp); }
        assert!(uevr::get_roaming_uevr_dir().starts_with(&tmp), "APPDATA override must apply");
        let root = tmp.join("root");
        std::fs::create_dir_all(&root).unwrap();
        let names = vec!["Fake-Win64-Shipping".to_string(), "../x".to_string(), "dwm".to_string(), "Missing".to_string()];
        let res = uevr_import::delete_profiles(&root, &names);
        println!("DELETE | {:?}", res);
        println!("DELETE | Fake gone={} Other kept={} dwm kept={}", !roaming.join("Fake-Win64-Shipping").exists(), roaming.join("Other-Win64-Shipping").exists(), roaming.join("dwm").exists());
        let trash = root.join(r"Trash_Deleted_UEVR_Profiles");
        let moved: Vec<String> = std::fs::read_dir(&trash).map(|rd| rd.flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect()).unwrap_or_default();
        println!("DELETE | trash={:?} config inside={}", moved, moved.first().map(|m| trash.join(m).join("config.txt").exists()).unwrap_or(false));
    }

    fn hidden(program: &str, args: &[&str]) -> std::process::Child {
        use std::os::windows::process::CommandExt;
        std::process::Command::new(program).args(args).creation_flags(0x08000000).spawn().expect("spawn")
    }

    /// Uniquely named stand-in game: a copy of ping.exe running for about `secs` seconds.
    fn fake_game(dir_name: &str, exe_name: &str, secs: u32) -> (std::process::Child, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(dir_name);
        let _ = std::fs::create_dir_all(&dir);
        let exe = dir.join(exe_name);
        std::fs::copy(r"C:\Windows\System32\ping.exe", &exe).expect("copy ping");
        let n = (secs + 1).to_string();
        (hidden(&exe.to_string_lossy(), &["-n", &n, "127.0.0.1"]), dir)
    }

    #[test]
    fn watcher_closes_injector_after_game_end() {
        let poll = std::time::Duration::from_secs(1);
        // fake game: waitfor.exe lives ~6 s; fake injector: ping lives 5 minutes unless ended
        let (mut game, _dir) = fake_game("vrmm_watch_a", "VrmmFakeGameA.exe", 6);
        let mut injector = hidden("ping.exe", &["-n", "300", "127.0.0.1"]);
        let t0 = std::time::Instant::now();
        uevr_watch::watch_and_close_with(&mut injector, "VrmmFakeGameA.exe", None, poll, std::time::Duration::from_secs(120));
        let took = t0.elapsed();
        let _ = game.wait();
        let ended = injector.try_wait().ok().flatten().is_some();
        println!("WATCH | closed after {:.1}s, injector ended={}", took.as_secs_f32(), ended);
        assert!(ended, "injector must be ended");
        assert!(took.as_secs() >= 6 && took.as_secs() <= 20, "must close shortly AFTER the game ended, took {:?}", took);
    }

    #[test]
    fn watcher_closes_injector_when_game_never_starts() {
        let mut injector = hidden("ping.exe", &["-n", "300", "127.0.0.1"]);
        let t0 = std::time::Instant::now();
        uevr_watch::watch_and_close_with(&mut injector, "vrmm_no_such_game.exe", None, std::time::Duration::from_secs(1), std::time::Duration::from_secs(4));
        let ended = injector.try_wait().ok().flatten().is_some();
        println!("WATCH | never-seen: closed after {:.1}s, ended={}", t0.elapsed().as_secs_f32(), ended);
        assert!(ended);
    }

    #[test]
    fn watcher_stops_when_user_closes_injector() {
        let (mut game, _dir) = fake_game("vrmm_watch_b", "VrmmFakeGameB.exe", 30);
        let mut injector = hidden("ping.exe", &["-n", "2", "127.0.0.1"]); // ends by itself after ~1 s
        let t0 = std::time::Instant::now();
        uevr_watch::watch_and_close_with(&mut injector, "VrmmFakeGameB.exe", None, std::time::Duration::from_secs(1), std::time::Duration::from_secs(120));
        println!("WATCH | user-closed: watcher returned after {:.1}s", t0.elapsed().as_secs_f32());
        assert!(t0.elapsed().as_secs() < 10, "watcher must stop when the injector is gone");
        let _ = game.kill();
        let _ = game.wait();
    }

    #[test]
    fn watcher_detects_game_by_install_folder() {
        // a program started from inside the "game folder" counts as the running game, whatever its name
        let (mut game, dir) = fake_game("vrmm_watch_game_dir", "SomeOtherName.exe", 5);
        let mut injector = hidden("ping.exe", &["-n", "300", "127.0.0.1"]);
        let t0 = std::time::Instant::now();
        uevr_watch::watch_and_close_with(&mut injector, "Target-Win64-Shipping.exe", Some(&dir.to_string_lossy()), std::time::Duration::from_secs(1), std::time::Duration::from_secs(120));
        let took = t0.elapsed();
        let _ = game.wait();
        let ended = injector.try_wait().ok().flatten().is_some();
        println!("WATCH | by-folder: closed after {:.1}s, ended={}", took.as_secs_f32(), ended);
        assert!(ended && took.as_secs() >= 5 && took.as_secs() <= 20, "took {:?}", took);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn watcher_params_roundtrip() {
        let p = uevr_watch::helper_params(
            std::path::Path::new(r"C:\VR Mods\UEVR versions\UEVR Nightly 01143\UEVRInjector.exe"),
            "Steel-Win64-Shipping.exe",
            Some(r"H:\SteamLibrary\steamapps\common\Sthell\"),
            20,
        );
        println!("WATCH | params: {}", p);
        assert!(p.starts_with(r#"--uevr-watch "C:\VR Mods"#));
        assert!(p.ends_with(r#"Sthell" 20"#), "trailing backslash must be trimmed before the quote: {}", p);
    }

    #[test]
    fn update_source_zip_on_copy() {
        let tmp = std::path::PathBuf::from(r"C:/Users/eisen/AppData/Local/Temp/claude/84f50d51b922b9ad/ae9e7470-4979-4753-be2a-1bdfc75c231c/scratchpad/updtest");
        let _ = std::fs::remove_dir_all(&tmp);
        for (game, zip) in [("Sthell", "Steel-Win64-Shipping.zip"), ("Indika", "Indika-Win64-Shipping.zip")] {
            let dst = tmp.join(game);
            std::fs::create_dir_all(&dst).unwrap();
            std::fs::copy(std::path::Path::new(r"C:\Users\eisen\Downloads\VR Mods\1_UEVR\Profiles").join(game).join(zip), dst.join(zip)).unwrap();
            let before = std::fs::metadata(dst.join(zip)).unwrap().len();
            let res = installer::update_uevr_source_zip(&tmp.join("root"), &dst.to_string_lossy(), game);
            let files: Vec<String> = std::fs::read_dir(&dst).unwrap().flatten().map(|e| format!("{} ({} B)", e.file_name().to_string_lossy(), e.metadata().map(|m| m.len()).unwrap_or(0))).collect();
            println!("UPD | {} | before={} B | result={:?} | folder now: {:?}", game, before, res, files);
            let list = installer::list_archive_files_for_test(&dst.join(zip));
            println!("UPD | {} | entries={} | scripts: {:?}", game, list.len(), list.iter().filter(|f| f.to_lowercase().contains("scripts/")).collect::<Vec<_>>());
            let junk: Vec<&String> = list.iter().filter(|f| f.ends_with("log.txt") || f.ends_with(".dmp") || f.starts_with(&format!("{}/", zip.trim_end_matches(".zip")))).collect();
            println!("UPD | {} | log/dump/old-wrapper entries left: {:?}", game, junk);
            let trash: Vec<String> = walkdir::WalkDir::new(tmp.join("root")).into_iter().flatten().filter(|e| e.file_type().is_file()).map(|e| e.path().strip_prefix(&tmp).unwrap().to_string_lossy().to_string()).collect();
            println!("UPD | {} | trash: {:?}", game, trash);
            assert!(junk.is_empty());
        }
    }

    #[test]
    fn dump_store_links() {
        let data = scan_all_impl(Some(true)).expect("scan failed");
        for g in &data.games {
            println!("LINK	{}	{}	{}	{}	{}", g.id, g.name, g.store, g.matched_steam_app_id.clone().unwrap_or_default(), g.is_installed_on_pc);
        }
    }

    #[test]
    fn fuzzy_title_rules() {
        use mods::fuzzy_title_match as m;
        assert!(m("Downward", "Downward: Enhanced Edition"));
        assert!(m("Metro 2033", "Metro 2033 Redux"));
        assert!(m("DOOM Eternal", "DOOMEternal"));
        assert!(!m("Fear & Deception", "Fe"));
        assert!(!m("Little Nightmares", "Little Nightmares II"));
        assert!(!m("Subnautica", "Subnautica Below Zero"));
        assert!(!m("Observer", ""));
        assert!(!m("METAL EDEN", "METAL EDEN Demo"));
        assert!(!m("Sthell", "Downward"));
    }

    #[test]
    fn doom_repo_mapping() {
        for (name, expected) in [
            ("Doom", "CactusVRStudios/KHARVOX"),
            ("DOOM", "CactusVRStudios/KHARVOX"),
            ("KHARVOX", "CactusVRStudios/KHARVOX"),
            ("DOOM Eternal", "CactusVRStudios/KHARVOX-ARGENT"),
            ("DOOM Eternal ARGENT", "CactusVRStudios/KHARVOX-ARGENT"),
            ("KHARVOX-ARGENT", "CactusVRStudios/KHARVOX-ARGENT"),
            ("DOOM 3 BFG Edition", "NPi2Loup/DOOM-3-BFG-VR"),
        ] {
            let got = mods::get_github_repo_for_game(name);
            println!("MAP | {:<22} -> {:?}", name, got);
            assert_eq!(got.as_deref(), Some(expected), "{}", name);
        }
    }

    #[test]
    fn print_doom_sources() {
        let data = scan_all_impl(Some(true)).expect("scan failed");
        for g in &data.games {
            if g.name.to_lowercase().contains("doom") {
                println!("DOOM | {} | installed={} mod={} | sources: {:?}", g.name, g.is_installed_on_pc, g.is_mod_installed, g.mod_files);
            }
        }
    }

    #[test]
    fn onboarding_appdata_modes() {
        let base = std::path::PathBuf::from(r"C:/Users/eisen/AppData/Local/Temp/claude/84f50d51b922b9ad/ae9e7470-4979-4753-be2a-1bdfc75c231c/scratchpad/onboarding_test");
        let _ = std::fs::remove_dir_all(&base);
        let appdata = base.join("AppData");
        for n in ["Aaa-Win64-Shipping", "Bbb-Win64-Shipping"] {
            std::fs::create_dir_all(appdata.join("UnrealVRMod").join(n)).unwrap();
            std::fs::write(appdata.join("UnrealVRMod").join(n).join("config.txt"), "VR_x=1").unwrap();
        }
        unsafe { std::env::set_var("APPDATA", &appdata); }
        let status = tauri::async_runtime::block_on(get_setup_status()).unwrap();
        println!("ONB | status: configured={} profiles={} found={} path={}", status.is_configured, status.appdata_profiles_count, status.appdata_found, status.appdata_path);

        // --- backup ---
        let root1 = base.join("root_backup");
        let msg = tauri::async_runtime::block_on(complete_initial_setup(root1.to_string_lossy().to_string(), None, "backup".to_string())).unwrap();
        println!("ONB | backup msg: {}", msg.replace("
", " / "));
        let profiles = root1.join(r"1_UEVR\Profiles");
        let dirs: Vec<String> = std::fs::read_dir(&profiles).map(|r| r.flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect()).unwrap_or_default();
        println!("ONB | profile dirs: {:?}", dirs);
        let known = uevr_import::known_from_profiles_dir(&root1);
        let again = uevr_import::find_new_profiles(&root1, &known, &std::collections::HashSet::new());
        println!("ONB | new after backup: {}", again.len());
        let meta = metadata::load_user_metadata(&root1);
        println!("ONB | untagged records: {}", meta.values().filter(|m| !m.motion_controllers && !m.six_dof && m.tags.is_empty()).count());

        // --- skip (fresh config + root): nothing is created, nothing is hidden, profiles stay "new" ---
        let _ = std::fs::remove_file(get_app_config_path());
        let root2 = base.join("root_skip");
        let msg = tauri::async_runtime::block_on(complete_initial_setup(root2.to_string_lossy().to_string(), None, "skip".to_string())).unwrap();
        println!("ONB | skip msg: {}", msg.replace("\n", " / "));
        let ignored: std::collections::HashSet<String> = load_app_config().uevr_ignored_profiles.into_iter().collect();
        let still_new = uevr_import::find_new_profiles(&root2, &[], &ignored);
        println!("ONB | ignore list={:?} still new after skip: {} profile dir created: {}", ignored, still_new.len(), root2.join(r"1_UEVR").exists());
    }

    #[test]
    fn sandbox_mode_is_isolated() {
        let sb = std::path::PathBuf::from(r"C:/Users/eisen/AppData/Local/Temp/claude/84f50d51b922b9ad/ae9e7470-4979-4753-be2a-1bdfc75c231c/scratchpad/sandbox_test");
        let _ = std::fs::remove_dir_all(&sb);
        unsafe { std::env::set_var("VRMM_SANDBOX", &sb); }
        apply_sandbox_env();
        let cfg_path = get_app_config_path();
        let root = get_vr_mods_root();
        let status = tokio_free_status();
        println!("SANDBOX | config path = {}", cfg_path.display());
        println!("SANDBOX | mods root    = {}", root.display());
        println!("SANDBOX | roaming      = {}", uevr::get_roaming_uevr_dir().display());
        println!("SANDBOX | is_configured={} profiles={} root_in_sandbox={}", status.is_configured, status.appdata_profiles_count, status.current_vr_mods_root.starts_with(&sb.to_string_lossy().to_string()));
        assert!(cfg_path.starts_with(&sb) && root.starts_with(&sb) && !status.is_configured);
    }

    fn tokio_free_status() -> InitialSetupInfo {
        let cfg = load_app_config();
        InitialSetupInfo {
            is_configured: cfg.custom_vr_mods_root.is_some(),
            current_vr_mods_root: get_vr_mods_root().to_string_lossy().to_string(),
            current_uevr_path: cfg.custom_uevr_path,
            appdata_profiles_count: count_appdata_profiles(),
            appdata_path: String::new(),
            appdata_found: false,
        }
    }

    #[test]
    fn dry_run_import_to_temp_root() {
        let root = std::path::PathBuf::from(r"C:/Users/eisen/AppData/Local/Temp/claude/84f50d51b922b9ad/ae9e7470-4979-4753-be2a-1bdfc75c231c/scratchpad/fake_root");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join(r"1_UEVR\Profiles")).unwrap();
        // self-contained: fake AppData with one profile (never touches the real one)
        let fake_appdata = root.join("fake_appdata");
        let fake_profile = fake_appdata.join("UnrealVRMod").join("Hillside-Win64-Shipping");
        std::fs::create_dir_all(&fake_profile).unwrap();
        std::fs::write(fake_profile.join("config.txt"), "VR_x=1").unwrap();
        unsafe { std::env::set_var("APPDATA", &fake_appdata); }
        let items = vec![
            uevr_import::ImportItem { roaming_name: "Hillside-Win64-Shipping".into(), target_name: "Hillside Demo".into() },
            uevr_import::ImportItem { roaming_name: "../evil".into(), target_name: "x".into() },
        ];
        let res = uevr_import::import_profiles(&root, &items);
        println!("IMPORT | {:?}", res);
        let dir = root.join(r"1_UEVR\Profiles\Hillside Demo");
        let zip = dir.join("Hillside-Win64-Shipping.zip");
        println!("IMPORT | zip exists={} size={}", zip.exists(), std::fs::metadata(&zip).map(|m| m.len()).unwrap_or(0));
        let found = uevr::find_roaming_profile_dir("Hillside Demo", &dir);
        println!("IMPORT | find_roaming_profile_dir -> {:?}", found);
        let list = installer::list_archive_files_for_test(&zip);
        println!("IMPORT | zip entries={} first={:?}", list.len(), list.iter().take(3).collect::<Vec<_>>());
        let meta = metadata::load_user_metadata(&root);
        let rec = meta.get("uevr_hillsidedemo");
        println!("IMPORT | metadata record: {:?}", rec.map(|m| (m.motion_controllers, m.six_dof, m.gamepad, m.first_person, m.favorite, m.rating, m.tags.len())));
    }

    #[test]
    fn dry_run_new_roaming_profiles() {
        let data = scan_all_impl(None).expect("scan failed");
        let known: Vec<uevr_import::KnownProfile> = data
            .games
            .iter()
            .filter(|g| g.category == "UEVR")
            .map(|g| uevr_import::KnownProfile { name: g.name.clone(), active_profile_path: g.active_profile_path.clone() })
            .collect();
        let hidden = data.games.iter().filter(|g| g.category == "UEVR" && data.user_metadata.get(&g.id).map(|m| m.hidden).unwrap_or(false)).count();
        println!("INFO | uevr entries={} hidden={}", known.len(), hidden);
        let ignored = std::collections::HashSet::new();
        let t0 = std::time::Instant::now();
        let new = uevr_import::find_new_profiles(&get_vr_mods_root(), &known, &ignored);
        println!("INFO | new profiles={} in {:?}", new.len(), t0.elapsed());
        for n in &new {
            println!("NEW | {:<42} | {:<34} | matched={}", n.roaming_name, n.suggested_name, n.matched_game);
        }
    }

    #[test]
    fn dry_run_hints_and_portable() {
        let data = scan_all_impl(None).expect("scan failed");
        for g in &data.games {
            if g.category == "UEVR" { continue; }
            let mod_dir = std::path::Path::new(&g.folder_path);
            let h = hints::get_hints(mod_dir, None);
            if !h.launch_args.is_empty() {
                println!("ARGS | {:<24} | {} | {:?}", g.name, h.launch_args.join(" "), h.launch_args_source);
            }
            let game_dir = g.matched_steam_path.as_deref().map(std::path::Path::new).filter(|p| p.exists());
            if let Ok(entries) = std::fs::read_dir(mod_dir) {
                for e in entries.flatten() {
                    let n = e.file_name().to_string_lossy().to_lowercase();
                    if (n.ends_with(".zip") || n.ends_with(".7z") || n.ends_with(".rar")) && installer::portable_verdict_for_test(&e.path(), game_dir, mod_dir) {
                        println!("PORTABLE | {:<24} | {}", g.name, e.file_name().to_string_lossy());
                    }
                }
            }
        }
    }

    #[test]
    fn dry_run_deploy_plans() {
        let data = scan_all_impl(None).expect("scan failed");
        for g in &data.games {
            if g.category == "UEVR" { continue; }
            let Some(sp) = g.matched_steam_path.clone() else { continue };
            let game_dir = std::path::Path::new(&sp);
            if !game_dir.exists() { continue; }
            let Ok(entries) = std::fs::read_dir(&g.folder_path) else { continue };
            for e in entries.flatten() {
                let n = e.file_name().to_string_lossy().to_lowercase();
                if !(n.ends_with(".zip") || n.ends_with(".7z") || n.ends_with(".rar")) { continue; }
                let files = installer::list_archive_files_for_test(&e.path());
                let plan = installer::plan_archive_deploy(&files, game_dir);
                let mut tops: Vec<String> = plan.entries.iter().map(|(_, t)| {
                    let parts: Vec<&str> = t.split('/').collect();
                    if parts.len() > 3 { format!("{}/{}/{}/..", parts[0], parts[1], parts[2]) } else { t.clone() }
                }).collect();
                tops.sort(); tops.dedup();
                tops.truncate(6);
                println!("PLAN | {:<22} | {:<40} | files={} nested={} | {:?}", g.name, e.file_name().to_string_lossy(), plan.entries.len(), plan.nested.len(), tops);
            }
        }
    }

    #[test]
    fn print_detected_launchers() {
        let data = scan_all_impl(Some(true)).expect("scan failed");
        for g in &data.games {
            if g.category != "UEVR" && g.is_installed_on_pc {
                println!("LAUNCHER | {:<28} | mod={} | {:<10} | {}", g.name, g.is_mod_installed, g.launcher_info.launcher_type, g.launcher_info.launcher_path.clone().unwrap_or_default());
            }
        }
    }

    #[test]
    fn test_scan_all() {
        let t0 = std::time::Instant::now();
        let data = scan_all_impl(None).expect("scan_all failed");
        println!("First scan in: {:?}", t0.elapsed());
        let t1 = std::time::Instant::now();
        let _data2 = scan_all_impl(None).expect("second scan_all failed");
        println!("Second scan (CACHE HIT) in: {:?}", t1.elapsed());
        for g in &data.games {
            if g.name.to_lowercase().contains("103") || g.name.to_lowercase().contains("onezero") || g.name.to_lowercase().contains("vorax") || g.name.to_lowercase().contains("deathloop") {
                println!("MATCH: {:<20} | Store: {:<6} | InLibrary: {:<5} | Installed: {:<5} | AppId: {:?}", g.name, g.store, g.is_in_library, g.is_installed_on_pc, g.matched_steam_app_id);
            }
        }
    }

    #[test]
    fn test_delete_preview_shared_folder() {
        let shared_folder = r"C:\Users\eisen\Downloads\VR Mods\UEVR Profiles";
        let preview = installer::get_delete_preview(
            "UEVR",
            shared_folder,
            "Bloodhound",
            Some(vec!["bloodhound-Win64-Shipping.zip".to_string()]),
            None,
            None,
        ).expect("get_delete_preview failed");

        println!("Source files count: {}", preview.source_files.len());
        for f in &preview.source_files {
            println!("  Source: {} ({} bytes)", f.relative_path, f.size_bytes);
        }
        println!("AppData folder: {:?}", preview.appdata_folder);
        for f in &preview.appdata_files {
            println!("  AppData: {} ({} bytes)", f.relative_path, f.size_bytes);
        }

        // Must ONLY return 1 source file: bloodhound-Win64-Shipping.zip, NOT all 320 files!
        assert_eq!(preview.source_files.len(), 1);
        assert_eq!(preview.source_files[0].relative_path, "bloodhound-Win64-Shipping.zip");
        // AppData must either be None or bloodhound-Win64-Shipping, NEVER ADACA!
        if let Some(ref app) = preview.appdata_folder {
            assert!(app.to_lowercase().contains("bloodhound"));
        }

        // Test dedicated folder
        let dedicated_folder = r"C:\Users\eisen\Downloads\VR Mods\1_UEVR\Profiles\Ad Infinitum";
        let prev2 = installer::get_delete_preview(
            "UEVR",
            dedicated_folder,
            "Ad Infinitum",
            Some(vec!["AdInfinitum-Win64-Shipping.zip".to_string()]),
            None,
            None,
        ).expect("get_delete_preview failed for dedicated folder");
        println!("Dedicated folder source files count: {}", prev2.source_files.len());
        for f in &prev2.source_files {
            println!("  Dedicated Source: {}", f.relative_path);
        }
        assert!(prev2.source_files.iter().any(|f| f.relative_path.contains("AdInfinitum-Win64-Shipping.zip")));
        // Must NOT contain other games
        assert!(!prev2.source_files.iter().any(|f| f.relative_path.contains("Bloodhound")));
    }
}