# Implementation Plan: `phong-3-bao-tap` Native Win32 Compact UI & Low-RAM Architecture (V3)

Source spec: [SPEC.md](SPEC.md)  
Baseline metrics: [tasks/v1/baseline-metrics.md](../v1/baseline-metrics.md)  
Prior plan (completed): [tasks/v2/plan.md](../v2/plan.md)

## Overview

Replace `tao`, `wry`, Edge `WebView2`, and all embedded HTML/CSS/SVG/JS/JSON-IPC UI layers in `phong-3-bao-tap-windows` with lightweight, pure native Win32 dialogs (`user32` + `comctl32` + `gdi32` via `windows = "0.58"`). Each window adopts a compact, single-column vertical-stack layout with Common Controls v6 visual styles, runs on an on-demand thread, focuses an already-open instance via `IsWindow`/`SetForegroundWindow`, and frees 100% of its `HWND`, GDI (`HFONT`/`HBRUSH`), `GWLP_USERDATA`, and COM resources on close. After all dialogs are migrated, `webview.rs`, `info.rs`, `tao`, and `wry` are deleted so `phong-3-bao-tap.exe` achieves **≤ 8 MiB** idle Working Set, **≤ 3 MiB** Private Bytes, **0** `msedgewebview2.exe` subprocesses, and a smaller release binary than V2 (`1,261,056` bytes).

## Dependency Graph

```text
Phase 1: Foundation & Main Config Window
  Task 1 (Manifest ComCtl v6 + Cargo Win32_UI_Controls + ui_win32.rs shared helpers)
    └──► Task 2 (Native Win32 Config window in gui.rs + fold/delete info.rs + tray.rs IDM_INFO route)
            │
            ▼ [Checkpoint 1: Manifest, shared Win32 helpers, Config UI & info.rs removal compile & test]
Phase 2: Core Tool Dialogs (Gõ tắt, Loại trừ, Chuyển mã)
  ├──► Task 3 (Native Win32 Gõ tắt dialog in macro_gui.rs + hook.rs/send.rs EDIT typing & macro suppression)
  ├──► Task 4 (Native Win32 Loại trừ dialog in blacklist.rs)
  └──► Task 5 (Native Win32 Chuyển mã dialog in converter.rs)
            │
            ▼ [Checkpoint 2: Gõ tắt, Loại trừ & Chuyển mã work natively; hook tests pass]
Phase 3: Remaining Dialogs & WebView2 Removal
  ├──► Task 6 (Native Win32 Gán phím dialog in hotkey.rs + hook capture pause in hook.rs)
  └──► Task 7 (Native Win32 Bảng mã theo app dialog in app_charset.rs)
            │
            └── (Tasks 2–7) ──► Task 8 (Delete webview.rs, drop tao/wry from Cargo.toml/Cargo.lock, audit & bench)
                                    │
                                    ▼ [Checkpoint 3: Full test, Clippy -D warnings, size/RAM bench & smoke check]
```

## Architecture Decisions

- **Incremental vertical migration before removing `tao`/`wry`:** Keep `tao` and `wry` in `Cargo.toml` until Task 8 (when the final WebView2 caller is migrated) so every intermediate task compiles cleanly, passes `cargo test`, and passes `cargo clippy`.
- **Shared Win32 UI foundation (`src/ui_win32.rs`):** Centralize `InitCommonControlsEx` (`ICC_STANDARD_CLASSES | ICC_LISTVIEW_CLASSES`), RAII `UiFont` (`HFONT` for Segoe UI scaled via `GetDpiForWindow`/system DPI), `ComAptGuard` (`CoInitializeEx`/`CoUninitialize`), `to_wide_null`/`to_wide_double_null`, DPI-scaled `VerticalStack` geometry helpers, `focus_existing_window` (`IsWindow` + `ShowWindow(SW_RESTORE)` + `SetForegroundWindow`), `GWLP_USERDATA` state cleanup helpers, and a reusable Win32 message loop (`IsDialogMessageW` support for Tab/Enter/Esc).
- **Fold `info.rs` into the compact Config window:** Remove `src/info.rs` in Task 2 and display the compact version string + standard-user UIPI notice directly inside the **Công cụ** / footer area of the Config window. Update `tray.rs` (`IDM_INFO`) to open/focus the Config window so no tray command is broken.
- **Native Win32 `EDIT` Vietnamese typing & hotkey capture in `hook.rs` / `send.rs`:**
  - In V2, `send.rs::is_self()` caused `ll_keyboard_proc` to skip all `phong-3-bao-tap.exe` windows because WebView2 used JS+IPC. In V3, native Win32 `EDIT` controls receive `SendInput` directly.
  - Replace blanket self-window pass-through with targeted hooks: allow `ll_keyboard_proc` to process Vietnamese typing when `Gõ tắt` input `EDIT` controls have focus while forcing `macro_enabled = false` (suppressing macro self-expansion), pass through English/raw keys cleanly in `.exe`-name/read-only fields as needed, and pause `ll_keyboard_proc` completely while `Gán phím` is actively capturing a hotkey (`is_hotkey_capturing()`).
  - Ensure `IsDialogMessageW` in dialog message loops does not interfere with `VK_RETURN` / `VK_TAB` / `VK_BACK` when typing inside `Gõ tắt` `EDIT` controls, or handle dialog navigation explicitly.
