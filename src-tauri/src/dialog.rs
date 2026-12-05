use std::path::{Path, PathBuf};
use windows::core::{PCWSTR, PWSTR};
use windows::Win32::Foundation::{CloseHandle, HWND};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
    COINIT_APARTMENTTHREADED,
};
use windows::Win32::System::Threading::{WaitForSingleObject, INFINITE};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{
    FileOpenDialog, IFileOpenDialog, IShellItem, SHCreateItemFromParsingName, ShellExecuteExW,
    FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, FOS_PATHMUSTEXIST, FOS_PICKFOLDERS, SEE_MASK_DEFAULT,
    SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, SIGDN_FILESYSPATH,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn pwstr_to_string_and_free(pwstr: PWSTR) -> String {
    if pwstr.is_null() {
        return String::new();
    }
    let mut len = 0usize;
    unsafe {
        while *pwstr.0.add(len) != 0 {
            len += 1;
        }
        let slice = std::slice::from_raw_parts(pwstr.0, len);
        let result = String::from_utf16_lossy(slice);
        CoTaskMemFree(Some(pwstr.0 as *const core::ffi::c_void));
        result
    }
}

fn resolve_existing_dir(initial_dir: Option<&str>) -> Option<PathBuf> {
    let raw = initial_dir?.trim();
    if raw.is_empty() {
        return None;
    }
    let p = Path::new(raw);
    if p.is_dir() {
        return Some(p.to_path_buf());
    }
    for ancestor in p.ancestors() {
        if !ancestor.as_os_str().is_empty() && ancestor.is_dir() {
            return Some(ancestor.to_path_buf());
        }
    }
    None
}

pub fn show_folder_picker(
    owner_hwnd: isize,
    title: Option<String>,
    initial_dir: Option<String>,
) -> Result<Option<String>, String> {
    std::thread::spawn(move || unsafe {
        let com_hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let should_uninit = com_hr.is_ok();

        let result = (|| -> Result<Option<String>, String> {
            let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_ALL)
                .map_err(|e| tr!("Windows-Ordnerdialog konnte nicht geöffnet werden: {}", "Could not open the Windows folder dialog: {}", e))?;

            let opts = dialog
                .GetOptions()
                .map_err(|e| tr!("Dialog-Optionen konnten nicht gelesen werden: {}", "Could not read the dialog options: {}", e))?;
            dialog
                .SetOptions(opts | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST)
                .map_err(|e| tr!("Dialog-Optionen konnten nicht gesetzt werden: {}", "Could not set the dialog options: {}", e))?;

            if let Some(ref t) = title {
                if !t.trim().is_empty() {
                    let wide_title = to_wide(t.trim());
                    let _ = dialog.SetTitle(PCWSTR(wide_title.as_ptr()));
                }
            }

            if let Some(dir_path) = resolve_existing_dir(initial_dir.as_deref()) {
                let wide_dir = to_wide(&dir_path.to_string_lossy());
                if let Ok(folder_item) =
                    SHCreateItemFromParsingName::<_, _, IShellItem>(PCWSTR(wide_dir.as_ptr()), None)
                {
                    let _ = dialog.SetFolder(&folder_item);
                }
            }

            let hwnd_opt = if owner_hwnd != 0 {
                Some(HWND(owner_hwnd as *mut core::ffi::c_void))
            } else {
                None
            };

            if dialog.Show(hwnd_opt).is_err() {
                // User cancelled or closed the dialog
                return Ok(None);
            }

            let item: IShellItem = dialog
                .GetResult()
                .map_err(|e| tr!("Auswahl konnte nicht gelesen werden: {}", "Could not read the selection: {}", e))?;
            let pwstr = item
                .GetDisplayName(SIGDN_FILESYSPATH)
                .map_err(|e| tr!("Ordnerpfad konnte nicht gelesen werden: {}", "Could not read the folder path: {}", e))?;

            let chosen = pwstr_to_string_and_free(pwstr);
            if chosen.is_empty() {
                Ok(None)
            } else {
                Ok(Some(chosen))
            }
        })();

        if should_uninit {
            CoUninitialize();
        }
        result
    })
    .join()
    .map_err(|_| tr!("Dialog-Thread unerwartet beendet.", "Dialog thread ended unexpectedly."))?
}

