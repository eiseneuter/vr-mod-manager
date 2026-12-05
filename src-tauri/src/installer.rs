use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};


#[cfg(windows)]
use std::os::windows::process::CommandExt;
const CREATE_NO_WINDOW: u32 = 0x08000000;

fn create_hidden_command<S: AsRef<std::ffi::OsStr>>(program: S) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

fn get_7z_path() -> Option<PathBuf> {
    let p = PathBuf::from(r"C:\Program Files\7-Zip\7z.exe");
    if p.exists() {
        Some(p)
    } else {
        None
    }
}

pub fn extract_archive(archive_path: &Path, target_dir: &Path) -> Result<(), String> {
    if !target_dir.exists() {
        fs::create_dir_all(target_dir).map_err(|e| tr!("Konnte Zielverzeichnis nicht erstellen: {}", "Could not create the target folder: {}", e))?;
    }

    if let Some(seven_zip) = get_7z_path() {
        let status = create_hidden_command(seven_zip)
            .args([
                "x",
                &archive_path.to_string_lossy(),
                &format!("-o{}", target_dir.to_string_lossy()),
                "-y",
            ])
            .status()
            .map_err(|e| tr!("Fehler beim Ausführen von 7-Zip: {}", "Failed to run 7-Zip: {}", e))?;

        if status.success() {
            return Ok(());
        }
    }

    // Fallback: PowerShell Expand-Archive (for .zip)
    let ext = archive_path.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
    if ext == "zip" {
        let ps_cmd = format!(
            "Expand-Archive -Path '{}' -DestinationPath '{}' -Force",
            archive_path.to_string_lossy(),
            target_dir.to_string_lossy()
        );
        let status = create_hidden_command("powershell")
            .args(["-NoProfile", "-Command", &ps_cmd])
            .status()
            .map_err(|e| tr!("PowerShell Entpacken fehlgeschlagen: {}", "PowerShell extraction failed: {}", e))?;

        if status.success() {
            return Ok(());
        }
    }

    Err(tr!("Entpacken fehlgeschlagen. Bitte prüfe, ob 7-Zip installiert ist.", "Extraction failed. Please check that 7-Zip is installed."))
}

pub fn create_zip_archive(source_dir: &Path, output_zip: &Path) -> Result<(), String> {
    if let Some(parent) = output_zip.parent() {
        if !parent.exists() {
            let _ = fs::create_dir_all(parent);
        }
    }

    if let Some(seven_zip) = get_7z_path() {
        let source_pattern = format!("{}\\*", source_dir.to_string_lossy());
        let status = create_hidden_command(seven_zip)
            .args([
                "a",
                "-tzip",
                &output_zip.to_string_lossy(),
                &source_pattern,
                "-y",
            ])
            .status()
            .map_err(|e| tr!("Fehler beim Ausführen von 7-Zip: {}", "Failed to run 7-Zip: {}", e))?;

        if status.success() {
            return Ok(());
        }
    }

    // Fallback: PowerShell Compress-Archive
    let ps_cmd = format!(
        "Compress-Archive -Path '{}\\*' -DestinationPath '{}' -Force",
        source_dir.to_string_lossy(),
        output_zip.to_string_lossy()
    );
    let status = create_hidden_command("powershell")
        .args(["-NoProfile", "-Command", &ps_cmd])
        .status()
        .map_err(|e| tr!("PowerShell Zippen fehlgeschlagen: {}", "PowerShell zipping failed: {}", e))?;

    if status.success() {
        return Ok(());
    }

    Err(tr!("Erstellen der ZIP-Datei fehlgeschlagen.", "Failed to create the ZIP file."))
}

fn copy_dir_all(src: &Path, dst: &Path) -> std::io::Result<()> {
    if !dst.exists() {
        fs::create_dir_all(dst)?;
    }
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let dest_path = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir_all(&entry.path(), &dest_path)?;
        } else {
            fs::copy(entry.path(), &dest_path)?;
        }
    }
    Ok(())
}

pub(crate) fn move_path_to_trash(src: &Path, dst: &Path) -> std::io::Result<()> {
    if !src.exists() {
        return Ok(());
    }
    if let Some(parent) = dst.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if dst.exists() {
        if dst.is_dir() {
            let _ = fs::remove_dir_all(dst);
        } else {
            let _ = fs::remove_file(dst);
        }
    }
    if fs::rename(src, dst).is_ok() {
        return Ok(());
    }
    // Fallback for cross-drive moving (e.g. D: to C:)
    if src.is_dir() {
        copy_dir_all(src, dst)?;
        fs::remove_dir_all(src)?;
    } else {
        fs::copy(src, dst)?;
        fs::remove_file(src)?;
    }
    Ok(())
}

#[cfg(test)]
pub fn list_archive_files_for_test(p: &Path) -> Vec<String> {
    get_archive_files_only(p)
}

#[cfg(test)]
pub fn portable_verdict_for_test(archive: &Path, game_dir: Option<&Path>, mod_dir: &Path) -> bool {
    is_portable_package(&get_archive_files_only(archive), game_dir, mod_dir, None)
}

#[cfg(test)]
pub fn portable_verdict_with_doc(archive: &Path, game_dir: &Path, mod_dir: &Path, doc: &str) -> bool {
    is_portable_package(&get_archive_files_only(archive), Some(game_dir), mod_dir, Some(doc))
}

pub(crate) fn archive_file_list(p: &Path) -> Vec<String> {
    get_archive_files_only(p)
}

fn get_archive_files_only(archive_path: &Path) -> Vec<String> {
    let mut files = Vec::new();
    if let Some(seven_zip) = get_7z_path() {
        if let Ok(output) = create_hidden_command(seven_zip)
            .args(["l", "-ba", "-slt", &archive_path.to_string_lossy()])
            .output()
        {
            let text = String::from_utf8_lossy(&output.stdout);
            let mut cur_path: Option<String> = None;
            let mut cur_is_dir = false;

            for line in text.lines() {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    if let Some(p) = cur_path.take() {
                        if !cur_is_dir && !p.is_empty() {
                            files.push(p);
                        }
                    }
                    cur_is_dir = false;
                } else if let Some(p) = line.strip_prefix("Path = ") {
                    cur_path = Some(p.trim().replace('\\', "/"));
                } else if let Some(f) = line.strip_prefix("Folder = ") {
                    if f.trim() == "+" {
                        cur_is_dir = true;
                    }
                } else if let Some(attr) = line.strip_prefix("Attributes = ") {
                    if attr.trim().starts_with('D') {
                        cur_is_dir = true;
                    }
                }
            }
            if let Some(p) = cur_path.take() {
                if !cur_is_dir && !p.is_empty() {
                    files.push(p);
                }
            }
        }
    }
    files
}

fn is_standard_game_or_mod_root_dir(dir_name: &str, game_dir: &Path) -> bool {
    let low = dir_name.to_lowercase();
    if low == "payload" || low == "gameroot" || low == "game" {
        return false;
    }
    if low.ends_with("_data")
        || matches!(
            low.as_str(),
            "bepinex"
                | "melonloader"
                | "mods"
                | "plugins"
                | "binaries"
                | "engine"
                | "content"
                | "data"
                | "bin"
                | "bin64"
                | "bin32"
                | "x64"
                | "x86"
                | "profiles"
                | "reframework"
                | "ipa"
                | "monobleedingedge"
                | "scripts"
                | "shaderfixes"
        )
    {
        return true;
    }
    game_dir.join(dir_name).is_dir()
}

fn compute_archive_wrapper_prefix(file_entries: &[String], game_dir: &Path) -> String {
    if file_entries.is_empty() {
        return String::new();
    }
    let mut current_prefix = String::new();

    for _ in 0..2 {
        let mut first_seg: Option<String> = None;
        let mut all_share_dir = true;

        for entry in file_entries {
            let rem = if current_prefix.is_empty() {
                entry.as_str()
            } else if let Some(stripped) = entry.strip_prefix(&current_prefix) {
                stripped
            } else {
                all_share_dir = false;
                break;
            };

            let Some((seg, rest)) = rem.split_once('/') else {
                // There is a file directly at this level -> cannot unwrap!
                all_share_dir = false;
                break;
            };
            if seg.is_empty() || rest.is_empty() {
                all_share_dir = false;
                break;
            }
            match &first_seg {
                None => first_seg = Some(seg.to_string()),
                Some(prev) if prev.eq_ignore_ascii_case(seg) => {}
                Some(_) => {
                    all_share_dir = false;
                    break;
                }
            }
        }

        if all_share_dir {
            if let Some(seg) = first_seg {
                if !is_standard_game_or_mod_root_dir(&seg, game_dir) {
                    current_prefix.push_str(&seg);
                    current_prefix.push('/');
                    continue;
                }
            }
        }
        break;
    }

    current_prefix
}

fn normalize_archive_rel_path(rel_after_wrapper: &str) -> String {
    for sub in &["Payload/", "GameRoot/", "Game/", "ModFiles/", "Gamepath/"] {
        if rel_after_wrapper.len() > sub.len() && rel_after_wrapper[..sub.len()].eq_ignore_ascii_case(sub) {
            return rel_after_wrapper[sub.len()..].to_string();
        }
    }
    rel_after_wrapper.to_string()
}

fn move_dir_contents_same_drive(src: &Path, dst: &Path) -> std::io::Result<()> {
    if !dst.exists() {
        fs::create_dir_all(dst)?;
    }
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let src_path = entry.path();
        let dest_path = dst.join(entry.file_name());
        if ty.is_dir() {
            move_dir_contents_same_drive(&src_path, &dest_path)?;
        } else {
            if dest_path.exists() {
                let _ = fs::remove_file(&dest_path);
            }
            if fs::rename(&src_path, &dest_path).is_err() {
                fs::copy(&src_path, &dest_path)?;
                let _ = fs::remove_file(&src_path);
            }
        }
    }
    Ok(())
}

pub const MANIFEST_FILE_NAME: &str = ".vrmod_manifest.json";
pub const BACKUP_DIR_NAME: &str = ".vrmod_backup";
pub const STAGING_DIR_PREFIX: &str = ".vrmod_staging_tmp";

#[derive(serde::Serialize, serde::Deserialize, Default, Debug, Clone)]
pub struct InstalledModManifest {
    pub game_name: String,
    pub installed_at: u64,
    pub added_files: Vec<String>,
    #[serde(default)]
    pub overwritten_files: Vec<String>,
}

pub fn read_installed_manifest(game_dir: &Path) -> Option<InstalledModManifest> {
    let p = game_dir.join(MANIFEST_FILE_NAME);
    if !p.exists() {
        return None;
    }
    let text = fs::read_to_string(&p).ok()?;
    serde_json::from_str::<InstalledModManifest>(&text).ok()
}

fn collect_game_dir_files(game_dir: &Path) -> Vec<String> {
    let mut files = Vec::new();
    if !game_dir.exists() {
        return files;
    }
    let walker = walkdir::WalkDir::new(game_dir)
        .max_depth(5)
        .into_iter()
        .filter_entry(|e| {
            if e.depth() == 0 {
                return true;
            }
            if e.file_type().is_dir() {
                let d = e.file_name().to_string_lossy().to_lowercase();
                if d == ".vrmod_backup"
                    || d.starts_with(".vrmod_staging_tmp")
                    || d == "data"
                    || d == "streamingassets"
                    || d == "movies"
                    || d == "video"
                    || d == "sound"
                    || d == "music"
                    || d == "audio"
                    || d == "localization"
                    || d == "textures"
                    || d == "maps"
                    || d == "saved"
                    || d == "shaders"
                {
                    return false;
                }
            }
            true
        });

    for entry in walker.flatten() {
        if entry.file_type().is_file() {
            if let Ok(rel) = entry.path().strip_prefix(game_dir) {
                let rel_str = rel.to_string_lossy().replace('\\', "/");
                if !rel_str.eq_ignore_ascii_case(MANIFEST_FILE_NAME) {
                    files.push(rel_str);
                }
            }
        }
    }
    files
}

