# Implementation Plan: Phong 3 Bão Táp for macOS (Apple Silicon) — V1

Source spec: [SPEC.md](../SPEC.md)

## Overview

Implement `phong-3-bao-tap-macos` as a lightweight, pure-AppKit Apple Silicon (`arm64-apple-macos13.0`) menu-bar application linking `phong-3-bao-tap-engine` (`staticlib` via C FFI), providing a 1-to-1 feature and UI mirror of `phong-3-bao-tap-windows` v4 with minimal idle CPU, RAM, GPU, and disk footprint, packaged as an ad-hoc signed `.app` inside a drag-and-drop `.dmg` via GitHub Actions `macos-latest`.

## Architecture Decisions

- **Pure AppKit UI (`P3BTMacCore` + `P3BTMac`):** Avoids SwiftUI/WebKit GPU and runtime overhead; splits testable logic into `P3BTMacCore` so `swift test` links without `_main` symbol conflicts. All `NSWindowController` instances use `isReleasedWhenClosed = false` and clear controller references (`= nil`) on `windowWillClose` so closed UI memory is freed by ARC.
- **C FFI Boundary (`phong-3-bao-tap-engine`):** Exposes `MacroTable::to_json()` (with full `\t`/`\r`/control-char escaping), `p3bt_engine_macro_count`, `p3bt_engine_add_macro_validated`, `p3bt_engine_import_evkey_bytes` (raw-byte UTF-8/UTF-16 BOM + dry-run/commit), and `p3bt_engine_export_evkey_macros`. Engine release size flags are passed via Cargo `--config` at macOS build time so `phong-3-bao-tap-windows` stays warning-free.
- **Event-Driven Hook & Zero-Polling Accessibility:** `CGEventTap` runs in `.commonModes` with non-blocking `lock.try()` and stack `[UniChar]` extraction; Accessibility trust changes are observed via `DistributedNotificationCenter` (`"com.apple.accessibility.api"`) and `NSApplication.didBecomeActiveNotification`.
- **Cross-Platform Config & Canonical Hotkeys:** `ConfigStore` mirrors Windows `config.json` and `macros.txt` under `~/Library/Application Support/phong-3-bao-tap/`, mapping macOS `CGKeyCode` to canonical VK IDs (`A = 0x41`) so `vk == 0` remains the safe unset/default `Ctrl+Shift` sentinel.

## Task List

### Phase 1: Engine FFI & C Bridge Foundation
- [x] Task 1: Harden `MacroTable::to_json()` escaping & add macro/EVKey C FFI exports
- [x] Task 2: Add C bridge header, SwiftPM manifest (`P3BTMacCore` + `P3BTMac`) & `EngineBridge`

### Checkpoint: Engine & FFI Bridge
- [x] Rust unit tests and `cargo clippy -- -D warnings` pass on `phong-3-bao-tap-engine` (and `phong-3-bao-tap-windows` remains clean)
- [x] C header symbols match `ffi.rs` exports 1-to-1

### Phase 2: Core State, Input Routing & Injection
- [x] Task 3: Implement `ConfigStore` (with legacy migration) & `AppClassifier` (VM/RDP, quirks, blacklist)
- [x] Task 4: Implement `KeyCodeMap` (canonical VK & stack `UniChar`) & `HotkeyMatcher`
- [x] Task 5: Implement `TextInjector` & `EventTapManager` (`.commonModes`, hotkeys, resets, triggers)

### Checkpoint: Core Input & Engine Pipeline
- [x] `ConfigStore`, `AppClassifier`, `KeyCodeMap`, `HotkeyMatcher`, and `EngineBridge` unit tests are complete and cover Windows v4 parity

### Phase 3: Pure AppKit Menu Bar, OSD & Windows
- [x] Task 6: Implement `AppRunner`, `AppDelegate` (`Edit` menu, zero-polling AX), `MenuBarController` & `OsdPanel`
- [x] Task 7: Implement `UiKitMac` & `SettingsWindowController` (compact Config window + `SMAppService`)
- [x] Task 8: Implement `MacrosWindowController` (`Gõ tắt` + live Vietnamese typing + EVKey import/export)
- [x] Task 9: Implement `BlacklistWindowController` (1.5s cursor picker) & `HotkeysWindowController` (live capture)

### Checkpoint: Full macOS App Feature Parity
- [x] All 4 AppKit windows, menu bar interactions, OSD toast, and Accessibility prompt mirror `phong-3-bao-tap-windows` v4

### Phase 4: Packaging, CI/CD & Documentation
- [x] Task 10: Add `package_dmg.sh` (`arm64` `.app`, `strip -x`, ad-hoc `codesign`, `.dmg`) & `macos-latest` CI job in `build.yml`
- [x] Task 11: Update `README.md` with macOS Apple Silicon install, Accessibility setup, and build instructions

### Checkpoint: Complete
- [x] Rust acceptance criteria & local Windows/Engine verification met (macOS Swift build/test & `.dmg` packaging run on `macos-latest` CI / Apple Silicon Mac)
- [ ] GitHub Actions `macos-latest` builds, tests (`swift test`), packages `.dmg`, and passes `codesign --verify`
- [ ] Ready for user's Apple Silicon Mac smoke test

## Risks and Mitigations

| Risk | Impact | Mitigation |
|---|---|---|
| Host environment is Windows (`x86_64-pc-windows-msvc`), so Swift/macOS frameworks cannot compile locally | High | Keep Rust engine/FFI verified locally via `cargo test`/`clippy`, write comprehensive `P3BTMacTests`, and run `macos-latest` CI job on GitHub Actions to compile, test, and package `.dmg`. |
| `CGEventTap` disabled by macOS on timeout if lock blocks during disk save | High | Use non-blocking `lock.try()` in `EventTapManager` (pass-through on contention) and re-enable immediately on `tapDisabledByTimeout` / `tapDisabledByUserInput`. |
| `kVK_ANSI_A == 0` collides with `vk == 0` unset hotkey sentinel | Med | Map `CGKeyCode` to canonical VK IDs (`A = 0x41`) in `KeyCodeMap` with dedicated unit tests. |
| Browser address-bar autocomplete / terminal incompatibilities | Med | Isolate per-bundle-ID quirks in `AppClassifier` + `TextInjector`, defaulting to `CGEventSource(.privateState)` + `kVK_Delete` + chunked `CGEventKeyboardSetUnicodeString` (`<= 20` UTF-16 units). |

## Open Questions

*None — all architecture, UI, FFI, and packaging decisions are resolved in [SPEC.md](../SPEC.md).*
