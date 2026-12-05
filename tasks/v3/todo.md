# Task List: `phong-3-bao-tap` Native Win32 Compact UI & Low-RAM Architecture (V3)

Source spec: [SPEC.md](SPEC.md) | Plan: [plan.md](plan.md)

---

## Phase 1: Foundation & Main Config Window

### Task 1: Add Common Controls v6 Manifest, `Win32_UI_Controls`, and `ui_win32.rs` Foundation
**Description:** Add the `Microsoft.Windows.Common-Controls` (`version="6.0.0.0"`) `<dependency>` block to `phong-3-bao-tap-windows/phong-3-bao-tap.manifest` while preserving `level="asInvoker" uiAccess="false"`, add `"Win32_UI_Controls"` to `windows.features` in `phong-3-bao-tap-windows/Cargo.toml` (retaining `tao`/`wry` temporarily until Task 8), and create `phong-3-bao-tap-windows/src/ui_win32.rs` (wired in `src/main.rs`) containing shared Win32 helpers: `init_common_controls()` (`InitCommonControlsEx`), `UiFont` RAII wrapper for Segoe UI (`HFONT`), `ComAptGuard` / `init_com_apartment()`, `to_wide_null` / `to_wide_double_null`, DPI-scaled `VerticalStack` layout helpers, `focus_existing_window` (`IsWindow` + `ShowWindow(SW_RESTORE)` + `SetForegroundWindow`), window class/HWND creation + message-pump helpers with `GWLP_USERDATA` cleanup on `WM_NCDESTROY`, and unit tests for wide strings, DPI scaling, and vertical-stack layout math.
**Acceptance criteria:**
- [x] `phong-3-bao-tap.manifest` declares `Microsoft.Windows.Common-Controls` `6.0.0.0` and keeps `level="asInvoker" uiAccess="false"`.
- [x] `src/ui_win32.rs` provides `InitCommonControlsEx`, RAII `UiFont`, `ComAptGuard`, `to_wide_null`/`to_wide_double_null`, DPI-scaled vertical-stack layout helpers, and `IsWindow`/`SetForegroundWindow` focus guard with unit tests.
- [x] Every `unsafe` block in `ui_win32.rs` has a `// SAFETY:` comment and frees GDI/`GWLP_USERDATA` handles cleanly.
**Verification:**
- [x] Tests pass: `cargo test --manifest-path phong-3-bao-tap-windows\Cargo.toml`
- [x] Clippy passes: `cargo clippy --manifest-path phong-3-bao-tap-windows\Cargo.toml --all-targets -- -D warnings`
- [x] Feature build succeeds: `cargo check --manifest-path phong-3-bao-tap-windows\Cargo.toml --features debug_hook`
**Dependencies:** None
**Files likely touched:**
- `phong-3-bao-tap-windows/Cargo.toml`
- `phong-3-bao-tap-windows/phong-3-bao-tap.manifest`
- `phong-3-bao-tap-windows/src/ui_win32.rs` *(new)*
- `phong-3-bao-tap-windows/src/main.rs` (`mod ui_win32;`)
**Estimated scope:** M (4 files)

