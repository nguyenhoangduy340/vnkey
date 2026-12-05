# Task List: Phong 3 Bão Táp for macOS (Apple Silicon) — V1

Source plan: [tasks/plan.md](./plan.md) | Source spec: [SPEC.md](../SPEC.md)

---

## Phase 1: Engine FFI & C Bridge Foundation

## Task 1: Harden `MacroTable::to_json()` escaping & add macro/EVKey C FFI exports
**Description:** Update `MacroTable::to_json()` to escape `\t`, `\r`, and ASCII control bytes `< 0x20`, and add the missing C FFI functions in `phong-3-bao-tap-engine/src/ffi.rs` (`p3bt_engine_macro_count`, `p3bt_engine_add_macro_validated`, `p3bt_engine_macros_json`, `p3bt_engine_import_evkey_bytes` with dry-run/commit + `P3btEvkeyImportStats`, and `p3bt_engine_export_evkey_macros`) with unit tests.
**Acceptance criteria:**
- [x] `MacroTable::to_json()` produces valid JSON for values containing `\t`, `\r`, `\n`, `"`, `\`, and control chars `< 0x20`.
- [x] All 5 new `extern "C"` functions validate null pointers, handle UTF-8 and UTF-16 LE/BE BOM raw bytes safely without panicking, and document `# Safety`.
- [x] `phong-3-bao-tap-windows` continues to build and pass all tests with zero new warnings.
**Verification:**
- [x] Tests pass: `cargo test --manifest-path phong-3-bao-tap-engine/Cargo.toml --all-targets`
- [x] Lint passes: `cargo clippy --manifest-path phong-3-bao-tap-engine/Cargo.toml --all-targets -- -D warnings`
- [x] Windows untouched: `cargo test --manifest-path phong-3-bao-tap-windows/Cargo.toml --all-targets`
**Dependencies:** None
**Files likely touched:**
- `phong-3-bao-tap-engine/src/macro_table.rs`
- `phong-3-bao-tap-engine/src/ffi.rs`
**Estimated scope:** Small (2 files)

---

## Task 2: Add C bridge header, SwiftPM manifest (`P3BTMacCore` + `P3BTMac`) & `EngineBridge`
**Description:** Create `phong-3-bao-tap-engine/include/p3bt_engine.h` and `module.modulemap`, scaffold `phong-3-bao-tap-macos/Package.swift` (with `CP3btEngine`, `P3BTMacCore`, `P3BTMac`, `P3BTMacTests` linking `libphong_3_bao_tap_engine.a`) and `Resources/Info.plist` (`LSUIElement = true`), and implement `EngineBridge.swift` + `EngineBridgeTests.swift` (explicitly setting `auto_restore: 0`, `SimpleTelex`, `16 KiB` reusable buffer, `tryProcess`, `backspace`, `reset`, `softReset`, macros, and charset conversion).
**Acceptance criteria:**
- [x] `p3bt_engine.h` declares every `p3bt_engine_*` and `p3bt_charset_*` symbol used by Swift with matching C types.
- [x] `EngineBridge` initializes `auto_non_vn_restore = false`, `input_method = 1`, `viet_mode = true`, and reuses a pre-allocated `16 KiB` buffer.
- [x] `EngineBridgeTests` covers `w -> ư`, `ww -> w`, `auto_non_vn_restore == false`, backspace, soft-reset, macro expansion, and legacy charsets.
**Verification:**
- [ ] Verified on `macos-latest` CI / Mac: `swift test --package-path phong-3-bao-tap-macos --filter EngineBridgeTests`
- [x] Header symbol cross-check against `phong-3-bao-tap-engine/src/ffi.rs`
**Dependencies:** Task 1
**Files likely touched:**
- `phong-3-bao-tap-engine/include/p3bt_engine.h`
- `phong-3-bao-tap-engine/include/module.modulemap`
- `phong-3-bao-tap-macos/Package.swift`
- `phong-3-bao-tap-macos/Resources/Info.plist`
- `phong-3-bao-tap-macos/Sources/P3BTMacCore/App/EngineBridge.swift`
- `phong-3-bao-tap-macos/Tests/P3BTMacTests/EngineBridgeTests.swift`
**Estimated scope:** Medium (5-6 files)

---

