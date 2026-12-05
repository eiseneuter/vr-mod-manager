//! Generic knowledge extracted from a mod's own documentation (local text files,
//! readmes inside the mod archives, GitHub README passed in by the frontend):
//! - launch parameters the docs ask for ("add -vrmode openvr to the launch options")
//! - whether the package must be kept OUTSIDE the game folder ("extract to a writable folder outside the game")

use serde::Serialize;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};

const MAX_DOC_BYTES: usize = 256 * 1024;

#[derive(Serialize, Clone, Debug, Default)]
pub struct ModHints {
    /// Launch parameters found in the docs, in order, de-duplicated
    pub launch_args: Vec<String>,
    /// Where they were found (file name / "GitHub README")
    pub launch_args_source: Option<String>,
    /// The doc line they came from
    pub launch_args_excerpt: Option<String>,
}

/// (folder fingerprint, collected docs)
static DOC_CACHE: LazyLock<Mutex<HashMap<PathBuf, (u64, Vec<(String, String)>)>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn folder_fingerprint(dir: &Path) -> u64 {
    let mut acc = 0u64;
    if let Ok(entries) = fs::read_dir(dir) {
        for e in entries.flatten() {
            if let Ok(m) = e.metadata() {
                let t = m
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                acc = acc.wrapping_mul(31).wrapping_add(t ^ m.len());
            }
        }
    }
    acc
}

fn is_doc_name(lower: &str) -> bool {
    let is_text = lower.ends_with(".txt") || lower.ends_with(".md");
    is_text
        && !lower.contains("license")
        && !lower.contains("licence")
        && !lower.contains("third")
        && !lower.contains("notice")
        && !lower.contains("changelog")
        && !lower.contains("commandline") // Rockstar commandline.txt is a payload file, not a doc
}

fn read_text_limited(bytes: &[u8]) -> String {
    let b = &bytes[..bytes.len().min(MAX_DOC_BYTES)];
    String::from_utf8_lossy(b).to_string()
}

fn seven_zip() -> Option<PathBuf> {
    let p = PathBuf::from(r"C:\Program Files\7-Zip\7z.exe");
    p.exists().then_some(p)
}

fn archive_docs(archive: &Path) -> Vec<(String, String)> {
    let Some(sz) = seven_zip() else { return Vec::new() };
    let files = crate::installer::archive_file_list(archive);
    let mut out = Vec::new();
    for f in files.iter().filter(|f| f.matches('/').count() <= 2) {
        let name = f.rsplit('/').next().unwrap_or(f).to_lowercase();
        if !is_doc_name(&name) {
            continue;
        }
        let mut cmd = std::process::Command::new(&sz);
        cmd.args(["e", "-so", &archive.to_string_lossy(), f]);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000);
        }
        if let Ok(o) = cmd.output() {
            if o.status.success() && !o.stdout.is_empty() {
                let src = format!(
                    "{} → {}",
                    archive.file_name().unwrap_or_default().to_string_lossy(),
                    f.rsplit('/').next().unwrap_or(f)
                );
                out.push((src, read_text_limited(&o.stdout)));
            }
        }
        if out.len() >= 8 {
            break;
        }
    }
    out
}

/// Local doc files (depth 2) + readmes inside the mod's (non add-on) archives. Cached per folder state.
pub fn collect_docs(mod_dir: &Path) -> Vec<(String, String)> {
    let fp = folder_fingerprint(mod_dir);
    if let Ok(cache) = DOC_CACHE.lock() {
        if let Some((f, docs)) = cache.get(mod_dir) {
            if *f == fp {
                return docs.clone();
            }
        }
    }

    let mut docs = Vec::new();
    for e in walkdir::WalkDir::new(mod_dir).max_depth(2).into_iter().flatten() {
        if !e.file_type().is_file() {
            continue;
        }
        let lower = e.file_name().to_string_lossy().to_lowercase();
        if is_doc_name(&lower) {
            if let Ok(bytes) = fs::read(e.path()) {
                docs.push((e.file_name().to_string_lossy().to_string(), read_text_limited(&bytes)));
            }
        } else if (lower.ends_with(".zip") || lower.ends_with(".7z") || lower.ends_with(".rar"))
            && !crate::mods::is_addon_archive_name(&lower)
            && e.depth() == 1
        {
            docs.extend(archive_docs(e.path()));
        }
    }

    if let Ok(mut cache) = DOC_CACHE.lock() {
        cache.insert(mod_dir.to_path_buf(), (fp, docs.clone()));
    }
    docs
}