pub fn show_file_picker(
    owner_hwnd: isize,
    title: Option<String>,
    initial_dir: Option<String>,
    filters: Vec<(String, String)>,
) -> Result<Option<String>, String> {
    std::thread::spawn(move || unsafe {
        let com_hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let should_uninit = com_hr.is_ok();

        let result = (|| -> Result<Option<String>, String> {
            let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_ALL)
                .map_err(|e| tr!("Windows-Dateidialog konnte nicht geöffnet werden: {}", "Could not open the Windows file dialog: {}", e))?;

            let opts = dialog
                .GetOptions()
                .map_err(|e| tr!("Dialog-Optionen konnten nicht gelesen werden: {}", "Could not read the dialog options: {}", e))?;
            dialog
                .SetOptions(opts | FOS_FORCEFILESYSTEM | FOS_FILEMUSTEXIST | FOS_PATHMUSTEXIST)
                .map_err(|e| tr!("Dialog-Optionen konnten nicht gesetzt werden: {}", "Could not set the dialog options: {}", e))?;

            if let Some(ref t) = title {
                if !t.trim().is_empty() {
                    let wide_title = to_wide(t.trim());
                    let _ = dialog.SetTitle(PCWSTR(wide_title.as_ptr()));
                }
            }

            if !filters.is_empty() {
                let wide_pairs: Vec<(Vec<u16>, Vec<u16>)> = filters
                    .iter()
                    .map(|(n, s)| (to_wide(n), to_wide(s)))
                    .collect();
                let specs: Vec<COMDLG_FILTERSPEC> = wide_pairs
                    .iter()
                    .map(|(n, s)| COMDLG_FILTERSPEC {
                        pszName: PCWSTR(n.as_ptr()),
                        pszSpec: PCWSTR(s.as_ptr()),
                    })
                    .collect();
                let _ = dialog.SetFileTypes(&specs);
                let _ = dialog.SetFileTypeIndex(1);
            }

            if let Some(dir_path) = resolve_existing_dir(initial_dir.as_deref()) {
                let wide_dir = to_wide(&dir_path.to_string_lossy());
                if let Ok(folder_item) =
                    SHCreateItemFromParsingName::<_, _, IShellItem>(PCWSTR(wide_dir.as_ptr()), None)
                {
                    let _ = dialog.SetFolder(&folder_item);
                }
            }

            let hwnd_opt = if owner_hwnd != 0 {
                Some(HWND(owner_hwnd as *mut core::ffi::c_void))
            } else {
                None
            };

            if dialog.Show(hwnd_opt).is_err() {
                // User cancelled or closed the dialog
                return Ok(None);
            }

            let item: IShellItem = dialog
                .GetResult()
                .map_err(|e| tr!("Auswahl konnte nicht gelesen werden: {}", "Could not read the selection: {}", e))?;
            let pwstr = item
                .GetDisplayName(SIGDN_FILESYSPATH)
                .map_err(|e| tr!("Dateipfad konnte nicht gelesen werden: {}", "Could not read the file path: {}", e))?;

            let chosen = pwstr_to_string_and_free(pwstr);
            if chosen.is_empty() {
                Ok(None)
            } else {
                Ok(Some(chosen))
            }
        })();

        if should_uninit {
            CoUninitialize();
        }
        result
    })
    .join()
    .map_err(|_| tr!("Dialog-Thread unerwartet beendet.", "Dialog thread ended unexpectedly."))?
}

fn wait_for_related_installer_processes(exe_path: &Path) {
    let stem = exe_path
        .file_stem()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if stem.len() < 4 {
        return;
    }

    let mut sys = sysinfo::System::new();
    // Wait up to 30 minutes max if a child installer process with the same stem is still running
    for _ in 0..1800 {
        std::thread::sleep(std::time::Duration::from_millis(500));
        sys.refresh_processes_specifics(sysinfo::ProcessesToUpdate::All, true, sysinfo::ProcessRefreshKind::nothing());
        let still_running = sys.processes().values().any(|proc| {
            let p_name = proc.name().to_string_lossy().to_lowercase();
            let p_stem = p_name.trim_end_matches(".exe");
            p_stem == stem || (stem.len() >= 6 && p_stem.contains(&stem))
        });
        if !still_running {
            break;
        }
    }
}

