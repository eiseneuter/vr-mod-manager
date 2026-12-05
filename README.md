# VR Mod Manager

A library for flat-to-VR mods on Windows. It keeps your VR mods, UEVR profiles and the games they belong to in one place and starts a game together with its mod.

- Windows 10/11, no installation – a single exe
- User interface in German
- Manages UEVR profiles (backs up and imports the profiles in `%APPDATA%\UnrealVRMod`)
- Recognizes mods for praydog's REFramework, Luke Ross' REAL VR, UUVR and VRGIN
- Finds installed games in Steam and Epic libraries and in standalone folders

## Download

Get `VR-Mod-Manager-<version>.exe` from the [latest release](https://github.com/eiseneuter/vr-mod-manager/releases/latest) and run it. On first start it asks for your main VR mods folder.

The exe is not signed, so Windows SmartScreen may ask once ("More info" → "Run anyway").

## Building

Requirements: Node.js, Rust (stable, MSVC toolchain) and the [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/).

```
npm install
npx tauri build --no-bundle
```

The result is `src-tauri/target/release/vr-mod-manager.exe`. For development: `npx tauri dev`.

To try the first-run setup without touching your real settings, start it with the environment variable `VRMM_SANDBOX=<empty folder>`; settings, the mods folder and the UEVR profile folder are then redirected into that folder.

## Credits

Built with [Tauri](https://tauri.app), React and Tailwind CSS. UEVR is by [praydog](https://github.com/praydog/UEVR); REFramework by praydog; REAL VR by Luke Ross. This project is not affiliated with any of them.

## License

[MIT](LICENSE) © 2026 Eisen