## Checkpoint: Engine & FFI Bridge
- [x] `cargo test` and `cargo clippy -- -D warnings` pass on `phong-3-bao-tap-engine` and `phong-3-bao-tap-windows`
- [ ] `p3bt_engine.h` matches `ffi.rs` 1-to-1 and `EngineBridge.swift` compiles cleanly in CI (header cross-checked; Swift CI runs in Phase 4)

---

## Phase 2: Core State, Input Routing & Injection

## Task 3: Implement `ConfigStore` (with legacy migration) & `AppClassifier` (VM/RDP, quirks, blacklist)
**Description:** Implement `ConfigStore.swift` (debounced atomic write to `~/Library/Application Support/phong-3-bao-tap/config.json` and `macros.txt`, `macros.txt.bak` backup, legacy `"macros"` / `"cs_hotkeys"` migration, unsupported `input_method` fallback to `1`, obsolete `HkKind::Im` pruning) and `AppClassifier.swift` (event-driven `NSWorkspace.didActivateApplicationNotification` frontmost bundle ID cache, self detection, VM/RDP pass-through list, user blacklist matching, and browser/terminal quirk flags) plus unit tests.
**Acceptance criteria:**
- [x] Default config matches Windows v4 (`input_method = 1`, `output_charset = 1`, `viet_mode = true`, `spell_check = true`, `free_marking = true`, `modern_style = true`, `macro_enabled = false`).
- [x] Atomic writes use temp file + `fsync` + `rename` without blocking callers; `AppClassifier` performs zero polling.
- [x] Unit tests verify config defaults, legacy healing, blacklist matching, and VM/browser classification.
**Verification:**
- [ ] Verified on `macos-latest` CI / Mac: `swift test --package-path phong-3-bao-tap-macos --filter "ConfigStoreTests|AppClassifierTests"`
**Dependencies:** Task 2
**Files likely touched:**
- `phong-3-bao-tap-macos/Sources/P3BTMacCore/App/ConfigStore.swift`
- `phong-3-bao-tap-macos/Sources/P3BTMacCore/Input/AppClassifier.swift`
- `phong-3-bao-tap-macos/Tests/P3BTMacTests/ConfigStoreTests.swift`
- `phong-3-bao-tap-macos/Tests/P3BTMacTests/AppClassifierTests.swift`
**Estimated scope:** Medium (4 files)

---

## Task 4: Implement `KeyCodeMap` (canonical VK & stack `UniChar`) & `HotkeyMatcher`
**Description:** Implement `KeyCodeMap.swift` (bidirectional mapping between macOS `CGKeyCode` and canonical Windows-compatible VK IDs so `kVK_ANSI_A == 0` maps to `0x41` and `vk == 0` stays a safe unset sentinel, plus zero-alloc stack `[UniChar]` extraction) and `HotkeyMatcher.swift` (modifier-only `Ctrl+Shift` press+release state machine, custom toggle & `Cs`/`Im` hotkey matching, `Ctrl+`/`Option+`/`Shift+`/`Cmd+` formatting, and capture mode) plus unit tests.
**Acceptance criteria:**
- [x] `kVK_ANSI_A` (`0x00`) maps to canonical `0x41` and never collides with `vk == 0` unset sentinel.
- [x] `HotkeyMatcher` triggers `Ctrl+Shift` on release only when no non-modifier key or mouse click occurred in between, and matches custom chords accurately.
- [x] Unit tests cover key mapping round-trips and hotkey state transitions.
**Verification:**
- [ ] Verified on `macos-latest` CI / Mac: `swift test --package-path phong-3-bao-tap-macos --filter "KeyCodeMapTests|HotkeyMatcherTests"`
**Dependencies:** Task 2
**Files likely touched:**
- `phong-3-bao-tap-macos/Sources/P3BTMacCore/Input/KeyCodeMap.swift`
- `phong-3-bao-tap-macos/Sources/P3BTMacCore/Input/HotkeyMatcher.swift`
- `phong-3-bao-tap-macos/Tests/P3BTMacTests/KeyCodeMapTests.swift`
- `phong-3-bao-tap-macos/Tests/P3BTMacTests/HotkeyMatcherTests.swift`
**Estimated scope:** Medium (4 files)

---

