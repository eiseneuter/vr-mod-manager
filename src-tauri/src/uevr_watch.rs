//! Watcher process: starts the UEVR injector for a game and closes it again when the game has ended.
//!
//! Why a separate process: the injector normally runs elevated (as Administrator). The manager itself is
//! not elevated and Windows does not let it terminate an elevated process, so UEVR windows piled up.
//! The watcher is this same exe started with `--uevr-watch ...` (elevated together with the injector when
//! "Als Admin ausführen" is on). It owns the injector as its child process and can always end it.
//! It also keeps working when the manager window is closed while the game is still running.

use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::time::{Duration, Instant};

pub const HELPER_FLAG: &str = "--uevr-watch";

const POLL: Duration = Duration::from_secs(2);
/// Game must be gone for this many consecutive polls before UEVR is closed (bridges launcher hand-offs).
const MISSING_POLLS_TO_CLOSE: u32 = 3;
/// If the game never shows up after the injector was started, close UEVR after this time.
const NEVER_SEEN_TIMEOUT: Duration = Duration::from_secs(300);
/// Safety net: never watch longer than this.
const MAX_WATCH: Duration = Duration::from_secs(24 * 3600);

fn log_line(msg: &str) {
    let Ok(appdata) = std::env::var("APPDATA") else { return };
    let dir = PathBuf::from(appdata).join("VRModManager");
    let _ = std::fs::create_dir_all(&dir);
    let file = dir.join("uevr_watch.log");
    // keep the log small
    if std::fs::metadata(&file).map(|m| m.len() > 200_000).unwrap_or(false) {
        let _ = std::fs::remove_file(&file);
    }
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&file) {
        let _ = writeln!(f, "[{}] pid {}: {}", ts, std::process::id(), msg);
    }
}

fn norm_path(p: &str) -> String {
    p.to_lowercase().replace('/', "\\").trim_end_matches('\\').to_string()
}

/// True while the game is running: the attach target by exact name, or any program started from the
/// game's install folder (covers launchers handing over to the real game exe).
pub fn game_is_running(sys: &mut sysinfo::System, target_exe: &str, game_dir: Option<&str>) -> bool {
    sys.refresh_processes_specifics(
        sysinfo::ProcessesToUpdate::All,
        true,
        sysinfo::ProcessRefreshKind::nothing().with_exe(sysinfo::UpdateKind::OnlyIfNotSet),
    );
    let target = target_exe.to_lowercase();
    let target_base = target.trim_end_matches(".exe").to_string();
    let dir = game_dir.map(norm_path).filter(|d| d.len() > 3).map(|d| format!("{}\\", d));

    for proc in sys.processes().values() {
        let name = proc.name().to_string_lossy().to_lowercase();
        if name == "uevrinjector.exe" {
            continue;
        }
        if !target_base.is_empty() && (name == target || name.trim_end_matches(".exe") == target_base) {
            return true;
        }
        if let (Some(dir), Some(exe)) = (dir.as_ref(), proc.exe()) {
            // helpers that may outlive the game do not count as "game running"
            if name.contains("crash") || name.contains("report") || name.contains("launcher") {
                continue;
            }
            if norm_path(&exe.to_string_lossy()).starts_with(dir.as_str()) {
                return true;
            }
        }
    }
    false
}

fn end_injector(child: &mut Child, reason: &str) {
    log_line(&format!("closing UEVR injector (pid {}): {}", child.id(), reason));
    let _ = child.kill();
    let _ = child.wait();
}

/// Watches the game and ends the injector `child` once the game is over.
pub fn watch_and_close(mut child: Child, target_exe: &str, game_dir: Option<&str>) {
    watch_and_close_with(&mut child, target_exe, game_dir, POLL, NEVER_SEEN_TIMEOUT)
}

