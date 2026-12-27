# Reviewing Garast

Garast runs locally as a Windows desktop application. It works entirely offline. There is no telemetry, analytics service, update client, WebView2, Electron or DLL injection. A user can explicitly open a web search in their default browser or ask Windows to connect to a network. The network graph reads local adapter counters. It never sends test traffic.

## Input and privacy

- [Shortcuts](src/platform/hotkeys.rs) use registered hotkeys. Both `intercept_win_key` and `replace_alt_tab` default to false. The [optional keyboard hook](src/platform/win_key.rs) handles enabled system chords and switcher navigation. It never records typed text. It unhooks on disable, exit and fullscreen. No low-level mouse hook is installed.
- [Clipboard history](src/platform/clipboard_history.rs) checks `ExcludeClipboardContentFromMonitorProcessing`, `Clipboard Viewer Ignore`, `ClipboardViewerIgnore` and `CanIncludeInClipboardHistory` before reading content. Exclusion or a denied history flag skips the copy. Other programs may omit those markers. Turn off history if unmarked secrets are a concern.
- Unpinned history lives only in RAM. [Pinned text, notes and pictures](src/platform/clipboard_store.rs) use [Windows DPAPI](src/platform/sealed.rs) through `CryptProtectData`. This protects stored content from other accounts. Code running as the same user may be able to decrypt it. Unpinning removes the active copy. The original profile retained during migration is an independent backup.
- Settings and app pins are plain local files under `%APPDATA%\garast`. The optional diagnostic log is disabled by default. Never publish a profile or a log without reviewing paths and titles first.

## Desktop changes and recovery

The [taskbar guard](src/platform/taskbar.rs) and [animation guard](src/platform/anim_guard.rs) require a live [watchdog](src/platform/watchdog.rs) before hiding `Shell_TrayWnd` or changing `iMinAnimate`. A short-lived parent starts `garast-watchdog.exe` separately. This lets it survive a `taskkill /T /F` of the dock tree. It waits on the dock process and named events, then restores only outstanding duties. Recovery requires a surviving watchdog and an available Windows shell. Never test forced termination on a daily desktop.

Autostart uses the per-user Run key. [Migration](src/platform/tray.rs) replaces a recognized old launch path only if the new entry is absent. [Profile import](src/config.rs) copies known files once, leaves the source intact and skips executables, logs and reparse points. No administrator privileges are needed.

## Repeat the audit

Use a clean Windows 11 test account with the [build prerequisites](CONTRIBUTING.md). Review `Cargo.lock`, [build.rs](build.rs) and the [resource script](assets/garast.rc). Record the revision, Rust version and SDK version. Populate Cargo's cache once with `cargo fetch --locked` or supply an existing cache. Then disconnect and run the following in PowerShell.

```powershell
rustc -Vv
cargo tree --locked --offline
cargo test --locked --offline
cargo build --release --locked --offline
Get-FileHash .\target\release\garast.exe
```

Compare builds with the same tools and inputs. A matching toolchain matters for linker metadata and SDK resources. Verify the icon and version in Explorer. Test regular shutdown and crash recovery only in a disposable session. For suspected vulnerabilities, privately contact the maintainer with the affected revision, minimal synthetic reproduction and expected impact. Keep private data and working exploit details out of public issues.
