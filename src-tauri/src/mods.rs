use std::io::{Read, Seek, SeekFrom};
#[cfg(windows)]
use std::os::windows::process::CommandExt;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use serde::Deserialize;
use sysinfo::System;
use crate::models::{GameUserMetadata, LauncherInfo, ModGame, ModFileInfo, SteamGame, UevrStatus};
use crate::steam::SteamUserData;

pub fn normalize_name(s: &str) -> String {
    s.to_lowercase()
        .replace(':', "")
        .replace('-', "")
        .replace('_', "")
        .replace('\'', "")
        .replace(' ', "")
        .replace('.', "")
        .replace('™', "")
        .replace('®', "")
}

pub fn get_github_repo_for_game(name: &str) -> Option<String> {
    let n = name.to_lowercase();
    if n.contains("assassin") || n.contains("acunity") {
        Some("farmerarmor/ACUnityVR".to_string())
    } else if (n.contains("far cry") || n.contains("farcry"))
        && !n.chars().any(|c| c.is_ascii_digit())
        && !n.contains("primal")
        && !n.contains("new dawn")
    {
        // Original Far Cry only (Far Cry 5 etc. are different mods)
        Some("Homvr/FarcryVVR_Release".to_string())
    } else if n.contains("mirror's edge") && n.contains("catalyst") {
        Some("sqofer/Mirror-s-Edge-Catalyst-VR".to_string())
    } else if n.contains("mirror's edge") {
        Some("letsgosportsteam/mirrors-edge-vr-mod".to_string())
    } else if n.contains("amnesia") || n.contains("machine for pigs") {
        Some("nvdg-public/amfp-vr".to_string())
    } else if n.contains("call of juarez") {
        Some("rubocopter/call_of_juarez_vr".to_string())
    } else if n.contains("batman") || n.contains("arkham knight") {
        Some("junglejuz/Batman-Arkham-Knight-VR".to_string())
    } else if n.contains("void bastards") {
        Some("umm-software/VoidBastardsVR".to_string())
    } else if n.contains("dying light") {
        Some("Mamfro/dying-light-games-vr".to_string())
    } else if n.contains("dishonored 2") || n.contains("dishonored2") {
        Some("Jarrod1937C/dishonored-2-vr".to_string())
    } else if n.contains("dishonored") {
        Some("VR-Stereo-Hub/Dishonored-VR".to_string())
    } else if n.contains("plague tale") {
        Some("farmerarmor/PlagueTaleInnocenceVR".to_string())
    } else if n.contains("sludge life") {
        Some("segadreamcat/sludgelife1vr".to_string())
    } else if n.contains("rise of the tomb raider") || n.contains("tomb raider") {
        Some("farmerarmor/RiseTombRaiderVR".to_string())
    } else if n.contains("hat in time") {
        Some("calcite105/HatVR".to_string())
    } else if n.contains("brutal legend") {
        Some("nikamigaming-create/BrutalLegendVR".to_string())
    } else if n.contains("argent") || (n.contains("doom") && n.contains("eternal")) {
        // ARGENT = VR mod for DOOM Eternal
        Some("CactusVRStudios/KHARVOX-ARGENT".to_string())
    } else if n.contains("doom 3") || n.contains("bfg") {
        Some("NPi2Loup/DOOM-3-BFG-VR".to_string())
    } else if n.contains("gz3doom") {
        Some("Fishbiter/gz3doom".to_string())
    } else if n.contains("doom") || n.contains("kharvox") {
        // KHARVOX = VR conversion mod for DOOM (2016)
        Some("CactusVRStudios/KHARVOX".to_string())
    } else if n.contains("soma") {
        Some("Bateau01/SOMA-VR".to_string())
    } else if n.contains("witcher 3") || n.contains("witcher3") {
        Some("tig3rmast3r/witcher3-vr".to_string())
    } else if n.contains("rv there yet") {
        Some("minty-fishy/rv-there-yet-vr-mod".to_string())
    } else if n.contains("metro 2033") || n.contains("metro") {
        Some("D-Rey86/Metro2033ReduxVR".to_string())
    } else if n.contains("deus ex") {
        Some("farmerarmor/DeusExHRVR".to_string())
    } else if n.contains("hogwarts") {
        Some("renangto15722-arch/Hogwarts-Legacy-VR-Body-IK-Profile".to_string())
    } else if n.contains("atomic heart") {
        Some("jbusfield/AH_UEVR".to_string())
    } else if n.contains("singularity") {
        Some("letsgosportsteam/singularity-vr-mod".to_string())
    } else if n.contains("shipbreaker") {
        Some("dapoktan/shipbreaker-vr".to_string())
    } else if n.contains("dead island 2") || n.contains("deadisland2") {
        Some("vinionsinho/DeadIsland2VR".to_string())
    } else if n.contains("subnautica") || n.contains("submersed") {
        Some("Okabintaro/SubmersedVR".to_string())
    } else if n.contains("peak") {
        Some("Andrey04o/PeakVR".to_string())
    } else if n.contains("painkiller") {
        Some("FluorescentHallucinogen/painkiller-vr-mod".to_string())
    } else if n.contains("red faction") || n.contains("rfg") || n.contains("alpine faction") {
        Some("LostPhysx/RFG-VR".to_string())
    } else if n.contains("alien isolation") {
        Some("Nibre/MotherVR".to_string())
    } else if n.contains("firewatch") {
        Some("Raicuparta/two-forks-vr".to_string())
    } else if n.contains("gtfo") {
        Some("DSprtn/GTFO_VR_Plugin".to_string())
    } else if n.contains("gunfire reborn") {
        Some("xPrinny/GunfireRebornVRMod".to_string())
    } else if n.contains("left 4 dead") {
        Some("sd805/l4d2vr".to_string())
    } else if n.contains("neon white") {
        Some("Raicuparta/heaven-vr".to_string())
    } else if n.contains("portal 2") {
        Some("Gistix/portal2vr".to_string())
    } else if n.contains("praey for the gods") {
        Some("Raicuparta/colossal-vr".to_string())
    } else if n.contains("resident evil") || n.contains("capcom") || n.contains("re4") || n.contains("re2") || n.contains("re3") || n.contains("re7") || n.contains("re8") || n.contains("monster hunter") {
        Some("praydog/REFramework".to_string())
    } else if n.contains("recvx") || n.contains("code veronica") {
        Some("neto1495mn-sudo/recvx-enhanced-port-pcvr".to_string())
    } else if n.contains("mjolnir") || (n.contains("halo") && n.contains("mcc")) {
        Some("Cesarus85/mjolnir-vr".to_string())
    } else if n.contains("halo") {
        Some("LivingFray/HaloCEVR".to_string())
    } else if n.contains("black mesa") || n.contains("blackmesa") {
        Some("Ashok0/BlackMesa-VR".to_string())
    } else if n.contains("content warning") {
        Some("DaXcess/CWVR".to_string())
    } else if n.contains("lethal company") {
        Some("DaXcess/LCVR".to_string())
    } else if n.contains("valheim") {
        Some("Brandon-T/Valheim-VR-Mod".to_string())
    } else if n.contains("jedi") || n.contains("outcast") {
        Some("Team-Beef-Studios/JKXR".to_string())
    } else if n.contains("gta iv") || n.contains("gta 4") || n.contains("grand theft auto iv") {
        Some("bordplate/GTA4VR".to_string())
    } else if n.contains("gta v") || n.contains("gta 5") || n.contains("grand theft auto v") {
        Some("LukeRoss00/gta5-real-mod".to_string())
    } else if n.contains("vice city") {
        Some("dubrovskiy-yevhen-stakelogic/vice-city-vr".to_string())
    } else if n.contains("scrap mechanic") {
        Some("21Suspect/Scrap-Mechanic-Native-VR".to_string())
    } else if n.contains("vampire hunter") {
        Some("alsdud95920-sys/VHVR-vampire-hunter-VR-mod".to_string())
    } else if n.contains("hitman 2") || n.contains("silent assassin") {
        Some("andreystashev/hitman-2-silent-assassin-vr-showcase".to_string())
    } else if n.contains("aliens versus predator") || n.contains("avp2") {
        Some("Bassquake/Aliens-Versus-Predator-2-VR".to_string())
    } else if n.contains("titanfall") || n.contains("big walk") {
        Some("CircuitLord/CircuitLordVRModInstaller".to_string())
    } else if n.contains("breath of the wild") || n.contains("botw") {
        Some("Crementif/BotW-BetterVR".to_string())
    } else if n.contains("outward") {
        Some("cybensis/OutwardVR".to_string())
    } else if n.contains("kingdom come") || n.contains("kcd") {
        Some("farmerarmor/KCD1VR".to_string())
    } else if n.contains("dark mod") {
        Some("fholger/thedarkmodvr".to_string())
    } else if n.contains("wildlands") || n.contains("ghost recon") {
        Some("Firejumper93/GhostReconWildlandsVR".to_string())
    } else if n.contains("kerbal") {
        Some("FirstPersonKSP/Kerbal-VR".to_string())
    } else if n.contains("sm64") || n.contains("mario 64") {
        Some("fulldivegames/sm64coopdx-VR".to_string())
    } else if n.contains("unturned") {
        Some("GoldenHeartbell/UnturnedVR-mod".to_string())
    } else if n.contains("haven moon") {
        Some("HGWells2001/HavenMoonVR".to_string())
    } else if n.contains("descenders") {
        Some("Holydh/Descenders_VRmod".to_string())
    } else if n.contains("1942") || n.contains("battlefield 1942") {
        Some("JayBiggsGMG/BFVR-Battlefield-1942-VR-Mod".to_string())
    } else if n.contains("call of duty 4") || n.contains("cod4") || n.contains("modern warfare") {
        Some("jplakon/CallOfDuty4_VR".to_string())
    } else if n.contains("white knuckle") {
        Some("kyanite-rock/White_Knuckle_VR".to_string())
    } else if n.contains("bedrock") && n.contains("minecraft") {
        Some("letsgoawaydev/BedrockVRLauncher".to_string())
    } else if n.contains("hellsinger") {
        Some("LivingFray/HellsingerVR".to_string())
    } else if n.contains("daggerfall") {
        Some("LokiusV/Daggerfall-Unity-VR".to_string())
    } else if n.contains("we were here") {
        Some("LokiusV/WeWereInVR".to_string())
    } else if n.contains("nolf") || n.contains("no one lives forever") {
        Some("LukeRoss00/nolf2-real-mod".to_string())
    } else if n.contains("bioshock") {
        Some("mohamad-balouza/bioshock-vr".to_string())
    } else if n.contains("virtua cop") {
        Some("NeuralF/Rea-Virtua-Cop-2-VR".to_string())
    } else if n.contains("trails of cold steel") || n.contains("tocs") {
        Some("petonexus/tocs-vr-releases".to_string())
    } else if n.contains("away") {
        Some("Pk-c/AwayVR".to_string())
    } else if n.contains("tasomachi") {
        Some("Pk-c/TasomachiVR".to_string())
    } else if n.contains("nobeta") {
        Some("Pk-c/WitchNobetaVR".to_string())
    } else if n.contains("mvrh") {
        Some("RaYRoD-TV/MVRH".to_string())
    } else if n.contains("quake 3") || n.contains("quake iii") || n.contains("q3vr") {
        Some("RippeR37/q3vr".to_string())
    } else if n.contains("sin episodes") {
        Some("RototRobot/Sin-Episodes-VR-Port".to_string())
    } else if n.contains("sin gold") {
        Some("RototRobot/SiN-Gold-VR-Port".to_string())
    } else if n.contains("tomb raider legend") {
        Some("RototRobot/Tomb-Raider-Legend-VR-Port".to_string())
    } else if n.contains("world war z") || n.contains("wwz") {
        Some("RyanCraighead/WorldWarVR-Releases".to_string())
    } else if n.contains("flatout 2") || n.contains("flatout2") {
        Some("Saikava/flatout2-vr".to_string())
    } else if n.contains("liar's bar") || n.contains("liars bar") {
        Some("segadreamcat/LiarsBarVR".to_string())
    } else if n.contains("trackmania") {
        Some("SgtBilko76/TrackManiaForeverOpenXR".to_string())
    } else if n.contains("7dfps") || n.contains("receiver") {
        Some("ShadowBrian/7DFPS".to_string())
    } else if n.contains("shipwright") || n.contains("ocarina of time") {
        Some("ShinyWindow/Shipwright-VR".to_string())
    } else if n.contains("watch dogs") || n.contains("watchdogs") {
        Some("Somney/WDVR".to_string())
    } else if n.contains("bendy") {
        Some("StrikeZoneVR-hub/InkVR".to_string())
    } else if n.contains("outlast") {
        Some("StrikeZoneVR-hub/OutlastVR".to_string())
    } else if n.contains("beefraider") || n.contains("openlara") {
        Some("Team-Beef-Studios/BeefRaiderXR".to_string())
    } else if n.contains("binding of isaac") || n.contains("isaac") {
        Some("techslogi/Binding-of-Isaac-VR".to_string())
    } else if n.contains("f.e.a.r.") || n.contains("fear vr") || n == "fear" {
        Some("thefreemike31/fear-vr".to_string())
    } else if n.contains("until dawn") {
        Some("TrevTV/DawnVR".to_string())
    } else if n.contains("thehunter") || n.contains("call of the wild") {
        Some("vaas993/theHunterCotW-VR".to_string())
    } else if n.contains("quake") {
        Some("vittorioromeo/quakevr".to_string())
    } else if n.contains("alba") {
        Some("wouterpleizier/AlbaVR".to_string())
    } else if n.contains("techtonica") {
        Some("Xenira/TechtonicaVR".to_string())
    } else {
        None
    }
}