fn snapshot_baseline_files(game_dir: &Path) -> (std::collections::HashSet<String>, Vec<String>) {
    let prev_added = read_installed_manifest(game_dir)
        .map(|m| m.added_files)
        .unwrap_or_default();
    let prev_lower: std::collections::HashSet<String> =
        prev_added.iter().map(|s| s.to_lowercase()).collect();

    let mut baseline = std::collections::HashSet::new();
    for f in collect_game_dir_files(game_dir) {
        let low = f.to_lowercase();
        if !prev_lower.contains(&low) {
            baseline.insert(low);
        }
    }
    (baseline, prev_added)
}

fn record_manifest_diff(
    game_dir: &Path,
    game_name: &str,
    baseline_lower: &std::collections::HashSet<String>,
) -> usize {
    let prev_overwritten = read_installed_manifest(game_dir)
        .map(|m| m.overwritten_files)
        .unwrap_or_default();

    let mut added = Vec::new();
    for f in collect_game_dir_files(game_dir) {
        if !baseline_lower.contains(&f.to_lowercase()) {
            added.push(f);
        }
    }
    added.sort();
    added.dedup_by(|a, b| a.eq_ignore_ascii_case(b));

    let count = added.len();
    if count > 0 || !prev_overwritten.is_empty() {
        let now_secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let manifest = InstalledModManifest {
            game_name: game_name.to_string(),
            installed_at: now_secs,
            added_files: added,
            overwritten_files: prev_overwritten,
        };
        if let Ok(json) = serde_json::to_string_pretty(&manifest) {
            let _ = fs::write(game_dir.join(MANIFEST_FILE_NAME), json);
        }
    }
    count
}

fn find_sole_installer_in_dir(dir: &Path) -> Option<PathBuf> {
    let mut exe_candidates = Vec::new();
    let mut has_mod_payload = false;

    for entry in walkdir::WalkDir::new(dir).max_depth(3).into_iter().flatten() {
        if entry.file_type().is_file() {
            let name = entry.file_name().to_string_lossy().to_lowercase();
            if name.ends_with(".dll")
                || name.ends_with(".pak")
                || name.ends_with(".asi")
                || name.ends_with(".utoc")
                || name.ends_with(".ucas")
                || name == "doorstop_config.ini"
            {
                has_mod_payload = true;
                break;
            }
            if name.ends_with(".exe")
                && (name.contains("installer") || name.contains("setup") || name.contains("install"))
                && !name.starts_with("unins")
                && !name.contains("uninstall")
            {
                exe_candidates.push(entry.path().to_path_buf());
            }
        }
    }

    if !has_mod_payload && exe_candidates.len() == 1 {
        Some(exe_candidates.remove(0))
    } else {
        None
    }
}

pub fn run_external_mod_installer(
    installer_path: &Path,
    steam_dir: Option<&Path>,
    game_name: &str,
) -> Result<String, String> {
    let installer_name = installer_path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    let working_dir = installer_path.parent().unwrap_or_else(|| Path::new("."));
    let ext = installer_path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();

    let baseline_opt = steam_dir
        .filter(|d| d.exists())
        .map(|d| snapshot_baseline_files(d).0);

    let completed = if ext == "msi" {
        crate::dialog::spawn_executable_with_uac_fallback(
            Path::new("msiexec.exe"),
            working_dir,
            Some(&format!("/i \"{}\"", installer_path.to_string_lossy())),
            true,
        )?
    } else if ext == "bat" || ext == "cmd" {
        let status = Command::new("cmd.exe")
            .args(["/c", &installer_path.to_string_lossy()])
            .current_dir(working_dir)
            .status()
            .map_err(|e| tr!("Fehler beim Ausführen des Installationsskripts: {}", "Failed to run the install script: {}", e))?;
        status.success() || status.code().is_some()
    } else {
        crate::dialog::spawn_executable_with_uac_fallback(
            installer_path,
            working_dir,
            None,
            true,
        )?
    };

    if !completed {
        return Err(tr!("Mod-Installation wurde abgebrochen (Administrator-Freigabe nicht bestätigt).", "Mod installation was cancelled (administrator permission not granted)."));
    }

    if let (Some(s_dir), Some(baseline)) = (steam_dir.filter(|d| d.exists()), baseline_opt.as_ref()) {
        let added_count = record_manifest_diff(s_dir, game_name, baseline);
        if added_count > 0 {
            return Ok(tr!(
                "Mod-Installer '{}' abgeschlossen ({} neue Mod-Datei(en) erkannt)!",
                "Mod installer '{}' finished ({} new mod file(s) detected)!",
                installer_name, added_count
            ));
        }
    }

    Ok(tr!("Mod-Installer '{}' wurde abgeschlossen!", "Mod installer '{}' finished!", installer_name))
}

/// Per-file deployment plan for a mod archive.
pub struct DeployPlan {
    /// (path inside archive, target path relative to the game folder)
    pub entries: Vec<(String, String)>,
    /// nested archives (paths inside archive) — only used if the archive has no own payload
    pub nested: Vec<String>,
}

const PROXY_DLLS: &[&str] = &[
    "dxgi.dll", "d3d9.dll", "d3d10.dll", "d3d11.dll", "dinput8.dll", "winhttp.dll", "version.dll",
    "xinput1_3.dll", "xinput1_4.dll", "xinput9_1_0.dll", "dsound.dll", "winmm.dll",
    "openvr_api.dll", "openxr_loader.dll",
];

fn is_doc_file_name(lower_name: &str) -> bool {
    let info_txt = (lower_name.ends_with(".txt") || lower_name.ends_with(".nfo"))
        && ["readme", "how_to", "howto", "how-to", "install", "known_issues", "known-issues", "notice",
            "license", "licence", "acknowledg", "changelog", "start-here", "anleitung", "credits"]
            .iter()
            .any(|k| lower_name.contains(k));
    info_txt
        || lower_name.starts_with("readme")
        || lower_name.starts_with("changelog")
        || lower_name.starts_with("license")
        || lower_name.starts_with("licence")
        || lower_name.ends_with(".md")
        || lower_name.ends_with(".pdf")
        || lower_name.ends_with(".url")
        || lower_name.ends_with(".html")
        || lower_name.ends_with(".htm")
}

fn is_archive_name(lower_name: &str) -> bool {
    lower_name.ends_with(".zip") || lower_name.ends_with(".7z") || lower_name.ends_with(".rar")
}

/// Directory of the game's real executable (UE: *-Shipping.exe, else the largest non-tool exe).
/// Returns None if it is the game root itself or nothing was found.
fn find_main_exe_dir(game_dir: &Path) -> Option<PathBuf> {
    let mut shipping: Option<PathBuf> = None;
    let mut largest: Option<(u64, PathBuf)> = None;
    let walker = walkdir::WalkDir::new(game_dir).max_depth(5).into_iter().filter_entry(|e| {
        if e.depth() == 0 || !e.file_type().is_dir() {
            return true;
        }
        let d = e.file_name().to_string_lossy().to_lowercase();
        !(d.starts_with('.')
            || matches!(
                d.as_str(),
                "engine" | "content" | "paks" | "data" | "redist" | "_commonredist" | "tools"
                    | "thirdparty" | "movies" | "saved" | "bepinex" | "mods"
            )
            || d.ends_with("_data"))
    });
    for e in walker.flatten() {
        if !e.file_type().is_file() {
            continue;
        }
        let name = e.file_name().to_string_lossy().to_lowercase();
        if !name.ends_with(".exe") || crate::exe_kind::is_tool_by_name(&name) || name.contains("launcher") {
            continue;
        }
        if name.contains("shipping") && shipping.is_none() {
            shipping = e.path().parent().map(|p| p.to_path_buf());
        }
        let size = e.metadata().map(|m| m.len()).unwrap_or(0);
        if largest.as_ref().map(|(s, _)| size > *s).unwrap_or(true) {
            largest = e.path().parent().map(|p| (size, p.to_path_buf()));
        }
    }
    let dir = shipping.or(largest.map(|(_, p)| p))?;
    if dir == game_dir { None } else { Some(dir) }
}

fn game_root_has_game_exe(game_dir: &Path) -> bool {
    fs::read_dir(game_dir)
        .map(|it| {
            it.flatten().any(|e| {
                let n = e.file_name().to_string_lossy().to_lowercase();
                n.ends_with(".exe")
                    && !crate::exe_kind::is_tool_by_name(&n)
                    && !n.contains("launcher")
                    && e.metadata().map(|m| m.len() > 2 * 1024 * 1024).unwrap_or(false)
            })
        })
        .unwrap_or(false)
}

/// Build the deployment plan for an archive listing (generic layout rules, no per-game code).
pub fn plan_archive_deploy(archive_files: &[String], game_dir: &Path) -> DeployPlan {
    let wrapper = compute_archive_wrapper_prefix(archive_files, game_dir);
    let afters: Vec<(&String, String)> = archive_files
        .iter()
        .map(|f| (f, f.strip_prefix(&wrapper).unwrap_or(f).to_string()))
        .collect();
    let lows: Vec<String> = afters.iter().map(|(_, a)| a.to_lowercase()).collect();

    // RaiManager / TeamBeef package: Mod/manifest.json + Mod/CopyToGame/
    // (also when the "Mod/" folder itself was stripped as a wrapper)
    let rai_base: Option<&str> = if lows.iter().any(|l| l == "mod/manifest.json") && lows.iter().any(|l| l.starts_with("mod/copytogame/")) {
        Some("Mod/")
    } else if lows.iter().any(|l| l == "manifest.json") && lows.iter().any(|l| l.starts_with("copytogame/")) {
        Some("")
    } else {
        None
    };
    // Thunderstore package: manifest.json + icon.png at root, no BepInEx/ inside
    let is_thunderstore = lows.iter().any(|l| l == "manifest.json")
        && lows.iter().any(|l| l == "icon.png")
        && !lows.iter().any(|l| l.starts_with("bepinex/"));

    let has_ts_meta = lows.iter().any(|l| l == "manifest.json") && lows.iter().any(|l| l == "icon.png");

    let mut entries = Vec::new();
    let mut nested = Vec::new();

    for ((orig, after), low) in afters.iter().zip(lows.iter()) {
        let mut rel: Option<String> = Some(after.clone());

        if let Some(base) = rai_base {
            let base_low = base.to_lowercase();
            rel = if let Some(r) = strip_ci(after, &format!("{}CopyToGame/", base)) {
                Some(r.to_string())
            } else if let Some(r) = strip_ci(after, &format!("{}BepInEx/", base)) {
                Some(format!("BepInEx/{}", r))
            } else if (!base_low.is_empty() && low.starts_with(&base_low))
                || low == "manifest.json"
                || (!after.contains('/') && low.ends_with(".exe"))
            {
                None // manifest / installer exe
            } else {
                Some(after.clone())
            };
        } else if is_thunderstore {
            rel = if let Some(r) = strip_ci(after, "plugins/") {
                Some(format!("BepInEx/plugins/{}", r))
            } else if let Some(r) = strip_ci(after, "patchers/") {
                Some(format!("BepInEx/patchers/{}", r))
            } else if let Some(r) = strip_ci(after, "config/") {
                Some(format!("BepInEx/config/{}", r))
            } else if matches!(low.as_str(), "manifest.json" | "icon.png") {
                None
            } else {
                Some(after.clone())
            };
        }

        let Some(r) = rel else { continue };
        let r = normalize_archive_rel_path(&r);
        if r.is_empty() || r.eq_ignore_ascii_case(MANIFEST_FILE_NAME) {
            continue;
        }
        let r_low = r.to_lowercase();
        // Thunderstore metadata is not part of the mod payload
        if has_ts_meta && matches!(r_low.as_str(), "manifest.json" | "icon.png") {
            continue;
        }
        let name_low = r.rsplit('/').next().unwrap_or(&r).to_lowercase();
        if is_archive_name(&name_low) {
            nested.push((*orig).clone());
            continue;
        }
        if !r.contains('/') && is_doc_file_name(&name_low) {
            continue;
        }
        entries.push(((*orig).clone(), r));
    }

    // Anchor top-level folders that don't exist in the game root to the place where they DO exist
    // (e.g. "Win64/" -> "<Project>/Binaries/Win64/", "config/"+"maps/" -> "redist/").
    let anchored = anchor_top_level_dirs(&mut entries, game_dir);

    // Proxy-DLL mods belong next to the real game exe (UE: <Project>/Binaries/Win64, bin, redist ...)
    let has_root_proxy = entries.iter().any(|(_, t)| {
        !t.contains('/') && {
            let l = t.to_lowercase();
            PROXY_DLLS.contains(&l.as_str()) || l.ends_with(".asi")
        }
    });
    let any_top_dir_exists = entries.iter().any(|(_, t)| {
        t.split_once('/').map(|(top, _)| game_dir.join(top).is_dir()).unwrap_or(false)
    });
    if !anchored && has_root_proxy && !any_top_dir_exists && !game_root_has_game_exe(game_dir) {
        if let Some(exe_dir) = find_main_exe_dir(game_dir) {
            if let Ok(rel_dir) = exe_dir.strip_prefix(game_dir) {
                let prefix = rel_dir.to_string_lossy().replace('\\', "/");
                for (_, t) in entries.iter_mut() {
                    *t = format!("{}/{}", prefix, t);
                }
            }
        }
    }

    DeployPlan { entries, nested }
}

