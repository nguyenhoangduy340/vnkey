# Spec: Phong 3 Bão Táp for macOS (Apple Silicon) — V1

- **Author:** Daniel Nguyen
- **Date:** 2026-12-05
- **Target Architecture:** Apple Silicon (`aarch64-apple-darwin` / `arm64-apple-macos13.0`)
- **Reference Baselines:** [tasks/v3/SPEC.md](tasks/v3/SPEC.md) (Low-RAM Native UI Architecture), [tasks/v4/SPEC.md](tasks/v4/SPEC.md) (Windows v4 Feature Parity)
- **Status:** proposed

---

## Objective

Build the **lightest possible** native macOS (Apple Silicon M-series) version of **Phong 3 Bão Táp** (`phong-3-bao-tap-macos`) using **pure AppKit** (no SwiftUI, no WebView, no Electron, no third-party dependencies) linked statically against the Rust `phong-3-bao-tap-engine`, delivering a **1-to-1 mirror** of the current running Windows application (`phong-3-bao-tap-windows`) with near-zero idle CPU, GPU, RAM, and disk usage.

### Target Users & Goals
- Daily personal Vietnamese typing on Apple Silicon Macs (macOS 13 Ventura+) across browsers, terminals, IDEs, Electron apps, and native macOS apps.
- Minimal footprint: event-driven `CGEventTap` + `NSStatusBar` only when idle, zero polling timers, zero GPU/Metal UI layers when windows are closed, and UI `NSWindowController` instances created lazily and released completely on `windowWillClose` (`isReleasedWhenClosed = false` + `controller = nil` so ARC frees controller + window + views cleanly).
- 100% offline, zero telemetry, zero Dock icon (`LSUIElement = true`).

### Resource Footprint Targets (M-Series macOS)
- **Idle CPU:** ~0.0% (event-driven `CGEventTap` attached to `.commonModes` + `NSWorkspace.didActivateApplicationNotification`; zero polling timers).
- **Idle GPU:** 0.0% when Settings/Tool/OSD windows are closed (menu bar icon uses a lightweight `NSStatusItem`; no SwiftUI/Metal render loop; OSD `NSPanel` created on demand and closed/deallocated after 1.5s).
- **Idle Memory (RSS / Dirty):** Minimal AppKit background footprint (target ≤ 20 MiB RSS idle, returning to baseline after closing Settings/Macros/Blacklist/Hotkeys windows).
- **Disk Size:** Smallest possible `arm64`-only `.app` & `.dmg` (Rust `staticlib` compiled with `profile.release` `opt-level="s"`, `lto=true`, `strip="debuginfo"` via `--config` flags; Swift compiled with `-Osize` and `-dead_strip`, then `strip -x` on the `.app` executable; zero bundled fonts or image assets).
- **Hot Path Allocation:** Zero heap allocations on `CGEventTap` pass-through paths; stack `[UniChar]` buffer for `CGEventKeyboardGetUnicodeString`; pre-allocated reusable `16 KiB` output buffer in `EngineBridge`.

---

## Core V1 Features (1-to-1 Mirror of Current Running `phong-3-bao-tap-windows`)

Every window, menu item, option, default value, and input-hook behavior in `phong-3-bao-tap-windows` (`v1.0.3` / v4) is mirrored 1-to-1 on macOS:

