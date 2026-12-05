use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct SteamGame {
    pub app_id: String,
    pub name: String,
    pub install_dir: String,
    pub full_path: String,
    #[serde(default)]
    pub last_played: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct LauncherInfo {
    pub launcher_type: String, // "Launcher (.exe)", "Script (.bat/.cmd)", "UEVR Injektor", "Direkt (DLL-Hook)"
    pub launcher_path: Option<String>,
    pub launcher_name: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct GameUserMetadata {
    pub rating: u8,               // 0 to 5
    pub motion_controllers: bool, // Motion Controller Support
    pub gamepad: bool,            // Gamepad Support
    pub first_person: bool,       // 1st Person
    pub third_person: bool,       // 3rd Person
    pub favorite: bool,           // Favorit
    #[serde(default)]
    pub six_dof: bool,            // 6DOF
    #[serde(default)]
    pub three_dof: bool,          // 3DOF
    #[serde(default)]
    pub not_owned: bool,          // Explizit nicht lizenziert / zurückgegeben
    #[serde(default)]
    pub hidden: bool,             // Eintrag versteckt / ausgeblendet
    pub comfort: Option<String>,  // e.g. "Bequem", "Mäßig", "Intensiv"
    pub tags: Vec<String>,
    pub user_notes: String,
    pub launch_arguments: String, // Custom launch arguments: e.g. -vrmode openvr
    #[serde(default)]
    pub custom_github_repo: Option<String>, // Custom GitHub repository override
    #[serde(default)]
    pub selected_source_archive: Option<String>, // User-chosen active archive for installation
    #[serde(default)]
    pub last_launched: Option<u64>, // Milliseconds timestamp of last manager launch
    #[serde(default)]
    pub custom_launcher_path: Option<String>, // User-selected custom launcher file path
    #[serde(default)]
    pub disable_launcher: bool, // Explicitly start without launcher ("Ohne Launcher starten")
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct ModFileInfo {
    pub name: String,
    pub relative_path: String,
    pub size_bytes: u64,
    pub size_formatted: String,
    pub modified_timestamp: u64,
    pub is_archive: bool,
    /// Graphics/config add-on (FOV fix, ReShade, Engine.ini ...): listed, never installed automatically
    #[serde(default)]
    pub is_addon: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ModGame {
    pub id: String,
    pub name: String,
    pub category: String, // "Standalone", "UEVR", "Praydog", "LukeRoss", "VRGIN", "UUVR"
    pub folder_path: String,
    pub mod_files: Vec<String>,
    pub guide_files: Vec<String>,
    pub notes: Option<String>,
    pub github_repo: Option<String>,
    pub matched_steam_app_id: Option<String>,
    pub matched_steam_path: Option<String>,
    pub is_installed_on_pc: bool,
    pub is_in_library: bool,
    pub is_mod_installed: bool,
    pub launcher_info: LauncherInfo,
    pub store: String, // "Steam", "Epic", "None"
    pub store_launch_args: Option<String>,
    #[serde(default)]
    pub active_profile_path: Option<String>,
    #[serde(default)]
    pub file_details: Vec<ModFileInfo>,
    #[serde(default)]
    pub last_played_timestamp: Option<u64>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct UevrStatus {
    pub versions: Vec<String>,
    pub active_injector_running: bool,
    pub profiles_count: usize,
    pub easy_injector_path: Option<String>,
    pub latest_injector_path: Option<String>,
    pub latest_injector_version: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct GitHubReleaseAsset {
    pub name: String,
    pub size_bytes: u64,
    pub size_formatted: String,
    pub download_url: String,
    pub updated_at: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct GitHubReleaseInfo {
    pub tag_name: String,
    pub name: String,
    pub body: String,
    pub published_at: String,
    pub html_url: String,
    pub download_url: Option<String>,
    #[serde(default)]
    pub is_prerelease: bool,
    #[serde(default)]
    pub assets: Vec<GitHubReleaseAsset>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct DeleteFileInfo {
    pub relative_path: String,
    pub size_bytes: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct DeletePreview {
    pub source_folder: String,
    pub source_files: Vec<DeleteFileInfo>,
    pub appdata_folder: Option<String>,
    pub appdata_files: Vec<DeleteFileInfo>,
}