#[derive(Deserialize, Clone, Debug)]
#[allow(dead_code)]
pub struct StoreDbEntry {
    pub store: String,
    pub id: String,
    pub name: String,
}

static STORE_DB: OnceLock<HashMap<String, StoreDbEntry>> = OnceLock::new();

pub fn get_store_db() -> &'static HashMap<String, StoreDbEntry> {
    STORE_DB.get_or_init(|| {
        let json_str = include_str!("store_db.json");
        serde_json::from_str(json_str).unwrap_or_default()
    })
}

/// Safe "same title, different edition" check used for store matching.
/// Substring matching links unrelated games ("Fe" is inside "Fear & Deception", an empty folder name is
/// inside everything). Here the shorter name must be the START of the longer one, be at least 6 characters,
/// and the remainder may only consist of edition words ("Enhanced Edition", "Redux", "GOTY" ...).
/// Sequels ("... II", "... 2") and demos therefore never match the base game.
pub fn fuzzy_title_match(a: &str, b: &str) -> bool {
    let x = normalize_name(a);
    let y = normalize_name(b);
    if x.is_empty() || y.is_empty() {
        return false;
    }
    if x == y {
        return true;
    }
    let (short, long) = if x.len() <= y.len() { (&x, &y) } else { (&y, &x) };
    if short.len() < 6 || !long.starts_with(short.as_str()) {
        return false;
    }
    const EDITION_WORDS: &[&str] = &[
        "gameoftheyear", "directorscut", "anniversary", "definitive", "remastered", "collection",
        "enhanced", "complete", "ultimate", "standard", "edition", "remaster", "special", "digital",
        "deluxe", "redux", "goty", "gold", "the", "hd",
    ];
    let mut rest: &str = &long[short.len()..];
    'strip: while !rest.is_empty() {
        for w in EDITION_WORDS {
            if rest.starts_with(w) {
                rest = &rest[w.len()..];
                continue 'strip;
            }
        }
        return false;
    }
    true
}

pub fn get_known_store_info(name: &str) -> Option<(String, String)> {
    let db = get_store_db();
    if let Some(entry) = db.get(name) {
        return Some((entry.store.clone(), entry.id.clone()));
    }

    let norm = normalize_name(name);

    // 1. Exact normalized match against key
    for (k, v) in db.iter() {
        if normalize_name(k) == norm {
            return Some((v.store.clone(), v.id.clone()));
        }
    }

    // 2. Exact normalized match against entry's store name
    for (_k, v) in db.iter() {
        if normalize_name(&v.name) == norm {
            return Some((v.store.clone(), v.id.clone()));
        }
    }

    // 3. Same title in another edition (key or official store name). Deterministic: best (longest) key wins.
    let mut best: Option<(&String, &StoreDbEntry)> = None;
    for (k, v) in db.iter() {
        if fuzzy_title_match(name, k) || fuzzy_title_match(name, &v.name) {
            if best.map(|(bk, _)| (k.len(), k) > (bk.len(), bk)).unwrap_or(true) {
                best = Some((k, v));
            }
        }
    }
    if let Some((_, v)) = best {
        return Some((v.store.clone(), v.id.clone()));
    }

    None
}

pub fn get_latest_uevr_injector(vr_mods_root: &Path) -> (Option<PathBuf>, Option<String>) {
    let app_cfg = crate::load_app_config();
    if let Some(custom) = app_cfg.custom_uevr_path {
        let p = PathBuf::from(&custom);
        if p.exists() {
            let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "Custom UEVR".to_string());
            return (Some(p), Some(name));
        }
    }
    let versions_dir = vr_mods_root.join(r"1_UEVR\UEVR versions");
    if let Ok(entries) = fs::read_dir(&versions_dir) {
        let mut candidates = Vec::new();
        for entry in entries.flatten() {
            if entry.path().is_dir() {
                let exe = entry.path().join("UEVRInjector.exe");
                if exe.exists() {
                    let folder_name = entry.file_name().to_string_lossy().to_string();
                    candidates.push((folder_name, exe));
                }
            }
        }
        candidates.sort_by(|a, b| b.0.cmp(&a.0));
        if let Some((name, best_exe)) = candidates.into_iter().next() {
            return (Some(best_exe), Some(name));
        }
    }

    let roaming_exe = crate::uevr::get_roaming_uevr_dir().join("UEVRInjector.exe");
    if roaming_exe.exists() {
        return (Some(roaming_exe), Some("UEVR (Roaming)".to_string()));
    }

    (None, None)
}