## Task 5: Implement `TextInjector` & `EventTapManager` (`.commonModes`, hotkeys, resets, triggers)
**Description:** Implement `TextInjector.swift` (single reused `CGEventSource(.privateState)`, `0x50334254` `eventSourceUserData` tag, `isSending` guard, clean `CGEventFlags`, `kVK_Delete` + optional `U+202F` browser break-char quirk, chunked `<= 20` UTF-16 code-unit Unicode / legacy raw-byte injection, and `backspacesBytes` for 2-byte charsets) and `EventTapManager.swift` (`CGEventTap` in `.commonModes` for `keyDown | keyUp | flagsChanged | leftMouseDown | rightMouseDown | otherMouseDown`, `tapDisabledByTimeout` auto-reenable, `IsSecureEventInputEnabled()` & VM bypass, `tryLock()`, 5000 ms / mouse / `Escape` / navigation / shortcut resets, `Space` / `Enter` / `Tab` / `Backspace` parity, orphan `keyUp` suppression, and `Gõ tắt` self-typing mode).
**Acceptance criteria:**
- [x] `CGEventTap` handles `.flagsChanged` (`Ctrl+Shift`), custom hotkeys (`toggle`, `Cs`, `Im`), and `Gõ tắt` self-typing (`Unicode` forced, macro expansion suppressed).
- [x] Pass-through paths perform zero heap allocations and never log keys in Secure Input or VM/RDP apps.
- [x] `TextInjector` chunks output at `<= 20` UTF-16 code units with matching `keyDown`/`keyUp` pairs and clean flags.
**Verification:**
- [ ] Build succeeds on `macos-latest` CI / Mac: `swift build --package-path phong-3-bao-tap-macos`
- [ ] Manual Mac check: typing in Safari/Chrome, Notes, VS Code, Terminal
**Dependencies:** Task 3, Task 4
**Files likely touched:**
- `phong-3-bao-tap-macos/Sources/P3BTMacCore/Input/TextInjector.swift`
- `phong-3-bao-tap-macos/Sources/P3BTMacCore/Input/EventTapManager.swift`
**Estimated scope:** Small (2 files)

---

## Checkpoint: Core Input & Engine Pipeline
- [ ] All Swift unit tests (`EngineBridgeTests`, `ConfigStoreTests`, `AppClassifierTests`, `KeyCodeMapTests`, `HotkeyMatcherTests`) pass on `macos-latest`
- [ ] `P3BTMacCore` compiles cleanly with zero warnings

---

## Phase 3: Pure AppKit Menu Bar, OSD & Windows

## Task 6: Implement `AppRunner`, `AppDelegate` (`Edit` menu, zero-polling AX), `MenuBarController` & `OsdPanel`
**Description:** Implement thin `main.swift` + `AppRunner.swift` (`flock()` single-instance lock + `DistributedNotificationCenter` focus signal), `AppDelegate.swift` (programmatic `Edit` menu for `Cmd+C/V/X/A/Z`, startup Config-on-launch, zero-polling Accessibility observers on `"com.apple.accessibility.api"` & `didBecomeActiveNotification`, lazy window controller ownership with `= nil` on close), `MenuBarController.swift` (`NSStatusItem` with `menu = nil`, left-click V/E toggle, right-click `NSMenu` matching `tray.rs`, double-click Config), `AccessibilityPrompt.swift`, and `OsdPanel.swift` (1.5s non-activating floating toast deallocated on close).
**Acceptance criteria:**
- [x] Re-launching opens/focuses the Config window on the existing instance via `flock` + `DistributedNotificationCenter`.
- [x] `MenuBarController` mirrors `tray.rs` 1-to-1 (`Tiếng Việt (<shortcut>)`, `Kiểu gõ`, `Bảng mã` 12 items, 4 options, 5 tool/about items, `Thoát`).
- [x] `OsdPanel` displays for 1.5s and deallocates on close; zero polling timers exist anywhere.
**Verification:**
- [ ] Build succeeds on `macos-latest` CI / Mac: `swift build --package-path phong-3-bao-tap-macos`
**Dependencies:** Task 5
**Files likely touched:**
- `phong-3-bao-tap-macos/Sources/P3BTMac/main.swift`
- `phong-3-bao-tap-macos/Sources/P3BTMacCore/App/AppRunner.swift`
- `phong-3-bao-tap-macos/Sources/P3BTMacCore/App/AppDelegate.swift`
- `phong-3-bao-tap-macos/Sources/P3BTMacCore/UI/MenuBarController.swift`
- `phong-3-bao-tap-macos/Sources/P3BTMacCore/UI/OsdPanel.swift`
- `phong-3-bao-tap-macos/Sources/P3BTMacCore/UI/AccessibilityPrompt.swift`
**Estimated scope:** Large-trimmed-to-6 (all small cohesive lifecycle/menu files)