### Task 2: Replace Config WebView2 Window (`gui.rs`) & Fold/Delete `info.rs`
**Description:** Rewrite the Config window in `phong-3-bao-tap-windows/src/gui.rs` using `ui_win32` native Win32 controls in a compact, single-column vertical stack (`GROUPBOX` **Bảng mã & Kiểu gõ** with aligned `COMBOBOX` rows; `GROUPBOX` **Tùy chọn** with 6 single-line `BS_AUTOCHECKBOX` checkboxes; `GROUPBOX` **Công cụ** with plain native `BUTTON` controls for `Loại trừ`, `Chuyển mã`, `Gán phím`, `Bảng mã theo app`, `Gõ tắt` plus compact version + standard-user UIPI notice text; bottom `Đóng` / `Thoát` button row) with destroy-on-close cleanup and `focus_existing_window` re-focusing. Delete `phong-3-bao-tap-windows/src/info.rs` (moving the UIPI notice constant & unit test into `gui.rs`), remove `mod info;` from `main.rs`, route `tray.rs` `IDM_INFO` cleanly to open/focus Config (or display the notice), and update `gui.rs` Config charset unit tests to test native view state without HTML.
**Acceptance criteria:**
- [x] Config window renders as a single-column vertical stack of native Win32 `GROUPBOX` sections with zero HTML/CSS/SVG/WebView2 calls, preserving startup open (`main.rs`), auto-start registry behavior, and destroy-on-close lifecycle.
- [x] `src/info.rs` is deleted, `tray.rs` handles all menu commands cleanly without `info.rs`, and `gui.rs` unit tests verify both `CS_IDS`/`CS_NAMES` (`VNU=25`, `VNI Windows=40`, `VNI Mac=43`) and the standard-user UIPI notice string.
- [x] Re-invoking `open_config_window()` while Config is open focuses the existing `HWND` instead of spawning a second window or failing silently.
**Verification:**
- [x] Tests pass: `cargo test --manifest-path phong-3-bao-tap-windows\Cargo.toml`
- [x] Clippy passes: `cargo clippy --manifest-path phong-3-bao-tap-windows\Cargo.toml --all-targets -- -D warnings`
**Dependencies:** Task 1
**Files likely touched:**
- `phong-3-bao-tap-windows/src/gui.rs`
- `phong-3-bao-tap-windows/src/info.rs` *(delete)*
- `phong-3-bao-tap-windows/src/tray.rs`
- `phong-3-bao-tap-windows/src/main.rs`
**Estimated scope:** M (4 files)

### Checkpoint 1: Foundation & Main Config Window
- [x] `cargo test --manifest-path phong-3-bao-tap-windows\Cargo.toml` passes (default and `--features debug_hook`)
- [x] `cargo clippy --manifest-path phong-3-bao-tap-windows\Cargo.toml --all-targets -- -D warnings` passes with 0 warnings
- [ ] App launches directly into the native Win32 compact Config window with 0 `msedgewebview2.exe` processes when only Config is open *(pending user closing running V2 `phong-3-bao-tap.exe` to build/launch release)*

---

## Phase 2: Core Tool Dialogs (`Gõ tắt`, `Loại trừ`, `Chuyển mã`)

### Task 3: Native Win32 `Gõ tắt` Dialog (`macro_gui.rs`) & Hook Vietnamese Typing (`hook.rs`, `send.rs`)
**Description:** Replace the WebView2 `Gõ tắt` window (now split into `phong-3-bao-tap-windows/src/macro_gui.rs`) with a compact vertical-stacked native Win32 dialog containing: usage hint `STATIC`, `Viết tắt` & `Nội dung thay thế` `EDIT` inputs + `Thêm` button, search `EDIT` filter, `SysListView32` report-mode macro list (`Viết tắt` / `Nội dung`) with `Xóa mục chọn` button, status `STATIC`, and `Nhập EVKey...` / `Xuất EVKey...` / `Đóng` buttons (`GetOpenFileNameW` / `GetSaveFileNameW` with `OFN_NOCHANGEDIR` and same-thread modal owner `HWND`). Update `hook.rs` and `send.rs` so native Win32 `EDIT` controls inside `Gõ tắt` receive Vietnamese typing via the global keyboard hook while suppressing macro self-expansion (`macro_enabled` forced off while `Gõ tắt` input has focus). Add unit tests for macro search filtering and hook `Gõ tắt` focus suppression.
**Acceptance criteria:**
- [x] `gui.rs` contains zero HTML/JS/WebView2 code; `Gõ tắt` supports add, delete, live search filtering, EVKey import (with confirmation & backup), EVKey export, and destroy-on-close cleanup.
- [x] Global hook (`hook.rs` / `send.rs`) allows Vietnamese typing into `Gõ tắt` native `EDIT` controls without triggering macro self-expansion, while leaving global `macro_enabled` unchanged for external apps.
- [x] Unit tests cover macro search filtering, `Gõ tắt` hook macro-suppression logic, EVKey import/export prep, validation, and modal lifetime guard.
**Verification:**
- [x] Tests pass: `cargo test --manifest-path phong-3-bao-tap-windows\Cargo.toml`
- [x] Tests pass (`debug_hook`): `cargo test --manifest-path phong-3-bao-tap-windows\Cargo.toml --features debug_hook`
- [x] Clippy passes: `cargo clippy --manifest-path phong-3-bao-tap-windows\Cargo.toml --all-targets -- -D warnings`
**Dependencies:** Task 2
**Files likely touched:**
- `phong-3-bao-tap-windows/src/gui.rs`
- `phong-3-bao-tap-windows/src/macro_gui.rs`
- `phong-3-bao-tap-windows/src/hook.rs`
- `phong-3-bao-tap-windows/src/send.rs`
**Estimated scope:** M (3 files)