fn match_game_to_stores(
    name: &str,
    steam_games: &[SteamGame],
    epic_games: &[SteamGame],
    standalone_games: &[SteamGame],
    steam_user_data: &SteamUserData,
) -> (String, Option<String>, Option<String>, bool, bool, Option<String>) {
    let norm = normalize_name(name);

    // --- PASS 1: Check installed Steam games first ---
    for sg in steam_games {
        let sg_norm = normalize_name(&sg.name);
        let dir_norm = normalize_name(&sg.install_dir);
        if norm == sg_norm || norm == dir_norm {
            let launch_args = steam_user_data.launch_options.get(&sg.app_id).cloned();
            return (
                "Steam".to_string(),
                Some(sg.app_id.clone()),
                Some(sg.full_path.clone()),
                true,
                true,
                launch_args,
            );
        }
    }

    // --- PASS 2: Check installed Epic games ---
    for eg in epic_games {
        if eg.full_path.is_empty() || !std::path::Path::new(&eg.full_path).exists() {
            continue;
        }
        let eg_norm = normalize_name(&eg.name);
        let dir_norm = normalize_name(&eg.install_dir);
        if norm == eg_norm || norm == dir_norm {
            return (
                "Epic".to_string(),
                Some(eg.app_id.clone()),
                Some(eg.full_path.clone()),
                true,
                true,
                None,
            );
        }
    }

    // --- PASS 3: Check owned games in Epic Library (exact & normalized) ---
    for eg in epic_games {
        let eg_norm = normalize_name(&eg.name);
        let dir_norm = normalize_name(&eg.install_dir);
        if norm == eg_norm || norm == dir_norm {
            let is_installed = !eg.full_path.is_empty() && std::path::Path::new(&eg.full_path).exists();
            return (
                "Epic".to_string(),
                Some(eg.app_id.clone()),
                if is_installed { Some(eg.full_path.clone()) } else { None },
                is_installed,
                true, // In library!
                None,
            );
        }
    }

    // --- PASS 4: Check Store DB / Known store mapping ---
    if let Some((store_name, store_id)) = get_known_store_info(name) {
        if store_name == "Steam" {
            // Check if installed on PC with this EXACT AppId
            if let Some(sg) = steam_games.iter().find(|g| g.app_id == store_id) {
                let launch_args = steam_user_data.launch_options.get(&store_id).cloned();
                return (
                    "Steam".to_string(),
                    Some(store_id),
                    Some(sg.full_path.clone()),
                    true,
                    true,
                    launch_args,
                );
            }
            // Check Steam ownership
            let is_steam_owned = steam_user_data.owned_app_ids.contains(&store_id);
            if is_steam_owned {
                let launch_args = steam_user_data.launch_options.get(&store_id).cloned();
                return (
                    "Steam".to_string(),
                    Some(store_id),
                    None,
                    false,
                    true,
                    launch_args,
                );
            }

            // Not owned on Steam! Check if owned on Epic Library before assuming unowned Steam!
            for eg in epic_games {
                if fuzzy_title_match(name, &eg.name) {
                    let is_installed = !eg.full_path.is_empty() && std::path::Path::new(&eg.full_path).exists();
                    return (
                        "Epic".to_string(),
                        Some(eg.app_id.clone()),
                        if is_installed { Some(eg.full_path.clone()) } else { None },
                        is_installed,
                        true,
                        None,
                    );
                }
            }

            let launch_args = steam_user_data.launch_options.get(&store_id).cloned();
            return (
                "Steam".to_string(),
                Some(store_id),
                None,
                false,
                false,
                launch_args,
            );
        } else if store_name == "Epic" {
            if let Some(eg) = epic_games.iter().find(|g| g.app_id == store_id) {
                let is_installed = !eg.full_path.is_empty() && std::path::Path::new(&eg.full_path).exists();
                return (
                    "Epic".to_string(),
                    Some(store_id),
                    if is_installed { Some(eg.full_path.clone()) } else { None },
                    is_installed,
                    true,
                    None,
                );
            }
            return (
                "Epic".to_string(),
                Some(store_id),
                None,
                false,
                true,
                None,
            );
        } else if store_name == "Standalone" {
            for sg in standalone_games {
                let sg_norm = normalize_name(&sg.name);
                let dir_norm = normalize_name(&sg.install_dir);
                if norm == sg_norm
                    || norm == dir_norm
                    || (norm.contains("halo") && (dir_norm.contains("halo") || sg_norm.contains("halo")))
                {
                    return (
                        "Standalone".to_string(),
                        None,
                        Some(sg.full_path.clone()),
                        true,
                        true,
                        None,
                    );
                }
            }
            return (
                "Standalone".to_string(),
                None,
                None,
                false,
                true,
                None,
            );
        }
    }

    // --- PASS 5: Fuzzy match against Steam games ---
    for sg in steam_games {
        if fuzzy_title_match(name, &sg.name) || fuzzy_title_match(name, &sg.install_dir) {
            let launch_args = steam_user_data.launch_options.get(&sg.app_id).cloned();
            return (
                "Steam".to_string(),
                Some(sg.app_id.clone()),
                Some(sg.full_path.clone()),
                true,
                true,
                launch_args,
            );
        }
    }

    // --- PASS 6: Fuzzy match against Epic games (installed or owned in library) ---
    for eg in epic_games {
        if fuzzy_title_match(name, &eg.name) || fuzzy_title_match(name, &eg.install_dir) {
            let is_installed = !eg.full_path.is_empty() && std::path::Path::new(&eg.full_path).exists();
            return (
                "Epic".to_string(),
                Some(eg.app_id.clone()),
                if is_installed { Some(eg.full_path.clone()) } else { None },
                is_installed,
                true,
                None,
            );
        }
    }

    // --- PASS 7: Fuzzy match against Standalone games ---
    for sg in standalone_games {
        let sg_norm = normalize_name(&sg.name);
        let dir_norm = normalize_name(&sg.install_dir);
        if norm == sg_norm
            || norm == dir_norm
            || (norm.contains("halo") && (dir_norm.contains("halo") || sg_norm.contains("halo")))
        {
            return (
                "Standalone".to_string(),
                None,
                Some(sg.full_path.clone()),
                true,
                true,
                None,
            );
        }
    }

    ("None".to_string(), None, None, false, false, None)
}


pub fn clean_game_name_from_zip(zip_name: &str) -> String {
    let mut name = zip_name.trim_end_matches(".zip").trim_end_matches(".7z").trim_end_matches(".rar");
    name = name.trim_end_matches("_Active_Profile");
    name = name.trim_end_matches("-Win64-Shipping");
    name = name.trim_end_matches("_Win64-Shipping");
    name = name.trim_end_matches("-Win64_Shipping");
    name = name.trim_end_matches("_Win64_Shipping");
    name = name.trim_end_matches("-Shipping");
    name = name.trim_end_matches("_Shipping");
    name = name.trim_end_matches("-Win64");
    name = name.trim_end_matches("_Win64");

    if !name.contains(' ') && !name.contains('_') {
        let mut result = String::new();
        let mut prev_is_lower = false;
        for c in name.chars() {
            if c.is_uppercase() && prev_is_lower {
                result.push(' ');
            }
            result.push(c);
            prev_is_lower = c.is_lowercase();
        }
        return result.replace('_', " ").trim().to_string();
    }

    name.replace('_', " ").trim().to_string()
}

fn is_ignored_folder_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    if lower.starts_with('.') || lower.starts_with('_') {
        return true;
    }
    let ignored = [
        "trash",
        "scratch",
        "vr-mod-manager",
        "target",
        "node_modules",
        "exported_uevr_profiles",
        "uevr profiles",
        "uevr_profiles",
        "3_tools_and_launchers",
        "tools_and_launchers",
        "3_tools",
        "tools",
        "dlss swapper",
        "openvr2key",
        "raipal",
        "logs",
        ".git",
        "uevr versions",
        "uevr easy injector",
        "development",
        "build",
        "cmakefiles",
        "unityvrpatcher",
        "vrgin.template-1.1",
        "unity vr (uuvr & vrgin)",
        "oculus touch buttons re mod",
    ];
    if ignored.contains(&lower.as_str()) {
        return true;
    }

    if lower.starts_with("real_mod_by_lukeross")
        || lower.starts_with("real mod by lukeross")
        || lower.starts_with("luke ross real vr mod")
        || lower.starts_with("luke ross patreon")
        || lower.contains("oculus touch button")
    {
        return true;
    }

    if lower.len() >= 10 {
        let b = lower.as_bytes();
        if b[0..4].iter().all(|c| c.is_ascii_digit())
            && b[4] == b'-'
            && b[5..7].iter().all(|c| c.is_ascii_digit())
            && b[7] == b'-'
            && b[8..10].iter().all(|c| c.is_ascii_digit())
        {
            return true;
        }
    }
    false
}

