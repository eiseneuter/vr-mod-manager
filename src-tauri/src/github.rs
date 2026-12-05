use crate::models::{GitHubReleaseAsset, GitHubReleaseInfo};
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

static README_CACHE: LazyLock<Mutex<HashMap<String, String>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
static RELEASE_CACHE: LazyLock<Mutex<HashMap<String, GitHubReleaseInfo>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

fn format_asset_size(bytes: u64) -> String {
    if bytes == 0 {
        return "0 B".to_string();
    }
    const KIB: f64 = 1024.0;
    const MIB: f64 = KIB * 1024.0;
    const GIB: f64 = MIB * 1024.0;
    let b = bytes as f64;
    if b >= GIB {
        format!("{:.1} GB", b / GIB)
    } else if b >= MIB {
        format!("{:.1} MB", b / MIB)
    } else if b >= KIB {
        format!("{:.1} KB", b / KIB)
    } else {
        format!("{} B", bytes)
    }
}

fn is_archive_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    lower.ends_with(".zip")
        || lower.ends_with(".7z")
        || lower.ends_with(".rar")
        || lower.ends_with(".pak")
        || lower.ends_with(".msi")
        || lower.ends_with(".exe")
}

fn sanitize_filename(name: &str) -> String {
    let base = name
        .split(&['/', '\\'][..])
        .last()
        .unwrap_or(name)
        .trim();
    let cleaned: String = base
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '|' | '?' | '*' | '\0' => '_',
            _ => c,
        })
        .collect();
    let trimmed = cleaned.trim().trim_matches('.').to_string();
    if trimmed.is_empty() {
        "release_download.zip".to_string()
    } else {
        trimmed
    }
}

fn parse_release_json(json: &Value) -> GitHubReleaseInfo {
    let tag_name = json["tag_name"].as_str().unwrap_or("").to_string();
    let raw_name = json["name"].as_str().unwrap_or("").trim();
    let name = if raw_name.is_empty() {
        tag_name.clone()
    } else {
        raw_name.to_string()
    };
    let body = json["body"].as_str().unwrap_or("").to_string();
    let published_at = json["published_at"].as_str().unwrap_or("").to_string();
    let html_url = json["html_url"].as_str().unwrap_or("").to_string();
    let is_prerelease = json["prerelease"].as_bool().unwrap_or(false);

    let mut assets: Vec<GitHubReleaseAsset> = Vec::new();
    if let Some(arr) = json["assets"].as_array() {
        for asset in arr {
            let Some(dl_url) = asset["browser_download_url"].as_str() else {
                continue;
            };
            let asset_name = asset["name"]
                .as_str()
                .map(|s| s.to_string())
                .unwrap_or_else(|| {
                    dl_url
                        .split('/')
                        .last()
                        .unwrap_or("download.zip")
                        .to_string()
                });
            // Skip debug symbol / checksum sidecars unless they're the only files
            let lower = asset_name.to_lowercase();
            if lower.ends_with(".pdb") || lower.ends_with(".sha256") || lower.ends_with(".sig") || lower.ends_with(".asc") {
                continue;
            }
            let size_bytes = asset["size"].as_u64().unwrap_or(0);
            let updated_at = asset["updated_at"].as_str().unwrap_or(&published_at).to_string();

            assets.push(GitHubReleaseAsset {
                name: asset_name,
                size_bytes,
                size_formatted: format_asset_size(size_bytes),
                download_url: dl_url.to_string(),
                updated_at,
            });
        }
    }

    // Prioritize archive files (.zip, .7z, .rar, .exe) first
    assets.sort_by(|a, b| {
        let a_arch = is_archive_name(&a.name);
        let b_arch = is_archive_name(&b.name);
        b_arch.cmp(&a_arch)
    });

    let download_url = assets
        .iter()
        .find(|a| is_archive_name(&a.name))
        .or_else(|| assets.first())
        .map(|a| a.download_url.clone());

    GitHubReleaseInfo {
        tag_name,
        name,
        body,
        published_at,
        html_url,
        download_url,
        is_prerelease,
        assets,
    }
}