### Task 4: Native Win32 `Loại trừ` Dialog (`blacklist.rs`)
**Description:** Replace the WebView2 UI in `phong-3-bao-tap-windows/src/blacklist.rs` with a compact vertical-stacked native Win32 dialog (`LISTBOX` of blacklisted `.exe` names, `EDIT` input + `Thêm` button, `Chọn bằng chuột (1.5s)` / `Xóa mục chọn` / `Đóng` buttons, and status `STATIC`). Keep the mouse-pick (`pick`) 1.5s background thread posting results safely back to the dialog `HWND` (guarded by `IsWindow`), keep `BLACKLIST`, `is_foreground_blacklisted`, `get_foreground_exe_cached`, `invalidate_cache`, and existing cache tests intact, and add unit tests for blacklist add/remove normalization helpers.
**Acceptance criteria:**
- [x] `blacklist.rs` contains zero HTML/CSS/SVG/JS/WebView2 dependencies and destroys its `HWND`/GDI resources on close.
- [x] Add, remove, and 1.5s cursor-pick (`get_exe_under_cursor`) update the `LISTBOX`, `BLACKLIST`, cache invalidation, and `config::save()`, safely ignoring updates if the dialog closes mid-pick.
- [x] Existing foreground-cache tests and new blacklist helper unit tests pass.
**Verification:**
- [x] Tests pass: `cargo test --manifest-path phong-3-bao-tap-windows\Cargo.toml`
- [x] Clippy passes: `cargo clippy --manifest-path phong-3-bao-tap-windows\Cargo.toml --all-targets -- -D warnings`
**Dependencies:** Task 1
**Files likely touched:**
- `phong-3-bao-tap-windows/src/blacklist.rs`
**Estimated scope:** S (1 file)

### Task 5: Native Win32 `Chuyển mã` Dialog (`converter.rs`)
**Description:** Replace the WebView2 UI in `phong-3-bao-tap-windows/src/converter.rs` with a compact vertical-stacked native Win32 dialog (`Nguồn` & `Đích` `COMBOBOX`es + `⇄` swap button, multiline `EDIT` text box with `WS_VSCROLL | ES_MULTILINE | ES_AUTOVSCROLL`, `Chuyển văn bản` / `Chuyển clipboard` / `Đóng` buttons, and status `STATIC`). Keep `convert_clipboard()`, `CONV_SETTINGS`, `do_convert`, and clipboard helpers intact, and add unit tests for charset conversion / swap helpers.
**Acceptance criteria:**
- [x] `converter.rs` contains zero HTML/CSS/SVG/JS/WebView2 dependencies and destroys its `HWND`/GDI resources on close.
- [x] Changing `Nguồn`/`Đích`, swapping, converting multiline text, and converting clipboard preserve `CONV_SETTINGS` and `config::save()`.
- [x] Unit tests verify `do_convert` across representative charsets and same-charset guard behavior.
**Verification:**
- [x] Tests pass: `cargo test --manifest-path phong-3-bao-tap-windows\Cargo.toml`
- [x] Clippy passes: `cargo clippy --manifest-path phong-3-bao-tap-windows\Cargo.toml --all-targets -- -D warnings`
**Dependencies:** Task 1
**Files likely touched:**
- `phong-3-bao-tap-windows/src/converter.rs`
**Estimated scope:** S (1 file)

### Checkpoint 2: Core Tool Dialogs
- [x] `cargo test --manifest-path phong-3-bao-tap-windows\Cargo.toml` passes (default and `--features debug_hook`)
- [x] `cargo clippy --manifest-path phong-3-bao-tap-windows\Cargo.toml --all-targets -- -D warnings` passes with 0 warnings
- [x] Config, `Gõ tắt`, `Loại trừ`, and `Chuyển mã` all operate via native Win32 controls

---

## Phase 3: Remaining Dialogs & WebView2 Removal