pub fn detect_mod_category(game_name: &str, folder_path: &Path, mod_files: &[String]) -> String {
    let path_lower = folder_path.to_string_lossy().to_lowercase();
    if path_lower.contains(r"\praydog") || path_lower.contains(r"\capcom") || path_lower.contains("reframework") {
        return "Praydog".to_string();
    }
    if path_lower.contains(r"\luke ross") || path_lower.contains(r"\lukeross") || path_lower.contains("real vr") {
        return "Luke Ross".to_string();
    }
    if path_lower.contains(r"\1_uevr") || path_lower.contains(r"\uevr") {
        return "UEVR".to_string();
    }
    if path_lower.contains(r"\standalone") {
        return "Standalone".to_string();
    }

    // Heuristics based on mod files
    for f in mod_files {
        let f_lower = f.to_lowercase();
        if f_lower.ends_with("-win64-shipping.zip") || f_lower.ends_with("shipping.zip") {
            return "UEVR".to_string();
        }
        if f_lower.contains("praydog") || f_lower.contains("reframework") {
            return "Praydog".to_string();
        }
        if f_lower.contains("lukeross") || f_lower.contains("real_mod") {
            return "Luke Ross".to_string();
        }
        if f_lower.contains("vrgin") {
            return "VRGIN".to_string();
        }
        if f_lower.contains("uuvr") {
            return "UUVR".to_string();
        }
    }

    if folder_path.join("config.txt").exists() {
        return "UEVR".to_string();
    }

    let g_lower = game_name.to_lowercase();
    if g_lower.contains("resident evil") || g_lower.contains("monster hunter") || g_lower.contains("devil may cry") {
        return "Praydog".to_string();
    }

    "Standalone".to_string()
}