pub async fn fetch_latest_release(repo: &str, force_refresh: bool) -> Result<GitHubReleaseInfo, String> {
    let clean_repo = clean_repo_slug(repo);
    if clean_repo.is_empty() || !clean_repo.contains('/') {
        return Err(tr!("Ungültiges GitHub-Repository", "Invalid GitHub repository"));
    }

    if !force_refresh {
        if let Ok(cache) = RELEASE_CACHE.lock() {
            if let Some(cached) = cache.get(&clean_repo) {
                return Ok(cached.clone());
            }
        }
    }

    let client = reqwest::Client::builder()
        .user_agent("VR-Mod-Manager/1.0")
        .timeout(Duration::from_millis(8000))
        .build()
        .map_err(|e| e.to_string())?;

    let latest_url = format!("https://api.github.com/repos/{}/releases/latest", clean_repo);
    let resp = client
        .get(&latest_url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| format!("GitHub-Verbindungsfehler: {}", e))?;

    let release_json: Value = if resp.status().is_success() {
        resp.json().await.map_err(|e| e.to_string())?
    } else if resp.status().as_u16() == 404 {
        // Fallback: Repository might only publish Pre-Releases (e.g. REFramework nightly)
        let list_url = format!("https://api.github.com/repos/{}/releases?per_page=5", clean_repo);
        let list_resp = client
            .get(&list_url)
            .header("Accept", "application/vnd.github+json")
            .send()
            .await
            .map_err(|e| format!("GitHub-Verbindungsfehler: {}", e))?;

        if list_resp.status().as_u16() == 403 {
            return Err(tr!("GitHub API-Rate-Limit erreicht. Bitte später erneut prüfen.", "GitHub API rate limit reached. Please check again later."));
        }
        if !list_resp.status().is_success() {
            return Err(tr!("Kein veröffentlichtes Release auf GitHub gefunden.", "No published release found on GitHub."));
        }

        let arr: Value = list_resp.json().await.map_err(|e| e.to_string())?;
        let Some(items) = arr.as_array() else {
            return Err(tr!("Kein veröffentlichtes Release auf GitHub gefunden.", "No published release found on GitHub."));
        };
        let Some(first_valid) = items.iter().find(|r| !r["draft"].as_bool().unwrap_or(false)) else {
            return Err(tr!("Kein veröffentlichtes Release auf GitHub gefunden.", "No published release found on GitHub."));
        };
        first_valid.clone()
    } else if resp.status().as_u16() == 403 {
        return Err(tr!("GitHub API-Rate-Limit erreicht. Bitte später erneut prüfen.", "GitHub API rate limit reached. Please check again later."));
    } else {
        return Err(tr!("GitHub API-Fehler (Status {})", "GitHub API error (status {})", resp.status()));
    };

    let info = parse_release_json(&release_json);
    if let Ok(mut cache) = RELEASE_CACHE.lock() {
        cache.insert(clean_repo, info.clone());
    }

    Ok(info)
}

static RELEASE_LIST_CACHE: LazyLock<Mutex<HashMap<String, Vec<GitHubReleaseInfo>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// Fetch the newest `per_page` non-draft releases of a repository (incl. pre-releases).
pub async fn fetch_releases(repo: &str, per_page: u32, force_refresh: bool) -> Result<Vec<GitHubReleaseInfo>, String> {
    let clean_repo = clean_repo_slug(repo);
    if clean_repo.is_empty() || !clean_repo.contains('/') {
        return Err(tr!("Ungültiges GitHub-Repository", "Invalid GitHub repository"));
    }
    let per_page = per_page.clamp(1, 50);
    let cache_key = format!("{}#{}", clean_repo, per_page);

    if !force_refresh {
        if let Ok(cache) = RELEASE_LIST_CACHE.lock() {
            if let Some(cached) = cache.get(&cache_key) {
                return Ok(cached.clone());
            }
        }
    }

    let client = reqwest::Client::builder()
        .user_agent("VR-Mod-Manager/1.0")
        .timeout(Duration::from_millis(10000))
        .build()
        .map_err(|e| e.to_string())?;

    let url = format!("https://api.github.com/repos/{}/releases?per_page={}", clean_repo, per_page);
    let resp = client
        .get(&url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| format!("GitHub-Verbindungsfehler: {}", e))?;

    match resp.status().as_u16() {
        403 | 429 => return Err(tr!("GitHub API-Rate-Limit erreicht. Bitte später erneut prüfen.", "GitHub API rate limit reached. Please check again later.")),
        404 => return Err(tr!("Repository '{}' nicht gefunden.", "Repository '{}' not found.", clean_repo)),
        s if !(200..300).contains(&s) => return Err(tr!("GitHub API-Fehler (Status {})", "GitHub API error (status {})", s)),
        _ => {}
    }

    let arr: Value = resp.json().await.map_err(|e| e.to_string())?;
    let list: Vec<GitHubReleaseInfo> = arr
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter(|r| !r["draft"].as_bool().unwrap_or(false))
                .map(parse_release_json)
                .collect()
        })
        .unwrap_or_default();

    if let Ok(mut cache) = RELEASE_LIST_CACHE.lock() {
        cache.insert(cache_key, list.clone());
    }
    Ok(list)
}