/// Starts `exe_path` elevated via ShellExecuteExW("runas") — exactly ONE attempt.
/// Returns Ok(true) if started (and finished, if `wait_for_exit`), Ok(false) if the user declined the
/// UAC prompt (ERROR_CANCELLED), Err for real failures. Callers must NOT retry on Ok(false), otherwise
/// the UAC prompt appears a second time.
pub fn shell_execute_runas(
    exe_path: &Path,
    working_dir: &Path,
    clean_args: Option<&str>,
    wait_for_exit: bool,
) -> Result<bool, String> {
        // OS Error 740: ERROR_ELEVATION_REQUIRED -> Use ShellExecuteExW with "runas" verb
        let wide_verb = to_wide("runas");
        let wide_file = to_wide(&exe_path.to_string_lossy());
        let wide_dir = to_wide(&working_dir.to_string_lossy());
        let wide_params = clean_args.map(to_wide);

        let mut sei = SHELLEXECUTEINFOW {
            cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: if wait_for_exit {
                SEE_MASK_NOCLOSEPROCESS
            } else {
                SEE_MASK_DEFAULT
            },
            hwnd: HWND::default(),
            lpVerb: PCWSTR(wide_verb.as_ptr()),
            lpFile: PCWSTR(wide_file.as_ptr()),
            lpParameters: match wide_params {
                Some(ref p) => PCWSTR(p.as_ptr()),
                None => PCWSTR::null(),
            },
            lpDirectory: PCWSTR(wide_dir.as_ptr()),
            nShow: SW_SHOWNORMAL.0,
            ..Default::default()
        };

        let exec_res = unsafe { ShellExecuteExW(&mut sei) };
        if let Err(win_err) = exec_res {
            // HRESULT_FROM_WIN32(ERROR_CANCELLED = 1223) == 0x800704C7
            if win_err.code() == windows::core::HRESULT::from_win32(1223) {
                return Ok(false);
            }
            return Err(tr!(
                "Fehler beim Starten mit Administratorrechten: {}",
                "Failed to start with administrator rights: {}",
                win_err
            ));
        }

        if wait_for_exit {
            let t0 = std::time::Instant::now();
            unsafe {
                if !sei.hProcess.is_invalid() && !sei.hProcess.0.is_null() {
                    WaitForSingleObject(sei.hProcess, INFINITE);
                    let _ = CloseHandle(sei.hProcess);
                }
            }
            if t0.elapsed() < std::time::Duration::from_secs(4) {
                wait_for_related_installer_processes(exe_path);
            }
            std::thread::sleep(std::time::Duration::from_millis(350));
        }

        Ok(true)

}

/// Spawns an executable with `working_dir` and optional `args`.
/// Automatically falls back to Windows `ShellExecuteExW` ("runas") when elevation is required (`os error 740`).
/// Returns `Ok(true)` if started (and finished if `wait_for_exit` is true), `Ok(false)` if UAC was cancelled by user.
pub fn spawn_executable_with_uac_fallback(
    exe_path: &Path,
    working_dir: &Path,
    args: Option<&str>,
    wait_for_exit: bool,
) -> Result<bool, String> {
    let mut cmd = std::process::Command::new(exe_path);
    cmd.current_dir(working_dir);
    let clean_args = args.map(|a| a.trim()).filter(|a| !a.is_empty());
    if let Some(arg_str) = clean_args {
        for part in arg_str.split_whitespace() {
            cmd.arg(part);
        }
    }

    match cmd.spawn() {
        Ok(mut child) => {
            if wait_for_exit {
                let t0 = std::time::Instant::now();
                let _ = child.wait();
                if t0.elapsed() < std::time::Duration::from_secs(4) {
                    wait_for_related_installer_processes(exe_path);
                }
                std::thread::sleep(std::time::Duration::from_millis(350));
            }
            Ok(true)
        }
        Err(e) if e.raw_os_error() == Some(740) => {
            // OS Error 740: ERROR_ELEVATION_REQUIRED -> start elevated ("runas")
            shell_execute_runas(exe_path, working_dir, clean_args, wait_for_exit)
        }
        Err(e) => Err(tr!("Fehler beim Starten der Anwendung: {}", "Failed to start the application: {}", e)),
    }
}