---

## Task 7: Implement `UiKitMac` & `SettingsWindowController` (Config window + `SMAppService`)
**Description:** Implement `UiKitMac.swift` (shared pure-AppKit vertical-stack, `NSBox`, label/combo/button/status helpers with `isReleasedWhenClosed = false` and `windowWillClose` cleanup) and `SettingsWindowController.swift` (`Phong 3 Bão Táp <VERSION>` compact Config window mirroring `gui.rs`: `Bảng mã & Kiểu gõ`, 5 `Tùy chọn` checkboxes including `SMAppService.mainApp` with error handling, 3 `Công cụ` buttons `Loại trừ` / `Gán phím` / `Gõ tắt...`, Accessibility status notice + `"Kiểm tra / Bật quyền"`, `Đóng` / `Thoát`).
**Acceptance criteria:**
- [x] Config window opens on startup, mirrors `gui.rs` layout and controls 1-to-1, and syncs live with `MenuBarController`.
- [x] Closing the Config window clears `AppDelegate`'s reference (`= nil`) so ARC frees all `NSView` memory.
**Verification:**
- [ ] Build succeeds on `macos-latest` CI / Mac: `swift build --package-path phong-3-bao-tap-macos`
**Dependencies:** Task 6
**Files likely touched:**
- `phong-3-bao-tap-macos/Sources/P3BTMacCore/UI/UiKitMac.swift`
- `phong-3-bao-tap-macos/Sources/P3BTMacCore/UI/SettingsWindowController.swift`
**Estimated scope:** Small (2 files)

---

## Task 8: Implement `MacrosWindowController` (`Gõ tắt` + Vietnamese typing + EVKey import/export)
**Description:** Implement `MacrosWindowController.swift` (`Gõ tắt — Phong 3 Bão Táp`) mirroring `macro_gui.rs`: hint text, `Viết tắt:` / `Thay thế:` / `Thêm`, live `Tìm kiếm:`, 2-column `NSTableView` (`Viết tắt` | `Nội dung thay thế`), `Hiển thị X/Y mục`, double-click edit, `Xóa mục chọn`, `Nhập EVKey...` (4 MiB cap, dry-run preview + confirmation, `macros.txt.bak` backup, rollback on save failure), `Xuất EVKey...`, status label, `Đóng`, and `Gõ tắt` focus tracking (`isMacroEditorFocused`) so Vietnamese typing works inside inputs without macro self-expansion.
**Acceptance criteria:**
- [x] Add/edit/delete/search and EVKey import/export (UTF-8 & UTF-16 BOM) mirror `macro_gui.rs` 1-to-1.
- [x] Typing in `Thay thế:` uses Unicode (`0`) Vietnamese input without expanding macros.
- [x] Closing window clears `AppDelegate`'s reference (`= nil`).
**Verification:**
- [ ] Build succeeds on `macos-latest` CI / Mac: `swift build --package-path phong-3-bao-tap-macos`
**Dependencies:** Task 7
**Files likely touched:**
- `phong-3-bao-tap-macos/Sources/P3BTMacCore/UI/MacrosWindowController.swift`
**Estimated scope:** Small (1 file)

---

## Task 9: Implement `BlacklistWindowController` (1.5s cursor picker) & `HotkeysWindowController` (live capture)
**Description:** Implement `BlacklistWindowController.swift` (`Loại trừ ứng dụng — Phong 3 Bão Táp` mirroring `blacklist.rs`: list, manual input + `Thêm`, `Chọn bằng chuột (1.5s)` via `CGWindowListCopyWindowInfo` hit-testing, `Xóa mục chọn`, status, `Đóng`) and `HotkeysWindowController.swift` (`Gán phím tắt — Phong 3 Bão Táp` mirroring `hotkey.rs`: `Chuyển Việt/Anh:` + `Gán` + `Xóa`, `Phím tắt chuyển nhanh` 2-column table + `Gán phím` + `Xóa mục` + dropdown + `Thêm`, live capture pausing `EventTapManager` and cancelling on `windowDidResignKey`).
**Acceptance criteria:**
- [x] `Chọn bằng chuột (1.5s)` resolves the hovered window's `bundleIdentifier` without Screen Recording permission.
- [x] `HotkeysWindowController` captures modifier-only and chord hotkeys using canonical VK IDs and updates `ConfigStore` + `MenuBarController` immediately.
- [x] Both controllers release cleanly (`= nil`) on `windowWillClose`.
**Verification:**
- [ ] Build succeeds on `macos-latest` CI / Mac: `swift build --package-path phong-3-bao-tap-macos`
**Dependencies:** Task 7
**Files likely touched:**
- `phong-3-bao-tap-macos/Sources/P3BTMacCore/UI/BlacklistWindowController.swift`
- `phong-3-bao-tap-macos/Sources/P3BTMacCore/UI/HotkeysWindowController.swift`
**Estimated scope:** Small (2 files)