/// Find directories named `name` (case-insensitive) below game_dir (depth 2..=4, skipping heavy dirs).
fn find_dirs_named(game_dir: &Path, name: &str) -> Vec<PathBuf> {
    let target = name.to_lowercase();
    walkdir::WalkDir::new(game_dir)
        .min_depth(1)
        .max_depth(4)
        .into_iter()
        .filter_entry(|e| {
            let d = e.file_name().to_string_lossy().to_lowercase();
            !(e.file_type().is_dir()
                && (d.starts_with('.') || matches!(d.as_str(), "engine" | "movies" | "saved" | "shadercache")))
        })
        .flatten()
        .filter(|e| e.depth() >= 2 && e.file_type().is_dir() && e.file_name().to_string_lossy().to_lowercase() == target)
        .map(|e| e.path().to_path_buf())
        .collect()
}

/// UE projects: the "<Project>" dir that contains Binaries/Win64 and Content.
fn find_ue_project_dir(game_dir: &Path) -> Option<PathBuf> {
    let hits: Vec<PathBuf> = find_dirs_named(game_dir, "binaries")
        .into_iter()
        .filter(|b| b.join("Win64").is_dir())
        .filter_map(|b| b.parent().map(|p| p.to_path_buf()))
        .filter(|p| p.join("Content").is_dir())
        .collect();
    if hits.len() == 1 {
        return hits.into_iter().next();
    }
    if game_dir.join("Binaries").join("Win64").is_dir() && game_dir.join("Content").is_dir() {
        return Some(game_dir.to_path_buf());
    }
    None
}

/// Re-targets top-level archive folders that don't exist in the game root to the place where
/// they exist below it. Returns true if anything was re-targeted.
fn anchor_top_level_dirs(entries: &mut [(String, String)], game_dir: &Path) -> bool {
    let mut tops: Vec<String> = entries
        .iter()
        .filter_map(|(_, t)| t.split_once('/').map(|(top, _)| top.to_string()))
        .collect();
    tops.sort_by_key(|t| t.to_lowercase());
    tops.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    if tops.is_empty() || tops.iter().any(|t| game_dir.join(t).exists()) {
        // layout is already root-relative (or there are no folders)
        return false;
    }

    let ue_project = find_ue_project_dir(game_dir);
    let mut map: Vec<(String, String)> = Vec::new(); // (top lower, parent rel with '/')
    for top in &tops {
        let low = top.to_lowercase();
        let hits = find_dirs_named(game_dir, top);
        let parent: Option<PathBuf> = if hits.len() == 1 {
            hits[0].parent().and_then(|p| p.strip_prefix(game_dir).ok()).map(|p| p.to_path_buf())
        } else if hits.is_empty() {
            // UE conventions for folders that may not exist yet
            ue_project.as_ref().and_then(|proj| {
                let rel_proj = proj.strip_prefix(game_dir).ok()?.to_path_buf();
                match low.as_str() {
                    "logicmods" | "~mods" => Some(rel_proj.join("Content").join("Paks")),
                    "win64" => Some(rel_proj.join("Binaries")),
                    "paks" => Some(rel_proj.join("Content")),
                    _ => None,
                }
            })
        } else {
            None
        };
        if let Some(par) = parent {
            map.push((low, par.to_string_lossy().replace('\\', "/")));
        }
    }
    if map.is_empty() {
        return false;
    }

    // All top dirs anchored to one common parent -> root-level files belong there as well
    let all_same = map.len() == tops.len() && map.iter().all(|(_, p)| *p == map[0].1);
    let common = if all_same { Some(map[0].1.clone()) } else { None };

    let mut changed = false;
    for (_, t) in entries.iter_mut() {
        let new_parent = match t.split_once('/') {
            Some((top, _)) => {
                let tl = top.to_lowercase();
                map.iter().find(|(l, _)| *l == tl).map(|(_, p)| p.clone())
            }
            None => common.clone(),
        };
        if let Some(p) = new_parent.filter(|p| !p.is_empty()) {
            *t = format!("{}/{}", p, t);
            changed = true;
        }
    }
    changed
}

fn strip_ci<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    if s.len() >= prefix.len() && s[..prefix.len()].eq_ignore_ascii_case(prefix) {
        let rest = &s[prefix.len()..];
        if rest.is_empty() { None } else { Some(rest) }
    } else {
        None
    }
}

pub fn deploy_archive_to_game(archive: &Path, game_dir: &Path, game_name: &str) -> Result<(), String> {
    deploy_archive_to_game_depth(archive, game_dir, game_name, 0)
}

fn deploy_archive_to_game_depth(archive: &Path, game_dir: &Path, game_name: &str, depth: u32) -> Result<(), String> {
    let archive_files = get_archive_files_only(archive);

    // Fast path when 7-Zip listed the archive files cleanly
    if !archive_files.is_empty() {
        // Check if archive solely wraps a single external installer executable (.exe/.msi)
        let mut installer_candidates = Vec::new();
        let mut has_mod_payload = false;
        for entry in &archive_files {
            let fname = entry.rsplit('/').next().unwrap_or(entry).to_lowercase();
            if fname.ends_with(".dll")
                || fname.ends_with(".pak")
                || fname.ends_with(".asi")
                || fname.ends_with(".utoc")
                || fname.ends_with(".ucas")
                || fname == "doorstop_config.ini"
            {
                has_mod_payload = true;
                break;
            }
            if fname.ends_with(".exe")
                && (fname.contains("installer") || fname.contains("setup") || fname.contains("install"))
                && !fname.starts_with("unins")
                && !fname.contains("uninstall")
            {
                installer_candidates.push(entry.clone());
            }
        }

        if !has_mod_payload && installer_candidates.len() == 1 {
            let timestamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis();
            let temp_dir = std::env::temp_dir().join(format!("vrmod_extract_{}", timestamp));
            extract_archive(archive, &temp_dir)?;
            if let Some(sole_installer) = find_sole_installer_in_dir(&temp_dir) {
                let res = run_external_mod_installer(&sole_installer, Some(game_dir), game_name);
                let _ = fs::remove_dir_all(&temp_dir);
                res?;
                return Ok(());
            }
            let _ = fs::remove_dir_all(&temp_dir);
        }

        let plan = plan_archive_deploy(&archive_files, game_dir);
        if plan.entries.is_empty() && plan.nested.is_empty() {
            return Err(tr!(
                "'{}' enthält keine installierbaren Mod-Dateien (nur Ordner/Dokumentation).",
                "'{}' contains no installable mod files (only folders/documentation).",
                archive.file_name().unwrap_or_default().to_string_lossy()
            ));
        }

        // Same-drive staging inside game_dir so moving files uses instant NTFS rename
        let staging_dir = game_dir.join(format!("{}_{}", STAGING_DIR_PREFIX, depth));
        if staging_dir.exists() {
            let _ = fs::remove_dir_all(&staging_dir);
        }
        if let Err(e) = extract_archive(archive, &staging_dir) {
            let _ = fs::remove_dir_all(&staging_dir);
            return Err(e);
        }

        // Archive that only bundles other archives (e.g. BepInEx pack + mod zip): install those, loader first
        let only_info_files = plan.entries.iter().all(|(_, t)| {
            let l = t.to_lowercase();
            !t.contains('/') && (l.ends_with(".txt") || l.ends_with(".nfo") || l.ends_with(".jpg") || l.ends_with(".png"))
        });
        if !plan.nested.is_empty() && only_info_files {
            let mut nested = plan.nested.clone();
            nested.sort_by_key(|n| {
                let l = n.to_lowercase();
                if l.contains("bepinex") || l.contains("melonloader") || l.contains("loader") { 0 } else { 1 }
            });
            let mut result = Ok(());
            if depth < 2 {
                for n in &nested {
                    let p = staging_dir.join(n);
                    if p.is_file() {
                        if let Err(e) = deploy_archive_to_game_depth(&p, game_dir, game_name, depth + 1) {
                            result = Err(e);
                            break;
                        }
                    }
                }
            } else {
                result = Err(tr!("Zu tief verschachtelte Archive.", "Archives are nested too deeply."));
            }
            let _ = fs::remove_dir_all(&staging_dir);
            return result;
        }

        // Load previous manifest to preserve tracking across reinstalls / updates
        let prev_manifest = read_installed_manifest(game_dir).unwrap_or_default();
        let prev_added_lower: std::collections::HashSet<String> = prev_manifest
            .added_files
            .iter()
            .map(|s| s.to_lowercase())
            .collect();
        let mut added_files = prev_manifest.added_files;
        let mut overwritten_files = prev_manifest.overwritten_files;
        let mut added_seen: std::collections::HashSet<String> = prev_added_lower.clone();
        let mut overwritten_seen: std::collections::HashSet<String> = overwritten_files
            .iter()
            .map(|s| s.to_lowercase())
            .collect();

        let backup_root = game_dir.join(BACKUP_DIR_NAME);
        let mut move_err: Option<String> = None;

        for (src_rel, target_rel) in &plan.entries {
            let src = staging_dir.join(src_rel);
            if !src.is_file() {
                continue;
            }
            let rel_low = target_rel.to_lowercase();
            let dest = game_dir.join(target_rel);
            if !dest.exists() || prev_added_lower.contains(&rel_low) {
                if added_seen.insert(rel_low) {
                    added_files.push(target_rel.clone());
                }
            } else if dest.is_file() {
                // Vanilla game file will be overwritten -> back up original once so uninstall restores it cleanly!
                let backup_file = backup_root.join(target_rel);
                if !backup_file.exists() {
                    if let Some(par) = backup_file.parent() {
                        let _ = fs::create_dir_all(par);
                    }
                    let _ = fs::copy(&dest, &backup_file);
                }
                if overwritten_seen.insert(rel_low) {
                    overwritten_files.push(target_rel.clone());
                }
            }

            if let Some(par) = dest.parent() {
                let _ = fs::create_dir_all(par);
            }
            if dest.is_file() {
                let _ = fs::remove_file(&dest);
            }
            if fs::rename(&src, &dest).is_err() {
                if let Err(e) = fs::copy(&src, &dest) {
                    move_err = Some(format!("{}: {}", target_rel, e));
                    break;
                }
            }
        }
        let outer_targets: std::collections::HashSet<String> =
            plan.entries.iter().map(|(_, t)| t.to_lowercase()).collect();

        added_files.sort();
        added_files.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
        overwritten_files.sort();
        overwritten_files.dedup_by(|a, b| a.eq_ignore_ascii_case(b));

        let now_secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let manifest = InstalledModManifest {
            game_name: game_name.to_string(),
            installed_at: now_secs,
            added_files,
            overwritten_files,
        };
        if let Ok(json) = serde_json::to_string_pretty(&manifest) {
            let _ = fs::write(game_dir.join(MANIFEST_FILE_NAME), json);
        }

        if let Some(e) = move_err {
            let _ = fs::remove_dir_all(&staging_dir);
            return Err(tr!("Fehler beim Verschieben der Mod-Dateien in den Spieleordner: {}", "Failed to move the mod files into the game folder: {}", e));
        }

        // Archives bundled inside the mod archive (e.g. a perf/graphics fix shipped with the mod) are part
        // of the mod -> install them too (after the outer files; manifest is merged by the nested call).
        // Skipped: source-code archives and exact duplicates of what was just installed.
        let mut nested_err = None;
        if depth < 2 {
            for n in &plan.nested {
                let nl = n.to_lowercase();
                let is_source = nl.contains("source") || nl.contains("-src") || nl.contains("_src")
                    || nl.contains("third-party/") || nl.contains("third_party/") || nl.contains("licenses/");
                let p = staging_dir.join(n);
                if is_source || !p.is_file() {
                    continue;
                }
                let inner = get_archive_files_only(&p);
                let inner_plan = plan_archive_deploy(&inner, game_dir);
                let duplicate = !inner_plan.entries.is_empty()
                    && inner_plan.entries.iter().all(|(_, t)| outer_targets.contains(&t.to_lowercase()));
                if duplicate {
                    continue;
                }
                if let Err(e) = deploy_archive_to_game_depth(&p, game_dir, game_name, depth + 1) {
                    nested_err = Some(e);
                    break;
                }
            }
        }
        let _ = fs::remove_dir_all(&staging_dir);
        if let Some(e) = nested_err {
            return Err(e);
        }
        return Ok(());
    }

    // Fallback when 7-Zip listing is unavailable (e.g. 7-Zip not installed -> PowerShell Expand-Archive)
    let (baseline_lower, _) = snapshot_baseline_files(game_dir);
    let staging_dir = game_dir.join(".vrmod_staging_tmp");
    if staging_dir.exists() {
        let _ = fs::remove_dir_all(&staging_dir);
    }
    extract_archive(archive, &staging_dir)?;

    let mut payload_root = staging_dir.clone();
    if let Ok(entries) = fs::read_dir(&staging_dir) {
        let valid_entries: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                let name = p.file_name().unwrap_or_default().to_string_lossy();
                !name.starts_with('.') && name != "Thumbs.db"
            })
            .collect();

        if valid_entries.len() == 1 && valid_entries[0].is_dir() {
            let fname = valid_entries[0]
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            if !is_standard_game_or_mod_root_dir(&fname, game_dir) {
                payload_root = valid_entries[0].clone();
            }
        }
    }

    if let Some(sole_installer) = find_sole_installer_in_dir(&payload_root) {
        let res = run_external_mod_installer(&sole_installer, Some(game_dir), game_name);
        let _ = fs::remove_dir_all(&staging_dir);
        res?;
        return Ok(());
    }

    let move_res = move_dir_contents_same_drive(&payload_root, game_dir);
    let _ = fs::remove_dir_all(&staging_dir);
    move_res.map_err(|e| tr!("Fehler beim Kopieren der Mod-Dateien in den Spieleordner: {}", "Failed to copy the mod files into the game folder: {}", e))?;
    let _ = record_manifest_diff(game_dir, game_name, &baseline_lower);
    Ok(())
}

