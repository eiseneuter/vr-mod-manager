// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    std::panic::set_hook(Box::new(|info| {
        let msg = format!("CRASH: {}\nBacktrace:\n{:?}", info, std::backtrace::Backtrace::capture());
        let log_path = std::env::var("APPDATA")
            .map(|a| std::path::PathBuf::from(a).join("VRModManager").join("crash.log"))
            .unwrap_or_else(|_| std::env::temp_dir().join("vr_mod_manager_crash.log"));
        if let Some(parent) = log_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(log_path, msg);
    }));

    vr_mod_manager_lib::run()
}
