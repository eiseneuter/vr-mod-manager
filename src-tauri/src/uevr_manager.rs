use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const DEFAULT_UEVR_REPO: &str = "praydog/UEVR";

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct UevrLocalVersion {
    pub name: String,
    pub path: String,
    /// "folder" (entpackt, startbar) oder "archive" (ZIP im Versionsordner)
    pub kind: String,
    pub injector_path: Option<String>,
    pub revision: Option<String>,
    pub size_formatted: String,
    pub modified_timestamp: u64,
    pub is_active: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct UevrManagerInfo {
    pub active_injector_path: Option<String>,
    pub active_version_name: Option<String>,
    pub active_revision: Option<String>,
    pub versions_dir: String,
    pub roaming_dir: String,
    pub run_as_admin: bool,
    pub github_repo: String,
    pub nightly_repo: String,
    pub notes: String,
    pub injector_running: bool,
    pub local_versions: Vec<UevrLocalVersion>,
}

pub fn versions_dir(vr_mods_root: &Path) -> PathBuf {
    vr_mods_root.join(r"1_UEVR\UEVR versions")
}

pub fn nightly_repo_for(stable_repo: &str) -> String {
    let clean = crate::github::clean_repo_slug(stable_repo);
    if clean.to_lowercase().ends_with("-nightly") {
        clean
    } else {
        format!("{}-nightly", clean)
    }
}

/// Folder name used for a GitHub release tag:
/// "nightly-01143-<hash>" -> "UEVR Nightly 01143", "1.05" -> "UEVR 1.05"
pub fn folder_name_for_tag(tag: &str) -> String {
    let t = tag.trim();
    let lower = t.to_lowercase();
    if lower.starts_with("nightly-") {
        let num = t.split('-').nth(1).unwrap_or("").trim();
        if !num.is_empty() {
            return format!("UEVR Nightly {}", num);
        }
    }
    let cleaned: String = t
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            _ => c,
        })
        .collect();
    format!("UEVR {}", cleaned.trim())
}

/// Find UEVRInjector.exe in folder or one level below (zips with a top-level subfolder).
pub fn find_injector_in(dir: &Path) -> Option<PathBuf> {
    let direct = dir.join("UEVRInjector.exe");
    if direct.exists() {
        return Some(direct);
    }
    if let Ok(entries) = fs::read_dir(dir) {
        for e in entries.flatten() {
            if e.path().is_dir() {
                let sub = e.path().join("UEVRInjector.exe");
                if sub.exists() {
                    return Some(sub);
                }
            }
        }
    }
    None
}

fn read_revision(injector: &Path) -> Option<String> {
    let rev = injector.parent()?.join("revision.txt");
    let text = fs::read_to_string(rev).ok()?;
    let t = text.trim();
    if t.is_empty() { None } else { Some(t.to_string()) }
}

fn format_size(bytes: u64) -> String {
    let b = bytes as f64;
    if b >= 1024.0 * 1024.0 {
        format!("{:.1} MB", b / 1024.0 / 1024.0)
    } else if b >= 1024.0 {
        format!("{:.1} KB", b / 1024.0)
    } else {
        format!("{} B", bytes)
    }
}

/// Modification time in seconds (frontend formatTimestamp expects seconds)
fn mtime_secs(p: &Path) -> u64 {
    fs::metadata(p)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn dir_size(p: &Path) -> u64 {
    walkdir::WalkDir::new(p)
        .max_depth(3)
        .into_iter()
        .flatten()
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| e.metadata().ok())
        .map(|m| m.len())
        .sum()
}

fn same_path(a: &Path, b: &Path) -> bool {
    a.to_string_lossy().to_lowercase().replace('/', "\\")
        == b.to_string_lossy().to_lowercase().replace('/', "\\")
}

pub fn list_local_versions(vr_mods_root: &Path, active: Option<&Path>) -> Vec<UevrLocalVersion> {
    let dir = versions_dir(vr_mods_root);
    let mut folders = Vec::new();
    let mut archives = Vec::new();

    if let Ok(entries) = fs::read_dir(&dir) {
        for e in entries.flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().to_string();
            if p.is_dir() {
                let injector = find_injector_in(&p);
                let is_active = match (&injector, active) {
                    (Some(inj), Some(act)) => same_path(inj, act),
                    _ => false,
                };
                folders.push(UevrLocalVersion {
                    name,
                    path: p.to_string_lossy().to_string(),
                    kind: "folder".to_string(),
                    revision: injector.as_deref().and_then(read_revision),
                    injector_path: injector.map(|i| i.to_string_lossy().to_string()),
                    size_formatted: format_size(dir_size(&p)),
                    modified_timestamp: mtime_secs(&p),
                    is_active,
                });
            } else if name.to_lowercase().ends_with(".zip") || name.to_lowercase().ends_with(".7z") {
                archives.push(UevrLocalVersion {
                    name,
                    path: p.to_string_lossy().to_string(),
                    kind: "archive".to_string(),
                    injector_path: None,
                    revision: None,
                    size_formatted: format_size(fs::metadata(&p).map(|m| m.len()).unwrap_or(0)),
                    modified_timestamp: mtime_secs(&p),
                    is_active: false,
                });
            }
        }
    }

    // Newest first (by name descending keeps "UEVR Nightly 01143" above "01117")
    folders.sort_by(|a, b| b.name.to_lowercase().cmp(&a.name.to_lowercase()));
    archives.sort_by(|a, b| b.modified_timestamp.cmp(&a.modified_timestamp));

    // Active injector outside the versions folder (custom path / Roaming)
    if let Some(act) = active {
        let listed = folders.iter().any(|f| f.is_active);
        if !listed && act.exists() {
            let parent = act.parent().unwrap_or(act);
            folders.insert(0, UevrLocalVersion {
                name: parent.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "UEVR".to_string()),
                path: parent.to_string_lossy().to_string(),
                kind: "folder".to_string(),
                injector_path: Some(act.to_string_lossy().to_string()),
                revision: read_revision(act),
                size_formatted: String::new(),
                modified_timestamp: mtime_secs(act),
                is_active: true,
            });
        }
    }

    folders.extend(archives);
    folders
}

