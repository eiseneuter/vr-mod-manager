use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::Mutex;
use crate::models::GameUserMetadata;

static METADATA_LOCK: Mutex<()> = Mutex::new(());

pub fn load_user_metadata(vr_mods_root: &Path) -> HashMap<String, GameUserMetadata> {
    let _guard = METADATA_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let file_path = vr_mods_root.join("vr_user_metadata.json");
    if file_path.exists() {
        if let Ok(data) = fs::read_to_string(&file_path) {
            if let Ok(map) = serde_json::from_str(&data) {
                return map;
            }
        }
    }
    HashMap::new()
}

pub fn save_user_metadata(
    vr_mods_root: &Path,
    game_id: String,
    metadata: GameUserMetadata,
) -> Result<(), String> {
    let _guard = METADATA_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let file_path = vr_mods_root.join("vr_user_metadata.json");
    let mut map: HashMap<String, GameUserMetadata> = if file_path.exists() {
        fs::read_to_string(&file_path)
            .ok()
            .and_then(|d| serde_json::from_str(&d).ok())
            .unwrap_or_default()
    } else {
        HashMap::new()
    };
    map.insert(game_id, metadata);

    let json = serde_json::to_string_pretty(&map).map_err(|e| e.to_string())?;
    fs::write(&file_path, json).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn save_all_user_metadata(
    vr_mods_root: &Path,
    map: &HashMap<String, GameUserMetadata>,
) -> Result<(), String> {
    let _guard = METADATA_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let file_path = vr_mods_root.join("vr_user_metadata.json");
    let json = serde_json::to_string_pretty(map).map_err(|e| e.to_string())?;
    fs::write(&file_path, json).map_err(|e| e.to_string())?;
    Ok(())
}