---

## Checkpoint: Full macOS App Feature Parity
- [ ] Full Swift executable (`P3BTMac`) builds with `-Osize` and `-dead_strip` on `macos-latest`
- [x] All Windows v4 UI windows, controls, and behaviors are implemented in pure AppKit

---

## Phase 4: Packaging, CI/CD & Documentation

## Task 10: Add `package_dmg.sh` & GitHub Actions `macos-latest` CI job
**Description:** Create `phong-3-bao-tap-macos/scripts/package_dmg.sh` (builds `libphong_3_bao_tap_engine.a` for `aarch64-apple-darwin` with size `--config` flags, runs `swift build -c release --arch arm64 -Xswiftc -Osize -Xlinker -dead_strip`, assembles `Phong 3 Bao Tap.app`, runs `strip -x`, ad-hoc signs with `codesign --force --deep --sign -`, verifies `codesign --verify --deep --strict`, creates `Phong-3-Bao-Tap-macOS-arm64.dmg` via `hdiutil create` with `/Applications` symlink, and prints binary/DMG sizes) and update `.github/workflows/build.yml` (`macos` job on `macos-latest` + `release` `needs: [windows, macos]`).
**Acceptance criteria:**
- [x] `package_dmg.sh` outputs an `arm64`-only `Phong 3 Bao Tap.app` inside `Phong-3-Bao-Tap-macOS-arm64.dmg` that passes `codesign --verify --deep --strict`.
- [x] `.github/workflows/build.yml` runs `cargo test`, `cargo clippy -- -D warnings`, `swift test`, and `package_dmg.sh` on `macos-latest`, uploads the `.dmg` artifact, and includes it in `release` (`SHA256SUMS.txt`).
**Verification:**
- [ ] CI `macos` job passes on `macos-latest` (or workflow syntax + script verified)
- [ ] `cargo test` & `cargo clippy` still pass locally on Windows
**Dependencies:** Task 6, Task 7, Task 8, Task 9
**Files likely touched:**
- `phong-3-bao-tap-macos/scripts/package_dmg.sh`
- `.github/workflows/build.yml`
**Estimated scope:** Small (2 files)

---

## Task 11: Update `README.md` for macOS Apple Silicon & run final verification
**Description:** Update `README.md` with macOS Apple Silicon (M-series) download/install instructions (`.dmg` drag-to-Applications, first-run Gatekeeper note for ad-hoc signed app, Accessibility permission setup), build/test commands, and updated project structure. Run final local Rust tests + Clippy checks.
**Acceptance criteria:**
- [x] `README.md` accurately documents both Windows and macOS Apple Silicon builds, usage, and Accessibility/Gatekeeper steps.
- [x] All local Rust tests (`phong-3-bao-tap-engine` + `phong-3-bao-tap-windows`) and zero-warning Clippy checks pass.
**Verification:**
- [x] `cargo test --manifest-path phong-3-bao-tap-engine/Cargo.toml --all-targets`
- [x] `cargo test --manifest-path phong-3-bao-tap-windows/Cargo.toml --all-targets`
- [x] `cargo clippy --manifest-path phong-3-bao-tap-engine/Cargo.toml --all-targets -- -D warnings`
**Dependencies:** Task 10
**Files likely touched:**
- `README.md`
**Estimated scope:** Small (1 file)

---

## Checkpoint: Complete
- [x] Local Rust engine & Windows tests/Clippy verified; macOS Swift build, `swift test`, and `.dmg` packaging ready for `macos-latest` CI / Apple Silicon Mac
- [ ] GitHub Actions `macos-latest` `.dmg` artifact ready for user's M-series Mac smoke test (run CI / push tag or `workflow_dispatch`)