const ARG_TRIGGERS: &[&str] = &[
    "launch option", "launch param", "launch argument", "launch arg", "command line", "commandline",
    "start option", "startoption", "startparameter", "start parameter", "startargument",
];
const ARG_NEGATIVE: &[&str] = &[
    "do not", "don't", "without", "no launch", "not needed", "inject", "~~", "wine", "%command%",
];
/// Values accepted after a flag (besides numbers): runtime / API names
const ARG_VALUES: &[&str] = &[
    "openvr", "openxr", "oculus", "steamvr", "none", "d3d11", "d3d12", "vulkan", "dx11", "dx12",
];

fn tokens_in(line: &str) -> Vec<String> {
    let cleaned: String = line
        .chars()
        .map(|c| if matches!(c, '`' | '"' | '\'' | '(' | ')' | '[' | ']' | ',' | ';' | '*') { ' ' } else { c })
        .collect();
    let words: Vec<&str> = cleaned.split_whitespace().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < words.len() {
        let w = words[i].trim_end_matches(['.', ':']);
        let body = w.trim_start_matches(['-', '+']);
        let dashes = w.len() - body.len();
        let valid_flag = (1..=2).contains(&dashes)
            && body.chars().next().map(|c| c.is_ascii_alphabetic()).unwrap_or(false)
            && body.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'));
        if valid_flag {
            let mut tok = w.to_string();
            if let Some(next) = words.get(i + 1) {
                let n = next.trim_end_matches(['.', ':']);
                let nl = n.to_lowercase();
                let is_value = !n.starts_with('-')
                    && !n.starts_with('+')
                    && (n.chars().all(|c| c.is_ascii_digit()) && !n.is_empty() || ARG_VALUES.contains(&nl.as_str()));
                if is_value {
                    tok = format!("{} {}", w, n);
                    i += 1;
                }
            }
            out.push(tok);
        }
        i += 1;
    }
    out
}

/// Launch parameters the docs ask for, with the line they came from.
pub fn extract_launch_args(text: &str) -> Vec<(String, String)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut found = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let low = line.to_lowercase();
        if !ARG_TRIGGERS.iter().any(|t| low.contains(t)) {
            continue;
        }
        let prev = if i > 0 { lines[i - 1].to_lowercase() } else { String::new() };
        if ARG_NEGATIVE.iter().any(|n| low.contains(n) || prev.contains(n)) {
            continue;
        }
        let mut toks = tokens_in(line);
        let mut excerpt = line.trim().to_string();
        if toks.is_empty() {
            // Args in the following line(s), e.g. a code block below "launch with these options:"
            for next in lines.iter().skip(i + 1).take(3) {
                let t = next.trim();
                if t.is_empty() || t.starts_with("```") && t.len() <= 4 {
                    continue;
                }
                let nt = tokens_in(t);
                if !nt.is_empty() {
                    excerpt = format!("{} {}", excerpt, t);
                    toks = nt;
                }
                break;
            }
        }
        for t in toks {
            found.push((t, excerpt.chars().take(240).collect()));
        }
    }
    found
}

pub fn get_hints(mod_dir: &Path, extra_text: Option<&str>) -> ModHints {
    let mut sources: Vec<(String, String)> = Vec::new();
    if let Some(t) = extra_text.filter(|t| !t.trim().is_empty()) {
        sources.push(("GitHub README".to_string(), t.to_string()));
    }
    sources.extend(collect_docs(mod_dir));

    let mut hints = ModHints::default();
    for (src, text) in &sources {
        for (arg, excerpt) in extract_launch_args(text) {
            let key = arg.to_lowercase();
            if hints.launch_args.iter().any(|a| a.to_lowercase() == key) {
                continue;
            }
            if hints.launch_args_source.is_none() {
                hints.launch_args_source = Some(src.clone());
                hints.launch_args_excerpt = Some(excerpt);
            }
            hints.launch_args.push(arg);
        }
    }
    hints
}

const PORTABLE_PHRASES: &[&str] = &[
    "outside the game", "outside of the game", "outside your game", "writable folder",
    "do not copy", "don't copy", "not into the game", "not in the game folder", "anywhere",
    "separate folder", "keep the extracted folder", "nicht in den spielordner", "eigenen ordner",
];

/// Docs state the package is kept/run outside the game folder.
pub fn docs_say_portable(docs: &[(String, String)]) -> bool {
    docs.iter().any(|(_, t)| {
        let l = t.to_lowercase();
        PORTABLE_PHRASES.iter().any(|p| l.contains(p))
    })
}
