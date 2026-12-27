# Contributing to Garast

## Build locally

Use Windows 11 x64, Rust 1.82+ with the MSVC toolchain, Visual Studio 2022 Build Tools with Desktop development with C++, and the Windows 11 SDK. Current stable Rust is recommended for the locked dependency set. Install `rustfmt` and `clippy`. Ensure the SDK provides `rc.exe` for the executable icon and version information.

Use a feature branch and a disposable desktop profile. Run `cargo fetch --locked` once on a connected build machine if the cache is empty. For a local review use a separate target directory so a running executable stays intact.

```powershell
cargo fmt --check
cargo clippy --offline --all-targets -- -D warnings
cargo test --offline
cargo build --release --offline --target-dir target/review
```

## Where changes belong

| Area | Responsibility |
| --- | --- |
| [Core](src/core/mod.rs) | Deterministic state, geometry, identity, animation and tests |
| [Platform](src/platform/mod.rs) | Win32, WinRT, COM workers, input, icons and recovery |
| [UI](src/ui/mod.rs) | Direct2D, DirectWrite, Composition, layout and popovers |
| [Application](src/main.rs) | Message loop, worker orchestration and teardown |
| [Configuration](src/config.rs) and [pins](src/dock_store.rs) | Comment-preserving settings, migration and app persistence |

Write a failing regression test first. Isolate filesystem tests in a temporary directory, simulate registry writes with callbacks and serialize live GPU or COM tests with `live_test_lock()`. Never change an active user's startup values, taskbar or animation settings for a test. Read the [Win32 rules](docs/ARCHITECTURE.md) before changing handles, hooks or shutdown.

## Visual review

Follow the [Anti-AI-Slop design system](docs/DESIGN_SYSTEM.md). Use neutral glass, local ink, vector symbols, fixed-width status digits and motion that settles. Respect reduced motion and the 8 GB budget. Use Desktop Duplication and synthetic windows for cropped visual evidence. To update the ICO, edit the renderer, run `cargo run --offline --example generate_icon`, review all seven sizes and keep the SVG in sync.

## Pull request checklist

- [ ] Link the issue or explain the observable behavior and regression test.
- [ ] Run all four commands above and include the results.
- [ ] Review any new dependency, permission, persistence or input handling against [SECURITY.md](SECURITY.md).
- [ ] For UI changes include safe captures, idle CPU, working set and closed-surface checks.
- [ ] Update the relevant specification and [changelog](CHANGELOG.md). Exclude binaries, private profiles and logs.