### Task 6: Native Win32 `Gán phím` Dialog (`hotkey.rs`) & Hook Capture Pause (`hook.rs`)
**Description:** Replace the WebView2 UI in `phong-3-bao-tap-windows/src/hotkey.rs` with a compact vertical-stacked native Win32 dialog (`Chung` box for `Chuyển Việt/Anh` & `Chuyển mã Clipboard` with read-only hotkey display + `Gán` / `Xóa` buttons; `Phím tắt chuyển nhanh` box with `SysListView32` or `LISTBOX` + `Gán` / `Xóa` / `Thêm` row using `COMBOBOX` populated from `CS_IDS`/`CS_NAMES` & `IM_NAMES`; hint `STATIC` & `Đóng` button). Implement native Win32 key capture (`WM_KEYDOWN`/`WM_SYSKEYDOWN` checking `GetKeyState`/`GetAsyncKeyState` for Ctrl/Alt/Shift, `Esc` to cancel, ignoring bare modifiers) while setting an atomic `HOTKEY_CAPTURING` flag read early in `hook.rs::ll_keyboard_proc` so the global hook pauses during capture (and clears reliably on capture end, `Esc`, or `WM_DESTROY`). Remove the unused `js_code_to_vk` helper if dead, keep `register_hotkeys`/`unregister_hotkeys`/`hotkey_display_text`/`custom_hotkey_for_id` intact, and add unit tests for hotkey display/capture pause helpers.
**Acceptance criteria:**
- [x] `hotkey.rs` contains zero HTML/CSS/SVG/JS/WebView2 dependencies and destroys its `HWND`/GDI resources on close.
- [x] `hook.rs::ll_keyboard_proc` passes keys through unmodified while `Gán phím` capture is active and automatically resumes when capture completes, cancels (`Esc`), or the window closes.
- [x] Capturing/clearing toggle, convert, and custom charset/IM hotkeys updates `HOTKEY_SETTINGS`, calls `reregister_hotkeys()`, and saves `config.json`; unit tests verify display formatting, duplicate detection, and capture-pause flag behavior.
**Verification:**
- [x] Tests pass: `cargo test --manifest-path phong-3-bao-tap-windows\Cargo.toml`
- [x] Clippy passes: `cargo clippy --manifest-path phong-3-bao-tap-windows\Cargo.toml --all-targets -- -D warnings`
**Dependencies:** Task 1, Task 3
**Files likely touched:**
- `phong-3-bao-tap-windows/src/hotkey.rs`
- `phong-3-bao-tap-windows/src/hook.rs`
**Estimated scope:** S (2 files)

### Task 7: Native Win32 `Bảng mã theo app` Dialog (`app_charset.rs`)
**Description:** Replace the WebView2 UI in `phong-3-bao-tap-windows/src/app_charset.rs` with a compact vertical-stacked native Win32 dialog (`SysListView32` or two-column list of `exe` / `Bảng mã`, `Thêm ứng dụng` box with `.exe` `EDIT` + `Chọn (1.5s)` button + `Bảng mã` `COMBOBOX` + `Thêm` button, and `Xóa mục chọn` / status `STATIC` / `Đóng` row). Preserve `get_current_app_charset`, `update_app_charset`, `to_json`, `from_json`, `APP_CHARSETS`, and sorted list indexing, guard async 1.5s cursor-pick callbacks with `IsWindow`, and add unit tests for sorted entry list / removal helpers.
**Acceptance criteria:**
- [x] `app_charset.rs` contains zero HTML/CSS/SVG/JS/WebView2 dependencies and destroys its `HWND`/GDI resources on close.
- [x] Add, remove, and 1.5s cursor-pick update `APP_CHARSETS` and `config::save()`, safely ignoring pick results if the dialog closes mid-pick.
- [x] Unit tests cover sorted app-charset row building and index-based removal.
**Verification:**
- [x] Tests pass: `cargo test --manifest-path phong-3-bao-tap-windows\Cargo.toml`
- [x] Clippy passes: `cargo clippy --manifest-path phong-3-bao-tap-windows\Cargo.toml --all-targets -- -D warnings`
**Dependencies:** Task 1
**Files likely touched:**
- `phong-3-bao-tap-windows/src/app_charset.rs`
**Estimated scope:** S (1 file)

