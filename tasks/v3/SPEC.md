# Spec: `phong-3-bao-tap` Native Win32 Compact UI & Low-RAM Architecture (V3)

- **Author:** Daniel Nguyen
- **Date:** 2026-12-05
- **Depends on:** [tasks/v2/SPEC.md](../v2/SPEC.md) (Batches 1–3: Rebrand, Hardening & Zero-Warning Clippy)
- **Status:** proposed

---

## Objective

Eliminate `tao`, `wry`, Edge `WebView2`, and all embedded HTML/CSS/SVG/JS/IPC scaffolding from `phong-3-bao-tap-windows`, replacing them with a minimal, pure native Win32 GUI (`user32` + `comctl32` + `gdi32` via `windows = "0.58"`) so `phong-3-bao-tap.exe` achieves minimum RAM/CPU/GPU usage (**≤ 8 MiB** idle Working Set, **≤ 3 MiB** Private Bytes, **0** `msedgewebview2.exe` subprocesses, **~0%** GPU/idle CPU) and a **compact, vertically stacked** UI with zero wasted whitespace and no decorative clutter.

Existing startup, window lifecycle, and user-facing features are preserved for now (opens Config on launch; UI runs on spawned threads and destroys window/GDI resources on close for 0 UI RAM when hidden; pruning unused functions is deferred to a later task).

---

## UI Redesign Principles (Config & Tool Dialogs)

- **Compact Vertical Stack:** Replace the wide 2-column `560×380` Config layout with a single-column vertical stack of native Win32 `GROUPBOX` sections tightly fitted to their contents, preserving clean uniform margins/padding with zero dead whitespace.
- **Remove Decorative Clutter:** Drop the `P3` logo badge banner, inline SVG button icons, CSS shadows/cards, and the separate `info.rs` WebView2 window (fold version + standard-user UIPI notice into a compact text/about control).
- **Main Config Window Stack (top to bottom):**
  1. **Bảng mã & Kiểu gõ:** Compact aligned `Bảng mã` and `Kiểu gõ` `COMBOBOX` rows.
  2. **Tùy chọn:** All 6 checkboxes stacked vertically on single lines (fixing multi-line wrapping such as `Khởi động cùng Windows`, with no trailing empty space).
  3. **Công cụ:** Compact plain native `BUTTON` controls (`Loại trừ`, `Chuyển mã`, `Gán phím`, `Bảng mã theo app`, `Gõ tắt`) + compact version / standard-user UIPI notice.
  4. **Hành động:** Compact bottom row with `Đóng` and `Thoát`.
- **Tool Windows:** `Loại trừ`, `Chuyển mã`, `Gán phím`, `Bảng mã theo app`, and `Gõ tắt` become lightweight native Win32 dialogs using the same compact vertical-stack style, spawned on demand and destroyed on close.

---

## Tech Stack

- **Language:** Rust (edition 2021)
- **Removed Crates:** `tao = "0.35.0"`, `wry = "0.55.0"`
- **Retained Crates:** `phong-3-bao-tap-engine`, `serde = "1"`, `serde_json = "1"` (config persistence only), `windows = "0.58"` (`Win32_Foundation`, `Win32_UI_WindowsAndMessaging`, `Win32_UI_Input_KeyboardAndMouse`, `Win32_UI_Shell`, `Win32_UI_Controls`, `Win32_UI_Controls_Dialogs`, `Win32_System_LibraryLoader`, `Win32_System_Threading`, `Win32_System_Console`, `Win32_Storage_FileSystem`, `Win32_System_DataExchange`, `Win32_System_Memory`, `Win32_Graphics_Gdi`), `embed-resource = "3"`.
- **Manifest (`phong-3-bao-tap.manifest`):** Keep `level="asInvoker" uiAccess="false"`; add `Microsoft.Windows.Common-Controls` (`version="6.0.0.0"`) for native Windows 10/11 visual styles.

---

## Commands

```powershell
cargo test --manifest-path phong-3-bao-tap-engine\Cargo.toml
cargo test --manifest-path phong-3-bao-tap-windows\Cargo.toml
cargo test --manifest-path phong-3-bao-tap-windows\Cargo.toml --features debug_hook
cargo clippy --manifest-path phong-3-bao-tap-windows\Cargo.toml --all-targets -- -D warnings
cargo clippy --manifest-path phong-3-bao-tap-windows\Cargo.toml --all-targets --features debug_hook -- -D warnings
cargo build --release --manifest-path phong-3-bao-tap-windows\Cargo.toml
```

---

## Project Structure & Changes