fn format_file_size(bytes: u64) -> String {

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



/// Names that are never a play launcher (tools, diagnostics, helpers, servers).
fn is_non_launcher_name(lower: &str) -> bool {
    const BAD: &[&str] = &[
        "check", "compat", "collect", "support", "diag", "debug", "test", "probe", "bridge",
        "report", "verify", "repair", "updat", "stop", "config", "setting", "server",
        "dedicated", "_eac", "benchmark", "editor", "readme", "bhaptics", "intro", "unpack",
        "backup", "restore", "remove", "clean", "inject", "splash", "speechserver", "scanner",
        "remap", "switch", "recover",
    ];
    let stem = lower.rsplit_once('.').map(|(s, _)| s).unwrap_or(lower);
    // internal helper processes: *Host.exe, *_xr_host.exe, dvr_dlss_host64.exe (but not "Ghost...")
    let is_host_helper = stem.contains("host") && !stem.contains("ghost");
    crate::exe_kind::is_tool_by_name(lower) || is_host_helper || BAD.iter().any(|b| lower.contains(b))
}

fn is_script_ext(lower: &str) -> bool {
    lower.ends_with(".bat")
        || lower.ends_with(".cmd")
        || lower.ends_with(".ps1")
        || lower.ends_with(".vbs")
        || lower.ends_with(".lnk")
}

/// Name-only launcher score (no file access) — used for archive entries before extraction.
pub(crate) fn launcher_name_score(lower_name: &str, require_vr: bool) -> Option<i32> {
    launcher_score(Path::new(lower_name), require_vr)
}

/// Score a potential VR launcher. None = not a launcher.
/// `require_vr`: inside the game folder only VR-specific starters count (never vanilla 2D launchers).
fn launcher_score(path: &Path, require_vr: bool) -> Option<i32> {
    let lower = path.file_name()?.to_string_lossy().to_lowercase();
    let is_exe = lower.ends_with(".exe");
    let is_script = is_script_ext(&lower);
    if !is_exe && !is_script {
        return None;
    }
    if is_non_launcher_name(&lower) {
        return None;
    }
    let stem = lower.rsplit_once('.').map(|(s, _)| s).unwrap_or(&lower);
    let has_vr = (stem.contains("vr") && !stem.contains("steamvr") && !stem.contains("openvr"))
        || ["argent", "kharvox", "sclerosis", "vk3dvision"].iter().any(|k| stem.contains(k));
    let has_launch = ["launch", "start", "play"].iter().any(|k| stem.contains(k))
        || stem.starts_with("run")
        || stem.ends_with("run");
    let ok = if require_vr { has_vr } else { has_vr || has_launch };
    if !ok {
        return None;
    }
    // Content check last (reads file, cached): custom installers named like launchers
    if is_exe && crate::exe_kind::is_installer_package(path) {
        return None;
    }
    let mut score = 0;
    if has_vr && has_launch {
        score += 100;
    }
    if has_launch {
        score += 40;
    }
    if has_vr {
        score += 30;
    }
    if is_exe {
        score += 10;
    }
    // "xyz_vr_game.exe" next to "xyz_vr.exe": the *_game binary is started by the launcher
    if stem.ends_with("_game") {
        score -= 50;
    }
    Some(score)
}

fn make_launcher_info(path: &Path) -> LauncherInfo {
    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let ltype = if name.to_lowercase().ends_with(".exe") {
        "Launcher (.exe)"
    } else {
        "Script (.bat/.cmd)"
    };
    LauncherInfo {
        launcher_type: ltype.to_string(),
        launcher_path: Some(path.to_string_lossy().to_string()),
        launcher_name: Some(name),
    }
}

fn is_skipped_scan_dir(dir_name: &str) -> bool {
    dir_name.starts_with('.')
        || dir_name.contains("node_modules")
        || dir_name.contains("trash")
        || matches!(
            dir_name,
            "data" | "engine" | "content" | "paks" | "dlc" | "sound" | "music" | "audio" | "video"
                | "movies" | "textures" | "maps" | "shaders" | "saved" | "streamingassets"
                | "localization" | "source" | "src" | "build" | "local" | "third-party"
                | "tools" | "redist" | "_commonredist" | "realrepo" | "dotnet" | "game scanner"
                | "backups" | "display-backups"
        )
}

/// Breadth-first (level by level) launcher search. Stops at the first level that contains
/// any candidate and returns the best-scored candidate of that level — same cost as the
/// previous first-hit search, but a diagnostic script no longer beats the real launcher.
fn scan_for_launcher_in_dir(dir: &Path, max_depth: usize, require_vr_keyword: bool) -> Option<LauncherInfo> {
    if max_depth == 0 || !dir.exists() {
        return None;
    }
    let mut level: Vec<PathBuf> = vec![dir.to_path_buf()];
    for _ in 0..max_depth {
        let mut best: Option<(i32, PathBuf)> = None;
        let mut next: Vec<PathBuf> = Vec::new();
        for d in &level {
            let Ok(entries) = fs::read_dir(d) else { continue };
            for entry in entries.flatten() {
                let path = entry.path();
                let Ok(ft) = entry.file_type() else { continue };
                if ft.is_file() {
                    if let Some(score) = launcher_score(&path, require_vr_keyword) {
                        if best.as_ref().map(|(s, _)| score > *s).unwrap_or(true) {
                            best = Some((score, path));
                        }
                    }
                } else if ft.is_dir() {
                    let dn = entry.file_name().to_string_lossy().to_lowercase();
                    if !is_skipped_scan_dir(&dn) {
                        next.push(path);
                    }
                }
            }
        }
        if let Some((_, p)) = best {
            return Some(make_launcher_info(&p));
        }
        if next.is_empty() {
            break;
        }
        next.sort();
        level = next;
    }
    None
}

fn find_launcher_from_manifest(game_dir: &Path) -> Option<LauncherInfo> {
    let manifest = crate::installer::read_installed_manifest(game_dir)?;
    let mut best: Option<(i32, PathBuf)> = None;

    for rel in &manifest.added_files {
        let full = game_dir.join(rel);
        let Some(score) = launcher_score(&full, false) else { continue };
        if !full.is_file() {
            continue;
        }
        let depth = rel.matches(&['/', '\\'][..]).count() as i32;
        let score = score - depth * 5;
        if best.as_ref().map(|(s, _)| score > *s).unwrap_or(true) {
            best = Some((score, full));
        }
    }
    best.map(|(_, p)| make_launcher_info(&p))
}

pub fn detect_launcher(
    mod_folder: &Path,
    steam_folder: Option<&Path>,
    category: &str,
    vr_mods_root: &Path,
    is_installed: bool,
    is_mod_installed: bool,
) -> LauncherInfo {
    // UEVR games always use the UEVR Injector
    if category == "UEVR" {
        let (latest_injector, version_name) = get_latest_uevr_injector(vr_mods_root);
        let existing_injector = latest_injector.filter(|p| p.exists());
        return LauncherInfo {
            launcher_type: "UEVR Injektor".to_string(),
            launcher_path: existing_injector.as_ref().map(|p| p.to_string_lossy().to_string()),
            launcher_name: if existing_injector.is_some() {
                version_name.or_else(|| Some("UEVR Nightly".to_string()))
            } else {
                None
            },
        };
    }

    // For VRGIN and UUVR, or when the game / VR mod is not currently installed,
    // there is no active external VR launcher executable in the game directory!
    if category == "VRGIN" || category == "UUVR" || !is_installed || !is_mod_installed {
        return LauncherInfo {
            launcher_type: "Direkt".to_string(),
            launcher_path: None,
            launcher_name: None,
        };
    }

    // 0. Portable installation (kept outside the game) -> its own launcher
    if let Some(pdir) = crate::installer::portable_install_dir(mod_folder) {
        if let Some(info) = scan_for_launcher_in_dir(&pdir, 3, false) {
            return info;
        }
    }

    // 1. Check files recorded in .vrmod_manifest.json inside the game directory first!
    //    This immediately catches any launcher (.exe/.bat/.cmd) placed by an external installer (e.g. PoppyLauncherVR.exe).
    if let Some(s_folder) = steam_folder {
        if s_folder.exists() {
            if let Some(info) = find_launcher_from_manifest(s_folder) {
                return info;
            }
            // Depth 5 reaches <GameRoot>/<ProjectName>/Binaries/Win64/<Launcher>.exe in Unreal Engine 4/5 games!
            if let Some(info) = scan_for_launcher_in_dir(s_folder, 5, true) {
                return info;
            }
        }
    }

    // 2. Check Mod source folder only for standalone VR launcher executables/scripts that actually exist (not installers or DLLs!)
    if mod_folder.exists() {
        if let Some(info) = scan_for_launcher_in_dir(mod_folder, 2, false) {
            return info;
        }
    }

    // 3. No separate VR launcher executable -> game starts directly (DLL hooks like dinput8.dll/dxgi.dll hook automatically on game launch)
    LauncherInfo {
        launcher_type: "Direkt".to_string(),
        launcher_path: None,
        launcher_name: None,
    }
}

pub fn scan_mod_games(
    vr_mods_root: &Path,
    steam_games: &[SteamGame],
    epic_games: &[SteamGame],
    standalone_games: &[SteamGame],
    steam_user_data: &SteamUserData,
    user_metadata: &HashMap<String, GameUserMetadata>,
) -> Vec<ModGame> {
    let mut results = Vec::new();
    let mut scanned_dirs: HashSet<PathBuf> = HashSet::new();
    let mut known_game_names: HashSet<String> = HashSet::new();

    // ==========================================
    // PASS 1: Standard locations (fast & 100% backward compatible)
    // ==========================================
    let standard_targets = [
        (vr_mods_root.join(r"1_UEVR\Profiles"), "UEVR"),
        (vr_mods_root.join(r"2_Game_Mods\Standalone Games"), "Standalone"),
        (vr_mods_root.join(r"2_Game_Mods\Praydog"), "Praydog"),
        (vr_mods_root.join(r"2_Game_Mods\Capcom RE Engine (praydog)"), "Praydog"),
        (vr_mods_root.join(r"2_Game_Mods\Luke Ross REAL VR"), "Luke Ross"),
    ];

    for (target_dir, default_cat) in &standard_targets {
        if !target_dir.is_dir() {
            continue;
        }
        if let Ok(entries) = fs::read_dir(target_dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if !p.is_dir() {
                    continue;
                }
                let raw_name = entry.file_name().to_string_lossy().to_string();
                if raw_name.starts_with('_') || raw_name.starts_with('.') {
                    continue;
                }
                if raw_name.starts_with("Guides") || raw_name.contains("_files") {
                    continue;
                }

                let game_name = if *default_cat == "Praydog" {
                    let lower = raw_name.to_lowercase();
                    if lower == "re2" { "Resident Evil 2".to_string() }
                    else if lower == "re3" { "Resident Evil 3".to_string() }
                    else if lower == "re4" { "Resident Evil 4".to_string() }
                    else if lower == "re7" { "Resident Evil 7 Biohazard".to_string() }
                    else if lower == "re8" || lower == "village" { "Resident Evil Village".to_string() }
                    else { raw_name.clone() }
                } else if *default_cat == "Luke Ross" {
                    let lower = raw_name.to_lowercase();
                    if lower == "gta v" || lower == "gtav" { "Grand Theft Auto V".to_string() }
                    else if lower == "mafia definitive edition" { "Mafia: Definitive Edition".to_string() }
                    else if lower == "mafia ii definitive edition" { "Mafia II: Definitive Edition".to_string() }
                    else if lower == "mafia iii definitive edition" { "Mafia III: Definitive Edition".to_string() }
                    else { raw_name.clone() }
                } else if *default_cat == "Standalone" {
                    let lower = raw_name.to_lowercase();
                    if lower == "halo combat evolved" || lower == "halo ce" || lower == "haloce" {
                        "Halo: Combat Evolved".to_string()
                    } else {
                        raw_name.clone()
                    }
                } else {
                    raw_name.clone()
                };

                let norm = normalize_name(&game_name);
                known_game_names.insert(norm.clone());
                scanned_dirs.insert(p.clone());

                let folder_path = p.to_string_lossy().to_string();
                let (mod_files, guide_files, notes, file_details) = inspect_game_folder(&p);

                let (store, matched_id, matched_path, is_installed, is_in_library, store_launch_args) =
                    match_game_to_stores(&game_name, steam_games, epic_games, standalone_games, steam_user_data);

                let id = format!("{}_{}", default_cat.to_lowercase().replace(' ', ""), norm);
                let custom_repo = user_metadata.get(&id).and_then(|m| m.custom_github_repo.clone());
                let is_not_owned = user_metadata.get(&id).map(|m| m.not_owned).unwrap_or(false);
                let final_is_in_library = if is_not_owned { false } else { is_in_library };
                let github_repo = custom_repo.or_else(|| get_github_repo_for_game(&game_name));

                let (is_mod_installed, active_profile_path) = if *default_cat == "UEVR" {
                    let roaming_dir = crate::uevr::find_roaming_profile_dir(&game_name, &p);
                    let installed = roaming_dir.is_some();
                    let act = roaming_dir.as_ref().map(|d| d.to_string_lossy().to_string());
                    (installed, act)
                } else {
                    let installed = check_is_mod_installed(default_cat, &game_name, &folder_path, matched_path.as_deref());
                    (installed, None)
                };

                let launcher_info = detect_launcher(
                    &p,
                    matched_path.as_deref().map(Path::new),
                    default_cat,
                    vr_mods_root,
                    is_installed,
                    is_mod_installed,
                );

                results.push(ModGame {
                    id,
                    name: game_name,
                    category: default_cat.to_string(),
                    folder_path,
                    mod_files,
                    guide_files,
                    notes,
                    github_repo,
                    matched_steam_app_id: matched_id.clone(),
                    matched_steam_path: matched_path,
                    is_installed_on_pc: is_installed,
                    is_in_library: final_is_in_library,
                    is_mod_installed,
                    launcher_info,
                    store,
                    store_launch_args,
                    active_profile_path,
                    file_details,
                    last_played_timestamp: matched_id.as_ref().and_then(|aid| {
                        steam_games.iter().find(|sg| &sg.app_id == aid && sg.last_played > 0).map(|sg| sg.last_played)
                    }),
                });
            }
        }
    }

    // ==========================================
    // PASS 2: Universal recursive scan for arbitrary mod folders
    // ==========================================
    let mut dirs_to_visit = vec![(vr_mods_root.to_path_buf(), 0usize)];

    while let Some((current_dir, depth)) = dirs_to_visit.pop() {
        if depth > 4 {
            continue;
        }

        let Ok(entries) = fs::read_dir(&current_dir) else {
            continue;
        };

        for entry in entries.flatten() {
            let p = entry.path();
            let file_name = entry.file_name().to_string_lossy().to_string();

            if is_ignored_folder_name(&file_name) {
                continue;
            }

            if p.is_dir() {
                // If this directory was already processed in PASS 1 or PASS 2, skip it
                if scanned_dirs.contains(&p) {
                    continue;
                }

                // If this is a category parent (1_UEVR, 2_Game_Mods, Profiles, etc.), recurse deeper
                let fn_lower = file_name.to_lowercase();
                if fn_lower == "1_uevr"
                    || fn_lower == "2_game_mods"
                    || fn_lower == "profiles"
                    || fn_lower == "standalone games"
                    || fn_lower == "luke ross real vr"
                    || fn_lower == "praydog"
                    || fn_lower == "capcom re engine (praydog)"
                {
                    dirs_to_visit.push((p, depth + 1));
                    continue;
                }

                // Check if p itself is a game mod folder
                let (mod_files, guide_files, notes, file_details) = inspect_game_folder(&p);
                let has_config = p.join("config.txt").exists();

                if !mod_files.is_empty() || has_config {
                    // It is a game mod folder!
                    scanned_dirs.insert(p.clone());

                    let clean_name = file_name.clone();
                    let norm = normalize_name(&clean_name);

                    if !known_game_names.contains(&norm) {
                        known_game_names.insert(norm.clone());

                        let category = detect_mod_category(&clean_name, &p, &mod_files);

                        let (store, matched_id, matched_path, is_installed, is_in_library, store_launch_args) =
                            match_game_to_stores(&clean_name, steam_games, epic_games, standalone_games, steam_user_data);

                        let (is_mod_installed, active_profile_path) = if category == "UEVR" {
                            let roaming_dir = crate::uevr::find_roaming_profile_dir(&clean_name, &p);
                            let installed = roaming_dir.is_some();
                            let act = roaming_dir.as_ref().map(|d| d.to_string_lossy().to_string());
                            (installed, act)
                        } else {
                            let installed = check_is_mod_installed(&category, &clean_name, &p.to_string_lossy(), matched_path.as_deref());
                            (installed, None)
                        };

                        let launcher_info = detect_launcher(
                            &p,
                            matched_path.as_deref().map(Path::new),
                            &category,
                            vr_mods_root,
                            is_installed,
                            is_mod_installed,
                        );

                        let id = format!("{}_{}", category.to_lowercase().replace(' ', ""), norm);
                        let custom_repo = user_metadata.get(&id).and_then(|m| m.custom_github_repo.clone());
                        let is_not_owned = user_metadata.get(&id).map(|m| m.not_owned).unwrap_or(false);
                        let final_is_in_library = if is_not_owned { false } else { is_in_library };
                        let github_repo = custom_repo.or_else(|| get_github_repo_for_game(&clean_name));

                        results.push(ModGame {
                            id,
                            name: clean_name,
                            category,
                            folder_path: p.to_string_lossy().to_string(),
                            mod_files,
                            guide_files,
                            notes,
                            github_repo,
                            matched_steam_app_id: matched_id.clone(),
                            matched_steam_path: matched_path,
                            is_installed_on_pc: is_installed,
                            is_in_library: final_is_in_library,
                            is_mod_installed,
                            launcher_info,
                            store,
                            store_launch_args,
                            active_profile_path,
                            file_details,
                            last_played_timestamp: matched_id.as_ref().and_then(|aid| {
                                steam_games.iter().find(|sg| &sg.app_id == aid && sg.last_played > 0).map(|sg| sg.last_played)
                            }),
                        });
                    }
                } else {
                    // Folder has no mod files directly, recurse into it
                    dirs_to_visit.push((p, depth + 1));
                }
            }
        }
    }

    // ==========================================
    // PASS 3: Scan installed Store games for active in-place VR mods (VRGIN, UUVR, etc.)
    // ==========================================
    let all_installed_games = steam_games.iter().map(|g| (g, "Steam")).chain(epic_games.iter().map(|g| (g, "Epic")));

    for (sg, store_name) in all_installed_games {
        let install_path = PathBuf::from(&sg.full_path);
        if !install_path.exists() {
            continue;
        }

        let has_vrgin = install_path.join("Plugins/VRGIN.dll").exists()
            || install_path.join("IPA.exe").exists()
            || install_path.join("IPA").exists();

        let has_uuvr = install_path.join("BepInEx/plugins/UUVR.dll").exists()
            || install_path.join("MelonLoader/Mods/UUVR.dll").exists()
            || install_path.join("UnityVRPatcher").exists()
            || install_path.join("UUVR").exists();

        if !has_vrgin && !has_uuvr {
            continue;
        }

        let existing_index = results.iter().position(|g| {
            if let Some(ref app_id) = g.matched_steam_app_id {
                if app_id == &sg.app_id {
                    return true;
                }
            }
            let norm_g = normalize_name(&g.name);
            let norm_sg = normalize_name(&sg.name);
            norm_g == norm_sg
        });

        if let Some(idx) = existing_index {
            if has_vrgin {
                results[idx].category = "VRGIN".to_string();
                results[idx].launcher_info = LauncherInfo {
                    launcher_type: "Direkt".to_string(),
                    launcher_path: None,
                    launcher_name: None,
                };
            } else if has_uuvr && results[idx].category != "UEVR" {
                results[idx].category = "UUVR".to_string();
                results[idx].launcher_info = LauncherInfo {
                    launcher_type: "Direkt".to_string(),
                    launcher_path: None,
                    launcher_name: None,
                };
            }
            results[idx].is_mod_installed = true;
            results[idx].store = store_name.to_string();
        } else {
            let category = if has_vrgin { "VRGIN" } else { "UUVR" };
            let (mod_files, guide_files, notes, file_details) = inspect_game_folder(&install_path);
            let launch_args = steam_user_data.launch_options.get(&sg.app_id).cloned();

            results.push(ModGame {
                id: format!("installed_mod_{}_{}", category.to_lowercase(), sg.app_id),
                name: sg.name.clone(),
                category: category.to_string(),
                folder_path: sg.full_path.clone(),
                mod_files,
                guide_files,
                notes,
                github_repo: None,
                matched_steam_app_id: Some(sg.app_id.clone()),
                matched_steam_path: Some(sg.full_path.clone()),
                is_installed_on_pc: true,
                is_in_library: true,
                is_mod_installed: true,
                launcher_info: LauncherInfo {
                    launcher_type: "Direkt".to_string(),
                    launcher_path: None,
                    launcher_name: None,
                },
                store: store_name.to_string(),
                store_launch_args: launch_args,
                active_profile_path: None,
                file_details,
                last_played_timestamp: if sg.last_played > 0 { Some(sg.last_played) } else { None },
            });
        }
    }

    // ==========================================
    // Final Sort: Tiered scoring matching the UI (Installed games first, not owned at the bottom)
    // ==========================================
    results.sort_by(|a, b| {
        let get_score = |g: &ModGame| -> u8 {
            if let Some(m) = user_metadata.get(&g.id) {
                if m.not_owned {
                    return 0; // Ohne Lizenz ganz unten
                }
            }
            if g.is_installed_on_pc {
                if g.is_mod_installed { 50 } else { 40 }
            } else if g.is_mod_installed {
                20
            } else if g.is_in_library {
                15
            } else {
                10
            }
        };

        let sa = get_score(a);
        let sb = get_score(b);
        sb.cmp(&sa)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });

    results
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

fn days_before_year(year: i32) -> i64 {
    let y = (year - 1) as i64;
    y * 365 + y / 4 - y / 100 + y / 400
}

fn days_before_month(year: i32, month: u32) -> i64 {
    let days = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
    let mut d = days[(month.saturating_sub(1) as usize).min(11)];
    if month > 2 && is_leap_year(year) {
        d += 1;
    }
    d
}

pub fn ymd_hms_to_unix(year: i32, month: u32, day: u32, hour: u32, min: u32, sec: u32) -> u64 {
    let days_epoch = days_before_year(1970);
    let total_days = days_before_year(year) + days_before_month(year, month) + (day as i64 - 1) - days_epoch;
    if total_days < 0 {
        return 0;
    }
    let total_secs = total_days * 86400 + (hour as i64) * 3600 + (min as i64) * 60 + (sec as i64);
    total_secs.max(0) as u64
}


pub fn get_zip_internal_timestamp(path: &Path) -> Option<u64> {
    let mut file = fs::File::open(path).ok()?;
    let file_len = file.metadata().ok()?.len();
    if file_len < 22 {
        return None;
    }

    let search_len = (file_len as usize).min(65536 + 22);
    file.seek(SeekFrom::End(-(search_len as i64))).ok()?;
    let mut buf = vec![0u8; search_len];
    file.read_exact(&mut buf).ok()?;

    let mut eocd_pos = None;
    for i in (0..=search_len.saturating_sub(22)).rev() {
        if buf[i..i + 4] == [0x50, 0x4b, 0x05, 0x06] {
            eocd_pos = Some(i);
            break;
        }
    }
    let pos = eocd_pos?;
    let eocd = &buf[pos..];
    if eocd.len() < 22 {
        return None;
    }

    let total_entries = u16::from_le_bytes([eocd[10], eocd[11]]) as usize;
    let cd_offset = u32::from_le_bytes([eocd[16], eocd[17], eocd[18], eocd[19]]) as u64;

    file.seek(SeekFrom::Start(cd_offset)).ok()?;

    let mut max_ts = 0u64;
    for _ in 0..total_entries {
        let mut header = [0u8; 46];
        if file.read_exact(&mut header).is_err() {
            break;
        }
        if &header[0..4] != &[0x50, 0x4b, 0x01, 0x02] {
            break;
        }

        let mod_time = u16::from_le_bytes([header[12], header[13]]);
        let mod_date = u16::from_le_bytes([header[14], header[15]]);
        let name_len = u16::from_le_bytes([header[28], header[29]]) as usize;
        let extra_len = u16::from_le_bytes([header[30], header[31]]) as usize;
        let comment_len = u16::from_le_bytes([header[32], header[33]]) as usize;

        let skip_total = (name_len + extra_len + comment_len) as i64;
        file.seek(SeekFrom::Current(skip_total)).ok()?;

        let sec = ((mod_time & 0x1F) * 2) as u32;
        let minute = ((mod_time >> 5) & 0x3F) as u32;
        let hour = ((mod_time >> 11) & 0x1F) as u32;
        let day = (mod_date & 0x1F) as u32;
        let month = ((mod_date >> 5) & 0x0F) as u32;
        let year = (((mod_date >> 9) & 0x7F) + 1980) as i32;

        if year >= 1980 && (1..=12).contains(&month) && (1..=31).contains(&day) {
            let ts = ymd_hms_to_unix(year, month, day, hour, minute, sec);
            if ts > max_ts {
                max_ts = ts;
            }
        }
    }

    if max_ts > 0 {
        Some(max_ts)
    } else {
        None
    }
}

pub fn get_7z_internal_timestamp(path: &Path) -> Option<u64> {
    let seven_zip = Path::new(r"C:\Program Files\7-Zip\7z.exe");
    if !seven_zip.exists() {
        return None;
    }

    let mut cmd = std::process::Command::new(seven_zip);
    cmd.arg("l").arg("-slt").arg(path);
    #[cfg(windows)]
    cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW

    let output = cmd.output().ok()?;
    if !output.status.success() {
        return None;
    }

    let text = String::from_utf8_lossy(&output.stdout);
    let mut max_ts = 0u64;

    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("Modified = ") {
            let val = &trimmed["Modified = ".len()..];
            let parts: Vec<&str> = val.split_whitespace().collect();
            if parts.len() >= 2 {
                let date_parts: Vec<&str> = parts[0].split('-').collect();
                let time_str = parts[1].split('.').next().unwrap_or(parts[1]);
                let time_parts: Vec<&str> = time_str.split(':').collect();
                if date_parts.len() == 3 && time_parts.len() == 3 {
                    if let (Ok(y), Ok(m), Ok(d), Ok(h), Ok(min), Ok(s)) = (
                        date_parts[0].parse::<i32>(),
                        date_parts[1].parse::<u32>(),
                        date_parts[2].parse::<u32>(),
                        time_parts[0].parse::<u32>(),
                        time_parts[1].parse::<u32>(),
                        time_parts[2].parse::<u32>(),
                    ) {
                        let ts = ymd_hms_to_unix(y, m, d, h, min, s);
                        if ts > max_ts {
                            max_ts = ts;
                        }
                    }
                }
            }
        }
    }

    if max_ts > 0 {
        Some(max_ts)
    } else {
        None
    }
}