pub async fn download_release_asset(
    download_url: &str,
    file_name: &str,
    tag_name: &str,
    target_dir: &Path,
) -> Result<String, String> {
    let url_trimmed = download_url.trim();
    if !(url_trimmed.starts_with("https://github.com/")
        || url_trimmed.starts_with("https://objects.githubusercontent.com/")
        || url_trimmed.starts_with("https://api.github.com/")
        || url_trimmed.starts_with("https://codeload.github.com/")
        || url_trimmed.starts_with("https://release-assets.githubusercontent.com/"))
    {
        return Err(tr!("Ungültige Download-URL (nur offizielle GitHub-Releases erlaubt).", "Invalid download URL (only official GitHub releases are allowed)."));
    }

    fs::create_dir_all(target_dir)
        .map_err(|e| tr!("Zielordner konnte nicht erstellt werden: {}", "Could not create the target folder: {}", e))?;

    let client = reqwest::Client::builder()
        .user_agent("VR-Mod-Manager/1.0")
        .timeout(Duration::from_secs(300))
        .build()
        .map_err(|e| e.to_string())?;

    let resp = client
        .get(url_trimmed)
        .send()
        .await
        .map_err(|e| tr!("Download fehlgeschlagen: {}", "Download failed: {}", e))?;

    if !resp.status().is_success() {
        return Err(tr!("Download fehlgeschlagen (HTTP {})", "Download failed (HTTP {})", resp.status()));
    }

    let bytes = resp
        .bytes()
        .await
        .map_err(|e| tr!("Fehler beim Empfangen der Datei: {}", "Failed to receive the file: {}", e))?;

    let safe_name = sanitize_filename(file_name);
    let mut final_name = safe_name.clone();
    let candidate = target_dir.join(&safe_name);

    // If a file with the exact same generic name already exists locally with a DIFFERENT size,
    // append the release tag so existing older local archives aren't silently overwritten.
    if candidate.exists() {
        let existing_len = fs::metadata(&candidate).map(|m| m.len()).unwrap_or(0);
        let safe_tag = sanitize_filename(tag_name);
        if existing_len != bytes.len() as u64
            && !tag_name.trim().is_empty()
            && !safe_name.to_lowercase().contains(&safe_tag.to_lowercase())
        {
            if let Some(dot_idx) = safe_name.rfind('.') {
                let (stem, ext) = safe_name.split_at(dot_idx);
                final_name = format!("{}_{}{}", stem, safe_tag, ext);
            } else {
                final_name = format!("{}_{}", safe_name, safe_tag);
            }
        }
    }

    let final_path = target_dir.join(&final_name);
    let temp_path = target_dir.join(format!("{}.part", final_name));

    fs::write(&temp_path, &bytes)
        .map_err(|e| tr!("Datei konnte nicht gespeichert werden: {}", "Could not save the file: {}", e))?;

    if let Err(_) = fs::rename(&temp_path, &final_path) {
        fs::write(&final_path, &bytes)
            .map_err(|e| tr!("Datei konnte nicht gespeichert werden: {}", "Could not save the file: {}", e))?;
        let _ = fs::remove_file(&temp_path);
    }

    Ok(final_name)
}

pub fn clean_repo_slug(raw: &str) -> String {
    let s = raw.trim()
        .trim_start_matches("https://github.com/")
        .trim_start_matches("http://github.com/")
        .trim_start_matches("github.com/");
    let parts: Vec<&str> = s.split('/').filter(|p| !p.is_empty()).collect();
    if parts.len() >= 2 {
        format!("{}/{}", parts[0], parts[1])
    } else {
        s.to_string()
    }
}

pub async fn fetch_readme(repo: &str) -> Result<String, String> {
    let clean_repo = clean_repo_slug(repo);
    if clean_repo.is_empty() {
        return Err(tr!("Ungültiges Repository", "Invalid repository"));
    }

    // Check in-memory cache first
    if let Ok(cache) = README_CACHE.lock() {
        if let Some(cached) = cache.get(&clean_repo) {
            return Ok(cached.clone());
        }
    }

    let client = reqwest::Client::builder()
        .user_agent("VR-Mod-Manager/1.0")
        .timeout(Duration::from_millis(2500))
        .build()
        .map_err(|e| e.to_string())?;

    // 1. Try raw main README.md first (fast, bypasses api.github.com rate limit)
    let raw_main = format!("https://raw.githubusercontent.com/{}/main/README.md", clean_repo);
    if let Ok(resp) = client.get(&raw_main).send().await {
        if resp.status().is_success() {
            if let Ok(text) = resp.text().await {
                if !text.trim().is_empty() {
                    if let Ok(mut cache) = README_CACHE.lock() {
                        cache.insert(clean_repo.clone(), text.clone());
                    }
                    return Ok(text);
                }
            }
        }
    }

    // 2. Try raw master README.md
    let raw_master = format!("https://raw.githubusercontent.com/{}/master/README.md", clean_repo);
    if let Ok(resp) = client.get(&raw_master).send().await {
        if resp.status().is_success() {
            if let Ok(text) = resp.text().await {
                if !text.trim().is_empty() {
                    if let Ok(mut cache) = README_CACHE.lock() {
                        cache.insert(clean_repo.clone(), text.clone());
                    }
                    return Ok(text);
                }
            }
        }
    }

    // 3. Try GitHub API for readme
    let api_url = format!("https://api.github.com/repos/{}/readme", clean_repo);
    if let Ok(resp) = client.get(&api_url)
        .header("Accept", "application/vnd.github.raw")
        .send()
        .await
    {
        if resp.status().is_success() {
            if let Ok(text) = resp.text().await {
                if !text.trim().is_empty() {
                    if let Ok(mut cache) = README_CACHE.lock() {
                        cache.insert(clean_repo.clone(), text.clone());
                    }
                    return Ok(text);
                }
            }
        }
    }

    Err(tr!("Keine Readme für '{}' gefunden", "No readme found for '{}'", clean_repo))
}