pub fn check_mod_files_already_present(
    category: &str,
    folder_path: &str,
    steam_path: Option<&str>,
    game_name: &str,
    archive_rel_path: Option<&str>,
) -> bool {
    if category == "UEVR" {
        return crate::uevr::find_roaming_profile_dir(game_name, Path::new(folder_path)).is_some();
    }
    if category == "VRGIN" || category == "UUVR" {
        return false;
    }

    if crate::mods::check_is_mod_installed(category, folder_path, game_name, steam_path) {
        return true;
    }

    let Some(sp) = steam_path else {
        return false;
    };
    let game_dir = Path::new(sp);
    if !game_dir.exists() {
        return false;
    }

    // Also inspect the selected/default mod archive itself: if mod-specific folders or DLL/plugin files
    // from the archive already exist in game_dir (e.g. manually copied earlier), return true so overwrite dialog shows!
    let mod_dir = Path::new(folder_path);
    let mut target_archive: Option<PathBuf> = None;

    if let Some(rel) = archive_rel_path {
        let p = mod_dir.join(rel);
        if p.is_file() {
            let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
            if ext == "zip" || ext == "7z" || ext == "rar" {
                target_archive = Some(p);
            }
        }
    }
    if target_archive.is_none() && mod_dir.exists() {
        if let Ok(entries) = fs::read_dir(mod_dir) {
            for entry in entries.flatten() {
                if entry.path().is_file() {
                    let low = entry.file_name().to_string_lossy().to_lowercase();
                    if low.ends_with(".zip") || low.ends_with(".7z") || low.ends_with(".rar") {
                        target_archive = Some(entry.path());
                        break;
                    }
                }
            }
        }
    }

    if let Some(archive) = target_archive {
        let archive_files = get_archive_files_only(&archive);
        if !archive_files.is_empty() {
            let plan = plan_archive_deploy(&archive_files, game_dir);
            for (_, rel) in &plan.entries {
                let rel_low = rel.to_lowercase();
                let fname = rel_low.rsplit('/').next().unwrap_or(&rel_low);

                // Check distinctive VR/mod files & folders from the archive (skipping generic Unity/system files that exist in vanilla)
                let is_distinctive_mod_path = rel_low.starts_with("bepinex/")
                    || rel_low.starts_with("melonloader/")
                    || rel_low.starts_with("reframework/")
                    || rel_low.contains("vr")
                    || fname == "doorstop_config.ini"
                    || fname == "dinput8.dll"
                    || fname == "dxgi.dll"
                    || fname == "openvr_api.dll"
                    || fname == "openxr_loader.dll"
                    || fname.ends_with(".asi")
                    || (rel_low.starts_with("mods/") && rel.matches('/').count() >= 1);

                if is_distinctive_mod_path && game_dir.join(rel).exists() {
                    return true;
                }
            }
        }
    }

    false
}

pub const PORTABLE_MARKER: &str = ".vrmod_portable.json";

/// Folder inside the mod source folder that holds a portable (outside-the-game) installation.
pub fn portable_install_dir(mod_dir: &Path) -> Option<PathBuf> {
    fs::read_dir(mod_dir).ok()?.flatten().map(|e| e.path()).find(|p| p.join(PORTABLE_MARKER).is_file())
}

/// Package is a self-contained app that the docs say to keep OUTSIDE the game folder
/// (own launcher, no proxy dll / loader / game-relative folder).
fn is_portable_package(archive_files: &[String], game_dir: Option<&Path>, mod_dir: &Path, doc_text: Option<&str>) -> bool {
    // Only for installed games: the package must be judged against the real game folder
    let Some(game_dir) = game_dir else { return false };
    let plan = plan_archive_deploy(archive_files, game_dir);
    // Package ships an exe that exists in the game (e.g. a downgraded GTA5.exe) -> it modifies the game
    let game_exes: std::collections::HashSet<String> = walkdir::WalkDir::new(game_dir)
        .max_depth(4)
        .into_iter()
        .flatten()
        .filter(|e| e.file_type().is_file())
        .map(|e| e.file_name().to_string_lossy().to_lowercase())
        .filter(|n| n.ends_with(".exe"))
        .collect();
    if plan.entries.iter().any(|(_, t)| game_exes.contains(&t.rsplit('/').next().unwrap_or(t).to_lowercase())) {
        return false;
    }
    if plan.entries.is_empty() {
        return false;
    }
    let mut has_launcher = false;
    for (_, t) in &plan.entries {
        let low = t.to_lowercase();
        let (top, rest) = low.split_once('/').map(|(a, b)| (a.to_string(), Some(b.to_string()))).unwrap_or((low.clone(), None));
        if rest.is_some() {
            if game_dir.join(&top).is_dir()
                || top.ends_with("_data")
                || matches!(top.as_str(), "bepinex" | "melonloader" | "reframework")
            {
                return false;
            }
        } else {
            // hook proxies load into the game process -> package belongs into the game
            // (openvr_api / openxr_loader are ordinary dependencies of standalone launchers)
            let is_hook = PROXY_DLLS.contains(&low.as_str()) && low != "openvr_api.dll" && low != "openxr_loader.dll";
            if is_hook || low.ends_with(".asi") || low == "doorstop_config.ini" {
                return false;
            }
            if crate::mods::launcher_name_score(&low, false).is_some() {
                has_launcher = true;
            }
        }
    }
    if !has_launcher {
        return false;
    }
    let mut docs = crate::hints::collect_docs(mod_dir);
    if let Some(t) = doc_text.filter(|t| !t.trim().is_empty()) {
        docs.push(("GitHub README".to_string(), t.to_string()));
    }
    crate::hints::docs_say_portable(&docs)
}

/// Extract a portable package into "<mod folder>/<archive name>/" (never into the game).
fn install_portable(archive: &Path, archive_files: &[String], mod_dir: &Path, game_name: &str) -> Result<String, String> {
    let stem = archive.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "VR".to_string());
    let target = mod_dir.join(stem.trim());
    let plan = plan_archive_deploy(archive_files, &target);
    let staging = mod_dir.join(format!("{}_portable", STAGING_DIR_PREFIX));
    if staging.exists() {
        let _ = fs::remove_dir_all(&staging);
    }
    extract_archive(archive, &staging)?;
    let mut err = None;
    for (src_rel, t) in &plan.entries {
        let src = staging.join(src_rel);
        if !src.is_file() {
            continue;
        }
        let dest = target.join(t);
        if let Some(par) = dest.parent() {
            let _ = fs::create_dir_all(par);
        }
        if dest.is_file() {
            let _ = fs::remove_file(&dest);
        }
        if fs::rename(&src, &dest).is_err() {
            if let Err(e) = fs::copy(&src, &dest) {
                err = Some(format!("{}: {}", t, e));
                break;
            }
        }
    }
    let _ = fs::remove_dir_all(&staging);
    if let Some(e) = err {
        return Err(tr!("Fehler beim Entpacken des Pakets: {}", "Failed to extract the package: {}", e));
    }
    let marker = serde_json::json!({
        "game_name": game_name,
        "archive": archive.file_name().unwrap_or_default().to_string_lossy(),
        "installed_at": SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs(),
    });
    let _ = fs::write(target.join(PORTABLE_MARKER), serde_json::to_string_pretty(&marker).unwrap_or_default());
    Ok(tr!(
        "'{}' laut Anleitung außerhalb des Spielordners eingerichtet: {} (Spieldateien unverändert).",
        "'{}' set up outside the game folder as the instructions say: {} (game files unchanged).",
        archive.file_name().unwrap_or_default().to_string_lossy(),
        target.to_string_lossy()
    ))
}