pub fn get_archive_internal_timestamp(path: &Path) -> Option<u64> {
    let ext = path.extension()?.to_string_lossy().to_lowercase();
    if ext == "zip" {
        get_zip_internal_timestamp(path)
    } else if ext == "7z" || ext == "rar" {
        get_7z_internal_timestamp(path)
    } else {
        None
    }
}

/// Graphics / config add-on archives (FOV fix, ReShade/SweetFX, DLSS/FSR swaps, Engine.ini tweaks ...).
/// They are shown under Source but never picked for installation. VR mods are never classified as add-on.
pub fn is_addon_archive_name(lower_name: &str) -> bool {
    let stem = lower_name.rsplit_once('.').map(|(s, _)| s).unwrap_or(lower_name);
    // a "vr"/"xr" token (but not "VRR" = variable refresh rate) marks a VR mod
    let b = stem.as_bytes();
    let is_vr_mod = stem.match_indices("vr").any(|(i, _)| b.get(i + 2) != Some(&b'r'))
        || stem.contains("openxr")
        || ["realvr", "real_mod", "reframework", "uevr", "kharvox", "argent", "vk3dvision", "sclerosis"]
            .iter()
            .any(|k| stem.contains(k));
    // Unambiguous graphics/config add-ons — even "VR Grafik Options" packs are add-ons, not the VR mod
    const STRONG: &[&str] = &[
        "fov", "reshade", "sweetfx", "dlss", "grafik", "graphic", "engine.ini", "engine ini",
        "engine settings", "depth of field", "lens flare", "bloom", "motion blur", "chromatic",
    ];
    // Only when the name carries no VR marker
    const WEAK: &[&str] = &[
        "fsr", "xess", "tweak", "optimization", "optimisation", "config overhaul", "enhanced", "hdr",
        "sharpen", "uncapped", "fps fix", "fps unlock",
    ];
    STRONG.iter().any(|k| stem.contains(k)) || (!is_vr_mod && WEAK.iter().any(|k| stem.contains(k)))
}

