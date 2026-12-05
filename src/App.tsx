import { useState, useEffect, useLayoutEffect, useMemo, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  Gamepad2,
  FolderOpen,
  Folder,
  FolderPlus,
  Sliders,
  Play,
  RefreshCw,
  Search,
  ExternalLink,
  FileText,
  CheckCircle2,
  AlertCircle,
  Sparkles,
  HardDrive,
  Cpu,
  X,
  ArrowUpDown,
  Archive,
  MonitorPlay,
  Star,
  Trash2,
  Save,
  Check,
  Package,
  PackageCheck,
  PackageMinus,
  Upload,
  DownloadCloud,
  Headphones,
  ShoppingCart,
  Eye,
  User,
  Edit3,
  Boxes,
  Compass,
  Clock,
  EyeOff,
  Sun,
  Moon
} from "lucide-react";
import { tr, type Lang, detectLang, setCurrentLang, storeLang, uiLocale } from "./i18n";
import ReactMarkdown from "react-markdown";
import remarkGfm from "remark-gfm";

interface InitialSetupInfo {
  is_configured: boolean;
  current_vr_mods_root: string;
  current_uevr_path: string | null;
  appdata_profiles_count: number;
  appdata_path: string;
  appdata_found: boolean;
}

interface SteamGame {
  app_id: string;
  name: string;
  install_dir: string;
  full_path: string;
}

interface LauncherInfo {
  launcher_type: string;
  launcher_path?: string;
  launcher_name?: string;
}

interface ModFileInfo {
  name: string;
  relative_path: string;
  size_bytes: number;
  size_formatted: string;
  modified_timestamp: number;
  is_archive: boolean;
  /** Graphics/config add-on (FOV fix, ReShade, Engine.ini ...): listed, ignored on install */
  is_addon?: boolean;
}

interface NewRoamingProfile {
  roaming_name: string;
  roaming_path: string;
  suggested_name: string;
  matched_game: boolean;
  modified_timestamp: number;
}

interface ModHints {
  launch_args: string[];
  launch_args_source?: string | null;
  launch_args_excerpt?: string | null;
}

interface GitHubReleaseAsset {
  name: string;
  size_bytes: number;
  size_formatted: string;
  download_url: string;
  updated_at: string;
}

interface GitHubReleaseInfo {
  tag_name: string;
  name: string;
  body: string;
  published_at: string;
  html_url: string;
  download_url?: string | null;
  is_prerelease?: boolean;
  assets: GitHubReleaseAsset[];
}

interface GameUserMetadata {
  rating: number; // 0 to 5
  motion_controllers: boolean;
  gamepad: boolean;
  first_person?: boolean;
  third_person?: boolean;
  six_dof?: boolean;
  three_dof?: boolean;
  favorite: boolean;
  not_owned?: boolean;
  hidden?: boolean;
  comfort?: string;
  tags: string[];
  user_notes: string;
  launch_arguments: string;
  custom_github_repo?: string;
  selected_source_archive?: string;
  last_launched?: number;
  custom_launcher_path?: string;
  disable_launcher?: boolean;
}

interface ModGame {
  id: string;
  name: string;
  category: "Standalone" | "UEVR" | "Praydog" | "LukeRoss" | "VRGIN" | "UUVR" | "UnityVR";
  folder_path: string;
  mod_files: string[];
  guide_files: string[];
  notes?: string;
  github_repo?: string;
  matched_steam_app_id?: string;
  matched_steam_path?: string;
  is_installed_on_pc: boolean;
  is_in_library: boolean;
  is_mod_installed: boolean;
  launcher_info: LauncherInfo;
  store: "Steam" | "Epic" | "None" | string;
  store_launch_args?: string | null;
  active_profile_path?: string;
  file_details?: ModFileInfo[];
  last_played_timestamp?: number;
}

function VrHeadsetIcon({ className = "w-3.5 h-3.5", ...props }: React.SVGProps<SVGSVGElement>) {
  return (
    <svg
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
      className={className}
      {...props}
    >
      <path d="M3 11a3 3 0 0 1 3-3h12a3 3 0 0 1 3 3v4a3 3 0 0 1-3 3h-2.5a1.5 1.5 0 0 0-1.2.6l-.6.8a1.5 1.5 0 0 1-2.4 0l-.6-.8a1.5 1.5 0 0 0-1.2-.6H6a3 3 0 0 1-3-3v-4z" />
      <circle cx="8" cy="13" r="1.5" />
      <circle cx="16" cy="13" r="1.5" />
      <path d="M3 13H1" />
      <path d="M23 13h-2" />
      <path d="M12 8V4" />
      <path d="M7 4h10" />
    </svg>
  );
}

function SteamIcon({ className = "w-4 h-4", ...props }: React.SVGProps<SVGSVGElement>) {
  return (
    <svg viewBox="0 0 24 24" fill="currentColor" className={className} {...props}>
      <path d="M11.979 0C5.678 0 .511 4.86.022 11.037l6.432 2.658c.545-.371 1.203-.59 1.912-.59.063 0 .125.004.188.006l2.861-4.142V8.91c0-2.495 2.028-4.524 4.524-4.524 2.494 0 4.524 2.031 4.524 4.527s-2.03 4.525-4.524 4.525h-.105l-4.076 2.911c0 .052.005.105.005.159 0 1.875-1.515 3.396-3.39 3.396-1.635 0-3.016-1.173-3.331-2.727L.436 15.27C1.862 20.307 6.486 24 11.979 24c6.627 0 12-5.373 12-12S18.605 0 11.979 0zM7.54 18.216l-1.467-.606c.264.444.673.784 1.163.951.78.267 1.633-.082 2.012-.806.205-.392.228-.838.093-1.233-.135-.395-.429-.716-.814-.889-.475-.213-.984-.191-1.424.032l1.524.63c.365.151.538.567.387.932-.151.365-.567.538-.932.387l-.542-.224zm8.913-6.906a2.38 2.38 0 0 1-2.376-2.379 2.38 2.38 0 0 1 2.376-2.379 2.38 2.38 0 0 1 2.376 2.379 2.38 2.38 0 0 1-2.376 2.379z" />
    </svg>
  );
}

function EpicGamesIcon({ className = "w-4 h-4", ...props }: React.SVGProps<SVGSVGElement>) {
  return (
    <svg viewBox="0 0 24 24" fill="currentColor" className={className} {...props}>
      <path d="M3.5 1.5C3.5 1.5 12 0 12 0s8.5 1.5 8.5 1.5v15.2c0 2.8-4.2 6.1-8.5 7.3-4.3-1.2-8.5-4.5-8.5-7.3V1.5zm8.5 2.2c-3.8 0-6.8 1.4-6.8 3.2v9.3c0 1.6 3 3.9 6.8 4.9 3.8-1 6.8-3.3 6.8-4.9V6.9c0-1.8-3-3.2-6.8-3.2zm-2.8 3.5h5.6v1.8H12v2.1h2.5v1.8H12v2.4h3.1v1.8H9.2V7.2z" />
    </svg>
  );
}

interface UevrConfigOption {
  key: string;
  name: string;
  desc: string;
  type: "boolean" | "select" | "number";
  options?: { value: string; label: string }[];
  defaultVal: string;
}

interface DeleteFileInfo {
  relative_path: string;
  size_bytes: number;
}

interface DeletePreview {
  source_folder: string;
  source_files: DeleteFileInfo[];
  appdata_folder: string | null;
  appdata_files: DeleteFileInfo[];
}

interface BulkGameItemState {
  preview: DeletePreview | null;
  selectedSourceFiles: Set<string>;
  selectedAppdataFiles: Set<string>;
  /** standalone: remove the installed mod from the game folder */
  installSelected: boolean;
}

interface UevrConfigGroup {
  id: string;
  title: string;
  badge?: string;
  options: UevrConfigOption[];
}

const UEVR_CONFIG_GROUPS: UevrConfigGroup[] = [

  {
    id: "rendering_stereo",
    title: "Rendering & VR-Stereo",
    options: [
      {
        key: "Frontend_RequestedRuntime",
        name: "VR-Laufzeit (Runtime)",
        desc: "OpenXR empfohlen für Meta Quest Link, Virtual Desktop & moderne Headsets",
        type: "select",
        options: [
          { value: "openxr_loader.dll", label: "OpenXR (openxr_loader.dll)" },
          { value: "openvr_api.dll", label: "OpenVR / SteamVR (openvr_api.dll)" },
        ],
        defaultVal: "openxr_loader.dll",
      },
      {
        key: "VR_RenderingMethod",
        name: "Stereo Render-Methode",
        desc: "Verfahren zur Erzeugung des stereoskopischen 3D-Bildes",
        type: "select",
        options: [
          { value: "0", label: "0: Native Stereo (Bester 3D-Effekt & Performance)" },
          { value: "1", label: "1: Synced Sequential (Höchste Kompatibilität)" },
          { value: "2", label: "2: Alternating / AFR (Frame-Wechsel)" },
        ],
        defaultVal: "0",
      },
      {
        key: "VR_SyncedSequentialMethod",
        name: "Synced Sequential Modus",
        desc: "Workload-Aufteilung bei Synced Sequential Rendering",
        type: "select",
        options: [
          { value: "0", label: "0: Skip Tick (CPU-Last reduzieren)" },
          { value: "1", label: "1: Skip Draw (GPU-Last reduzieren - Empfohlen)" },
        ],
        defaultVal: "1",
      },
      {
        key: "VR_NativeStereoFix",
        name: "Native Stereo Shader Fix",
        desc: "Behebt fehlerhaftes Stereo-Rendering in Unreal Engine Shadern",
        type: "boolean",
        defaultVal: "true",
      },
      {
        key: "VR_NativeStereoFixSamePass",
        name: "Native Stereo Same Pass Fix",
        desc: "Rendert beide Augen im selben Pass zur Leistungssteigerung",
        type: "boolean",
        defaultVal: "true",
      },
      {
        key: "VR_UncapFramerate",
        name: "Framerate unbegrenzt (Uncap Framerate)",
        desc: "Entfernt Frameraten-Limits für maximale VR-Bildwiederholrate (72/90/120 Hz)",
        type: "boolean",
        defaultVal: "true",
      },
      {
        key: "VR_GhostingFix",
        name: "TAA Ghosting Fix",
        desc: "Verringert Schlierenbildung bei temporärem Anti-Aliasing",
        type: "boolean",
        defaultVal: "false",
      },
      {
        key: "VR_DisableHDRCompositing",
        name: "HDR Compositing deaktivieren",
        desc: "Behebt Überbelichtung, Ausbleichen und falsche Schwarzwerte",
        type: "boolean",
        defaultVal: "true",
      },
      {
        key: "VR_DisableHZBOcclusion",
        name: "HZB Occlusion Culling deaktivieren",
        desc: "Verhindert aufploppende Objekte an den Bildrändern",
        type: "boolean",
        defaultVal: "true",
      },
      {
        key: "VR_DisableInstanceCulling",
        name: "Instance Culling deaktivieren",
        desc: "Behebt verschwindende Gräser, Bäume und instanzierte Meshes",
        type: "boolean",
        defaultVal: "true",
      },
      {
        key: "VR_DesktopRecordingFix_V2",
        name: "Desktop Mirror Fix (Aufnahme-Korrektur)",
        desc: "Korrigiert spiegelverkehrte Monitor-Ausgabe bei Videoaufnahmen",
        type: "boolean",
        defaultVal: "true",
      },
      {
        key: "VR_RecreateTexturesOnReset",
        name: "Texturen bei Reset neu erstellen",
        desc: "Verhindert Texturkorruption bei Auflösungswechseln",
        type: "boolean",
        defaultVal: "true",
      },
      {
        key: "VR_PassDepthToRuntime",
        name: "Tiefenpuffer an OpenXR übergeben",
        desc: "Ermöglicht Headset-interne SpaceWarp / ASW Reprojection",
        type: "boolean",
        defaultVal: "false",
      },
      {
        key: "OpenXR_IgnoreVirtualDesktopChecks",
        name: "Virtual Desktop Checks ignorieren",
        desc: "Unterdrückt Warnmeldungen bei Virtual Desktop OpenXR",
        type: "boolean",
        defaultVal: "false",
      },
      {
        key: "VR_ExtremeCompatibilityMode",
        name: "Extremer Kompatibilitätsmodus",
        desc: "Aktiviert maximale Fallback-Routinen bei Rendering-Abstürzen",
        type: "boolean",
        defaultVal: "false",
      },
      {
        key: "VR_DepthScale",
        name: "Tiefen-Skalierung (Depth Scale)",
        desc: "Intensität des 3D-Tiefeneindrucks (Standard: 1.0)",
        type: "number",
        defaultVal: "1.0",
      },
      {
        key: "VR_WorldScale",
        name: "Welt-Skalierung (World Scale)",
        desc: "Größe der virtuellen Welt relativ zum Spieler (Standard: 1.0)",
        type: "number",
        defaultVal: "1.0",
      },
      {
        key: "OpenXR_ResolutionScale",
        name: "Auflösungs-Skalierung (Resolution Scale)",
        desc: "Super-Sampling Multiplikator für OpenXR (Standard: 1.0)",
        type: "number",
        defaultVal: "1.0",
      },
    ],
  },

  {
    id: "aim_motion",
    title: "Zielen & Motion-Aiming",
    options: [
      {
        key: "VR_AimMethod",
        name: "Ziel-Methode (Aim Method)",
        desc: "Bestimmt Ausrichtung von Waffen und Fadenkreuz",
        type: "select",
        options: [
          { value: "0", label: "0: Game (Spiel-Standard / Gamepad)" },
          { value: "1", label: "1: Head (Kopf / Blickrichtung)" },
          { value: "2", label: "2: Right Controller (Rechter Controller)" },
          { value: "3", label: "3: Left Controller (Linker Controller)" },
          { value: "4", label: "4: Two-Handed Right (Zweihändig - Rechts dominant)" },
          { value: "5", label: "5: Two-Handed Left (Zweihändig - Links dominant)" },
        ],
        defaultVal: "2",
      },
      {
        key: "VR_MovementOrientation",
        name: "Bewegungs-Orientierung (Movement Orientation)",
        desc: "Referenzrichtung beim Vorwärtsdrücken des Sticks",
        type: "select",
        options: [
          { value: "0", label: "0: Head (In Blickrichtung / HMD laufen)" },
          { value: "1", label: "1: Controller (In Controller-Richtung laufen)" },
        ],
        defaultVal: "1",
      },
      {
        key: "VR_AimInterp",
        name: "Ziel-Glättung (Aim Interpolation)",
        desc: "Glättet Zitterbewegungen der Controller beim Zielen",
        type: "boolean",
        defaultVal: "true",
      },
      {
        key: "VR_AimUsePawnControlRotation",
        name: "Pawn Control Rotation nutzen",
        desc: "Spielfigur-Ausrichtung mit Zielrichtung synchronisieren",
        type: "boolean",
        defaultVal: "true",
      },
      {
        key: "VR_AimModifyPlayerControlRotation",
        name: "Player Control Rotation modifizieren",
        desc: "Erlaubt vollständige Rotationskontrolle durch UEVR für freies Zielen",
        type: "boolean",
        defaultVal: "false",
      },
      {
        key: "VR_AimMPSupport",
        name: "Multi-Purpose Motion Aiming Support",
        desc: "Erweiterte Motion-Aiming Kompatibilität für komplexe Waffensysteme",
        type: "boolean",
        defaultVal: "false",
      },
      {
        key: "VR_AimSpeed",
        name: "Ziel-Geschwindigkeit (Aim Speed)",
        desc: "Reaktions-Geschwindigkeit beim Zielen (Standard: 15.0)",
        type: "number",
        defaultVal: "15.0",
      },
    ],
  },

  {
    id: "dpad_controllers",
    title: "D-Pad & Controller-Steuerung",
    options: [
      {
        key: "VR_DPadShifting",
        name: "D-Pad Shifting aktivieren",
        desc: "Emuliert Steuerkreuz-Tasten auf VR-Controllern für Menüs, Schnellauswahl & Waffenräder",
        type: "boolean",
        defaultVal: "true",
      },
      {
        key: "VR_DPadShiftingMethod",
        name: "D-Pad Shifting Methode",
        desc: "Methode zur Aktivierung des Steuerkreuzes (z.B. Daumenauflage oder Kopf-Geste)",
        type: "select",
        options: [
          { value: "0", label: "Right Thumbrest + Left Joystick" },
          { value: "1", label: "Left Thumbrest + Right Joystick" },
          { value: "2", label: "Left Joystick (Disables Standard Joystick Input)" },
          { value: "3", label: "Right Joystick (Disables Standard Joystick Input)" },
          { value: "4", label: "Gesture (Head) + Left Joystick" },
          { value: "5", label: "Gesture (Head) + Right Joystick" },
        ],
        defaultVal: "0",
      },
      {
        key: "VR_ControllersAllowed",
        name: "Motion Controller erlauben",
        desc: "Eingaben über 6DOF Motion-Controller anstelle von reinem Gamepad verarbeiten",
        type: "boolean",
        defaultVal: "true",
      },
      {
        key: "VR_SwapControllerInputs",
        name: "Controller-Hände vertauschen",
        desc: "Tauscht Belegung der linken und rechten Hand (für Linkshänder)",
        type: "boolean",
        defaultVal: "false",
      },
      {
        key: "VR_JoystickDeadzone",
        name: "Joystick Deadzone (Nullzone)",
        desc: "Nullzone für Stick-Bewegungen gegen Drift (Standard: 0.20)",
        type: "number",
        defaultVal: "0.20",
      },
      {
        key: "VR_SnapTurn",
        name: "Snap Turn (Stufendrehung)",
        desc: "Stufenweises Drehen statt flüssiger Drehung zur Vermeidung von Motion Sickness",
        type: "boolean",
        defaultVal: "false",
      },
      {
        key: "VR_SnapturnTurnAngle",
        name: "Snap Turn Drehwinkel (°)",
        desc: "Drehwinkel in Grad pro Stufe (Standard: 45)",
        type: "number",
        defaultVal: "45",
      },
      {
        key: "VR_SnapturnJoystickDeadzone",
        name: "Snap Turn Deadzone",
        desc: "Erforderlicher Stick-Ausschlag für Stufendrehung (Standard: 0.20)",
        type: "number",
        defaultVal: "0.20",
      },
      {
        key: "VR_MotionControlsInactivityTimer",
        name: "Motion Controls Inaktivitäts-Timer (s)",
        desc: "Sekunden ohne Bewegung, bis Motion Controls pausiert werden (Standard: 30.0)",
        type: "number",
        defaultVal: "30.0",
      },
      {
        key: "VR_ControllerPitchOffset",
        name: "Controller Pitch Offset",
        desc: "Neigungswinkel-Korrektur der virtuellen Hände/Waffen in Grad",
        type: "number",
        defaultVal: "0.0",
      },
    ],
  },

  {
    id: "camera_roomscale",
    title: "Kamera & Roomscale Tracking",
    options: [
      {
        key: "VR_RoomscaleMovement",
        name: "Roomscale Bewegung",
        desc: "Echtes physisches Gehen im Raum bewegt den Spiel-Charakter mit",
        type: "boolean",
        defaultVal: "true",
      },
      {
        key: "VR_RoomscaleMovementSweep",
        name: "Roomscale Collision Sweep",
        desc: "Verhindert Durchlaufen von Spielwänden bei physischer Bewegung",
        type: "boolean",
        defaultVal: "true",
      },
      {
        key: "VR_DecoupledPitch",
        name: "Entkoppelte Kopfneigung (Decoupled Pitch)",
        desc: "Entkoppelt vertikale Kopfneigung von Körperausrichtung",
        type: "boolean",
        defaultVal: "true",
      },
      {
        key: "VR_DecoupledPitchUIAdjust",
        name: "Decoupled Pitch UI-Anpassung",
        desc: "Hält das HUD ergonomisch im Blickfeld bei Kopfneigung",
        type: "boolean",
        defaultVal: "true",
      },
      {
        key: "VR_CameraForwardOffset",
        name: "Kamera-Versatz Vor/Zurück",
        desc: "Verschiebt Kamera nach vorn (+) oder hinten (-)",
        type: "number",
        defaultVal: "0.0",
      },
      {
        key: "VR_CameraRightOffset",
        name: "Kamera-Versatz Seitlich",
        desc: "Verschiebt Kamera nach rechts (+) oder links (-)",
        type: "number",
        defaultVal: "0.0",
      },
      {
        key: "VR_CameraUpOffset",
        name: "Kamera-Versatz Höhe",
        desc: "Verschiebt Kamera nach oben (+) oder unten (-)",
        type: "number",
        defaultVal: "0.0",
      },
      {
        key: "VR_EnableCustomZNear",
        name: "Eigenes Nah-Clipping (Custom ZNear) aktivieren",
        desc: "Ermöglicht eigene Nahbereichs-Grenze gegen abgeschnittene Waffen",
        type: "boolean",
        defaultVal: "false",
      },
      {
        key: "VR_CustomZNear",
        name: "Nah-Clipping Ebene (Custom ZNear)",
        desc: "Mindestabstand für Kamera-Rendering (z.B. 0.01)",
        type: "number",
        defaultVal: "0.01",
      },
      {
        key: "VR_LerpCameraPitch",
        name: "Kamera-Neigung glätten (Pitch Lerp)",
        desc: "Weiches Abfedern vertikaler Kopfdrehung",
        type: "boolean",
        defaultVal: "false",
      },
      {
        key: "VR_LerpCameraYaw",
        name: "Kamera-Drehung glätten (Yaw Lerp)",
        desc: "Weiches Abfedern horizontaler Kopfdrehung",
        type: "boolean",
        defaultVal: "false",
      },
      {
        key: "VR_LerpCameraRoll",
        name: "Kamera-Rollen glätten (Roll Lerp)",
        desc: "Weiches Abfedern seitlicher Kopfneigung",
        type: "boolean",
        defaultVal: "false",
      },
      {
        key: "VR_LerpCameraSpeed",
        name: "Kamera-Glättungs-Geschwindigkeit",
        desc: "Geschwindigkeit der Kamera-Interpolation (Standard 1.0)",
        type: "number",
        defaultVal: "1.0",
      },
      {
        key: "VR_RecenterViewKey",
        name: "Ansicht zentrieren Taste",
        desc: "Tastatur-Taste für Recenter View (-1 = aus)",
        type: "number",
        defaultVal: "-1",
      },
      {
        key: "VR_RecenterHorizonKey",
        name: "Horizont zentrieren Taste",
        desc: "Tastatur-Taste für Recenter Horizon (-1 = aus)",
        type: "number",
        defaultVal: "-1",
      },
      {
        key: "VR_ResetStandingOriginKey",
        name: "Steh-Ursprung Reset Taste",
        desc: "Tastatur-Taste für Reset Standing Origin (-1 = aus)",
        type: "number",
        defaultVal: "-1",
      },
    ],
  },

  {
    id: "hud_overlay",
    title: "2D Spiele-Interface & HUD",
    options: [
      {
        key: "UI_FollowView",
        name: "2D-Spiele-HUD folgt Blickrichtung",
        desc: "Spieleigenes Interface (Fadenkreuz, Lebensanzeige) folgt dem Blickfeld",
        type: "boolean",
        defaultVal: "false",
      },
      {
        key: "UI_InvertAlpha",
        name: "HUD Alpha invertieren",
        desc: "Transparenz-Kanal invertieren (falls HUD im Spiel unsichtbar ist)",
        type: "boolean",
        defaultVal: "false",
      },
      {
        key: "VR_2DScreenMode",
        name: "2D Screen Kinomodus",
        desc: "Spiel als flache Kinoleinwand im VR-Raum anzeigen",
        type: "boolean",
        defaultVal: "false",
      },
      {
        key: "VR_EnableGUI",
        name: "2D Interface anzeigen",
        desc: "Spieleigenes HUD und Textanzeigen rendern",
        type: "boolean",
        defaultVal: "true",
      },
      {
        key: "VR_ShowFPSOverlay",
        name: "FPS-Overlay anzeigen",
        desc: "Framerate im Headset einblenden",
        type: "boolean",
        defaultVal: "false",
      },
      {
        key: "VR_ShowStatsOverlay",
        name: "Statistik-Overlay anzeigen",
        desc: "Erweiterte Leistungs- und Timing-Statistiken einblenden",
        type: "boolean",
        defaultVal: "false",
      },
      {
        key: "UI_Distance",
        name: "HUD-Distanz im Raum (Distance)",
        desc: "Abstand des 2D-HUDs in Metern vor den Augen (Standard ~2.5 - 3.0)",
        type: "number",
        defaultVal: "3.0",
      },
      {
        key: "UI_Size",
        name: "HUD-Größe im Raum (Scale)",
        desc: "Skalierung des 2D-Interfaces (Standard ~2.0)",
        type: "number",
        defaultVal: "2.0",
      },
      {
        key: "UI_X_Offset",
        name: "HUD X-Versatz (Horizontal)",
        desc: "Verschiebt das HUD nach links (-) oder rechts (+)",
        type: "number",
        defaultVal: "0.0",
      },
      {
        key: "UI_Y_Offset",
        name: "HUD Y-Versatz (Vertikal)",
        desc: "Verschiebt das HUD nach oben (+) oder unten (-)",
        type: "number",
        defaultVal: "0.0",
      },
      {
        key: "UI_Cylinder_Angle",
        name: "HUD Krümmungswinkel (°)",
        desc: "Zylinder-Bogenmaß in Grad bei gekrümmtem HUD (Standard: 90)",
        type: "number",
        defaultVal: "90.0",
      },
      {
        key: "UI_OverlayType",
        name: "HUD Projektionstyp (Overlay Type)",
        desc: "Projektions-Modus des 2D-HUDs",
        type: "select",
        options: [
          { value: "0", label: "0: Flat Screen (Flach)" },
          { value: "1", label: "1: Curved Cylinder (Gekrümmt)" },
        ],
        defaultVal: "0",
      },
      {
        key: "VR_Toggle2DScreenKey",
        name: "2D Screen Toggle-Taste",
        desc: "Tastatur-Taste zum Umschalten in den Kinomodus (-1 = aus)",
        type: "number",
        defaultVal: "-1",
      },
      {
        key: "VR_ToggleSlateGUIKey",
        name: "Slate GUI Toggle-Taste",
        desc: "Tastatur-Taste zum Umschalten von Unreal Slate (-1 = aus)",
        type: "number",
        defaultVal: "-1",
      },
    ],
  },

  {
    id: "uobject_hook",
    title: "UObjectHook & Spielobjekt-Erkennung",
    options: [
      {
        key: "UObjectHook_EnabledAtStartup",
        name: "UObjectHook beim Start aktivieren",
        desc: "Angeheftete Objekte und Waffen-Positionen beim Start automatisch anwenden",
        type: "boolean",
        defaultVal: "false",
      },
      {
        key: "UObjectHook_AttachLerpEnabled",
        name: "Objekt-Befestigung glätten (Attach Lerp)",
        desc: "Verhindert Ruckeln an Händen befestigter Waffen/Gegenstände",
        type: "boolean",
        defaultVal: "true",
      },
      {
        key: "UObjectHook_AttachLerpSpeed",
        name: "Attach Glättungs-Geschwindigkeit (Lerp Speed)",
        desc: "Höhere Werte = direktere Reaktion, niedrigere = weicher (Standard: 15.0)",
        type: "number",
        defaultVal: "15.0",
      },
      {
        key: "VR_AsynchronousScan",
        name: "Asynchroner Objekt-Scan",
        desc: "Objekt-Scanning ohne Einfrieren der Framerate im Hintergrund durchführen",
        type: "boolean",
        defaultVal: "true",
      },
      {
        key: "VR_LoadBlueprintCode",
        name: "Blueprint-Code laden",
        desc: "Erlaubt Auslesen von Blueprint-Funktionen für erweiterte Hooks",
        type: "boolean",
        defaultVal: "false",
      },
      {
        key: "UObjectHook_ToggleUObjectHookKey",
        name: "Toggle UObjectHook Taste",
        desc: "Keycode zum Umschalten von UObjectHook (-1 = aus)",
        type: "number",
        defaultVal: "-1",
      },
    ],
  },

  {
    id: "menu_gui",
    title: "UEVR Menü & In-Game GUI",
    options: [
      {
        key: "FrameworkConfig_MenuOpen",
        name: "Menü beim Spielstart geöffnet",
        desc: "UEVR-Menü sofort beim Starten des Spiels anzeigen",
        type: "boolean",
        defaultVal: "false",
      },
      {
        key: "FrameworkConfig_EnableL3R3Toggle",
        name: "L3 + R3 Controller-Shortcut",
        desc: "Menü durch gleichzeitiges Drücken beider Sticks öffnen/schließen",
        type: "boolean",
        defaultVal: "true",
      },
      {
        key: "FrameworkConfig_L3R3LongPress",
        name: "L3 + R3 Langer Tastendruck",
        desc: "Erfordert langes Gedrückthalten beider Sticks gegen versehentliches Öffnen",
        type: "boolean",
        defaultVal: "false",
      },
      {
        key: "FrameworkConfig_RememberMenuState",
        name: "Menü-Zustand merken (Remember Menu State)",
        desc: "Merkt sich den geöffnet/geschlossen Zustand beim Beenden und Neustart",
        type: "boolean",
        defaultVal: "false",
      },
      {
        key: "FrameworkConfig_AlwaysShowCursor",
        name: "Mauszeiger immer anzeigen",
        desc: "Cursor im UEVR-Menü dauerhaft sichtbar halten",
        type: "boolean",
        defaultVal: "false",
      },
      {
        key: "FrameworkConfig_AdvancedMode",
        name: "Erweiterter Expertenmodus (Advanced Mode)",
        desc: "Zusätzliche Entwickler- und Debug-Optionen im Ingame-Menü freischalten",
        type: "boolean",
        defaultVal: "true",
      },
      {
        key: "UI_Framework_WristUI",
        name: "Handgelenk-Menü (Wrist UI)",
        desc: "Heftet das UEVR-Menü an das Handgelenk des linken Controllers",
        type: "boolean",
        defaultVal: "false",
      },
      {
        key: "UI_Framework_FollowView",
        name: "Menü folgt Blickrichtung (Follow View)",
        desc: "Das UEVR-Menü bleibt zentriert vor dem Blickfeld",
        type: "boolean",
        defaultVal: "false",
      },
      {
        key: "UI_Framework_MouseEmulation",
        name: "Maus-Emulation im Menü",
        desc: "VR-Pointer emuliert physischen Mauszeiger für UI-Klicks",
        type: "boolean",
        defaultVal: "true",
      },
      {
        key: "UI_Framework_Distance",
        name: "Menü-Distanz (Distance)",
        desc: "Abstand des UEVR-Menü-Fensters in Metern (Standard ~1.75)",
        type: "number",
        defaultVal: "1.75",
      },
      {
        key: "UI_Framework_Size",
        name: "Menü-Größe (Scale)",
        desc: "Skalierung des UEVR-Menüs im VR-Raum (Standard ~2.0)",
        type: "number",
        defaultVal: "2.0",
      },
      {
        key: "FrameworkConfig_FontSize",
        name: "Menü-Schriftgröße",
        desc: "Schriftgröße der Menüeinträge in Pixeln (Standard: 16)",
        type: "number",
        defaultVal: "16",
      },
      {
        key: "FrameworkConfig_ImGuiTheme",
        name: "ImGui Farbschema (Theme)",
        desc: "Optische Farbgestaltung des Menüs",
        type: "select",
        options: [
          { value: "0", label: "0: Dark (Dunkles Theme)" },
          { value: "1", label: "1: Light (Helles Theme)" },
          { value: "2", label: "2: Classic (Klassisches Theme)" },
        ],
        defaultVal: "0",
      },
      {
        key: "FrameworkConfig_LogLevel",
        name: "Log-Level",
        desc: "Ausführlichkeit des Loggings in log.txt",
        type: "select",
        options: [
          { value: "0", label: "0: None (Aus)" },
          { value: "1", label: "1: Error (Nur Fehler)" },
          { value: "2", label: "2: Info (Standard)" },
          { value: "3", label: "3: Debug (Sehr ausführlich)" },
        ],
        defaultVal: "2",
      },
      {
        key: "FrameworkConfig_MenuKey",
        name: "Menü-Taste Keycode",
        desc: "Tastatur-Taste für das Menü (45 = Insert / Einfügen)",
        type: "number",
        defaultVal: "45",
      },
      {
        key: "FrameworkConfig_ShowCursorKey",
        name: "Cursor-Taste Keycode",
        desc: "Tastatur-Taste zum Einblenden des Mauszeigers (-1 = aus)",
        type: "number",
        defaultVal: "-1",
      },
    ],
  },

  {
    id: "compatibility_lua",
    title: "Kompatibilität & Skripte",
    options: [
      {
        key: "VR_Compatibility_AHUD",
        name: "AHUD Kompatibilität",
        desc: "Kompatibilitäts-Fix für Unreal AHUD-Rendering",
        type: "boolean",
        defaultVal: "false",
      },
      {
        key: "VR_Compatibility_SceneView",
        name: "SceneView Kompatibilität",
        desc: "Spezifischer Fix für SceneView Extensions",
        type: "boolean",
        defaultVal: "false",
      },
      {
        key: "VR_Compatibility_SkipPostInitProperties",
        name: "Skip PostInitProperties",
        desc: "Überspringt PostInitProperties-Aufrufe bei Abstürzen",
        type: "boolean",
        defaultVal: "false",
      },
      {
        key: "VR_Compatibility_SkipUObjectArrayInit",
        name: "Skip UObjectArrayInit",
        desc: "Überspringt UObjectArray-Initialisierung bei Abstürzen",
        type: "boolean",
        defaultVal: "false",
      },
      {
        key: "VR_Compatibility_SplitScreen",
        name: "SplitScreen Kompatibilität",
        desc: "Behebt Probleme bei lokalen Splitscreen-Spielen",
        type: "boolean",
        defaultVal: "false",
      },
      {
        key: "VR_UseFMallocSceneViewExtensions",
        name: "FMalloc SceneView Extensions",
        desc: "Verwendet FMalloc für SceneView Extensions bei Speicherfehlern",
        type: "boolean",
        defaultVal: "false",
      },
      {
        key: "LuaLoader_LogToDisk",
        name: "Lua-Logs auf Festplatte schreiben",
        desc: "Schreibt Skript-Ausgaben in Logdateien",
        type: "boolean",
        defaultVal: "false",
      },
    ],
  },
];

interface UevrStatus {
  versions: string[];
  active_injector_running: boolean;
  profiles_count: number;
  easy_injector_path?: string;
  latest_injector_path?: string;
  latest_injector_version?: string;
}

interface UevrLocalVersion {
  name: string;
  path: string;
  kind: "folder" | "archive";
  injector_path?: string | null;
  revision?: string | null;
  size_formatted: string;
  modified_timestamp: number;
  is_active: boolean;
}

interface UevrManagerInfo {
  active_injector_path?: string | null;
  active_version_name?: string | null;
  active_revision?: string | null;
  versions_dir: string;
  roaming_dir: string;
  run_as_admin: boolean;
  github_repo: string;
  nightly_repo: string;
  notes: string;
  injector_running: boolean;
  local_versions: UevrLocalVersion[];
}

// Same mapping as backend uevr_manager::folder_name_for_tag
const uevrFolderNameForTag = (tag: string): string => {
  const t = tag.trim();
  if (t.toLowerCase().startsWith("nightly-")) {
    const num = t.split("-")[1];
    if (num) return `UEVR Nightly ${num}`;
  }
  return `UEVR ${t.replace(/[<>:"/\\|?*]/g, "_")}`;
};

interface DashboardData {
  games: ModGame[];
  steam_games: SteamGame[];
  uevr_status: UevrStatus;
  vr_mods_root: string;
  user_metadata: Record<string, GameUserMetadata>;
}

type SortOption = "installed" | "last-played" | "rating" | "name-asc" | "name-desc" | "category" | "store";

export default function App() {
  const [data, setData] = useState<DashboardData | null>(null);
  const [setupInfo, setSetupInfo] = useState<InitialSetupInfo | null>(null);
  const [showSetupModal, setShowSetupModal] = useState<boolean>(false);
  const [setupModsRoot, setSetupModsRoot] = useState<string>("");
  const [setupUevrPath, setSetupUevrPath] = useState<string>("");
  const [setupAppdataMode, setSetupAppdataMode] = useState<"backup" | "skip">("backup");
  const [setupLoading, setSetupLoading] = useState<boolean>(false);
  const [loading, setLoading] = useState(true);
  const [search, setSearch] = useState("");
  const [activeFilters, setActiveFilters] = useState<Set<string>>(new Set());

  const FILTER_GROUPS: Record<string, string[]> = {
    STATUS: [
      "STATUS_MOD_INSTALLED",
      "STATUS_GAME_INSTALLED",
      "STATUS_NOT_INSTALLED",
      "STATUS_NOT_OWNED"
    ],
    STORE: [
      "STORE_STEAM",
      "STORE_EPIC",
      "STORE_NONE"
    ],
    CATEGORY: [
      "CAT_UEVR",
      "CAT_STANDALONE",
      "CAT_PRAYDOG",
      "CAT_LUKEROSS",
      "CAT_VRGIN",
      "CAT_UUVR"
    ],
    INPUT: [
      "MOTION_CONTROLLERS",
      "GAMEPAD"
    ],
    DOF: [
      "SIX_DOF",
      "THREE_DOF"
    ],
    PERSPECTIVE: [
      "FIRST_PERSON",
      "THIRD_PERSON"
    ],
    FAVORITES: [
      "FAVORITES"
    ],
    RATING: [
      "RATING_1",
      "RATING_2",
      "RATING_3",
      "RATING_4",
      "RATING_5"
    ]
  };

  const isFilterActive = (filterId: string) => {
    if (filterId === "ALL") return activeFilters.size === 0;
    return activeFilters.has(filterId);
  };

  const setOrToggleFilter = (filterId: string) => {
    if (filterId === "ALL") {
      setActiveFilters(new Set());
      return;
    }

    setActiveFilters((prev) => {
      const next = new Set(prev);
      if (next.has(filterId)) {
        next.delete(filterId);
      } else {
        const groupEntry = Object.entries(FILTER_GROUPS).find(([, ids]) => ids.includes(filterId));
        if (groupEntry) {
          for (const siblingId of groupEntry[1]) {
            next.delete(siblingId);
          }
        }
        next.add(filterId);
      }
      return next;
    });
  };

  const [selectedGame, setSelectedGame] = useState<ModGame | null>(null);
  const selectedGameIdRef = useRef<string | null>(null);
  selectedGameIdRef.current = selectedGame?.id ?? null;

  // ===== Neue UEVR-Profile in AppData (ohne Sicherung im Mod-Ordner) =====
  const [newProfiles, setNewProfiles] = useState<NewRoamingProfile[]>([]);
  const [showNewProfiles, setShowNewProfiles] = useState(false);
  const [newProfilePick, setNewProfilePick] = useState<Set<string>>(new Set());
  const [newProfileNames, setNewProfileNames] = useState<Record<string, string>>({});
  const [newProfileBusy, setNewProfileBusy] = useState(false);
  const newProfileCheckRef = useRef(false);
  const notifiedNewProfilesRef = useRef(0);
  const [newProfileAttentionKey, setNewProfileAttentionKey] = useState(0);
  const [newProfileIgnoredCount, setNewProfileIgnoredCount] = useState(0);

  const checkNewProfiles = async (games: ModGame[]): Promise<NewRoamingProfile[] | null> => {
    if (newProfileCheckRef.current) return null;
    newProfileCheckRef.current = true;
    try {
      const known = games
        .filter((g) => g.category === "UEVR")
        .map((g) => ({ name: g.name, active_profile_path: g.active_profile_path || null }));
      const list = await invoke<NewRoamingProfile[]>("get_new_roaming_profiles", { known });
      setNewProfiles((prev) => (JSON.stringify(prev) === JSON.stringify(list) ? prev : list));
      // Announce only when there are more new profiles than the user has already been told about
      if (list.length > notifiedNewProfilesRef.current) {
        setNewProfileAttentionKey((k) => k + 1);
        showNotification(
          list.length === 1
            ? tr("1 neues UEVR-Profil in AppData gefunden – oben auf den gelben Hinweis klicken, um sie zu sichern.")
            : tr("{n} neue UEVR-Profile in AppData gefunden – oben auf den gelben Hinweis klicken, um sie zu sichern.", { n: list.length })
        );
      }
      notifiedNewProfilesRef.current = list.length;
      invoke<number>("get_ignored_roaming_count")
        .then((n) => setNewProfileIgnoredCount(n))
        .catch(() => {});
      return list;
    } catch (err) {
      console.warn("Prüfung auf neue UEVR-Profile fehlgeschlagen:", err);
      return null;
    } finally {
      newProfileCheckRef.current = false;
    }
  };

  const openNewProfilesDialog = () => {
    setNewProfilePick(new Set(newProfiles.map((p) => p.roaming_name)));
    setNewProfileNames(Object.fromEntries(newProfiles.map((p) => [p.roaming_name, p.suggested_name])));
    setShowNewProfiles(true);
    invoke<number>("get_ignored_roaming_count")
      .then((n) => setNewProfileIgnoredCount(n))
      .catch(() => setNewProfileIgnoredCount(0));
  };

  const importProfiles = async (names: string[]) => {
    const items = newProfiles
      .filter((p) => names.includes(p.roaming_name))
      .map((p) => ({
        roaming_name: p.roaming_name,
        target_name: (newProfileNames[p.roaming_name] || p.suggested_name).trim(),
      }));
    if (items.length === 0) return;
    setNewProfileBusy(true);
    try {
      const msg = await invoke<string>("import_roaming_profiles", { items });
      showNotification(msg);
      const res = await refreshData(true, true);
      const list = res ? await checkNewProfiles(res.games) : null;
      // keep the dialog open while profiles remain, otherwise close it
      if (!list || list.length === 0) setShowNewProfiles(false);
      setNewProfilePick((prev) => {
        const next = new Set(prev);
        names.forEach((n) => next.delete(n));
        return next;
      });
    } catch (err) {
      alert(tr("Fehler beim Sichern der Profile: ") + err);
    } finally {
      setNewProfileBusy(false);
    }
  };

  const ignoreProfiles = async (names: string[]) => {
    if (names.length === 0) return;
    if (
      names.length > 1 &&
      !window.confirm(
        tr("{n} Profile ausblenden?\n\nSie werden nicht mehr angeboten (AppData bleibt unverändert). Über „Ausgeblendete wieder einblenden“ lassen sie sich jederzeit zurückholen.", { n: names.length })
      )
    ) {
      return;
    }
    setNewProfileBusy(true);
    try {
      await invoke("ignore_roaming_profiles", { names });
      showNotification(tr("{n} Profil(e) ausgeblendet – werden nicht mehr angeboten.", { n: names.length }));
      setNewProfileIgnoredCount((c) => c + names.length);
      const remaining = newProfiles.filter((p) => !names.includes(p.roaming_name));
      setNewProfiles(remaining);
      notifiedNewProfilesRef.current = remaining.length;
      setNewProfilePick((prev) => {
        const next = new Set(prev);
        names.forEach((n) => next.delete(n));
        return next;
      });
      if (remaining.length === 0) setShowNewProfiles(false);
    } catch (err) {
      alert(tr("Fehler beim Speichern: ") + err);
    } finally {
      setNewProfileBusy(false);
    }
  };

  const deleteProfiles = async (names: string[]) => {
    if (names.length === 0) return;
    const label = names.length === 1 ? `„${names[0]}“` : tr("{n} Profile", { n: names.length });
    if (
      !window.confirm(
        tr("{label} aus AppData löschen?\n\nDie Ordner in %APPDATA%\\UnrealVRMod werden nach „VR Mods\\Trash\\06_Deleted_UEVR_Profiles“ verschoben (wiederherstellbar). UEVR verliert damit die aktuelle Konfiguration dieser Spiele.", { label })
      )
    ) {
      return;
    }
    setNewProfileBusy(true);
    try {
      const msg = await invoke<string>("delete_roaming_profiles", { names });
      showNotification(msg);
      const remaining = newProfiles.filter((p) => !names.includes(p.roaming_name));
      setNewProfiles(remaining);
      notifiedNewProfilesRef.current = remaining.length;
      setNewProfilePick((prev) => {
        const next = new Set(prev);
        names.forEach((n) => next.delete(n));
        return next;
      });
      if (remaining.length === 0) setShowNewProfiles(false);
      checkNewProfiles(latestDataRef.current?.games ?? []);
    } catch (err) {
      alert(tr("Fehler beim Löschen: ") + err);
    } finally {
      setNewProfileBusy(false);
    }
  };

  const resetIgnoredProfiles = async () => {
    try {
      const n = await invoke<number>("reset_ignored_roaming_profiles");
      setNewProfileIgnoredCount(0);
      notifiedNewProfilesRef.current = Number.MAX_SAFE_INTEGER; // no extra toast, the dialog is open
      const list = await checkNewProfiles(latestDataRef.current?.games ?? []);
      if (list) {
        setNewProfilePick(new Set(list.map((p) => p.roaming_name)));
        setNewProfileNames(Object.fromEntries(list.map((p) => [p.roaming_name, p.suggested_name])));
      }
      showNotification(tr("{n} ausgeblendete Profil(e) wieder eingeblendet.", { n }));
    } catch (err) {
      alert(tr("Fehler beim Zurücksetzen: ") + err);
    }
  };

  const handlePickVrModsFolder = async () => {
    try {
      const selected = await invoke<string | null>("pick_folder_dialog", {
        title: tr("VR Mods Hauptordner auswählen"),
        initialDir: data?.vr_mods_root || "C:\\Users\\eisen\\Downloads\\VR Mods"
      });
      if (!selected) return;
      const msg = await invoke<string>("set_custom_vr_mods_root", { path: selected.trim() });
      showNotification(msg);
      refreshData(true);
    } catch (err) {
      alert(tr("Fehler bei der Ordnerauswahl: ") + err);
    }
  };

  const handlePickUevrExecutable = async () => {
    try {
      const selected = await invoke<string | null>("pick_file_dialog", {
        title: tr("UEVRInjector.exe auswählen"),
        initialDir: data?.uevr_status.latest_injector_path || data?.vr_mods_root || null,
        filterName: "UEVR Injector (*.exe)",
        filterSpec: "*.exe"
      });
      if (!selected) return;
      const msg = await invoke<string>("set_custom_uevr_path", { path: selected.trim() });
      showNotification(msg);
      refreshData(true);
      loadUevrManagerInfo();
    } catch (err) {
      alert(tr("Fehler bei der Dateiauswahl: ") + err);
    }
  };

  // ===== UEVR Manager (Detailbereich) =====
  const [showUevrManager, setShowUevrManager] = useState(false);
  const [uevrInfo, setUevrInfo] = useState<UevrManagerInfo | null>(null);
  const [uevrTab, setUevrTab] = useState<"readme" | "notes" | "source">("source");
  const [uevrReadme, setUevrReadme] = useState("");
  const [uevrReadmeLoading, setUevrReadmeLoading] = useState(false);
  const [uevrNotesText, setUevrNotesText] = useState("");
  const [uevrEditingRepo, setUevrEditingRepo] = useState(false);
  const [uevrRepoInput, setUevrRepoInput] = useState("");
  const [uevrStableReleases, setUevrStableReleases] = useState<GitHubReleaseInfo[]>([]);
  const [uevrNightlyReleases, setUevrNightlyReleases] = useState<GitHubReleaseInfo[]>([]);
  const [uevrStableError, setUevrStableError] = useState<string | null>(null);
  const [uevrNightlyError, setUevrNightlyError] = useState<string | null>(null);
  const [uevrReleasesLoading, setUevrReleasesLoading] = useState(false);
  const [uevrBusyKey, setUevrBusyKey] = useState<string | null>(null);
  const [uevrExpandedNotes, setUevrExpandedNotes] = useState<string | null>(null);

  const loadUevrManagerInfo = async () => {
    try {
      const info = await invoke<UevrManagerInfo>("get_uevr_manager_info");
      setUevrInfo(info);
      return info;
    } catch (err) {
      console.warn("UEVR Manager Info konnte nicht geladen werden:", err);
      return null;
    }
  };

  const loadUevrReleases = async (info: UevrManagerInfo, forceRefresh = false) => {
    setUevrReleasesLoading(true);
    const [stable, nightly] = await Promise.allSettled([
      invoke<GitHubReleaseInfo[]>("get_github_releases", { repo: info.github_repo, perPage: 5, forceRefresh }),
      invoke<GitHubReleaseInfo[]>("get_github_releases", { repo: info.nightly_repo, perPage: 10, forceRefresh }),
    ]);
    if (stable.status === "fulfilled") {
      setUevrStableReleases(stable.value);
      setUevrStableError(null);
    } else {
      setUevrStableReleases([]);
      setUevrStableError(String(stable.reason));
    }
    if (nightly.status === "fulfilled") {
      setUevrNightlyReleases(nightly.value);
      setUevrNightlyError(null);
    } else {
      setUevrNightlyReleases([]);
      setUevrNightlyError(String(nightly.reason));
    }
    setUevrReleasesLoading(false);
  };

  const loadUevrReadme = async (repo: string) => {
    setUevrReadmeLoading(true);
    try {
      const text = await invoke<string>("get_github_readme", { repo });
      setUevrReadme(text || "");
    } catch {
      setUevrReadme("");
    } finally {
      setUevrReadmeLoading(false);
    }
  };

  const openUevrManager = async () => {
    if (showUevrManager) {
      setShowUevrManager(false);
      return;
    }
    setSelectedGame(null);
    setShowUevrManager(true);
    setUevrTab("source");
    setUevrEditingRepo(false);
    const info = await loadUevrManagerInfo();
    if (info) {
      setUevrNotesText(info.notes || "");
      setUevrRepoInput(info.github_repo);
      loadUevrReleases(info);
      loadUevrReadme(info.github_repo);
    }
  };

  const saveUevrSettings = async (partial: { runAsAdmin?: boolean; githubRepo?: string; notes?: string }) => {
    await invoke("save_uevr_manager_settings", {
      runAsAdmin: partial.runAsAdmin ?? null,
      githubRepo: partial.githubRepo ?? null,
      notes: partial.notes ?? null,
    });
    return loadUevrManagerInfo();
  };

  const saveUevrRepo = async () => {
    const clean = uevrRepoInput
      .trim()
      .replace(/^https?:\/\/github\.com\//i, "")
      .replace(/^\/+/, "")
      .replace(/\/+$/, "");
    try {
      const info = await saveUevrSettings({ githubRepo: clean });
      setUevrEditingRepo(false);
      showNotification(tr("UEVR GitHub-Link gespeichert!"));
      if (info) {
        setUevrRepoInput(info.github_repo);
        loadUevrReleases(info, true);
        loadUevrReadme(info.github_repo);
      }
    } catch (err) {
      alert(tr("Fehler beim Speichern: ") + err);
    }
  };

  const activateUevrVersion = async (injectorPath: string, label: string) => {
    try {
      await invoke<string>("set_custom_uevr_path", { path: injectorPath });
      showNotification(tr("\"{label}\" ist jetzt die aktive UEVR-Version.", { label }));
      await loadUevrManagerInfo();
      refreshData();
    } catch (err) {
      alert(tr("Fehler beim Aktivieren der Version: ") + err);
    }
  };

  const extractUevrArchive = async (v: UevrLocalVersion) => {
    setUevrBusyKey(v.path);
    try {
      const folder = await invoke<string>("extract_uevr_archive", { archivePath: v.path });
      showNotification(tr("\"{name}\" entpackt nach {folder}.", { name: v.name, folder: folder.split(/[\\/]/).pop() }));
      await loadUevrManagerInfo();
    } catch (err) {
      alert(tr("Fehler beim Entpacken: ") + err);
    } finally {
      setUevrBusyKey(null);
    }
  };

  const downloadUevrRelease = async (release: GitHubReleaseInfo) => {
    const asset =
      release.assets.find((a) => a.name.toLowerCase().endsWith(".zip")) || release.assets[0];
    if (!asset) {
      alert(tr("Dieses Release enthält keine herunterladbare Datei."));
      return;
    }
    setUevrBusyKey(release.tag_name);
    try {
      const folder = await invoke<string>("download_uevr_release", {
        downloadUrl: asset.download_url,
        fileName: asset.name,
        tagName: release.tag_name,
      });
      showNotification(tr("\"{folder}\" heruntergeladen und entpackt.", { folder }));
      await loadUevrManagerInfo();
    } catch (err) {
      alert(tr("Fehler beim Herunterladen von UEVR: ") + err);
    } finally {
      setUevrBusyKey(null);
    }
  };

  const handleCompleteSetup = async () => {
    if (!setupModsRoot.trim()) {
      alert(tr("Bitte gib einen Pfad für den VR Mods Ordner an."));
      return;
    }
    setSetupLoading(true);
    try {
      const msg = await invoke<string>("complete_initial_setup", {
        modsRoot: setupModsRoot.trim(),
        uevrPath: setupUevrPath.trim() ? setupUevrPath.trim() : null,
        appdataMode: setupInfo && setupInfo.appdata_profiles_count > 0 ? setupAppdataMode : "none",
      });
      setShowSetupModal(false);
      showNotification(msg);
      refreshData(true);
    } catch (err) {
      alert(tr("Fehler bei der Ersteinrichtung: ") + err);
    } finally {
      setSetupLoading(false);
    }
  };

  const handleUpdateUevrSourceZip = async (game: ModGame) => {
    try {
      const msg = await invoke<string>("update_uevr_source_zip", {
        folderPath: game.folder_path,
        gameName: game.name,
      });
      showNotification(msg);
      await refreshData(true);
    } catch (err) {
      alert(tr("Fehler beim Aktualisieren des Source-ZIP: ") + err);
    }
  };
  const [deleteModTarget, setDeleteModTarget] = useState<ModGame | null>(null);
  const [deletePreview, setDeletePreview] = useState<DeletePreview | null>(null);
  const [selectedGameIds, setSelectedGameIds] = useState<Set<string>>(new Set());
  const [lastSelectedId, setLastSelectedId] = useState<string | null>(null);
  const [bulkDeleteModalOpen, setBulkDeleteModalOpen] = useState(false);
  const [bulkDeleting, setBulkDeleting] = useState(false);
  const [bulkLoading, setBulkLoading] = useState(false);
  const [bulkGamePreviews, setBulkGamePreviews] = useState<Record<string, BulkGameItemState>>({});
  const [deleteLoading, setDeleteLoading] = useState(false);
  const [deleteBusy, setDeleteBusy] = useState(false);
  const [deleteInstallSelected, setDeleteInstallSelected] = useState(true);
  const [selectedSourceFiles, setSelectedSourceFiles] = useState<Set<string>>(new Set());
  const [selectedAppdataFiles, setSelectedAppdataFiles] = useState<Set<string>>(new Set());
  const [overwriteTarget, setOverwriteTarget] = useState<{ game: ModGame; archiveRelPath?: string } | null>(null);
  const [switchVersionTarget, setSwitchVersionTarget] = useState<{ game: ModGame; file: ModFileInfo } | null>(null);
  const [selectedTab, setSelectedTab] = useState<"guide" | "uevr_config" | "notes" | "files">("guide");
  const [uevrConfigFilter, setUevrConfigFilter] = useState("");
  const [statusMessage, setStatusMessage] = useState<string>("");
  const [installingGameId, setInstallingGameId] = useState<string | null>(null);
  const [installingGameName, setInstallingGameName] = useState<string | null>(null);
  const [sortBy, setSortBy] = useState<SortOption>(() => {
    try {
      return (localStorage.getItem("vrmm_sort_by") as SortOption) || "installed";
    } catch {
      return "installed";
    }
  });
  const [guideContent, setGuideContent] = useState<string>("");
  const [guideLoading, setGuideLoading] = useState(false);

  // GitHub Release state (for Source -> GitHub section)
  const [githubRelease, setGithubRelease] = useState<GitHubReleaseInfo | null>(null);
  const [githubReleaseLoading, setGithubReleaseLoading] = useState(false);
  const [githubReleaseError, setGithubReleaseError] = useState<string | null>(null);
  const [downloadingAssetUrl, setDownloadingAssetUrl] = useState<string | null>(null);
  const [showReleaseNotes, setShowReleaseNotes] = useState(false);
  const activeReleaseRepoRef = useRef<string>("");

  // UEVR Config state
  const [uevrConfigMap, setUevrConfigMap] = useState<Record<string, string>>({});
  const [uevrRawText, setUevrRawText] = useState<string>("");
  const [uevrConfigLoading, setUevrConfigLoading] = useState(false);
  const [configSaveSuccess, setConfigSaveSuccess] = useState(false);

  // User metadata local edit state
  const [personalNoteText, setPersonalNoteText] = useState("");
  const [launchArgsText, setLaunchArgsText] = useState("");
  const [isEditingGithub, setIsEditingGithub] = useState(false);
  const [customGithubInput, setCustomGithubInput] = useState("");
  const [actionSuccessMessage, setActionSuccessMessage] = useState<string | null>(null);

  // Theme state: "dark" | "light"
  const [theme, setTheme] = useState<"dark" | "light">(() => {
    try {
      return (localStorage.getItem("vrmm_theme") as "dark" | "light") || "dark";
    } catch {
      return "dark";
    }
  });

  // Language: "de" | "en" (stored per user; default = system language)
  const [lang, setLang] = useState<Lang>(() => detectLang());
  // tr() reads the module-level language: keep it in step with the state on every render
  setCurrentLang(lang);
  useEffect(() => {
    document.documentElement.lang = lang;
    invoke("set_language", { lang }).catch(() => {});
  }, [lang]);
  const toggleLang = () => {
    setLang((prev) => {
      const next: Lang = prev === "de" ? "en" : "de";
      storeLang(next);
      setCurrentLang(next);
      return next;
    });
  };

  const toggleTheme = () => {
    setTheme((prev) => {
      const next = prev === "dark" ? "light" : "dark";
      try {
        localStorage.setItem("vrmm_theme", next);
      } catch {}
      return next;
    });
  };

  useEffect(() => {
    if (theme === "light") {
      document.documentElement.classList.add("theme-light");
      document.body.classList.add("theme-light");
    } else {
      document.documentElement.classList.remove("theme-light");
      document.body.classList.remove("theme-light");
    }
  }, [theme]);

  // Global fast & reliable tooltip system
  const [globalTooltip, setGlobalTooltip] = useState<{
    visible: boolean;
    text: string;
    x: number;
    y: number;
    placement: "top" | "bottom";
  }>({
    visible: false,
    text: "",
    x: 0,
    y: 0,
    placement: "top",
  });

  const tooltipTimerRef = useRef<number | null>(null);
  const activeTooltipTargetRef = useRef<HTMLElement | null>(null);
  const lastTooltipTimeRef = useRef<number>(0);

  useEffect(() => {
    const handleMouseOver = (e: MouseEvent) => {
      const target = (e.target as HTMLElement | null)?.closest?.<HTMLElement>("[data-tooltip], [title]");
      if (!target) {
        if (activeTooltipTargetRef.current) {
          activeTooltipTargetRef.current = null;
          if (tooltipTimerRef.current) clearTimeout(tooltipTimerRef.current);
          setGlobalTooltip((prev) => (prev.visible ? { ...prev, visible: false } : prev));
        }
        return;
      }

      // If title exists, move to data-tooltip to avoid native OS tooltip delay and double rendering
      const titleAttr = target.getAttribute("title");
      if (titleAttr) {
        target.setAttribute("data-tooltip", titleAttr);
        target.removeAttribute("title");
      }

      const text = target.getAttribute("data-tooltip");
      if (!text || !text.trim()) {
        if (activeTooltipTargetRef.current) {
          activeTooltipTargetRef.current = null;
          if (tooltipTimerRef.current) clearTimeout(tooltipTimerRef.current);
          setGlobalTooltip((prev) => (prev.visible ? { ...prev, visible: false } : prev));
        }
        return;
      }

      // If already on this target and showing it, do nothing
      if (activeTooltipTargetRef.current === target) return;

      activeTooltipTargetRef.current = target;
      if (tooltipTimerRef.current) clearTimeout(tooltipTimerRef.current);

      const show = () => {
        if (!target.isConnected) return;
        const rect = target.getBoundingClientRect();
        if (rect.width === 0 && rect.height === 0) return;

        const placement = rect.top < 48 ? "bottom" : "top";
        const x = Math.max(16, Math.min(window.innerWidth - 16, rect.left + rect.width / 2));
        const y = placement === "top" ? rect.top - 6 : rect.bottom + 6;
        setGlobalTooltip({
          visible: true,
          text: text.trim(),
          x,
          y,
          placement,
        });
        lastTooltipTimeRef.current = Date.now();
      };

      // Fast response: if another tooltip was shown recently (< 400ms), show almost immediately (30ms), else 160ms delay
      const delay = Date.now() - lastTooltipTimeRef.current < 400 ? 30 : 160;
      tooltipTimerRef.current = window.setTimeout(show, delay);
    };

    const handleMouseOut = (e: MouseEvent) => {
      const related = e.relatedTarget as HTMLElement | null;
      if (activeTooltipTargetRef.current && (!related || !activeTooltipTargetRef.current.contains(related))) {
        activeTooltipTargetRef.current = null;
        if (tooltipTimerRef.current) clearTimeout(tooltipTimerRef.current);
        setGlobalTooltip((prev) => (prev.visible ? { ...prev, visible: false } : prev));
      }
    };

    const handleDismiss = () => {
      activeTooltipTargetRef.current = null;
      if (tooltipTimerRef.current) clearTimeout(tooltipTimerRef.current);
      setGlobalTooltip((prev) => (prev.visible ? { ...prev, visible: false } : prev));
    };

    document.addEventListener("mouseover", handleMouseOver, true);
    document.addEventListener("mouseout", handleMouseOut, true);
    document.addEventListener("mousedown", handleDismiss, true);
    window.addEventListener("scroll", handleDismiss, true);

    return () => {
      document.removeEventListener("mouseover", handleMouseOver, true);
      document.removeEventListener("mouseout", handleMouseOut, true);
      document.removeEventListener("mousedown", handleDismiss, true);
      window.removeEventListener("scroll", handleDismiss, true);
      if (tooltipTimerRef.current) clearTimeout(tooltipTimerRef.current);
    };
  }, []);

  const notificationTimerRef = useRef<number | null>(null);
  const showNotification = (msg: string) => {
    if (notificationTimerRef.current) {
      window.clearTimeout(notificationTimerRef.current);
    }
    setActionSuccessMessage(msg);
    notificationTimerRef.current = window.setTimeout(() => {
      setActionSuccessMessage(null);
      notificationTimerRef.current = null;
    }, 4000);
  };

  const installingModRef = useRef(false);
  const lastFocusSyncRef = useRef(0);
  const latestDataRef = useRef<DashboardData | null>(null);
  const metadataWriteSeqRef = useRef(0);
  const pendingMetaOverridesRef = useRef<Record<string, GameUserMetadata>>({});
  const initialSelectionRestoredRef = useRef(false);
  const pendingCenterGameIdRef = useRef<string | null>(null);

  useEffect(() => {
    latestDataRef.current = data;
  }, [data]);

  useEffect(() => {
    try {
      localStorage.setItem("vrmm_sort_by", sortBy);
    } catch {}
  }, [sortBy]);

  useEffect(() => {
    if (!initialSelectionRestoredRef.current) return;
    try {
      if (selectedGame) {
        localStorage.setItem(
          "vrmm_selected_game",
          JSON.stringify({
            id: selectedGame.id,
            name: selectedGame.name,
            appId: selectedGame.matched_steam_app_id || null,
          })
        );
      } else {
        localStorage.removeItem("vrmm_selected_game");
      }
    } catch {}
  }, [selectedGame]);

  const refreshData = async (forceRefresh = false, silent = false): Promise<DashboardData | null> => {
    if (!silent) {
      setLoading(true);
      setStatusMessage(forceRefresh ? tr("Aktualisiere Daten & Bibliotheken...") : tr("Lade Mod-Manager..."));
    }
    const seqBefore = metadataWriteSeqRef.current;
    try {
      const res = await invoke<DashboardData>("scan_all", { forceRefresh });
      setData((prev) => {
        const mergedMeta = { ...res.user_metadata };
        if (prev && metadataWriteSeqRef.current !== seqBefore) {
          Object.assign(mergedMeta, prev.user_metadata);
        }
        Object.assign(mergedMeta, pendingMetaOverridesRef.current);
        const nextData: DashboardData = {
          ...res,
          user_metadata: mergedMeta,
        };
        // Unchanged result (typical for focus refresh): keep the old object so the
        // big table and the detail effects don't re-render / reload for nothing.
        if (prev && JSON.stringify(prev) === JSON.stringify(nextData)) {
          latestDataRef.current = prev;
          return prev;
        }
        latestDataRef.current = nextData;
        return nextData;
      });
      if (!silent) {
        setStatusMessage("");
      }
      checkNewProfiles(res.games);

      if (!initialSelectionRestoredRef.current) {
        initialSelectionRestoredRef.current = true;
        try {
          const rawSaved = localStorage.getItem("vrmm_selected_game");
          if (rawSaved) {
            const parsed = JSON.parse(rawSaved) as { id?: string; name?: string; appId?: string | null };
            const savedNorm = (parsed.name || "").trim().toLowerCase();
            const restored =
              (parsed.id ? res.games.find((g) => g.id === parsed.id) : undefined) ||
              res.games.find(
                (g) =>
                  (parsed.appId && g.matched_steam_app_id === parsed.appId) ||
                  (savedNorm.length > 0 && g.name.trim().toLowerCase() === savedNorm)
              );
            if (restored) {
              pendingCenterGameIdRef.current = restored.id;
              setSelectedGame(restored);
              setSelectedTab(restored.category === "UEVR" ? "uevr_config" : "guide");
              return res;
            }
          }
        } catch {}
      }

      setSelectedGame((prev) => {
        if (!prev) return null;
        const exact = res.games.find((g) => g.id === prev.id);
        if (exact) return JSON.stringify(exact) === JSON.stringify(prev) ? prev : exact;
        const prevNorm = prev.name.trim().toLowerCase();
        const moved = res.games.find(
          (g) =>
            (prev.matched_steam_app_id && g.matched_steam_app_id === prev.matched_steam_app_id) ||
            g.name.trim().toLowerCase() === prevNorm
        );
        if (moved) {
          pendingCenterGameIdRef.current = moved.id;
          return moved;
        }
        return null;
      });
      return res;
    } catch (err) {
      console.error(err);
      if (!silent) {
        setStatusMessage(tr("Fehler beim Scannen: ") + String(err));
      }
      return null;
    } finally {
      if (!silent) {
        setLoading(false);
      }
    }
  };

  useEffect(() => {
    invoke<InitialSetupInfo>("get_setup_status")
      .then((info) => {
        setSetupInfo(info);
        if (!info.is_configured) {
          setSetupModsRoot(info.current_vr_mods_root || "");
          setSetupUevrPath(info.current_uevr_path || "");
          setSetupAppdataMode("backup"); // preselected whenever profiles were found
          setShowSetupModal(true);
        }
      })
      .catch((e) => console.error("Setup status check failed:", e));
    refreshData();

    const handleWindowFocus = () => {
      if (installingModRef.current) return;
      const now = Date.now();
      if (now - lastFocusSyncRef.current < 2000) return;
      lastFocusSyncRef.current = now;
      refreshData(false, true);
    };
    window.addEventListener("focus", handleWindowFocus);
    return () => {
      window.removeEventListener("focus", handleWindowFocus);
    };
  }, []);

  useEffect(() => {
    if (!selectedGame) {
      setGuideContent("");
      setUevrConfigMap({});
      setUevrRawText("");
      setPersonalNoteText("");
      setLaunchArgsText("");
      setIsEditingGithub(false);
      setCustomGithubInput("");
      setGithubRelease(null);
      setGithubReleaseError(null);
      setShowReleaseNotes(false);
      activeReleaseRepoRef.current = "";
      return;
    }

    const meta = data?.user_metadata[selectedGame.id];
    setPersonalNoteText(meta?.user_notes || "");
    const initialLaunchArgs =
      meta?.launch_arguments && meta.launch_arguments.trim().length > 0
        ? meta.launch_arguments
        : selectedGame.store_launch_args || "";
    setLaunchArgsText(initialLaunchArgs);
    setIsEditingGithub(false);
    setCustomGithubInput(meta?.custom_github_repo || selectedGame.github_repo || "");

    loadReadme(selectedGame);

    if (selectedGame.category === "UEVR" && (selectedGame.active_profile_path || selectedGame.is_mod_installed)) {
      loadUevrConfig(selectedGame.folder_path, selectedGame.name);
    } else {
      setUevrRawText("");
      setUevrConfigMap({});
    }
  }, [selectedGame?.id, data?.user_metadata]);

  const saveLaunchArgs = async () => {
    if (!selectedGame) return;
    await updateGameMeta(selectedGame.id, {
      launch_arguments: launchArgsText.trim()
    });
    showNotification(tr("Startparameter gespeichert!"));
  };

  const saveGithubRepo = async () => {
    if (!selectedGame) return;
    const cleanRepo = customGithubInput
      .trim()
      .replace(/^https?:\/\/github\.com\//i, "")
      .replace(/^\/+/, "")
      .replace(/\/+$/, "");
    await updateGameMeta(selectedGame.id, {
      custom_github_repo: cleanRepo || undefined
    });
    setIsEditingGithub(false);
    setGithubRelease(null);
    setGithubReleaseError(null);
    showNotification(tr("GitHub-Link gespeichert!"));
    refreshData();
    if (selectedTab === "files" && cleanRepo) {
      loadGithubRelease(cleanRepo, true);
    }
  };

  const loadGithubRelease = async (repo: string, forceRefresh = false) => {
    const clean = repo.trim();
    if (!clean) {
      setGithubRelease(null);
      setGithubReleaseError(null);
      return;
    }
    activeReleaseRepoRef.current = clean;
    setGithubReleaseLoading(true);
    setGithubReleaseError(null);
    try {
      const info = await invoke<GitHubReleaseInfo>("get_github_release", {
        repo: clean,
        forceRefresh,
      });
      if (activeReleaseRepoRef.current === clean) {
        setGithubRelease(info);
      }
    } catch (err) {
      if (activeReleaseRepoRef.current === clean) {
        setGithubRelease(null);
        setGithubReleaseError(String(err));
      }
    } finally {
      if (activeReleaseRepoRef.current === clean) {
        setGithubReleaseLoading(false);
      }
    }
  };

  const handleDownloadGithubAsset = async (
    game: ModGame,
    asset: GitHubReleaseAsset,
    tagName: string
  ) => {
    setDownloadingAssetUrl(asset.download_url);
    try {
      const savedFileName = await invoke<string>("download_github_release", {
        downloadUrl: asset.download_url,
        fileName: asset.name,
        tagName: tagName || null,
        folderPath: game.folder_path,
        matchedSteamPath: game.matched_steam_path || null,
        gameName: game.name,
        category: game.category,
      });
      await updateGameMeta(game.id, {
        selected_source_archive: savedFileName,
      });
      await refreshData(true);
      showNotification(tr("\"{file}\" heruntergeladen und unter Lokal abgelegt.", { file: savedFileName }));
    } catch (err) {
      alert(tr("Fehler beim Herunterladen des GitHub-Releases: ") + err);
    } finally {
      setDownloadingAssetUrl(null);
    }
  };

  useEffect(() => {
    setGithubRelease(null);
    setGithubReleaseError(null);
    setShowReleaseNotes(false);
    // Spiel-Details und UEVR Manager teilen sich den rechten Detailbereich
    if (selectedGame) setShowUevrManager(false);
  }, [selectedGame?.id]);

  useEffect(() => {
    if (selectedTab !== "files" || !selectedGame) return;
    const repo =
      data?.user_metadata[selectedGame.id]?.custom_github_repo ||
      selectedGame.github_repo ||
      "";
    if (repo.trim()) {
      loadGithubRelease(repo.trim(), false);
    } else {
      setGithubRelease(null);
      setGithubReleaseError(null);
    }
  }, [
    selectedTab,
    selectedGame?.id,
    selectedGame?.github_repo,
    data?.user_metadata?.[selectedGame?.id || ""]?.custom_github_repo,
  ]);

  // Launch parameters the mod docs ask for (local docs, readmes in archives, GitHub README)
  const [modHints, setModHints] = useState<ModHints | null>(null);
  useEffect(() => {
    if (!selectedGame || selectedGame.category === "UEVR") {
      setModHints(null);
      return;
    }
    const gameId = selectedGame.id;
    let cancelled = false;
    invoke<ModHints>("get_mod_hints", {
      folderPath: selectedGame.folder_path,
      extraText: guideContent || null,
    })
      .then((h) => {
        if (!cancelled && selectedGameIdRef.current === gameId) setModHints(h);
      })
      .catch(() => {
        if (!cancelled) setModHints(null);
      });
    return () => {
      cancelled = true;
    };
  }, [selectedGame?.id, guideContent]);

  const applyHintArgs = async (missing: string[]) => {
    if (!selectedGame || missing.length === 0) return;
    const next = `${launchArgsText} ${missing.join(" ")}`.trim();
    setLaunchArgsText(next);
    await updateGameMeta(selectedGame.id, { launch_arguments: next });
    showNotification(tr("Startparameter aus der Anleitung übernommen und gespeichert."));
  };

  const loadReadme = async (game: ModGame) => {
    setGuideLoading(true);

    const repoToLoad = data?.user_metadata[game.id]?.custom_github_repo || game.github_repo;

    // 1. If github_repo is present, try fetching GitHub readme
    if (repoToLoad) {
      try {
        const text = await invoke<string>("get_github_readme", { repo: repoToLoad });
        if (text && text.trim().length > 0) {
          setGuideContent(text);
          setGuideLoading(false);
          return;
        }
      } catch (err) {
        console.warn("GitHub readme could not be loaded:", err);
      }
    }

    // 2. Fallback to local guide files
    if (game.guide_files && game.guide_files.length > 0) {
      const preferred =
        game.guide_files.find((f) => {
          const lower = f.toLowerCase();
          return lower.includes("readme") || lower.endsWith(".md") || lower.endsWith(".txt");
        }) || game.guide_files[0];

      try {
        const text = await invoke<string>("read_file_text", {
          path: `${game.folder_path}\\${preferred}`,
        });
        if (text && text.trim().length > 0) {
          setGuideContent(text);
          setGuideLoading(false);
          return;
        }
      } catch {
        // ignore
      }
    }

    // 3. Fallback to notes
    if (game.notes) {
      setGuideContent(game.notes);
    } else {
      setGuideContent("");
    }
    setGuideLoading(false);
  };

  const lastConfigMtimeRef = useRef<number | null>(null);

  const loadUevrConfig = async (folderPath: string, gameName: string, silent = false) => {
    if (!silent) setUevrConfigLoading(true);
    try {
      const [text, mtime] = await Promise.all([
        invoke<string>("get_uevr_config", { folderPath, gameName }),
        invoke<number | null>("get_uevr_config_mtime", { folderPath, gameName })
      ]);
      lastConfigMtimeRef.current = mtime;
      setUevrRawText(text);
      const map: Record<string, string> = {};
      text.split("\n").forEach((line) => {
        const trimmed = line.trim();
        if (trimmed && !trimmed.startsWith("#") && trimmed.includes("=")) {
          const [k, ...v] = trimmed.split("=");
          map[k.trim()] = v.join("=").trim();
        }
      });
      setUevrConfigMap(map);
    } catch {
      setUevrRawText("");
      setUevrConfigMap({});
    } finally {
      if (!silent) setUevrConfigLoading(false);
    }
  };

  const saveUevrConfig = async () => {
    if (!selectedGame) return;
    const isProfileInAppdata = Boolean(selectedGame.active_profile_path || selectedGame.is_mod_installed);
    if (!isProfileInAppdata) {
      alert(tr("Das Profil ist noch nicht in AppData installiert. Backups im Mod-Ordner können nicht direkt editiert werden. Bitte installiere zuerst das Profil."));
      return;
    }
    try {
      const textToSave = Object.entries(uevrConfigMap)
        .map(([k, v]) => `${k}=${v}`)
        .join("\r\n");
      await invoke("save_uevr_config", {
        folderPath: selectedGame.folder_path,
        gameName: selectedGame.name,
        configText: textToSave
      });
      const newMtime = await invoke<number | null>("get_uevr_config_mtime", {
        folderPath: selectedGame.folder_path,
        gameName: selectedGame.name
      });
      lastConfigMtimeRef.current = newMtime;
      setConfigSaveSuccess(true);
      setTimeout(() => setConfigSaveSuccess(false), 2500);
      showNotification(tr("UEVR config.txt erfolgreich in AppData gespeichert!"));
    } catch (err) {
      alert(tr("Fehler beim Speichern der UEVR-Konfiguration: ") + err);
    }
  };

  const updateUevrKey = (key: string, value: string) => {
    setUevrConfigMap((prev) => ({
      ...prev,
      [key]: value
    }));
  };


  const executeInstallMod = async (game: ModGame, archiveRelPath?: string) => {
    if (installingModRef.current) return;
    installingModRef.current = true;
    setInstallingGameId(game.id);
    setInstallingGameName(game.name);
    setSelectedGame((prev) => (prev?.id === game.id ? prev : game));

    const wasModInstalledBefore = game.is_mod_installed;
    const metaSeqBefore = metadataWriteSeqRef.current;

    try {
      const latestMetaBefore =
        pendingMetaOverridesRef.current[game.id] || latestDataRef.current?.user_metadata[game.id];
      const chosenArchive = archiveRelPath || latestMetaBefore?.selected_source_archive || null;

      const msg = await invoke<string>("install_mod", {
        category: game.category,
        folderPath: game.folder_path,
        steamPath: game.matched_steam_path || null,
        gameName: game.name,
        archiveRelPath: chosenArchive,
        // GitHub README / guide of the selected game: lets the backend follow doc instructions
        // such as "extract to a writable folder outside the game"
        docText: selectedGame?.id === game.id && guideContent ? guideContent : null,
      });

      // Only re-enable automatic launcher detection on a fresh mod install if the user didn't touch launcher settings meanwhile
      if (!wasModInstalledBefore && metadataWriteSeqRef.current === metaSeqBefore) {
        const latestMetaAfter =
          pendingMetaOverridesRef.current[game.id] || latestDataRef.current?.user_metadata[game.id];
        if (latestMetaAfter?.disable_launcher && !latestMetaAfter?.custom_launcher_path) {
          await updateGameMeta(game.id, { disable_launcher: false });
        }
      }

      setInstallingGameId(null);
      setInstallingGameName(null);
      showNotification(msg);
      await refreshData(true, true);
    } catch (err) {
      setInstallingGameId(null);
      setInstallingGameName(null);
      setStatusMessage("");
      alert(tr("Fehler bei Mod-Installation: ") + err);
    } finally {
      installingModRef.current = false;
      setInstallingGameId(null);
      setInstallingGameName(null);
    }
  };

  const formatFileSize = (bytes: number): string => {
    if (!bytes || bytes === 0) return "0 B";
    const k = 1024;
    const sizes = ["B", "KB", "MB", "GB"];
    const i = Math.floor(Math.log(bytes) / Math.log(k));
    return `${parseFloat((bytes / Math.pow(k, i)).toFixed(1))} ${sizes[i]}`;
  };

  const formatTimestamp = (ts?: number): string => {
    if (!ts || ts === 0) return "-";
    const d = new Date(ts * 1000);
    return d.toLocaleDateString(uiLocale(), {
      day: "2-digit",
      month: "2-digit",
      year: "numeric",
      hour: "2-digit",
      minute: "2-digit",
    });
  };

  const openDeleteModal = async (game: ModGame) => {
    setDeleteModTarget(game);
    setDeleteLoading(true);
    setDeletePreview(null);
    setSelectedSourceFiles(new Set());
    setSelectedAppdataFiles(new Set());
    setDeleteInstallSelected(true);
    try {
      const preview = await invoke<DeletePreview>("get_delete_preview", {
        category: game.category,
        folderPath: game.folder_path,
        gameName: game.name,
        modFiles: game.mod_files || [],
        guideFiles: game.guide_files || [],
        activeProfilePath: game.active_profile_path || null,
      });
      setDeletePreview(preview);
      setSelectedSourceFiles(new Set(preview.source_files.map((f) => f.relative_path)));
      setSelectedAppdataFiles(new Set(preview.appdata_files.map((f) => f.relative_path)));
    } catch (err) {
      console.error("Fehler beim Laden der Dateivorschau:", err);
      const fallbackFiles: DeleteFileInfo[] = (game.mod_files || []).concat(game.guide_files || []).map((f) => ({
        relative_path: f,
        size_bytes: 0,
      }));
      setDeletePreview({
        source_folder: game.folder_path,
        source_files: fallbackFiles,
        appdata_folder: game.active_profile_path || null,
        appdata_files: [],
      });
      setSelectedSourceFiles(new Set(fallbackFiles.map((f) => f.relative_path)));
    } finally {
      setDeleteLoading(false);
    }
  };

  const installMod = async (game: ModGame, archiveRelPath?: string) => {
    if (installingModRef.current) {
      showNotification(tr("Installation läuft bereits..."));
      return;
    }
    setSelectedGame((prev) => (prev?.id === game.id ? prev : game));

    if (game.is_mod_installed || (game.category === "UEVR" && Boolean(game.active_profile_path))) {
      setOverwriteTarget({ game, archiveRelPath });
      return;
    }

    try {
      const latestMeta =
        pendingMetaOverridesRef.current[game.id] || latestDataRef.current?.user_metadata[game.id];
      const chosenArchive = archiveRelPath || latestMeta?.selected_source_archive || null;
      const alreadyPresent = await invoke<boolean>("check_mod_already_present", {
        category: game.category,
        folderPath: game.folder_path,
        steamPath: game.matched_steam_path || null,
        gameName: game.name,
        archiveRelPath: chosenArchive,
      });
      if (alreadyPresent) {
        setOverwriteTarget({ game, archiveRelPath });
        return;
      }
    } catch (e) {
      console.warn("Vorab-Prüfung auf vorhandene Mod-Dateien fehlgeschlagen:", e);
    }

    executeInstallMod(game, archiveRelPath);
  };

  const uninstallMod = async (game: ModGame) => {
    setSelectedGame((prev) => (prev?.id === game.id ? prev : game));
    const ok = window.confirm(
      tr("Möchtest du die installierten Mod-Dateien für \"{name}\" wirklich aus dem Spiel entfernen?", { name: game.name })
    );
    if (!ok) return;

    // Sofortige UI-Aktualisierung: Status auf "nicht installiert" setzen
    setData((prev) =>
      prev
        ? {
            ...prev,
            games: prev.games.map((g) =>
              g.id === game.id
                ? {
                    ...g,
                    is_mod_installed: false,
                    active_profile_path: undefined,
                    launcher_info: {
                      ...g.launcher_info,
                      launcher_path: undefined,
                    },
                  }
                : g
            ),
          }
        : prev
    );

    if (selectedGame?.id === game.id) {
      setSelectedGame((prev) =>
        prev
          ? {
              ...prev,
              is_mod_installed: false,
              active_profile_path: undefined,
              launcher_info: {
                ...prev.launcher_info,
                launcher_path: undefined,
              },
            }
          : prev
      );
    }

    try {
      const msg = await invoke<string>("uninstall_mod", {
        category: game.category,
        folderPath: game.folder_path,
        steamPath: game.matched_steam_path || null,
        gameName: game.name
      });
      showNotification(msg);
      await refreshData(true);
    } catch (err) {
      alert(tr("Fehler bei Mod-Deinstallation: ") + err);
      await refreshData(true);
    }
  };

  const exportUevrProfile = async (game: ModGame) => {
    try {
      const zipPath = await invoke<string>("export_uevr_profile", {
        folderPath: game.folder_path,
        gameName: game.name
      });
      showNotification(tr("Profil erfolgreich exportiert nach: {path}", { path: zipPath }));
      openPath(zipPath);
    } catch (err) {
      alert(tr("Fehler beim Exportieren des Profils: ") + err);
    }
  };

  const importUevrProfile = async () => {
    try {
      const zipPath = await invoke<string | null>("pick_file_dialog", {
        title: tr("UEVR-Profil (.zip) zum Importieren auswählen"),
        initialDir: data?.vr_mods_root || null,
        filterName: tr("ZIP-Archive (*.zip)"),
        filterSpec: "*.zip"
      });
      if (!zipPath || !zipPath.trim()) return;

      const msg = await invoke<string>("import_uevr_profile", {
        zipPath: zipPath.trim(),
        gameName: null
      });
      showNotification(msg);
      refreshData();
    } catch (err) {
      alert(tr("Fehler beim Importieren des Profils: ") + err);
    }
  };

  const installStoreGame = async (appId?: string, store = "Steam") => {
    if (!appId) {
      alert(tr("Keine App-ID für diesen Store vorhanden."));
      return;
    }
    if (store === "Epic") {
      openPath(`com.epicgames.launcher://apps/${appId}?action=install`);
      return;
    }
    try {
      await invoke("launch_steam_install", { appId });
    } catch (err) {
      alert(tr("Fehler beim Aufruf der Installation: ") + err);
    }
  };

  const uninstallStoreGame = async (appId?: string) => {
    if (!appId) {
      alert(tr("Keine App-ID vorhanden."));
      return;
    }
    try {
      await invoke("launch_steam_uninstall", { appId });
    } catch (err) {
      alert(tr("Fehler beim Aufruf der Deinstallation: ") + err);
    }
  };

  const openStorePage = async (store: string, appId?: string, gameName = "") => {
    try {
      await invoke("open_store_page", {
        store,
        appId: appId || null,
        gameName
      });
    } catch (err) {
      alert(tr("Konnte Store-Seite nicht öffnen: ") + err);
    }
  };

  // User Metadata Helpers
  const getGameMetaFromMap = (
    gameId: string,
    metaMap?: Record<string, GameUserMetadata>
  ): GameUserMetadata => {
    const isUevr = gameId.startsWith("uevr_");
    const existing = pendingMetaOverridesRef.current[gameId] || metaMap?.[gameId];
    if (existing) {
      return {
        ...existing,
        motion_controllers: existing.motion_controllers !== undefined ? existing.motion_controllers : isUevr,
        six_dof: existing.six_dof !== undefined ? existing.six_dof : isUevr,
        three_dof: existing.three_dof !== undefined ? existing.three_dof : false
      };
    }
    return {
      rating: 0,
      motion_controllers: isUevr,
      gamepad: false,
      first_person: false,
      third_person: false,
      six_dof: isUevr,
      three_dof: false,
      favorite: false,
      not_owned: false,
      tags: [],
      user_notes: "",
      launch_arguments: "",
      custom_github_repo: undefined
    };
  };

  const getGameMeta = (gameId: string): GameUserMetadata => {
    return getGameMetaFromMap(gameId, data?.user_metadata);
  };

  const updateGameMeta = async (gameId: string, partial: Partial<GameUserMetadata>) => {
    metadataWriteSeqRef.current += 1;
    const mySeq = metadataWriteSeqRef.current;

    const baseMeta = getGameMetaFromMap(gameId, latestDataRef.current?.user_metadata || data?.user_metadata);
    const updated: GameUserMetadata = {
      ...baseMeta,
      ...partial
    };
    (Object.keys(partial) as (keyof GameUserMetadata)[]).forEach((k) => {
      if (partial[k] === undefined) {
        delete updated[k];
      }
    });

    pendingMetaOverridesRef.current[gameId] = updated;

    setData((prev) => {
      if (!prev) return prev;
      const next: DashboardData = {
        ...prev,
        user_metadata: {
          ...prev.user_metadata,
          [gameId]: updated
        }
      };
      latestDataRef.current = next;
      return next;
    });

    try {
      await invoke("save_user_metadata", {
        gameId,
        metadata: updated
      });
    } catch (err) {
      console.error("Fehler beim Speichern der Metadaten: ", err);
    } finally {
      if (metadataWriteSeqRef.current === mySeq) {
        delete pendingMetaOverridesRef.current[gameId];
      }
    }
  };

  const openPath = async (path: string) => {
    try {
      await invoke("open_path", { path });
    } catch (err) {
      alert(tr("Konnte Pfad nicht öffnen: ") + err);
    }
  };

  // Lokale Source-Datei/-Ordner nach VR Mods\Trash\08_Deleted_Sources verschieben
  const trashSourcePath = async (fullPath: string, label: string): Promise<boolean> => {
    const ok = window.confirm(
      tr("\"{label}\" löschen?\n\nDie Datei wird nach \"VR Mods\\Trash\\08_Deleted_Sources\" verschoben und kann dort wiederhergestellt werden.", { label })
    );
    if (!ok) return false;
    try {
      const msg = await invoke<string>("move_source_to_trash", { path: fullPath });
      showNotification(msg);
      return true;
    } catch (err) {
      alert(tr("Fehler beim Löschen: ") + err);
      return false;
    }
  };

  const getFileFullPath = (folder: string, file: string) => {
    if (file.includes(":\\") || file.startsWith("\\\\") || file.startsWith("/")) {
      return file;
    }
    const separator = folder.includes("/") ? "/" : "\\";
    return folder.endsWith(separator) ? `${folder}${file}` : `${folder}${separator}${file}`;
  };

  // Launch guard: starting a game re-sorts the list ("Zuletzt gestartet"), so the row under the mouse
  // pointer changes instantly. A double click would then start a SECOND, different game. After a launch,
  // further launch clicks are ignored for a moment. Nested calls of the same click (same game, same tick) pass.
  const launchGuardRef = useRef<{ id: string; t: number }>({ id: "", t: 0 });
  const LAUNCH_GUARD_MS = 2500;
  const allowLaunch = (gameId?: string): boolean => {
    const now = Date.now();
    const id = gameId || "";
    const dt = now - launchGuardRef.current.t;
    if (dt < 60 && launchGuardRef.current.id === id) return true;
    if (dt < LAUNCH_GUARD_MS) return false;
    launchGuardRef.current = { id, t: now };
    return true;
  };
  const notifyLaunchBlocked = () =>
    showNotification(tr("Ein Start läuft bereits – der zusätzliche Klick wurde ignoriert."));

  const recordGameLaunch = (gameId?: string) => {
    if (!gameId) return;
    if (!allowLaunch(gameId)) return;
    updateGameMeta(gameId, { last_launched: Date.now() });
  };

  const getEffectiveLauncherPath = (game: ModGame): string | undefined => {
    const meta = getGameMeta(game.id);
    if (meta.disable_launcher) {
      return undefined;
    }
    if (meta.custom_launcher_path && meta.custom_launcher_path.trim()) {
      return meta.custom_launcher_path.trim();
    }
    return game.launcher_info?.launcher_path || undefined;
  };

  const hasExecutableVrLauncher = (game: ModGame): boolean => {
    const meta = getGameMeta(game.id);
    if (meta.disable_launcher) return false;
    if (meta.custom_launcher_path && meta.custom_launcher_path.trim()) {
      return !meta.custom_launcher_path.trim().toLowerCase().endsWith(".dll");
    }
    if (game.category === "UEVR") {
      return game.is_installed_on_pc && (game.is_mod_installed || Boolean(game.active_profile_path));
    }
    const lp = game.launcher_info?.launcher_path;
    return Boolean(game.is_installed_on_pc && game.is_mod_installed && lp && !lp.toLowerCase().endsWith(".dll"));
  };

  const handlePickCustomLauncher = async (game: ModGame) => {
    try {
      const currentEffective = getEffectiveLauncherPath(game);
      const initialDir =
        (currentEffective && (currentEffective.includes(":\\") || currentEffective.startsWith("\\\\"))
          ? currentEffective
          : null) ||
        game.matched_steam_path ||
        game.folder_path ||
        data?.vr_mods_root ||
        null;

      const selected = await invoke<string | null>("pick_file_dialog", {
        title: tr("Launcher-Datei für \"{name}\" auswählen", { name: game.name }),
        initialDir,
        filterName: tr("Starter & Skripte (*.exe;*.bat;*.cmd;*.ps1;*.lnk)"),
        filterSpec: "*.exe;*.bat;*.cmd;*.ps1;*.lnk"
      });
      if (!selected) return;

      await updateGameMeta(game.id, {
        custom_launcher_path: selected.trim(),
        disable_launcher: false
      });
      showNotification(tr("Launcher festgelegt: {file}", { file: selected.trim().split(/[\\/]/).pop() }));
    } catch (err) {
      alert(tr("Fehler bei der Auswahl der Launcher-Datei: ") + err);
    }
  };

  const handleClearLauncher = async (game: ModGame) => {
    await updateGameMeta(game.id, {
      custom_launcher_path: undefined,
      disable_launcher: true
    });
    showNotification(tr("Launcher entfernt – \"{name}\" startet ohne Launcher.", { name: game.name }));
  };

  const launchGame = async (
    appId?: string,
    customArgs?: string,
    store = "Steam",
    gamePath?: string,
    launcherPath?: string,
    gameId?: string
  ) => {
    if (!allowLaunch(gameId)) {
      notifyLaunchBlocked();
      return;
    }
    if (gameId) {
      recordGameLaunch(gameId);
    }
    if (appId) {
      try {
        await invoke("launch_store_game", {
          store,
          appId,
          launchArgs: customArgs && customArgs.trim() ? customArgs.trim() : null
        });
      } catch (err) {
        alert(tr("Fehler beim Spielstart über Store: ") + err);
      }
      return;
    }
    if (gamePath) {
      launchVrLauncher(gamePath, gameId, customArgs);
      return;
    }
    if (launcherPath && !launcherPath.toLowerCase().endsWith(".dll")) {
      launchVrLauncher(launcherPath, gameId, customArgs);
      return;
    }
    alert(tr("Keine App-ID oder Starter-Datei für dieses Spiel gefunden."));
  };

  const launchVrLauncher = async (path?: string, gameId?: string, customArgs?: string) => {
    if (!allowLaunch(gameId)) {
      notifyLaunchBlocked();
      return;
    }
    if (gameId) {
      recordGameLaunch(gameId);
    }
    if (!path) {
      alert(tr("Keine Launcher- oder Skriptdatei konfiguriert."));
      return;
    }
    try {
      await invoke("launch_vr_launcher", {
        path,
        launchArgs: customArgs && customArgs.trim() ? customArgs.trim() : null
      });
    } catch (err) {
      alert(tr("Fehler beim Ausführen des VR-Launchers: ") + err);
    }
  };

  const launchUevr = async () => {
    try {
      const started = await invoke<boolean>("launch_uevr_injector");
      if (!started) {
        showNotification(tr("UEVR-Start abgebrochen – die Administrator-Freigabe wurde nicht bestätigt."));
        return;
      }
      refreshData();
    } catch (err) {
      alert(tr("Fehler beim Starten von UEVR: ") + err);
    }
  };

  const launchUevrWithAutoinject = async (game: ModGame) => {
    if (!allowLaunch(game.id)) {
      notifyLaunchBlocked();
      return;
    }
    recordGameLaunch(game.id);
    try {
      const meta = getGameMeta(game.id);
      const args = meta.launch_arguments || game.store_launch_args || null;
      const msg = await invoke<string>("launch_uevr_game", {
        gameFolderPath: game.folder_path,
        gameName: game.name,
        matchedSteamAppId: game.matched_steam_app_id || null,
        matchedSteamPath: game.matched_steam_path || null,
        store: game.store,
        launchArgs: args,
        delaySeconds: 20
      });
      showNotification(msg);
      refreshData();
    } catch (err) {
      alert(tr("Fehler beim Starten von UEVR: ") + err);
    }
  };

  // Filter & Sort Logic
  const filteredAndSortedGames = useMemo(() => {
    if (!data?.games) return [];

    const isViewingHidden = activeFilters.has("STATUS_HIDDEN");

    const filtered = data.games.filter((g) => {
      const meta = getGameMeta(g.id);

      // Hidden filter
      if (isViewingHidden) {
        if (!meta.hidden) return false;
      } else {
        if (meta.hidden) return false;
      }

      const q = search.toLowerCase().trim();
      const matchesSearch =
        !q ||
        g.name.toLowerCase().includes(q) ||
        g.category.toLowerCase().includes(q) ||
        g.store.toLowerCase().includes(q) ||
        (meta.user_notes && meta.user_notes.toLowerCase().includes(q)) ||
        (meta.launch_arguments && meta.launch_arguments.toLowerCase().includes(q));

      if (!matchesSearch) return false;

      for (const filterId of activeFilters) {
        let matches = true;
        switch (filterId) {
          case "STATUS_MOD_INSTALLED":
            matches = g.is_installed_on_pc && g.is_mod_installed;
            break;
          case "STATUS_GAME_INSTALLED":
            matches = g.is_installed_on_pc && !g.is_mod_installed;
            break;
          case "STATUS_NOT_INSTALLED":
            matches = !g.is_installed_on_pc;
            break;
          case "STATUS_NOT_OWNED":
            matches = (!g.is_installed_on_pc && !g.is_in_library) || !!meta.not_owned;
            break;
          case "STATUS_HIDDEN":
            matches = !!meta.hidden;
            break;
          case "STORE_STEAM":
            matches = g.store.toUpperCase() === "STEAM";
            break;
          case "STORE_EPIC":
            matches = g.store.toUpperCase() === "EPIC";
            break;
          case "STORE_NONE":
            matches = g.store.toUpperCase() === "NONE";
            break;
          case "FAVORITES":
            matches = !!meta.favorite;
            break;
          case "MOTION_CONTROLLERS":
            matches = !!meta.motion_controllers;
            break;
          case "GAMEPAD":
            matches = !!meta.gamepad;
            break;
          case "SIX_DOF":
            matches = !!meta.six_dof;
            break;
          case "FIRST_PERSON":
            matches = !!meta.first_person;
            break;
          case "THIRD_PERSON":
            matches = !!meta.third_person;
            break;
          case "THREE_DOF":
            matches = !!meta.three_dof;
            break;
          case "RATING_1":
            matches = meta.rating >= 1;
            break;
          case "RATING_2":
            matches = meta.rating >= 2;
            break;
          case "RATING_3":
            matches = meta.rating >= 3;
            break;
          case "RATING_4":
            matches = meta.rating >= 4;
            break;
          case "RATING_5":
            matches = meta.rating >= 5;
            break;
          case "CAT_UEVR":
            matches = g.category.toUpperCase() === "UEVR";
            break;
          case "CAT_STANDALONE":
            matches = g.category.toUpperCase() === "STANDALONE";
            break;
          case "CAT_PRAYDOG":
            matches = g.category.toUpperCase() === "PRAYDOG";
            break;
          case "CAT_LUKEROSS":
            matches = g.category.toUpperCase() === "LUKEROSS";
            break;
          case "CAT_VRGIN":
            matches = g.category.toUpperCase() === "VRGIN";
            break;
          case "CAT_UUVR":
            matches = g.category.toUpperCase() === "UUVR";
            break;
          default:
            matches = true;
            break;
        }
        if (!matches) return false;
      }
      return true;
    });

    return filtered.sort((a, b) => {
      const metaA = getGameMeta(a.id);
      const metaB = getGameMeta(b.id);

      if (sortBy === "installed") {
        const getScore = (g: ModGame, meta: GameUserMetadata) => {
          if (meta?.not_owned) return 0; // Ohne Lizenz ganz am Ende
          if (g.is_installed_on_pc) {
            return g.is_mod_installed ? 50 : 40; // Installiert mit Mod zuerst (50), dann Spiel installiert (40)
          }
          if (g.is_mod_installed) return 20; // Profil vorhanden, aber Spiel nicht auf PC
          if (g.is_in_library) return 15;    // In Store-Bibliothek, nicht auf PC
          return 10;                         // Weder auf PC noch in Bibliothek
        };

        const scoreA = getScore(a, metaA);
        const scoreB = getScore(b, metaB);
        if (scoreA !== scoreB) {
          return scoreB - scoreA;
        }
        return a.name.localeCompare(b.name);
      }
      if (sortBy === "last-played") {
        const timeA = Math.max(
          metaA.last_launched || 0,
          (a.last_played_timestamp || 0) * (a.last_played_timestamp && a.last_played_timestamp < 10000000000 ? 1000 : 1)
        );
        const timeB = Math.max(
          metaB.last_launched || 0,
          (b.last_played_timestamp || 0) * (b.last_played_timestamp && b.last_played_timestamp < 10000000000 ? 1000 : 1)
        );
        if (timeA !== timeB) {
          return timeB - timeA;
        }
        return a.name.localeCompare(b.name);
      }
      if (sortBy === "rating") {
        if (metaB.rating !== metaA.rating) {
          return metaB.rating - metaA.rating;
        }
        return a.name.localeCompare(b.name);
      }
      if (sortBy === "name-asc") {
        return a.name.localeCompare(b.name);
      }
      if (sortBy === "name-desc") {
        return b.name.localeCompare(a.name);
      }
      if (sortBy === "category") {
        const cat = a.category.localeCompare(b.category);
        return cat !== 0 ? cat : a.name.localeCompare(b.name);
      }
      if (sortBy === "store") {
        const s = a.store.localeCompare(b.store);
        return s !== 0 ? s : a.name.localeCompare(b.name);
      }
      return 0;
    });
  }, [
    data?.games,
    data?.user_metadata,
    search,
    activeFilters,
    sortBy
  ]);

  const counts = useMemo(() => {
    const games = data?.games || [];
    let modInstalled = 0;
    let gameInstalled = 0;
    let notInstalled = 0;
    let notOwned = 0;
    let steam = 0;
    let epic = 0;
    let noneStore = 0;
    let favorites = 0;
    let motionControllers = 0;
    let gamepad = 0;
    let sixDof = 0;
    let firstPerson = 0;
    let thirdPerson = 0;
    let threeDof = 0;
    let uevr = 0;
    let standalone = 0;
    let praydog = 0;
    let lukeross = 0;
    let vrgin = 0;
    let uuvr = 0;
    let hidden = 0;

    for (const g of games) {
      const meta = getGameMeta(g.id);
      if (meta.hidden) {
        hidden++;
        continue;
      }

      if (g.is_installed_on_pc) {
        if (g.is_mod_installed) modInstalled++;
        else gameInstalled++;
      } else {
        notInstalled++;
      }

      if ((!g.is_installed_on_pc && !g.is_in_library) || !!meta.not_owned) {
        notOwned++;
      }

      const st = g.store.toUpperCase();
      if (st === "STEAM") steam++;
      else if (st === "EPIC") epic++;
      else if (st === "NONE") noneStore++;

      const cat = g.category.toUpperCase();
      if (cat === "UEVR") uevr++;
      else if (cat === "STANDALONE") standalone++;
      else if (cat === "PRAYDOG") praydog++;
      else if (cat === "LUKEROSS") lukeross++;
      else if (cat === "VRGIN") vrgin++;
      else if (cat === "UUVR") uuvr++;

      if (meta.favorite) favorites++;
      if (meta.motion_controllers) motionControllers++;
      if (meta.gamepad) gamepad++;
      if (meta.six_dof) sixDof++;
      if (meta.first_person) firstPerson++;
      if (meta.third_person) thirdPerson++;
      if (meta.three_dof) threeDof++;
    }

    return {
      all: games.length,
      installed: modInstalled + gameInstalled,
      modInstalled,
      gameInstalled,
      notInstalled,
      notOwned,
      steam,
      epic,
      noneStore,
      favorites,
      motionControllers,
      gamepad,
      sixDof,
      firstPerson,
      thirdPerson,
      threeDof,
      uevr,
      standalone,
      praydog,
      lukeross,
      vrgin,
      uuvr,
      hidden,
    };
  }, [data?.games, data?.user_metadata]);

  const installedCount = counts.installed;

  const multiSelectedGames = useMemo(() => {
    if (!data?.games || selectedGameIds.size === 0) return [];
    return data.games.filter((g) => selectedGameIds.has(g.id));
  }, [data?.games, selectedGameIds]);

  // What "Dateien löschen" will do for one game, derived from the checkboxes of the delete dialogs.
  const computeDeleteSummary = (
    game: ModGame,
    preview: DeletePreview | null,
    selSource: Set<string>,
    selAppdata: Set<string>,
    installSelected: boolean
  ) => {
    const isUevr = game.category === "UEVR";
    const srcAll = preview?.source_files.length ?? 0;
    const srcSel = selSource.size;
    const appAll = preview?.appdata_files.length ?? 0;
    const appSel = selAppdata.size;
    const hasProfile = isUevr && Boolean(preview?.appdata_folder);
    const profileSelected = hasProfile && (appAll === 0 || appSel > 0);
    const profileFull = profileSelected && (appAll === 0 || appSel === appAll);
    const canInstall = !isUevr && game.is_mod_installed && Boolean(game.matched_steam_path);
    const installSel = canInstall && installSelected;
    // The entry lives from its source (zip / folder): only when ALL source files are deleted it disappears
    const entryRemoved = srcAll > 0 && srcSel === srcAll;
    const total = srcSel + appSel + (hasProfile && appAll === 0 && profileSelected ? 1 : 0) + (installSel ? 1 : 0);
    return { srcAll, srcSel, appAll, appSel, hasProfile, profileSelected, profileFull, canInstall, installSel, entryRemoved, total };
  };

  const deleteSummaryNow = () =>
    deleteModTarget && deletePreview
      ? computeDeleteSummary(deleteModTarget, deletePreview, selectedSourceFiles, selectedAppdataFiles, deleteInstallSelected)
      : null;

  const openBulkDeleteModal = async () => {
    setBulkDeleteModalOpen(true);
    setBulkLoading(true);
    const newBulkPreviews: Record<string, BulkGameItemState> = {};

    try {
      const results = await Promise.all(
        multiSelectedGames.map(async (game) => {
          try {
            const preview = await invoke<DeletePreview>("get_delete_preview", {
              category: game.category,
              folderPath: game.folder_path,
              gameName: game.name,
              modFiles: game.mod_files || [],
              guideFiles: game.guide_files || [],
              activeProfilePath: game.active_profile_path || null,
            });
            return {
              id: game.id,
              preview,
              selectedSourceFiles: new Set(preview.source_files.map((f) => f.relative_path)),
              selectedAppdataFiles: new Set(preview.appdata_files.map((f) => f.relative_path)),
              installSelected: true,
            };
          } catch (err) {
            console.error(`Fehler beim Laden von Preview für ${game.name}:`, err);
            const fallbackFiles: DeleteFileInfo[] = (game.mod_files || []).concat(game.guide_files || []).map((f) => ({
              relative_path: f,
              size_bytes: 0,
            }));
            const preview: DeletePreview = {
              source_folder: game.folder_path,
              source_files: fallbackFiles,
              appdata_folder: game.active_profile_path || null,
              appdata_files: [],
            };
            return {
              id: game.id,
              preview,
              selectedSourceFiles: new Set(fallbackFiles.map((f) => f.relative_path)),
              selectedAppdataFiles: new Set<string>(),
              installSelected: true,
            };
          }
        })
      );

      for (const res of results) {
        newBulkPreviews[res.id] = {
          preview: res.preview,
          selectedSourceFiles: res.selectedSourceFiles,
          selectedAppdataFiles: res.selectedAppdataFiles,
          installSelected: res.installSelected,
        };
      }
      setBulkGamePreviews(newBulkPreviews);
    } finally {
      setBulkLoading(false);
    }
  };

  const bulkStats = useMemo(() => {
    let totalFiles = 0;
    let totalSelectedFiles = 0;
    let gamesWithSelections = 0;

    for (const game of multiSelectedGames) {
      const item = bulkGamePreviews[game.id];
      if (!item || !item.preview) continue;
      const srcTotal = item.preview.source_files.length;
      const appTotal = item.preview.appdata_files.length;
      const srcSel = item.selectedSourceFiles.size;
      const appSel = item.selectedAppdataFiles.size;
      const canInstall = game.category !== "UEVR" && game.is_mod_installed && Boolean(game.matched_steam_path);
      const instTotal = canInstall ? 1 : 0;
      const instSel = canInstall && item.installSelected ? 1 : 0;

      totalFiles += srcTotal + appTotal + instTotal;
      totalSelectedFiles += srcSel + appSel + instSel;
      if (srcSel + appSel + instSel > 0) {
        gamesWithSelections++;
      }
    }

    return { totalFiles, totalSelectedFiles, gamesWithSelections };
  }, [multiSelectedGames, bulkGamePreviews]);

  const toggleAllBulkFiles = (selectAll: boolean) => {
    setBulkGamePreviews((prev) => {
      const next: Record<string, BulkGameItemState> = {};
      for (const game of multiSelectedGames) {
        const item = prev[game.id];
        if (!item || !item.preview) continue;
        next[game.id] = {
          ...item,
          selectedSourceFiles: selectAll
            ? new Set(item.preview.source_files.map((f) => f.relative_path))
            : new Set(),
          selectedAppdataFiles: selectAll
            ? new Set(item.preview.appdata_files.map((f) => f.relative_path))
            : new Set(),
          installSelected: selectAll,
        };
      }
      return next;
    });
  };

  const toggleGameAllFiles = (gameId: string, selectAll: boolean) => {
    setBulkGamePreviews((prev) => {
      const item = prev[gameId];
      if (!item || !item.preview) return prev;
      return {
        ...prev,
        [gameId]: {
          ...item,
          selectedSourceFiles: selectAll
            ? new Set(item.preview.source_files.map((f) => f.relative_path))
            : new Set(),
          selectedAppdataFiles: selectAll
            ? new Set(item.preview.appdata_files.map((f) => f.relative_path))
            : new Set(),
          installSelected: selectAll,
        },
      };
    });
  };

  const toggleGameInstall = (gameId: string, selected: boolean) => {
    setBulkGamePreviews((prev) => {
      const item = prev[gameId];
      if (!item) return prev;
      return { ...prev, [gameId]: { ...item, installSelected: selected } };
    });
  };

  const toggleGameSourceFiles = (gameId: string, selectAll: boolean) => {
    setBulkGamePreviews((prev) => {
      const item = prev[gameId];
      if (!item || !item.preview) return prev;
      return {
        ...prev,
        [gameId]: {
          ...item,
          selectedSourceFiles: selectAll
            ? new Set(item.preview.source_files.map((f) => f.relative_path))
            : new Set(),
        },
      };
    });
  };

  const toggleGameSourceFile = (gameId: string, relPath: string) => {
    setBulkGamePreviews((prev) => {
      const item = prev[gameId];
      if (!item) return prev;
      const nextSet = new Set(item.selectedSourceFiles);
      if (nextSet.has(relPath)) nextSet.delete(relPath);
      else nextSet.add(relPath);
      return {
        ...prev,
        [gameId]: {
          ...item,
          selectedSourceFiles: nextSet,
        },
      };
    });
  };

  const toggleGameAppdataFiles = (gameId: string, selectAll: boolean) => {
    setBulkGamePreviews((prev) => {
      const item = prev[gameId];
      if (!item || !item.preview) return prev;
      return {
        ...prev,
        [gameId]: {
          ...item,
          selectedAppdataFiles: selectAll
            ? new Set(item.preview.appdata_files.map((f) => f.relative_path))
            : new Set(),
        },
      };
    });
  };

  const toggleGameAppdataFile = (gameId: string, relPath: string) => {
    setBulkGamePreviews((prev) => {
      const item = prev[gameId];
      if (!item) return prev;
      const nextSet = new Set(item.selectedAppdataFiles);
      if (nextSet.has(relPath)) nextSet.delete(relPath);
      else nextSet.add(relPath);
      return {
        ...prev,
        [gameId]: {
          ...item,
          selectedAppdataFiles: nextSet,
        },
      };
    });
  };

  const executeBulkHide = async () => {
    for (const g of multiSelectedGames) {
      updateGameMeta(g.id, { hidden: true });
    }
    showNotification(tr("{n} Einträge wurden ausgeblendet (keine Dateien gelöscht).", { n: multiSelectedGames.length }));
    setSelectedGameIds(new Set());
    setLastSelectedId(null);
    setSelectedGame(null);
    setBulkDeleteModalOpen(false);
    await refreshData(true);
  };

  const executeBulkUnhide = async () => {
    for (const g of multiSelectedGames) {
      updateGameMeta(g.id, { hidden: false });
    }
    showNotification(tr("{n} Einträge wurden wieder eingeblendet.", { n: multiSelectedGames.length }));
    setSelectedGameIds(new Set());
    setLastSelectedId(null);
    setSelectedGame(null);
    setBulkDeleteModalOpen(false);
    await refreshData(true);
  };

  // Runs "Dateien löschen" for one game: installation in the game -> UEVR profile -> source.
  // (The UEVR profile is found through the source zip, so the source must be deleted last.)
  const deleteGameSelection = async (
    game: ModGame,
    preview: DeletePreview,
    selSource: Set<string>,
    selAppdata: Set<string>,
    installSelected: boolean
  ): Promise<string[]> => {
    const sum = computeDeleteSummary(game, preview, selSource, selAppdata, installSelected);
    const messages: string[] = [];

    if (sum.installSel) {
      messages.push(
        await invoke<string>("uninstall_mod", {
          category: game.category,
          folderPath: game.folder_path,
          steamPath: game.matched_steam_path,
          gameName: game.name,
        })
      );
    }

    if (sum.profileSelected) {
      if (sum.profileFull) {
        // whole profile folder -> Trash (recoverable)
        messages.push(
          await invoke<string>("uninstall_mod", {
            category: "UEVR",
            folderPath: game.folder_path,
            steamPath: null,
            gameName: game.name,
          })
        );
      } else {
        messages.push(
          await invoke<string>("execute_delete_selected_files", {
            category: game.category,
            sourceFolder: game.folder_path,
            selectedSourceFiles: [],
            appdataFolder: preview.appdata_folder,
            selectedAppdataFiles: Array.from(selAppdata),
            gameName: game.name,
          })
        );
      }
    }

    if (sum.srcSel > 0) {
      messages.push(
        await invoke<string>("execute_delete_selected_files", {
          category: game.category,
          sourceFolder: game.folder_path,
          selectedSourceFiles: Array.from(selSource),
          appdataFolder: null,
          selectedAppdataFiles: [],
          gameName: game.name,
        })
      );
    }
    return messages;
  };

  const describeDeleteSummary = (sum: ReturnType<typeof computeDeleteSummary>): string[] => {
    const lines: string[] = [];
    if (sum.srcSel > 0) lines.push(tr("• Source im Mod-Ordner: {n} Datei(en) – endgültig gelöscht", { n: sum.srcSel }));
    if (sum.profileSelected) {
      lines.push(
        sum.profileFull
          ? tr("• UEVR-Profil in AppData: Ordner wird nach Trash verschoben")
          : tr("• UEVR-Profil in AppData: {n} Datei(en) – endgültig gelöscht", { n: sum.appSel })
      );
    }
    if (sum.installSel) lines.push(tr("• Installierte Mod-Dateien im Spielordner: werden nach Trash verschoben"));
    return lines;
  };

  const executeDeleteSelection = async () => {
    const target = deleteModTarget;
    if (!target || !deletePreview) return;
    const sum = computeDeleteSummary(target, deletePreview, selectedSourceFiles, selectedAppdataFiles, deleteInstallSelected);
    if (sum.total === 0) return;

    const lines = describeDeleteSummary(sum);
    lines.push("", sum.entryRemoved ? tr("Der Eintrag wird aus dem Manager entfernt.") : tr("Der Eintrag bleibt erhalten."));
    if (!window.confirm(tr("„{name}“ – Dateien löschen?", { name: target.name }) + `\n\n${lines.join("\n")}`)) return;

    setDeleteBusy(true);
    try {
      const msgs = await deleteGameSelection(target, deletePreview, selectedSourceFiles, selectedAppdataFiles, deleteInstallSelected);
      showNotification(msgs.join(" · "));
      if (sum.entryRemoved) {
        setData((prev) => (prev ? { ...prev, games: prev.games.filter((g) => g.id !== target.id) } : prev));
        if (selectedGame?.id === target.id) setSelectedGame(null);
      }
      setDeleteModTarget(null);
      setDeletePreview(null);
      await refreshData(true);
    } catch (err) {
      alert(tr("Fehler beim Löschen der Dateien: ") + err);
      await refreshData(true);
    } finally {
      setDeleteBusy(false);
    }
  };

  const executeBulkDeleteSelection = async () => {
    const work = multiSelectedGames
      .map((g) => {
        const it = bulkGamePreviews[g.id];
        if (!it?.preview) return null;
        const sum = computeDeleteSummary(g, it.preview, it.selectedSourceFiles, it.selectedAppdataFiles, it.installSelected);
        return { g, it, sum };
      })
      .filter((w): w is NonNullable<typeof w> => Boolean(w) && (w as NonNullable<typeof w>).sum.total > 0);
    if (work.length === 0) return;

    const removing = work.filter((w) => w.sum.entryRemoved).length;
    const files = work.reduce((n, w) => n + w.sum.total, 0);
    if (
      !window.confirm(
        tr("{files} Datei(en) in {games} Spiel(en) löschen?\n\n• Source-Dateien werden endgültig gelöscht, Profile und Spiel-Installationen kommen nach Trash.\n• {removing} Eintrag/Einträge werden entfernt, bei den übrigen bleibt der Eintrag erhalten.", { files, games: work.length, removing })
      )
    ) {
      return;
    }

    setBulkDeleting(true);
    const failures: string[] = [];
    const removedIds = new Set<string>();
    let done = 0;
    try {
      for (const w of work) {
        try {
          await deleteGameSelection(w.g, w.it.preview as DeletePreview, w.it.selectedSourceFiles, w.it.selectedAppdataFiles, w.it.installSelected);
          done++;
          if (w.sum.entryRemoved) removedIds.add(w.g.id);
        } catch (e) {
          failures.push(`${w.g.name}: ${e}`);
        }
      }
      showNotification(tr("{done} Spiel(e) bearbeitet, {removed} Eintrag/Einträge entfernt.", { done, removed: removedIds.size }));
      if (removedIds.size > 0) {
        setData((prev) => (prev ? { ...prev, games: prev.games.filter((g) => !removedIds.has(g.id)) } : prev));
      }
      setSelectedGameIds(new Set());
      setLastSelectedId(null);
      setSelectedGame(null);
      setBulkDeleteModalOpen(false);
      await refreshData(true);
      if (failures.length > 0) alert(tr("Nicht alles konnte gelöscht werden:\n") + failures.join("\n"));
    } finally {
      setBulkDeleting(false);
    }
  };

  const [selectedIndex, setSelectedIndex] = useState<number>(-1);
  const rowRefs = useRef<(HTMLTableRowElement | null)[]>([]);
  const tableContainerRef = useRef<HTMLDivElement | null>(null);
  const savedTableScrollTop = useRef<number>(0);
  const prevFocusedIdRef = useRef<string | null>(null);
  const prevFocusedIdxRef = useRef<number>(-1);

  const centerRowInTable = (idx: number): boolean => {
    const container = tableContainerRef.current;
    const row = rowRefs.current[idx];
    if (container && row && container.clientHeight > 0) {
      const targetTop = Math.max(
        0,
        row.offsetTop - container.clientHeight / 2 + row.offsetHeight / 2
      );
      container.scrollTop = targetTop;
      savedTableScrollTop.current = targetTop;
      return true;
    }
    return false;
  };

  // Fokus behalten & mittig zentrieren, wenn ein Eintrag verschoben wurde oder nach Neustart wiederhergestellt wird
  useLayoutEffect(() => {
    const idx = selectedGame
      ? filteredAndSortedGames.findIndex((g) => g.id === selectedGame.id)
      : -1;

    const isPendingRestore =
      idx !== -1 &&
      selectedGame !== null &&
      pendingCenterGameIdRef.current === selectedGame.id;

    const didMovePosition =
      idx !== -1 &&
      selectedGame !== null &&
      prevFocusedIdRef.current === selectedGame.id &&
      prevFocusedIdxRef.current !== -1 &&
      prevFocusedIdxRef.current !== idx;

    prevFocusedIdRef.current = selectedGame?.id || null;
    prevFocusedIdxRef.current = idx;

    if (isPendingRestore || didMovePosition) {
      if (centerRowInTable(idx)) {
        pendingCenterGameIdRef.current = null;
      }
      const t1 = window.setTimeout(() => {
        if (centerRowInTable(idx)) {
          pendingCenterGameIdRef.current = null;
        }
      }, 40);
      const t2 = window.setTimeout(() => {
        if (centerRowInTable(idx)) {
          pendingCenterGameIdRef.current = null;
        }
      }, 140);
      return () => {
        window.clearTimeout(t1);
        window.clearTimeout(t2);
      };
    }

    if (tableContainerRef.current && savedTableScrollTop.current > 0) {
      tableContainerRef.current.scrollTop = savedTableScrollTop.current;
      const t = window.setTimeout(() => {
        if (tableContainerRef.current && savedTableScrollTop.current > 0) {
          tableContainerRef.current.scrollTop = savedTableScrollTop.current;
        }
      }, 30);
      return () => window.clearTimeout(t);
    }
  }, [data, filteredAndSortedGames, selectedGame?.id]);

  // Bei Filter-/Sortieränderung: falls ein Eintrag fokussiert & sichtbar ist, mittig anzeigen; sonst nach oben scrollen
  useEffect(() => {
    if (selectedGame) {
      const idx = filteredAndSortedGames.findIndex((g) => g.id === selectedGame.id);
      if (idx !== -1) {
        centerRowInTable(idx);
        const t = window.setTimeout(() => centerRowInTable(idx), 35);
        return () => window.clearTimeout(t);
      }
    }
    savedTableScrollTop.current = 0;
    if (tableContainerRef.current) {
      tableContainerRef.current.scrollTop = 0;
    }
  }, [search, activeFilters, sortBy]);

  useEffect(() => {
    if (selectedGame) {
      const idx = filteredAndSortedGames.findIndex((g) => g.id === selectedGame.id);
      if (idx !== -1) setSelectedIndex(idx);
    }
  }, [selectedGame, filteredAndSortedGames]);

  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      const activeEl = document.activeElement;
      const tag = (activeEl?.tagName || "").toUpperCase();
      if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") {
        return;
      }

      const total = filteredAndSortedGames.length;
      if (total === 0) return;

      let nextIndex = selectedIndex;

      switch (e.key) {
        case "ArrowDown":
          e.preventDefault();
          nextIndex = selectedIndex < total - 1 ? selectedIndex + 1 : 0;
          break;
        case "ArrowUp":
          e.preventDefault();
          nextIndex = selectedIndex > 0 ? selectedIndex - 1 : total - 1;
          break;
        case "PageDown":
          e.preventDefault();
          nextIndex = Math.min(selectedIndex + 10, total - 1);
          break;
        case "PageUp":
          e.preventDefault();
          nextIndex = Math.max(selectedIndex - 10, 0);
          break;
        case "Home":
          e.preventDefault();
          nextIndex = 0;
          break;
        case "End":
          e.preventDefault();
          nextIndex = total - 1;
          break;
        case "Enter":
          if (selectedIndex >= 0 && selectedIndex < total) {
            e.preventDefault();
            const g = filteredAndSortedGames[selectedIndex];
            setSelectedGame(selectedGame?.id === g.id ? null : g);
          }
          return;
        case " ":
          if (selectedIndex >= 0 && selectedIndex < total) {
            e.preventDefault();
            const g = filteredAndSortedGames[selectedIndex];
            const next = new Set(selectedGameIds);
            if (next.has(g.id)) {
              next.delete(g.id);
              if (lastSelectedId === g.id) {
                const remaining = Array.from(next);
                setLastSelectedId(remaining.length > 0 ? remaining[remaining.length - 1] : null);
              }
            } else {
              next.add(g.id);
              setLastSelectedId(g.id);
            }
            setSelectedGameIds(next);
          }
          return;
        default:
          return;
      }

      setSelectedIndex(nextIndex);
      const chosenGame = filteredAndSortedGames[nextIndex];
      if (chosenGame) {
        setSelectedGame(chosenGame);
        rowRefs.current[nextIndex]?.scrollIntoView({ block: "nearest", behavior: "smooth" });
      }
    };

    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [selectedIndex, filteredAndSortedGames, selectedGame, selectedGameIds, lastSelectedId]);

  const getCategoryBadge = (category: string) => {
    if (theme === "light") {
      switch (category) {
        case "UEVR":
          return {
            bg: "bg-purple-100 text-purple-800 border-purple-300",
            rowBg: "bg-purple-200/45 hover:bg-purple-200/80",
            textColor: "text-purple-800 font-semibold",
            label: "UEVR",
            dot: "bg-purple-600"
          };
        case "Standalone":
          return {
            bg: "bg-amber-100 text-amber-900 border-yellow-300",
            rowBg: "bg-yellow-100/60 hover:bg-yellow-100/95",
            textColor: "text-amber-700",
            label: "Standalone",
            dot: "bg-yellow-500"
          };
        case "Praydog":
          return {
            bg: "bg-emerald-100 text-emerald-800 border-emerald-300",
            rowBg: "bg-emerald-200/45 hover:bg-emerald-200/80",
            textColor: "text-emerald-800 font-semibold",
            label: "Capcom RE",
            dot: "bg-emerald-600"
          };
        case "LukeRoss":
          return {
            bg: "bg-sky-100 text-sky-800 border-sky-300",
            rowBg: "bg-sky-200/45 hover:bg-sky-200/80",
            textColor: "text-sky-800 font-semibold",
            label: "Luke Ross",
            dot: "bg-sky-600"
          };
        case "VRGIN":
          return {
            bg: "bg-fuchsia-100 text-fuchsia-800 border-fuchsia-300",
            rowBg: "bg-fuchsia-200/45 hover:bg-fuchsia-200/80",
            textColor: "text-fuchsia-800 font-semibold",
            label: "VRGIN",
            dot: "bg-fuchsia-600"
          };
        case "UUVR":
          return {
            bg: "bg-cyan-100 text-cyan-800 border-cyan-300",
            rowBg: "bg-cyan-200/45 hover:bg-cyan-200/80",
            textColor: "text-cyan-800 font-semibold",
            label: "UUVR",
            dot: "bg-cyan-600"
          };
        default:
          return {
            bg: "bg-slate-100 text-slate-700 border-slate-300",
            rowBg: "bg-slate-50/70 hover:bg-slate-100",
            textColor: "text-slate-600",
            label: category,
            dot: "bg-slate-500"
          };
      }
    }

    switch (category) {
      case "UEVR":
        return {
          bg: "bg-purple-500/20 text-purple-300 border-purple-500/35",
          rowBg: "bg-purple-500/15 hover:bg-purple-500/25",
          textColor: "text-purple-300",
          label: "UEVR",
          dot: "bg-purple-400"
        };
      case "Standalone":
        return {
          bg: "bg-yellow-500/20 text-yellow-300 border-yellow-500/35",
          rowBg: "bg-yellow-500/15 hover:bg-yellow-500/25",
          textColor: "text-yellow-300",
          label: "Standalone",
          dot: "bg-yellow-400"
        };
      case "Praydog":
        return {
          bg: "bg-emerald-500/20 text-emerald-300 border-emerald-500/35",
          rowBg: "bg-emerald-500/15 hover:bg-emerald-500/25",
          textColor: "text-emerald-300",
          label: "Capcom RE",
          dot: "bg-emerald-400"
        };
      case "LukeRoss":
        return {
          bg: "bg-blue-500/20 text-blue-300 border-blue-500/35",
          rowBg: "bg-blue-500/15 hover:bg-blue-500/25",
          textColor: "text-blue-300",
          label: "Luke Ross",
          dot: "bg-blue-400"
        };
      case "VRGIN":
        return {
          bg: "bg-fuchsia-500/20 text-fuchsia-300 border-fuchsia-500/35",
          rowBg: "bg-fuchsia-500/15 hover:bg-fuchsia-500/25",
          textColor: "text-fuchsia-300",
          label: "VRGIN",
          dot: "bg-fuchsia-400"
        };
      case "UUVR":
        return {
          bg: "bg-cyan-500/20 text-cyan-300 border-cyan-500/35",
          rowBg: "bg-cyan-500/15 hover:bg-cyan-500/25",
          textColor: "text-cyan-300",
          label: "UUVR",
          dot: "bg-cyan-400"
        };
      default:
        return {
          bg: "bg-slate-500/20 text-slate-300 border-slate-500/35",
          rowBg: "bg-slate-500/10 hover:bg-slate-500/20",
          textColor: "text-slate-400",
          label: category,
          dot: "bg-slate-400"
        };
    }
  };

  const renderStoreBadge = (store: string, appId?: string, gameName?: string) => {
    if (store === "Steam") {
      return (
        <button
          onClick={(e) => {
            e.stopPropagation();
            openStorePage("Steam", appId, gameName);
          }}
          title={appId ? tr("Im Steam Store öffnen (App-ID: {appId})", { appId }) : tr("Im Steam Store suchen")}
          className={`inline-flex items-center justify-center p-1 rounded transition-all cursor-pointer border ${
            theme === "light"
              ? "bg-sky-100 text-[#0369a1] hover:bg-sky-200 hover:text-[#075985] border-sky-300 shadow-2xs"
              : "bg-sky-500/15 text-sky-400 hover:text-sky-200 hover:bg-sky-500/30 border-transparent"
          }`}
        >
          <SteamIcon className="w-3.5 h-3.5" />
        </button>
      );
    }
    if (store === "Epic") {
      return (
        <button
          onClick={(e) => {
            e.stopPropagation();
            openStorePage("Epic", appId, gameName);
          }}
          title={gameName ? tr("Im Epic Games Store öffnen: {name}", { name: gameName }) : tr("Im Epic Games Store öffnen")}
          className={`inline-flex items-center justify-center p-1 rounded transition-all cursor-pointer border ${
            theme === "light"
              ? "bg-white text-slate-900 hover:bg-slate-100 border-slate-300 shadow-2xs"
              : "bg-slate-800 text-white hover:bg-slate-700 border-slate-700"
          }`}
        >
          <EpicGamesIcon className="w-3.5 h-3.5" />
        </button>
      );
    }
    if (store === "Standalone") {
      return (
        <span
          title={tr("Standalone PC-Spiel (Direkt installiert, ohne Store)")}
          className="inline-flex items-center justify-center p-1 rounded bg-amber-500/10 text-amber-400"
        >
          <HardDrive className="w-3.5 h-3.5" />
        </span>
      );
    }
    return <span className="text-[10px] text-slate-600">-</span>;
  };

  return (
    <div className={`flex flex-col h-screen w-screen overflow-hidden font-sans select-none text-xs transition-colors duration-200 ${
      theme === "light"
        ? "theme-light bg-[#f4f5f9] text-slate-800"
        : "theme-dark bg-[#090d16] text-slate-100"
    }`}>
      {/* Toast Notification & Active Installation Banner */}
      {installingGameName ? (
        <div className="btn-white-fg fixed top-14 left-1/2 -translate-x-1/2 z-50 bg-indigo-600 text-white font-semibold text-xs px-4 py-2 rounded-lg shadow-xl shadow-indigo-950/40 flex items-center gap-2 border border-indigo-400/50">
          <RefreshCw className="w-4 h-4 animate-spin text-white" style={{ color: "#ffffff", stroke: "#ffffff" }} />
          <span className="text-white" style={{ color: "#ffffff" }}>
            {tr("Installiere Mod für „{name}“...", { name: installingGameName })}
          </span>
        </div>
      ) : (
        actionSuccessMessage && (
          <div className="btn-white-fg fixed top-14 left-1/2 -translate-x-1/2 z-50 bg-emerald-600 text-white font-semibold text-xs px-4 py-2 rounded-lg shadow-xl shadow-emerald-900/40 flex items-center gap-2 animate-bounce">
            <CheckCircle2 className="w-4 h-4 text-white" style={{ color: "#ffffff", stroke: "#ffffff" }} />
            <span className="text-white" style={{ color: "#ffffff" }}>{actionSuccessMessage}</span>
          </div>
        )
      )}

      {/* 1. TOP HEADER FRAME */}
      <header className="h-12 border-b border-slate-800/80 bg-slate-900/80 backdrop-blur-md px-3 flex items-center justify-between flex-shrink-0 z-30">
        <div className="flex items-center gap-2.5">
          <div className="w-7 h-7 rounded-lg bg-gradient-to-tr from-violet-600 to-indigo-500 flex items-center justify-center shadow-md shadow-violet-500/20 text-white">
            <Gamepad2 className="w-4 h-4" />
          </div>
          <div>
            <div className="flex items-center gap-1.5">
              <span className={`font-bold text-xs tracking-wide ${theme === "light" ? "text-slate-900" : "text-white"}`}>
                VR MOD MANAGER
              </span>
              <span className={`text-[9px] px-1.5 py-0.2 rounded font-mono ${
                theme === "light"
                  ? "bg-violet-100 text-violet-700 border border-violet-200"
                  : "bg-violet-500/20 text-violet-300 border border-violet-500/30"
              }`}>
                v0.3.0
              </span>

              {/* Theme Toggle Switch Pill */}
              <button
                type="button"
                onClick={toggleTheme}
                className={`ml-1.5 inline-flex items-center gap-1 px-2 py-0.5 rounded-full text-[10px] font-semibold transition-all cursor-pointer shadow-xs border ${
                  theme === "light"
                    ? "bg-amber-100/80 hover:bg-amber-200/90 text-amber-900 border-amber-300/80"
                    : "bg-violet-950/80 hover:bg-violet-900/90 text-violet-200 border-violet-600/40"
                }`}
                title={theme === "light" ? tr("Zum dunklen Theme wechseln") : tr("Zum eleganten hellen Theme wechseln")}
              >
                {theme === "light" ? (
                  <>
                    <Sun className="w-3 h-3 text-amber-600 fill-amber-500" />
                    <span>{tr("Hell")}</span>
                  </>
                ) : (
                  <>
                    <Moon className="w-3 h-3 text-violet-400 fill-violet-400/30" />
                    <span>{tr("Dunkel")}</span>
                  </>
                )}
              </button>

              {/* Language Toggle Pill (DE / EN) */}
              <button
                type="button"
                onClick={toggleLang}
                className={`inline-flex items-center gap-0.5 px-1.5 py-0.5 rounded-full text-[10px] font-semibold transition-all cursor-pointer shadow-xs border ${
                  theme === "light"
                    ? "bg-white hover:bg-slate-100 text-slate-700 border-slate-300"
                    : "bg-slate-800 hover:bg-slate-700 text-slate-200 border-slate-600/60"
                }`}
                title={lang === "de" ? "Switch to English" : "Auf Deutsch umschalten"}
              >
                <span className={lang === "de" ? "font-bold" : "opacity-50"}>DE</span>
                <span className="opacity-40">/</span>
                <span className={lang === "en" ? "font-bold" : "opacity-50"}>EN</span>
              </button>
            </div>
          </div>
        </div>

        {/* Global Live Status Chips */}
        <div className="hidden md:flex items-center gap-2.5">
          <div className="hidden min-[1100px]:flex items-center gap-1.5 px-2.5 py-0.5 rounded-full bg-slate-800/60 border border-slate-700/60 text-[11px] whitespace-nowrap shrink-0">
            <span className={theme === "light" ? "text-slate-600" : "text-slate-300"}>{tr("Bibliothek:")}</span>
            <span className={`font-semibold ${theme === "light" ? "text-slate-900" : "text-slate-200"}`}>
              {tr("{n} Titel", { n: data?.games.length || 0 })}
            </span>
          </div>

          <div className="flex items-center gap-1.5 px-2.5 py-0.5 rounded-full bg-slate-800/60 border border-slate-700/60 text-[11px] whitespace-nowrap shrink-0">
            <span className={`w-1.5 h-1.5 rounded-full ${theme === "light" ? "bg-emerald-600" : "bg-emerald-400"}`}></span>
            <span className={theme === "light" ? "text-slate-600" : "text-slate-300"}>{tr("Installiert:")}</span>
            <span className={`font-semibold ${theme === "light" ? "text-emerald-700" : "text-emerald-300"}`}>
              {tr("{n} auf PC", { n: installedCount })}
            </span>
          </div>

          <div className="flex items-center gap-1.5 px-2.5 py-0.5 rounded-full bg-slate-800/60 border border-slate-700/60 text-[11px] whitespace-nowrap shrink-0">
            <span
              className={`w-1.5 h-1.5 rounded-full ${
                data?.uevr_status.active_injector_running
                  ? `animate-pulse shadow-sm ${theme === "light" ? "bg-emerald-600 shadow-emerald-600" : "bg-emerald-400 shadow-emerald-400"}`
                  : "bg-slate-500"
              }`}
            />
            <span className={theme === "light" ? "text-slate-600" : "text-slate-300"}>UEVR:</span>
            <span
              className={`font-semibold ${
                data?.uevr_status.active_injector_running
                  ? theme === "light" ? "text-emerald-700" : "text-emerald-300"
                  : theme === "light" ? "text-slate-900" : "text-slate-200"
              }`}
            >
              {data?.uevr_status.active_injector_running ? tr("Aktiv") : tr("Bereit")}
            </span>
          </div>

          {/* UEVR profiles in AppData: new ones (amber, pulses 5x per detection) or hidden ones (grey) */}
          {newProfiles.length > 0 && (
            <button
              key={newProfileAttentionKey}
              type="button"
              onClick={openNewProfilesDialog}
              className={`vrmm-attention flex items-center gap-1.5 px-2.5 py-0.5 rounded-full border text-[11px] font-semibold cursor-pointer transition-colors whitespace-nowrap shrink-0 ${
                theme === "light"
                  ? "bg-amber-100 hover:bg-amber-200 text-amber-900 border-amber-400"
                  : "bg-amber-500/15 hover:bg-amber-500/25 text-amber-300 border-amber-500/50"
              }`}
              title={tr("In AppData gefundene UEVR-Profile ohne Sicherung im Mod-Ordner")}
            >
              <DownloadCloud className="w-3 h-3" />
              <span>
                {newProfiles.length === 1 ? tr("1 neues") : tr("{n} neue", { n: newProfiles.length })} <span className="hidden xl:inline">{tr("UEVR-")}</span>{newProfiles.length === 1 ? tr("Profil") : tr("Profile")}
              </span>
            </button>
          )}

          {newProfiles.length === 0 && newProfileIgnoredCount > 0 && (
            <button
              type="button"
              onClick={openNewProfilesDialog}
              className="flex items-center gap-1.5 px-2.5 py-0.5 rounded-full border text-[11px] font-medium cursor-pointer transition-colors whitespace-nowrap shrink-0 bg-slate-800/60 hover:bg-slate-700/70 text-slate-300 border-slate-700/60"
              title={tr("Ausgeblendete UEVR-Profile in AppData ansehen und wieder einblenden")}
            >
              <EyeOff className="w-3 h-3" />
              <span>
                {newProfileIgnoredCount === 1 ? tr("1 ausgeblendetes") : tr("{n} ausgeblendete", { n: newProfileIgnoredCount })} <span className="hidden xl:inline">{tr("UEVR-")}</span>{newProfileIgnoredCount === 1 ? tr("Profil") : tr("Profile")}
              </span>
            </button>
          )}
        </div>

        {/* Top Actions: Management-Buttons (Rechtsbündig von links nach rechts) */}
        <div className="flex items-center gap-1.5">
          {/* 1. VR Mods Ordner festlegen */}
          <button
            onClick={handlePickVrModsFolder}
            className={`flex items-center gap-1.5 px-2.5 py-1 text-[11px] font-medium rounded-md transition-colors shadow-xs border cursor-pointer ${
              theme === "light"
                ? "bg-white hover:bg-slate-50 text-slate-800 border-slate-300"
                : "bg-slate-800 hover:bg-slate-700 text-slate-200 border-slate-700/60 shadow-sm"
            }`}
            title={tr("VR Mods Hauptverzeichnis auswählen")}
          >
            <FolderPlus className={`w-3 h-3 ${theme === "light" ? "text-amber-600" : "text-amber-400"}`} />
            <span>{tr("VR Mods ordner festlegen")}</span>
          </button>

          {/* 2. VR Mods Ordner öffnen */}
          <button
            onClick={() => openPath(data?.vr_mods_root || "C:\\Users\\eisen\\Downloads\\VR Mods")}
            className={`flex items-center gap-1.5 px-2.5 py-1 text-[11px] font-medium rounded-md transition-colors shadow-xs border ${
              theme === "light"
                ? "bg-white hover:bg-slate-50 text-slate-800 border-slate-300"
                : "bg-slate-800 hover:bg-slate-700 text-slate-200 border-slate-700/60 shadow-sm"
            }`}
            title={tr("VR Mods Ordner im Windows Explorer öffnen")}
          >
            <FolderOpen className={`w-3 h-3 ${theme === "light" ? "text-amber-600" : "text-amber-400"}`} />
            <span>{tr("VR Mods Ordner öffnen")}</span>
          </button>

          {/* 3. UEVR Manager */}
          <button
            onClick={openUevrManager}
            className={`flex items-center gap-1.5 px-2.5 py-1 text-[11px] font-medium rounded-md transition-colors shadow-xs border cursor-pointer ${
              showUevrManager
                ? theme === "light"
                  ? "bg-purple-100 hover:bg-purple-200 text-purple-900 border-purple-400"
                  : "bg-purple-900/60 hover:bg-purple-800/60 text-purple-100 border-purple-500/70"
                : theme === "light"
                ? "bg-white hover:bg-slate-50 text-slate-800 border-slate-300"
                : "bg-slate-800 hover:bg-slate-700 text-purple-200 border-purple-900/60"
            }`}
            title={tr("UEVR Manager öffnen (Versionen, Downloads, Einstellungen)")}
          >
            <Sliders className={`w-3 h-3 ${theme === "light" ? "text-slate-700" : "text-purple-400"}`} />
            <span>UEVR Manager</span>
          </button>

          {/* 4. UEVR starten */}
          <button
            onClick={launchUevr}
            className={`flex items-center gap-1.5 px-2.5 py-1 text-[11px] font-medium rounded-md transition-colors shadow-xs border ${
              theme === "light"
                ? "bg-white hover:bg-slate-50 text-slate-800 border-slate-300"
                : "bg-slate-800 hover:bg-slate-700 text-purple-200 border-purple-900/60"
            }`}
            title={tr("UEVR Injector starten")}
          >
            <Play className={`w-3 h-3 ${theme === "light" ? "text-slate-700 fill-slate-700" : "text-purple-400 fill-current"}`} />
            <span>{tr("UEVR starten")}</span>
          </button>

          {/* 5. Reload Libraries (ganz rechts) */}
          <button
            onClick={() => refreshData(true)}
            disabled={loading}
            className={`p-1.5 rounded-md transition-colors border ${
              theme === "light"
                ? "bg-white hover:bg-slate-50 text-slate-700 hover:text-slate-900 border-slate-300"
                : "bg-slate-800/80 hover:bg-slate-700 text-slate-300 hover:text-white border-slate-700/50"
            }`}
            title={tr("Bibliotheken & Mods neu einlesen (erzwingen)")}
          >
            <RefreshCw className={`w-3.5 h-3.5 ${loading ? "animate-spin text-violet-400" : ""}`} />
          </button>
        </div>
      </header>

      {/* 2. BODY LAYOUT */}
      <div className="flex-1 flex overflow-hidden">
        {/* LEFT NAVIGATION FRAME */}
        <aside className="w-56 border-r border-slate-800/80 bg-slate-900/50 flex flex-col justify-between flex-shrink-0 select-none">
          <div className="p-2.5 flex flex-col gap-2.5 overflow-y-auto">
            {/* Categories */}
            <div className="flex flex-col gap-0.5 ">
              <span className={`text-[9px] font-semibold tracking-wider uppercase px-2 mb-0.5 ${
                theme === "light" ? "text-slate-700 font-bold" : "text-slate-300"
              }`}>
                {tr("Kategorie")}
              </span>

              {[
                {
                  id: "CAT_UEVR",
                  label: tr("UEVR Profile"),
                  icon: Cpu,
                  count: counts.uevr,
                  color: "text-purple-400",
                  activeColor: "bg-purple-600/20 text-purple-200 border-purple-500/40",
                  activeColorLight: "bg-purple-100 text-slate-900 border-purple-400",
                  badgeColor: "bg-purple-500/30 text-purple-200"
                },
                {
                  id: "CAT_STANDALONE",
                  label: "Standalone Mods",
                  icon: Sparkles,
                  count: counts.standalone,
                  color: "text-yellow-400",
                  activeColor: "bg-yellow-600/20 text-yellow-200 border-yellow-500/40",
                  activeColorLight: "bg-yellow-100 text-slate-900 border-yellow-400",
                  badgeColor: "bg-yellow-500/30 text-yellow-200"
                },
                {
                  id: "CAT_PRAYDOG",
                  label: "Capcom / praydog",
                  icon: Gamepad2,
                  count: counts.praydog,
                  color: "text-emerald-400",
                  activeColor: "bg-emerald-600/20 text-emerald-200 border-emerald-500/40",
                  activeColorLight: "bg-emerald-100 text-slate-900 border-emerald-400",
                  badgeColor: "bg-emerald-500/30 text-emerald-200"
                },
                {
                  id: "CAT_LUKEROSS",
                  label: "Luke Ross REAL",
                  icon: Headphones,
                  count: counts.lukeross,
                  color: "text-blue-400",
                  activeColor: "bg-blue-600/20 text-blue-200 border-blue-500/40",
                  activeColorLight: "bg-blue-100 text-slate-900 border-blue-400",
                  badgeColor: "bg-blue-500/30 text-blue-200"
                },
                {
                  id: "CAT_VRGIN",
                  label: "VRGIN (Unity)",
                  icon: Archive,
                  count: counts.vrgin,
                  color: "text-fuchsia-400",
                  activeColor: "bg-fuchsia-600/20 text-fuchsia-200 border-fuchsia-500/40",
                  activeColorLight: "bg-fuchsia-100 text-slate-900 border-fuchsia-400",
                  badgeColor: "bg-fuchsia-500/30 text-fuchsia-200"
                },
                {
                  id: "CAT_UUVR",
                  label: "UUVR (Unity)",
                  icon: Archive,
                  count: counts.uuvr,
                  color: "text-cyan-400",
                  activeColor: "bg-cyan-600/20 text-cyan-200 border-cyan-500/40",
                  activeColorLight: "bg-cyan-100 text-slate-900 border-cyan-400",
                  badgeColor: "bg-cyan-500/30 text-cyan-200"
                }
              ].map((item) => {
                const Icon = item.icon;
                const isActive = isFilterActive(item.id);
                return (
                  <button
                    key={item.id}
                    onClick={() => setOrToggleFilter(item.id)}
                    className={`flex items-center justify-between px-2 py-1 rounded text-[11px] font-medium transition-all ${
                      isActive
                        ? theme === "light"
                          ? `${item.activeColorLight} text-slate-900 font-semibold border shadow-sm`
                          : `${item.activeColor} border shadow-sm`
                        : theme === "light"
                        ? "text-slate-900 hover:bg-slate-200/80 hover:text-black border border-transparent font-medium"
                        : "text-slate-300 hover:bg-slate-800/60 hover:text-white border border-transparent"
                    }`}
                  >
                    <div className="flex items-center gap-1.5 truncate">
                      <Icon className={`w-3 h-3 flex-shrink-0 ${item.color || "text-slate-400"}`} />
                      <span className={`truncate ${theme === "light" ? "text-slate-900 font-medium" : ""}`}>{item.label}</span>
                    </div>
                    {item.count !== undefined && (
                      <span
                        className={`text-[9px] px-1 py-0.2 rounded font-mono ${
                          isActive
                            ? theme === "light"
                              ? "bg-slate-300/80 text-slate-900 font-bold"
                              : item.badgeColor
                            : theme === "light"
                            ? "bg-slate-200 text-slate-700 font-medium"
                            : "bg-slate-800 text-slate-300"
                        }`}
                      >
                        {item.count}
                      </span>
                    )}
                  </button>
                );
              })}
            </div>

            {/* Custom Flags Filters */}
            <div className="flex flex-col gap-1 border-t border-slate-800/60 pt-2">
              <span className={`text-[9px] font-semibold tracking-wider uppercase px-2 mb-0.5 ${
                theme === "light" ? "text-slate-700 font-bold" : "text-slate-300"
              }`}>
                {tr("Filter & Support")}
              </span>

              {[
                {
                  id: "FAVORITES",
                  label: tr("Favoriten"),
                  icon: <Star className={`w-3 h-3 ${isFilterActive("FAVORITES") ? "fill-orange-500 text-orange-500" : "text-orange-400"}`} />,
                  count: counts.favorites,
                  activeColor: "bg-orange-500/20 text-orange-300 border-orange-500/40",
                  activeColorLight: "bg-orange-100 text-slate-900 border-orange-400 font-semibold",
                  badgeColor: "bg-orange-500/30 text-orange-200"
                },
                {
                  id: "MOTION_CONTROLLERS",
                  label: "Motion Controller",
                  icon: <Headphones className="w-3 h-3 text-violet-400" />,
                  count: counts.motionControllers,
                  activeColor: "bg-violet-500/20 text-violet-300 border-violet-500/40",
                  activeColorLight: "bg-violet-100 text-slate-900 border-violet-400 font-semibold",
                  badgeColor: "bg-violet-500/30 text-violet-200"
                },
                {
                  id: "GAMEPAD",
                  label: "Gamepad Support",
                  icon: <Gamepad2 className="w-3 h-3 text-blue-400" />,
                  count: counts.gamepad,
                  activeColor: "bg-blue-500/20 text-blue-300 border-blue-500/40",
                  activeColorLight: "bg-blue-100 text-slate-900 border-blue-400 font-semibold",
                  badgeColor: "bg-blue-500/30 text-blue-200"
                },
                {
                  id: "SIX_DOF",
                  label: "6DOF",
                  icon: <Boxes className="w-3 h-3 text-cyan-400" />,
                  count: counts.sixDof,
                  activeColor: "bg-cyan-500/20 text-cyan-300 border-cyan-500/40",
                  activeColorLight: "bg-cyan-100 text-slate-900 border-cyan-400 font-semibold",
                  badgeColor: "bg-cyan-500/30 text-cyan-200"
                },
                {
                  id: "THREE_DOF",
                  label: "3DOF",
                  icon: <Compass className="w-3 h-3 text-amber-400" />,
                  count: counts.threeDof,
                  activeColor: "bg-amber-500/20 text-amber-300 border-amber-500/40",
                  activeColorLight: "bg-amber-100 text-slate-900 border-amber-400 font-semibold",
                  badgeColor: "bg-amber-500/30 text-amber-200"
                },
                {
                  id: "FIRST_PERSON",
                  label: "1st Person",
                  icon: <Eye className="w-3 h-3 text-teal-400" />,
                  count: counts.firstPerson,
                  activeColor: "bg-teal-500/20 text-teal-300 border-teal-500/40",
                  activeColorLight: "bg-teal-100 text-slate-900 border-teal-400 font-semibold",
                  badgeColor: "bg-teal-500/30 text-teal-200"
                },
                {
                  id: "THIRD_PERSON",
                  label: "3rd Person",
                  icon: <User className="w-3 h-3 text-indigo-400" />,
                  count: counts.thirdPerson,
                  activeColor: "bg-indigo-500/20 text-indigo-300 border-indigo-500/40",
                  activeColorLight: "bg-indigo-100 text-slate-900 border-indigo-400 font-semibold",
                  badgeColor: "bg-indigo-500/30 text-indigo-200"
                }
              ].map((item) => {
                const isActive = isFilterActive(item.id);
                return (
                  <button
                    key={item.id}
                    onClick={() => setOrToggleFilter(item.id)}
                    className={`flex items-center justify-between px-2 py-1 rounded text-[11px] font-medium transition-all ${
                      isActive
                        ? theme === "light"
                          ? `${item.activeColorLight} text-slate-900 font-semibold border shadow-sm`
                          : `${item.activeColor} border shadow-sm`
                        : theme === "light"
                        ? "text-slate-900 hover:bg-slate-200/80 hover:text-black border border-transparent font-medium"
                        : "text-slate-300 hover:bg-slate-800/60 hover:text-white border border-transparent"
                    }`}
                  >
                    <div className="flex items-center gap-1.5">
                      {item.icon}
                      <span className={theme === "light" ? "text-slate-900 font-medium" : ""}>{item.label}</span>
                    </div>
                    <span
                      className={`text-[9px] px-1 py-0.2 rounded font-mono ${
                        isActive
                          ? theme === "light"
                            ? "bg-slate-300/80 text-slate-900 font-bold"
                            : item.badgeColor
                          : theme === "light"
                          ? "bg-slate-200 text-slate-700 font-medium"
                          : "bg-slate-800 text-slate-300"
                      }`}
                    >
                      {item.count}
                    </span>
                  </button>
                );
              })}

              <div className="px-2 pt-1 flex items-center justify-between text-[11px] text-slate-300">
                <span className={theme === "light" ? "text-slate-700 font-medium" : "text-slate-300"}>{tr("Min. Sterne:")}</span>
                <div className="flex gap-0.5">
                  {[1, 2, 3, 4, 5].map((star) => {
                    const ratingId = `RATING_${star}`;
                    const isStarActive = isFilterActive(ratingId);
                    return (
                      <button
                        key={star}
                        onClick={() => setOrToggleFilter(ratingId)}
                        className={`p-0.5 transition-transform ${
                          isStarActive
                            ? "text-orange-500 scale-125 font-bold"
                            : theme === "light"
                            ? "icon-muted text-slate-400 hover:text-slate-700"
                            : "icon-muted text-slate-600 hover:text-slate-400"
                        }`}
                        title={tr("Mindestens {n} Sterne", { n: star })}
                      >
                        ★
                      </button>
                    );
                  })}
                </div>
              </div>
            </div>

            {/* Store Filter */}
            <div className="flex flex-col gap-0.5 border-t border-slate-800/60 pt-2">
              <span className={`text-[9px] font-semibold tracking-wider uppercase px-2 mb-0.5 ${
                theme === "light" ? "text-slate-700 font-bold" : "text-slate-300"
              }`}>
                Gamestore
              </span>
              {[
                {
                  id: "STORE_STEAM",
                  label: "Steam",
                  icon: <SteamIcon className={`w-3 h-3 ${theme === "light" ? "text-[#0369a1]" : "text-sky-400"}`} />,
                  count: counts.steam,
                  activeColor: "bg-sky-600/20 text-sky-200 border-sky-500/40",
                  activeColorLight: "bg-sky-100 text-slate-900 border-sky-400 font-semibold",
                  badgeColor: "bg-sky-500/30 text-sky-200"
                },
                {
                  id: "STORE_EPIC",
                  label: "Epic Games",
                  icon: <EpicGamesIcon className={`w-3 h-3 ${theme === "light" ? "text-slate-900" : "text-white"}`} />,
                  count: counts.epic,
                  activeColor: "bg-slate-700/40 text-slate-200 border-slate-600/50",
                  activeColorLight: "bg-slate-200 text-slate-900 border-slate-400 font-semibold",
                  badgeColor: "bg-slate-700 text-slate-200"
                },
                {
                  id: "STORE_NONE",
                  label: tr("Ohne Store / Flat"),
                  icon: null,
                  count: counts.noneStore,
                  activeColor: "bg-violet-600/20 text-violet-200 border-violet-500/40",
                  activeColorLight: "bg-violet-100 text-slate-900 border-violet-400 font-semibold",
                  badgeColor: "bg-violet-500/30 text-violet-200"
                }
              ].map((st) => {
                const isActive = isFilterActive(st.id);
                return (
                  <button
                    key={st.id}
                    onClick={() => setOrToggleFilter(st.id)}
                    className={`flex items-center justify-between px-2 py-1 rounded text-[11px] font-medium transition-all ${
                      isActive
                        ? theme === "light"
                          ? `${st.activeColorLight} text-slate-900 font-semibold border shadow-sm`
                          : `${st.activeColor} border shadow-sm`
                        : theme === "light"
                        ? "text-slate-900 hover:bg-slate-200/80 hover:text-black border border-transparent font-medium"
                        : "text-slate-300 hover:bg-slate-800/60 hover:text-white border border-transparent"
                    }`}
                  >
                    <span className="flex items-center gap-1.5">
                      {st.icon}
                      <span className={theme === "light" ? "text-slate-900 font-medium" : ""}>{st.label}</span>
                    </span>
                    <span
                      className={`text-[9px] px-1 py-0.2 rounded font-mono ${
                        isActive
                          ? theme === "light"
                            ? "bg-slate-300/80 text-slate-900 font-bold"
                            : st.badgeColor
                          : theme === "light"
                          ? "bg-slate-200 text-slate-700 font-medium"
                          : "bg-slate-800 text-slate-300"
                      }`}
                    >
                      {st.count}
                    </span>
                  </button>
                );
              })}
            </div>

            {/* Installation Status Filter */}
            <div className="flex flex-col gap-0.5 border-t border-slate-800/60 pt-2">
              <span className={`text-[9px] font-semibold tracking-wider uppercase px-2 mb-0.5 ${
                theme === "light" ? "text-slate-700 font-bold" : "text-slate-300"
              }`}>
                {tr("Status / Installation")}
              </span>
              {[
                {
                  id: "ALL",
                  label: tr("Alle Spiele"),
                  icon: <MonitorPlay className="w-3.5 h-3.5 text-slate-400" />,
                  count: counts.all,
                  activeColor: "bg-violet-600/20 text-violet-200 border-violet-500/40",
                  activeColorLight: "bg-violet-100 text-slate-900 border-violet-400 font-semibold",
                  badgeColor: "bg-violet-500/30 text-violet-200"
                },
                {
                  id: "STATUS_MOD_INSTALLED",
                  label: tr("Installiert mit Mod"),
                  icon: <VrHeadsetIcon className="w-3.5 h-3.5 text-emerald-400" />,
                  count: counts.modInstalled,
                  activeColor: "bg-emerald-600/20 text-emerald-200 border-emerald-500/40",
                  activeColorLight: "bg-emerald-100 text-slate-900 border-emerald-400 font-semibold",
                  badgeColor: "bg-emerald-500/30 text-emerald-200"
                },
                {
                  id: "STATUS_GAME_INSTALLED",
                  label: tr("Spiel installiert"),
                  icon: <CheckCircle2 className="w-3.5 h-3.5 text-sky-400" />,
                  count: counts.gameInstalled,
                  activeColor: "bg-sky-600/20 text-sky-200 border-sky-500/40",
                  activeColorLight: "bg-sky-100 text-slate-900 border-sky-400 font-semibold",
                  badgeColor: "bg-sky-500/30 text-sky-200"
                },
                {
                  id: "STATUS_NOT_INSTALLED",
                  label: tr("Nicht installiert"),
                  icon: <span className="inline-block w-2.5 h-2.5 rounded-full bg-slate-600 mx-0.5" />,
                  count: counts.notInstalled,
                  activeColor: "bg-slate-700/40 text-slate-200 border-slate-600/50",
                  activeColorLight: "bg-slate-200 text-slate-900 border-slate-400 font-semibold",
                  badgeColor: "bg-slate-700 text-slate-300"
                },
                {
                  id: "STATUS_NOT_OWNED",
                  label: tr("Ohne Lizenz"),
                  icon: <ShoppingCart className="w-3.5 h-3.5 text-amber-400" />,
                  count: counts.notOwned,
                  activeColor: "bg-amber-600/20 text-amber-200 border-amber-500/40",
                  activeColorLight: "bg-amber-100 text-slate-900 border-amber-400 font-semibold",
                  badgeColor: "bg-amber-500/30 text-amber-200"
                },
                {
                  id: "STATUS_HIDDEN",
                  label: tr("Ausgeblendet"),
                  icon: <EyeOff className="w-3.5 h-3.5 text-rose-400" />,
                  count: counts.hidden,
                  activeColor: "bg-rose-950/50 text-rose-200 border-rose-500/40",
                  activeColorLight: "bg-rose-100 text-slate-900 border-rose-400 font-semibold",
                  badgeColor: "bg-rose-900/60 text-rose-200"
                }
              ].map((item) => {
                const isActive = isFilterActive(item.id);
                return (
                  <button
                    key={item.id}
                    onClick={() => setOrToggleFilter(item.id)}
                    className={`flex items-center justify-between px-2 py-1.5 rounded text-[11px] font-medium transition-all ${
                      isActive
                        ? theme === "light"
                          ? `${item.activeColorLight} text-slate-900 font-semibold border shadow-sm`
                          : `${item.activeColor} border shadow-sm`
                        : theme === "light"
                        ? "text-slate-900 hover:bg-slate-200/80 hover:text-black border border-transparent font-medium"
                        : "text-slate-300 hover:bg-slate-800/60 hover:text-white border border-transparent"
                    }`}
                  >
                    <div className="flex items-center gap-1.5">
                      {item.icon}
                      <span className={theme === "light" ? "text-slate-900 font-medium" : ""}>{item.label}</span>
                    </div>
                    <span
                      className={`text-[9px] px-1 py-0.2 rounded font-mono ${
                        isActive
                          ? theme === "light"
                            ? "bg-slate-300/80 text-slate-900 font-bold"
                            : item.badgeColor
                          : theme === "light"
                          ? "bg-slate-200 text-slate-700 font-medium"
                          : "bg-slate-800 text-slate-300"
                      }`}
                    >
                      {item.count}
                    </span>
                  </button>
                );
              })}
            </div>
          </div>

          <div className="p-2.5 border-t border-slate-800/80 bg-slate-900/80 text-[10px] text-slate-300 flex items-center justify-between">
            <span className={theme === "light" ? "text-slate-700 font-medium" : "text-slate-300"}>Steam & Epic Games</span>
            <span className="font-mono text-emerald-400">{tr("Bereit")}</span>
          </div>
        </aside>

        {/* MIDDLE CONTENT: TABLE */}
        <main className="flex-1 flex flex-col overflow-hidden bg-[#090d16]">
          {/* TOOLBAR */}
          <div className="h-10 border-b border-slate-800/80 px-3 flex items-center justify-between bg-slate-900/40 flex-shrink-0 z-20">
            <div className="relative w-72">
              <Search className="w-3 h-3 absolute left-2.5 top-2 text-slate-300" />
              <input
                type="text"
                placeholder={tr("Spiel oder Parameter suchen...")}
                value={search}
                onChange={(e) => setSearch(e.target.value)}
                className="w-full bg-slate-900/80 border border-slate-700/60 rounded pl-7 pr-6 py-0.5 text-[11px] text-slate-200 placeholder-slate-500 focus:outline-none focus:border-violet-500 transition-colors"
              />
              {search && (
                <button
                  onClick={() => setSearch("")}
                  className="absolute right-2 top-1.5 text-slate-300 hover:text-white"
                >
                  <X className="w-3 h-3" />
                </button>
              )}
            </div>

            <div className={`text-[11px] flex items-center gap-2 ${theme === "light" ? "text-slate-700" : "text-slate-300"}`}>
              <div>
                <span className="font-semibold text-slate-200">{filteredAndSortedGames.length}</span>{" "}
                {tr("von {n} Spielen", { n: data?.games.length || 0 })}
              </div>
              {activeFilters.size > 0 && (
                <button
                  onClick={() => setActiveFilters(new Set())}
                  className="flex items-center gap-1 text-[10px] bg-slate-800 hover:bg-slate-700 text-violet-300 px-2 py-0.5 rounded border border-violet-500/30 transition-colors"
                  title={tr("Alle aktiven Filter aufheben")}
                >
                  <span>{tr("{n} aktiv", { n: activeFilters.size })}</span>
                  <X className="w-2.5 h-2.5" />
                </button>
              )}
              {loading && data && (
                <div className="flex items-center gap-1.5 text-violet-400 font-medium animate-pulse">
                  <RefreshCw className="w-3 h-3 animate-spin" />
                  <span>{statusMessage || tr("Aktualisiere...")}</span>
                </div>
              )}
            </div>

            <div className="flex items-center gap-2">
              <div className={`flex items-center gap-1 text-[11px] ${theme === "light" ? "text-slate-700" : "text-slate-300"}`}>
                <ArrowUpDown className="w-3 h-3" />
                <select
                  value={sortBy}
                  onChange={(e) => setSortBy(e.target.value as SortOption)}
                  className="bg-slate-900 border border-slate-700/60 rounded px-1.5 py-0.5 text-[11px] text-slate-300 focus:outline-none focus:border-violet-500"
                >
                  <option value="installed">{tr("Installiert zuerst")}</option>
                  <option value="last-played">{tr("Zuletzt gestartet")}</option>
                  <option value="rating">{tr("Beste Bewertung (★)")}</option>
                  <option value="name-asc">Name (A → Z)</option>
                  <option value="name-desc">Name (Z → A)</option>
                  <option value="category">{tr("Kategorie")}</option>
                  <option value="store">Store</option>
                </select>
              </div>


            </div>
          </div>

          {/* TABLE CONTAINER */}
          <div
            ref={tableContainerRef}
            onScroll={(e) => {
              savedTableScrollTop.current = e.currentTarget.scrollTop;
            }}
            className="flex-1 overflow-y-auto"
          >
            {loading && !data ? (
              <div className="h-full flex flex-col items-center justify-center gap-2 text-slate-300">
                <RefreshCw className="w-5 h-5 animate-spin text-violet-400" />
                <span className="text-xs">{statusMessage || tr("Lade Daten...")}</span>
              </div>
            ) : filteredAndSortedGames.length === 0 ? (
              <div className="h-full flex flex-col items-center justify-center gap-2 text-slate-300 p-8">
                <AlertCircle className="w-6 h-6 text-slate-400" />
                <p className="text-xs font-medium text-slate-300">{tr("Keine Spiele für diesen Filter gefunden.")}</p>
                <button
                  onClick={() => {
                    setSearch("");
                    setActiveFilters(new Set());
                  }}
                  className="text-xs text-violet-400 hover:underline"
                >
                  {tr("Alle Filter zurücksetzen")}
                </button>
              </div>
            ) : (
              <table className="w-full text-left border-collapse text-xs table-fixed">
                {/* TABLE HEADER (STRICTLY CONFIGURED PER USER SPEC) */}
                <thead className={`sticky top-0 z-10 backdrop-blur-md border-b text-[9.5px] font-medium tracking-tight ${
                  theme === "light"
                    ? "bg-slate-100/95 border-slate-200 text-slate-700"
                    : "bg-slate-900/95 border-slate-800 text-slate-300"
                }`}>
                  <tr>
                    <th className="py-1 px-1 w-6 text-center shrink-0">
                      <button
                        type="button"
                        onClick={() => {
                          const allSelected =
                            filteredAndSortedGames.length > 0 &&
                            filteredAndSortedGames.every((g) => selectedGameIds.has(g.id));
                          if (allSelected) {
                            setSelectedGameIds(new Set());
                            setLastSelectedId(null);
                          } else {
                            const newIds = new Set(filteredAndSortedGames.map((g) => g.id));
                            setSelectedGameIds(newIds);
                            if (filteredAndSortedGames.length > 0) {
                              setLastSelectedId(filteredAndSortedGames[filteredAndSortedGames.length - 1].id);
                            }
                          }
                        }}
                        className={`w-3.5 h-3.5 mx-auto rounded flex items-center justify-center transition-all cursor-pointer ${
                          filteredAndSortedGames.length > 0 &&
                          filteredAndSortedGames.every((g) => selectedGameIds.has(g.id))
                            ? "bg-purple-600 text-white border border-purple-300 shadow-xs"
                            : selectedGameIds.size > 0
                            ? "bg-purple-600/50 text-white border border-purple-400"
                            : theme === "light"
                            ? "border border-slate-400 bg-white hover:border-slate-600"
                            : "border border-slate-600 bg-slate-900/60 hover:border-slate-400"
                        }`}
                        title={tr("Alle sichtbaren Einträge auswählen")}
                      >
                        {filteredAndSortedGames.length > 0 &&
                        filteredAndSortedGames.every((g) => selectedGameIds.has(g.id)) ? (
                          <Check className="w-2.5 h-2.5 stroke-[3] checkmark-white" style={{ color: "#ffffff", stroke: "#ffffff" }} />
                        ) : selectedGameIds.size > 0 ? (
                          <div className="w-1.5 h-1.5 bg-white rounded-xs checkmark-white" style={{ backgroundColor: "#ffffff" }} />
                        ) : null}
                      </button>
                    </th>
                    <th className="py-1 px-0.5 w-10 text-center shrink-0">★</th>
                    <th className="py-1 px-0.5 w-8 text-center shrink-0">Store</th>
                    <th className="py-1 px-0.5 w-9 text-center shrink-0">Status</th>
                    <th className="py-1 px-2.5 min-w-0 font-medium">{tr("Spielname")}</th>
                    <th className="py-1 px-1.5 w-20 text-center shrink-0">{tr("Start")}</th>
                    <th className="py-1 px-2 w-36 text-right shrink-0">{tr("Aktionen")}</th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-slate-800/40">
                  {filteredAndSortedGames.map((game, idx) => {
                    const badge = getCategoryBadge(game.category);
                    const isDetailSelected = selectedGame?.id === game.id;
                    const isMultiSelected = selectedGameIds.has(game.id);
                    const meta = getGameMeta(game.id);

                    return (
                      <tr
                        key={game.id}
                        ref={(el) => {
                          rowRefs.current[idx] = el;
                        }}
                        onClick={() => {
                          setSelectedIndex(idx);

                          if (selectedGame?.id === game.id) {
                            setSelectedGame(null);
                          } else {
                            setSelectedGame(game);
                            if (game.category === "UEVR") {
                              setSelectedTab("uevr_config");
                            } else {
                              setSelectedTab("guide");
                            }
                          }
                        }}
                        className={`table-row-hover group cursor-pointer h-8 transition-colors ${
                          isDetailSelected || isMultiSelected
                            ? theme === "light"
                              ? "bg-blue-400 text-white font-medium border-l-2 border-l-blue-200 ring-1 ring-blue-300 shadow-xs"
                              : "bg-blue-600 text-white font-medium border-l-2 border-l-blue-300 ring-1 ring-blue-400 shadow-xs"
                            : `${badge.rowBg} border-l-2 border-transparent`
                        }`}
                      >
                        {/* 0. Row Selection Checkbox */}
                        <td className="py-1 px-1 text-center shrink-0 w-6">
                          <button
                            type="button"
                            onClick={(e) => {
                              e.stopPropagation();
                              const next = new Set(selectedGameIds);
                              if (next.has(game.id)) {
                                next.delete(game.id);
                                if (lastSelectedId === game.id) {
                                  const remaining = Array.from(next);
                                  setLastSelectedId(remaining.length > 0 ? remaining[remaining.length - 1] : null);
                                }
                              } else {
                                next.add(game.id);
                                setLastSelectedId(game.id);
                              }
                              setSelectedGameIds(next);
                            }}
                            className={`w-3.5 h-3.5 mx-auto rounded flex items-center justify-center transition-all cursor-pointer ${
                              isMultiSelected
                                ? "bg-purple-600 text-white border border-purple-300 shadow-xs"
                                : theme === "light"
                                ? isDetailSelected
                                  ? "border border-blue-100 bg-blue-300/40 hover:border-white"
                                  : "border border-slate-400 bg-white hover:border-slate-600"
                                : isDetailSelected
                                ? "border border-blue-300 bg-blue-700/40 hover:border-white"
                                : "border border-slate-600 bg-slate-900/60 hover:border-slate-400"
                            }`}
                            title={isMultiSelected ? tr("Auswahl aufheben") : tr("Eintrag auswählen")}
                          >
                            {isMultiSelected && <Check className="w-2.5 h-2.5 stroke-[3] checkmark-white" style={{ color: "#ffffff", stroke: "#ffffff" }} />}
                          </button>
                        </td>

                        {/* 1. Rating Star & Favorite Medal (Kreis mit Stern ohne Band) */}
                        <td className="py-1 px-0.5 text-center shrink-0 w-10">
                          <div className="flex items-center justify-center gap-1">
                            <button
                              onClick={(e) => {
                                e.stopPropagation();
                                updateGameMeta(game.id, {
                                  rating: meta.rating >= 5 ? 0 : meta.rating + 1
                                });
                              }}
                              className="text-[11px] leading-none hover:scale-125 transition-transform"
                              title={tr("Bewertung: {n}/5 Sterne", { n: meta.rating })}
                            >
                              {meta.rating > 0 ? (
                                <span className={`font-bold ${
                                  isDetailSelected || isMultiSelected
                                    ? "text-orange-300"
                                    : theme === "light"
                                    ? "text-orange-500"
                                    : "text-orange-400"
                                }`}>
                                  {meta.rating}★
                                </span>
                              ) : (
                                <span className={
                                  isDetailSelected || isMultiSelected
                                    ? "text-blue-200 hover:text-white"
                                    : theme === "light"
                                    ? "icon-muted text-slate-400 hover:text-slate-600"
                                    : "icon-muted text-slate-500 hover:text-slate-300"
                                }>
                                  ☆
                                </span>
                              )}
                            </button>
                            <button
                              onClick={(e) => {
                                e.stopPropagation();
                                updateGameMeta(game.id, { favorite: !meta.favorite });
                              }}
                              className="p-0.5 hover:scale-125 transition-transform"
                              title={meta.favorite ? tr("Favorit entfernen") : tr("Als Favorit markieren")}
                            >
                              {/* Medaille als Kreis mit Stern (ohne Band) */}
                              <svg
                                viewBox="0 0 24 24"
                                className={`w-3.5 h-3.5 transition-colors ${
                                  meta.favorite
                                    ? isDetailSelected || isMultiSelected
                                      ? "text-orange-300 fill-orange-300"
                                      : theme === "light"
                                      ? "text-orange-500 fill-orange-500"
                                      : "text-orange-400 fill-orange-400"
                                    : isDetailSelected || isMultiSelected
                                    ? "text-blue-200 hover:text-white"
                                    : theme === "light"
                                    ? "icon-muted text-slate-400 hover:text-slate-600"
                                    : "icon-muted text-slate-600 hover:text-slate-400"
                                }`}
                              >
                                <circle
                                  cx="12"
                                  cy="12"
                                  r="9.5"
                                  fill={meta.favorite ? "currentColor" : "none"}
                                  fillOpacity={meta.favorite ? 0.2 : 0}
                                  stroke="currentColor"
                                  strokeWidth="1.75"
                                />
                                <polygon
                                  points="12 6.8 13.4 10.1 16.9 10.4 14.3 12.7 15.1 16.2 12 14.4 8.9 16.2 9.7 12.7 7.1 10.4 10.6 10.1"
                                  fill={meta.favorite ? "currentColor" : "none"}
                                  stroke="currentColor"
                                  strokeWidth="1.2"
                                  strokeLinejoin="round"
                                />
                              </svg>
                            </button>
                          </div>
                        </td>

                        {/* 2. Gamestore Badge */}
                        <td className="py-1 px-0.5 text-center shrink-0 w-8">
                          {renderStoreBadge(game.store, game.matched_steam_app_id, game.name)}
                        </td>

                        {/* 3. Status Icon */}
                        <td className="py-1 px-0.5 text-center shrink-0 w-9">
                          {game.is_installed_on_pc ? (
                            game.is_mod_installed ? (
                              <span
                                title={tr("Spiel + VR-Mod installiert (Spielbereit in VR)")}
                                className="inline-flex items-center justify-center hover:scale-110 transition-transform"
                              >
                                <VrHeadsetIcon
                                  className={`w-3.5 h-3.5 ${
                                    isDetailSelected || isMultiSelected
                                      ? "status-selected-emerald text-emerald-200 drop-shadow-[0_1px_2px_rgba(0,0,0,0.65)]"
                                      : theme === "light"
                                      ? "text-emerald-600 drop-shadow-[0_0_2px_rgba(16,185,129,0.25)]"
                                      : "text-emerald-400 drop-shadow-[0_0_4px_rgba(52,211,153,0.5)]"
                                  }`}
                                />
                              </span>
                            ) : (
                              <span
                                title={tr("Spiel auf PC installiert (VR-Mod noch nicht installiert)")}
                                className="inline-flex items-center justify-center hover:scale-110 transition-transform"
                              >
                                <CheckCircle2
                                  className={`w-3.5 h-3.5 ${
                                    isDetailSelected || isMultiSelected
                                      ? "status-selected-white text-white stroke-[2.5] drop-shadow-[0_1px_2px_rgba(0,0,0,0.55)]"
                                      : theme === "light"
                                      ? "text-sky-600 stroke-[2.25]"
                                      : "text-sky-400"
                                  }`}
                                  style={
                                    isDetailSelected || isMultiSelected
                                      ? { color: "#ffffff", stroke: "#ffffff" }
                                      : undefined
                                  }
                                />
                              </span>
                            )
                          ) : (
                            <span
                              title={tr("Nicht installiert")}
                              className={`inline-block w-1.5 h-1.5 rounded-full ${
                                isDetailSelected || isMultiSelected ? "bg-white/65" : "bg-slate-700"
                              }`}
                            />
                          )}
                        </td>

                        {/* 4. Game Name mit rechtsbündigem Mod-Typ */}
                        <td className="py-1 px-2.5 min-w-0">
                          <div className="flex items-center justify-between gap-2 min-w-0">
                            <div className="flex items-center gap-1.5 min-w-0 truncate">
                              {meta.favorite && (
                                <Star className={`w-2.5 h-2.5 flex-shrink-0 ${
                                  isDetailSelected || isMultiSelected
                                    ? "fill-orange-300 text-orange-300"
                                    : theme === "light"
                                    ? "fill-orange-500 text-orange-500"
                                    : "fill-orange-400 text-orange-400"
                                }`} />
                              )}
                              <span className={`font-medium transition-colors truncate ${
                                isDetailSelected || isMultiSelected
                                  ? "text-white"
                                  : theme === "light"
                                  ? "text-slate-900 group-hover:text-blue-700"
                                  : "text-slate-100 group-hover:text-violet-300"
                              }`}>
                                {game.name}
                              </span>

                              {/* EXTRA löschensymbol + "x Einträge löschen oder einblenden / verstecken" NUR am ZULETZT ausgewählten Eintrag */}
                              {selectedGameIds.size > 1 && lastSelectedId === game.id && (
                                <button
                                  type="button"
                                  onClick={(e) => {
                                    e.stopPropagation();
                                    openBulkDeleteModal();
                                  }}
                                  className={`ml-2 inline-flex items-center gap-1.5 px-2.5 py-0.5 rounded-full text-[10px] font-bold shadow-md transition-all shrink-0 cursor-pointer animate-in fade-in zoom-in-95 ${
                                    theme === "light"
                                      ? "bg-rose-200 hover:bg-rose-300 text-black border border-rose-300"
                                      : "bg-rose-600 hover:bg-rose-500 text-white border border-rose-400"
                                  }`}
                                  title={tr("Ausgewählte Einträge zusammen verwalten")}
                                >
                                  <Trash2 className={`w-3 h-3 shrink-0 ${theme === "light" ? "text-black" : "text-white"}`} />
                                  <span>
                                    {multiSelectedGames.some((g) => getGameMeta(g.id).hidden)
                                      ? tr("{n} Einträge löschen oder einblenden", { n: selectedGameIds.size })
                                      : tr("{n} Einträge löschen oder verstecken", { n: selectedGameIds.size })}
                                  </span>
                                </button>
                              )}
                            </div>

                            {/* Rechtsbündiger dezenter Mod-Typname */}
                            <span
                              className={`text-[11px] font-medium shrink-0 ml-auto pl-3 whitespace-nowrap tracking-wide transition-opacity ${
                                isDetailSelected || isMultiSelected
                                  ? "text-blue-100 opacity-95 font-semibold"
                                  : `opacity-80 group-hover:opacity-100 ${badge.textColor}`
                              }`}
                              title={tr("Mod-Typ: {type}", { type: badge.label })}
                            >
                              {badge.label}
                            </span>
                          </div>
                        </td>

                        

                        {/* 7. Start Column (Strikt 2 feste Slots, horizontal immer deckungsgleich) */}
                        <td className="py-1 px-1.5 text-center shrink-0 w-20">
                          <div className="inline-flex items-center justify-center gap-1">
                            {/* Slot 1: VR Launcher (bei aktivem UEVR-Profil oder aktivem/benutzerdefiniertem VR-Launcher) */}
                            {hasExecutableVrLauncher(game) ? (
                              <button
                                title={
                                  game.category === "UEVR" && !meta.custom_launcher_path
                                    ? tr("Spiel mit UEVR Profil starten")
                                    : tr("Mit VR-Launcher starten")
                                }
                                onClick={(e) => {
                                  e.stopPropagation();
                                  recordGameLaunch(game.id);
                                  if (game.category === "UEVR" && !meta.custom_launcher_path) {
                                    launchUevrWithAutoinject(game);
                                  } else {
                                    launchVrLauncher(getEffectiveLauncherPath(game), game.id, meta.launch_arguments);
                                  }
                                }}
                                className="w-6 h-6 rounded bg-amber-500 hover:bg-amber-400 text-slate-950 shadow-sm transition-colors inline-flex items-center justify-center shrink-0"
                              >
                                <Play className="w-3.5 h-3.5 fill-current" />
                              </button>
                            ) : (
                              <div className="w-6 h-6 shrink-0" />
                            )}

                            {/* Slot 2: Game Start / Install / Store Button (w-6 h-6) */}
                            <div className="w-6 h-6 flex items-center justify-center shrink-0">
                              {game.is_installed_on_pc ? (
                                <button
                                  title={
                                    meta.launch_arguments
                                      ? tr("Starten mit Parametern: {args}", { args: meta.launch_arguments })
                                      : game.store !== "None" && game.store !== "Standalone"
                                      ? tr("Spiel mit {store} starten", { store: game.store })
                                      : tr("Spiel direkt starten")
                                  }
                                  onClick={(e) => {
                                    e.stopPropagation();
                                    launchGame(
                                      game.matched_steam_app_id,
                                      meta.launch_arguments,
                                      game.store,
                                      game.matched_steam_path,
                                      getEffectiveLauncherPath(game),
                                      game.id
                                    );
                                  }}
                                  className="btn-white-fg w-6 h-6 rounded bg-emerald-600/80 hover:bg-emerald-500 text-white shadow-sm transition-colors inline-flex items-center justify-center"
                                >
                                  <Play className="w-3.5 h-3.5 fill-current" />
                                </button>
                              ) : game.is_in_library && game.matched_steam_app_id ? (
                                <button
                                  title={tr("Spiel über {store} installieren", { store: game.store !== "None" ? game.store : "Store" })}
                                  onClick={(e) => {
                                    e.stopPropagation();
                                    installStoreGame(game.matched_steam_app_id, game.store);
                                  }}
                                  className="btn-white-fg w-6 h-6 rounded bg-sky-600 hover:bg-sky-500 text-white shadow-sm transition-colors inline-flex items-center justify-center"
                                >
                                  <DownloadCloud className="w-3.5 h-3.5 text-white" style={{ color: "#ffffff", stroke: "#ffffff" }} />
                                </button>
                              ) : (
                                <button
                                  title={tr("Nicht in Bibliothek – Im {store} kaufen / ansehen", { store: game.store !== "None" ? game.store : "Store" })}
                                  onClick={(e) => {
                                    e.stopPropagation();
                                    openStorePage(game.store, game.matched_steam_app_id, game.name);
                                  }}
                                  className="w-6 h-6 rounded bg-slate-800 hover:bg-amber-600/80 text-amber-400 hover:text-white shadow-sm transition-colors inline-flex items-center justify-center"
                                >
                                  <ShoppingCart className="w-3.5 h-3.5" />
                                </button>
                              )}
                            </div>
                          </div>
                        </td>

                        {/* 8. Action Column (Strikt 4 feste Slots, immer bündig übereinander) */}
                        <td className="py-1 px-2 text-right shrink-0 w-36">
                          <div className="flex items-center justify-end gap-1">
                            {/* Slot 1: Mod entpacken & installieren */}
                            <button
                              disabled={installingGameId === game.id}
                              title={
                                installingGameId === game.id
                                  ? tr("Mod wird installiert...")
                                  : game.category === "UEVR"
                                  ? (game.active_profile_path || game.is_mod_installed ? tr("Profil ersetzen") : tr("Profil installieren"))
                                  : (game.is_mod_installed ? tr("Mod neu installieren") : tr("Mod installieren"))
                              }
                              onClick={(e) => {
                                e.stopPropagation();
                                installMod(game);
                              }}
                              className="btn-white-fg w-6 h-6 rounded bg-indigo-600/80 hover:bg-indigo-500 disabled:opacity-70 text-white transition-colors border border-indigo-500/40 inline-flex items-center justify-center shrink-0"
                            >
                              {installingGameId === game.id ? (
                                <RefreshCw className="w-3 h-3 animate-spin" />
                              ) : (
                                <Package className="w-3 h-3" />
                              )}
                            </button>

                            {/* Slot 2: Mod-Ordner / UEVR-Profilordner öffnen */}
                            <button
                              title={game.category === "UEVR" && game.active_profile_path ? tr("UEVR-Profilordner (Roaming) öffnen") : tr("Mod-Ordner öffnen")}
                              onClick={(e) => {
                                e.stopPropagation();
                                openPath((game.category === "UEVR" && game.active_profile_path) ? game.active_profile_path : game.folder_path);
                              }}
                              className={`w-6 h-6 rounded transition-colors border inline-flex items-center justify-center shrink-0 ${
                                theme === "light"
                                  ? "bg-white hover:bg-slate-100 border-slate-300 shadow-2xs"
                                  : "bg-slate-800 hover:bg-slate-700 border-slate-700/50"
                              }`}
                            >
                              <FolderOpen className={`w-3 h-3 ${theme === "light" ? "text-indigo-600" : "text-indigo-400"}`} />
                            </button>

                            {/* Slot 3: Spiele-Installationsordner öffnen */}
                            {game.matched_steam_path ? (
                              <button
                                title={tr("Spiele-Installationsordner öffnen")}
                                onClick={(e) => {
                                  e.stopPropagation();
                                  openPath(game.matched_steam_path!);
                                }}
                                className={`w-6 h-6 rounded transition-colors border inline-flex items-center justify-center shrink-0 ${
                                  theme === "light"
                                    ? "bg-white hover:bg-slate-100 border-slate-300 shadow-2xs"
                                    : "bg-slate-800 hover:bg-slate-700 border-slate-700/50"
                                }`}
                              >
                                <FolderOpen className={`w-3 h-3 ${theme === "light" ? "text-slate-700" : "text-slate-300"}`} />
                              </button>
                            ) : (
                              <div className="w-6 h-6 shrink-0" />
                            )}

                            <button
                              title={tr("Eintrag und Mod Datei(en) entfernen")}
                              onClick={(e) => {
                                e.stopPropagation();
                                openDeleteModal(game);
                              }}
                              className="w-6 h-6 rounded bg-rose-950/30 hover:bg-rose-900/50 text-rose-500 hover:text-rose-400 transition-colors border border-rose-900/40 hover:border-rose-600/60 inline-flex items-center justify-center shrink-0 cursor-pointer"
                            >
                              <Trash2 className="w-3 h-3 text-rose-500" />
                            </button>
                          </div>
                        </td>
                      </tr>
                    );
                  })}
                </tbody>
              </table>
            )}
          </div>
        </main>

        {/* RIGHT DETAIL FRAME */}
        {selectedGame && (
          <aside className="w-[460px] border-l border-slate-800/80 bg-slate-900/95 backdrop-blur-md flex flex-col flex-shrink-0 z-20">
            {/* Header */}
            <div className="p-3 border-b border-slate-800 flex items-start justify-between gap-3">
              <div className="min-w-0 flex-1">
                <h2 className="font-bold text-sm text-slate-100 leading-snug truncate">
                  {selectedGame.name}
                </h2>
                {(() => {
                  const effectiveLauncher = getEffectiveLauncherPath(selectedGame);
                  const meta = getGameMeta(selectedGame.id);
                  return effectiveLauncher ? (
                    <div className="flex items-center gap-1.5 mt-1 min-w-0">
                      <span
                        className={`text-[11px] font-mono truncate ${
                          theme === "light" ? "text-slate-700" : "text-slate-300"
                        }`}
                        title={effectiveLauncher}
                      >
                        Launcher: {effectiveLauncher.split(/[\\/]/).pop()}
                      </span>
                      <button
                        type="button"
                        onClick={() => handlePickCustomLauncher(selectedGame)}
                        className={`p-1 rounded transition-colors shrink-0 cursor-pointer border ${
                          theme === "light"
                            ? "bg-white hover:bg-slate-100 text-indigo-600 border-slate-300 shadow-2xs"
                            : "bg-slate-800 hover:bg-slate-700 text-indigo-400 border-slate-700/60"
                        }`}
                        title={tr("Andere Launcher-Datei auswählen...")}
                      >
                        <FolderOpen className="w-3 h-3" />
                      </button>
                      <button
                        type="button"
                        onClick={() => handleClearLauncher(selectedGame)}
                        className={`p-1 rounded transition-colors shrink-0 cursor-pointer border ${
                          theme === "light"
                            ? "bg-white hover:bg-rose-50 text-rose-600 border-slate-300 hover:border-rose-300 shadow-2xs"
                            : "bg-slate-800 hover:bg-rose-950/60 text-rose-400 border-slate-700/60 hover:border-rose-700/60"
                        }`}
                        title={tr("Launcher-Eintrag löschen (ohne Launcher starten)")}
                      >
                        <X className="w-3 h-3" />
                      </button>
                    </div>
                  ) : (
                    <div className="flex items-center gap-1.5 mt-1 min-w-0">
                      <span
                        className={`text-[11px] italic ${
                          theme === "light" ? "text-slate-600" : "text-slate-400"
                        }`}
                      >
                        {meta.disable_launcher ? tr("Ohne Launcher") : tr("Kein Launcher")}
                      </span>
                      <button
                        type="button"
                        onClick={() => handlePickCustomLauncher(selectedGame)}
                        className={`inline-flex items-center gap-1 px-1.5 py-0.5 rounded text-[10px] font-medium transition-colors shrink-0 cursor-pointer border ${
                          theme === "light"
                            ? "bg-white hover:bg-slate-100 text-slate-800 border-slate-300 shadow-2xs"
                            : "bg-slate-800 hover:bg-slate-700 text-slate-200 border-slate-700/60"
                        }`}
                        title={tr("Launcher-Datei vom PC auswählen...")}
                      >
                        <FolderOpen className={`w-3 h-3 ${theme === "light" ? "text-indigo-600" : "text-indigo-400"}`} />
                        <span>{tr("Launcher auswählen...")}</span>
                      </button>
                    </div>
                  );
                })()}
              </div>
              <div className="flex items-center gap-1 shrink-0">
                {getGameMeta(selectedGame.id).hidden ? (
                  <button
                    onClick={() => {
                      updateGameMeta(selectedGame.id, { hidden: false });
                      showNotification(tr("\"{name}\" wieder eingeblendet.", { name: selectedGame.name }));
                    }}
                    className="p-1 text-emerald-400 hover:text-emerald-300 rounded hover:bg-slate-800 transition-colors"
                    title={tr("Eintrag wieder einblenden")}
                  >
                    <Eye className="w-4 h-4" />
                  </button>
                ) : (
                  <button
                    onClick={() => {
                      updateGameMeta(selectedGame.id, { hidden: true });
                      showNotification(tr("\"{name}\" ausgeblendet.", { name: selectedGame.name }));
                      setSelectedGame(null);
                    }}
                    className="p-1 text-slate-400 hover:text-amber-400 rounded hover:bg-slate-800 transition-colors"
                    title={tr("Eintrag ausblenden (Dateien behalten)")}
                  >
                    <EyeOff className="w-4 h-4" />
                  </button>
                )}
                <button
                  onClick={() => setSelectedGame(null)}
                  className="p-1 text-slate-400 hover:text-slate-200 rounded"
                >
                  <X className="w-3.5 h-3.5" />
                </button>
              </div>
            </div>

            {/* Launch & Store Options */}
            <div className="p-3 border-b border-slate-800/60 bg-slate-950/40 flex flex-col gap-2">
              {/* VR Launcher Button (symbolisch gleich wie Store Play-Button, nur goldgelb) */}
              {hasExecutableVrLauncher(selectedGame) ? (
                <button
                  onClick={() => {
                    recordGameLaunch(selectedGame.id);
                    const meta = getGameMeta(selectedGame.id);
                    if (selectedGame.category === "UEVR" && !meta.custom_launcher_path) {
                      launchUevrWithAutoinject(selectedGame);
                    } else {
                      launchVrLauncher(getEffectiveLauncherPath(selectedGame), selectedGame.id, launchArgsText);
                    }
                  }}
                  className="w-full flex items-center justify-center gap-2 py-1.5 rounded-lg bg-amber-500 hover:bg-amber-400 text-slate-950 font-bold text-xs shadow-sm shadow-amber-500/20 transition-all cursor-pointer"
                >
                  <Play className="w-3.5 h-3.5 fill-current" />
                  <span>
                    {selectedGame.category === "UEVR" && !getGameMeta(selectedGame.id).custom_launcher_path
                      ? tr("Spiel mit UEVR Profil starten")
                      : tr("Mit VR-Launcher starten")}
                  </span>
                </button>
              ) : null}

              {/* Store (Steam / Epic / Standalone) Play Button (nur wenn installiert) */}
              {selectedGame.is_installed_on_pc && (
                <button
                  onClick={() =>
                    launchGame(
                      selectedGame.matched_steam_app_id,
                      launchArgsText,
                      selectedGame.store,
                      selectedGame.matched_steam_path,
                      getEffectiveLauncherPath(selectedGame),
                      selectedGame.id
                    )
                  }
                  className="btn-white-fg w-full flex items-center justify-center gap-2 py-1.5 rounded-lg bg-emerald-600 hover:bg-emerald-500 text-white font-semibold text-xs shadow-sm transition-colors cursor-pointer"
                >
                  <Play className="w-3.5 h-3.5 fill-current text-white" />
                  <span className="text-white">
                    {selectedGame.store !== "None" && selectedGame.store !== "Standalone"
                      ? tr("Spiel mit {store} starten", { store: selectedGame.store })
                      : tr("Spiel direkt starten")}
                  </span>
                </button>
              )}



              {/* Startparameter Input Line (unter Mod-Ordner Button, keine Überschrift, Placeholder grauer Text, Save Symbol rechtsbündig) */}
              <div className="flex items-center gap-1.5 mt-1.5">
                <input
                  type="text"
                  placeholder={tr("Startparameter")}
                  value={launchArgsText}
                  onChange={(e) => setLaunchArgsText(e.target.value)}
                  onKeyDown={(e) => {
                    if (e.key === "Enter") saveLaunchArgs();
                  }}
                  className="flex-1 bg-slate-900 border border-slate-700/60 rounded px-2.5 py-1 text-[11px] font-mono text-slate-200 placeholder-slate-500 focus:outline-none focus:border-violet-500"
                />
                <button
                  onClick={saveLaunchArgs}
                  title={tr("Startparameter speichern")}
                  className={`p-1.5 rounded border transition-colors shrink-0 cursor-pointer ${
                    theme === "light"
                      ? "bg-white hover:bg-violet-600 text-slate-700 hover:text-white border-slate-300 shadow-2xs"
                      : "bg-slate-800 hover:bg-violet-600 text-slate-300 hover:text-white border-slate-700/60"
                  }`}
                >
                  <Save className="w-3.5 h-3.5" />
                </button>
              </div>

              {/* Hinweis: Startparameter laut Anleitung */}
              {modHints && modHints.launch_args.length > 0 && (() => {
                const current = launchArgsText.toLowerCase();
                const missing = modHints.launch_args.filter((a) => !current.includes(a.toLowerCase()));
                const src = modHints.launch_args_source ? ` (${modHints.launch_args_source})` : "";
                return missing.length > 0 ? (
                  <div
                    className={`rounded border px-2 py-1.5 text-[11px] flex items-start gap-2 ${
                      theme === "light"
                        ? "bg-amber-50 border-amber-300 text-amber-950"
                        : "bg-amber-950/40 border-amber-600/50 text-amber-200"
                    }`}
                    title={modHints.launch_args_excerpt || ""}
                  >
                    <AlertCircle className="w-3.5 h-3.5 shrink-0 mt-0.5 text-amber-500" />
                    <div className="min-w-0 flex-1">
                      <div>{tr("Laut Anleitung{src} werden Startparameter benötigt:", { src })}</div>
                      <code className="font-mono text-[10.5px] break-all">{missing.join(" ")}</code>
                    </div>
                    <button
                      type="button"
                      onClick={() => applyHintArgs(missing)}
                      className="px-2 py-0.5 rounded bg-amber-600 hover:bg-amber-500 text-white text-[10.5px] font-semibold shrink-0 cursor-pointer"
                    >
                      {tr("Übernehmen")}
                    </button>
                  </div>
                ) : (
                  <div
                    className={`flex items-center gap-1.5 text-[10.5px] px-1 ${theme === "light" ? "text-emerald-700" : "text-emerald-400"}`}
                    title={modHints.launch_args_excerpt || ""}
                  >
                    <CheckCircle2 className="w-3 h-3" />
                    <span>{tr("Startparameter laut Anleitung gesetzt")}</span>
                  </div>
                );
              })()}

              {/* GitHub Link (unter Startparameter Box, ausgeschrieben mit Stift-Symbol für Edit, Save Symbol) */}
              <div className={`mt-1 rounded px-2 py-1 border ${
                theme === "light"
                  ? "bg-slate-100 border-slate-300"
                  : "bg-slate-900/80 border-slate-800"
              }`}>
                {isEditingGithub ? (
                  <div className="flex items-center gap-1.5">
                    <input
                      type="text"
                      placeholder="username/reponame"
                      value={customGithubInput}
                      onChange={(e) => setCustomGithubInput(e.target.value)}
                      onKeyDown={(e) => {
                        if (e.key === "Enter") saveGithubRepo();
                      }}
                      autoFocus
                      className={`flex-1 border rounded px-2 py-0.5 text-[11px] font-mono placeholder-slate-500 focus:outline-none ${
                        theme === "light"
                          ? "bg-white border-blue-400 text-blue-900 focus:border-blue-600"
                          : "bg-slate-900 border-cyan-500/50 text-cyan-300 focus:border-cyan-400"
                      }`}
                    />
                    <button
                      onClick={saveGithubRepo}
                      title={tr("GitHub Repository speichern")}
                      className="p-1 rounded bg-blue-600 hover:bg-blue-500 text-white transition-colors shrink-0"
                    >
                      <Save className="w-3 h-3" />
                    </button>
                    <button
                      onClick={() => setIsEditingGithub(false)}
                      title={tr("Abbrechen")}
                      className="p-1 rounded text-slate-400 hover:text-white transition-colors shrink-0"
                    >
                      <X className="w-3 h-3" />
                    </button>
                  </div>
                ) : (
                  <div className="flex items-center justify-between gap-1 text-[11px]">
                    {getGameMeta(selectedGame.id).custom_github_repo || selectedGame.github_repo ? (
                      <button
                        onClick={() => {
                          const repo = getGameMeta(selectedGame.id).custom_github_repo || selectedGame.github_repo;
                          openPath(`https://github.com/${repo}`);
                        }}
                        className={`font-mono text-xs font-bold hover:underline truncate flex items-center gap-1.5 text-left min-w-0 transition-colors ${
                          theme === "light"
                            ? "text-blue-700 hover:text-blue-900"
                            : "text-sky-400 hover:text-sky-300 drop-shadow-[0_0_6px_rgba(56,189,248,0.35)]"
                        }`}
                        title={`https://github.com/${getGameMeta(selectedGame.id).custom_github_repo || selectedGame.github_repo}`}
                      >
                        <span className="truncate">github.com/{getGameMeta(selectedGame.id).custom_github_repo || selectedGame.github_repo}</span>
                      </button>
                    ) : (
                      <span className={`italic ${theme === "light" ? "text-slate-700" : "text-slate-300"}`}>{tr("Kein GitHub Repository")}</span>
                    )}
                    <button
                      onClick={() => {
                        setCustomGithubInput(getGameMeta(selectedGame.id).custom_github_repo || selectedGame.github_repo || "");
                        setIsEditingGithub(true);
                      }}
                      title={tr("GitHub Link bearbeiten")}
                      className={`p-1 rounded transition-colors shrink-0 ml-1 ${
                        theme === "light"
                          ? "text-slate-700 hover:text-blue-700 hover:bg-slate-200"
                          : "text-slate-300 hover:text-cyan-300 hover:bg-slate-800"
                      }`}
                    >
                      <Edit3 className="w-3 h-3" />
                    </button>
                  </div>
                )}
              </div>
            </div>

            {/* Management & Installation */}
            <div className="p-3 border-b border-slate-800/60 bg-slate-950/30 space-y-2">
              <div className="grid grid-cols-2 gap-2">
                <button
                  disabled={installingGameId === selectedGame.id}
                  onClick={() => installMod(selectedGame)}
                  className="btn-white-fg py-1.5 px-2 rounded bg-indigo-600 hover:bg-indigo-500 disabled:opacity-70 text-white font-semibold text-[11px] flex items-center justify-center gap-1.5 shadow-sm transition-colors"
                >
                  {installingGameId === selectedGame.id ? (
                    <RefreshCw className="w-3.5 h-3.5 animate-spin" />
                  ) : (
                    <PackageCheck className="w-3.5 h-3.5" />
                  )}
                  <span>
                    {installingGameId === selectedGame.id
                      ? tr("Installiere...")
                      : selectedGame.category === "UEVR"
                      ? (selectedGame.active_profile_path || selectedGame.is_mod_installed ? tr("Profil ersetzen") : tr("Profil installieren"))
                      : (selectedGame.is_mod_installed ? tr("Mod neu installieren") : tr("Mod installieren"))}
                  </span>
                </button>

                <button
                  onClick={() => {
                    if (selectedGame.category === "UEVR") {
                      openDeleteModal(selectedGame);
                    } else {
                      uninstallMod(selectedGame);
                    }
                  }}
                  className={`py-1.5 px-2 rounded font-semibold text-[11px] flex items-center justify-center gap-1.5 border transition-colors ${
                    theme === "light"
                      ? "bg-rose-100 hover:bg-rose-200 text-rose-950 border-rose-300 shadow-xs"
                      : "bg-slate-800 hover:bg-rose-950 hover:text-rose-200 text-slate-300 border-slate-700/60"
                  }`}
                >
                  <Trash2 className={`w-3.5 h-3.5 ${theme === "light" ? "text-rose-700" : "text-rose-400"}`} />
                  <span>{selectedGame.category === "UEVR" ? tr("Profil löschen") : tr("Mod entfernen")}</span>
                </button>
              </div>

              {/* Game Install / Uninstall Buttons */}
              <div className="grid grid-cols-2 gap-2">
                <button
                  disabled={selectedGame.is_installed_on_pc}
                  onClick={() => installStoreGame(selectedGame.matched_steam_app_id, selectedGame.store)}
                  className={`py-1.5 px-2 rounded font-semibold text-[11px] flex items-center justify-center gap-1.5 transition-colors ${
                    selectedGame.is_installed_on_pc
                      ? theme === "light"
                        ? "bg-slate-200/60 text-slate-400 border border-slate-300 cursor-not-allowed"
                        : "bg-slate-800/40 text-slate-500 border border-slate-800 cursor-not-allowed"
                      : "bg-sky-600 hover:bg-sky-500 text-white shadow-sm"
                  }`}
                  title={selectedGame.is_installed_on_pc ? tr("Spiel ist bereits installiert") : tr("Spiel über {store} installieren", { store: selectedGame.store !== "None" ? selectedGame.store : "Store" })}
                >
                  <DownloadCloud
                    className={`w-3.5 h-3.5 ${!selectedGame.is_installed_on_pc ? "text-white" : ""}`}
                    style={!selectedGame.is_installed_on_pc ? { color: "#ffffff", stroke: "#ffffff" } : undefined}
                  />
                  <span
                    className={!selectedGame.is_installed_on_pc ? "text-white" : ""}
                    style={!selectedGame.is_installed_on_pc ? { color: "#ffffff" } : undefined}
                  >
                    {tr("Spiel installieren")}
                  </span>
                </button>

                <button
                  disabled={!selectedGame.is_installed_on_pc}
                  onClick={() => uninstallStoreGame(selectedGame.matched_steam_app_id)}
                  className={`py-1.5 px-2 rounded font-semibold text-[11px] flex items-center justify-center gap-1.5 border transition-colors ${
                    !selectedGame.is_installed_on_pc
                      ? theme === "light"
                        ? "bg-slate-200/50 text-slate-400 border-slate-300 cursor-not-allowed"
                        : "bg-slate-800/40 text-slate-500 border-slate-800 cursor-not-allowed"
                      : theme === "light"
                      ? "bg-rose-100 hover:bg-rose-200 text-rose-950 border-rose-300 shadow-xs"
                      : "bg-slate-800 hover:bg-rose-950 text-slate-300 hover:text-rose-200 border-slate-700/60"
                  }`}
                  title={!selectedGame.is_installed_on_pc ? tr("Spiel ist nicht installiert") : tr("Spiel deinstallieren")}
                >
                  <Trash2 className={`w-3.5 h-3.5 ${!selectedGame.is_installed_on_pc ? (theme === "light" ? "text-slate-400" : "text-slate-500") : (theme === "light" ? "text-rose-700" : "text-rose-400")}`} />
                  <span>{tr("Spiel deinstallieren")}</span>
                </button>
              </div>

              {selectedGame.category === "UEVR" && (
                <div className="grid grid-cols-3 gap-1.5 pt-0.5">
                  <button
                    onClick={() => handleUpdateUevrSourceZip(selectedGame)}
                    className="py-1.5 px-1 rounded bg-indigo-700/80 hover:bg-indigo-600 text-white text-[10.5px] font-medium flex items-center justify-center gap-1 border border-indigo-500/40 transition-colors truncate"
                    title={tr("Aktualisiert das ZIP im Mod-Ordner mit dem aktuellen Stand aus AppData")}
                  >
                    <RefreshCw className="w-3 h-3 shrink-0" />
                    <span className="truncate">Update Source-ZIP</span>
                  </button>

                  <button
                    onClick={() => exportUevrProfile(selectedGame)}
                    className="py-1.5 px-1 rounded bg-purple-700/80 hover:bg-purple-600 text-white text-[10.5px] font-medium flex items-center justify-center gap-1 border border-purple-500/30 transition-colors truncate"
                    title={tr("Aktives Profil als ZIP exportieren")}
                  >
                    <Upload className="w-3 h-3 shrink-0" />
                    <span className="truncate">Zip Export</span>
                  </button>

                  <button
                    onClick={importUevrProfile}
                    className={`py-1.5 px-1 rounded text-[10.5px] font-semibold flex items-center justify-center gap-1 border transition-colors truncate ${
                      theme === "light"
                        ? "bg-slate-200 hover:bg-slate-300 text-slate-900 border-slate-400 shadow-xs"
                        : "bg-slate-800 hover:bg-slate-700 text-slate-200 border-slate-700/50"
                    }`}
                    title={tr("Profil aus ZIP importieren")}
                  >
                    <DownloadCloud className={`w-3 h-3 shrink-0 ${theme === "light" ? "text-slate-800" : ""}`} />
                    <span className="truncate">Zip Import</span>
                  </button>
                </div>
              )}
            </div>

            {/* Interactive User Rating & Flags */}
            <div className="p-3 border-b border-slate-800/60 bg-slate-950/60 space-y-2">

              {/* 6 Tag Buttons (6 nebeneinander, 3 Kategorien mit je 1 Farbe - exklusive Umschalter) */}
              <div className="grid grid-cols-6 gap-1 pt-0.5">
                {/* Kategorie 1: Controller (Farbe: Violett - Motion ODER Gamepad) */}
                <button
                  type="button"
                  title="Motion Controller Support"
                  onClick={() => {
                    const current = !!getGameMeta(selectedGame.id).motion_controllers;
                    updateGameMeta(selectedGame.id, {
                      motion_controllers: !current,
                      gamepad: false
                    });
                  }}
                  className={`py-1 px-0.5 rounded text-[10px] border transition-all text-center truncate ${
                    getGameMeta(selectedGame.id).motion_controllers
                      ? theme === "light"
                        ? "bg-violet-100 text-slate-900 border-violet-400 font-bold shadow-xs"
                        : "bg-violet-600/30 text-violet-200 border-violet-500/70 shadow-sm font-semibold"
                      : theme === "light"
                      ? "bg-slate-100 text-slate-700 border-slate-300 hover:bg-slate-200 hover:text-slate-900 font-medium"
                      : "bg-slate-900/60 text-slate-300 border-slate-800 hover:bg-slate-800 hover:text-white font-semibold"
                  }`}
                >
                  Motion
                </button>
                <button
                  type="button"
                  title="Gamepad Support"
                  onClick={() => {
                    const current = !!getGameMeta(selectedGame.id).gamepad;
                    updateGameMeta(selectedGame.id, {
                      gamepad: !current,
                      motion_controllers: false
                    });
                  }}
                  className={`py-1 px-0.5 rounded text-[10px] border transition-all text-center truncate ${
                    getGameMeta(selectedGame.id).gamepad
                      ? theme === "light"
                        ? "bg-violet-100 text-slate-900 border-violet-400 font-bold shadow-xs"
                        : "bg-violet-600/30 text-violet-200 border-violet-500/70 shadow-sm font-semibold"
                      : theme === "light"
                      ? "bg-slate-100 text-slate-700 border-slate-300 hover:bg-slate-200 hover:text-slate-900 font-medium"
                      : "bg-slate-900/60 text-slate-300 border-slate-800 hover:bg-slate-800 hover:text-white font-semibold"
                  }`}
                >
                  Gamepad
                </button>

                {/* Kategorie 2: Tracking (Farbe: Cyan - 6DOF ODER 3DOF) */}
                <button
                  type="button"
                  title={tr("6DOF Tracking (Volle Bewegungsfreiheit)")}
                  onClick={() => {
                    const current = !!getGameMeta(selectedGame.id).six_dof;
                    updateGameMeta(selectedGame.id, {
                      six_dof: !current,
                      three_dof: false
                    });
                  }}
                  className={`py-1 px-0.5 rounded text-[10px] border transition-all text-center truncate ${
                    getGameMeta(selectedGame.id).six_dof
                      ? theme === "light"
                        ? "bg-cyan-100 text-slate-900 border-cyan-400 font-bold shadow-xs"
                        : "bg-cyan-600/30 text-cyan-200 border-cyan-500/70 shadow-sm font-semibold"
                      : theme === "light"
                      ? "bg-slate-100 text-slate-700 border-slate-300 hover:bg-slate-200 hover:text-slate-900 font-medium"
                      : "bg-slate-900/60 text-slate-300 border-slate-800 hover:bg-slate-800 hover:text-white font-semibold"
                  }`}
                >
                  6DOF
                </button>
                <button
                  type="button"
                  title={tr("3DOF Tracking (Nur Kopfdrehung)")}
                  onClick={() => {
                    const current = !!getGameMeta(selectedGame.id).three_dof;
                    updateGameMeta(selectedGame.id, {
                      three_dof: !current,
                      six_dof: false
                    });
                  }}
                  className={`py-1 px-0.5 rounded text-[10px] border transition-all text-center truncate ${
                    getGameMeta(selectedGame.id).three_dof
                      ? theme === "light"
                        ? "bg-cyan-100 text-slate-900 border-cyan-400 font-bold shadow-xs"
                        : "bg-cyan-600/30 text-cyan-200 border-cyan-500/70 shadow-sm font-semibold"
                      : theme === "light"
                      ? "bg-slate-100 text-slate-700 border-slate-300 hover:bg-slate-200 hover:text-slate-900 font-medium"
                      : "bg-slate-900/60 text-slate-300 border-slate-800 hover:bg-slate-800 hover:text-white font-semibold"
                  }`}
                >
                  3DOF
                </button>

                {/* Kategorie 3: Perspektive (Farbe: Emerald - 1st Person ODER 3rd Person) */}
                <button
                  type="button"
                  title={tr("1st Person (Egoperspektive)")}
                  onClick={() => {
                    const current = !!getGameMeta(selectedGame.id).first_person;
                    updateGameMeta(selectedGame.id, {
                      first_person: !current,
                      third_person: false
                    });
                  }}
                  className={`py-1 px-0.5 rounded text-[10px] border transition-all text-center truncate ${
                    getGameMeta(selectedGame.id).first_person
                      ? theme === "light"
                        ? "bg-emerald-100 text-slate-900 border-emerald-400 font-bold shadow-xs"
                        : "bg-emerald-600/30 text-emerald-200 border-emerald-500/70 shadow-sm font-semibold"
                      : theme === "light"
                      ? "bg-slate-100 text-slate-700 border-slate-300 hover:bg-slate-200 hover:text-slate-900 font-medium"
                      : "bg-slate-900/60 text-slate-300 border-slate-800 hover:bg-slate-800 hover:text-white font-semibold"
                  }`}
                >
                  1st Person
                </button>
                <button
                  type="button"
                  title={tr("3rd Person (Dritte-Person-Perspektive)")}
                  onClick={() => {
                    const current = !!getGameMeta(selectedGame.id).third_person;
                    updateGameMeta(selectedGame.id, {
                      third_person: !current,
                      first_person: false
                    });
                  }}
                  className={`py-1 px-0.5 rounded text-[10px] border transition-all text-center truncate ${
                    getGameMeta(selectedGame.id).third_person
                      ? theme === "light"
                        ? "bg-emerald-100 text-slate-900 border-emerald-400 font-bold shadow-xs"
                        : "bg-emerald-600/30 text-emerald-200 border-emerald-500/70 shadow-sm font-semibold"
                      : theme === "light"
                      ? "bg-slate-100 text-slate-700 border-slate-300 hover:bg-slate-200 hover:text-slate-900 font-medium"
                      : "bg-slate-900/60 text-slate-300 border-slate-800 hover:bg-slate-800 hover:text-white font-semibold"
                  }`}
                >
                  3rd Person
                </button>
              </div>
            </div>

            {/* Navigation Tabs */}
            <div className={`flex border-b text-xs ${
              theme === "light" ? "border-slate-300 bg-slate-100" : "border-slate-800 bg-slate-950/20"
            }`}>
              {selectedGame.category !== "UEVR" && (
                <button
                  onClick={() => setSelectedTab("guide")}
                  className={`flex-1 py-1.5 font-medium text-center border-b-2 transition-colors ${
                    selectedTab === "guide"
                      ? (theme === "light" ? "border-blue-600 text-blue-600 font-semibold" : "border-blue-500 text-blue-400 font-semibold")
                      : (theme === "light" ? "border-transparent text-slate-700 hover:text-slate-900 font-medium" : "border-transparent text-slate-300 hover:text-white")
                  }`}
                >
                  Readme
                </button>
              )}

              {selectedGame.category === "UEVR" && (
                <button
                  onClick={() => setSelectedTab("uevr_config")}
                  className={`flex-1 py-1.5 font-medium text-center border-b-2 transition-colors ${
                    selectedTab === "uevr_config"
                      ? (theme === "light" ? "border-blue-600 text-blue-600 font-semibold" : "border-blue-500 text-blue-400 font-semibold")
                      : (theme === "light" ? "border-transparent text-slate-700 hover:text-slate-900 font-medium" : "border-transparent text-slate-300 hover:text-white")
                  }`}
                >
                  Config
                </button>
              )}

              <button
                onClick={() => {
                  setSelectedTab("notes");
                  if (selectedGame && data?.user_metadata[selectedGame.id]) {
                    setPersonalNoteText(data.user_metadata[selectedGame.id].user_notes || "");
                  }
                }}
                className={`flex-1 py-1.5 font-medium text-center border-b-2 transition-colors ${
                  selectedTab === "notes"
                    ? (theme === "light" ? "border-blue-600 text-blue-600 font-semibold" : "border-blue-500 text-blue-400 font-semibold")
                    : (theme === "light" ? "border-transparent text-slate-700 hover:text-slate-900 font-medium" : "border-transparent text-slate-300 hover:text-white")
                }`}
              >
                {tr("Notizen")}
              </button>

              <button
                onClick={() => setSelectedTab("files")}
                className={`flex-1 py-1.5 font-medium text-center border-b-2 transition-colors ${
                  selectedTab === "files"
                    ? (theme === "light" ? "border-blue-600 text-blue-600 font-semibold" : "border-blue-500 text-blue-400 font-semibold")
                    : (theme === "light" ? "border-transparent text-slate-700 hover:text-slate-900 font-medium" : "border-transparent text-slate-300 hover:text-white")
                }`}
              >
                Source
                {((selectedGame.mod_files?.length || 0) + (selectedGame.guide_files?.length || 0) > 0) && (
                  <span className={`ml-1 text-[10px] px-1.5 py-0.2 rounded-full font-mono ${
                    theme === "light" ? "bg-slate-200 text-slate-700" : "bg-slate-800 text-slate-300"
                  }`}>
                    {(selectedGame.mod_files?.length || 0) + (selectedGame.guide_files?.length || 0)}
                  </span>
                )}
              </button>
            </div>

            {/* Detail Body */}
            <div className="flex-1 overflow-y-auto p-3 text-xs">
              {/* TAB 1: README (GITHUB & LOCAL) */}
              {selectedTab === "guide" && (
                <div>
                  {guideLoading ? (
                    <div className="flex items-center justify-center py-6 text-slate-300 gap-2">
                      <RefreshCw className="w-4 h-4 animate-spin text-violet-400" />
                      <span>{tr("Lade Readme...")}</span>
                    </div>
                  ) : guideContent ? (
                    <div className="prose prose-invert prose-xs max-w-none text-slate-300 leading-relaxed space-y-2">
                      <ReactMarkdown remarkPlugins={[remarkGfm]}>{guideContent}</ReactMarkdown>
                    </div>
                  ) : (
                    <div className="py-6 text-center text-slate-300 flex flex-col items-center gap-1.5">
                      <FileText className="w-6 h-6 text-slate-400" />
                      <p>{tr("Keine gesonderte ReadMe oder Anleitung vorhanden.")}</p>
                      <p className="text-[11px] text-slate-300">
                        {tr("Dateien liegen im Mod-Ordner bereit.")}
                      </p>
                    </div>
                  )}
                </div>
              )}

              {/* TAB 2: UEVR CONFIG */}
              {selectedTab === "uevr_config" && (() => {
                const isProfileInAppdata = Boolean(selectedGame.active_profile_path || selectedGame.is_mod_installed);

                return (
                  <div className="space-y-3">
                    {!isProfileInAppdata ? (
                      <div className="bg-amber-950/40 border border-amber-600/50 rounded-lg p-3 text-amber-200 text-xs flex items-center justify-between gap-3 shadow-md">
                        <div className="flex items-center gap-2 min-w-0">
                          <AlertCircle className="w-4 h-4 text-amber-400 shrink-0" />
                          <span className="text-[11px] leading-tight">
                            {tr("Dieses Profil ist noch nicht in AppData installiert. Backups im Mod-Ordner können nicht direkt editiert werden. Bitte installiere das Profil zuerst, um Einstellungen zu bearbeiten.")}
                          </span>
                        </div>
                        <button
                          onClick={() => installMod(selectedGame)}
                          className="px-2.5 py-1 rounded bg-amber-600 hover:bg-amber-500 text-white font-semibold text-[11px] whitespace-nowrap transition-colors shadow-sm shrink-0 flex items-center gap-1"
                        >
                          <Archive className="w-3.5 h-3.5" />
                          <span>{tr("Profil installieren")}</span>
                        </button>
                      </div>
                    ) : uevrConfigLoading ? (
                      <div className="flex items-center justify-center py-6 text-slate-400 gap-2">
                        <RefreshCw className="w-4 h-4 animate-spin text-purple-400" />
                        <span>{tr("Lade config.txt...")}</span>
                      </div>
                    ) : Object.keys(uevrConfigMap).length === 0 && !uevrRawText ? (
                      <div className="py-6 text-center text-slate-400 space-y-2">
                        <Cpu className="w-8 h-8 mx-auto text-slate-600" />
                        <p>{tr("Noch keine config.txt vorhanden.")}</p>
                        <button
                          onClick={() => {
                            const defaultCfg =
                              "VR_AimMPSupport=true\r\nVR_ControllersAllowed=true\r\nVR_AimMethod=2\r\nVR_2DScreenMode=false\r\nUI_FollowView=false\r\nVR_RoomscaleMovement=true\r\nVR_NativeStereoFix=true";
                            setUevrRawText(defaultCfg);
                            setUevrConfigMap({
                              VR_AimMPSupport: "true",
                              VR_ControllersAllowed: "true",
                              VR_AimMethod: "2",
                              VR_2DScreenMode: "false",
                              UI_FollowView: "false",
                              VR_RoomscaleMovement: "true",
                              VR_NativeStereoFix: "true"
                            });
                          }}
                          className="px-2 py-1 rounded bg-purple-600 hover:bg-purple-500 text-white text-[11px]"
                        >
                          {tr("Standard-Konfiguration anlegen")}
                        </button>
                      </div>
                    ) : (
                      <div className="space-y-3">
                        <div className="flex items-center gap-2 bg-slate-900 border border-slate-700/60 rounded px-2.5 py-1.5 focus-within:border-purple-500">
                          <Search className="w-3.5 h-3.5 text-slate-400 shrink-0" />
                          <input
                            type="text"
                            placeholder={tr("Optionen durchsuchen (z.B. Remember, Hook, Aim, Stereo)...")}
                            value={uevrConfigFilter}
                            onChange={(e) => setUevrConfigFilter(e.target.value)}
                            className="bg-transparent text-xs text-slate-100 placeholder-slate-500 focus:outline-none w-full"
                          />
                          {uevrConfigFilter && (
                            <button
                              onClick={() => setUevrConfigFilter("")}
                              className="text-slate-400 hover:text-slate-200 text-xs px-1"
                            >
                              ✕
                            </button>
                          )}
                        </div>

                        {(() => {
                          const filterLower = uevrConfigFilter.toLowerCase().trim();
                          const definedKeys = new Set(
                            UEVR_CONFIG_GROUPS.flatMap((g) => g.options.map((o) => o.key))
                          );
                          const extraKeys = Object.keys(uevrConfigMap).filter(
                            (k) =>
                              !definedKeys.has(k) &&
                              (!filterLower ||
                                k.toLowerCase().includes(filterLower) ||
                                (uevrConfigMap[k] || "").toLowerCase().includes(filterLower))
                          );

                          return (
                            <div className="space-y-3">
                              {UEVR_CONFIG_GROUPS.map((group) => {
                                const filteredOptions = group.options.filter(
                                  (opt) =>
                                    !filterLower ||
                                    opt.key.toLowerCase().includes(filterLower) ||
                                    opt.name.toLowerCase().includes(filterLower) ||
                                    opt.desc.toLowerCase().includes(filterLower) ||
                                    tr(opt.name).toLowerCase().includes(filterLower) ||
                                    tr(opt.desc).toLowerCase().includes(filterLower)
                                );

                                if (filteredOptions.length === 0) return null;

                                return (
                                  <div
                                    key={group.id}
                                    className="p-2 rounded-lg bg-slate-800/40 border border-slate-700/60 space-y-1"
                                  >
                                    <div className="flex items-center pb-1 border-b border-slate-700/40">
                                      <span className={`text-[10px] font-bold uppercase tracking-wide ${
                                        theme === "light" ? "text-purple-700 font-extrabold" : "text-purple-300"
                                      }`}>
                                        {tr(group.title)}
                                      </span>
                                    </div>

                                    <div className="space-y-0.5">
                                      {filteredOptions.map((opt) => {
                                        const currentVal =
                                          uevrConfigMap[opt.key] !== undefined
                                            ? uevrConfigMap[opt.key]
                                            : opt.defaultVal;

                                        if (opt.type === "boolean") {
                                          const isChecked = currentVal === "true";
                                          return (
                                            <label
                                              key={opt.key}
                                              title={`${tr(opt.name)}: ${tr(opt.desc)}`}
                                              className={`flex items-center gap-2 py-0.5 px-1.5 rounded transition-colors ${
                                                !isProfileInAppdata
                                                  ? "cursor-not-allowed opacity-75"
                                                  : "hover:bg-slate-800/80 cursor-pointer group"
                                              }`}
                                            >
                                              <input
                                                type="checkbox"
                                                disabled={!isProfileInAppdata}
                                                checked={isChecked}
                                                onChange={(e) =>
                                                  updateUevrKey(
                                                    opt.key,
                                                    e.target.checked ? "true" : "false"
                                                  )
                                                }
                                                className={`rounded accent-purple-600 w-3.5 h-3.5 shrink-0 ${
                                                  !isProfileInAppdata ? "cursor-not-allowed opacity-60" : "cursor-pointer"
                                                }`}
                                              />
                                              <span className={`text-[11px] font-mono truncate ${
                                                !isProfileInAppdata ? "text-slate-400" : "text-slate-300 group-hover:text-purple-300"
                                              }`}>
                                                {opt.key}
                                              </span>
                                            </label>
                                          );
                                        }

                                        if (opt.type === "select") {
                                          return (
                                            <div
                                              key={opt.key}
                                              title={`${tr(opt.name)}: ${tr(opt.desc)}`}
                                              className="flex items-center justify-between gap-2 py-0.5 px-1.5 rounded hover:bg-slate-800/80 transition-colors"
                                            >
                                              <span className="text-[11px] font-mono text-slate-300 truncate">
                                                {opt.key}
                                              </span>
                                              <select
                                                disabled={!isProfileInAppdata}
                                                value={currentVal}
                                                onChange={(e) =>
                                                  updateUevrKey(opt.key, e.target.value)
                                                }
                                                className={`bg-slate-900 border border-slate-700/60 rounded px-1.5 py-0.5 text-slate-200 text-[10px] focus:outline-none focus:border-purple-500 font-mono ${
                                                  !isProfileInAppdata ? "cursor-not-allowed opacity-60" : ""
                                                }`}
                                              >
                                                {opt.options?.map((sub) => (
                                                 <option key={sub.value} value={sub.value}>
                                                    {tr(sub.label)}
                                                  </option>
                                                ))}
                                              </select>
                                            </div>
                                          );
                                        }

                                        if (opt.type === "number") {
                                          return (
                                            <div
                                              key={opt.key}
                                              title={`${tr(opt.name)}: ${tr(opt.desc)}`}
                                              className="flex items-center justify-between gap-2 py-0.5 px-1.5 rounded hover:bg-slate-800/80 transition-colors"
                                            >
                                              <span className="text-[11px] font-mono text-slate-300 truncate">
                                                {opt.key}
                                              </span>
                                              <input
                                                type="text"
                                                disabled={!isProfileInAppdata}
                                                value={currentVal}
                                                onChange={(e) =>
                                                  updateUevrKey(opt.key, e.target.value)
                                                }
                                                className={`w-16 bg-slate-900 border border-slate-700/60 rounded px-1.5 py-0.5 text-slate-200 font-mono text-[10px] text-right focus:outline-none focus:border-purple-500 ${
                                                  !isProfileInAppdata ? "cursor-not-allowed opacity-60" : ""
                                                }`}
                                              />
                                            </div>
                                          );
                                        }

                                        return null;
                                      })}
                                    </div>
                                  </div>
                                );
                              })}

                              {extraKeys.length > 0 && (
                                <div className="p-2 rounded-lg bg-slate-800/30 border border-slate-700/50 space-y-1.5">
                                  <div className="flex items-center justify-between">
                                    <span className="text-[10px] font-bold text-slate-300 uppercase tracking-wide">
                                      {tr("Weitere Profil-Optionen (Aus config.txt)")}
                                    </span>
                                    <span className="text-[9px] bg-slate-700/50 text-slate-300 px-1.5 py-0.5 rounded font-mono">
                                      {tr("{n} Parameter", { n: extraKeys.length })}
                                    </span>
                                  </div>
                                  <div className="space-y-0.5 max-h-60 overflow-y-auto pr-1">
                                    {extraKeys.map((k) => {
                                      const val = uevrConfigMap[k] || "";
                                      const isBool = val.toLowerCase() === "true" || val.toLowerCase() === "false";

                                      if (isBool) {
                                        const isChecked = val.toLowerCase() === "true";
                                        return (
                                          <label
                                            key={k}
                                            title={k}
                                            className={`flex items-center gap-2 py-0.5 px-1.5 rounded transition-colors ${
                                              !isProfileInAppdata
                                                ? "cursor-not-allowed opacity-75"
                                                : "hover:bg-slate-800/80 cursor-pointer group"
                                            }`}
                                          >
                                            <input
                                              type="checkbox"
                                              disabled={!isProfileInAppdata}
                                              checked={isChecked}
                                              onChange={(e) =>
                                                updateUevrKey(k, e.target.checked ? "true" : "false")
                                              }
                                              className={`rounded accent-purple-600 w-3.5 h-3.5 shrink-0 ${
                                                !isProfileInAppdata ? "cursor-not-allowed opacity-60" : "cursor-pointer"
                                              }`}
                                            />
                                            <span className={`text-[11px] font-mono truncate ${
                                              !isProfileInAppdata ? "text-slate-400" : "text-slate-300 group-hover:text-purple-300"
                                            }`}>
                                              {k}
                                            </span>
                                          </label>
                                        );
                                      }

                                      return (
                                        <div
                                          key={k}
                                          className="flex items-center justify-between gap-2 py-0.5 px-1.5 rounded hover:bg-slate-800/80 transition-colors"
                                        >
                                          <span
                                            className="text-[11px] font-mono text-slate-400 truncate"
                                            title={k}
                                          >
                                            {k}
                                          </span>
                                          <input
                                            type="text"
                                            disabled={!isProfileInAppdata}
                                            value={val}
                                            onChange={(e) => updateUevrKey(k, e.target.value)}
                                            className={`w-24 bg-slate-950 border border-slate-700 rounded px-1.5 py-0.5 text-[10px] font-mono text-slate-200 focus:outline-none focus:border-purple-500 ${
                                              !isProfileInAppdata ? "cursor-not-allowed opacity-60" : ""
                                            }`}
                                          />
                                        </div>
                                      );
                                    })}
                                  </div>
                                </div>
                              )}

                              <div className={`sticky bottom-0 pt-2.5 pb-1 mt-2 border-t ${
                                theme === "light" ? "bg-white border-slate-200" : "bg-slate-900 border-slate-800"
                              }`}>
                                {isProfileInAppdata ? (
                                  <button
                                    onClick={saveUevrConfig}
                                    className={`w-full py-2 rounded-lg font-bold text-xs flex items-center justify-center gap-1.5 transition-all ${
                                      configSaveSuccess
                                        ? "bg-emerald-600 hover:bg-emerald-500 text-white"
                                        : "bg-purple-600 hover:bg-purple-500 text-white"
                                    }`}
                                  >
                                    {configSaveSuccess ? (
                                      <>
                                        <CheckCircle2 className="w-4 h-4" />
                                        <span>{tr("Gespeichert!")}</span>
                                      </>
                                    ) : (
                                      <>
                                        <Save className="w-4 h-4" />
                                        <span>{tr("UEVR-Konfiguration speichern")}</span>
                                      </>
                                    )}
                                  </button>
                                ) : (
                                  <button
                                    onClick={() => installMod(selectedGame)}
                                    className="w-full py-2 rounded-lg font-bold text-xs flex items-center justify-center gap-1.5 bg-purple-600 hover:bg-purple-500 text-white transition-all"
                                  >
                                    <Archive className="w-4 h-4" />
                                    <span>{tr("Profil nach AppData installieren, um es zu editieren")}</span>
                                  </button>
                                )}
                              </div>
                            </div>
                          );
                        })()}
                      </div>
                    )}
                  </div>
                );
              })()}

              {/* TAB 3: NOTES */}
              {selectedTab === "notes" && (
                <div className="space-y-3">
                  <div>
                    <span className={`text-[10px] font-semibold tracking-wider uppercase block mb-1 ${
                      theme === "light" ? "text-slate-700 font-bold" : "text-slate-300"
                    }`}>
                      {tr("Meine persönlichen Notizen")}
                    </span>
                    <p className={`text-[10px] mb-1 ${theme === "light" ? "text-slate-700" : "text-slate-300"}`}>
                      {tr("Grafikeinstellungen, Tastenbelegung, Auflösung oder Tipps:")}
                    </p>
                    <textarea
                      value={personalNoteText || (selectedGame && data?.user_metadata[selectedGame.id]?.user_notes) || ""}
                      onChange={(e) => setPersonalNoteText(e.target.value)}
                      placeholder={tr("z.B. Installation, Ausführung, Grafikeinstellungen...")}
                      className="w-full h-64 bg-slate-950 border border-slate-700/60 rounded p-2.5 text-[11px] font-mono text-slate-200 placeholder-slate-600 focus:outline-none focus:border-amber-500 leading-relaxed resize-y"
                    />
                  </div>

                  <button
                    onClick={() => {
                      updateGameMeta(selectedGame.id, {
                        user_notes: personalNoteText
                      });
                      showNotification(tr("Notizen gespeichert!"));
                    }}
                    className="w-full py-1.5 rounded bg-amber-600 hover:bg-amber-500 text-white font-semibold flex items-center justify-center gap-1.5 text-xs shadow-sm"
                  >
                    <Save className="w-3.5 h-3.5" />
                    <span>{tr("Notizen speichern")}</span>
                  </button>
                </div>
              )}

              {/* TAB 4: FILES (SOURCE: LOKAL & GITHUB) */}
              {selectedTab === "files" && (() => {
                const allFiles: ModFileInfo[] = (selectedGame.file_details && selectedGame.file_details.length > 0)
                  ? selectedGame.file_details
                  : [
                      ...(selectedGame.mod_files || []).map((f) => ({
                        name: f.split("/").pop() || f,
                        relative_path: f,
                        size_bytes: 0,
                        size_formatted: "",
                        modified_timestamp: 0,
                        is_archive: true,
                      })),
                      ...(selectedGame.guide_files || []).map((f) => ({
                        name: f.split("/").pop() || f,
                        relative_path: f,
                        size_bytes: 0,
                        size_formatted: "",
                        modified_timestamp: 0,
                        is_archive: false,
                      })),
                    ];

                const allArchives = allFiles.filter((f) => f.is_archive);
                const archiveFiles = allArchives.filter((f) => !f.is_addon);
                const addonFiles = allArchives.filter((f) => f.is_addon);
                const docFiles = allFiles.filter((f) => !f.is_archive);

                const savedArchive = data?.user_metadata[selectedGame.id]?.selected_source_archive;
                const activeArchiveRel = (savedArchive && archiveFiles.some((f) => f.relative_path === savedArchive))
                  ? savedArchive
                  : (archiveFiles.length > 0 ? archiveFiles[0].relative_path : "");

                const activeGithubRepo = (
                  getGameMeta(selectedGame.id).custom_github_repo ||
                  selectedGame.github_repo ||
                  ""
                ).trim();

                const formatIsoDate = (iso: string) => {
                  if (!iso) return "";
                  const d = new Date(iso);
                  if (isNaN(d.getTime())) return "";
                  return d.toLocaleDateString(uiLocale(), {
                    day: "2-digit",
                    month: "2-digit",
                    year: "numeric",
                  });
                };

                return (
                  <div className="space-y-4">
                    {/* ==========================================
                        BEREICH 1: LOKAL
                        ========================================== */}
                    <div className={`rounded-lg border p-3 space-y-3 ${
                      theme === "light"
                        ? "bg-white border-slate-300 shadow-xs"
                        : "bg-slate-900/50 border-slate-800"
                    }`}>
                      <div className={`flex items-center justify-between pb-1.5 border-b ${
                        theme === "light" ? "border-slate-200" : "border-slate-800/80"
                      }`}>
                        <div className="flex items-center gap-1.5">
                          <HardDrive className={`w-3.5 h-3.5 ${theme === "light" ? "text-indigo-600" : "text-indigo-400"}`} />
                          <span className={`text-[11px] font-bold tracking-wider uppercase ${
                            theme === "light" ? "text-slate-800" : "text-slate-100"
                          }`}>
                            {tr("Lokal")}
                          </span>
                          <span className={`text-[10px] px-1.5 py-0.2 rounded font-mono ${
                            theme === "light" ? "bg-slate-200 text-slate-700 font-medium" : "bg-slate-800 text-slate-300"
                          }`}>
                            {allFiles.length}
                          </span>
                        </div>
                        <button
                          type="button"
                          onClick={() => openPath(selectedGame.folder_path)}
                          className={`p-1 rounded transition-colors ${
                            theme === "light"
                              ? "text-slate-700 hover:text-indigo-700 hover:bg-slate-100"
                              : "text-slate-300 hover:text-white hover:bg-slate-800"
                          }`}
                          title={tr("Lokalen Mod-Ordner im Explorer öffnen")}
                        >
                          <FolderOpen className={`w-3.5 h-3.5 ${theme === "light" ? "text-indigo-600" : "text-indigo-400"}`} />
                        </button>
                      </div>

                      {/* Mod-Archive & Versionen */}
                      {archiveFiles.length > 0 && (
                        <div className="space-y-2">
                          <div className="flex items-center justify-between">
                            <span className={`text-[9px] font-semibold tracking-wider uppercase ${
                              theme === "light" ? "text-slate-700 font-bold" : "text-slate-300"
                            }`}>
                              {tr("Mod-Archive & Versionen ({n})", { n: archiveFiles.length })}
                            </span>
                            {archiveFiles.length > 1 && (
                              <span className={`text-[10px] font-medium ${
                                theme === "light" ? "text-indigo-700" : "text-indigo-400"
                              }`}>
                                {tr("{n} Versionen verfügbar", { n: archiveFiles.length })}
                              </span>
                            )}
                          </div>

                          {archiveFiles.length > 1 && (
                            <div className={`p-2 rounded border text-[11px] flex items-start gap-2 ${
                              theme === "light"
                                ? "bg-indigo-50 border-indigo-200 text-indigo-950"
                                : "bg-indigo-950/40 border-indigo-500/20 text-indigo-200/90"
                            }`}>
                              <Sparkles className={`w-3.5 h-3.5 shrink-0 mt-0.5 ${theme === "light" ? "text-indigo-600" : "text-indigo-400"}`} />
                              <span>
                                {tr("Wähle die gewünschte Version aus, die bei der Installation verwendet werden soll.")}
                              </span>
                            </div>
                          )}

                          <div className="space-y-2">
                            {archiveFiles.map((file, idx) => {
                              const isSelected = file.relative_path === activeArchiveRel;
                              const folderPrefix = file.relative_path.includes("/")
                                ? file.relative_path.substring(0, file.relative_path.lastIndexOf("/"))
                                : null;

                              return (
                                <div
                                  key={idx}
                                  onClick={() => {
                                    if (selectedGame.is_mod_installed) {
                                      setSwitchVersionTarget({ game: selectedGame, file });
                                    } else {
                                      updateGameMeta(selectedGame.id, {
                                        selected_source_archive: file.relative_path,
                                      });
                                      showNotification(tr("Version \"{name}\" ausgewählt.", { name: file.name }));
                                    }
                                  }}
                                  className={`p-2.5 rounded-lg border transition-all cursor-pointer ${
                                    isSelected
                                      ? "bg-slate-800/95 border-indigo-500/70 shadow-md ring-1 ring-indigo-500/30"
                                      : "bg-slate-900/60 hover:bg-slate-800/60 border-slate-700/60 hover:border-slate-600"
                                  }`}
                                >
                                  <div className="flex items-start justify-between gap-2.5">
                                    {/* Selection radio + Info */}
                                    <div className="flex items-start gap-2.5 min-w-0">
                                      <button
                                        type="button"
                                        onClick={(e) => {
                                          e.stopPropagation();
                                          if (selectedGame.is_mod_installed) {
                                            setSwitchVersionTarget({ game: selectedGame, file });
                                          } else {
                                            updateGameMeta(selectedGame.id, {
                                              selected_source_archive: file.relative_path,
                                            });
                                            showNotification(tr("Version \"{name}\" ausgewählt.", { name: file.name }));
                                          }
                                        }}
                                        className={`mt-0.5 w-4 h-4 rounded-full border flex items-center justify-center transition-colors shrink-0 ${
                                          isSelected
                                            ? "border-indigo-400 bg-indigo-600 text-white"
                                            : "border-slate-500 hover:border-slate-300 bg-slate-950"
                                        }`}
                                        title={tr("Als aktive Version für Installation auswählen")}
                                      >
                                        {isSelected && <div className="w-1.5 h-1.5 rounded-full bg-white" style={{ backgroundColor: "#ffffff" }} />}
                                      </button>

                                      <div className="min-w-0 space-y-1">
                                        <div className="flex items-center gap-1.5 flex-wrap">
                                          <Archive className={`w-3.5 h-3.5 shrink-0 ${isSelected ? "text-indigo-400" : "text-amber-500"}`} />
                                          <span className="font-mono text-xs font-semibold text-slate-100 truncate" title={file.name}>
                                            {file.name}
                                          </span>
                                          {isSelected && (
                                            <span className={`text-[9px] px-1.5 py-0.2 rounded border font-semibold ${
                                              theme === "light"
                                                ? "bg-indigo-100 text-indigo-800 border-indigo-300"
                                                : "bg-indigo-500/20 text-indigo-300 border-indigo-500/30"
                                            }`}>
                                              {tr("Aktiv")}
                                            </span>
                                          )}
                                        </div>

                                        <div className="flex items-center gap-2 flex-wrap text-[11px] text-slate-300">
                                          {folderPrefix && (
                                            <span className="px-1.5 py-0.2 rounded bg-slate-800 text-slate-300 border border-slate-700 font-mono text-[10px]">
                                              📁 {folderPrefix}
                                            </span>
                                          )}
                                          {file.modified_timestamp > 0 && (
                                            <span className="flex items-center gap-1" title={tr("Erstell-/Änderungsdatum")}>
                                              <Clock className="w-3 h-3 text-slate-400" />
                                              {formatTimestamp(file.modified_timestamp)}
                                            </span>
                                          )}
                                          {file.size_formatted && (
                                            <span className="text-slate-300 font-mono">
                                              {file.size_formatted}
                                            </span>
                                          )}
                                        </div>
                                      </div>
                                    </div>

                                    {/* Action Buttons */}
                                    <div className="flex items-center gap-1.5 shrink-0">
                                      {!(selectedGame.is_mod_installed && isSelected) && (
                                        <button
                                          onClick={(e) => {
                                            e.stopPropagation();
                                            if (selectedGame.is_mod_installed) {
                                              setSwitchVersionTarget({ game: selectedGame, file });
                                            } else {
                                              updateGameMeta(selectedGame.id, {
                                                selected_source_archive: file.relative_path,
                                              });
                                              installMod(selectedGame, file.relative_path);
                                            }
                                          }}
                                          className={`px-2 py-1 rounded text-[11px] font-medium flex items-center gap-1 transition-colors ${
                                            isSelected
                                              ? "bg-indigo-600 hover:bg-indigo-500 text-white shadow-sm"
                                              : "bg-slate-800 hover:bg-slate-700 text-slate-300 border border-slate-700"
                                          }`}
                                          title={tr("Diese Version ({name}) installieren oder wechseln", { name: file.name })}
                                        >
                                          <PackageCheck className="w-3 h-3" />
                                          <span>{selectedGame.is_mod_installed ? tr("Wechseln") : tr("Installieren")}</span>
                                        </button>
                                      )}

                                      <button
                                        onClick={(e) => {
                                          e.stopPropagation();
                                          const fullPath = getFileFullPath(selectedGame.folder_path, file.relative_path);
                                          openPath(fullPath);
                                        }}
                                        className="p-1 rounded text-slate-400 hover:text-slate-200 hover:bg-slate-800 transition-colors"
                                        title={tr("Datei im Explorer öffnen")}
                                      >
                                        <ExternalLink className="w-3.5 h-3.5" />
                                      </button>

                                      <button
                                        onClick={async (e) => {
                                          e.stopPropagation();
                                          const fullPath = getFileFullPath(selectedGame.folder_path, file.relative_path);
                                          if (await trashSourcePath(fullPath, file.name)) {
                                            if (savedArchive === file.relative_path) {
                                              await updateGameMeta(selectedGame.id, { selected_source_archive: undefined });
                                            }
                                            refreshData(true);
                                          }
                                        }}
                                        className="p-1 rounded text-rose-500 hover:text-rose-400 hover:bg-rose-950/40 transition-colors"
                                        title={tr("Datei löschen (in den Papierkorb verschieben)")}
                                      >
                                        <Trash2 className="w-3.5 h-3.5" />
                                      </button>
                                    </div>
                                  </div>
                                </div>
                              );
                            })}
                          </div>
                        </div>
                      )}

                      {/* Add-ons (graphics fixes etc.): listed, never installed */}
                      {addonFiles.length > 0 && (
                        <div className="space-y-1.5">
                          <span className={`text-[9px] font-semibold tracking-wider uppercase ${
                            theme === "light" ? "text-slate-700 font-bold" : "text-slate-300"
                          }`}>
                            {tr("Zusätze / Grafik-Fixes ({n})", { n: addonFiles.length })}
                          </span>
                          <p className={`text-[10px] ${theme === "light" ? "text-slate-600" : "text-slate-400"}`}>
                            {tr("Werden bei der Installation nicht berücksichtigt – bei Bedarf manuell einspielen.")}
                          </p>
                          <div className="space-y-1">
                            {addonFiles.map((file, idx) => (
                              <div
                                key={idx}
                                className="p-2 rounded bg-slate-800/40 border border-slate-700/50 flex items-center justify-between gap-2"
                              >
                                <div className="flex items-center gap-2 min-w-0">
                                  <Sliders className="w-3.5 h-3.5 text-slate-400 shrink-0" />
                                  <span className="font-mono text-[11px] text-slate-300 truncate" title={file.relative_path}>
                                    {file.name}
                                  </span>
                                  <span className="text-[9px] px-1.5 py-0.2 rounded border font-semibold bg-slate-700/40 text-slate-300 border-slate-600/50 shrink-0">
                                    {tr("Zusatz")}
                                  </span>
                                </div>
                                <div className="flex items-center gap-1 shrink-0 text-[10px] text-slate-400">
                                  {file.size_formatted && <span className="font-mono">{file.size_formatted}</span>}
                                  <button
                                    type="button"
                                    onClick={() => openPath(getFileFullPath(selectedGame.folder_path, file.relative_path))}
                                    className="p-1 rounded text-slate-400 hover:text-slate-200 hover:bg-slate-800 transition-colors"
                                    title={tr("Datei öffnen")}
                                  >
                                    <ExternalLink className="w-3.5 h-3.5" />
                                  </button>
                                  <button
                                    type="button"
                                    onClick={async () => {
                                      const fullPath = getFileFullPath(selectedGame.folder_path, file.relative_path);
                                      if (await trashSourcePath(fullPath, file.name)) refreshData(true);
                                    }}
                                    className="p-1 rounded text-rose-500 hover:text-rose-400 hover:bg-rose-950/40 transition-colors"
                                    title={tr("Datei löschen (in den Papierkorb verschieben)")}
                                  >
                                    <Trash2 className="w-3.5 h-3.5" />
                                  </button>
                                </div>
                              </div>
                            ))}
                          </div>
                        </div>
                      )}

                      {/* Guides, Documents & Notes */}
                      {docFiles.length > 0 && (
                        <div className="space-y-1.5">
                          <span className={`text-[9px] font-semibold tracking-wider uppercase ${
                            theme === "light" ? "text-slate-700 font-bold" : "text-slate-300"
                          }`}>
                            {tr("Dokumente & Anleitungen ({n})", { n: docFiles.length })}
                          </span>
                          <div className="space-y-1">
                            {docFiles.map((file, idx) => (
                              <div
                                key={idx}
                                onClick={() => {
                                  const fullPath = getFileFullPath(selectedGame.folder_path, file.relative_path);
                                  openPath(fullPath);
                                }}
                                className="p-2 rounded bg-slate-800/60 hover:bg-slate-700/80 border border-slate-700/50 hover:border-indigo-500/50 flex items-center justify-between gap-2 cursor-pointer transition-all group"
                                title={tr("Klicken, um Dokument zu öffnen: {name}", { name: file.name })}
                              >
                                <div className="flex items-center gap-2 truncate">
                                  <FileText className="w-3.5 h-3.5 text-sky-400 flex-shrink-0 group-hover:text-sky-300" />
                                  <span className="font-mono text-[11px] text-slate-200 group-hover:text-white truncate">
                                    {file.relative_path}
                                  </span>
                                </div>
                                <div className="flex items-center gap-2.5 text-[10px] text-slate-300 shrink-0">
                                  {file.modified_timestamp > 0 && (
                                    <span className="flex items-center gap-1">
                                      <Clock className="w-2.5 h-2.5 text-slate-400" />
                                      {formatTimestamp(file.modified_timestamp)}
                                    </span>
                                  )}
                                  {file.size_formatted && <span>{file.size_formatted}</span>}
                                  <ExternalLink className="w-3.5 h-3.5 text-slate-400 group-hover:text-slate-200 opacity-0 group-hover:opacity-100 transition-opacity" />
                                  <button
                                    type="button"
                                    onClick={async (e) => {
                                      e.stopPropagation();
                                      const fullPath = getFileFullPath(selectedGame.folder_path, file.relative_path);
                                      if (await trashSourcePath(fullPath, file.name)) refreshData(true);
                                    }}
                                    className="p-0.5 rounded text-rose-500 hover:text-rose-400 hover:bg-rose-950/40 transition-colors"
                                    title={tr("Datei löschen (in den Papierkorb verschieben)")}
                                  >
                                    <Trash2 className="w-3.5 h-3.5" />
                                  </button>
                                </div>
                              </div>
                            ))}
                          </div>
                        </div>
                      )}

                      {/* Empty state */}
                      {archiveFiles.length === 0 && addonFiles.length === 0 && docFiles.length === 0 && (
                        <div className="text-center py-4 text-slate-300 text-xs">
                          {tr("Keine lokalen Dateien im Mod-Ordner vorhanden.")}
                        </div>
                      )}
                    </div>

                    {/* ==========================================
                        BEREICH 2: GITHUB (nur wenn ein GitHub-Link gesetzt ist)
                        ========================================== */}
                    {activeGithubRepo && (
                      <div className={`rounded-lg border p-3 space-y-3 ${
                        theme === "light"
                          ? "bg-white border-sky-300/80 shadow-xs"
                          : "bg-slate-900/50 border-sky-900/60"
                      }`}>
                        <div className={`flex items-center justify-between pb-1.5 border-b gap-2 ${
                          theme === "light" ? "border-slate-200" : "border-slate-800/80"
                        }`}>
                          <div className="flex items-center gap-1.5 min-w-0">
                            <svg
                              viewBox="0 0 24 24"
                              fill="currentColor"
                              className={`w-3.5 h-3.5 shrink-0 ${theme === "light" ? "text-slate-900" : "text-sky-400"}`}
                            >
                              <path d="M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12" />
                            </svg>
                            <span className={`text-[11px] font-bold tracking-wider uppercase shrink-0 ${
                              theme === "light" ? "text-slate-800" : "text-slate-100"
                            }`}>
                              GitHub
                            </span>
                            <span className={`text-[10px] font-mono truncate px-1.5 py-0.2 rounded ${
                              theme === "light"
                                ? "bg-sky-50 text-blue-800 border border-sky-200"
                                : "bg-sky-950/50 text-sky-300 border border-sky-800/50"
                            }`} title={activeGithubRepo}>
                              {activeGithubRepo}
                            </span>
                          </div>

                          <div className="flex items-center gap-1 shrink-0">
                            <button
                              type="button"
                              disabled={githubReleaseLoading}
                              onClick={() => loadGithubRelease(activeGithubRepo, true)}
                              className={`p-1 rounded transition-colors ${
                                theme === "light"
                                  ? "text-slate-700 hover:text-blue-700 hover:bg-slate-100"
                                  : "text-slate-300 hover:text-white hover:bg-slate-800"
                              }`}
                              title={tr("Aktuelles Release von GitHub neu abrufen")}
                            >
                              <RefreshCw className={`w-3.5 h-3.5 ${githubReleaseLoading ? "animate-spin text-sky-500" : ""}`} />
                            </button>
                            <button
                              type="button"
                              onClick={() => openPath(githubRelease?.html_url || `https://github.com/${activeGithubRepo}/releases`)}
                              className={`p-1 rounded transition-colors ${
                                theme === "light"
                                  ? "text-slate-700 hover:text-blue-700 hover:bg-slate-100"
                                  : "text-slate-300 hover:text-white hover:bg-slate-800"
                              }`}
                              title={tr("Releases im Browser öffnen")}
                            >
                              <ExternalLink className="w-3.5 h-3.5" />
                            </button>
                          </div>
                        </div>

                        {githubReleaseLoading ? (
                          <div className="py-5 flex items-center justify-center gap-2 text-slate-300 text-xs">
                            <RefreshCw className="w-4 h-4 animate-spin text-sky-500" />
                            <span>{tr("Prüfe aktuelles GitHub-Release...")}</span>
                          </div>
                        ) : githubReleaseError ? (
                          <div className={`p-3 rounded-lg border text-xs space-y-2 ${
                            theme === "light"
                              ? "bg-slate-50 border-slate-200 text-slate-700"
                              : "bg-slate-950/60 border-slate-800 text-slate-300"
                          }`}>
                            <div className="flex items-start gap-2">
                              <AlertCircle className="w-4 h-4 text-amber-500 shrink-0 mt-0.5" />
                              <span>{githubReleaseError}</span>
                            </div>
                            <button
                              type="button"
                              onClick={() => openPath(`https://github.com/${activeGithubRepo}`)}
                              className={`text-[11px] font-semibold hover:underline inline-flex items-center gap-1 ${
                                theme === "light" ? "text-blue-700" : "text-sky-400"
                              }`}
                            >
                              <span>{tr("Repository auf GitHub öffnen")}</span>
                              <ExternalLink className="w-3 h-3" />
                            </button>
                          </div>
                        ) : githubRelease ? (
                          <div className="space-y-2.5">
                            {/* Release Metadata Header */}
                            <div className={`p-2.5 rounded-lg border space-y-2 ${
                              theme === "light"
                                ? "bg-slate-50 border-slate-200"
                                : "bg-slate-950/60 border-slate-800"
                            }`}>
                              <div className="flex items-start justify-between gap-2">
                                <div className="min-w-0 space-y-0.5">
                                  <div className="flex items-center gap-1.5 flex-wrap">
                                    <span className={`font-bold text-xs ${
                                      theme === "light" ? "text-slate-900" : "text-slate-100"
                                    }`}>
                                      {githubRelease.name || githubRelease.tag_name}
                                    </span>
                                    {githubRelease.tag_name && githubRelease.name !== githubRelease.tag_name && (
                                      <span className={`text-[10px] font-mono px-1.5 py-0.2 rounded border ${
                                        theme === "light"
                                          ? "bg-sky-100 text-sky-900 border-sky-300 font-semibold"
                                          : "bg-sky-500/20 text-sky-300 border-sky-500/30"
                                      }`}>
                                        {githubRelease.tag_name}
                                      </span>
                                    )}
                                    {githubRelease.is_prerelease && (
                                      <span className={`text-[9px] px-1.5 py-0.2 rounded border font-semibold ${
                                        theme === "light"
                                          ? "bg-amber-100 text-amber-900 border-amber-300"
                                          : "bg-amber-500/20 text-amber-300 border-amber-500/30"
                                      }`}>
                                        Pre-Release
                                      </span>
                                    )}
                                  </div>

                                  {githubRelease.published_at && (
                                    <div className="flex items-center gap-1 text-[11px] text-slate-300">
                                      <Clock className="w-3 h-3 text-slate-400" />
                                      <span>{tr("Veröffentlicht am {date}", { date: formatIsoDate(githubRelease.published_at) })}</span>
                                    </div>
                                  )}
                                </div>

                                {githubRelease.body && githubRelease.body.trim().length > 0 && (
                                  <button
                                    type="button"
                                    onClick={() => setShowReleaseNotes((prev) => !prev)}
                                    className={`text-[10px] font-semibold px-2 py-0.5 rounded border shrink-0 transition-colors ${
                                      theme === "light"
                                        ? "bg-white hover:bg-slate-100 text-slate-700 border-slate-300"
                                        : "bg-slate-800 hover:bg-slate-700 text-slate-300 border-slate-700"
                                    }`}
                                  >
                                    {showReleaseNotes ? tr("Infos ausblenden") : tr("Release-Notes")}
                                  </button>
                                )}
                              </div>

                              {showReleaseNotes && githubRelease.body && (
                                <div className={`pt-2 border-t max-h-44 overflow-y-auto text-[11px] leading-relaxed prose prose-invert prose-xs max-w-none ${
                                  theme === "light" ? "border-slate-200 text-slate-700" : "border-slate-800 text-slate-300"
                                }`}>
                                  <ReactMarkdown remarkPlugins={[remarkGfm]}>
                                    {githubRelease.body}
                                  </ReactMarkdown>
                                </div>
                              )}
                            </div>

                            {/* Release Assets List */}
                            {githubRelease.assets && githubRelease.assets.length > 0 ? (
                              <div className="space-y-1.5">
                                <span className={`text-[9px] font-semibold tracking-wider uppercase block ${
                                  theme === "light" ? "text-slate-700 font-bold" : "text-slate-300"
                                }`}>
                                  {tr("Verfügbare Release-Dateien ({n})", { n: githubRelease.assets.length })}
                                </span>
                                <div className="space-y-1.5">
                                  {githubRelease.assets.map((asset, aIdx) => {
                                    const assetLower = asset.name.toLowerCase();
                                    const tagLower = (githubRelease.tag_name || "").toLowerCase();
                                    const dotIdx = assetLower.lastIndexOf(".");
                                    const taggedVariant =
                                      tagLower && dotIdx > 0
                                        ? `${assetLower.slice(0, dotIdx)}_${tagLower}${assetLower.slice(dotIdx)}`
                                        : "";
                                    const alreadyLocal = allFiles.some((lf) => {
                                      const lfLower = lf.name.toLowerCase();
                                      if (lfLower === assetLower && (asset.size_bytes === 0 || lf.size_bytes === asset.size_bytes)) {
                                        return true;
                                      }
                                      if (taggedVariant && lfLower === taggedVariant) {
                                        return true;
                                      }
                                      return false;
                                    });
                                    const isDownloadingThis = downloadingAssetUrl === asset.download_url;

                                    return (
                                      <div
                                        key={aIdx}
                                        className={`p-2 rounded-lg border flex items-center justify-between gap-2 ${
                                          theme === "light"
                                            ? "bg-slate-50/80 border-slate-200"
                                            : "bg-slate-950/50 border-slate-800"
                                        }`}
                                      >
                                        <div className="min-w-0 space-y-0.5">
                                          <div className="flex items-center gap-1.5 flex-wrap">
                                            <Archive className="w-3.5 h-3.5 text-sky-500 shrink-0" />
                                            <span
                                              className={`font-mono text-[11px] font-semibold truncate ${
                                                theme === "light" ? "text-slate-900" : "text-slate-100"
                                              }`}
                                              title={asset.name}
                                            >
                                              {asset.name}
                                            </span>
                                            {alreadyLocal && (
                                              <span className={`text-[9px] px-1.5 py-0.2 rounded border font-semibold ${
                                                theme === "light"
                                                  ? "bg-emerald-100 text-emerald-800 border-emerald-300"
                                                  : "bg-emerald-500/20 text-emerald-300 border-emerald-500/30"
                                              }`}>
                                                {tr("Lokal vorhanden")}
                                              </span>
                                            )}
                                          </div>
                                          {asset.size_formatted && (
                                            <div className="text-[10px] font-mono text-slate-300 pl-5">
                                              {asset.size_formatted}
                                            </div>
                                          )}
                                        </div>

                                        <button
                                          type="button"
                                          disabled={Boolean(downloadingAssetUrl)}
                                          onClick={() =>
                                            handleDownloadGithubAsset(
                                              selectedGame,
                                              asset,
                                              githubRelease.tag_name
                                            )
                                          }
                                          className="btn-white-fg px-2.5 py-1 rounded bg-sky-600 hover:bg-sky-500 disabled:opacity-50 text-white text-[11px] font-semibold flex items-center gap-1.5 shadow-sm transition-colors shrink-0 cursor-pointer"
                                          title={tr("\"{name}\" herunterladen und im lokalen Mod-Ordner ablegen", { name: asset.name })}
                                        >
                                          {isDownloadingThis ? (
                                            <>
                                              <RefreshCw
                                                className="w-3 h-3 animate-spin text-white"
                                                style={{ color: "#ffffff", stroke: "#ffffff" }}
                                              />
                                              <span className="text-white" style={{ color: "#ffffff" }}>
                                                {tr("Lädt...")}
                                              </span>
                                            </>
                                          ) : (
                                            <>
                                              <DownloadCloud
                                                className="w-3.5 h-3.5 text-white"
                                                style={{ color: "#ffffff", stroke: "#ffffff" }}
                                              />
                                              <span className="text-white" style={{ color: "#ffffff" }}>
                                                {alreadyLocal ? tr("Erneut laden") : tr("Herunterladen")}
                                              </span>
                                            </>
                                          )}
                                        </button>
                                      </div>
                                    );
                                  })}
                                </div>
                              </div>
                            ) : (
                              <div className="text-center py-3 text-slate-300 text-[11px]">
                                {tr("Dieses Release enthält keine direkt herunterladbaren Archiv-Dateien.")}
                              </div>
                            )}
                          </div>
                        ) : null}
                      </div>
                    )}
                  </div>
                );
              })()}
            </div>
          </aside>
        )}

        {/* RIGHT DETAIL FRAME: UEVR MANAGER */}
        {showUevrManager && !selectedGame && (() => {
          const info = uevrInfo;
          const tabClass = (active: boolean) =>
            `flex-1 py-1.5 font-medium text-center border-b-2 transition-colors ${
              active
                ? theme === "light"
                  ? "border-blue-600 text-blue-600 font-semibold"
                  : "border-blue-500 text-blue-400 font-semibold"
                : theme === "light"
                ? "border-transparent text-slate-700 hover:text-slate-900 font-medium"
                : "border-transparent text-slate-300 hover:text-white"
            }`;
          const boxClass = (accent: "local" | "github" | "nightly") =>
            `rounded-lg border p-3 space-y-2.5 ${
              theme === "light"
                ? accent === "local"
                  ? "bg-white border-slate-300 shadow-xs"
                  : accent === "github"
                  ? "bg-white border-sky-300/80 shadow-xs"
                  : "bg-white border-amber-300/80 shadow-xs"
                : accent === "local"
                ? "bg-slate-900/50 border-slate-800"
                : accent === "github"
                ? "bg-slate-900/50 border-sky-900/60"
                : "bg-slate-900/50 border-amber-900/50"
            }`;
          const headerClass = `flex items-center justify-between pb-1.5 border-b gap-2 ${
            theme === "light" ? "border-slate-200" : "border-slate-800/80"
          }`;
          const headerTitleClass = `text-[11px] font-bold tracking-wider uppercase shrink-0 ${
            theme === "light" ? "text-slate-800" : "text-slate-100"
          }`;
          const iconBtnClass = `p-1 rounded transition-colors ${
            theme === "light"
              ? "text-slate-700 hover:text-blue-700 hover:bg-slate-100"
              : "text-slate-300 hover:text-white hover:bg-slate-800"
          }`;
          const fmtIso = (iso: string) => {
            if (!iso) return "";
            const d = new Date(iso);
            return isNaN(d.getTime())
              ? ""
              : d.toLocaleDateString(uiLocale(), { day: "2-digit", month: "2-digit", year: "numeric" });
          };
          const localFolders = (info?.local_versions || []).filter((v) => v.kind === "folder");
          const localArchives = (info?.local_versions || []).filter((v) => v.kind === "archive");
          const findLocalForTag = (tag: string) => {
            const folderName = uevrFolderNameForTag(tag).toLowerCase();
            return localFolders.find((f) => f.name.toLowerCase() === folderName && f.injector_path);
          };

          const renderRelease = (release: GitHubReleaseInfo, channel: "stable" | "nightly") => {
            const local = findLocalForTag(release.tag_name);
            const isBusy = uevrBusyKey === release.tag_name;
            const asset = release.assets.find((a) => a.name.toLowerCase().endsWith(".zip")) || release.assets[0];
            const label =
              channel === "nightly"
                ? uevrFolderNameForTag(release.tag_name)
                : release.name || release.tag_name;
            const notesOpen = uevrExpandedNotes === release.tag_name;
            return (
              <div
                key={release.tag_name}
                className={`p-2 rounded-lg border space-y-1.5 ${
                  local?.is_active
                    ? "bg-slate-800/95 border-indigo-500/70 ring-1 ring-indigo-500/30"
                    : theme === "light"
                    ? "bg-slate-50/80 border-slate-200"
                    : "bg-slate-950/50 border-slate-800"
                }`}
              >
                <div className="flex items-center justify-between gap-2">
                  <div className="min-w-0 space-y-0.5">
                    <div className="flex items-center gap-1.5 flex-wrap">
                      <span className={`font-semibold text-[11px] ${theme === "light" ? "text-slate-900" : "text-slate-100"}`}>
                        {label}
                      </span>
                      {local?.is_active ? (
                        <span className={`text-[9px] px-1.5 py-0.2 rounded border font-semibold ${
                          theme === "light"
                            ? "bg-indigo-100 text-indigo-800 border-indigo-300"
                            : "bg-indigo-500/20 text-indigo-300 border-indigo-500/30"
                        }`}>
                          {tr("Aktiv")}
                        </span>
                      ) : local ? (
                        <span className={`text-[9px] px-1.5 py-0.2 rounded border font-semibold ${
                          theme === "light"
                            ? "bg-emerald-100 text-emerald-800 border-emerald-300"
                            : "bg-emerald-500/20 text-emerald-300 border-emerald-500/30"
                        }`}>
                          {tr("Lokal vorhanden")}
                        </span>
                      ) : null}
                      {channel === "stable" && release.is_prerelease && (
                        <span className={`text-[9px] px-1.5 py-0.2 rounded border font-semibold ${
                          theme === "light"
                            ? "bg-amber-100 text-amber-900 border-amber-300"
                            : "bg-amber-500/20 text-amber-300 border-amber-500/30"
                        }`}>
                          Pre-Release
                        </span>
                      )}
                    </div>
                    <div className="flex items-center gap-2 text-[10px] text-slate-300">
                      {release.published_at && (
                        <span className="flex items-center gap-1">
                          <Clock className="w-2.5 h-2.5 text-slate-400" />
                          {fmtIso(release.published_at)}
                        </span>
                      )}
                      {asset && <span className="font-mono">{asset.size_formatted}</span>}
                      {release.body?.trim() && (
                        <button
                          type="button"
                          onClick={() => setUevrExpandedNotes(notesOpen ? null : release.tag_name)}
                          className={`hover:underline ${theme === "light" ? "text-blue-700" : "text-sky-400"}`}
                        >
                          {notesOpen ? tr("Notes ausblenden") : tr("Release-Notes")}
                        </button>
                      )}
                    </div>
                  </div>

                  <div className="flex items-center gap-1 shrink-0">
                    {local && !local.is_active && local.injector_path && (
                      <button
                        type="button"
                        onClick={() => activateUevrVersion(local.injector_path!, local.name)}
                        className="px-2 py-1 rounded text-[11px] font-medium flex items-center gap-1 bg-indigo-600 hover:bg-indigo-500 text-white shadow-sm transition-colors cursor-pointer"
                        title={tr("\"{name}\" als aktive UEVR-Version verwenden", { name: local.name })}
                      >
                        <CheckCircle2 className="w-3 h-3" />
                        <span>{tr("Aktivieren")}</span>
                      </button>
                    )}
                    <button
                      type="button"
                      disabled={Boolean(uevrBusyKey) || !asset}
                      onClick={() => downloadUevrRelease(release)}
                      className={`btn-white-fg rounded disabled:opacity-50 text-white text-[11px] font-semibold flex items-center gap-1 shadow-sm transition-colors cursor-pointer ${
                        local ? "p-1.5 bg-slate-700 hover:bg-slate-600" : "px-2 py-1 bg-sky-600 hover:bg-sky-500"
                      }`}
                      title={local ? tr("Erneut herunterladen und überschreiben") : tr("\"{name}\" herunterladen und entpacken", { name: asset?.name })}
                    >
                      {isBusy ? (
                        <RefreshCw className="w-3 h-3 animate-spin text-white" style={{ color: "#ffffff", stroke: "#ffffff" }} />
                      ) : (
                        <DownloadCloud className="w-3.5 h-3.5 text-white" style={{ color: "#ffffff", stroke: "#ffffff" }} />
                      )}
                      {!local && (
                        <span className="text-white" style={{ color: "#ffffff" }}>
                          {isBusy ? tr("Lädt...") : tr("Herunterladen")}
                        </span>
                      )}
                    </button>
                  </div>
                </div>

                {notesOpen && release.body && (
                  <div className={`pt-1.5 border-t max-h-44 overflow-y-auto text-[11px] leading-relaxed prose prose-invert prose-xs max-w-none ${
                    theme === "light" ? "border-slate-200 text-slate-700" : "border-slate-800 text-slate-300"
                  }`}>
                    <ReactMarkdown remarkPlugins={[remarkGfm]}>{release.body}</ReactMarkdown>
                  </div>
                )}
              </div>
            );
          };

          const renderReleaseBox = (
            title: string,
            repo: string,
            releases: GitHubReleaseInfo[],
            error: string | null,
            channel: "stable" | "nightly"
          ) => (
            <div className={boxClass(channel === "stable" ? "github" : "nightly")}>
              <div className={headerClass}>
                <div className="flex items-center gap-1.5 min-w-0">
                  {channel === "stable" ? (
                    <PackageCheck className={`w-3.5 h-3.5 shrink-0 ${theme === "light" ? "text-sky-700" : "text-sky-400"}`} />
                  ) : (
                    <Moon className={`w-3.5 h-3.5 shrink-0 ${theme === "light" ? "text-amber-600" : "text-amber-400"}`} />
                  )}
                  <span className={headerTitleClass}>{title}</span>
                  <span className={`text-[10px] font-mono truncate px-1.5 py-0.2 rounded ${
                    theme === "light"
                      ? "bg-sky-50 text-blue-800 border border-sky-200"
                      : "bg-sky-950/50 text-sky-300 border border-sky-800/50"
                  }`} title={repo}>
                    {repo}
                  </span>
                </div>
                <div className="flex items-center gap-1 shrink-0">
                  <button
                    type="button"
                    disabled={uevrReleasesLoading || !info}
                    onClick={() => info && loadUevrReleases(info, true)}
                    className={iconBtnClass}
                    title={tr("Releases neu abrufen")}
                  >
                    <RefreshCw className={`w-3.5 h-3.5 ${uevrReleasesLoading ? "animate-spin text-sky-500" : ""}`} />
                  </button>
                  <button
                    type="button"
                    onClick={() => openPath(`https://github.com/${repo}/releases`)}
                    className={iconBtnClass}
                    title={tr("Releases im Browser öffnen")}
                  >
                    <ExternalLink className="w-3.5 h-3.5" />
                  </button>
                </div>
              </div>

              {uevrReleasesLoading && releases.length === 0 ? (
                <div className="py-4 flex items-center justify-center gap-2 text-slate-300 text-xs">
                  <RefreshCw className="w-4 h-4 animate-spin text-sky-500" />
                  <span>{tr("Lade Releases...")}</span>
                </div>
              ) : error ? (
                <div className="flex items-start gap-2 text-[11px] text-slate-300">
                  <AlertCircle className="w-4 h-4 text-amber-500 shrink-0 mt-0.5" />
                  <span>{error}</span>
                </div>
              ) : releases.length === 0 ? (
                <div className="text-center py-3 text-slate-300 text-[11px]">{tr("Keine Releases gefunden.")}</div>
              ) : (
                <div className="space-y-1.5">{releases.map((r) => renderRelease(r, channel))}</div>
              )}
            </div>
          );

          return (
            <aside className="w-[460px] border-l border-slate-800/80 bg-slate-900/95 backdrop-blur-md flex flex-col flex-shrink-0 z-20">
              {/* Header */}
              <div className="p-3 border-b border-slate-800 flex items-start justify-between gap-3">
                <div className="min-w-0 flex-1">
                  <h2 className="font-bold text-sm text-slate-100 leading-snug flex items-center gap-2">
                    UEVR
                    <span
                      className={`text-[10px] font-semibold px-1.5 py-0.2 rounded-full border ${
                        info?.injector_running
                          ? "bg-emerald-500/20 text-emerald-300 border-emerald-500/40"
                          : theme === "light"
                          ? "bg-slate-100 text-slate-700 border-slate-300"
                          : "bg-slate-800 text-slate-300 border-slate-700"
                      }`}
                    >
                      {info?.injector_running ? tr("Läuft") : tr("Bereit")}
                    </span>
                  </h2>
                  <div className="flex items-center gap-1.5 mt-1 min-w-0">
                    <span
                      className={`text-[11px] font-mono truncate ${theme === "light" ? "text-slate-700" : "text-slate-300"}`}
                      title={info?.active_injector_path || ""}
                    >
                      {info?.active_version_name
                        ? `Version: ${info.active_version_name}${info.active_revision ? ` (${info.active_revision.slice(0, 7)})` : ""}`
                        : tr("Keine UEVR-Version gefunden")}
                    </span>
                    <button
                      type="button"
                      onClick={handlePickUevrExecutable}
                      className={`p-1 rounded transition-colors shrink-0 cursor-pointer border ${
                        theme === "light"
                          ? "bg-white hover:bg-slate-100 text-indigo-600 border-slate-300 shadow-2xs"
                          : "bg-slate-800 hover:bg-slate-700 text-indigo-400 border-slate-700/60"
                      }`}
                      title={tr("UEVRInjector.exe manuell auswählen...")}
                    >
                      <FolderOpen className="w-3 h-3" />
                    </button>
                  </div>
                </div>
                <div className="flex items-center gap-1 shrink-0">
                  <button
                    onClick={() => loadUevrManagerInfo()}
                    className="p-1 text-slate-400 hover:text-slate-200 rounded hover:bg-slate-800 transition-colors"
                    title={tr("Lokale Versionen neu einlesen")}
                  >
                    <RefreshCw className="w-3.5 h-3.5" />
                  </button>
                  <button
                    onClick={() => setShowUevrManager(false)}
                    className="p-1 text-slate-400 hover:text-slate-200 rounded"
                  >
                    <X className="w-3.5 h-3.5" />
                  </button>
                </div>
              </div>

              {/* Start & Einstellungen */}
              <div className="p-3 border-b border-slate-800/60 bg-slate-950/40 flex flex-col gap-2">
                <button
                  onClick={async () => {
                    await launchUevr();
                    setTimeout(() => loadUevrManagerInfo(), 2500);
                  }}
                  disabled={!info?.active_injector_path}
                  className="w-full flex items-center justify-center gap-2 py-1.5 rounded-lg bg-amber-500 hover:bg-amber-400 disabled:opacity-50 text-slate-950 font-bold text-xs shadow-sm shadow-amber-500/20 transition-all cursor-pointer"
                >
                  <Play className="w-3.5 h-3.5 fill-current" />
                  <span>{tr("UEVR starten")}</span>
                </button>

                <button
                  onClick={() => info && openPath(info.roaming_dir)}
                  className={`w-full flex items-center justify-center gap-2 py-1.5 rounded-lg font-semibold text-xs border transition-colors cursor-pointer ${
                    theme === "light"
                      ? "bg-white hover:bg-slate-50 text-slate-800 border-slate-300"
                      : "bg-slate-800 hover:bg-slate-700 text-slate-200 border-slate-700/60"
                  }`}
                  title={info?.roaming_dir || ""}
                >
                  <FolderOpen className={`w-3.5 h-3.5 ${theme === "light" ? "text-amber-600" : "text-amber-400"}`} />
                  <span>{tr("UEVR Profiles Ordner öffnen")}</span>
                </button>

                {/* GitHub Zeile */}
                <div className={`mt-1 rounded px-2 py-1 border ${
                  theme === "light" ? "bg-slate-100 border-slate-300" : "bg-slate-900/80 border-slate-800"
                }`}>
                  {uevrEditingRepo ? (
                    <div className="flex items-center gap-1.5">
                      <input
                        type="text"
                        placeholder="username/reponame"
                        value={uevrRepoInput}
                        onChange={(e) => setUevrRepoInput(e.target.value)}
                        onKeyDown={(e) => {
                          if (e.key === "Enter") saveUevrRepo();
                          if (e.key === "Escape") setUevrEditingRepo(false);
                        }}
                        autoFocus
                        className={`flex-1 border rounded px-2 py-0.5 text-[11px] font-mono placeholder-slate-500 focus:outline-none ${
                          theme === "light"
                            ? "bg-white border-blue-400 text-blue-900 focus:border-blue-600"
                            : "bg-slate-900 border-cyan-500/50 text-cyan-300 focus:border-cyan-400"
                        }`}
                      />
                      <button
                        onClick={saveUevrRepo}
                        title={tr("GitHub Repository speichern (leer = praydog/UEVR)")}
                        className="p-1 rounded bg-blue-600 hover:bg-blue-500 text-white transition-colors shrink-0"
                      >
                        <Save className="w-3 h-3" />
                      </button>
                      <button
                        onClick={() => setUevrEditingRepo(false)}
                        title={tr("Abbrechen")}
                        className="p-1 rounded text-slate-400 hover:text-white transition-colors shrink-0"
                      >
                        <X className="w-3 h-3" />
                      </button>
                    </div>
                  ) : (
                    <div className="flex items-center justify-between gap-1 text-[11px]">
                      <button
                        onClick={() => info && openPath(`https://github.com/${info.github_repo}`)}
                        className={`font-mono text-xs font-bold hover:underline truncate flex items-center gap-1.5 text-left min-w-0 transition-colors ${
                          theme === "light"
                            ? "text-blue-700 hover:text-blue-900"
                            : "text-sky-400 hover:text-sky-300 drop-shadow-[0_0_6px_rgba(56,189,248,0.35)]"
                        }`}
                        title={`https://github.com/${info?.github_repo || ""}`}
                      >
                        <span className="truncate">github.com/{info?.github_repo || "praydog/UEVR"}</span>
                      </button>
                      <button
                        onClick={() => {
                          setUevrRepoInput(info?.github_repo || "");
                          setUevrEditingRepo(true);
                        }}
                        title={tr("GitHub Link bearbeiten")}
                        className={`p-1 rounded transition-colors shrink-0 ml-1 ${
                          theme === "light"
                            ? "text-slate-700 hover:text-blue-700 hover:bg-slate-200"
                            : "text-slate-300 hover:text-cyan-300 hover:bg-slate-800"
                        }`}
                      >
                        <Edit3 className="w-3 h-3" />
                      </button>
                    </div>
                  )}
                </div>

                {/* Als Admin ausführen */}
                <label
                  className={`flex items-center gap-2 px-1 pt-0.5 text-[11px] cursor-pointer select-none ${
                    theme === "light" ? "text-slate-800" : "text-slate-200"
                  }`}
                  title={tr("UEVRInjector.exe mit Administratorrechten starten (gilt auch für den Auto-Inject beim Spielstart)")}
                >
                  <input
                    type="checkbox"
                    checked={info?.run_as_admin ?? true}
                    onChange={async (e) => {
                      const v = e.target.checked;
                      setUevrInfo((prev) => (prev ? { ...prev, run_as_admin: v } : prev));
                      try {
                        await saveUevrSettings({ runAsAdmin: v });
                      } catch (err) {
                        alert(tr("Fehler beim Speichern: ") + err);
                      }
                    }}
                    className="rounded accent-purple-600 w-3.5 h-3.5 shrink-0 cursor-pointer"
                  />
                  <span>{tr("Als Admin ausführen")}</span>
                </label>
              </div>

              {/* Tabs */}
              <div className={`flex border-b text-xs ${
                theme === "light" ? "border-slate-300 bg-slate-100" : "border-slate-800 bg-slate-950/20"
              }`}>
                <button onClick={() => setUevrTab("readme")} className={tabClass(uevrTab === "readme")}>
                  Readme
                </button>
                <button
                  onClick={() => {
                    setUevrTab("notes");
                    setUevrNotesText(info?.notes || "");
                  }}
                  className={tabClass(uevrTab === "notes")}
                >
                  {tr("Notizen")}
                </button>
                <button onClick={() => setUevrTab("source")} className={tabClass(uevrTab === "source")}>
                  Source
                  {localFolders.length + localArchives.length > 0 && (
                    <span className={`ml-1 text-[10px] px-1.5 py-0.2 rounded-full font-mono ${
                      theme === "light" ? "bg-slate-200 text-slate-700" : "bg-slate-800 text-slate-300"
                    }`}>
                      {localFolders.length + localArchives.length}
                    </span>
                  )}
                </button>
              </div>

              {/* Body */}
              <div className="flex-1 overflow-y-auto p-3 text-xs">
                {uevrTab === "readme" && (
                  uevrReadmeLoading ? (
                    <div className="flex items-center justify-center py-6 text-slate-300 gap-2">
                      <RefreshCw className="w-4 h-4 animate-spin text-violet-400" />
                      <span>{tr("Lade Readme...")}</span>
                    </div>
                  ) : uevrReadme ? (
                    <div className="prose prose-invert prose-xs max-w-none text-slate-300 leading-relaxed space-y-2">
                      <ReactMarkdown remarkPlugins={[remarkGfm]}>{uevrReadme}</ReactMarkdown>
                    </div>
                  ) : (
                    <div className="py-6 text-center text-slate-300 flex flex-col items-center gap-1.5">
                      <FileText className="w-6 h-6 text-slate-400" />
                      <p>{tr("Readme konnte nicht geladen werden.")}</p>
                    </div>
                  )
                )}

                {uevrTab === "notes" && (
                  <div className="space-y-3">
                    <div>
                      <span className={`text-[10px] font-semibold tracking-wider uppercase block mb-1 ${
                        theme === "light" ? "text-slate-700 font-bold" : "text-slate-300"
                      }`}>
                        {tr("Meine UEVR-Notizen")}
                      </span>
                      <textarea
                        value={uevrNotesText}
                        onChange={(e) => setUevrNotesText(e.target.value)}
                        placeholder={tr("z.B. welche Nightly mit welchem Spiel funktioniert, Tastenkürzel, Tipps...")}
                        className="w-full h-64 bg-slate-950 border border-slate-700/60 rounded p-2.5 text-[11px] font-mono text-slate-200 placeholder-slate-600 focus:outline-none focus:border-amber-500 leading-relaxed resize-y"
                      />
                    </div>
                    <button
                      onClick={async () => {
                        try {
                          await saveUevrSettings({ notes: uevrNotesText });
                          showNotification(tr("UEVR-Notizen gespeichert!"));
                        } catch (err) {
                          alert(tr("Fehler beim Speichern: ") + err);
                        }
                      }}
                      className="w-full py-1.5 rounded bg-amber-600 hover:bg-amber-500 text-white font-semibold flex items-center justify-center gap-1.5 text-xs shadow-sm"
                    >
                      <Save className="w-3.5 h-3.5" />
                      <span>{tr("Notizen speichern")}</span>
                    </button>
                  </div>
                )}

                {uevrTab === "source" && (
                  <div className="space-y-4">
                    {/* LOKAL: Versionen im Mod-Ordner */}
                    <div className={boxClass("local")}>
                      <div className={headerClass}>
                        <div className="flex items-center gap-1.5 min-w-0">
                          <HardDrive className={`w-3.5 h-3.5 ${theme === "light" ? "text-indigo-600" : "text-indigo-400"}`} />
                          <span className={headerTitleClass}>{tr("Lokal")}</span>
                          <span className={`text-[10px] px-1.5 py-0.2 rounded font-mono ${
                            theme === "light" ? "bg-slate-200 text-slate-700 font-medium" : "bg-slate-800 text-slate-300"
                          }`}>
                            {localFolders.length + localArchives.length}
                          </span>
                        </div>
                        <button
                          type="button"
                          onClick={() => info && openPath(info.versions_dir)}
                          className={iconBtnClass}
                          title={tr("Versionsordner öffnen: {path}", { path: info?.versions_dir || "" })}
                        >
                          <FolderOpen className={`w-3.5 h-3.5 ${theme === "light" ? "text-indigo-600" : "text-indigo-400"}`} />
                        </button>
                      </div>

                      {localFolders.length > 0 && (
                        <div className="space-y-1.5">
                          <span className={`text-[9px] font-semibold tracking-wider uppercase ${
                            theme === "light" ? "text-slate-700 font-bold" : "text-slate-300"
                          }`}>
                            {tr("Installierte Versionen ({n})", { n: localFolders.length })}
                          </span>
                          {localFolders.map((v) => {
                            const startable = Boolean(v.injector_path);
                            return (
                              <div
                                key={v.path}
                                onClick={() => startable && !v.is_active && activateUevrVersion(v.injector_path!, v.name)}
                                className={`p-2 rounded-lg border transition-all ${
                                  v.is_active
                                    ? "bg-slate-800/95 border-indigo-500/70 shadow-md ring-1 ring-indigo-500/30"
                                    : startable
                                    ? "bg-slate-900/60 hover:bg-slate-800/60 border-slate-700/60 hover:border-slate-600 cursor-pointer"
                                    : "bg-slate-900/40 border-slate-800 opacity-70"
                                }`}
                                title={startable ? (v.is_active ? tr("Aktive Version") : tr("Klicken, um diese Version zu aktivieren")) : tr("Keine UEVRInjector.exe in diesem Ordner")}
                              >
                                <div className="flex items-center justify-between gap-2">
                                  <div className="flex items-start gap-2.5 min-w-0">
                                    <div className={`mt-0.5 w-4 h-4 rounded-full border flex items-center justify-center shrink-0 ${
                                      v.is_active ? "border-indigo-400 bg-indigo-600" : "border-slate-500 bg-slate-950"
                                    }`}>
                                      {v.is_active && <div className="w-1.5 h-1.5 rounded-full bg-white" style={{ backgroundColor: "#ffffff" }} />}
                                    </div>
                                    <div className="min-w-0 space-y-0.5">
                                      <div className="flex items-center gap-1.5 flex-wrap">
                                        <span className="font-mono text-xs font-semibold text-slate-100 truncate" title={v.path}>
                                          {v.name}
                                        </span>
                                        {v.is_active && (
                                          <span className={`text-[9px] px-1.5 py-0.2 rounded border font-semibold ${
                                            theme === "light"
                                              ? "bg-indigo-100 text-indigo-800 border-indigo-300"
                                              : "bg-indigo-500/20 text-indigo-300 border-indigo-500/30"
                                          }`}>
                                            {tr("Aktiv")}
                                          </span>
                                        )}
                                        {!startable && (
                                          <span className="text-[9px] px-1.5 py-0.2 rounded border font-semibold bg-rose-500/15 text-rose-300 border-rose-500/30">
                                            {tr("Kein Injector")}
                                          </span>
                                        )}
                                      </div>
                                      <div className="flex items-center gap-2 flex-wrap text-[10px] text-slate-300">
                                        {v.revision && (
                                          <span className="font-mono" title={`Revision ${v.revision}`}>
                                            #{v.revision.slice(0, 7)}
                                          </span>
                                        )}
                                        {v.modified_timestamp > 0 && (
                                          <span className="flex items-center gap-1">
                                            <Clock className="w-2.5 h-2.5 text-slate-400" />
                                            {formatTimestamp(v.modified_timestamp)}
                                          </span>
                                        )}
                                        {v.size_formatted && <span className="font-mono">{v.size_formatted}</span>}
                                      </div>
                                    </div>
                                  </div>
                                  <div className="flex items-center gap-1 shrink-0">
                                    {startable && !v.is_active && (
                                      <button
                                        type="button"
                                        onClick={(e) => {
                                          e.stopPropagation();
                                          activateUevrVersion(v.injector_path!, v.name);
                                        }}
                                        className="px-2 py-1 rounded text-[11px] font-medium flex items-center gap-1 bg-slate-800 hover:bg-slate-700 text-slate-300 border border-slate-700 transition-colors"
                                      >
                                        <CheckCircle2 className="w-3 h-3" />
                                        <span>{tr("Aktivieren")}</span>
                                      </button>
                                    )}
                                    <button
                                      type="button"
                                      onClick={(e) => {
                                        e.stopPropagation();
                                        openPath(v.path);
                                      }}
                                      className="p-1 rounded text-slate-400 hover:text-slate-200 hover:bg-slate-800 transition-colors"
                                      title={tr("Ordner im Explorer öffnen")}
                                    >
                                      <ExternalLink className="w-3.5 h-3.5" />
                                    </button>
                                    {!v.is_active && (
                                      <button
                                        type="button"
                                        onClick={async (e) => {
                                          e.stopPropagation();
                                          if (await trashSourcePath(v.path, v.name)) loadUevrManagerInfo();
                                        }}
                                        className="p-1 rounded text-rose-500 hover:text-rose-400 hover:bg-rose-950/40 transition-colors"
                                        title={tr("Version löschen (in den Papierkorb verschieben)")}
                                      >
                                        <Trash2 className="w-3.5 h-3.5" />
                                      </button>
                                    )}
                                  </div>
                                </div>
                              </div>
                            );
                          })}
                        </div>
                      )}

                      {localArchives.length > 0 && (
                        <div className="space-y-1.5">
                          <span className={`text-[9px] font-semibold tracking-wider uppercase ${
                            theme === "light" ? "text-slate-700 font-bold" : "text-slate-300"
                          }`}>
                            {tr("Archive ({n})", { n: localArchives.length })}
                          </span>
                          {localArchives.map((v) => (
                            <div
                              key={v.path}
                              className="p-2 rounded bg-slate-800/60 border border-slate-700/50 flex items-center justify-between gap-2"
                            >
                              <div className="flex items-center gap-2 min-w-0">
                                <Archive className="w-3.5 h-3.5 text-amber-500 shrink-0" />
                                <div className="min-w-0">
                                  <div className="font-mono text-[11px] text-slate-200 truncate" title={v.name}>{v.name}</div>
                                  <div className="flex items-center gap-2 text-[10px] text-slate-300">
                                    {v.modified_timestamp > 0 && <span>{formatTimestamp(v.modified_timestamp)}</span>}
                                    <span className="font-mono">{v.size_formatted}</span>
                                  </div>
                                </div>
                              </div>
                              <div className="flex items-center gap-1 shrink-0">
                                <button
                                  type="button"
                                  disabled={Boolean(uevrBusyKey)}
                                  onClick={() => extractUevrArchive(v)}
                                  className="px-2 py-1 rounded text-[11px] font-medium flex items-center gap-1 bg-slate-800 hover:bg-slate-700 disabled:opacity-50 text-slate-300 border border-slate-700 transition-colors"
                                  title={tr("Archiv in einen eigenen Versionsordner entpacken")}
                                >
                                  {uevrBusyKey === v.path ? (
                                    <RefreshCw className="w-3 h-3 animate-spin" />
                                  ) : (
                                    <Package className="w-3 h-3" />
                                  )}
                                  <span>{tr("Entpacken")}</span>
                                </button>
                                <button
                                  type="button"
                                  onClick={() => openPath(v.path)}
                                  className="p-1 rounded text-slate-400 hover:text-slate-200 hover:bg-slate-800 transition-colors"
                                  title={tr("Datei öffnen")}
                                >
                                  <ExternalLink className="w-3.5 h-3.5" />
                                </button>
                                <button
                                  type="button"
                                  onClick={async () => {
                                    if (await trashSourcePath(v.path, v.name)) loadUevrManagerInfo();
                                  }}
                                  className="p-1 rounded text-rose-500 hover:text-rose-400 hover:bg-rose-950/40 transition-colors"
                                  title={tr("Archiv löschen (in den Papierkorb verschieben)")}
                                >
                                  <Trash2 className="w-3.5 h-3.5" />
                                </button>
                              </div>
                            </div>
                          ))}
                        </div>
                      )}

                      {localFolders.length === 0 && localArchives.length === 0 && (
                        <div className="text-center py-4 text-slate-300 text-xs">
                          {tr("Keine UEVR-Versionen im Ordner \"1_UEVR\\UEVR versions\" gefunden.")}
                        </div>
                      )}
                    </div>

                    {/* GITHUB: Stable & Nightly */}
                    {info && renderReleaseBox("Stable", info.github_repo, uevrStableReleases, uevrStableError, "stable")}
                    {info && renderReleaseBox("Nightly", info.nightly_repo, uevrNightlyReleases, uevrNightlyError, "nightly")}
                  </div>
                )}
              </div>
            </aside>
          );
        })()}
      </div>

      {/* MODAL: BULK DELETE / HIDE MULTIPLE ENTRIES */}
      {bulkDeleteModalOpen && multiSelectedGames.length > 1 && (
        <div className="fixed inset-0 z-50 bg-black/80 backdrop-blur-sm flex items-center justify-center p-4">
          <div className={`rounded-xl p-5 max-w-4xl w-full shadow-2xl space-y-4 max-h-[90vh] flex flex-col border ${
            theme === "light" ? "bg-white border-rose-300 text-slate-900" : "bg-slate-900 border-rose-500/50 text-slate-100"
          }`}>
            <div className={`flex items-center justify-between pb-2 border-b ${
              theme === "light" ? "border-slate-200" : "border-slate-800"
            }`}>
              <div className="flex items-center gap-2.5 text-rose-500">
                <Trash2 className="w-5 h-5 shrink-0" />
                <div>
                  <h3 className={`font-bold text-sm ${theme === "light" ? "text-slate-900" : "text-slate-100"}`}>
                    {tr("Mehrfachauswahl: {n} Einträge verwalten", { n: multiSelectedGames.length })}
                  </h3>
                  <div className={`text-[11px] ${theme === "light" ? "text-slate-500" : "text-slate-400"}`}>
                    {tr("Dateien und Ordner der ausgewählten Spiele individuell an- oder abwählen")}
                  </div>
                </div>
              </div>
              <button
                onClick={() => setBulkDeleteModalOpen(false)}
                className={`${theme === "light" ? "text-slate-400 hover:text-slate-700" : "text-slate-500 hover:text-slate-300"} transition-colors p-1`}
              >
                <X className="w-4 h-4" />
              </button>
            </div>

            <p className={`text-xs leading-relaxed ${theme === "light" ? "text-slate-600" : "text-slate-300"}`}>
              {tr("Hake für jedes Spiel an, was gelöscht werden soll – nur Angehaktes wird gelöscht. Die Hinweise an den Ordnern zeigen, ob der Eintrag dadurch entfernt wird oder erhalten bleibt (er verschwindet, wenn die Source-Dateien vollständig gelöscht werden). Alternativ kannst du alle markierten Einträge nur verstecken, ohne Dateien zu löschen.")}
            </p>

            {/* Global Actions & Stats Bar */}
            <div className={`flex items-center justify-between px-3 py-2 rounded-lg border text-xs ${
              theme === "light" ? "bg-slate-50 border-slate-200" : "bg-slate-950 border-slate-800"
            }`}>
              <div className="flex items-center gap-2">
                <button
                  type="button"
                  onClick={() => toggleAllBulkFiles(bulkStats.totalSelectedFiles !== bulkStats.totalFiles)}
                  className="text-sky-500 hover:text-sky-400 font-medium underline"
                >
                  {bulkStats.totalSelectedFiles === bulkStats.totalFiles && bulkStats.totalFiles > 0
                    ? tr("Alle Dateien aller {n} Spiele abwählen", { n: multiSelectedGames.length })
                    : tr("Alle Dateien aller {n} Spiele auswählen", { n: multiSelectedGames.length })}
                </button>
              </div>
              <div className={`text-[11px] font-mono ${theme === "light" ? "text-slate-500" : "text-slate-400"}`}>
                <span className={`font-semibold ${theme === "light" ? "text-slate-900" : "text-white"}`}>{bulkStats.totalSelectedFiles}</span>{" "}{tr("von")}{" "}
                <span className={`font-semibold ${theme === "light" ? "text-slate-900" : "text-white"}`}>{bulkStats.totalFiles}</span>{" "}{tr("Datei(en) markiert")}
              </div>
            </div>

            {bulkLoading ? (
              <div className="py-16 flex flex-col items-center justify-center gap-2 text-slate-400 flex-1">
                <RefreshCw className="w-6 h-6 animate-spin text-rose-400" />
                <span className="text-xs">{tr("Lese Ordner und Dateien für {n} Spiele ein...", { n: multiSelectedGames.length })}</span>
              </div>
            ) : (
              <div className="space-y-4 overflow-y-auto pr-1 flex-1 min-h-0 text-xs">
                {multiSelectedGames.map((game) => {
                  const item = bulkGamePreviews[game.id];
                  const preview = item?.preview;
                  const selectedSource = item?.selectedSourceFiles || new Set<string>();
                  const selectedAppdata = item?.selectedAppdataFiles || new Set<string>();
                  const sourceFiles = preview?.source_files || [];
                  const appdataFiles = preview?.appdata_files || [];
                  const totalFilesForGame = sourceFiles.length + appdataFiles.length;
                  const totalSelectedForGame = selectedSource.size + selectedAppdata.size;
                  const isGameAllSelected = totalFilesForGame > 0 && totalSelectedForGame === totalFilesForGame;
                  const badge = getCategoryBadge(game.category);

                  return (
                    <div
                      key={game.id}
                      className={`border rounded-lg p-3.5 space-y-3 ${
                        theme === "light" ? "border-slate-200 bg-slate-50/70" : "border-slate-800 bg-slate-950/60"
                      }`}
                    >
                      {/* Game Header */}
                      <div className={`flex items-center justify-between pb-2 border-b ${
                        theme === "light" ? "border-slate-200" : "border-slate-800/80"
                      }`}>
                        <div className="flex items-center gap-2.5 min-w-0">
                          <input
                            type="checkbox"
                            checked={isGameAllSelected}
                            onChange={(e) => toggleGameAllFiles(game.id, e.target.checked)}
                            className="rounded accent-purple-600 w-3.5 h-3.5 shrink-0 cursor-pointer"
                            title={tr("Alle Dateien dieses Spiels an- oder abwählen")}
                          />
                          <span className={`font-bold text-sm truncate ${
                            theme === "light" ? "text-slate-900" : "text-white"
                          }`} title={game.name}>
                            {game.name}
                          </span>
                          <span
                            className={`inline-flex items-center gap-1 px-1.5 py-0.2 rounded text-[9px] font-medium border ${badge.bg}`}
                          >
                            <span className={`w-1 h-1 rounded-full ${badge.dot}`} />
                            {badge.label}
                          </span>
                        </div>
                        <div className={`text-[11px] font-mono shrink-0 ${
                          theme === "light" ? "text-slate-500" : "text-slate-400"
                        }`}>
                          {tr("{sel} von {total} Dateien", { sel: totalSelectedForGame, total: totalFilesForGame })}
                        </div>
                      </div>

                      {/* 1. Mod-Ordner (Source) */}
                      <div className={`border rounded-lg p-2.5 space-y-2 ${
                        theme === "light" ? "border-slate-200 bg-white" : "border-slate-800/80 bg-slate-950/40"
                      }`}>
                        <div className="flex items-center justify-between">
                          <div className={`flex items-center gap-1.5 font-semibold ${
                            theme === "light" ? "text-slate-900" : "text-slate-200"
                          }`}>
                            <Folder className="w-3.5 h-3.5 text-amber-500" />
                            <span>{tr("Mod-Ordner (Source):")}</span>
                            <span className={`font-normal ${
                              theme === "light" ? "text-slate-500" : "text-slate-400"
                            }`}>
                              {tr("({sel} von {total} ausgewählt)", { sel: selectedSource.size, total: sourceFiles.length })}
                            </span>
                          </div>
                          <button
                            type="button"
                            onClick={() =>
                              toggleGameSourceFiles(game.id, selectedSource.size !== sourceFiles.length)
                            }
                            className="text-[10px] text-sky-500 hover:text-sky-400 font-medium underline"
                          >
                            {selectedSource.size === sourceFiles.length ? tr("Alle abwählen") : tr("Alle auswählen")}
                          </button>
                        </div>

                        {/* Folder level checkbox */}
                        <label className={`flex items-center gap-2 text-[10px] font-mono px-2.5 py-1.5 rounded border cursor-pointer select-none transition-colors ${
                          theme === "light"
                            ? "text-slate-900 bg-amber-50/70 border-amber-300 hover:border-amber-400"
                            : "text-amber-300 bg-slate-950 border-amber-500/40 hover:border-amber-400"
                        }`}>
                          <input
                            type="checkbox"
                            checked={sourceFiles.length === 0 || selectedSource.size === sourceFiles.length}
                            onChange={(e) => toggleGameSourceFiles(game.id, e.target.checked)}
                            className="rounded accent-amber-500 w-3.5 h-3.5 shrink-0 cursor-pointer"
                          />
                          <Folder className="w-3.5 h-3.5 text-amber-500 shrink-0" />
                          <span className="truncate" title={preview?.source_folder || game.folder_path}>
                            {preview?.source_folder || game.folder_path}
                          </span>
                          <span className={`ml-auto text-[9px] shrink-0 font-sans font-semibold ${
                            theme === "light" ? "text-amber-800" : "text-amber-400/90"
                          }`}>
                            {(() => {
                              const sm = computeDeleteSummary(game, preview ?? null, selectedSource, selectedAppdata, item?.installSelected ?? true);
                              if (sm.srcAll === 0) return tr("keine Source-Dateien");
                              if (sm.entryRemoved) return tr("Source wird gelöscht → Eintrag wird entfernt");
                              return sm.srcSel > 0
                                ? tr("Source teilweise gelöscht → Eintrag bleibt erhalten")
                                : tr("Source bleibt → Eintrag bleibt erhalten");
                            })()}
                          </span>
                        </label>

                        {/* File list */}
                        <div className={`rounded max-h-36 overflow-y-auto divide-y font-mono text-[11px] border ${
                          theme === "light"
                            ? "bg-white border-slate-200 divide-slate-100"
                            : "bg-slate-950/80 border-slate-800/80 divide-slate-800/50"
                        }`}>
                          {sourceFiles.length > 0 ? (
                            sourceFiles.map((file) => {
                              const isChecked = selectedSource.has(file.relative_path);
                              return (
                                <label
                                  key={file.relative_path}
                                  className={`flex items-center justify-between px-2.5 py-1.5 cursor-pointer select-none transition-colors ${
                                    theme === "light"
                                      ? isChecked
                                        ? "text-slate-900 font-medium hover:bg-slate-50"
                                        : "text-slate-400 line-through hover:bg-slate-50"
                                      : isChecked
                                      ? "text-slate-200 hover:bg-slate-800/40"
                                      : "text-slate-500 line-through hover:bg-slate-800/40"
                                  }`}
                                >
                                  <div className="flex items-center gap-2 truncate pr-2">
                                    <input
                                      type="checkbox"
                                      checked={isChecked}
                                      onChange={() => toggleGameSourceFile(game.id, file.relative_path)}
                                      className="rounded accent-rose-500 w-3.5 h-3.5 shrink-0 cursor-pointer"
                                    />
                                    <span className="truncate">{file.relative_path}</span>
                                  </div>
                                  <span className={`text-[10px] shrink-0 font-mono ${
                                    theme === "light" ? "text-slate-500" : "text-slate-500"
                                  }`}>
                                    {formatFileSize(file.size_bytes)}
                                  </span>
                                </label>
                              );
                            })
                          ) : (
                            <div className="p-3 text-slate-500 italic text-center">
                              {tr("Keine Dateien im Mod-Ordner vorhanden")}
                            </div>
                          )}
                        </div>
                      </div>

                      {/* 2. APPDATA PROFILE FILES (UEVR) */}
                      {preview?.appdata_folder && (
                        <div className={`border rounded-lg p-2.5 space-y-2 ${
                          theme === "light" ? "border-purple-200 bg-purple-50/30" : "border-purple-900/40 bg-purple-950/10"
                        }`}>
                          <div className="flex items-center justify-between">
                            <div className={`flex items-center gap-1.5 font-semibold ${
                              theme === "light" ? "text-slate-900" : "text-purple-200"
                            }`}>
                              <Folder className="w-3.5 h-3.5 text-purple-500" />
                              <span>{tr("AppData-Profil (UnrealVRMod):")}</span>
                              <span className={`font-normal ${
                                theme === "light" ? "text-slate-500" : "text-purple-300"
                              }`}>
                                {tr("({sel} von {total} ausgewählt)", { sel: selectedAppdata.size, total: appdataFiles.length })}
                              </span>
                            </div>
                            <button
                              type="button"
                              onClick={() =>
                                toggleGameAppdataFiles(game.id, selectedAppdata.size !== appdataFiles.length)
                              }
                              className="text-[10px] text-sky-500 hover:text-sky-400 font-medium underline"
                            >
                              {selectedAppdata.size === appdataFiles.length ? tr("Alle abwählen") : tr("Alle auswählen")}
                            </button>
                          </div>

                          {/* AppData Folder Checkbox */}
                          <label className={`flex items-center gap-2 text-[10px] font-mono px-2.5 py-1.5 rounded border cursor-pointer select-none transition-colors ${
                            theme === "light"
                              ? "text-slate-900 bg-purple-50/70 border-purple-300 hover:border-purple-400"
                              : "text-purple-200 bg-slate-950 border-purple-500/40 hover:border-purple-400"
                          }`}>
                            <input
                              type="checkbox"
                              checked={appdataFiles.length === 0 || selectedAppdata.size === appdataFiles.length}
                              onChange={(e) => toggleGameAppdataFiles(game.id, e.target.checked)}
                              className="rounded accent-purple-600 w-3.5 h-3.5 shrink-0 cursor-pointer"
                            />
                            <Folder className="w-3.5 h-3.5 text-purple-500 shrink-0" />
                            <span className="truncate" title={preview.appdata_folder}>
                              {preview.appdata_folder}
                            </span>
                            <span className={`ml-auto text-[9px] shrink-0 font-sans font-semibold ${
                              theme === "light" ? "text-purple-900" : "text-purple-300/90"
                            }`}>
                              {(() => {
                                const sm = computeDeleteSummary(game, preview ?? null, selectedSource, selectedAppdata, item?.installSelected ?? true);
                                if (!sm.profileSelected) return tr("Profil bleibt erhalten");
                                return (sm.profileFull ? tr("Profilordner wird gelöscht") : tr("Profil teilweise gelöscht")) + (sm.entryRemoved ? "" : tr(" → Eintrag bleibt erhalten"));
                              })()}
                            </span>
                          </label>

                          {/* AppData Files List */}
                          <div className={`rounded max-h-36 overflow-y-auto divide-y font-mono text-[11px] border ${
                            theme === "light"
                              ? "bg-white border-slate-200 divide-slate-100"
                            : "bg-slate-950/80 border-slate-800/80 divide-slate-800/50"
                          }`}>
                            {appdataFiles.length > 0 ? (
                              appdataFiles.map((file) => {
                                const isChecked = selectedAppdata.has(file.relative_path);
                                return (
                                  <label
                                    key={file.relative_path}
                                    className={`flex items-center justify-between px-2.5 py-1.5 cursor-pointer select-none transition-colors ${
                                      theme === "light"
                                        ? isChecked
                                          ? "text-slate-900 font-medium hover:bg-slate-50"
                                          : "text-slate-400 line-through hover:bg-slate-50"
                                        : isChecked
                                        ? "text-purple-200 hover:bg-slate-800/40"
                                        : "text-slate-500 line-through hover:bg-slate-800/40"
                                    }`}
                                  >
                                    <div className="flex items-center gap-2 truncate pr-2">
                                      <input
                                        type="checkbox"
                                        checked={isChecked}
                                        onChange={() => toggleGameAppdataFile(game.id, file.relative_path)}
                                        className="rounded accent-rose-500 w-3.5 h-3.5 shrink-0 cursor-pointer"
                                      />
                                      <span className="truncate">{file.relative_path}</span>
                                    </div>
                                    <span className={`text-[10px] shrink-0 font-mono ${
                                      theme === "light" ? "text-slate-500" : "text-slate-500"
                                    }`}>
                                      {formatFileSize(file.size_bytes)}
                                    </span>
                                  </label>
                                );
                              })
                            ) : (
                              <div className="p-3 text-slate-500 italic text-center">
                                {tr("Keine Dateien im AppData-Profil vorhanden")}
                              </div>
                            )}
                          </div>
                        </div>
                      )}

                      {/* 3. INSTALLIERTE MOD-DATEIEN IM SPIELORDNER (Standalone) */}
                      {(() => {
                        const sm = computeDeleteSummary(game, preview ?? null, selectedSource, selectedAppdata, item?.installSelected ?? true);
                        if (!sm.canInstall) return null;
                        return (
                          <div className={`border rounded-lg p-2.5 space-y-2 ${
                            theme === "light" ? "border-orange-200 bg-orange-50/40" : "border-orange-900/40 bg-orange-950/10"
                          }`}>
                            <div className={`flex items-center gap-1.5 font-semibold ${
                              theme === "light" ? "text-slate-900" : "text-orange-200"
                            }`}>
                              <PackageMinus className="w-3.5 h-3.5 text-orange-500" />
                              <span>{tr("Installierte Mod-Dateien im Spielordner:")}</span>
                            </div>
                            <label className={`flex items-center gap-2 text-[10px] font-mono px-2.5 py-1.5 rounded border cursor-pointer select-none transition-colors ${
                              theme === "light"
                                ? "text-slate-900 bg-orange-50/70 border-orange-300 hover:border-orange-400"
                                : "text-orange-200 bg-slate-950 border-orange-500/40 hover:border-orange-400"
                            }`}>
                              <input
                                type="checkbox"
                                checked={item?.installSelected ?? true}
                                onChange={(e) => toggleGameInstall(game.id, e.target.checked)}
                                className="rounded accent-orange-500 w-3.5 h-3.5 shrink-0 cursor-pointer"
                              />
                              <Folder className="w-3.5 h-3.5 text-orange-500 shrink-0" />
                              <span className="truncate" title={game.matched_steam_path || ""}>{game.matched_steam_path}</span>
                              <span className={`ml-auto text-[9px] shrink-0 font-sans font-semibold ${
                                theme === "light" ? "text-orange-900" : "text-orange-300/90"
                              }`}>
                                {(item?.installSelected ?? true)
                                  ? tr("Mod wird aus dem Spiel entfernt (Trash)") + (sm.entryRemoved ? "" : tr(" → Eintrag bleibt erhalten"))
                                  : tr("Installation bleibt erhalten")}
                              </span>
                            </label>
                          </div>
                        );
                      })()}
                    </div>
                  );
                })}
              </div>
            )}

            {/* MODAL FOOTER */}
            <div className={`pt-3 border-t space-y-2.5 ${
              theme === "light" ? "border-slate-200" : "border-slate-800"
            }`}>
              <div className={`text-[11px] flex justify-between items-center ${theme === "light" ? "text-slate-600" : "text-slate-400"}`}>
                <span>
                  {tr("Ausgewählte Spiele:")} <strong className={theme === "light" ? "text-slate-900" : "text-white"}>{multiSelectedGames.length}</strong>
                </span>
                <span>
                  {tr("Dateien in Auswahl:")} <strong className={theme === "light" ? "text-slate-900" : "text-white"}>{bulkStats.totalSelectedFiles}</strong> {tr("({n} Spiel(e))", { n: bulkStats.gamesWithSelections })}
                </span>
              </div>

              <div className="grid grid-cols-3 gap-2.5">
                {/* BUTTON 1: Einträge verstecken / einblenden */}
                {multiSelectedGames.some((g) => getGameMeta(g.id).hidden) ? (
                  <button
                    type="button"
                    disabled={bulkDeleting}
                    onClick={executeBulkUnhide}
                    className={`p-2.5 min-h-[58px] rounded-lg text-center flex flex-col items-center justify-center transition-colors cursor-pointer border ${
                      theme === "light"
                        ? "bg-emerald-100 hover:bg-emerald-200 text-black border-emerald-300 font-semibold shadow-xs"
                        : "bg-emerald-950/60 hover:bg-emerald-900/80 text-emerald-300 border-emerald-500/40 hover:border-emerald-500/70"
                    }`}
                    title={tr("Alle ausgewählten Einträge wieder in der Liste einblenden.")}
                  >
                    <div className="flex items-center justify-center gap-1.5 font-semibold text-xs text-center whitespace-normal break-words leading-tight">
                      <Eye className={`w-3.5 h-3.5 shrink-0 ${theme === "light" ? "text-emerald-800" : "text-emerald-400"}`} />
                      <span>{tr("Einträge einblenden")}</span>
                    </div>
                    <span className={`text-[10px] mt-0.5 ${theme === "light" ? "text-slate-700" : "text-slate-400"}`}>
                      {tr("wieder anzeigen")}
                    </span>
                  </button>
                ) : (
                  <button
                    type="button"
                    disabled={bulkDeleting}
                    onClick={executeBulkHide}
                    className={`p-2.5 min-h-[58px] rounded-lg text-center flex flex-col items-center justify-center transition-colors cursor-pointer border ${
                      theme === "light"
                        ? "bg-amber-100 hover:bg-amber-200 text-black border-amber-300 font-semibold shadow-xs"
                        : "bg-slate-800 hover:bg-slate-700 text-amber-300 border-amber-500/40 hover:border-amber-500/70"
                    }`}
                    title={tr("Alle ausgewählten Einträge aus der Liste ausblenden. Es werden keine Dateien gelöscht.")}
                  >
                    <div className="flex items-center justify-center gap-1.5 font-semibold text-xs text-center whitespace-normal break-words leading-tight">
                      <EyeOff className={`w-3.5 h-3.5 shrink-0 ${theme === "light" ? "text-amber-800" : "text-amber-400"}`} />
                      <span>{tr("Einträge verstecken")}</span>
                    </div>
                    <span className={`text-[10px] mt-0.5 ${theme === "light" ? "text-slate-700" : "text-slate-400"}`}>
                      {tr("nichts entfernen")}
                    </span>
                  </button>
                )}

                {/* BUTTON 2: Dateien löschen (alles Angehakte) */}
                <button
                  type="button"
                  disabled={bulkDeleting || bulkLoading || bulkStats.totalSelectedFiles === 0}
                  onClick={executeBulkDeleteSelection}
                  className={`p-2.5 min-h-[58px] rounded-lg text-center flex flex-col items-center justify-center transition-colors cursor-pointer border disabled:opacity-40 ${
                    theme === "light"
                      ? "bg-rose-100 hover:bg-rose-200 text-black border-rose-300 font-bold shadow-xs"
                      : "bg-rose-950/70 hover:bg-rose-900/90 text-rose-200 border-rose-500/50 hover:border-rose-400 font-semibold"
                  }`}
                  title={tr("Löscht alles, was angehakt ist. Die Hinweise an den Ordnern zeigen, ob der Eintrag entfernt wird oder erhalten bleibt.")}
                >
                  <div className="flex items-center justify-center gap-1.5 font-bold text-xs text-center whitespace-normal break-words leading-tight">
                    <Trash2 className={`w-3.5 h-3.5 shrink-0 ${theme === "light" ? "text-rose-700" : "text-rose-400"}`} />
                    <span>{bulkDeleting ? tr("Lösche...") : tr("Dateien löschen ({n})", { n: bulkStats.totalSelectedFiles })}</span>
                  </div>
                  <span className={`text-[10px] mt-0.5 ${theme === "light" ? "text-slate-700" : "text-slate-400"}`}>
                    {"\u00A0"}
                  </span>
                </button>

                {/* BUTTON 4: Abbrechen */}
                <button
                  type="button"
                  onClick={() => setBulkDeleteModalOpen(false)}
                  className={`p-2.5 min-h-[58px] rounded-lg text-center flex flex-col items-center justify-center transition-colors cursor-pointer border ${
                    theme === "light"
                      ? "bg-slate-100 hover:bg-slate-200 text-black border-slate-300 font-medium shadow-xs"
                      : "bg-slate-800 hover:bg-slate-700 text-slate-300 border-slate-700"
                  }`}
                  title={tr("Schließt diesen Dialog ohne Änderungen.")}
                >
                  <div className="flex items-center justify-center gap-1.5 font-medium text-xs text-center whitespace-normal break-words leading-tight">
                    <X className="w-3.5 h-3.5 shrink-0" />
                    <span>{tr("Abbrechen")}</span>
                  </div>
                  <span className={`text-[10px] mt-0.5 ${theme === "light" ? "text-slate-600" : "text-slate-400"}`}>
                    {"\u00A0"}
                  </span>
                </button>
              </div>
            </div>
          </div>
        </div>
      )}

      {/* MODAL: DELETE MOD ENTRY & FILES */}
      {deleteModTarget && (
        <div className="fixed inset-0 z-50 bg-black/80 backdrop-blur-sm flex items-center justify-center p-4">
          <div className={`rounded-xl p-5 max-w-4xl w-full shadow-2xl space-y-4 max-h-[90vh] flex flex-col border ${
            theme === "light" ? "bg-white border-rose-300 text-slate-900" : "bg-slate-900 border-rose-500/50 text-slate-100"
          }`}>
            <div className={`flex items-center justify-between pb-2 border-b ${
              theme === "light" ? "border-slate-200" : "border-slate-800"
            }`}>
              <div className="flex items-center gap-2.5 text-rose-500">
                <Trash2 className="w-5 h-5 shrink-0" />
                <div>
                  <h3 className={`font-bold text-sm ${theme === "light" ? "text-slate-900" : "text-slate-100"}`}>
                    {tr("Dateien löschen")}
                  </h3>
                  <div className={`text-[11px] ${theme === "light" ? "text-slate-500" : "text-slate-400"}`}>
                    {tr("Spiel:")} <strong className={theme === "light" ? "text-slate-900" : "text-white"}>{deleteModTarget.name}</strong> ({deleteModTarget.category})
                  </div>
                </div>
              </div>
              <button
                onClick={() => {
                  setDeleteModTarget(null);
                  setDeletePreview(null);
                }}
                className={`${theme === "light" ? "text-slate-400 hover:text-slate-700" : "text-slate-500 hover:text-slate-300"} transition-colors p-1`}
              >
                <X className="w-4 h-4" />
              </button>
            </div>

            <p className={`text-xs leading-relaxed ${theme === "light" ? "text-slate-600" : "text-slate-300"}`}>
              {tr("Hake an, was gelöscht werden soll – nur Angehaktes wird gelöscht. Die Hinweise an den Ordnern zeigen, ob dadurch der Eintrag entfernt wird oder erhalten bleibt (der Eintrag verschwindet, wenn die Source-Dateien vollständig gelöscht werden). Alternativ kannst du den Eintrag nur verstecken, ohne Dateien zu löschen.")}
            </p>

            {deleteLoading ? (
              <div className="py-12 flex flex-col items-center justify-center gap-2 text-slate-400">
                <RefreshCw className="w-6 h-6 animate-spin text-rose-400" />
                <span className="text-xs">{tr("Lese Ordner und Dateien ein...")}</span>
              </div>
            ) : deletePreview ? (
              <div className="space-y-4 overflow-y-auto pr-1 flex-1 min-h-0 text-xs">
                {/* 1. SOURCE FOLDER FILES */}
                <div className={`border rounded-lg p-3 space-y-2 ${
                  theme === "light" ? "border-slate-200 bg-slate-50/70" : "border-slate-800 bg-slate-950/40"
                }`}>
                  <div className="flex items-center justify-between">
                    <div className={`flex items-center gap-1.5 font-semibold ${
                      theme === "light" ? "text-slate-900" : "text-slate-200"
                    }`}>
                      <Folder className="w-3.5 h-3.5 text-amber-500" />
                      <span>{tr("Mod-Ordner (Source):")}</span>
                      <span className={`font-normal ${
                        theme === "light" ? "text-slate-500" : "text-slate-400"
                      }`}>
                        {tr("({sel} von {total} ausgewählt)", { sel: selectedSourceFiles.size, total: deletePreview.source_files.length })}
                      </span>
                    </div>
                    <button
                      type="button"
                      onClick={() => {
                        if (selectedSourceFiles.size === deletePreview.source_files.length) {
                          setSelectedSourceFiles(new Set());
                        } else {
                          setSelectedSourceFiles(new Set(deletePreview.source_files.map((f) => f.relative_path)));
                        }
                      }}
                      className="text-[10px] text-sky-500 hover:text-sky-400 font-medium underline"
                    >
                      {selectedSourceFiles.size === deletePreview.source_files.length ? tr("Alle abwählen") : tr("Alle auswählen")}
                    </button>
                  </div>
                  <label className={`flex items-center gap-2 text-[10px] font-mono px-2.5 py-1.5 rounded border cursor-pointer select-none transition-colors ${
                    theme === "light"
                      ? "text-slate-900 bg-amber-50/70 border-amber-300 hover:border-amber-400"
                      : "text-amber-300 bg-slate-950 border-amber-500/40 hover:border-amber-400"
                  }`}>
                    <input
                      type="checkbox"
                      checked={deletePreview.source_files.length === 0 || selectedSourceFiles.size === deletePreview.source_files.length}
                      onChange={(e) => {
                        if (e.target.checked) {
                          setSelectedSourceFiles(new Set(deletePreview.source_files.map((f) => f.relative_path)));
                        } else {
                          setSelectedSourceFiles(new Set());
                        }
                      }}
                      className="rounded accent-amber-500 w-3.5 h-3.5 shrink-0 cursor-pointer"
                    />
                    <Folder className="w-3.5 h-3.5 text-amber-500 shrink-0" />
                    <span className="truncate">{deletePreview.source_folder}</span>
                    <span className={`ml-auto text-[9px] shrink-0 font-sans font-semibold ${
                      theme === "light" ? "text-amber-800" : "text-amber-400/90"
                    }`}>
                      {(() => {
                        const sm = deleteSummaryNow();
                        if (!sm || sm.srcAll === 0) return tr("keine Source-Dateien");
                        if (sm.entryRemoved) return tr("Source wird gelöscht → Eintrag wird entfernt");
                        return sm.srcSel > 0
                          ? tr("Source teilweise gelöscht → Eintrag bleibt erhalten")
                          : tr("Source bleibt → Eintrag bleibt erhalten");
                      })()}
                    </span>
                  </label>

                  <div className={`rounded max-h-40 overflow-y-auto divide-y font-mono text-[11px] border ${
                    theme === "light"
                      ? "bg-white border-slate-200 divide-slate-100"
                      : "bg-slate-950/80 border-slate-800/80 divide-slate-800/50"
                  }`}>
                    {deletePreview.source_files.length > 0 ? (
                      deletePreview.source_files.map((file) => {
                        const isChecked = selectedSourceFiles.has(file.relative_path);
                        return (
                          <label
                            key={file.relative_path}
                            className={`flex items-center justify-between px-2.5 py-1.5 cursor-pointer select-none transition-colors ${
                              theme === "light"
                                ? isChecked
                                  ? "text-slate-900 font-medium hover:bg-slate-50"
                                  : "text-slate-400 line-through hover:bg-slate-50"
                                : isChecked
                                ? "text-slate-200 hover:bg-slate-800/40"
                                : "text-slate-500 line-through hover:bg-slate-800/40"
                            }`}
                          >
                            <div className="flex items-center gap-2 truncate pr-2">
                              <input
                                type="checkbox"
                                checked={isChecked}
                                onChange={() => {
                                  setSelectedSourceFiles((prev) => {
                                    const next = new Set(prev);
                                    if (next.has(file.relative_path)) next.delete(file.relative_path);
                                    else next.add(file.relative_path);
                                    return next;
                                  });
                                }}
                                className="rounded accent-rose-500 w-3.5 h-3.5 shrink-0 cursor-pointer"
                              />
                              <span className="truncate">{file.relative_path}</span>
                            </div>
                            <span className={`text-[10px] shrink-0 font-mono ${
                              theme === "light" ? "text-slate-500" : "text-slate-500"
                            }`}>
                              {formatFileSize(file.size_bytes)}
                            </span>
                          </label>
                        );
                      })
                    ) : (
                      <div className="p-3 text-slate-500 italic text-center">{tr("Keine Dateien im Mod-Ordner vorhanden")}</div>
                    )}
                  </div>
                </div>

                {/* 2. APPDATA PROFILE FILES (UEVR) */}
                {deletePreview.appdata_folder && (
                  <div className={`border rounded-lg p-3 space-y-2 ${
                    theme === "light" ? "border-purple-200 bg-purple-50/30" : "border-purple-900/40 bg-purple-950/10"
                  }`}>
                    <div className="flex items-center justify-between">
                      <div className={`flex items-center gap-1.5 font-semibold ${
                        theme === "light" ? "text-slate-900" : "text-purple-200"
                      }`}>
                        <Folder className="w-3.5 h-3.5 text-purple-500" />
                        <span>{tr("AppData-Profil (UnrealVRMod):")}</span>
                        <span className={`font-normal ${
                          theme === "light" ? "text-slate-500" : "text-purple-300"
                        }`}>
                          {tr("({sel} von {total} ausgewählt)", { sel: selectedAppdataFiles.size, total: deletePreview.appdata_files.length })}
                        </span>
                      </div>
                      <button
                        type="button"
                        onClick={() => {
                          if (selectedAppdataFiles.size === deletePreview.appdata_files.length) {
                            setSelectedAppdataFiles(new Set());
                          } else {
                            setSelectedAppdataFiles(new Set(deletePreview.appdata_files.map((f) => f.relative_path)));
                          }
                        }}
                        className="text-[10px] text-sky-500 hover:text-sky-400 font-medium underline"
                      >
                        {selectedAppdataFiles.size === deletePreview.appdata_files.length ? tr("Alle abwählen") : tr("Alle auswählen")}
                      </button>
                    </div>
                    <label className={`flex items-center gap-2 text-[10px] font-mono px-2.5 py-1.5 rounded border cursor-pointer select-none transition-colors ${
                      theme === "light"
                        ? "text-slate-900 bg-purple-50/70 border-purple-300 hover:border-purple-400"
                        : "text-purple-200 bg-slate-950 border-purple-500/40 hover:border-purple-400"
                    }`}>
                      <input
                        type="checkbox"
                        checked={deletePreview.appdata_files.length === 0 || selectedAppdataFiles.size === deletePreview.appdata_files.length}
                        onChange={(e) => {
                          if (e.target.checked) {
                            setSelectedAppdataFiles(new Set(deletePreview.appdata_files.map((f) => f.relative_path)));
                          } else {
                            setSelectedAppdataFiles(new Set());
                          }
                        }}
                        className="rounded accent-purple-600 w-3.5 h-3.5 shrink-0 cursor-pointer"
                      />
                      <Folder className="w-3.5 h-3.5 text-purple-500 shrink-0" />
                      <span className="truncate">{deletePreview.appdata_folder}</span>
                      <span className={`ml-auto text-[9px] shrink-0 font-sans font-semibold ${
                        theme === "light" ? "text-purple-900" : "text-purple-300/90"
                      }`}>
                        {(() => {
                          const sm = deleteSummaryNow();
                          if (!sm || !sm.profileSelected) return tr("Profil bleibt erhalten");
                          return (sm.profileFull ? tr("Profilordner wird gelöscht") : tr("Profil teilweise gelöscht")) + (sm.entryRemoved ? "" : tr(" → Eintrag bleibt erhalten"));
                        })()}
                      </span>
                    </label>

                    <div className={`rounded max-h-40 overflow-y-auto divide-y font-mono text-[11px] border ${
                      theme === "light"
                        ? "bg-white border-slate-200 divide-slate-100"
                        : "bg-slate-950/80 border-slate-800/80 divide-slate-800/50"
                    }`}>
                      {deletePreview.appdata_files.length > 0 ? (
                        deletePreview.appdata_files.map((file) => {
                          const isChecked = selectedAppdataFiles.has(file.relative_path);
                          return (
                            <label
                              key={file.relative_path}
                              className={`flex items-center justify-between px-2.5 py-1.5 cursor-pointer select-none transition-colors ${
                                theme === "light"
                                  ? isChecked
                                    ? "text-slate-900 font-medium hover:bg-slate-50"
                                    : "text-slate-400 line-through hover:bg-slate-50"
                                  : isChecked
                                  ? "text-purple-200 hover:bg-slate-800/40"
                                  : "text-slate-500 line-through hover:bg-slate-800/40"
                              }`}
                            >
                              <div className="flex items-center gap-2 truncate pr-2">
                                <input
                                  type="checkbox"
                                  checked={isChecked}
                                  onChange={() => {
                                    setSelectedAppdataFiles((prev) => {
                                      const next = new Set(prev);
                                      if (next.has(file.relative_path)) next.delete(file.relative_path);
                                      else next.add(file.relative_path);
                                      return next;
                                    });
                                  }}
                                  className="rounded accent-rose-500 w-3.5 h-3.5 shrink-0 cursor-pointer"
                                />
                                <span className="truncate">{file.relative_path}</span>
                              </div>
                              <span className={`text-[10px] shrink-0 font-mono ${
                                theme === "light" ? "text-slate-500" : "text-slate-500"
                              }`}>
                                {formatFileSize(file.size_bytes)}
                              </span>
                            </label>
                          );
                        })
                      ) : (
                        <div className="p-3 text-slate-500 italic text-center">{tr("Keine Dateien im AppData-Profil vorhanden")}</div>
                      )}
                    </div>
                  </div>
                )}

                {/* 3. INSTALLIERTE MOD-DATEIEN IM SPIELORDNER (Standalone) */}
                {(() => {
                  const sm = deleteSummaryNow();
                  if (!sm || !sm.canInstall) return null;
                  return (
                    <div className={`border rounded-lg p-3 space-y-2 ${
                      theme === "light" ? "border-orange-200 bg-orange-50/40" : "border-orange-900/40 bg-orange-950/10"
                    }`}>
                      <div className={`flex items-center gap-1.5 font-semibold ${
                        theme === "light" ? "text-slate-900" : "text-orange-200"
                      }`}>
                        <PackageMinus className="w-3.5 h-3.5 text-orange-500" />
                        <span>{tr("Installierte Mod-Dateien im Spielordner:")}</span>
                      </div>
                      <label className={`flex items-center gap-2 text-[10px] font-mono px-2.5 py-1.5 rounded border cursor-pointer select-none transition-colors ${
                        theme === "light"
                          ? "text-slate-900 bg-orange-50/70 border-orange-300 hover:border-orange-400"
                          : "text-orange-200 bg-slate-950 border-orange-500/40 hover:border-orange-400"
                      }`}>
                        <input
                          type="checkbox"
                          checked={deleteInstallSelected}
                          onChange={(e) => setDeleteInstallSelected(e.target.checked)}
                          className="rounded accent-orange-500 w-3.5 h-3.5 shrink-0 cursor-pointer"
                        />
                        <Folder className="w-3.5 h-3.5 text-orange-500 shrink-0" />
                        <span className="truncate" title={deleteModTarget.matched_steam_path || ""}>{deleteModTarget.matched_steam_path}</span>
                        <span className={`ml-auto text-[9px] shrink-0 font-sans font-semibold ${
                          theme === "light" ? "text-orange-900" : "text-orange-300/90"
                        }`}>
                          {deleteInstallSelected
                            ? tr("Mod wird aus dem Spiel entfernt (Trash)") + (sm.entryRemoved ? "" : tr(" → Eintrag bleibt erhalten"))
                            : tr("Installation bleibt erhalten")}
                        </span>
                      </label>
                    </div>
                  );
                })()}
              </div>
            ) : null}

            {/* MODAL FOOTER */}
            <div className={`pt-3 border-t ${
              theme === "light" ? "border-slate-200" : "border-slate-800"
            }`}>
              <div className="grid grid-cols-3 gap-2.5">
                {/* BUTTON 1: Eintrag verstecken / einblenden */}
                {getGameMeta(deleteModTarget.id).hidden ? (
                  <button
                    type="button"
                    onClick={() => {
                      updateGameMeta(deleteModTarget.id, { hidden: false });
                      showNotification(tr("\"{name}\" wurde wieder eingeblendet.", { name: deleteModTarget.name }));
                      setDeleteModTarget(null);
                      setDeletePreview(null);
                    }}
                    className={`p-2.5 min-h-[58px] rounded-lg text-center flex flex-col items-center justify-center transition-colors cursor-pointer border ${
                      theme === "light"
                        ? "bg-emerald-100 hover:bg-emerald-200 text-black border-emerald-300 font-semibold shadow-xs"
                        : "bg-emerald-950/60 hover:bg-emerald-900/80 text-emerald-300 border-emerald-500/40 hover:border-emerald-500/70"
                    }`}
                    title={tr("Diesen Eintrag wieder in der Spieleliste einblenden.")}
                  >
                    <div className="flex items-center justify-center gap-1.5 font-semibold text-xs text-center whitespace-normal break-words leading-tight">
                      <Eye className={`w-3.5 h-3.5 shrink-0 ${theme === "light" ? "text-emerald-800" : "text-emerald-400"}`} />
                      <span>{tr("Eintrag einblenden")}</span>
                    </div>
                    <span className={`text-[10px] mt-0.5 ${theme === "light" ? "text-slate-700" : "text-slate-400"}`}>
                      {tr("wieder anzeigen")}
                    </span>
                  </button>
                ) : (
                  <button
                    type="button"
                    onClick={() => {
                      updateGameMeta(deleteModTarget.id, { hidden: true });
                      showNotification(tr("\"{name}\" wurde ausgeblendet (keine Dateien gelöscht).", { name: deleteModTarget.name }));
                      if (selectedGame?.id === deleteModTarget.id) {
                        setSelectedGame(null);
                      }
                      setDeleteModTarget(null);
                      setDeletePreview(null);
                    }}
                    className={`p-2.5 min-h-[58px] rounded-lg text-center flex flex-col items-center justify-center transition-colors cursor-pointer border ${
                      theme === "light"
                        ? "bg-amber-100 hover:bg-amber-200 text-black border-amber-300 font-semibold shadow-xs"
                        : "bg-slate-800 hover:bg-slate-700 text-amber-300 border-amber-500/40 hover:border-amber-500/70"
                    }`}
                    title={tr("Diesen Eintrag nur aus der Liste ausblenden. Es werden keine Dateien gelöscht.")}
                  >
                    <div className="flex items-center justify-center gap-1.5 font-semibold text-xs text-center whitespace-normal break-words leading-tight">
                      <EyeOff className={`w-3.5 h-3.5 shrink-0 ${theme === "light" ? "text-amber-800" : "text-amber-400"}`} />
                      <span>{tr("Eintrag verstecken")}</span>
                    </div>
                    <span className={`text-[10px] mt-0.5 ${theme === "light" ? "text-slate-700" : "text-slate-400"}`}>
                      {tr("nichts entfernen")}
                    </span>
                  </button>
                )}

                {/* BUTTON 2: Dateien löschen (alles Angehakte) */}
                <button
                  type="button"
                  disabled={deleteBusy || deleteLoading || (deleteSummaryNow()?.total ?? 0) === 0}
                  onClick={executeDeleteSelection}
                  className={`p-2.5 min-h-[58px] rounded-lg text-center flex flex-col items-center justify-center transition-colors cursor-pointer border disabled:opacity-40 ${
                    theme === "light"
                      ? "bg-rose-100 hover:bg-rose-200 text-black border-rose-300 font-bold shadow-xs"
                      : "bg-rose-950/70 hover:bg-rose-900/90 text-rose-200 border-rose-500/50 hover:border-rose-400 font-semibold"
                  }`}
                  title={tr("Löscht alles, was angehakt ist. Die Hinweise an den Ordnern zeigen, ob der Eintrag entfernt wird oder erhalten bleibt.")}
                >
                  <div className="flex items-center justify-center gap-1.5 font-bold text-xs text-center whitespace-normal break-words leading-tight">
                    <Trash2 className={`w-3.5 h-3.5 shrink-0 ${theme === "light" ? "text-rose-700" : "text-rose-400"}`} />
                    <span>{deleteBusy ? tr("Lösche...") : tr("Dateien löschen ({n})", { n: deleteSummaryNow()?.total ?? 0 })}</span>
                  </div>
                  <span className={`text-[10px] mt-0.5 ${theme === "light" ? "text-slate-700" : "text-slate-400"}`}>
                    {"\u00A0"}
                  </span>
                </button>

                {/* BUTTON 4: Abbrechen */}
                <button
                  type="button"
                  onClick={() => {
                    setDeleteModTarget(null);
                    setDeletePreview(null);
                  }}
                  className={`p-2.5 min-h-[58px] rounded-lg text-center flex flex-col items-center justify-center transition-colors cursor-pointer border ${
                    theme === "light"
                      ? "bg-slate-100 hover:bg-slate-200 text-black border-slate-300 font-medium shadow-xs"
                      : "bg-slate-800 hover:bg-slate-700 text-slate-300 border-slate-700"
                  }`}
                  title={tr("Schließt diesen Dialog ohne Änderungen.")}
                >
                  <div className="flex items-center justify-center gap-1.5 font-medium text-xs text-center whitespace-normal break-words leading-tight">
                    <X className="w-3.5 h-3.5 shrink-0" />
                    <span>{tr("Abbrechen")}</span>
                  </div>
                  <span className={`text-[10px] mt-0.5 ${theme === "light" ? "text-slate-600" : "text-slate-400"}`}>
                    {"\u00A0"}
                  </span>
                </button>
              </div>
            </div>
          </div>
        </div>
      )}

      {/* MODAL: OVERWRITE CONFIRMATION */}
      {overwriteTarget && (
        <div className="fixed inset-0 z-50 bg-black/80 backdrop-blur-sm flex items-center justify-center p-4">
          <div className="bg-slate-900 border border-amber-500/50 rounded-xl p-5 max-w-md w-full shadow-2xl space-y-4">
            <div className="flex items-center gap-2.5 text-amber-400">
              <AlertCircle className="w-5 h-5 text-amber-400 shrink-0" />
              <h3 className="font-bold text-sm text-slate-100">
                {tr("Bereits vorhanden – Überschreiben?")}
              </h3>
            </div>

            <p className="text-xs text-slate-300 leading-relaxed">
              {overwriteTarget.game.category === "UEVR" ? (
                <>
                  {tr("Für")} <strong className="text-white">{overwriteTarget.game.name}</strong> {tr("existiert in")}{" "}
                  <code className="text-purple-300 font-mono text-[11px] bg-slate-950 px-1 py-0.5 rounded">AppData\Roaming\UnrealVRMod</code>
                  {tr(" bereits ein aktives Profil. Wenn du das Profil neu installierst, wird der aktuelle Stand durch die Vorlage überschrieben. Möchtest du fortfahren?")}
                </>
              ) : (
                <>
                  {tr("Die Mod für")} <strong className="text-white">{overwriteTarget.game.name}</strong> {tr("ist im Spieleordner bereits installiert. Wenn du die Mod neu installierst, werden vorhandene Mod-Dateien überschrieben. Möchtest du fortfahren?")}
                </>
              )}
            </p>

            <div className="flex items-center justify-end gap-2 pt-2 border-t border-slate-800">
              <button
                onClick={() => setOverwriteTarget(null)}
                className="px-3 py-1.5 rounded bg-slate-800 hover:bg-slate-700 text-slate-300 text-xs font-medium transition-colors"
              >
                {tr("Abbrechen")}
              </button>
              <button
                onClick={() => {
                  const target = overwriteTarget;
                  setOverwriteTarget(null);
                  executeInstallMod(target.game, target.archiveRelPath);
                }}
                className="px-3 py-1.5 rounded bg-amber-600 hover:bg-amber-500 text-white text-xs font-semibold shadow-sm transition-colors flex items-center gap-1.5"
              >
                <PackageCheck className="w-3.5 h-3.5" />
                <span>
                  {overwriteTarget.game.category === "UEVR" ? tr("Ja, Profil ersetzen") : tr("Ja, überschreiben & installieren")}
                </span>
              </button>
            </div>
          </div>
        </div>
      )}

      {/* MODAL: SWITCH MOD VERSION */}
      {switchVersionTarget && (
        <div className="fixed inset-0 z-50 bg-black/80 backdrop-blur-sm flex items-center justify-center p-4">
          <div className="bg-slate-900 border border-indigo-500/50 rounded-xl p-5 max-w-md w-full shadow-2xl space-y-4">
            <div className="flex items-center justify-between pb-2 border-b border-slate-800">
              <div className="flex items-center gap-2 text-indigo-400 font-bold text-sm">
                <Sparkles className="w-4 h-4 text-indigo-400" />
                <span>{tr("Mod-Version wechseln")}</span>
              </div>
              <button
                onClick={() => setSwitchVersionTarget(null)}
                className="text-slate-500 hover:text-slate-300 p-1"
              >
                <X className="w-4 h-4" />
              </button>
            </div>

            <p className="text-xs text-slate-300 leading-relaxed">
              {tr("Für")} <strong className="text-white">{switchVersionTarget.game.name}</strong>{tr(" ist aktuell bereits eine Mod-Version installiert.")}
              <br /><br />
              {tr("Möchtest du die Version")} <strong className="text-indigo-300 font-mono">{switchVersionTarget.file.name}</strong> {tr("jetzt direkt installieren und die aktuelle Installation ersetzen?")}
            </p>

            <div className="p-3 rounded-lg bg-slate-950 border border-slate-800 text-[11px] text-slate-400 space-y-1.5">
              <div className="flex items-center justify-between">
                <span>{tr("Ausgewählte Datei:")}</span>
                <span className="font-mono text-slate-200 truncate max-w-[220px]" title={switchVersionTarget.file.name}>
                  {switchVersionTarget.file.name}
                </span>
              </div>
              {switchVersionTarget.file.relative_path.includes("/") && (
                <div className="flex items-center justify-between">
                  <span>{tr("Ordner:")}</span>
                  <span className="font-mono text-slate-300">
                    📁 {switchVersionTarget.file.relative_path.split("/")[0]}
                  </span>
                </div>
              )}
              {switchVersionTarget.file.modified_timestamp > 0 && (
                <div className="flex items-center justify-between">
                  <span>{tr("Mod-Stand (intern):")}</span>
                  <span className="text-slate-300 font-mono">
                    {formatTimestamp(switchVersionTarget.file.modified_timestamp)}
                  </span>
                </div>
              )}
              {switchVersionTarget.file.size_formatted && (
                <div className="flex items-center justify-between">
                  <span>{tr("Dateigröße:")}</span>
                  <span className="text-slate-300 font-mono">
                    {switchVersionTarget.file.size_formatted}
                  </span>
                </div>
              )}
            </div>

            <div className="flex flex-col gap-2 pt-2 border-t border-slate-800">
              <button
                onClick={async () => {
                  const { game, file } = switchVersionTarget;
                  setSwitchVersionTarget(null);
                  try {
                    // 1. Deinstalliere alte Mod
                    await invoke<string>("uninstall_mod", {
                      category: game.category,
                      folderPath: game.folder_path,
                      steamPath: game.matched_steam_path || null,
                      gameName: game.name,
                    });
                    // 2. Als aktiv speichern
                    await updateGameMeta(game.id, {
                      selected_source_archive: file.relative_path,
                    });
                    // 3. Neue Mod installieren
                    await executeInstallMod(game, file.relative_path);
                  } catch (err) {
                    alert(tr("Fehler beim Wechseln der Mod: ") + err);
                  }
                }}
                className="w-full py-2 px-3 rounded bg-indigo-600 hover:bg-indigo-500 text-white text-xs font-semibold shadow-sm transition-colors flex items-center justify-center gap-1.5"
              >
                <PackageCheck className="w-4 h-4" />
                <span>{tr("Ja, alte Version ersetzen & neu installieren")}</span>
              </button>

              <button
                onClick={() => {
                  const { game, file } = switchVersionTarget;
                  setSwitchVersionTarget(null);
                  updateGameMeta(game.id, {
                    selected_source_archive: file.relative_path,
                  });
                  showNotification(tr("Version \"{name}\" als aktiv ausgewählt (noch nicht installiert).", { name: file.name }));
                }}
                className="w-full py-2 px-3 rounded bg-slate-800 hover:bg-slate-700 text-slate-200 text-xs font-medium transition-colors flex items-center justify-center gap-1.5 border border-slate-700"
              >
                <span>{tr("Nein, nur vormerken (nicht installieren)")}</span>
              </button>

              <button
                onClick={() => setSwitchVersionTarget(null)}
                className="w-full py-1 text-slate-400 hover:text-slate-300 text-[11px] text-center"
              >
                {tr("Abbrechen")}
              </button>
            </div>
          </div>
        </div>
      )}

      {/* MODAL: INITIAL SETUP */}
      {showNewProfiles && (
        <div className="fixed inset-0 z-50 bg-black/70 backdrop-blur-sm flex items-center justify-center p-4">
          <div className={`rounded-2xl border max-w-3xl w-full max-h-[85vh] flex flex-col shadow-2xl ${
            theme === "light" ? "bg-white border-slate-300 text-slate-900" : "bg-slate-900 border-amber-500/40 text-slate-100"
          }`}>
            <div className={`p-4 border-b flex items-start justify-between gap-3 ${theme === "light" ? "border-slate-200" : "border-slate-800"}`}>
              <div>
                <h3 className="font-bold text-sm">{tr("Neue UEVR-Profile in AppData")}</h3>
                <p className={`text-[11px] mt-0.5 ${theme === "light" ? "text-slate-600" : "text-slate-400"}`}>
                  {tr("Diese Profile liegen in AppData\\UnrealVRMod, haben aber noch keine Sicherung im Mod-Ordner. „Sichern“ legt pro Profil einen Ordner mit ZIP in 1_UEVR\\Profiles an – danach erscheint das Spiel in der Liste.")}
                </p>
              </div>
              <button onClick={() => setShowNewProfiles(false)} className="p-1 text-slate-400 hover:text-slate-200 rounded">
                <X className="w-4 h-4" />
              </button>
            </div>

            <div className={`px-4 py-2 flex items-center gap-3 text-[11px] border-b ${theme === "light" ? "border-slate-200" : "border-slate-800"}`}>
              <button
                type="button"
                className="hover:underline text-sky-500"
                onClick={() => setNewProfilePick(new Set(newProfiles.map((p) => p.roaming_name)))}
              >
                {tr("Alle auswählen")}
              </button>
              <button type="button" className="hover:underline text-sky-500" onClick={() => setNewProfilePick(new Set())}>
                {tr("Keine")}
              </button>
              <span className="ml-auto text-slate-400">{tr("{sel} von {total} ausgewählt", { sel: newProfilePick.size, total: newProfiles.length })}</span>
              {newProfileIgnoredCount > 0 && (
                <button
                  type="button"
                  className="hover:underline text-slate-400"
                  onClick={resetIgnoredProfiles}
                  title={tr("Alle ausgeblendeten Profile wieder anbieten")}
                >
                  {tr("Ausgeblendete wieder einblenden ({n})", { n: newProfileIgnoredCount })}
                </button>
              )}
            </div>

            <div className="flex-1 overflow-y-auto p-3 space-y-1.5">
              {newProfiles.map((p) => {
                const checked = newProfilePick.has(p.roaming_name);
                return (
                  <div
                    key={p.roaming_name}
                    className={`p-2 rounded-lg border flex items-center gap-2.5 ${
                      checked
                        ? theme === "light" ? "bg-amber-50 border-amber-300" : "bg-slate-800/80 border-amber-500/40"
                        : theme === "light" ? "bg-slate-50 border-slate-200" : "bg-slate-900/60 border-slate-800"
                    }`}
                  >
                    <input
                      type="checkbox"
                      checked={checked}
                      onChange={(e) =>
                        setNewProfilePick((prev) => {
                          const next = new Set(prev);
                          if (e.target.checked) next.add(p.roaming_name);
                          else next.delete(p.roaming_name);
                          return next;
                        })
                      }
                      className="rounded accent-amber-500 w-3.5 h-3.5 shrink-0 cursor-pointer"
                    />
                    <div className="min-w-0 flex-1 space-y-1">
                      <input
                        type="text"
                        value={newProfileNames[p.roaming_name] ?? p.suggested_name}
                        onChange={(e) => setNewProfileNames((prev) => ({ ...prev, [p.roaming_name]: e.target.value }))}
                        className={`w-full border rounded px-2 py-0.5 text-xs focus:outline-none focus:border-amber-500 ${
                          theme === "light" ? "bg-white border-slate-300 text-slate-900" : "bg-slate-950 border-slate-700 text-slate-100"
                        }`}
                        title={tr("Name des Ordners im Mod-Ordner (änderbar)")}
                      />
                      <div className="flex items-center gap-2 text-[10px] text-slate-400 font-mono">
                        <span className="truncate" title={p.roaming_path}>{p.roaming_name}</span>
                        {p.modified_timestamp > 0 && <span className="shrink-0">· {formatTimestamp(p.modified_timestamp)}</span>}
                        {p.matched_game && (
                          <span className="shrink-0 px-1.5 rounded border text-[9px] font-semibold bg-emerald-500/15 text-emerald-400 border-emerald-500/30">
                            {tr("Spiel erkannt")}
                          </span>
                        )}
                      </div>
                    </div>
                    <div className="flex items-center gap-0.5 shrink-0">
                      <button
                        type="button"
                        disabled={newProfileBusy}
                        onClick={() => importProfiles([p.roaming_name])}
                        className="p-1 rounded text-amber-500 hover:bg-amber-500/15 disabled:opacity-40 cursor-pointer"
                        title={tr("Nur dieses Profil sichern (Eintrag erstellen)")}
                      >
                        <Archive className="w-3.5 h-3.5" />
                      </button>
                      <button
                        type="button"
                        disabled={newProfileBusy}
                        onClick={() => ignoreProfiles([p.roaming_name])}
                        className="p-1 rounded text-slate-400 hover:text-slate-200 hover:bg-slate-700/40 disabled:opacity-40 cursor-pointer"
                        title={tr("Nur dieses Profil ausblenden (nicht mehr anbieten)")}
                      >
                        <EyeOff className="w-3.5 h-3.5" />
                      </button>
                      <button
                        type="button"
                        disabled={newProfileBusy}
                        onClick={() => deleteProfiles([p.roaming_name])}
                        className="p-1 rounded text-rose-500 hover:text-rose-400 hover:bg-rose-950/40 disabled:opacity-40 cursor-pointer"
                        title={tr("Nur dieses Profil aus AppData löschen (in den Trash verschieben)")}
                      >
                        <Trash2 className="w-3.5 h-3.5" />
                      </button>
                    </div>
                  </div>
                );
              })}
              {newProfiles.length === 0 && (
                <div className="py-6 text-center text-xs text-slate-400 space-y-1">
                  <div>{tr("Keine neuen Profile.")}</div>
                  {newProfileIgnoredCount > 0 && (
                    <div>
                      {tr("{n} Profil(e) in AppData sind ausgeblendet. „Ausgeblendete wieder einblenden“ (oben rechts) bietet sie wieder an, dann kannst du sie sichern, ausblenden oder löschen.", { n: newProfileIgnoredCount })}
                    </div>
                  )}
                </div>
              )}
            </div>

            {(() => {
              const total = newProfiles.length;
              const n = newProfilePick.size;
              const all = total > 0 && n === total;
              const disabled = newProfileBusy || n === 0;
              const names = newProfiles.filter((p) => newProfilePick.has(p.roaming_name)).map((p) => p.roaming_name);
              return (
                <div className={`p-3 border-t flex items-center justify-end gap-2 ${theme === "light" ? "border-slate-200" : "border-slate-800"}`}>
                  <button
                    type="button"
                    disabled={disabled}
                    onClick={() => deleteProfiles(names)}
                    className={`px-3 py-1 rounded text-xs font-medium border whitespace-nowrap shrink-0 disabled:opacity-50 cursor-pointer ${
                      theme === "light"
                        ? "bg-rose-50 hover:bg-rose-100 text-rose-800 border-rose-300"
                        : "bg-rose-950/40 hover:bg-rose-900/50 text-rose-300 border-rose-800/60"
                    }`}
                    title={tr("Roaming-Ordner der Auswahl aus AppData entfernen (in den Papierkorb des Mod-Ordners)")}
                  >
                    <span className="flex flex-col items-center leading-tight">
                      <span>{all ? tr("Alle löschen ({n})", { n }) : tr("Ausgewählte löschen ({n})", { n })}</span>
                      <span className="text-[9px] font-normal opacity-70">{tr("AppData-Ordner → Trash")}</span>
                    </span>
                  </button>
                  <button
                    type="button"
                    disabled={disabled}
                    onClick={() => ignoreProfiles(names)}
                    className={`px-3 py-1 rounded text-xs font-medium border whitespace-nowrap shrink-0 disabled:opacity-50 cursor-pointer ${
                      theme === "light"
                        ? "bg-white hover:bg-slate-100 text-slate-800 border-slate-300"
                        : "bg-slate-800 hover:bg-slate-700 text-slate-200 border-slate-700"
                    }`}
                    title={tr("Nicht mehr anbieten (AppData bleibt unverändert)")}
                  >
                    <span className="flex flex-col items-center leading-tight">
                      <span>{all ? tr("Alle ausblenden ({n})", { n }) : tr("Ausgewählte ausblenden ({n})", { n })}</span>
                      <span className="text-[9px] font-normal opacity-70">{tr("nicht mehr anbieten")}</span>
                    </span>
                  </button>
                  <button
                    type="button"
                    disabled={disabled}
                    onClick={() => importProfiles(names)}
                    className="btn-white-fg px-3 py-1 rounded text-xs font-semibold bg-amber-600 hover:bg-amber-500 disabled:opacity-50 text-white flex items-center gap-2 whitespace-nowrap shrink-0 cursor-pointer"
                    title={tr("ZIP im Mod-Ordner anlegen und Eintrag in der Liste erstellen")}
                  >
                    {newProfileBusy ? (
                      <RefreshCw className="w-3.5 h-3.5 animate-spin text-white" />
                    ) : (
                      <Archive className="w-3.5 h-3.5 text-white" />
                    )}
                    <span className="flex flex-col items-start leading-tight">
                      <span className="text-white">{all ? tr("Alle sichern ({n})", { n }) : tr("Ausgewählte sichern ({n})", { n })}</span>
                      <span className="text-[9px] font-normal text-white/80">{tr("Einträge erstellen")}</span>
                    </span>
                  </button>
                </div>
              );
            })()}
          </div>
        </div>
      )}

      {showSetupModal && (
        <div className="fixed inset-0 z-50 bg-black/85 backdrop-blur-md flex items-center justify-center p-4">
          <div className="bg-slate-900 border border-violet-500/40 rounded-2xl p-6 max-w-xl w-full shadow-2xl space-y-5 text-slate-100">
            {/* Header */}
            <div className="flex items-center gap-3 border-b border-slate-800 pb-4">
              <div className="p-2.5 rounded-xl bg-violet-600/20 text-violet-400 border border-violet-500/30">
                <FolderPlus className="w-6 h-6" />
              </div>
              <div>
                <h3 className="font-bold text-base text-white">
                  {tr("Willkommen beim VR Mod Manager")}
                </h3>
                <p className="text-xs text-slate-400">
                  {tr("Ersteinrichtung deines Mod-Ordners und UEVR-Umgebung")}
                </p>
              </div>
            </div>

            {/* Field 1: Mod Folder */}
            <div className="space-y-1.5">
              <label className="text-xs font-semibold text-slate-300 flex items-center gap-1.5">
                <Folder className="w-4 h-4 text-violet-400" />
                <span>{tr("VR Mods Ordner")}</span>
                <span className="text-red-400">*</span>
              </label>
              <div className="flex items-center gap-2">
                <input
                  type="text"
                  value={setupModsRoot}
                  onChange={(e) => setSetupModsRoot(e.target.value)}
                  placeholder="C:\Users\...\Downloads\VR Mods"
                  className="flex-1 bg-slate-950 border border-slate-700 focus:border-violet-500 rounded-lg px-3 py-2 text-xs font-mono text-slate-100 focus:outline-none transition-colors"
                />
                <button
                  type="button"
                  onClick={async () => {
                    try {
                      const chosen = await invoke<string | null>("pick_folder_dialog", {
                        title: tr("VR Mods Hauptordner auswählen"),
                        initialDir: setupModsRoot || null
                      });
                      if (chosen) {
                        setSetupModsRoot(chosen);
                      }
                    } catch (err) {
                      alert(tr("Fehler beim Öffnen der Ordnerauswahl: ") + err);
                    }
                  }}
                  className={`px-3 py-2 rounded-lg text-xs font-semibold border transition-colors flex items-center gap-1.5 shrink-0 cursor-pointer ${
                    theme === "light"
                      ? "bg-white hover:bg-slate-100 text-slate-800 border-slate-300 shadow-xs"
                      : "bg-slate-800 hover:bg-slate-700 text-slate-100 border-slate-600"
                  }`}
                >
                  <FolderOpen className="w-3.5 h-3.5 text-amber-500" />
                  <span>{tr("Ordner auswählen...")}</span>
                </button>
              </div>
              <div className="text-[11px] text-slate-400 bg-slate-950/60 p-2.5 rounded-lg border border-slate-800/80 leading-relaxed">
                {tr("Die Dateien in diesem Ordner dienen als")} <strong className="text-slate-200">Backup</strong> {tr("und als")} <strong className="text-slate-200">{tr("Installationsquelle (Source)")}</strong>{tr(": Von hier aus installiert der Manager Mods ins Spiel und stellt UEVR-Profile wieder her, und neue Sicherungen werden hier abgelegt.")}
                <br />
                {tr("Der Ordner sollte")} <strong className="text-slate-200">{tr("ZIP-Archive")}</strong> {tr("mit deinen Mods oder Profilen enthalten. Es gibt")} <strong className="text-slate-200">{tr("keine besonderen Anforderungen")}</strong> {tr("an eine starre Ordnerstruktur – ZIP-Archive können direkt im Ordner oder in beliebigen Unterordnern liegen.")}
              </div>
            </div>

            {/* Field 2: UEVR Path (Optional) */}
            <div className="space-y-1.5">
              <label className="text-xs font-semibold text-slate-300 flex items-center gap-1.5">
                <Sliders className="w-4 h-4 text-purple-400" />
                <span>{tr("UEVR Injector Pfad")} <span className="text-slate-500 font-normal">(optional)</span></span>
              </label>
              <div className="flex items-center gap-2">
                <input
                  type="text"
                  value={setupUevrPath}
                  onChange={(e) => setSetupUevrPath(e.target.value)}
                  placeholder="C:\...\UEVRInjector.exe"
                  className="flex-1 bg-slate-950 border border-slate-700 focus:border-purple-500 rounded-lg px-3 py-2 text-xs font-mono text-slate-100 focus:outline-none transition-colors"
                />
                {setupUevrPath && (
                  <button
                    type="button"
                    onClick={() => setSetupUevrPath("")}
                    className={`p-2 rounded-lg border transition-colors shrink-0 cursor-pointer ${
                      theme === "light"
                        ? "bg-white hover:bg-rose-50 text-rose-600 border-slate-300"
                        : "bg-slate-800 hover:bg-rose-950/50 text-rose-400 border-slate-700"
                    }`}
                    title={tr("Auswahl zurücksetzen")}
                  >
                    <X className="w-3.5 h-3.5" />
                  </button>
                )}
                <button
                  type="button"
                  onClick={async () => {
                    try {
                      const chosen = await invoke<string | null>("pick_file_dialog", {
                        title: tr("UEVRInjector.exe auswählen"),
                        initialDir: setupUevrPath || setupModsRoot || null,
                        filterName: "UEVR Injector (*.exe)",
                        filterSpec: "*.exe"
                      });
                      if (chosen) {
                        setSetupUevrPath(chosen);
                      }
                    } catch (err) {
                      alert(tr("Fehler beim Öffnen der Dateiauswahl: ") + err);
                    }
                  }}
                  className={`px-3 py-2 rounded-lg text-xs font-semibold border transition-colors flex items-center gap-1.5 shrink-0 cursor-pointer ${
                    theme === "light"
                      ? "bg-white hover:bg-slate-100 text-slate-800 border-slate-300 shadow-xs"
                      : "bg-slate-800 hover:bg-slate-700 text-slate-100 border-slate-600"
                  }`}
                >
                  <FolderOpen className="w-3.5 h-3.5 text-purple-400" />
                  <span>{tr("Datei auswählen...")}</span>
                </button>
              </div>
              <p className="text-[11px] text-slate-400">
                {tr("Pfad zur")} <code className="text-purple-300 font-mono">UEVRInjector.exe</code>{tr(". Falls leer, wird automatisch im Mod-Ordner gesucht oder du legst ihn später fest.")}
              </p>
            </div>

            {/* Field 3: UEVR profiles found in AppData (no extra box color, only the option buttons are colored) */}
            {setupInfo && (
              <div className="space-y-2">
                <label className="text-xs font-semibold text-slate-300 flex items-center gap-1.5">
                  <Archive className="w-4 h-4 text-purple-400" />
                  <span>
                    {setupInfo.appdata_profiles_count > 0
                      ? tr("{n} UEVR-Profile in AppData gefunden", { n: setupInfo.appdata_profiles_count })
                      : tr("UEVR-Profile in AppData")}
                  </span>
                </label>
                <p className="text-[11px] text-slate-400 font-mono break-all">
                  {setupInfo.appdata_path || "%APPDATA%\\UnrealVRMod"}
                </p>

                {setupInfo.appdata_profiles_count > 0 ? (
                  <div className="space-y-1.5">
                    {([
                      {
                        id: "backup" as const,
                        title: tr("UEVR Profile in VR Mod Ordner sichern (Einträge anlegen)"),
                        text: tr("Jedes Profil wird als ZIP in deinem oben ausgewählten VR Mod Ordner gesichert und erscheint als Eintrag in der Liste. Spielnamen werden anhand deiner installierten Spiele erkannt."),
                      },
                      {
                        id: "skip" as const,
                        title: tr("UEVR Profile nicht sichern"),
                        text: tr("Die vorhandenen Profile werden nicht in den oben ausgewählten VR Mod Ordner gesichert und es werden keine Einträge für diese Spiele erstellt. Du kannst nach dem Onboarding entscheiden, was mit diesen Profilen geschehen soll."),
                      },
                    ]).map((opt) => (
                      <label
                        key={opt.id}
                        className={`flex items-start gap-3 cursor-pointer select-none rounded-lg border p-2.5 transition-colors ${
                          setupAppdataMode === opt.id
                            ? "bg-purple-900/30 border-purple-500/60"
                            : "bg-slate-950/40 border-slate-800 hover:border-slate-700"
                        }`}
                      >
                        <input
                          type="radio"
                          name="setup-appdata-mode"
                          checked={setupAppdataMode === opt.id}
                          onChange={() => setSetupAppdataMode(opt.id)}
                          className="mt-0.5 accent-purple-600 w-4 h-4 shrink-0"
                        />
                        <div>
                          <div className="text-xs font-semibold text-slate-100">{opt.title}</div>
                          <p className="text-[11px] text-slate-400 mt-0.5 leading-relaxed">{opt.text}</p>
                        </div>
                      </label>
                    ))}
                    {setupAppdataMode === "backup" && (
                      <p className="text-[10.5px] text-slate-500">
                        {tr("Das Erkennen der Spielnamen kann beim Abschluss einen Moment dauern.")}
                      </p>
                    )}
                  </div>
                ) : (
                  <p className="text-[11px] text-slate-400 leading-relaxed">
                    {setupInfo.appdata_found
                      ? tr("Dort liegen noch keine UEVR-Profile. Neue Profile (z. B. nach dem Injizieren außerhalb des Managers) erkennt der Manager später automatisch und bietet an, sie zu sichern.")
                      : tr("Der Ordner existiert noch nicht. Sobald du mit UEVR injizierst, legt UEVR ihn an – der Manager erkennt neue Profile dann automatisch.")}
                  </p>
                )}
              </div>
            )}

            {/* Footer Buttons */}
            <div className="flex items-center justify-end gap-2.5 pt-3 border-t border-slate-800">
              <button
                onClick={handleCompleteSetup}
                disabled={setupLoading}
                className="px-4 py-2 rounded-lg bg-gradient-to-r from-violet-600 to-purple-600 hover:from-violet-500 hover:to-purple-500 text-white text-xs font-semibold shadow-lg shadow-purple-900/30 transition-all flex items-center gap-2 cursor-pointer disabled:opacity-50"
              >
                {setupLoading ? (
                  <>
                    <RefreshCw className="w-3.5 h-3.5 animate-spin" />
                    <span>{tr("Richte ein...")}</span>
                  </>
                ) : (
                  <>
                    <CheckCircle2 className="w-4 h-4" />
                    <span>{tr("Einrichtung abschließen & Starten")}</span>
                  </>
                )}
              </button>
            </div>
          </div>
        </div>
      )}

      {/* GLOBAL INSTANT TOOLTIP */}
      {globalTooltip.visible && globalTooltip.text && (
        <div
          className={`fixed pointer-events-none z-[99999] px-2.5 py-1 rounded-md text-[11px] font-medium leading-snug shadow-xl border max-w-xs break-words text-center transition-opacity duration-75 select-none ${
            theme === "light"
              ? "bg-slate-900 text-white border-slate-700 shadow-slate-900/30"
              : "bg-slate-950 text-slate-100 border-slate-700/80 shadow-black/70"
          }`}
          style={{
            left: `${globalTooltip.x}px`,
            top: `${globalTooltip.y}px`,
            transform: globalTooltip.placement === "top" ? "translate(-50%, -100%)" : "translate(-50%, 0)",
          }}
        >
          {globalTooltip.text}
        </div>
      )}

    </div>
  );
}