pub fn watch_and_close_with(
    child: &mut Child,
    target_exe: &str,
    game_dir: Option<&str>,
    poll: Duration,
    never_seen_timeout: Duration,
) {
    let mut sys = sysinfo::System::new();
    let start = Instant::now();
    let mut seen = false;
    let mut missing = 0u32;

    loop {
        std::thread::sleep(poll);

        // user closed UEVR himself -> nothing left to do
        if let Ok(Some(_)) = child.try_wait() {
            log_line("injector was closed by the user");
            return;
        }

        if game_is_running(&mut sys, target_exe, game_dir) {
            if !seen {
                log_line("game detected");
            }
            seen = true;
            missing = 0;
        } else if seen {
            missing += 1;
            if missing >= MISSING_POLLS_TO_CLOSE {
                end_injector(child, "game has ended");
                return;
            }
        } else if start.elapsed() > never_seen_timeout {
            end_injector(child, "game never appeared");
            return;
        }

        if start.elapsed() > MAX_WATCH {
            log_line("max watch time reached, leaving UEVR open");
            return;
        }
    }
}

pub fn spawn_injector_child(injector: &Path, target_exe: &str) -> std::io::Result<Child> {
    let mut cmd = Command::new(injector);
    if let Some(parent) = injector.parent() {
        cmd.current_dir(parent);
    }
    if !target_exe.trim().is_empty() {
        let t = if target_exe.to_lowercase().ends_with(".exe") {
            target_exe.to_string()
        } else {
            format!("{}.exe", target_exe)
        };
        cmd.arg(format!("--attach={}", t));
    }
    cmd.spawn()
}

/// Parameter string for starting this exe as watcher (quoted for ShellExecute / CreateProcess).
pub fn helper_params(injector: &Path, target_exe: &str, game_dir: Option<&str>, delay_secs: u64) -> String {
    let q = |s: &str| format!("\"{}\"", s.replace('"', "").trim_end_matches('\\'));
    format!(
        "{} {} {} {} {}",
        HELPER_FLAG,
        q(&injector.to_string_lossy()),
        q(target_exe),
        q(game_dir.unwrap_or("")),
        delay_secs
    )
}

/// If this process was started as watcher: do the job and return the exit code. None = normal app start.
pub fn maybe_run_helper() -> Option<i32> {
    let args: Vec<String> = std::env::args().collect();
    let pos = args.iter().position(|a| a == HELPER_FLAG)?;
    let injector = PathBuf::from(args.get(pos + 1).cloned().unwrap_or_default());
    let target = args.get(pos + 2).cloned().unwrap_or_default();
    let game_dir = args.get(pos + 3).cloned().filter(|s| !s.trim().is_empty());
    let delay: u64 = args.get(pos + 4).and_then(|s| s.parse().ok()).unwrap_or(0).min(600);

    log_line(&format!(
        "watcher start: injector={} target={} game_dir={:?} delay={}s",
        injector.display(),
        target,
        game_dir,
        delay
    ));
    if !injector.is_file() {
        log_line("injector not found");
        return Some(2);
    }

    // give the game time to boot before injecting (same delay the manager used before)
    std::thread::sleep(Duration::from_secs(delay));

    match spawn_injector_child(&injector, &target) {
        Ok(child) => {
            log_line(&format!("injector started (pid {})", child.id()));
            watch_and_close(child, &target, game_dir.as_deref());
            Some(0)
        }
        Err(e) if e.raw_os_error() == Some(740) => {
            // injector demands elevation although "Als Admin ausführen" is off: restart the watcher elevated
            log_line("injector requires elevation -> restarting watcher elevated");
            let exe = std::env::current_exe().ok()?;
            let dir = exe.parent().unwrap_or(Path::new(".")).to_path_buf();
            let params = helper_params(&injector, &target, game_dir.as_deref(), 0);
            match crate::dialog::shell_execute_runas(&exe, &dir, Some(params.as_str()), false) {
                Ok(true) => Some(0),
                _ => Some(4),
            }
        }
        Err(e) => {
            log_line(&format!("could not start injector: {}", e));
            Some(3)
        }
    }
}