fn inspect_game_folder(path: &Path) -> (Vec<String>, Vec<String>, Option<String>, Vec<ModFileInfo>) {
    let mut mod_files = Vec::new();
    let mut guide_files = Vec::new();
    let mut notes_content = None;
    let mut file_details = Vec::new();

    let mut files_to_process: Vec<(PathBuf, String, String)> = Vec::new();

    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries.flatten() {
            let p = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if p.is_dir() {
                if let Ok(sub_entries) = fs::read_dir(&p) {
                    for sub in sub_entries.flatten() {
                        let sub_p = sub.path();
                        if sub_p.is_file() {
                            let sub_name = sub.file_name().to_string_lossy().to_string();
                            let rel = format!("{}/{}", name, sub_name);
                            files_to_process.push((sub_p, sub_name, rel));
                        }
                    }
                }
            } else if p.is_file() {
                files_to_process.push((p, name.clone(), name));
            }
        }
    }

    for (p, file_name, relative_path) in files_to_process {
        let lower = file_name.to_lowercase();
        let meta = fs::metadata(&p).ok();
        let size_bytes = meta.as_ref().map(|m| m.len()).unwrap_or(0);
        let mtime = meta
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);

        // Installer programs (.exe/.msi) are a source only when they lie directly in the mod folder.
        // In sub folders they are the program files of an already extracted mod (launcher, bridges, tools),
        // not something to install from.
        let is_top_level = !relative_path.contains('/');
        let is_archive = lower.ends_with(".zip")
            || lower.ends_with(".rar")
            || lower.ends_with(".7z")
            || lower.ends_with(".pak")
            || (is_top_level && lower.ends_with(".msi"))
            || (is_top_level && lower.ends_with(".exe") && !lower.starts_with("unins") && !lower.contains("uninstall"));

        let mut mtime = mtime;
        if is_archive {
            if let Some(internal_ts) = get_archive_internal_timestamp(&p) {
                mtime = internal_ts;
            }
        }

        let is_guide = lower.ends_with(".txt")
            || lower.ends_with(".md")
            || lower.ends_with(".pdf")
            || lower.ends_with(".png")
            || lower.ends_with(".jpg")
            || lower.ends_with(".ini");

        if is_archive {
            mod_files.push(relative_path.clone());
        } else if is_guide {
            guide_files.push(relative_path.clone());
            if (lower.contains("readme") || lower.contains("installation") || lower.contains("manual") || lower.ends_with(".txt") || lower.ends_with(".md")) && notes_content.is_none() {
                if let Ok(text) = fs::read_to_string(&p) {
                    notes_content = Some(text);
                }
            }
        }

        if is_archive || is_guide {
            file_details.push(ModFileInfo {
                name: file_name,
                relative_path,
                size_bytes,
                size_formatted: format_file_size(size_bytes),
                modified_timestamp: mtime,
                is_archive,
                is_addon: is_archive && is_addon_archive_name(&lower),
            });
        }
    }

    file_details.sort_by(|a, b| {
        b.is_archive.cmp(&a.is_archive)
            .then_with(|| a.is_addon.cmp(&b.is_addon))
            .then_with(|| b.modified_timestamp.cmp(&a.modified_timestamp))
            .then_with(|| a.name.cmp(&b.name))
    });

    (mod_files, guide_files, notes_content, file_details)
}