/// Installs an archive: portable packages into the mod folder, everything else into the game.
fn install_archive(archive: &Path, mod_dir: &Path, game_dir: Option<&Path>, game_name: &str, doc_text: Option<&str>) -> Result<String, String> {
    let files = get_archive_files_only(archive);
    if !files.is_empty() && is_portable_package(&files, game_dir, mod_dir, doc_text) {
        return install_portable(archive, &files, mod_dir, game_name);
    }
    let s_dir = game_dir.ok_or_else(|| {
        tr!("Spiel-Installationsordner wurde nicht gefunden. Mod-Archiv kann nicht automatisch entpackt werden.", "Game install folder not found. The mod archive cannot be extracted automatically.")
    })?;
    deploy_archive_to_game(archive, s_dir, game_name)?;
    Ok(tr!(
        "Mod '{}' erfolgreich in den Spieleordner entpackt ({})!",
        "Mod '{}' extracted into the game folder ({})!",
        archive.file_name().unwrap_or_default().to_string_lossy(),
        s_dir.to_string_lossy()
    ))
}

pub fn install_game_mod(
    game_category: &str,
    folder_path: &str,
    steam_path: Option<&str>,
    game_name: &str,
    archive_rel_path: Option<&str>,
    doc_text: Option<&str>,
) -> Result<String, String> {
    let mod_dir = Path::new(folder_path);

    // Case 1: UEVR Profile -> Deploy to Roaming
    if game_category == "UEVR" {
        let roaming_base = crate::uevr::get_roaming_uevr_dir();
        if !roaming_base.exists() {
            let _ = fs::create_dir_all(&roaming_base);
        }

        // Check if there is an active profile zip
        let mut found_zip = None;
        let mut orig_profile_name = String::new();

        if let Some(rel) = archive_rel_path {
            let custom_p = mod_dir.join(rel);
            if custom_p.exists() && custom_p.is_file() {
                let fname = custom_p.file_name().unwrap_or_default().to_string_lossy().to_string();
                let mut prefix = fname.replace(".zip", "").replace("_Active_Profile", "");
                if let Some(idx) = prefix.find(')') {
                    prefix = prefix[idx + 1..].trim().to_string();
                }
                orig_profile_name = prefix;
                found_zip = Some(custom_p);
            }
        }

        if found_zip.is_none() && mod_dir.exists() {
            if let Ok(entries) = fs::read_dir(mod_dir) {
                let files: Vec<_> = entries.flatten().collect();
            // 1. First priority: look for _Active_Profile.zip (e.g. AdInfinitum-Win64-Shipping_Active_Profile.zip)
            for entry in &files {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.ends_with("_Active_Profile.zip") {
                    orig_profile_name = name.replace("_Active_Profile.zip", "");
                    found_zip = Some(entry.path());
                    break;
                }
            }
            // 2. Second priority: any other .zip with shipping in the name
            if found_zip.is_none() {
                for entry in &files {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if name.ends_with(".zip") && name.to_lowercase().contains("shipping") {
                        orig_profile_name = name.replace(".zip", "");
                        found_zip = Some(entry.path());
                        break;
                    }
                }
            }
            // 3. Third priority: any .zip
            if found_zip.is_none() {
                for entry in &files {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if name.ends_with(".zip") && !name.starts_with('_') {
                        let mut prefix = name.replace(".zip", "");
                        if let Some(idx) = prefix.find(')') {
                            prefix = prefix[idx + 1..].trim().to_string();
                        }
                        orig_profile_name = prefix;
                        found_zip = Some(entry.path());
                        break;
                    }
                }
            }
            }
        }

        if orig_profile_name.is_empty() {
            orig_profile_name = game_name.to_string();
        }

        let target_roaming = roaming_base.join(&orig_profile_name);
        if let Some(zip_path) = found_zip {
            extract_archive(&zip_path, &target_roaming)?;
            return Ok(tr!(
                "UEVR-Profil '{}' erfolgreich nach AppData/Roaming/UnrealVRMod installiert!",
                "UEVR profile '{}' installed to AppData/Roaming/UnrealVRMod!",
                orig_profile_name
            ));
        } else if mod_dir.join("config.txt").exists() {
            if !target_roaming.exists() {
                let _ = fs::create_dir_all(&target_roaming);
            }
            let _ = fs::copy(mod_dir.join("config.txt"), target_roaming.join("config.txt"));
            return Ok(tr!(
                "UEVR-Konfiguration für '{}' nach AppData/Roaming/UnrealVRMod kopiert!",
                "UEVR configuration for '{}' copied to AppData/Roaming/UnrealVRMod!",
                orig_profile_name
            ));
        }

        return Err(tr!("Keine Profil-Dateien im Ordner zum Installieren gefunden.", "No profile files to install found in the folder."));
    }

    // Case 2: Standalone / Praydog / Luke Ross / Unity VR -> Deploy to game directory or run installer
    let steam_dir_opt = steam_path.map(Path::new).filter(|p| p.exists());

    // 2a. If user explicitly selected a specific source file (archive OR installer .exe/.msi)
    if let Some(rel) = archive_rel_path {
        let custom_p = mod_dir.join(rel);
        if custom_p.exists() && custom_p.is_file() {
            let ext = custom_p
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_lowercase();
            if ext == "exe" || ext == "msi" || ext == "bat" || ext == "cmd" {
                return run_external_mod_installer(&custom_p, steam_dir_opt, game_name);
            } else if (ext == "zip" || ext == "7z" || ext == "rar")
                && !crate::mods::is_addon_archive_name(&custom_p.file_name().unwrap_or_default().to_string_lossy().to_lowercase())
            {
                return install_archive(&custom_p, mod_dir, steam_dir_opt, game_name, doc_text);
            }
        }
    }

    // 2b. Look for mod archive (.zip, .7z, .rar) in mod_dir (or 1st-level subdirs)
    // Newest archive first (same default the UI shows as "Aktiv")
    let mut found_archive = None;
    if let Ok(entries) = fs::read_dir(mod_dir) {
        let mut best: Option<(std::time::SystemTime, PathBuf)> = None;
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file() {
                let lower = entry.file_name().to_string_lossy().to_lowercase();
                if (lower.ends_with(".zip") || lower.ends_with(".7z") || lower.ends_with(".rar"))
                    && !crate::mods::is_addon_archive_name(&lower)
                {
                    let mt = entry.metadata().and_then(|m| m.modified()).unwrap_or(UNIX_EPOCH);
                    if best.as_ref().map(|(b, _)| mt > *b).unwrap_or(true) {
                        best = Some((mt, p));
                    }
                }
            }
        }
        found_archive = best.map(|(_, p)| p);
    }
    if found_archive.is_none() {
        if let Ok(entries) = fs::read_dir(mod_dir) {
            'outer_arch: for entry in entries.flatten() {
                if entry.path().is_dir() {
                    if let Ok(subs) = fs::read_dir(entry.path()) {
                        for sub in subs.flatten() {
                            if sub.path().is_file() {
                                let lower = sub.file_name().to_string_lossy().to_lowercase();
                                if (lower.ends_with(".zip") || lower.ends_with(".7z") || lower.ends_with(".rar"))
                                    && !crate::mods::is_addon_archive_name(&lower)
                                {
                                    found_archive = Some(sub.path());
                                    break 'outer_arch;
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    if let Some(archive) = found_archive {
        return install_archive(&archive, mod_dir, steam_dir_opt, game_name, doc_text);
    }

    // 2c. Check if there is an installer / setup / patcher executable in mod_dir (or 1st-level subdirs)
    let mut found_installer: Option<PathBuf> = None;
    let mut fallback_exe: Option<PathBuf> = None;
    let mut candidate_files: Vec<PathBuf> = Vec::new();
    if let Ok(entries) = fs::read_dir(mod_dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file() {
                candidate_files.push(p);
            } else if p.is_dir() {
                if let Ok(subs) = fs::read_dir(&p) {
                    for sub in subs.flatten() {
                        if sub.path().is_file() {
                            candidate_files.push(sub.path());
                        }
                    }
                }
            }
        }
    }

    for p in candidate_files {
        let lower = p
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase();
        if lower.starts_with("unins") || lower.contains("uninstall") {
            continue;
        }
        if lower.ends_with(".msi")
            || (lower.ends_with(".exe")
                && (lower.contains("installer")
                    || lower.contains("install")
                    || lower.contains("setup")
                    || lower.contains("patch")))
            || ((lower.ends_with(".bat") || lower.ends_with(".cmd")) && lower.contains("install"))
        {
            found_installer = Some(p);
            break;
        } else if lower.ends_with(".exe") && fallback_exe.is_none() {
            fallback_exe = Some(p);
        }
    }

    // 2d. Check if there is an uncompressed release folder with mod files (only if not just an installer dir)
    if found_installer.is_none() {
        if let Some(s_dir) = steam_dir_opt {
            if let Ok(entries) = fs::read_dir(mod_dir) {
                for entry in entries.flatten() {
                    if entry.path().is_dir() {
                        let dname = entry.file_name().to_string_lossy().to_lowercase();
                        if dname.contains("release") || dname.contains("vr") || dname.contains("mod") || dname == "bepinex" || dname == "payload" {
                            let (baseline_lower, _) = snapshot_baseline_files(s_dir);
                            copy_dir_all(&entry.path(), s_dir)
                                .map_err(|e| tr!("Fehler beim Kopieren des Mod-Ordners: {}", "Failed to copy the mod folder: {}", e))?;
                            let _ = record_manifest_diff(s_dir, game_name, &baseline_lower);
                            return Ok(tr!(
                                "Mod-Dateien aus '{}' erfolgreich in den Spieleordner kopiert ({})!",
                                "Mod files from '{}' copied into the game folder ({})!",
                                entry.file_name().to_string_lossy(),
                                s_dir.to_string_lossy()
                            ));
                        }
                    }
                }
            }
        }
    }

    if let Some(installer_exe) = found_installer.or(fallback_exe) {
        return run_external_mod_installer(&installer_exe, steam_dir_opt, game_name);
    }

    Err(tr!("Kein Mod-Archiv (.zip, .7z, .rar) oder Installer (.exe) im Mod-Ordner gefunden.", "No mod archive (.zip, .7z, .rar) or installer (.exe) found in the mod folder."))
}

pub fn uninstall_game_mod(
    vr_mods_root: &Path,
    game_category: &str,
    folder_path: &str,
    steam_path: Option<&str>,
    game_name: &str,
) -> Result<String, String> {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    let trash_dir = vr_mods_root.join(r"Trash\07_Uninstalled_Mods").join(format!("{}_{}", crate::mods::normalize_name(game_name), timestamp));

    if game_category == "UEVR" {
        // Move Roaming folder to Trash
        let f_path = Path::new(folder_path);
        if let Some(roaming_dir) = crate::uevr::find_roaming_profile_dir(game_name, f_path) {
            if roaming_dir.exists() {
                if !trash_dir.exists() {
                    let _ = fs::create_dir_all(&trash_dir);
                }
                let target = trash_dir.join("Roaming_UnrealVRMod");
                let _ = move_path_to_trash(&roaming_dir, &target);
                return Ok(tr!("Aktives UEVR-Profil wurde aus Roaming in den Papierkorb verschoben.", "Active UEVR profile moved from Roaming to the Trash."));
            }
        }
        return Ok(tr!("Kein aktives Roaming-Profil gefunden.", "No active Roaming profile found."));
    }

    // Portable installation (package kept outside the game, inside the mod folder)
    let mut portable_msg: Option<String> = None;
    if let Some(pdir) = portable_install_dir(Path::new(folder_path)) {
        let name = pdir.file_name().unwrap_or_default().to_string_lossy().to_string();
        let _ = fs::create_dir_all(&trash_dir);
        if move_path_to_trash(&pdir, &trash_dir.join(&name)).is_ok() {
            portable_msg = Some(tr!("Portable Installation '{}' wurde nach Trash verschoben.", "Portable installation '{}' moved to Trash.", name));
        }
    }

    let sp = match steam_path {
        Some(p) => p,
        None => {
            return portable_msg.ok_or_else(|| tr!("Kein Installationspfad vorhanden.", "No install path available."));
        }
    };
    let s_dir = Path::new(sp);
    if !s_dir.exists() {
        return portable_msg.ok_or_else(|| tr!("Spieleordner existiert nicht.", "Game folder does not exist."));
    }
    if let Some(msg) = portable_msg {
        // nothing of a portable package lives in the game folder
        if read_installed_manifest(s_dir).is_none() {
            return Ok(msg);
        }
    }

    let mut removed_count = 0;
    if !trash_dir.exists() {
        let _ = fs::create_dir_all(&trash_dir);
    }

    // Step 0: The mod's own uninstaller (installed by the mod itself, i.e. tracked in the manifest)
    // knows about backups/registry/shortcuts outside the game folder -> run it first and wait.
    let mut ran_uninstaller: Option<String> = None;
    if let Some(manifest) = read_installed_manifest(s_dir) {
        let candidate = manifest.added_files.iter().find_map(|rel| {
            let name = rel.rsplit('/').next().unwrap_or(rel).to_lowercase();
            let is_uninst = name.starts_with("uninstall") || name.starts_with("unins0") || name.contains("-uninstall") || name.contains("_uninstall");
            let ok_ext = name.ends_with(".cmd") || name.ends_with(".bat") || name.ends_with(".exe");
            let p = s_dir.join(rel);
            (is_uninst && ok_ext && p.is_file()).then_some(p)
        });
        if let Some(uninst) = candidate {
            let dir = uninst.parent().unwrap_or(s_dir).to_path_buf();
            let lower = uninst.to_string_lossy().to_lowercase();
            let finished = if lower.ends_with(".exe") {
                crate::dialog::spawn_executable_with_uac_fallback(&uninst, &dir, None, true).unwrap_or(false)
            } else {
                // visible console on purpose: such scripts may ask questions
                Command::new("cmd.exe")
                    .args(["/c", &uninst.to_string_lossy()])
                    .current_dir(&dir)
                    .status()
                    .is_ok()
            };
            if finished {
                ran_uninstaller = uninst.file_name().map(|n| n.to_string_lossy().to_string());
            }
        }
    }

    // Step 0a: Remove all files tracked in .vrmod_manifest.json and restore overwritten vanilla backups!
    let mut had_manifest = false;
    if let Some(manifest) = read_installed_manifest(s_dir) {
        had_manifest = !manifest.added_files.is_empty() || !manifest.overwritten_files.is_empty();
        let mut parent_dirs_to_check: Vec<PathBuf> = Vec::new();
        for rel in &manifest.added_files {
            let p = s_dir.join(rel);
            if p.exists() && p.is_file() {
                if let Some(par) = p.parent() {
                    if par != s_dir {
                        parent_dirs_to_check.push(par.to_path_buf());
                    }
                }
                let target = trash_dir.join(rel);
                if move_path_to_trash(&p, &target).is_ok() {
                    removed_count += 1;
                }
            }
        }

        // Restore any vanilla game files that were overwritten when installing the mod
        let backup_root = s_dir.join(BACKUP_DIR_NAME);
        for rel in &manifest.overwritten_files {
            let backup_file = backup_root.join(rel);
            let game_file = s_dir.join(rel);
            if backup_file.is_file() {
                if game_file.exists() {
                    let target = trash_dir.join(rel);
                    let _ = move_path_to_trash(&game_file, &target);
                }
                if let Some(par) = game_file.parent() {
                    let _ = fs::create_dir_all(par);
                }
                if fs::rename(&backup_file, &game_file).is_err() {
                    let _ = fs::copy(&backup_file, &game_file);
                    let _ = fs::remove_file(&backup_file);
                }
                removed_count += 1;
            }
        }
        if backup_root.exists() {
            let _ = fs::remove_dir_all(&backup_root);
        }

        // Clean up any empty subdirectories created by the mod (deepest first)
        parent_dirs_to_check.sort_by(|a, b| b.as_os_str().len().cmp(&a.as_os_str().len()));
        parent_dirs_to_check.dedup();
        for mut dir_p in parent_dirs_to_check {
            while dir_p != s_dir && dir_p.starts_with(s_dir) {
                let is_empty = fs::read_dir(&dir_p)
                    .map(|mut it| it.next().is_none())
                    .unwrap_or(false);
                if is_empty {
                    let _ = fs::remove_dir(&dir_p);
                } else {
                    break;
                }
                if let Some(par) = dir_p.parent() {
                    dir_p = par.to_path_buf();
                } else {
                    break;
                }
            }
        }
        let manifest_path = s_dir.join(MANIFEST_FILE_NAME);
        if manifest_path.exists() {
            let _ = fs::remove_file(&manifest_path);
        }
    }

    // Step 0b: If ModTools.ps1 exists in game folder, run Uninstall action to restore backups
    let mod_tools = s_dir.join("ModTools.ps1");
    if mod_tools.exists() {
        let gpath_str = s_dir.to_string_lossy().to_string();
        let _ = create_hidden_command("powershell")
            .args(&[
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
                "ModTools.ps1",
                "-Action",
                "Uninstall",
                "-GamePath",
                &gpath_str,
            ])
            .current_dir(s_dir)
            .output();
    }

    // Names (lowercase) of all files and top-level folders shipped by the mod's archives.
    // Generic names (d3d11.dll, README.md, autoexec.cfg, INSTALL.bat, ...) are only removed
    // when the mod itself ships them — vanilla games contain such files too.
    let mod_dir = Path::new(folder_path);
    let archive_names: std::collections::HashSet<String> = {
        let mut set = std::collections::HashSet::new();
        if let Ok(entries) = fs::read_dir(mod_dir) {
            for entry in entries.flatten() {
                let lower = entry.file_name().to_string_lossy().to_lowercase();
                if (lower.ends_with(".zip") || lower.ends_with(".7z") || lower.ends_with(".rar"))
                    && !crate::mods::is_addon_archive_name(&lower)
                {
                    let files = get_archive_files_only(&entry.path());
                    let plan = plan_archive_deploy(&files, s_dir);
                    for (_, t) in &plan.entries {
                        let rel = t.to_lowercase();
                        if let Some(top) = rel.split('/').next() {
                            set.insert(top.to_string());
                        }
                        if let Some(name) = rel.rsplit('/').next() {
                            set.insert(name.to_string());
                        }
                    }
                }
            }
        }
        set
    };
    let generic_names: std::collections::HashSet<&str> = [
        "d3d11.dll", "d3d12.dll", "x3daudio1_7.dll", "dwmapi.dll", "mono.cecil.dll",
        "autoexec.cfg", "readme.md", "package.json", "install.cmd", "install.bat",
        "uninstall.cmd", "uninstall.bat", "build-info.json", "asset-notes.txt",
        "payload", "source", "third-party",
    ]
    .into_iter()
    .collect();
    let has_doorstop = s_dir.join("doorstop_config.ini").exists() || archive_names.contains("doorstop_config.ini");
    let may_remove = |name: &str| -> bool {
        let l = name.to_lowercase();
        if l == "winhttp.dll" || l == "version.dll" {
            return has_doorstop || archive_names.contains(&l);
        }
        !generic_names.contains(l.as_str()) || archive_names.contains(&l)
    };

    // Step 1: Fallback dynamic archive inspection ONLY when no manifest existed (e.g. manually copied mod)
    // NEVER delete entire vanilla game directories like *_Data, Data, Mods, Binaries, Engine, Content, bin!
    if !had_manifest && mod_dir.exists() {
        let mut found_archive = None;
        if let Ok(entries) = fs::read_dir(mod_dir) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                let lower = name.to_lowercase();
                if lower.ends_with(".zip") || lower.ends_with(".7z") || lower.ends_with(".rar") {
                    found_archive = Some(entry.path());
                    break;
                }
            }
        }

        if let Some(archive) = found_archive {
            let archive_files = get_archive_files_only(&archive);
            if !archive_files.is_empty() {
                let plan = plan_archive_deploy(&archive_files, s_dir);
                let safe_mod_root_dirs = [
                    "bepinex",
                    "melonloader",
                    "reframework",
                    "ipa",
                    "launchervrfiles",
                    "plaguetalevr",
                    "witcher3vr",
                    "amnesiaamfp_vr",
                ];

                for (_, rel) in &plan.entries {
                    let rel = rel.clone();
                    if rel.is_empty() {
                        continue;
                    }

                    let top_item = rel.split('/').next().unwrap_or("");
                    let top_low = top_item.to_lowercase();

                    if !rel.contains('/') {
                        // Root-level file from mod archive (e.g. winhttp.dll, doorstop_config.ini, dxgi.dll)
                        let p = s_dir.join(&rel);
                        if p.is_file() {
                            let target = trash_dir.join(&rel);
                            if move_path_to_trash(&p, &target).is_ok() {
                                removed_count += 1;
                            }
                        }
                    } else if safe_mod_root_dirs.contains(&top_low.as_str()) {
                        let p = s_dir.join(top_item);
                        if p.exists() {
                            let target = trash_dir.join(top_item);
                            if move_path_to_trash(&p, &target).is_ok() {
                                removed_count += 1;
                            }
                        }
                    } else if top_low == "mods" {
                        // Only remove specific VR mod subfolder inside Mods/ (e.g. Mods/7DVR), NEVER Mods/0_TFP_Harmony!
                        let parts: Vec<&str> = rel.split('/').collect();
                        if parts.len() >= 2 && parts[1].to_lowercase().contains("vr") {
                            let mod_sub = Path::new(parts[0]).join(parts[1]);
                            let p = s_dir.join(&mod_sub);
                            if p.exists() {
                                let target = trash_dir.join(&mod_sub);
                                if move_path_to_trash(&p, &target).is_ok() {
                                    removed_count += 1;
                                }
                            }
                        }
                    } else {
                        // Inside game folders (like *_Data/Managed/7DVR Extra DLLs or *_Data/Plugins/x86_64/openxr_loader.dll):
                        // Only remove files/folders that clearly belong to VR/modding so vanilla game files are never harmed!
                        let rel_low = rel.to_lowercase();
                        let fname = rel_low.rsplit('/').next().unwrap_or(&rel_low);
                        if rel_low.contains("vr")
                            || fname == "openxr_loader.dll"
                            || fname == "openvr_api.dll"
                            || fname == "dinput8.dll"
                            || fname == "dxgi.dll"
                            || fname.ends_with(".asi")
                        {
                            let p = s_dir.join(&rel);
                            if p.is_file() {
                                let target = trash_dir.join(&rel);
                                if move_path_to_trash(&p, &target).is_ok() {
                                    removed_count += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // Step 2: Comprehensive file and directory lists across root and standard subdirs
    let files_to_clean = [
        "openvr_api.dll",
        "openvr_api64.dll",
        "openxr_loader.dll",
        "dxgi.dll",
        "dxgi.pdb",
        "dinput8.dll",
        "dinput8.pdb",
        "DishonoredVR.dll",
        "DishonoredVR.ini",
        "DishonoredVR.pdb",
        "DishonoredVR.log",
        "DishonoredVR.prev.log",
        "DVR_grips.txt",
        "DVR_hands.txt",
        "VRGIN.dll",
        "IPA.exe",
        "winhttp.dll",
        "version.dll",
        "d3d11.dll",
        "d3d12.dll",
        "x3daudio1_7.dll",
        "RealVR64.dll",
        "RealVR64.json",
        "ScriptHookV.dll",
        "ScriptHookRDR2.dll",
        "SubmersedVR.dll",
        "Mono.Cecil.dll",
        "LaunchVR.cmd",
        "LaunchVR.bat",
        "StopVR.cmd",
        "StopVR.bat",
        "doorstop_config.ini",
        ".doorstop_version",
        "unityProject.vrmanifest",
        "autoexec.cfg",
        "poppylaunchervr.exe",
        "dishonoredvr-launcher.exe",
        "sclerosis.exe",
        "dwmapi.dll",
        "uninstall_crysisvr.exe",
        "crysisvr.exe",
        "hatvr.dll",
        "hatvr.ini",
        "vk3dvision.exe",
        "fc5vr_launcher.exe",
        "witcher3vrlauncher.exe",
        "INSTALL.cmd",
        "INSTALL.bat",
        "UNINSTALL.cmd",
        "UNINSTALL.bat",
        "LAUNCH-VR.cmd",
        "LAUNCH-VR.bat",
        "ModTools.ps1",
        "package.json",
        "payload-sha256.json",
        "BUILD-INFO.json",
        "ASSET-NOTES.txt",
        "openvr-settings-patch.json",
        "README.md",
        ".vrmod_manifest.json",
    ];

    let dirs_to_clean = [
        "reframework",
        "IPA",
        "PlagueTaleVR",
        "KHARVOX",
        "VRControllerBindings",
        "BepInEx",
        "MelonLoader",
        "LauncherVRFiles",
        // NOTE: "Mods" is never removed as a whole (vanilla content e.g. 7 Days to Die 0_TFP_Harmony);
        // VR subfolders inside Mods/ are handled by the archive-based step above.
        "Witcher3VR",
        "AmnesiaAMFP_VR",
        "Payload",
        "payload",
        "Source",
        "source",
        "THIRD-PARTY",
        "third-party",
    ];

    let mut search_subdirs = vec![
        PathBuf::from(""),
        PathBuf::from("Binaries/Win64"),
        PathBuf::from("Binaries/Win32"),
        PathBuf::from("bin"),
        PathBuf::from("bin/x64"),
        PathBuf::from("bin/Win64"),
        PathBuf::from("x64"),
        PathBuf::from("Content/Paks/~mods"),
    ];
    if let Ok(root_entries) = fs::read_dir(s_dir) {
        for entry in root_entries.flatten() {
            if entry.path().is_dir() {
                let sub_name = entry.file_name().to_string_lossy().to_string();
                let low = sub_name.to_lowercase();
                if low != "engine" && !low.starts_with('.') {
                    search_subdirs.push(PathBuf::from(&sub_name).join("Binaries/Win64"));
                    search_subdirs.push(PathBuf::from(&sub_name).join("Binaries/Win32"));
                    search_subdirs.push(PathBuf::from(&sub_name).join("Content/Paks/~mods"));
                }
            }
        }
    }

    for sub in &search_subdirs {
        let base = s_dir.join(sub);
        for f in &files_to_clean {
            if !may_remove(f) {
                continue;
            }
            let p = base.join(f);
            if p.exists() {
                let target = trash_dir.join(f);
                if move_path_to_trash(&p, &target).is_ok() {
                    removed_count += 1;
                }
            }
        }

        for d in &dirs_to_clean {
            if !may_remove(d) {
                continue;
            }
            let p = base.join(d);
            if p.exists() {
                let target = trash_dir.join(d);
                if move_path_to_trash(&p, &target).is_ok() {
                    removed_count += 1;
                }
            }
        }
    }

    // Step 3: Pattern matching in game directory
    if let Ok(entries) = fs::read_dir(s_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            let lower = name.to_lowercase();

            // Shortcuts (.lnk)
            if lower.ends_with(".lnk") && (lower.contains("vr") || lower.contains("patch & launch")) {
                let target = trash_dir.join(&name);
                if move_path_to_trash(&entry.path(), &target).is_ok() {
                    removed_count += 1;
                }
            }

            // VR launch or uninstall scripts (.cmd / .bat): VR-specific names, or scripts shipped by the mod
            if (lower.ends_with(".cmd") || lower.ends_with(".bat"))
                && ((lower.contains("vr") && !lower.contains("steamvr")) || archive_names.contains(&lower))
            {
                let target = trash_dir.join(&name);
                if move_path_to_trash(&entry.path(), &target).is_ok() {
                    removed_count += 1;
                }
            }

            // VR DLLs, ini, log
            if lower.ends_with("vr.dll") || lower.ends_with("vr.ini") || lower.ends_with("vr.log") {
                let target = trash_dir.join(&name);
                if move_path_to_trash(&entry.path(), &target).is_ok() {
                    removed_count += 1;
                }
            }

            // Unity *_Data/Plugins/openvr_api.dll
            if entry.path().is_dir() && lower.ends_with("_data") {
                let plugin_openvr = entry.path().join("Plugins").join("openvr_api.dll");
                if plugin_openvr.exists() {
                    let target = trash_dir.join(format!("{}_Plugins_openvr_api.dll", name));
                    if move_path_to_trash(&plugin_openvr, &target).is_ok() {
                        removed_count += 1;
                    }
                }
            }
        }
    }

    if let Some(name) = ran_uninstaller {
        Ok(tr!(
            "Mod-eigener Uninstaller '{}' ausgeführt; {} verbliebene Datei(en)/Ordner nach Trash verschoben.",
            "Ran the mod's own uninstaller '{}'; moved {} remaining file(s)/folder(s) to Trash.",
            name, removed_count
        ))
    } else if removed_count > 0 {
        Ok(tr!(
            "{} VR-Mod-Dateien/Ordner wurden aus dem Spielverzeichnis nach Trash verschoben!",
            "Moved {} VR mod files/folders from the game folder to Trash!",
            removed_count
        ))
    } else {
        Ok(tr!("Keine modifizierten VR-Dateien im Hauptverzeichnis des Spiels gefunden.", "No modified VR files found in the game's main folder."))
    }
}

/// Builds a NEW zip from the contents of `source_dir` (never updates an existing archive, so nothing old
/// can survive). Log and crash-dump files are left out: they are not profile data and are often locked
/// while the game runs.
fn build_fresh_profile_zip(source_dir: &Path, output_zip: &Path) -> Result<(), String> {
    if output_zip.exists() {
        fs::remove_file(output_zip).map_err(|e| tr!("Temporäre ZIP konnte nicht entfernt werden: {}", "Could not remove the temporary ZIP: {}", e))?;
    }
    if let Some(seven_zip) = get_7z_path() {
        let source_pattern = format!("{}\\*", source_dir.to_string_lossy());
        let status = create_hidden_command(seven_zip)
            .args([
                "a",
                "-tzip",
                &output_zip.to_string_lossy(),
                &source_pattern,
                "-y",
                "-x!log.txt",
                "-xr!*.dmp",
            ])
            .status()
            .map_err(|e| tr!("Fehler beim Ausführen von 7-Zip: {}", "Failed to run 7-Zip: {}", e))?;
        // exit code 1 = finished with warnings (e.g. one file was locked) - the archive is still valid
        let code = status.code().unwrap_or(-1);
        if (code == 0 || code == 1) && fs::metadata(output_zip).map(|m| m.len() > 22).unwrap_or(false) {
            return Ok(());
        }
        let _ = fs::remove_file(output_zip);
    }

    // Fallback: PowerShell
    let ps_cmd = format!(
        "$i = Get-ChildItem -LiteralPath '{}' -Force | Where-Object {{ $_.Name -ne 'log.txt' -and $_.Extension -ne '.dmp' }}; \
         if (-not $i) {{ exit 3 }}; Compress-Archive -Path $i.FullName -DestinationPath '{}' -Force",
        source_dir.to_string_lossy().replace('\'', "''"),
        output_zip.to_string_lossy().replace('\'', "''")
    );
    let status = create_hidden_command("powershell")
        .args(["-NoProfile", "-Command", &ps_cmd])
        .status()
        .map_err(|e| tr!("PowerShell Zippen fehlgeschlagen: {}", "PowerShell zipping failed: {}", e))?;
    if status.success() && fs::metadata(output_zip).map(|m| m.len() > 22).unwrap_or(false) {
        return Ok(());
    }
    let _ = fs::remove_file(output_zip);
    Err(tr!("Erstellen der ZIP-Datei fehlgeschlagen.", "Failed to create the ZIP file."))
}

/// "Update Source-ZIP": takes the CURRENT profile folder from AppData\Roaming\UnrealVRMod, zips it as
/// "<executable name>.zip" and REPLACES the profile zip in the game's source folder with it.
/// The replaced zip is moved to "<VR Mods>\Trash\09_Replaced_Source_ZIPs" (recoverable).
pub fn update_uevr_source_zip(
    vr_mods_root: &Path,
    folder_path: &str,
    game_name: &str,
) -> Result<String, String> {
    let f_path = Path::new(folder_path);
    let roaming_dir = crate::uevr::find_roaming_profile_dir(game_name, f_path)
        .ok_or_else(|| tr!("Kein aktives UEVR-Profil in AppData/Roaming gefunden.", "No active UEVR profile found in AppData/Roaming."))?;
    if !roaming_dir.is_dir() {
        return Err(tr!("Der AppData-Profilordner existiert nicht.", "The AppData profile folder does not exist."));
    }
    fs::create_dir_all(f_path).map_err(|e| tr!("Spielordner im Mod-Ordner nicht anlegbar: {}", "Could not create the game folder in the mod folder: {}", e))?;

    // The Roaming folder is named after the game's executable -> that is the zip name
    let exe_name = roaming_dir.file_name().unwrap_or_default().to_string_lossy().to_string();
    let final_name = format!("{}.zip", exe_name);
    let final_zip = f_path.join(&final_name);
    let tmp_zip = f_path.join(format!("{}.vrmm_tmp", final_name));

    // 1. Build the new archive next to the old one (the old zip stays intact until the new one is complete)
    build_fresh_profile_zip(&roaming_dir, &tmp_zip)?;
    let new_files = get_archive_files_only(&tmp_zip).len();
    let new_size = fs::metadata(&tmp_zip).map(|m| m.len()).unwrap_or(0);

    // 2. Which zip(s) in the folder are "the" profile zip that gets replaced?
    let folder_norm = crate::mods::normalize_name(&f_path.file_name().unwrap_or_default().to_string_lossy());
    let game_norm = crate::mods::normalize_name(game_name);
    let is_dedicated = !game_norm.is_empty() && (folder_norm == game_norm || folder_norm.contains(&game_norm));
    let zips: Vec<PathBuf> = fs::read_dir(f_path)
        .map(|rd| {
            rd.flatten()
                .map(|e| e.path())
                .filter(|p| p.is_file() && p.extension().map(|x| x.eq_ignore_ascii_case("zip")).unwrap_or(false))
                .collect()
        })
        .unwrap_or_default();
    let mut to_replace: Vec<PathBuf> = zips
        .iter()
        .filter(|p| {
            let stem = p.file_stem().unwrap_or_default().to_string_lossy().to_string();
            let stem = stem.strip_suffix("_Active_Profile").unwrap_or(&stem).to_string();
            stem.eq_ignore_ascii_case(&exe_name)
        })
        .cloned()
        .collect();
    // dedicated game folder with exactly one (differently named) zip: that one is the profile source
    if to_replace.is_empty() && is_dedicated && zips.len() == 1 {
        to_replace.push(zips[0].clone());
    }

    // 3. Move the replaced zip(s) to Trash, then put the new one in place
    let mut replaced = 0usize;
    if !to_replace.is_empty() {
        let ts = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
        let trash_dir = vr_mods_root
            .join(r"Trash\09_Replaced_Source_ZIPs")
            .join(format!("{}_{}", crate::uevr_import::sanitize_folder_name(game_name), ts));
        for old in &to_replace {
            let target = trash_dir.join(old.file_name().unwrap_or_default());
            if let Err(e) = move_path_to_trash(old, &target) {
                let _ = fs::remove_file(&tmp_zip);
                return Err(tr!(
                    "Die vorhandene ZIP '{}' konnte nicht ersetzt werden (geöffnet oder gesperrt?): {}",
                    "Could not replace the existing ZIP '{}' (open or locked?): {}",
                    old.file_name().unwrap_or_default().to_string_lossy(),
                    e
                ));
            }
            replaced += 1;
        }
    }
    fs::rename(&tmp_zip, &final_zip).map_err(|e| tr!("Neue ZIP konnte nicht abgelegt werden: {}", "Could not save the new ZIP: {}", e))?;

    Ok(tr!(
        "Source-ZIP '{}' neu aus AppData erstellt ({} Dateien, {} KB){}.",
        "Source ZIP '{}' rebuilt from AppData ({} files, {} KB){}.",
        final_name,
        new_files,
        (new_size + 1023) / 1024,
        if replaced > 0 { tr!(" – vorherige ZIP liegt im Trash", " – previous ZIP is in the Trash") } else { String::new() }
    ))
}

pub fn export_uevr_profile_as_zip(
    vr_mods_root: &Path,
    folder_path: &str,
    game_name: &str,
) -> Result<String, String> {
    let f_path = Path::new(folder_path);
    let source_dir = if let Some(r_dir) = crate::uevr::find_roaming_profile_dir(game_name, f_path) {
        if r_dir.exists() {
            r_dir
        } else {
            f_path.to_path_buf()
        }
    } else {
        f_path.to_path_buf()
    };

    let export_dir = vr_mods_root.join("Exported_UEVR_Profiles");
    if !export_dir.exists() {
        let _ = fs::create_dir_all(&export_dir);
    }

    let clean_name = crate::mods::normalize_name(game_name);
    let output_zip = export_dir.join(format!("{}_Profile.zip", clean_name));

    create_zip_archive(&source_dir, &output_zip)?;

    Ok(output_zip.to_string_lossy().to_string())
}

pub fn import_uevr_profile_from_zip(
    vr_mods_root: &Path,
    zip_path: &str,
    game_name_opt: Option<&str>,
) -> Result<String, String> {
    let z_path = Path::new(zip_path);
    if !z_path.exists() {
        return Err(tr!("Die angegebene ZIP-Datei existiert nicht.", "The specified ZIP file does not exist."));
    }

    let stem = z_path.file_stem().unwrap_or_default().to_string_lossy().to_string();
    let default_name = stem.replace("_Profile", "").replace("_Active", "");
    let game_name = game_name_opt.unwrap_or(&default_name);

    let target_profile_dir = vr_mods_root.join(r"1_UEVR\Profiles").join(game_name);
    extract_archive(z_path, &target_profile_dir)?;

    let roaming_base = crate::uevr::get_roaming_uevr_dir();
    if !roaming_base.exists() {
        let _ = fs::create_dir_all(&roaming_base);
    }
    let target_roaming = roaming_base.join(game_name);
    let _ = extract_archive(z_path, &target_roaming);

    Ok(tr!(
        "UEVR-Profil für '{}' erfolgreich importiert und in Roaming aktiviert!",
        "UEVR profile for '{}' imported and activated in Roaming!",
        game_name
    ))
}


pub fn delete_mod_entry(
    category: &str,
    folder_path: &str,
    game_name: &str,
) -> Result<String, String> {
    let folder = std::path::PathBuf::from(folder_path);
    if !folder.exists() {
        return Err(tr!("Mod-Ordner existiert nicht.", "Mod folder does not exist."));
    }

    // Safety check: ensure folder_path is inside VR Mods
    let path_str = folder_path.replace('\\', "/").to_lowercase();
    if !path_str.contains("vr mods") {
        return Err(tr!("Ungültiger Pfad außerhalb des VR Mods Verzeichnisses.", "Invalid path outside the VR Mods folder."));
    }

    // If UEVR, also clean up AppData profile if present
    if category == "UEVR" {
        let uevr_dir = crate::uevr::get_roaming_uevr_dir();
        if uevr_dir.exists() {
            if let Ok(entries) = fs::read_dir(&uevr_dir) {
                for entry in entries.flatten() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    let clean_game = game_name.to_lowercase().replace(' ', "");
                    let clean_entry = name.to_lowercase().replace(' ', "");
                    if clean_entry.contains(&clean_game) || clean_game.contains(&clean_entry) {
                        let _ = fs::remove_dir_all(entry.path());
                    }
                }
            }
        }
    }

    // Delete the mod directory
    fs::remove_dir_all(&folder).map_err(|e| tr!("Fehler beim Löschen des Ordners: {}", "Failed to delete the folder: {}", e))?;

    Ok(tr!("Mod-Eintrag '{}' und alle zugehörigen Dateien wurden erfolgreich gelöscht.", "Mod entry '{}' and all its files were deleted.", game_name))
}

pub fn get_delete_preview(
    category: &str,
    folder_path: &str,
    game_name: &str,
    mod_files: Option<Vec<String>>,
    guide_files: Option<Vec<String>>,
    active_profile_path: Option<String>,
) -> Result<crate::models::DeletePreview, String> {
    let source_path = PathBuf::from(folder_path);
    let mut source_files = Vec::new();

    let folder_name = source_path.file_name().unwrap_or_default().to_string_lossy();
    let norm_folder = crate::mods::normalize_name(&folder_name);
    let norm_game = crate::mods::normalize_name(game_name);
    let is_dedicated = !norm_game.is_empty() && (norm_folder == norm_game || norm_folder.contains(&norm_game));

    if is_dedicated && source_path.exists() && source_path.is_dir() {
        // Dedicated directory for this game: include all files in this dedicated folder
        for entry in walkdir::WalkDir::new(&source_path).into_iter().filter_map(|e| e.ok()) {
            if entry.file_type().is_file() {
                if let Ok(rel) = entry.path().strip_prefix(&source_path) {
                    let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
                    source_files.push(crate::models::DeleteFileInfo {
                        relative_path: rel.to_string_lossy().replace('\\', "/"),
                        size_bytes: size,
                    });
                }
            }
        }
    } else if source_path.exists() {
        // Shared directory (e.g. UEVR Profiles, root VR Mods, etc.):
        // ONLY include the specific files belonging to THIS game!
        let mut candidates: Vec<String> = mod_files.unwrap_or_default();
        if let Some(guides) = guide_files {
            candidates.extend(guides);
        }

        if candidates.is_empty() {
            // Fallback: look for files in source_path matching this game's clean name
            if let Ok(entries) = fs::read_dir(&source_path) {
                for entry in entries.flatten() {
                    if entry.file_type().map(|f| f.is_file()).unwrap_or(false) {
                        let fname = entry.file_name().to_string_lossy().to_string();
                        let stem = fname.trim_end_matches(".zip");
                        let clean = crate::mods::clean_game_name_from_zip(stem);
                        let norm = crate::mods::normalize_name(&clean);
                        if norm == norm_game {
                            candidates.push(fname);
                        }
                    }
                }
            }
        }

        for fname in candidates {
            let file_p = source_path.join(&fname);
            if file_p.exists() && file_p.is_file() {
                let size = file_p.metadata().map(|m| m.len()).unwrap_or(0);
                source_files.push(crate::models::DeleteFileInfo {
                    relative_path: fname.replace('\\', "/"),
                    size_bytes: size,
                });
            }
        }
    }

    let mut appdata_folder = None;
    let mut appdata_files = Vec::new();

    if category == "UEVR" {
        let uevr_roaming = crate::uevr::get_roaming_uevr_dir();
        let target_profile_dir: Option<PathBuf> = if let Some(act) = active_profile_path {
            let act_path = PathBuf::from(act);
            if act_path.starts_with(&uevr_roaming) && act_path != uevr_roaming && act_path.exists() && act_path.is_dir() {
                Some(act_path)
            } else {
                crate::uevr::find_roaming_profile_dir(game_name, &source_path)
            }
        } else {
            crate::uevr::find_roaming_profile_dir(game_name, &source_path)
        };

        if let Some(profile_dir) = target_profile_dir {
            if profile_dir.starts_with(&uevr_roaming) && profile_dir != uevr_roaming && profile_dir.exists() && profile_dir.is_dir() {
                let p_str = profile_dir.to_string_lossy().to_string();
                for entry in walkdir::WalkDir::new(&profile_dir).into_iter().filter_map(|e| e.ok()) {
                    if entry.file_type().is_file() {
                        if let Ok(rel) = entry.path().strip_prefix(&profile_dir) {
                            let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
                            appdata_files.push(crate::models::DeleteFileInfo {
                                relative_path: rel.to_string_lossy().replace('\\', "/"),
                                size_bytes: size,
                            });
                        }
                    }
                }
                appdata_folder = Some(p_str);
            }
        }
    }

    Ok(crate::models::DeletePreview {
        source_folder: folder_path.to_string(),
        source_files,
        appdata_folder,
        appdata_files,
    })
}

fn clean_empty_dirs_and_check_empty(root: &Path) {
    if !root.exists() {
        return;
    }
    let root_name = root.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
    // Safety check: Never delete protected or shared parent collection folders
    if root_name == "vr mods"
        || root_name == "1_uevr"
        || root_name == "2_game_mods"
        || root_name == "3_tools_and_launchers"
        || root_name == "uevr profiles"
        || root_name == "profiles"
        || root_name == "unrealvrmod"
        || root_name == "standalone"
        || root_name == "praydog"
        || root_name == "lukeross"
    {
        return;
    }

    let mut has_files = false;
    for entry in walkdir::WalkDir::new(root).into_iter().filter_map(|e| e.ok()) {
        if entry.file_type().is_file() {
            has_files = true;
            break;
        }
    }
    if !has_files {
        let _ = fs::remove_dir_all(root);
    } else {
        for entry in walkdir::WalkDir::new(root)
            .contents_first(true)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if entry.file_type().is_dir() && entry.path() != root {
                let _ = fs::remove_dir(entry.path());
            }
        }
    }
}

pub fn delete_selected_mod_files(
    category: &str,
    source_folder: &str,
    selected_source_files: &[String],
    appdata_folder: Option<&str>,
    selected_appdata_files: &[String],
    game_name: &str,
) -> Result<String, String> {
    let mut deleted_count = 0;

    let src_path = PathBuf::from(source_folder);
    if src_path.exists() {
        let path_str = source_folder.replace('\\', "/").to_lowercase();
        if !path_str.contains("vr mods") {
            return Err(tr!("Ungültiger Pfad außerhalb des VR Mods Verzeichnisses.", "Invalid path outside the VR Mods folder."));
        }

        for rel in selected_source_files {
            if rel.contains("..") {
                continue;
            }
            let target_file = src_path.join(rel);
            if target_file.is_file() {
                if fs::remove_file(&target_file).is_ok() {
                    deleted_count += 1;
                }
            }
        }

        clean_empty_dirs_and_check_empty(&src_path);
    }

    if category == "UEVR" {
        if let Some(appdata_str) = appdata_folder {
            let appdata_path = PathBuf::from(appdata_str);
            let uevr_roaming = crate::uevr::get_roaming_uevr_dir();
            if appdata_path.starts_with(&uevr_roaming) && appdata_path.exists() {
                for rel in selected_appdata_files {
                    if rel.contains("..") {
                        continue;
                    }
                    let target_file = appdata_path.join(rel);
                    if target_file.is_file() {
                        if fs::remove_file(&target_file).is_ok() {
                            deleted_count += 1;
                        }
                    }
                }
                clean_empty_dirs_and_check_empty(&appdata_path);
            }
        }
    }

    Ok(tr!(
        "{} Datei(en) für '{}' wurden erfolgreich gelöscht.",
        "Deleted {} file(s) for '{}'.",
        deleted_count, game_name
    ))
}