pub fn get_info(vr_mods_root: &Path) -> UevrManagerInfo {
    let cfg = crate::load_app_config();
    let (active, active_name) = crate::mods::get_latest_uevr_injector(vr_mods_root);
    let github_repo = cfg
        .uevr_github_repo
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_UEVR_REPO.to_string());

    let mut sys = sysinfo::System::new();
    sys.refresh_processes_specifics(sysinfo::ProcessesToUpdate::All, true, sysinfo::ProcessRefreshKind::nothing());
    let injector_running = sys.processes().values().any(|p| {
        let n = p.name().to_string_lossy().to_lowercase();
        n == "uevrinjector.exe" || n == "uevrinjector"
    });

    // Prefer the containing folder name as version label
    let version_label = active
        .as_ref()
        .and_then(|p| p.parent())
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().to_string())
        .or(active_name);

    UevrManagerInfo {
        active_revision: active.as_deref().and_then(read_revision),
        local_versions: list_local_versions(vr_mods_root, active.as_deref()),
        active_injector_path: active.map(|p| p.to_string_lossy().to_string()),
        active_version_name: version_label,
        versions_dir: versions_dir(vr_mods_root).to_string_lossy().to_string(),
        roaming_dir: crate::uevr::get_roaming_uevr_dir().to_string_lossy().to_string(),
        run_as_admin: cfg.uevr_run_as_admin.unwrap_or(true),
        nightly_repo: nightly_repo_for(&github_repo),
        github_repo,
        notes: cfg.uevr_notes.clone().unwrap_or_default(),
        injector_running,
    }
}

/// Extract a local archive from the versions folder into a sibling folder named after the archive.
pub fn extract_local_archive(vr_mods_root: &Path, archive_path: &str) -> Result<String, String> {
    let archive = PathBuf::from(archive_path);
    if !archive.exists() {
        return Err(tr!("Archiv nicht gefunden: {}", "Archive not found: {}", archive_path));
    }
    let stem = archive
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "UEVR".to_string());
    let target = versions_dir(vr_mods_root).join(stem.trim());
    crate::installer::extract_archive(&archive, &target)?;
    if find_injector_in(&target).is_none() {
        return Err(tr!(
            "Entpackt nach '{}', aber keine UEVRInjector.exe gefunden.",
            "Extracted to '{}', but no UEVRInjector.exe found.",
            target.display()
        ));
    }
    Ok(target.to_string_lossy().to_string())
}

/// Download a GitHub release asset into the versions folder and extract it.
/// Returns the created folder name.
pub async fn download_and_extract(
    vr_mods_root: &Path,
    download_url: &str,
    file_name: &str,
    tag_name: &str,
) -> Result<String, String> {
    let dir = versions_dir(vr_mods_root);
    let folder_name = folder_name_for_tag(tag_name);
    let target = dir.join(&folder_name);

    // Download into a temporary subfolder so the generic "uevr.zip" never clobbers local archives
    let tmp_dir = dir.join("_download_tmp");
    let saved = crate::github::download_release_asset(download_url, file_name, tag_name, &tmp_dir).await?;
    let archive = tmp_dir.join(&saved);

    let extract_res = crate::installer::extract_archive(&archive, &target);
    let _ = fs::remove_dir_all(&tmp_dir);
    extract_res?;

    if find_injector_in(&target).is_none() {
        return Err(tr!(
            "'{}' entpackt, aber keine UEVRInjector.exe gefunden.",
            "'{}' extracted, but no UEVRInjector.exe found.",
            folder_name
        ));
    }
    Ok(folder_name)
}

/// Ok(true) = started, Ok(false) = user declined the admin (UAC) prompt.
pub fn spawn_injector(injector_path: &Path, attach_target: Option<&str>, as_admin: bool) -> Result<bool, String> {
    if as_admin {
        return crate::spawn_injector_as_admin(injector_path, attach_target);
    }
    let parent = injector_path.parent().unwrap_or(injector_path);
    let mut cmd = Command::new(injector_path);
    cmd.current_dir(parent);
    if let Some(target) = attach_target {
        let t = if target.to_lowercase().ends_with(".exe") {
            target.to_string()
        } else {
            format!("{}.exe", target)
        };
        cmd.arg(format!("--attach={}", t));
    }
    match cmd.spawn() {
        Ok(_) => Ok(true),
        // ERROR_ELEVATION_REQUIRED (740): fall back to elevated start
        Err(e) if e.raw_os_error() == Some(740) => crate::spawn_injector_as_admin(injector_path, attach_target),
        Err(e) => Err(tr!("Fehler beim Starten von UEVR Injector: {}", "Failed to start UEVR Injector: {}", e)),
    }
}

pub fn run_as_admin_enabled() -> bool {
    crate::load_app_config().uevr_run_as_admin.unwrap_or(true)
}
