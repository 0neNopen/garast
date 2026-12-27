<div align="center">
  <img src="assets/garast-logo.svg" width="76" alt="Garast logo" />
  <h1>Garast</h1>
  <p>A native Windows 11 glass dock that brings apps, windows and system controls together.</p>
  <p>
    <img alt="Windows 11" src="https://img.shields.io/badge/Windows-11-334155" />
    <img alt="Rust" src="https://img.shields.io/badge/Rust-native-374151" />
    <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/license-MIT-475569" /></a>
    <a href="https://github.com/0neNopen/garast/actions/workflows/ci.yml"><img alt="Windows CI" src="https://github.com/0neNopen/garast/actions/workflows/ci.yml/badge.svg" /></a>
    <img alt="Native binary under 2.1 MB" src="https://img.shields.io/badge/native_binary-%3C_2.1_MB-334155" />
    <img alt="0% settled idle CPU" src="https://img.shields.io/badge/idle_CPU-0%25-475569" />
  </p>
  <a href="#quick-start-build-from-source">Build</a> ·
  <a href="#keyboard-shortcuts--mouse-gestures">Shortcuts</a> ·
  <a href="#configuration-reference">Configure</a> ·
  <a href="SECURITY.md">Audit</a>
</div>

## Preview

<p align="center">
  <img src="assets/garast-demo.webp" alt="Garast 15-second Clear Liquid Glass launch preview" width="100%" />
</p>

<p align="center">
  <img src="assets/garast-dock-split.png" alt="Garast three-pill modular Clear Liquid Glass dock over split dark and white backgrounds" width="100%" />
</p>

<details>
  <summary>More centered launcher, motion &amp; Mission Control captures</summary>
  <br />
  <p align="center">
    <img src="assets/garast-hero.png" alt="Garast centered Launcher and Power Menu above modular dock" width="100%" />
  </p>
  <p align="center">
    <img src="assets/garast-overview.png" alt="Garast Spatial Mission Control Overview fly-to-grid filmstrip" width="100%" />
  </p>
  <p align="center">
    <img src="assets/garast-motion.png" alt="Garast origin-anchored Calendar bloom and shared-element Preview Glide" width="100%" />
  </p>
</details>

Try the three-pill [sample layout](#configuration-reference) to put the clock and network meter on the left, apps in the middle and system controls on the right. Launcher and the Power Menu stay centered as you rearrange the dock.

## Highlights

- **Clear Liquid Glass.** Windows Composition blurs the live desktop behind each pill. Direct2D draws crisp symbols and text with independent contrast for each part of the dock.
- **Free modular layout.** Alt-drag a module or use the visual builder. Keep everything in one pill or split it into groups. Adjust magnification and motion independently.
- **Control Center.** Change audio devices, mix apps, manage Wi-Fi and Bluetooth, or check link speed and a 30-second network sparkline.
- **Launcher and Clipboard Hub.** Find apps, settings and local files. Pin text, notes and images, or search emoji, kaomoji and symbols.
- **Spatial Overview and Genie motion.** Preview live windows, type to filter the grid and watch windows flow into their dock icons. Motion respects Windows preferences and Energy Saver.

Garast targets 8 GB systems. The size badge refers to the Windows x64 release executable. The CPU badge describes a settled test with live network sampling off. Active meters, audio, input and animation use CPU while they work. Closing a panel releases its graphics surfaces.

## Security & privacy at a glance

Garast works offline with no telemetry, auto-updater, embedded browser or DLL injection. Keyboard interception is opt-in. Unpinned clipboard history stays in memory. Windows DPAPI protects saved pins. A detached watchdog handles taskbar and animation recovery after a crash. Read the [security and audit guide](SECURITY.md) for boundaries and verification steps.

## Quick start (build from source)

Use Windows 11 x64, Rust stable with the MSVC toolchain, Visual Studio C++ Build Tools and the Windows 11 SDK. From a checkout, run these commands in PowerShell. The first fetch populates the dependency cache and can be skipped on a prepared machine.

```powershell
cargo fetch --locked
cargo test --locked --offline
cargo build --release --locked --offline
.\target\release\garast.exe
```

Right-click the tray icon to open **Settings**, reload configuration or exit. Taskbar hiding and Windows shortcut replacement are off by default on a fresh profile. When upgrading, exit the previous dock before starting Garast. First launch copies eligible settings, app pins and encrypted clipboard pins while keeping the previous profile as a backup. A recognized startup entry follows the new executable.

## Keyboard shortcuts & mouse gestures

| Action | Default | Optional replacement |
| --- | --- | --- |
| Launcher | Alt+Space or click Launcher | Win or Win+S |
| Power Menu | Alt+X or right-click Launcher | Win+X |
| Project | Alt+P | Win+P |
| Clipboard Hub | Alt+V | Win+V |
| Overview | <kbd>Alt</kbd> + <kbd>&#96;</kbd> | Win+Tab |
| Control Center | Click Controls | Win+A |
| Window switcher | Windows handles Alt+Tab | Enable **Replace Alt+Tab** |

- Hover an app for live previews. Right-click for app actions or middle-click to open another window.
- Drag a pinned app to reorder it. Hold Alt and drag a module to move it across the app strip.
- Scroll over the audio controls to change volume. Middle-click to mute. Click the clock for Calendar.
- Press Escape to dismiss a panel. Configure shortcuts in **Settings → Launcher & Hotkeys**.

## Configuration reference

Garast stores `config.toml` and `dock.json` in `%APPDATA%\garast\`. Edit settings visually or choose **Open Config** in the tray and then **Reload Config**. The [configuration template](src/config.rs) lists every key and default.

```toml
dock_layout = ["clock", "net_speed", "gap", "launcher", "divider", "apps", "gap", "tray", "controls", "battery"]
panel_alignment = "centered"
visibility_mode = "dodge_active"
smooth_animations = true
```

| Key | What it controls |
| --- | --- |
| `dock_layout` | One `apps` anchor, optional modules, `divider` within a pill and `gap` between pills |
| `panel_alignment` | `centered` by default or `follow` for Control Center and Calendar. App previews and menus always follow their icon |
| `visibility_mode` | `always_visible`, `auto_hide` or `dodge_active` |
| `top_clearance_dip` / `excluded_apps` | Clearance from 0 to 300 DIPs and case-insensitive executable exclusions |
| `show_dock_net_speed` / `net_speed_style` | Enable the badge and choose `stacked`, `compact` or `popover_only` |
| `smooth_animations` / `minimize_animation` | Interface motion and window transitions |
| `enable_clipboard_history` | Keep recent copies in memory until exit |
| `intercept_win_key` / `replace_alt_tab` | Separate opt-ins for Windows shortcuts and the live switcher |

## Documentation

[Product requirements](docs/PRD.md) · [Architecture and Win32 safety](docs/ARCHITECTURE.md) · [Design system](docs/DESIGN_SYSTEM.md) · [Implementation history](docs/IMPLEMENTATION_PLAN.md)

[Contributing](CONTRIBUTING.md) · [Changelog](CHANGELOG.md) · [Security](SECURITY.md) · [MIT license](LICENSE)
