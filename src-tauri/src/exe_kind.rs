//! Generic classification of executables by content (not by file name).
//!
//! Installer / self-extracting packages are recognized via the signatures their
//! packaging tools embed in the PE image (Inno Setup, NSIS, WiX Burn, InstallShield,
//! 7-Zip SFX, Setup Factory, ...). Results are cached per (path, size, mtime) so the
//! periodic live refresh does not re-read files.

use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};

/// Bytes read from the start of the file. Loader stubs + resources (version info,
/// manifest) of all common installer tools live well within this range.
const SCAN_BYTES: usize = 3 * 1024 * 1024;

static CACHE: LazyLock<Mutex<HashMap<PathBuf, (u64, u64, bool)>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn utf16(s: &str) -> Vec<u8> {
    s.encode_utf16().flat_map(|c| c.to_le_bytes()).collect()
}

static SIGNATURES: LazyLock<Vec<Vec<u8>>> = LazyLock::new(|| {
    let ascii = [
        "Inno Setup",
        "InnoSetupLdrWindow",
        "Nullsoft.NSIS",
        "NullsoftInst",
        "NSIS Error",
        ".wixburn",
        "WixBundle",
        "InstallShield",
        "7zS.sfx",
        ";!@Install@!UTF-8!",
        "Setup Factory",
        "Smart Install Maker",
        "Advanced Installer",
        "Ghost Installer",
        "Wise Installation",
    ];
    let wide = ["Inno Setup", "Nullsoft Install System", "InstallShield", "Setup Factory"];
    ascii
        .iter()
        .map(|s| s.as_bytes().to_vec())
        .chain(wide.iter().map(|s| utf16(s)))
        .collect()
});

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty() && hay.windows(needle.len()).any(|w| w == needle)
}

/// Reads a UTF-16 VERSIONINFO string value following `key` (e.g. "FileDescription").
fn version_value(buf: &[u8], key: &str) -> Option<String> {
    let k = utf16(key);
    let pos = buf.windows(k.len()).position(|w| w == k.as_slice())?;
    let mut i = pos + k.len();
    // skip terminator + alignment padding
    while i + 1 < buf.len() && buf[i] == 0 && buf[i + 1] == 0 {
        i += 2;
    }
    let mut units = Vec::new();
    while i + 1 < buf.len() && units.len() < 200 {
        let u = u16::from_le_bytes([buf[i], buf[i + 1]]);
        if u == 0 {
            break;
        }
        units.push(u);
        i += 2;
    }
    let s = String::from_utf16(&units).ok()?;
    if s.chars().all(|c| !c.is_control()) { Some(s) } else { None }
}

/// Custom-built installers (PyInstaller/.NET/Qt) carry no packager signature, but usually
/// identify themselves in their version resource ("MECVR Setup", "...-Setup.exe").
fn version_info_says_installer(buf: &[u8]) -> bool {
    ["FileDescription", "OriginalFilename", "InternalName"].iter().any(|key| {
        version_value(buf, key)
            .map(|v| {
                let l = v.to_lowercase();
                l.contains("setup") || l.contains("installer") || l.contains("install ")
                    || l.ends_with("install") || l.contains("uninstall")
            })
            .unwrap_or(false)
    })
}

fn file_key(path: &Path) -> Option<(u64, u64)> {
    let meta = std::fs::metadata(path).ok()?;
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    Some((meta.len(), mtime))
}

/// True if the executable is a packaged installer / self-extractor (by content).
pub fn is_installer_package(path: &Path) -> bool {
    let is_exe = path
        .extension()
        .map(|e| e.eq_ignore_ascii_case("exe"))
        .unwrap_or(false);
    if !is_exe {
        return false;
    }
    let Some((size, mtime)) = file_key(path) else {
        return false;
    };
    if let Ok(cache) = CACHE.lock() {
        if let Some(&(s, m, res)) = cache.get(path) {
            if s == size && m == mtime {
                return res;
            }
        }
    }

    let mut buf = Vec::with_capacity(SCAN_BYTES.min(size as usize));
    let res = File::open(path)
        .and_then(|f| f.take(SCAN_BYTES as u64).read_to_end(&mut buf))
        .map(|_| {
            SIGNATURES.iter().any(|sig| contains(&buf, sig))
                || version_info_says_installer(&buf)
        })
        .unwrap_or(false);

    if let Ok(mut cache) = CACHE.lock() {
        cache.insert(path.to_path_buf(), (size, mtime, res));
    }
    res
}

/// Name-based check for executables that are never a play launcher.
pub fn is_tool_by_name(lower_name: &str) -> bool {
    lower_name.starts_with("unins")
        || lower_name.contains("uninstall")
        || lower_name.contains("installer")
        || lower_name.starts_with("install")
        || lower_name.contains("_install")
        || lower_name.contains("-install")
        || lower_name.contains(" install")
        || lower_name.contains("setup")
        || lower_name.contains("patcher")
        || lower_name.contains("redist")
        || lower_name.contains("dxsetup")
        || lower_name.contains("crash")
        || lower_name.contains("crs-handler")
        || lower_name.contains("unitycrashhandler")
        || lower_name.starts_with("ipa.exe")
        || lower_name == "uevrinjector.exe"
        // Mod installers / patchers without "setup"/"install" in their name
        || lower_name.contains("raimanager")
        || lower_name.contains("teambeef")
        || lower_name.contains("vigem")
        || lower_name.starts_with("elevate")
        || lower_name.contains("updater")
        || lower_name.starts_with("vcpkg")
        || lower_name.starts_with("fbx2anm")
        || lower_name.contains("modmanager")
}

/// Combined check: name says tool, or content says installer package.
pub fn is_non_launcher(path: &Path) -> bool {
    let lower = path
        .file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    is_tool_by_name(&lower) || is_installer_package(path)
}