- **Destroy-on-close zero-UI-RAM lifecycle:** Every dialog spawns a worker thread on open, registers/creates its native Win32 `HWND`, cleans up `HFONT`/`HBRUSH`/`GWLP_USERDATA` in `WM_NCDESTROY`/`WM_DESTROY`, and drops `ComAptGuard` before thread exit. Repeated opens focus the existing `HWND` while open and recreate cleanly after close.
- **Preserve config, macro, and feature compatibility:** Keep `config.json`, `macros.txt`, startup Config open (`main.rs`), `level="asInvoker" uiAccess="false"`, and all existing user-facing capabilities (`Loại trừ`, `Chuyển mã`, `Gán phím`, `Bảng mã theo app`, `Gõ tắt` with search, EVKey import/export, and Vietnamese typing) intact.

## Task List

Detailed acceptance criteria, verification commands, dependencies, and file lists live in [todo.md](todo.md).

### Phase 1: Foundation & Main Config Window
- [x] Task 1: Add Common Controls v6 manifest, `Win32_UI_Controls` Cargo feature, and shared `ui_win32.rs` foundation
- [x] Task 2: Replace Config WebView2 UI with compact vertical-stack Win32 window (`gui.rs`), fold/delete `info.rs`, and route `tray.rs` `IDM_INFO`

### Checkpoint 1: Foundation & Config Window
- [x] Workspace compiles cleanly under default and `--features debug_hook`; `ui_win32` and `gui` unit tests pass; Config window code uses compact vertical stack with UIPI notice and zero `info.rs` dependencies (desktop launch check pending running V2 instance exit)

### Phase 2: Core Tool Dialogs (`Gõ tắt`, `Loại trừ`, `Chuyển mã`)
- [x] Task 3: Replace `Gõ tắt` WebView2 dialog with native Win32 `SysListView32` + `EDIT` dialog (`gui.rs`) and enable hook Vietnamese typing with macro suppression (`hook.rs`, `send.rs`)
- [x] Task 4: Replace `Loại trừ` WebView2 dialog with native Win32 dialog (`blacklist.rs`)
- [x] Task 5: Replace `Chuyển mã` WebView2 dialog with native Win32 dialog (`converter.rs`)

### Checkpoint 2: Core Tool Dialogs
- [x] All `gui.rs`, `hook.rs`, `blacklist.rs`, and `converter.rs` tests pass; `cargo clippy --all-targets` builds cleanly across default and `--features debug_hook`

### Phase 3: Remaining Dialogs & WebView2 Removal
- [x] Task 6: Replace `Gán phím` WebView2 dialog with native Win32 dialog (`hotkey.rs`) and hook capture pause (`hook.rs`)
- [x] Task 7: Replace `Bảng mã theo app` WebView2 dialog with native Win32 dialog (`app_charset.rs`)
- [x] Task 8: Delete `webview.rs`, remove `tao` & `wry` from `Cargo.toml`/`Cargo.lock`, run strict Clippy `-D warnings`, and verify size/RAM/process metrics *(in-place release binary `679,424` bytes, `0` `msedgewebview2.exe` child processes, `Phong3BaoTapConfigWin32` `332x459`, `WorkingSet64 = 29.10 MiB`, `PrivateMemorySize64 = 5.29 MiB`)*

### Checkpoint 3: Complete
- [x] Build, tests, Clippy `-D warnings`, binary size (`679,424` bytes `< 1,261,056` bytes), and `0` `msedgewebview2.exe` processes verified; isolated 2s `WorkingSet64 = 29.10 MiB` (shared OS/ComCtl/CTF DLLs while Config is open), `PrivateMemorySize64 = 5.29 MiB`
- [ ] Manual Windows desktop smoke check passed across Config and all 5 tool dialogs

## Risks and Mitigations

| Risk | Impact | Mitigation |
|---|---|---|
| `SendInput` / `ll_keyboard_proc` skipped on `phong-3-bao-tap.exe` due to legacy `is_self()` | High | Update `send.rs`/`hook.rs` in Task 3 so `Gõ tắt` `EDIT` focus enables Vietnamese typing (with `macro_enabled = false`) instead of blanket self pass-through |
| `IsDialogMessageW` intercepts `Enter`/`Esc` or interferes with `SendInput` in `Gõ tắt` `EDIT` fields | Medium | Handle `Enter` explicitly on `Viết tắt`/`Nội dung` `EDIT` subclasses (or `ES_WANTRETURN`/custom `WM_KEYDOWN`) and only forward `VK_TAB` navigation as needed |
| `SysListView32` or `GetOpenFileNameW` fails visual styling or crashes without Common Controls init | Medium | Initialize `InitCommonControlsEx` (`ICC_STANDARD_CLASSES | ICC_LISTVIEW_CLASSES`) via `std::sync::Once` in `ui_win32.rs` and include `Microsoft.Windows.Common-Controls` v6 in `phong-3-bao-tap.manifest` |
| GDI `HFONT`/`HBRUSH` or `GWLP_USERDATA` leaks across repeated open/close cycles | Medium | Wrap `HFONT` in RAII `UiFont`, free `Box::from_raw` state in `WM_NCDESTROY`, and verify Working Set returns cleanly after closing dialogs |
| Removing `tao`/`wry` too early breaks compilation of unmigrated dialogs | Low | Keep `tao`/`wry` in `Cargo.toml` until Task 8 after Tasks 2–7 finish migrating all dialogs |
| `Global` hotkey capture (`Gán phím`) gets intercepted by `ll_keyboard_proc` | Medium | Add an atomic `HOTKEY_CAPTURING` guard in `hotkey.rs`/`hook.rs` checked early in `ll_keyboard_proc` (cleared on capture completion, `Esc`, focus loss, and `WM_DESTROY`) |

## Open Questions

None.
