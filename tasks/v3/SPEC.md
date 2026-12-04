# Spec: `phong-3-bao-tap` Native Win32 Consolidated UI & Low-RAM Architecture (V3 — Deferred)

- **Author:** Daniel Nguyen
- **Date:** 2026-12-04
- **Depends on:** [tasks/v2/SPEC.md](../v2/SPEC.md) (Batches 1–3: Rebrand, Hardening & Zero-Warning Clippy)
- **Status:** deferred *(not urgent — saved for later)*

---

## Objective

Eliminate `tao`, `wry`, Edge `WebView2`, and all embedded HTML/CSS/JS/IPC scaffolding from `phong-3-bao-tap-windows`, replacing them with a minimal, pure native Win32 GUI (`user32` + `comctl32` + `gdi32`) so `phong-3-bao-tap.exe` achieves EVKey-level memory efficiency (**≤ 8 MiB** idle Working Set, **≤ 3 MiB** Private Bytes, **0** `msedgewebview2.exe` subprocesses) and a simpler consolidated UI while keeping exact existing user behavior (opens Config on launch, Vietnamese typing inside `Gõ tắt`, UIPI notice inside the `Chung` tab).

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
- `phong-3-bao-tap-windows/src/info.rs` — **Delete** (version + standard-user UIPI notice folded into Config `Chung` tab).
- `phong-3-bao-tap-windows/src/ui_win32.rs` *(new)* — Shared Win32 helpers: `InitCommonControlsEx`, Segoe UI `HFONT` RAII wrapper, `to_wide_null`/`to_wide_double_null`, `ComAptGuard`, DPI-scaled layout helpers, and `IsWindow`/`SetForegroundWindow` single-instance guard.
- `phong-3-bao-tap-windows/src/gui.rs` — Native Win32 **tabbed Config window** (`SysTabControl32`: **Chung** [including version & UIPI notice], **Chuyển mã**, **Loại trừ**, **Bảng mã app**, **Phím tắt**) + native Win32 **`Gõ tắt` dialog** (search `EDIT`, `SysListView32` macro list, Viết tắt/Nội dung `EDIT` + Thêm/Xóa, `GetOpenFileNameW`/`GetSaveFileNameW` EVKey import/export with `OFN_NOCHANGEDIR` and modal owner `HWND`). Keep opening Config window on startup (`main.rs`).
- `phong-3-bao-tap-windows/src/blacklist.rs`, `converter.rs`, `hotkey.rs`, `app_charset.rs` — Remove WebView2 HTML/JS/IPC functions; expose clean domain APIs to `gui.rs`.
- `phong-3-bao-tap-windows/src/tray.rs` — Route tray menu items to open/focus the Config window at the corresponding tab (or `Gõ tắt` dialog).
- `phong-3-bao-tap-windows/src/hook.rs` & `send.rs` — Allow native Win32 `EDIT` controls inside `Gõ tắt` to receive Vietnamese typing via the global hook (suppressing macro self-expansion while `Gõ tắt` input has focus, and pausing during hotkey capture).

---

## Code Style

- Tightly scoped `unsafe` with `// SAFETY:` comments around Win32 APIs.
- Clean up all Win32 GDI handles (`HFONT`, `HBRUSH`), COM apartments (`ComAptGuard`), and `GWLP_USERDATA` on `WM_DESTROY` / `Drop`.
- Zero embedded HTML/CSS/JS strings and zero `serde_json` UI IPC round-trips.

---

## Testing Strategy

1. Unit tests for macro search filtering, tray `IDM_*` → tab index mapping, and UIPI notice string in `gui.rs`.
2. `cargo test` and `cargo clippy --all-targets -- -D warnings` pass on both crates (default and `--features debug_hook`).
3. Measure release `phong-3-bao-tap.exe` binary size, idle `WorkingSet64` (2s after launch, isolated `APPDATA`), `PrivateMemorySize64`, and verify `0` `msedgewebview2.exe` processes against [tasks/v1/baseline-metrics.md](../v1/baseline-metrics.md).
4. Manual smoke check across all 5 Config tabs, `Gõ tắt` dialog (Vietnamese typing, search, EVKey import/export), hotkey capture, and repeated open/close cycles.

---

## Boundaries

- **Always:** Preserve `config.json`/`macros.txt` compatibility, existing user-facing behavior, `level="asInvoker" uiAccess="false"`, 100% offline execution, and zero Clippy warnings.
- **Ask first:** Adding any new crate dependencies; removing any user-facing feature rather than consolidating it.
- **Never:** Reintroduce WebView2 (`tao`/`wry`), UAC/`runas`/`Win32_Security`, or default-build keystroke logging.

---

## Success Criteria

- [ ] `tao`, `wry`, `webview.rs`, and `info.rs` completely removed; **0** `msedgewebview2.exe` processes spawned.
- [ ] 1 compact native Win32 tabbed Config window + 1 `Gõ tắt` dialog functional with Common Controls v6.
- [ ] Idle `WorkingSet64` **≤ 8 MiB** and `PrivateMemorySize64` **≤ 3 MiB**; release `phong-3-bao-tap.exe` smaller than `1,261,056` bytes.
- [ ] All tests and `cargo clippy --all-targets -- -D warnings` pass.