1. **Startup, Single-Instance & Zero-Polling Accessibility Activation (`main.swift`, `AppDelegate.swift`, mirroring `main.rs`):**
   - Launches as a menu-bar agent app (`LSUIElement = true`) with a programmatic minimal `Edit` menu (`cut:`, `copy:`, `paste:`, `selectAll:`, `undo:`) on `NSApp.mainMenu` so `Cmd+C/V/X/A/Z` work in text inputs.
   - Single-instance guard via `flock()` on `~/Library/Application Support/phong-3-bao-tap/.lock`; re-launching posts a `DistributedNotificationCenter` notification (and handles `applicationShouldHandleReopen`) to open/focus the Config window on the running instance and exit.
   - Initializes `EngineBridge` with **`viet_mode = true`**, **`input_method = 1` (`SimpleTelex`)**, **`output_charset = 1` (`UTF-8`)**, **`auto_non_vn_restore = false`** (explicitly calling `p3bt_engine_set_options(..., auto_restore: 0, ...)` to match Windows `EngineState::new()`), **`spell_check = true`**, **`free_marking = true`**, **`modern_style = true`**, **`macro_enabled = false`**.
   - Loads `config.json` (including legacy `"macros"`, `"cs_hotkeys"`, unsupported `input_method` fallback to `1`, and obsolete `HkKind::Im` pruning) and `macros.txt`.
   - Checks Accessibility permission (`AXIsProcessTrustedWithOptions`) and installs `CGEventTap`. If permission is not yet granted, shows `AccessibilityPrompt` (with a `"Kiểm tra / Bật quyền"` retry button) and observes `DistributedNotificationCenter` (`"com.apple.accessibility.api"`) + `NSApplication.didBecomeActiveNotification` to install `CGEventTap` immediately once trusted—with **zero polling timers**.
   - **Opens the Config window on launch** (matching `main.rs:181`).

2. **Input Methods (`Kiểu gõ`) & Output Charsets (`Bảng mã`):**
   - `Kiểu gõ`: `Telex` (`0`), `Simple Telex` (`1`, default, with `w → ư`, `ww → w`, literal `[`/`]`/`{`/`}`), `VNI` (`2`).
   - `Bảng mã` (all 12 UI charsets matching `CS_IDS` / `CS_NAMES` in `charset/mod.rs` and menu labels in `tray.rs`):
     `Unicode` (`0`), `UTF-8` (`1`), `NCR Decimal` (`2`), `NCR Hex` (`3`), `CP-1258` / `Windows CP-1258` (`5`), `VIQR` (`10`), `TCVN3 (ABC)` (`20`), `VPS` (`21`), `VISCII` (`22`), `VNU` (`25`), `VNI Windows` (`40`), `VNI Mac` (`43`).

3. **Options (`Tùy chọn`):**
   - `Kiểm tra chính tả` (`spell_check`, default `true`)
   - `Bỏ dấu tự do` (`free_marking`, default `true`)
   - `Kiểu mới (oà, uý)` (`modern_style`, default `true`)
   - `Gõ tắt (Auto-text)` (`macro_enabled`, default `false`)
   - `Khởi động cùng macOS` (`SMAppService.mainApp`, default `false`; reads `SMAppService.mainApp.status` and surfaces a clear error alert/status if `register()`/`unregister()` fails, e.g., outside `/Applications`).

