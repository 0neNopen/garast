# Garast changelog

## Unreleased · Phase 9

- The optional media card follows playing sessions and falls back to active desktop audio. Click the artwork or title to return to the player.
- Control Center now pairs quick actions with vertical brightness and volume sliders. Tap the speaker to mute or use the arrow for the app mixer.

## Phase 8

- The tray chevron checks keyboard focus before opening hidden icons after sign-in. It retries while the taskbar wakes up and leaves unfamiliar controls alone.
- Launcher has a wider six-column grid and more room for search results and details.
- The Launcher footer opens account settings and a compact power menu. Restart and Shut down require confirmation.

## v1.0.0 · Phase 7

- Renamed `rust-dock` to Garast. First launch copies eligible settings, layouts, pins, encrypted clipboard items and Energy Saver state while preserving the old profile. A recognized `RustDock` startup command migrates when the Garast entry is absent.
- Centered Launcher and the Power Menu independently of dock order. Added **Panel position** for Control Center and Calendar.
- Added the Refracted Glass Capsule icon to the executable, Settings and tray, plus a standalone SVG.
- Moved engineering specifications into [docs](docs/PRD.md). Added an MIT license, security review guide, contribution checklist and Windows CI.

## Phase 6 · Modular layout and motion

Added free module ordering, multiple pills, Alt-drag, a visual builder, spring reflow, pointer highlights, preview glides and spatial Overview.

## Phase 5 · Identity and network activity

Resolved mixer identities, introduced live network throughput and the Wi-Fi graph, added configurable exclusions and clearance, and adapted ink per dock zone.

## Phase 4 · Window navigation and privacy

Shipped the live switcher, Overview, minimize and restore motion, watchdog protection, faster teardown and DPAPI-encrypted clipboard pins.

## Phase 3 · Desktop tools

Expanded audio and device controls, adaptive glass, app identity, clipboard and input tools, launcher search and safe app actions.

## Phase 2 · Unified panels

Added the control island, centered panels, calendar, projection, keyboard shortcuts and native Settings.

## Phase 1 · Native dock

Introduced the glass dock, running windows, pinned apps, live previews, visibility modes, tray controls and taskbar recovery.