- `phong-3-bao-tap-windows/Cargo.toml` — Remove `tao` and `wry`.
- `phong-3-bao-tap-windows/phong-3-bao-tap.manifest` — Add `Microsoft.Windows.Common-Controls` v6 dependency; keep `asInvoker`.
- `phong-3-bao-tap-windows/src/webview.rs` — **Delete.**
- `phong-3-bao-tap-windows/src/info.rs` — **Delete** (version + standard-user UIPI notice folded into the Config window).
- `phong-3-bao-tap-windows/src/ui_win32.rs` *(new)* — Shared Win32 helpers: `InitCommonControlsEx`, Segoe UI `HFONT` RAII wrapper, `to_wide_null`/`to_wide_double_null`, `ComAptGuard`, DPI-scaled vertical-stack layout helpers, `IsWindow`/`SetForegroundWindow` single-instance guard (`spawn_singleton_window`), `set_status_text`/`handle_ctlcolor_status`, 2-column `SysListView32` helpers, `populate_combo`, and `start_cursor_exe_pick`/`WM_APP` payload helpers.
- `phong-3-bao-tap-windows/src/gui.rs` — Native Win32 **compact vertical-stacked Config window** (**Bảng mã & Kiểu gõ** box, **Tùy chọn** box, **Công cụ** box + compact version/UIPI notice, and **Đóng / Thoát** action row; no `P3` badge header, no SVG icons, no wasted whitespace). Keep opening Config window on startup (`main.rs`) and destroying window + GDI handles on close.
- `phong-3-bao-tap-windows/src/macro_gui.rs` *(new)* — Native Win32 **`Gõ tắt` dialog** (search `EDIT`, `SysListView32` macro list, Viết tắt/Nội dung `EDIT` + Thêm/Xóa, same-thread modal `GetOpenFileNameW`/`GetSaveFileNameW`/`MessageBoxW` EVKey import/export with `OFN_NOCHANGEDIR`, 4 MiB import size cap, and `hwndOwner`).
- `phong-3-bao-tap-windows/src/blacklist.rs`, `converter.rs`, `hotkey.rs`, `app_charset.rs` — Replace WebView2 HTML/JS/IPC dialogs with lightweight native Win32 dialogs (`user32` + `comctl32`) using compact vertical-stacked boxes and destroy-on-close lifecycle (keeping all existing functions intact; removing unused features is deferred).
- `phong-3-bao-tap-windows/src/tray.rs` — Route tray menu items to open/focus the native Win32 Config window or corresponding tool dialog (and fold `IDM_INFO` into Config / compact notice if kept in menu, or keep tray menu functioning cleanly without `info.rs`).
- `phong-3-bao-tap-windows/src/hook.rs` & `send.rs` — Allow native Win32 `EDIT` controls inside `Gõ tắt` to receive Vietnamese typing via the global hook (suppressing macro self-expansion while `Gõ tắt` input has focus, and pausing during hotkey capture).

---

## Code Style

- Tightly scoped `unsafe` with `// SAFETY:` comments around Win32 APIs.
- Clean up all Win32 GDI handles (`HFONT`, `HBRUSH`), COM apartments (`ComAptGuard`), and `GWLP_USERDATA` on `WM_DESTROY` / `Drop` so closing any UI window frees 100% of its UI memory.
- Zero embedded HTML/CSS/SVG/JS strings and zero `serde_json` UI IPC round-trips.

---

## Testing Strategy

1. Unit tests for macro search filtering, UIPI notice string in `gui.rs`, and domain helpers across `blacklist.rs`, `converter.rs`, `hotkey.rs`, `app_charset.rs`.
2. `cargo test` and `cargo clippy --all-targets -- -D warnings` pass on both crates (default and `--features debug_hook`).
3. Measure release `phong-3-bao-tap.exe` binary size, idle `WorkingSet64` (2s after launch, isolated `APPDATA`), `PrivateMemorySize64`, Working Set after closing Config, and verify `0` `msedgewebview2.exe` processes against [tasks/v1/baseline-metrics.md](../v1/baseline-metrics.md).
4. Manual smoke check across the Config window (compact vertical stack, no wrapping/wasted whitespace), all tool dialogs (`Loại trừ`, `Chuyển mã`, `Gán phím`, `Bảng mã theo app`, `Gõ tắt` with Vietnamese typing, search, EVKey import/export), hotkey capture, and repeated open/close cycles.

---

## Boundaries

- **Always:** Preserve `config.json`/`macros.txt` compatibility, existing startup behavior (opens Config on launch), destroy-on-close UI lifecycle, all existing user-facing features (deferring unused-function removal to a later task), `level="asInvoker" uiAccess="false"`, 100% offline execution, and zero Clippy warnings.
- **Ask first:** Adding any new crate dependencies; removing any user-facing feature.
- **Never:** Reintroduce WebView2 (`tao`/`wry`), decorative HTML/SVG bloat, UAC/`runas`/`Win32_Security`, or default-build keystroke logging.

---

## Success Criteria

- [ ] `tao`, `wry`, `webview.rs`, and `info.rs` completely removed; **0** `msedgewebview2.exe` processes spawned.
- [ ] Compact, single-column vertical-stacked native Win32 Config window + lightweight native Win32 tool dialogs (`Loại trừ`, `Chuyển mã`, `Gán phím`, `Bảng mã theo app`, `Gõ tắt`) functional with Common Controls v6, preserving margins/padding with zero wasted whitespace.
- [ ] Idle `WorkingSet64` **≤ 8 MiB** and `PrivateMemorySize64` **≤ 3 MiB**; release `phong-3-bao-tap.exe` smaller than `1,261,056` bytes.
- [ ] All tests and `cargo clippy --all-targets -- -D warnings` pass.