### Task 8: Remove `webview.rs`, `tao`, & `wry`; Final Clippy, Size & Memory Benchmark
**Description:** Delete `phong-3-bao-tap-windows/src/webview.rs`, remove `mod webview;` from `main.rs`, and remove `tao` and `wry` from `phong-3-bao-tap-windows/Cargo.toml` (regenerating `phong-3-bao-tap-windows/Cargo.lock`). Audit all `phong-3-bao-tap-windows/src/*.rs` files to verify zero remaining HTML/CSS/SVG/JS strings, zero `serde_json` UI IPC usage, and complete `WM_DESTROY`/`Drop` cleanup of GDI/COM/`GWLP_USERDATA` handles. Run the full test suite and strict `cargo clippy --all-targets -- -D warnings` (default and `--features debug_hook`) on both crates, build the release binary, and measure release binary size, idle `WorkingSet64` (2s after launch with isolated `APPDATA`), `PrivateMemorySize64`, Working Set after closing Config, and `msedgewebview2.exe` process count against `SPEC.md` targets and [tasks/v1/baseline-metrics.md](../v1/baseline-metrics.md).
**Acceptance criteria:**
- [x] `webview.rs`, `info.rs`, `tao`, and `wry` are completely absent from source, `Cargo.toml`, and `Cargo.lock`.
- [x] All tests and `cargo clippy --all-targets -- -D warnings` pass on both `phong-3-bao-tap-engine` and `phong-3-bao-tap-windows` (default and `--features debug_hook`).
- [x] `phong-3-bao-tap-windows\target\release\phong-3-bao-tap.exe` built in place (`679,424` bytes < `1,261,056` bytes), spawns **0** `msedgewebview2.exe` processes, and opens `Phong3BaoTapConfigWin32` visibly (`332x459` outer bounds); measured at 2s in isolated `APPDATA`: `WorkingSet64 = 29.10 MiB` (includes shared Windows system/ComCtl/CTF DLL pages while Config is open), `PrivateMemorySize64 = 5.29 MiB` *(above V3 aspirational `<= 8 MiB` WS / `<= 3 MiB` Private targets, while eliminating ~100+ MiB of `msedgewebview2.exe` subprocesses)*.
**Verification:**
- [x] `cargo test --manifest-path phong-3-bao-tap-engine\Cargo.toml`
- [x] `cargo test --manifest-path phong-3-bao-tap-windows\Cargo.toml`
- [x] `cargo test --manifest-path phong-3-bao-tap-windows\Cargo.toml --features debug_hook`
- [x] `cargo clippy --manifest-path phong-3-bao-tap-engine\Cargo.toml --all-targets -- -D warnings`
- [x] `cargo clippy --manifest-path phong-3-bao-tap-windows\Cargo.toml --all-targets -- -D warnings`
- [x] `cargo clippy --manifest-path phong-3-bao-tap-windows\Cargo.toml --all-targets --features debug_hook -- -D warnings`
- [x] `cargo build --release --manifest-path phong-3-bao-tap-windows\Cargo.toml` + PowerShell launch measurement (`679,424` bytes, `0` `msedgewebview2` child processes, `WorkingSet64 = 29.10 MiB`, `PrivateMemorySize64 = 5.29 MiB`)
**Dependencies:** Tasks 2–7
**Files likely touched:**
- `phong-3-bao-tap-windows/src/webview.rs` *(delete)*
- `phong-3-bao-tap-windows/src/main.rs`
- `phong-3-bao-tap-windows/Cargo.toml`
- `phong-3-bao-tap-windows/Cargo.lock`
**Estimated scope:** M (4 files)

### Checkpoint 3: Complete (V3 Verification)
- [x] `cargo test` passes for `phong-3-bao-tap-engine` and `phong-3-bao-tap-windows` (default & `--features debug_hook`)
- [x] `cargo clippy --all-targets -- -D warnings` passes with **0 warnings** on both crates (default & `--features debug_hook`)
- [x] Release binary built in place (`679,424` bytes `< 1,261,056` bytes), `0` `msedgewebview2.exe` child processes, `Phong3BaoTapConfigWin32` verified visible (`332x459`); isolated 2s `WorkingSet64 = 29.10 MiB`, `PrivateMemorySize64 = 5.29 MiB`
- [ ] Manual Windows desktop smoke check: verify compact vertical-stack Config window (no wrapping or wasted whitespace, Common Controls v6 styling), UIPI notice, `Loại trừ`, `Chuyển mã`, `Gán phím` capture, `Bảng mã theo app`, `Gõ tắt` (Vietnamese typing without macro self-expansion, search, EVKey import/export), and repeated open/close RAM drop