4. **Compact Config Window (`Phong 3 Bão Táp <VERSION>`, mirroring `gui.rs`):**
   - Single-column vertical stack:
     - `Bảng mã & Kiểu gõ` box (`Bảng mã:` + `Kiểu gõ:` `NSPopUpButton`s)
     - `Tùy chọn` box (5 vertical checkboxes matching section 3 above)
     - `Công cụ` box (3-button row: `Loại trừ`, `Gán phím`, `Gõ tắt...` + compact Accessibility permission/status notice & `"Kiểm tra / Bật quyền"` action when untrusted, mirroring Windows's `UIPI_NOTICE`)
     - Bottom row: `Đóng` and `Thoát`.

5. **Menu Bar (`NSStatusBar`, mirroring `tray.rs`):**
   - `NSStatusItem` with `V` / `E` icon:
     - Leaves `statusItem.menu = nil` and configures `statusItem.button?.sendAction(on: [.leftMouseUp, .rightMouseUp])` so left-click toggles `Tiếng Việt` / `English` immediately (updating icon and saving config), double-click opens the Config window, and right-click (or `Option+Click`) opens the `NSMenu` via `statusItem.popUpMenu(...)` (matching `tray.rs:110-131`).
   - Menu items:
     - `Tiếng Việt (<shortcut>)` / `English (<shortcut>)`
     - `Kiểu gõ` submenu (`Telex`, `Simple Telex`, `VNI`)
     - `Bảng mã` submenu (all 12 charsets, with `Windows CP-1258`)
     - 4 option checkmarks (`Kiểm tra chính tả`, `Bỏ dấu tự do`, `Kiểu mới (oà, uý)`, `Gõ tắt (Auto-text)`)
     - `⚙ Cấu hình...`, `🚫 Loại trừ ứng dụng...`, `📝 Gõ tắt...`, `ℹ Giới thiệu...` (opens Config window, matching `tray.rs:343-346`), `⌨ Gán phím...`
     - `Thoát`.

6. **Auto-Text (`Gõ tắt`, mirroring `macro_gui.rs`):**
   - EVKey-compatible `key||value` format (UTF-8, UTF-8 BOM, UTF-16 LE/BE BOM; 4 MiB import size cap; two-phase dry-run preview before `"Thay thế toàn bộ X mục gõ tắt hiện có bằng Y mục từ tệp đã chọn?"` prompt; backup `macros.txt` to `macros.txt.bak`; rollback to prior macros on save failure; up to 2,048 entries; case-aware expansion `bc → báo cáo`, `Bc → Báo cáo`, `BC → BÁO CÁO`, `T2 → Thứ hai`), stored at `~/Library/Application Support/phong-3-bao-tap/macros.txt`.
   - Compact AppKit window (`Gõ tắt — Phong 3 Bão Táp`):
     - Hint text (`Chỉ mở rộng khi bật Tiếng Việt (V). Viết hoa: bc → báo cáo, Bc → Báo cáo, BC → BÁO CÁO, T2 → Thứ hai.`)
     - `Thêm / cập nhật mục gõ tắt` box: `Viết tắt:`, `Thay thế:`, `Thêm` button
     - `Danh sách gõ tắt` box: `Tìm kiếm:`, 2-column table (`Viết tắt` | `Nội dung thay thế`), count label (`Hiển thị X/Y mục`), double-click row to load into inputs, `Xóa mục chọn`, `Nhập EVKey...`, `Xuất EVKey...`, status label, `Đóng`.
   - Vietnamese typing works inside `Gõ tắt` inputs while suppressing macro self-expansion and forcing `Unicode` (`0`) output charset when `Gõ tắt` is focused (matching `hook.rs:277-286, 632-665`).

7. **App Blacklist (`Loại trừ ứng dụng`, mirroring `blacklist.rs`):**
   - Compact AppKit window (`Loại trừ ứng dụng — Phong 3 Bão Táp`): `Danh sách ứng dụng loại trừ` list, input field (`bundleIdentifier` or app name) + `Thêm`, **`Chọn bằng chuột (1.5s)`** (waits 1.5s then uses `CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID)` hit-testing against mouse cursor coordinates converted to Quartz top-left coordinates to resolve `kCGWindowOwnerPID` → `NSRunningApplication.bundleIdentifier`, falling back to `frontmostApplication`), `Xóa mục chọn`, status label, `Đóng`.
   - Built-in pass-through (zero logging) for VM/Remote Desktop apps (`com.parallels.desktop.*`, `com.vmware.fusion`, `com.utmapp.UTM`, `org.virtualbox.app.VirtualBoxVM`, `com.microsoft.rdc.macos`, `com.realvnc.vncviewer`) and macOS Secure Event Input (`IsSecureEventInputEnabled()`).

8. **Hotkeys (`Gán phím`, mirroring `hotkey.rs`):**
   - Compact AppKit window (`Gán phím tắt — Phong 3 Bão Táp`):
     - `Chung` box: `Chuyển Việt/Anh:` display (`Ctrl+Shift (mặc định)`), `Gán`, `Xóa` (restores default `Ctrl+Shift`).
     - `Phím tắt chuyển nhanh` box: 2-column table (`Chức năng` | `Phím tắt`), `Gán phím`, `Xóa mục`, target dropdown (`Chọn bảng mã / kiểu gõ...`) + `Thêm`, hint label, `Đóng`.
   - Uses canonical cross-platform `vk` IDs (`A = 0x41..0x5A`, `0..9 = 0x30..0x39`, `F1..F24 = 0x70..0x87`, `Space = 0x20`, etc.) so `vk == 0` stays a safe "unset / default `Ctrl+Shift`" sentinel (avoiding collision with macOS `kVK_ANSI_A == 0x00`) and preserving `config.json` compatibility. Supports `Ctrl` (`mods & 2`, `Ctrl+`), `Option/Alt` (`mods & 1`, `Option+`), `Shift` (`mods & 4`, `Shift+`), and `Cmd` (`mods & 8`, `Cmd+`).
   - Capture mode cancels on window deactivation (`windowDidResignKey`) and pauses `CGEventTap` typing while capturing.

9. **Global Hook, Hotkey Interception & Text Injection (`EventTapManager.swift` + `TextInjector.swift`, mirroring `hook.rs` & `send.rs`):**
   - `CGEventTap` (`.defaultTap`) attached to main RunLoop in `.commonModes` listening to **`keyDown | keyUp | flagsChanged | leftMouseDown | rightMouseDown | otherMouseDown`**; uses non-blocking `lock.try()` (pass through on contention); immediately re-enables tap on `tapDisabledByTimeout` / `tapDisabledByUserInput`.
   - Self-injected events use a single reused `CGEventSource(stateID: .privateState)` tagged with `eventSourceUserData = 0x50334254` + `isSending` atomic guard and explicit clean `CGEventFlags` (so physical Shift/CapsLock never leaks onto injected events).
   - **Global Hotkey Interception inside `EventTapManager`:**
     - `.flagsChanged` tracks modifier-only `Ctrl+Shift` press+release (`ctrlShiftPending`, cancelled by any non-modifier `keyDown` or mouse click) to toggle `V`/`E`, update `MenuBarController` + `ConfigStore`, set `justToggled`, and show `OsdPanel` (`"Tiếng Việt"` / `"English"`).
     - `keyDown` matches configured custom `toggle` hotkey and `custom_hotkeys` (`HkKind::Cs` / `HkKind::Im`), returning `nil` (blocked), updating `EngineBridge` + `ConfigStore` + `MenuBarController` / open `SettingsWindowController`, and showing `OsdPanel` (`"Bảng mã: <name>"` / `"Kiểu gõ: <name>"`).
   - **Resets, Key State & Injection Matrix:**
     - Mouse-down events (`leftMouseDown`/`rightMouseDown`/`otherMouseDown`) and idle typing gaps > `5000 ms` call `engine.reset()`.
     - `Escape` (`kVK_Escape`), non-ASCII/navigation keys (Arrows, Home/End, PageUp/PageDown, Forward Delete, F-keys), and `Ctrl`/`Option`/`Cmd` shortcuts (respecting `justToggled` for `Ctrl`) call `engine.reset()` and pass through.
     - Orphan `keyUp` suppression for keys whose `keyDown` was blocked.
     - `Space`: calls `process(0x20)` when `viet_mode && macro_enabled && p3bt_engine_macro_count > 0` and `!ctrl && !option && !cmd` (if expanded, skips sending extra Space since `process(0x20)` appends `' '`); otherwise calls `softReset()` and passes Space through.
     - `Enter` / `Tab`: expands macros ONLY when `!shift && !ctrl && !option && !cmd`, and ALWAYS forwards/injects `Return` / `Tab` *after* replacement text; calls `reset()` when not expanding.
     - `Backspace` (`kVK_Delete` / `0x33`): calls `p3bt_engine_backspace`; blocks & injects replacement only when `processed && backspaces > 1` (matching `hook.rs:562`); otherwise passes single Backspace through (supporting post-Space soft-reset restore).
     - **Deletion & App-Quirk Matrix (`AppClassifier` + `TextInjector`):** Default is `kVK_Delete` (`0x33`) `keyDown`+`keyUp` pairs followed by chunked `CGEventKeyboardSetUnicodeString` (`keyDown`+`keyUp` pairs of `<= 20` UTF-16 code units; legacy charsets `!= 0 && != 1` convert UTF-8 via `p3bt_charset_from_utf8`, use `backspacesBytes` for 2-byte charsets `40..=43`, and map raw bytes `0..255` to `UInt16(byte)`). Browser address-bar autocomplete quirks (`com.google.Chrome`, `com.apple.Safari`, `org.mozilla.firefox`, `app.zen-browser.zen`) use the minimal macOS break-char quirk (`U+202F` + extra `kVK_Delete`) when needed, while terminals, IDEs, Office apps, and self `Gõ tắt` inputs strictly use plain `kVK_Delete`.

10. **OSD Toast (`OsdPanel.swift`, mirroring `osd.rs`):**
    - Lightweight non-activating floating `NSPanel` (~`1.5s` / `1500 ms` auto-close, deallocated when dismissed) showing `"Tiếng Việt"`, `"English"`, `"Bảng mã: <name>"`, or `"Kiểu gõ: <name>"`.

---

## Tech Stack

- **Core Engine (`phong-3-bao-tap-engine` v1.0.3+):**
  - Rust edition 2021, compiled as `staticlib` for `aarch64-apple-darwin` (`libphong_3_bao_tap_engine.a`) with `--config 'profile.release.opt-level="s"' --config 'profile.release.lto=true' --config 'profile.release.strip="debuginfo"'` (avoiding `[profile.release]` in `phong-3-bao-tap-engine/Cargo.toml` so `phong-3-bao-tap-windows` stays free of Cargo non-root profile warnings and `staticlib` retains exported C FFI symbols until final `strip -x` on the `.app` binary).
  - Exposed via C ABI (`src/ffi.rs`) + Clang header (`include/p3bt_engine.h`, `include/module.modulemap`).
- **macOS App (`phong-3-bao-tap-macos`):**
  - **Pure System Frameworks Only (Zero External Dependencies):** Swift 5.9+ (`arm64-apple-macos13.0`, `-Osize`), `AppKit` (no SwiftUI, no WebKit), `CoreGraphics`, `ApplicationServices`, `Carbon.HIToolbox`, `ServiceManagement`.
  - **Build & Installer:** Minimal SwiftPM (`Package.swift` with `CP3btEngine` C target, `P3BTMacCore` testable library target, thin `P3BTMac` executable target, and `P3BTMacTests` test target, linking `libphong_3_bao_tap_engine.a` via `linkerSettings`) + `scripts/package_dmg.sh` producing ad-hoc signed `Phong 3 Bao Tap.app` (`codesign --force --deep --sign -`) inside `Phong-3-Bao-Tap-macOS-arm64.dmg` (`hdiutil create` with `/Applications` symlink).
  - **CI/CD:** GitHub Actions `macos-latest` (Apple Silicon arm64 runner) job in `.github/workflows/build.yml` (`release` job updated to `needs: [windows, macos]`).

---

## Commands

### Engine Verification (Windows, Linux, or macOS)
```bash
cargo test --manifest-path phong-3-bao-tap-engine/Cargo.toml --all-targets
cargo clippy --manifest-path phong-3-bao-tap-engine/Cargo.toml --all-targets -- -D warnings
```

### macOS Apple Silicon Build, Test & DMG Packaging (Apple Silicon macOS / CI `macos-latest`)
```bash
# 1. Build smallest Rust static library for Apple Silicon (retaining C FFI symbols for static linking)
rustup target add aarch64-apple-darwin
cargo build --release --target aarch64-apple-darwin \
  --config 'profile.release.opt-level="s"' \
  --config 'profile.release.lto=true' \
  --config 'profile.release.strip="debuginfo"' \
  --manifest-path phong-3-bao-tap-engine/Cargo.toml

# 2. Run Swift unit tests (links libphong_3_bao_tap_engine.a into P3BTMacCore; no Accessibility UI required)
swift test --package-path phong-3-bao-tap-macos

# 3. Build size-optimized release binary
swift build -c release --arch arm64 --package-path phong-3-bao-tap-macos \
  -Xswiftc -Osize -Xlinker -dead_strip

# 4. Assemble .app, ad-hoc sign, and build drag-and-drop .dmg
./phong-3-bao-tap-macos/scripts/package_dmg.sh
codesign --verify --deep --strict "phong-3-bao-tap-macos/dist/Phong 3 Bao Tap.app"
```

---

## Project Structure

```text
SPEC.md                                  → This V1 specification
phong-3-bao-tap-engine/
  include/
    p3bt_engine.h                        → C header matching ffi.rs
    module.modulemap                     → Clang module map exposing CP3btEngine to Swift
  src/
    macro_table.rs                       → Ensure MacroTable::to_json() escapes \t, \r, and control chars < 0x20
    ffi.rs                               → Add p3bt_engine_macro_count, p3bt_engine_add_macro_validated,
                                           p3bt_engine_macros_json, p3bt_engine_import_evkey_bytes (dry-run/commit + stats),
                                           p3bt_engine_export_evkey_macros

phong-3-bao-tap-macos/
  Package.swift                          → SwiftPM manifest (CP3btEngine, P3BTMacCore lib, P3BTMac exe, P3BTMacTests)
  Resources/
    Info.plist                           → Bundle metadata (LSUIElement=true, arm64, version, copyright)
  Sources/
    P3BTMac/
      main.swift                         → Thin executable entry point calling P3BTMacCore.runApp()
    P3BTMacCore/
      App/
        AppRunner.swift                  → flock single-instance + DistributedNotificationCenter + NSApplication.shared run
        AppDelegate.swift                → Edit menu, lifecycle, zero-polling AX observers, Config-on-launch, lazy controllers
        EngineBridge.swift               → Thread-safe tryLock/lock wrapper + 16 KiB buffer + macro/charset FFI
        ConfigStore.swift                → Debounced atomic read/write of config.json & macros.txt + legacy migration
      Input/
        KeyCodeMap.swift                 → Canonical VK <-> macOS CGKeyCode + stack UniChar extraction
        EventTapManager.swift            → CGEventTap (.commonModes, key/flags/mouse), hotkeys, resets, SecureInput/VM bypass
        TextInjector.swift               → CGEventSource(.privateState) kVK_Delete + chunked Unicode / legacy raw-byte injection
        AppClassifier.swift              → Event-driven NSWorkspace frontmost bundle ID cache (self, VM/RDP, blacklist, quirks)
        HotkeyMatcher.swift              → Modifier-only (Ctrl+Shift) & chord hotkey state machine + capture mode
      UI/
        UiKitMac.swift                   → Pure AppKit compact stack/group/table/status helpers (isReleasedWhenClosed=false)
        MenuBarController.swift          → NSStatusBar V/E icon (menu=nil, left toggle, right menu, double-click Config)
        OsdPanel.swift                   → Non-activating NSPanel toast (1.5s auto-close & deallocate)
        SettingsWindowController.swift   → Compact vertical-stack AppKit Config window (released on close)
        MacrosWindowController.swift     → Compact AppKit Gõ tắt window (Vietnamese typing + EVKey import/export)
        BlacklistWindowController.swift  → Compact AppKit Loại trừ window + 1.5s CGWindowList cursor picker
        HotkeysWindowController.swift    → Compact AppKit Gán phím window + live capture
        AccessibilityPrompt.swift        → Native NSAlert guiding user to System Settings → Privacy & Security → Accessibility
  Tests/
    P3BTMacTests/
      ConfigStoreTests.swift
      HotkeyMatcherTests.swift
      KeyCodeMapTests.swift
      EngineBridgeTests.swift
      AppClassifierTests.swift
  scripts/
    package_dmg.sh                       → Builds .app bundle, strips binary, ad-hoc signs, creates .dmg with /Applications link

.github/workflows/
  build.yml                              → Add `macos` job on `macos-latest`; update `release` (`needs: [windows, macos]`) for `.dmg`
README.md                                → Document macOS Apple Silicon `.dmg` install, Accessibility setup, and build commands
```

---

## Code Style

### Rust FFI (`phong-3-bao-tap-engine/src/ffi.rs`)
- Every `unsafe extern "C"` function MUST document `# Safety`, validate null pointers before dereferencing, accept raw byte lengths (`*const u8, usize`) for binary/UTF-16 inputs (like EVKey files), and never panic across the FFI boundary.
- Free every Rust-allocated `*mut c_char` via `p3bt_engine_free_string`.

### Pure AppKit Swift (`phong-3-bao-tap-macos/Sources/P3BTMacCore`)
- **No SwiftUI, no polling timers, no per-keystroke heap allocations** on pass-through paths.
- **Release closed UI memory:** Every `NSWindowController` keeps `window.isReleasedWhenClosed = false` and clears `AppDelegate`'s controller reference (`= nil`) in `windowWillClose` so ARC frees controller + window + views safely with zero double-release risk.
- **Re-entrancy & Security:** Tag injected `CGEvent`s with `0x50334254` (`eventSourceUserData`) + `isSending` atomic guard; use non-blocking `tryLock()` in `CGEventTap`; bypass immediately without logging when `IsSecureEventInputEnabled()` is true or a VM/RDP app is frontmost.
- Example pre-allocated `EngineBridge` pattern:

```swift
public final class EngineBridge {
    private let lock = NSLock()
    private var handle: OpaquePointer?
    private var outBuffer = [UInt8](repeating: 0, count: 16_384)

    public init() {
        handle = p3bt_engine_new()
        if let handle {
            p3bt_engine_set_input_method(handle, 1) // SimpleTelex
            p3bt_engine_set_viet_mode(handle, 1)
            p3bt_engine_set_options(handle, 1, 1, 1, 0, 0) // auto_restore = 0 (Windows parity)
        }
    }

    deinit { if let handle { p3bt_engine_free(handle) } }

    public func tryProcess(ascii: UInt32) -> (locked: Bool, processed: Bool, backspaces: Int, backspacesBytes: Int, bytes: [UInt8]) {
        guard lock.try() else { return (false, false, 0, 0, []) }
        defer { lock.unlock() }
        guard let handle else { return (true, false, 0, 0, []) }

        var actualLen = 0
        var backs = 0
        var backsBytes = 0
        let ok = outBuffer.withUnsafeMutableBufferPointer { ptr in
            p3bt_engine_process(handle, ascii, ptr.baseAddress, ptr.count, &actualLen, &backs, &backsBytes)
        }
        guard ok != 0 else { return (true, false, 0, 0, []) }
        return (true, true, backs, backsBytes, Array(outBuffer[..<actualLen]))
    }
}
```

---

## Testing Strategy

1. **Rust Engine + FFI Unit Tests (`phong-3-bao-tap-engine`):**
   - Run locally on Windows and in CI on both `windows-latest` and `macos-latest`.
   - Cover `MacroTable::to_json()` escaping (`\t`, `\r`, control chars), `p3bt_engine_macro_count`, `p3bt_engine_add_macro_validated`, `p3bt_engine_macros_json`, `p3bt_engine_import_evkey_bytes` (UTF-8, UTF-16 LE/BE BOM, dry-run preview vs commit, empty-import rejection, stats), and `p3bt_engine_export_evkey_macros` including null-pointer guards.
2. **Swift Unit Tests (`swift test` on `macos-latest` / Apple Silicon Mac):**
   - `EngineBridgeTests`: links `libphong_3_bao_tap_engine.a`, verifies `auto_non_vn_restore == false`, Simple Telex default (`w → ư`, `ww → w`), Telex, VNI, backspace restore, soft-reset recovery, macro expansion, and legacy charset conversion (`TCVN3`, `VNI Windows`, `VNI Mac`).
   - `ConfigStoreTests`: verifies default config (`input_method = 1`, `output_charset = 1`, `viet_mode = true`), legacy `"macros"` / `"cs_hotkeys"` migration, unsupported `input_method` normalization, atomic save, and `macros.txt` round-trip.
   - `HotkeyMatcherTests`: verifies canonical VK mapping (`A = 0x41`, `0` sentinel), `.flagsChanged` `Ctrl+Shift` press+release toggle vs chord cancellation, and custom hotkey matching.
   - `KeyCodeMapTests` & `AppClassifierTests`: verifies macOS `CGKeyCode` mapping and VM/blacklist/quirk bundle ID matching.
3. **CI Footprint & Packaging Verification (`macos-latest`):**
   - Verify `.app` Mach-O architecture is `arm64` only, print binary size and `.dmg` size in CI logs, and verify `codesign --verify --deep --strict` passes.
4. **Manual Verification Checklist (on user's M-series Mac):**
   - Open `.dmg`, drag `Phong 3 Bao Tap.app` to `/Applications`, launch, grant Accessibility permission, verify `CGEventTap` activates without restart, Config opens on startup, and Activity Monitor shows ~0% idle CPU, 0% GPU, and minimal RAM (returning to baseline after closing Config).
   - Type Vietnamese in Safari/Chrome address bar, Notes, VS Code, and Terminal/iTerm2 (Simple Telex, Telex, VNI, Backspace, `Escape`/Arrow/mouse-click/5s resets, legacy charsets).
   - Verify `Ctrl+Shift` and menu bar left/right/double-click actions, 1.5s `Chọn bằng chuột (1.5s)` in `Loại trừ`, live Vietnamese typing + EVKey import/export in `Gõ tắt`, `Gán phím` capture, and Secure Input / VM pass-through.

---

## Boundaries

- **Always:**
  - Keep `phong-3-bao-tap-windows` behavior and tests completely untouched and passing.
  - Keep `phong-3-bao-tap-engine` pure Rust without platform-specific `#[cfg(target_os = "macos")]` hacks inside core typing logic.
  - Validate null pointers and buffer lengths on every C FFI call; free every Rust-allocated `*mut c_char` via `p3bt_engine_free_string`.
  - Release closed `NSWindowController` references (`isReleasedWhenClosed = false` + `= nil` on `windowWillClose`) and avoid background polling timers.
  - Keep the app 100% offline with zero network calls or analytics.
  - Tag all synthetic `CGEvent` injections with `0x50334254` and re-enable `CGEventTap` immediately on `tapDisabledByTimeout`.
- **Ask first:**
  - Adding any third-party SwiftPM dependencies (V1 allows zero external Swift packages).
  - Introducing SwiftUI, WebKit, background polling timers, or persistent helper daemons.
  - Changing the `config.json` schema in ways incompatible with Windows v4 fields.
- **Never:**
  - Log, store, or transmit keystrokes in password/Secure Input fields or VM/RDP applications.
  - Hardcode Intel (`x86_64`) assumptions or ship un-signed arm64 binaries (`codesign -` is mandatory on Apple Silicon).
  - Disable, relax, or delete existing Windows or engine tests.

---

## Success Criteria

- [ ] `cargo test --manifest-path phong-3-bao-tap-engine/Cargo.toml --all-targets` and `cargo clippy ... -- -D warnings` pass with 0 warnings on Windows and `macos-latest`.
- [ ] `cargo build --release --target aarch64-apple-darwin` (with size `--config` flags) produces a `debuginfo`-stripped `libphong_3_bao_tap_engine.a` for `arm64`, and `strip -x` strips local symbols on the linked `.app` binary.
- [ ] `swift test --package-path phong-3-bao-tap-macos` passes all unit tests on `macos-latest`.
- [ ] `package_dmg.sh` outputs an `arm64`-only `Phong 3 Bao Tap.app` inside `Phong-3-Bao-Tap-macOS-arm64.dmg` passing `codesign --verify --deep --strict`.
- [ ] GitHub Actions `build.yml` builds and uploads the macOS `.dmg` alongside `phong-3-bao-tap.exe` in `release`.
- [ ] Manual check on an M-series Mac confirms ~0% idle CPU, 0% idle GPU, low RAM (with UI memory freed on close), and 1-to-1 Windows v4 feature parity.

---

## Out of Scope (Deferred to V2)

- **Intel (`x86_64`) / Universal Binary support:** Deferred — user requested M-series (`arm64`) only.
- **`InputMethodKit` (`IMKInputController`) backend:** Deferred — `CGEventTap` provides broader compatibility across terminals/browsers/Electron for V1.
- **Apple Developer ID signing & Apple Notarization:** Deferred — requires paid Apple Developer Program credentials; V1 uses ad-hoc signing (`codesign --sign -`) inside a direct-download `.dmg` (first-time Gatekeeper open uses right-click → Open or `xattr -cr`, documented in `README.md`).
- **Homebrew Cask formula:** Deferred until public notarized releases exist.

---

## Open Questions

*None — all scope, hotkey, installer, build layout, Windows-parity, and resource-footprint decisions are resolved.*