pub fn check_is_mod_installed(
    category: &str,
    game_name: &str,
    folder_path: &str,
    game_install_path: Option<&str>,
) -> bool {
    let Some(install_dir_str) = game_install_path else {
        return false;
    };
    let install_path = Path::new(install_dir_str);
    if !install_path.exists() {
        return false;
    }

    if category == "UEVR" {
        return crate::uevr::find_roaming_profile_dir(game_name, Path::new(folder_path)).is_some();
    }

    if category == "VRGIN" || category == "UUVR" {
        return true;
    }

    // 0. Portable installation inside the mod folder (package kept outside the game)
    if crate::installer::portable_install_dir(Path::new(folder_path)).is_some() {
        return true;
    }

    // 0b. Check .vrmod_manifest.json recorded by VR Mod Manager (from archive extraction or external installer)
    if let Some(manifest) = crate::installer::read_installed_manifest(install_path) {
        if !manifest.added_files.is_empty() {
            let any_still_exists = manifest.added_files.iter().any(|rel| install_path.join(rel).exists());
            if any_still_exists {
                return true;
            } else {
                // All tracked mod files were removed externally (e.g. clean reinstall / manual delete)
                let _ = fs::remove_file(install_path.join(crate::installer::MANIFEST_FILE_NAME));
            }
        }
    }

    // 1. Check known mod directories
    let known_dirs = [
        "BepInEx",
        "MelonLoader",
        "IPA",
        "reframework",
        "PlagueTaleVR",
        "Witcher3VR",
        "AmnesiaAMFP_VR",
        "LauncherVRFiles",
        "Mods/VRMod",
    ];

    for kd in &known_dirs {
        if install_path.join(kd).exists() {
            return true;
        }
    }

    if install_path.join("Profiles").join("Doom Eternal -VR").exists() {
        return true;
    }

    // 2. Comprehensive search directories across engine types (including Unreal <ProjectName>/Binaries/Win64 & ~mods)
    let mut search_dirs = vec![
        install_path.to_path_buf(),
        install_path.join("Binaries").join("Win64"),
        install_path.join("Binaries").join("Win32"),
        install_path.join("bin"),
        install_path.join("Bin"),
        install_path.join("bin").join("x64"),
        install_path.join("bin").join("Win64"),
        install_path.join("bin").join("Win32"),
        install_path.join("bin").join("x64_dx12"),
        install_path.join("bin").join("x64_dx11"),
        install_path.join("Bin64"),
        install_path.join("Bin32"),
        install_path.join("x64"),
        install_path.join("Content").join("Paks").join("~mods"),
    ];

    if let Ok(root_entries) = fs::read_dir(install_path) {
        for entry in root_entries.flatten() {
            if entry.path().is_dir() {
                let d_name = entry.file_name().to_string_lossy().to_string();
                let d_low = d_name.to_lowercase();
                if d_low != "engine" && !d_low.starts_with('.') {
                    let sub_p = entry.path();
                    search_dirs.push(sub_p.join("Binaries").join("Win64"));
                    search_dirs.push(sub_p.join("Binaries").join("Win32"));
                    search_dirs.push(sub_p.join("Content").join("Paks").join("~mods"));
                    if d_low.ends_with("_data") {
                        search_dirs.push(sub_p.join("Plugins"));
                        search_dirs.push(sub_p.join("Plugins").join("x86_64"));
                        search_dirs.push(sub_p.join("Plugins").join("x86"));
                    }
                    if d_low == "mods" {
                        if let Ok(mod_subs) = fs::read_dir(&sub_p) {
                            for m_entry in mod_subs.flatten() {
                                if m_entry.path().is_dir()
                                    && m_entry.file_name().to_string_lossy().to_lowercase().contains("vr")
                                {
                                    return true;
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let mod_indicator_files = [
        "openvr_api.dll",
        "openxr_loader.dll",
        "dxgi.dll",
        "dinput8.dll",
        "dwmapi.dll",
        "vrgin.dll",
        "realvr64.dll",
        "submersedvr.dll",
        "doorstop_config.ini",
        "d3d11.dll",
        "d3d12.dll",
        "x3daudio1_7.dll",
        "autoexec.cfg",
        "openvr_api64.dll",
        "poppylaunchervr.exe",
        "dishonoredvr-launcher.exe",
        "sclerosis.exe",
        "uninstall_crysisvr.exe",
        "crysisvr.exe",
        "hatvr.dll",
        "hatvr.ini",
        "vk3dvision.exe",
        "fc5vr_launcher.exe",
        "witcher3vrlauncher.exe",
    ];

    let has_doorstop = install_path.join("doorstop_config.ini").exists()
        || install_path.join("BepInEx").exists();

    for dir in &search_dirs {
        if !dir.exists() {
            continue;
        }

        if dir.join("BepInEx").exists() || dir.join("MelonLoader").exists() || dir.join("IPA.exe").exists() {
            return true;
        }

        if has_doorstop && (dir.join("winhttp.dll").exists() || dir.join("version.dll").exists()) {
            return true;
        }

        for ind in &mod_indicator_files {
            if dir.join(ind).exists() {
                return true;
            }
        }

        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                let lower = name.to_lowercase();
                if (lower.ends_with(".exe") || lower.ends_with(".dll") || lower.ends_with(".cmd") || lower.ends_with(".bat"))
                    && (lower.contains("vr") || lower.contains("launchvr"))
                {
                    if !lower.contains("crash") && !lower.contains("redist") && !lower.contains("vcredist") && !lower.contains("steamvr") {
                        return true;
                    }
                }
            }
        }
    }

    let mod_dir = Path::new(folder_path);
    if let Ok(entries) = fs::read_dir(mod_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            let lower = name.to_lowercase();
            if lower.ends_with(".exe") && !lower.contains("setup") && !lower.contains("install") {
                for dir in &search_dirs {
                    if dir.join(&name).exists() {
                        return true;
                    }
                }
            }
        }
    }

    false
}

/// Fast live filesystem verification of installation status & launcher paths on cached data.
/// Ensures stale/deleted launchers or externally installed/removed mods are reflected immediately.
pub fn refresh_live_game_states(
    games: &mut [ModGame],
    vr_mods_root: &Path,
    user_metadata: &mut HashMap<String, GameUserMetadata>,
) -> bool {
    let mut metadata_changed = false;

    for game in games.iter_mut() {
        if let Some(ref sp) = game.matched_steam_path {
            game.is_installed_on_pc = !sp.is_empty() && Path::new(sp).exists();
        } else {
            game.is_installed_on_pc = false;
        }

        if game.category == "UEVR" {
            let roaming_dir = crate::uevr::find_roaming_profile_dir(&game.name, Path::new(&game.folder_path));
            game.is_mod_installed = roaming_dir.is_some();
            game.active_profile_path = roaming_dir.map(|d| d.to_string_lossy().to_string());
        } else if game.is_installed_on_pc {
            game.is_mod_installed = check_is_mod_installed(
                &game.category,
                &game.name,
                &game.folder_path,
                game.matched_steam_path.as_deref(),
            );
        } else {
            game.is_mod_installed = false;
        }

        game.launcher_info = detect_launcher(
            Path::new(&game.folder_path),
            game.matched_steam_path.as_deref().map(Path::new),
            &game.category,
            vr_mods_root,
            game.is_installed_on_pc,
            game.is_mod_installed,
        );

        // A saved source-archive selection whose file is gone (moved, renamed, deleted) is cleared,
        // so the default (newest archive) applies again.
        if let Some(meta) = user_metadata.get_mut(&game.id) {
            if let Some(sel) = meta.selected_source_archive.clone() {
                if !sel.trim().is_empty() && !Path::new(&game.folder_path).join(&sel).exists() {
                    meta.selected_source_archive = None;
                    metadata_changed = true;
                }
            }
        }

        // If user_metadata had a custom_launcher_path pointing to a file that no longer exists on disk, clean it up
        if let Some(meta) = user_metadata.get_mut(&game.id) {
            if let Some(ref custom_lp) = meta.custom_launcher_path {
                let trimmed = custom_lp.trim();
                if !trimmed.is_empty() && !Path::new(trimmed).exists() {
                    meta.custom_launcher_path = None;
                    metadata_changed = true;
                }
            }
        }
    }

    metadata_changed
}

pub fn get_uevr_status(vr_mods_root: &Path) -> UevrStatus {
    let mut versions = Vec::new();
    let versions_dir = vr_mods_root.join(r"1_UEVR\UEVR versions");
    if let Ok(entries) = fs::read_dir(&versions_dir) {
        for entry in entries.flatten() {
            versions.push(entry.file_name().to_string_lossy().to_string());
        }
    }

    let mut profiles_count = 0;
    let profiles_dir = vr_mods_root.join(r"1_UEVR\Profiles");
    if let Ok(entries) = fs::read_dir(&profiles_dir) {
        profiles_count = entries.flatten().filter(|e| e.path().is_dir()).count();
    }

    let (latest_injector, latest_version) = get_latest_uevr_injector(vr_mods_root);
    let latest_injector_path = latest_injector.map(|p| p.to_string_lossy().to_string());

    let mut sys = System::new();
    sys.refresh_processes_specifics(sysinfo::ProcessesToUpdate::All, true, sysinfo::ProcessRefreshKind::nothing());
    let mut active_injector_running = false;
    for (_pid, proc) in sys.processes() {
        let name = proc.name().to_string_lossy().to_lowercase();
        if name.contains("uevr") || name.contains("injector") {
            active_injector_running = true;
            break;
        }
    }

    UevrStatus {
        versions,
        active_injector_running,
        profiles_count,
        easy_injector_path: None,
        latest_injector_path,
        latest_injector_version: latest_version,
    }
}
