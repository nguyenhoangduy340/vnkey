# Task List: Phong 3 Bão Táp (`phong-3-bao-tap`) — V2 (Batches 1–3)

Source spec: [SPEC.md](SPEC.md) | Plan: [plan.md](plan.md)  
Deferred V3 spec: [tasks/v3/SPEC.md](../v3/SPEC.md)

---

## Phase 1: Batch 1 — Full Rebrand to `phong-3-bao-tap` (Execute First)

### Task 1: Rebrand Engine Crate & FFI (`vnkey-engine/` → `phong-3-bao-tap-engine/`)
**Description:** Rename the engine directory to `phong-3-bao-tap-engine/`, update `Cargo.toml` (`name = "phong-3-bao-tap-engine"`, `description`, `[lib] name = "phong_3_bao_tap_engine"`) and `Cargo.lock`, rename C FFI exports in `src/ffi.rs` from `vnkey_*`/`VnKeyEngine` to `p3bt_*`/`P3btEngine`, update `src/lib.rs`, `examples/trace_tone.rs`, and `tests/integration.rs`, and point the Windows `Cargo.toml` path dependency at `../phong-3-bao-tap-engine` so the workspace continues compiling.
**Acceptance criteria:**
- [x] `phong-3-bao-tap-engine/` exists and `vnkey-engine/` is removed (via `git mv`).
- [x] Package name is `phong-3-bao-tap-engine`, library crate name is `phong_3_bao_tap_engine`, `Cargo.lock` is updated, and all FFI symbols use `p3bt_*` / `P3btEngine`.
- [x] All 44 engine integration tests and `trace_tone` example compile and pass.
**Verification:**
- [x] Tests pass: `cargo test --manifest-path phong-3-bao-tap-engine\Cargo.toml`
- [x] Build succeeds: `cargo check --manifest-path phong-3-bao-tap-engine\Cargo.toml --all-targets`
**Dependencies:** None
**Files likely touched:**
- `vnkey-engine/` → `phong-3-bao-tap-engine/` (`Cargo.toml`, `Cargo.lock`, `src/lib.rs`, `src/ffi.rs`, `examples/trace_tone.rs`, `tests/integration.rs`)
- `vnkey-windows/Cargo.toml` (temporary path/dep update so Task 2 starts clean)
**Estimated scope:** M (6 files + directory rename)

### Task 2: Rename Windows Crate, Manifest & Rebrand Core Runtime (`vnkey-windows/` → `phong-3-bao-tap-windows/`)
**Description:** Rename `vnkey-windows/` → `phong-3-bao-tap-windows/` and `vnkey.manifest` → `phong-3-bao-tap.manifest` (updating `resources.rc`, `Cargo.toml` `package = "phong-3-bao-tap-windows"`, `[[bin]] name = "phong-3-bao-tap"`, `description`, and `Cargo.lock`). Update crate imports to `phong_3_bao_tap_engine` and rebrand core OS/runtime identifiers across `main.rs`, `config.rs`, `debug_log.rs`, `osd.rs`, `send.rs`, and `hook.rs` (`Global\Phong3BaoTapInputMethod`, `Phong3BaoTapHiddenWindow`, `Phong3BaoTapOSD`, `WM_P3BT_*`, `P3BT_INJECTED_TAG`, `%APPDATA%\phong-3-bao-tap`, `.unwrap_or("phong-3-bao-tap")`, `"p3bt-config-test-{}-{}"`, `phong_3_bao_tap_debug` / `phong_3_bao_tap_debug.log`, `"phong-3-bao-tap.exe"`).
**Acceptance criteria:**
- [x] `phong-3-bao-tap-windows/` and `phong-3-bao-tap.manifest` (`name="phong-3-bao-tap"`, `version="1.0.3.0"`, `level="asInvoker"`) exist and `vnkey-windows/` is removed.
- [x] Release build produces `phong-3-bao-tap-windows\target\release\phong-3-bao-tap.exe` and `Cargo.lock` is updated.
- [x] All core OS/runtime identifiers (`Global\Phong3BaoTapInputMethod`, `Phong3BaoTapHiddenWindow`, `Phong3BaoTapOSD`, `%APPDATA%\phong-3-bao-tap`, `phong_3_bao_tap_debug` / `phong_3_bao_tap_debug.log`, `"phong-3-bao-tap.exe"`, `WM_P3BT_*`, `P3BT_INJECTED_TAG`) are updated and tests pass.
**Verification:**
- [x] Tests pass: `cargo test --manifest-path phong-3-bao-tap-windows\Cargo.toml`
- [x] Build succeeds: `cargo check --manifest-path phong-3-bao-tap-windows\Cargo.toml --features debug_hook`
**Dependencies:** Task 1
**Files likely touched:**
- `vnkey-windows/` → `phong-3-bao-tap-windows/` (`Cargo.toml`, `Cargo.lock`, `phong-3-bao-tap.manifest`, `resources.rc`, `src/main.rs`, `src/config.rs`, `src/debug_log.rs`, `src/osd.rs`, `src/send.rs`, `src/hook.rs`, plus mechanical `vnkey_engine` → `phong_3_bao_tap_engine` `use` updates in `converter.rs`/`app_charset.rs`/`gui.rs` so crate compiles)
**Estimated scope:** M (mechanical crate/identifier rebrand)

### Task 3: Rebrand Tray, Info & Main Config/Macro UI (`tray.rs`, `info.rs`, `gui.rs`)
**Description:** Replace all `"VnKey"` titles, tray tooltip (`"Phong 3 Bão Táp - Bộ gõ tiếng Việt"`), logo badge (`"V"` → `"P3"`), JS hook (`window.__vnkey_apply` → `window.__p3bt_apply`), registry auto-start key (`HKCU\...\Run\Phong3BaoTap`), hidden-window lookup (`Phong3BaoTapHiddenWindow`, `Phong 3 Bão Táp`), and macro editor strings in `tray.rs`, `info.rs`, and `gui.rs`. In `info.rs`, update `Tác giả` to `"Phong 3 Bão Táp (fork mã nguồn mở GPL-3.0)"` and remove `vnkey.app` / `marixdev/vnkey` URL buttons and the `"url"` `ShellExecuteW` IPC handler while retaining the standard-user UIPI notice.
**Acceptance criteria:**
- [x] `tray.rs`, `info.rs`, and `gui.rs` show `"Phong 3 Bão Táp"` across window titles, tray tooltip, and labels, and use `window.__p3bt_apply`.
- [x] Auto-start registry entry uses value name `"Phong3BaoTap"` and `gui.rs` exit targets `Phong3BaoTapHiddenWindow`.
- [x] `info.rs` contains no `vnkey.app`, `marixdev/vnkey`, or `"url"` IPC handler and still passes `test_info_contains_uipi_notice`.
**Verification:**
- [x] Tests pass: `cargo test --manifest-path phong-3-bao-tap-windows\Cargo.toml`
- [x] Build succeeds: `cargo check --manifest-path phong-3-bao-tap-windows\Cargo.toml --all-targets`
**Dependencies:** Task 2
**Files likely touched:**
- `phong-3-bao-tap-windows/src/tray.rs`
- `phong-3-bao-tap-windows/src/info.rs`
- `phong-3-bao-tap-windows/src/gui.rs`
**Estimated scope:** S (3 files)

### Task 4: Rebrand Secondary Dialogs (`blacklist.rs`, `converter.rs`, `hotkey.rs`, `app_charset.rs`)
**Description:** Update remaining window titles (`– Phong 3 Bão Táp`), hidden-window lookup in `hotkey.rs` (`Phong3BaoTapHiddenWindow`, `Phong 3 Bão Táp`), and comments/labels across `blacklist.rs`, `converter.rs`, `hotkey.rs`, and `app_charset.rs`.
**Acceptance criteria:**
- [x] All WebView2 window titles and `FindWindowW` lookups in `blacklist.rs`, `converter.rs`, `hotkey.rs`, and `app_charset.rs` use `"Phong 3 Bão Táp"` / `Phong3BaoTapHiddenWindow`.
- [x] Zero `VnKey` / `vnkey` strings remain anywhere in `phong-3-bao-tap-windows/src/`.
**Verification:**
- [x] Tests pass: `cargo test --manifest-path phong-3-bao-tap-windows\Cargo.toml`
- [x] Grep check returns 0 matches for `vnkey` (case-insensitive) in `phong-3-bao-tap-engine/src/` and `phong-3-bao-tap-windows/src/`.
**Dependencies:** Task 2
**Files likely touched:**
- `phong-3-bao-tap-windows/src/blacklist.rs`
- `phong-3-bao-tap-windows/src/converter.rs`
- `phong-3-bao-tap-windows/src/hotkey.rs`
- `phong-3-bao-tap-windows/src/app_charset.rs`
**Estimated scope:** S (4 files)

### Task 5: Update CI Workflow, Docs, Templates & Test Script
**Description:** Update `.github/workflows/build.yml` (paths, `phong-3-bao-tap.exe`, artifact names, `cargo test`, remove `marixdev`/SignPath `vnkey` slugs; strict `cargo clippy -- -D warnings` CI step is added in Task 13 once Batch 3 clears all warnings), `README.md` (rebrand to Phong 3 Bão Táp, remove `vnkey.app`/`marixdev` Code Signing Policy/org links, keep GPL-3.0-or-later license & fork attribution), `CHANGELOG.md` (add top `## 1.0.3-p3bt — 2026-12-04` release section above historical entries), `tests/firefox_test.py`, `.github/ISSUE_TEMPLATE/*`, `.github/PULL_REQUEST_TEMPLATE.md`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, and `SECURITY.md`. Refresh the CodeGraph index after directory renames.
**Acceptance criteria:**
- [x] `.github/workflows/build.yml` builds `phong-3-bao-tap-windows/target/release/phong-3-bao-tap.exe` and runs `cargo test`.
- [x] `README.md`, `CHANGELOG.md`, GitHub templates, and community docs reflect `phong-3-bao-tap` / `Phong 3 Bão Táp` and GPL-3.0 fork attribution with zero `vnkey.app` or `marixdev/vnkey` links.
- [x] `codegraph status` reflects the renamed paths with 0 errors.
**Verification:**
- [x] `cargo build --release --manifest-path phong-3-bao-tap-windows\Cargo.toml` succeeds and produces `phong-3-bao-tap.exe`.
- [x] `Select-String` check confirms zero `vnkey.app` or `marixdev/vnkey` links remain in runtime UI, templates, or CI.
**Dependencies:** Tasks 1–4
**Files likely touched:**
- `.github/workflows/build.yml`, `.github/ISSUE_TEMPLATE/bug_report.yml`, `.github/ISSUE_TEMPLATE/feature_request.yml`, `.github/PULL_REQUEST_TEMPLATE.md`
- `README.md`, `CHANGELOG.md`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `SECURITY.md`, `tests/firefox_test.py`
**Estimated scope:** M (repo docs, templates & CI)

### Checkpoint 1: After Batch 1 (Tasks 1–5)
- [x] `cargo test` passes in both `phong-3-bao-tap-engine` (44) and `phong-3-bao-tap-windows` (15)
- [x] `cargo build --release --manifest-path phong-3-bao-tap-windows\Cargo.toml` produces `phong-3-bao-tap.exe` (and `--features debug_hook` compiles)
- [x] Zero `VnKey`/`vnkey` identifiers remain in runtime UI, OS identifiers, templates, or CI

---

## Phase 2: Batch 2 — Critical & Required Fixes

### Task 6: Fix `gui.rs` `VNU` (`25`) Charset Mapping Bug
**Description:** Remove the drifted 11-item `CS_IDS`, `cs_index`, `cs_value`, and `cs_names` in `phong-3-bao-tap-windows/src/gui.rs` and reuse `phong_3_bao_tap_engine::app_charset::{CS_IDS, CS_NAMES, cs_index, cs_value}`. Add a unit test verifying every index `0..12` (especially `VNU = 25`, `VNI Windows = 40`, `VNI Mac = 43`) round-trips accurately.
**Acceptance criteria:**
- [ ] `gui.rs` uses `phong_3_bao_tap_engine::app_charset` for charset dropdown options and `"cs"` IPC handling.
- [ ] Unit test verifies `VNU` maps to `25`, `VNI Windows` maps to `40`, and `VNI Mac` maps to `43`.
**Verification:**
- [ ] Tests pass: `cargo test --manifest-path phong-3-bao-tap-windows\Cargo.toml`
**Dependencies:** Task 3
**Files likely touched:**
- `phong-3-bao-tap-windows/src/gui.rs`
**Estimated scope:** XS (1 file)

### Task 7: Fix `blacklist.rs` Handle Leak, Panic Risk & Hot-Path Hook Caching
**Description:** Wrap `HANDLE` in an RAII `OwnedHandle` (`CloseHandle` on `Drop`), unify `get_foreground_exe` and `get_exe_under_cursor` onto `exe_from_hwnd(HWND)`, and implement a true foreground cache (`valid: bool, hwnd: isize, exe: Option<String>, is_blacklisted: bool` — using `valid: bool` instead of `0` sentinel so `HWND(0)` never collides) invalidated on foreground change or blacklist edits (`add`/`remove`/`pick`/`config::apply_config`). Replace `BLACKLIST.lock().unwrap()` with `try_lock()` / poison recovery without marking the cache valid if `try_lock()` contends, so `ll_keyboard_proc` does 0 `OpenProcess` calls and 0 heap allocations per steady-state keystroke (keeping `hook.rs:175` `is_vm_app()` ordering intact). Add unit tests for cache hit and invalidation.
**Acceptance criteria:**
- [ ] `OwnedHandle` guarantees `CloseHandle` on every exit path, including `QueryFullProcessImageNameW` failure.
- [ ] `ll_keyboard_proc` uses cached foreground blacklist status with zero `OpenProcess` calls or `String` allocations when foreground `HWND` has not changed (and never caches `false` on `try_lock()` contention).
- [ ] Blacklist add/remove/load invalidates the cached `is_blacklisted` flag; unit tests cover cache hit, `HWND(0)`, and invalidation.
**Verification:**
- [ ] Tests pass: `cargo test --manifest-path phong-3-bao-tap-windows\Cargo.toml`
**Dependencies:** Task 4
**Files likely touched:**
- `phong-3-bao-tap-windows/src/blacklist.rs`
- `phong-3-bao-tap-windows/src/hook.rs`
- `phong-3-bao-tap-windows/src/config.rs` (invalidate cache after `apply_config`)
**Estimated scope:** S (3 files)

### Task 8: Pass `backspaces_bytes` for Double-Byte Charsets in `hook.rs`
**Description:** Extract an `effective_backspaces(backspaces: usize, backspaces_bytes: usize, charset_id: i32, has_raw: bool) -> usize` helper in `hook.rs` that returns `backspaces_bytes` when `has_raw` is true and `charset_id` is `40 | 41 | 42 | 43` (`VniWin`, `Bkhcm2`, `VietwareX`, `VniMac`), and apply it on Enter/Tab, Space, normal-key, and Backspace send paths. Add unit tests covering double-byte vs UTF-8/single-byte charsets.
**Acceptance criteria:**
- [ ] All 4 `send_output` sites in `hook.rs` pass `backspaces_bytes` when sending raw double-byte charset output.
- [ ] Single-byte and Unicode/UTF-8 charsets continue using `result.backspaces`.
- [ ] Unit test verifies `effective_backspaces` across representative charsets.
**Verification:**
- [ ] Tests pass: `cargo test --manifest-path phong-3-bao-tap-windows\Cargo.toml`
**Dependencies:** Task 2
**Files likely touched:**
- `phong-3-bao-tap-windows/src/hook.rs`
**Estimated scope:** XS (1 file)

### Task 9: Fix `Gõ tắt` Dialog Lifetime Guard & `vi_bs` Off-by-1
**Description:** Guard `handle_macro_import` in `gui.rs` against window closure (`IsWindow` + `MACRO_OPEN`) **both** after `pick_evkey_open_file` (before `confirm_replace_macros`) **and** after `confirm_replace_macros` (before `backup_macros_if_exists` and `ENGINE` mutation), plus before `UiEvent::Eval`; in `handle_macro_export`, allow writing the already-confirmed file to disk and guard `eval_status` on `MACRO_OPEN`/`IsWindow`. Fix `Gõ tắt` `vi_bs` so it sends `r.backspaces.saturating_sub(1)` when `r.backspaces > 1` with `Math.max(0, p - b)` in `window.__p3bt_apply`, and emit `vi_reset` on `ArrowLeft`/`ArrowRight`/`ArrowUp`/`ArrowDown`/`Home`/`End`/`PageUp`/`PageDown`/`Delete`. Add unit tests for `vi_bs` adjustment and modal lifetime helper.
**Acceptance criteria:**
- [ ] Closing `Gõ tắt` while Open/Confirm dialog is active prevents `MessageBoxW` on a destroyed `HWND` and aborts `ENGINE` mutation cleanly.
- [ ] Backspacing inside `Gõ tắt` on a tone-reposition word deletes the exact expected character count without deleting 1 extra character.
- [ ] Arrow/Home/End/PageUp/PageDown/Delete keys inside `Gõ tắt` emit `vi_reset`.
**Verification:**
- [ ] Tests pass: `cargo test --manifest-path phong-3-bao-tap-windows\Cargo.toml`
**Dependencies:** Task 3
**Files likely touched:**
- `phong-3-bao-tap-windows/src/gui.rs`
**Estimated scope:** XS (1 file)

### Task 10: Mark Raw-Pointer Singleton FFI Functions `unsafe extern "C"` (`ffi.rs`)
**Description:** Mark `p3bt_process`, `p3bt_backspace`, and `p3bt_add_macro` in `phong-3-bao-tap-engine/src/ffi.rs` as `pub unsafe extern "C" fn` with `# Safety` documentation (matching the instance FFI functions in the same file, identical C ABI) to resolve all 10 `clippy::not_unsafe_ptr_arg_deref` errors.
**Acceptance criteria:**
- [ ] `cargo clippy --manifest-path phong-3-bao-tap-engine\Cargo.toml --all-targets` compiles with 0 errors.
- [ ] `# Safety` doc comments describe pointer preconditions on all 3 functions.
**Verification:**
- [ ] Tests pass: `cargo test --manifest-path phong-3-bao-tap-engine\Cargo.toml`
- [ ] Clippy passes with 0 errors: `cargo clippy --manifest-path phong-3-bao-tap-engine\Cargo.toml --all-targets`
**Dependencies:** Task 1
**Files likely touched:**
- `phong-3-bao-tap-engine/src/ffi.rs`
**Estimated scope:** XS (1 file)

### Checkpoint 2: After Batch 2 (Tasks 6–10)
- [ ] All engine & Windows tests pass (including Batch 2 regression tests)
- [ ] `phong-3-bao-tap-engine` Clippy reports 0 errors

---

## Phase 3: Batch 3 — Cleanup, Deduplication & Zero-Warning Clippy

### Task 11: Engine Table Consolidation & Zero-Warning Clippy (`phong-3-bao-tap-engine`)
**Description:** Add `Charset::from_id(id: i32) -> Option<Charset>` in `charset/mod.rs`, `app_charset::try_cs_name(id: i32) -> Option<&'static str>`, and canonical `IM_NAMES` / `im_name` in `app_charset.rs`; update `ffi.rs` to use `Charset::from_id`; extract private `MacroTable::upsert_entry` shared by `add`, `add_validated`, and `load_from_evkey`; remove unused `vnlexi::VN_STD_CHAR_OFFSET`; add unit tests for `Charset::from_id` and `try_cs_name`/`im_name`; and fix `engine.rs:893-896` `if_same_then_else` plus all remaining Clippy warnings across `phong-3-bao-tap-engine` (`src/`, `examples/`, `tests/`).
**Acceptance criteria:**
- [ ] `Charset::from_id` covers all 19 `Charset` variants (unit-tested); `ffi.rs` delegates to it; `try_cs_name` & `im_name` are unit-tested.
- [ ] `MacroTable` upsert logic lives in one helper without changing `EvkeyImportStats` or capacity behavior.
- [ ] `cargo clippy --manifest-path phong-3-bao-tap-engine\Cargo.toml --all-targets -- -D warnings` passes with 0 warnings.
**Verification:**
- [ ] Tests pass: `cargo test --manifest-path phong-3-bao-tap-engine\Cargo.toml`
- [ ] Strict Clippy passes: `cargo clippy --manifest-path phong-3-bao-tap-engine\Cargo.toml --all-targets -- -D warnings`
**Dependencies:** Task 10
**Files likely touched:**
- `phong-3-bao-tap-engine/src/charset/mod.rs`
- `phong-3-bao-tap-engine/src/app_charset.rs`
- `phong-3-bao-tap-engine/src/ffi.rs`
- `phong-3-bao-tap-engine/src/macro_table.rs`
- `phong-3-bao-tap-engine/src/engine.rs`, `src/vnlexi.rs`, `src/input.rs`, `tests/integration.rs`, `examples/trace_tone.rs`
**Estimated scope:** M (small focused edits across engine modules)

### Task 12: Windows Table Consolidation, Dead Code Removal & `send.rs`/`hook.rs` Dedup
**Description:** Reuse `Charset::from_id`, `app_charset::{CS_IDS, CS_NAMES, try_cs_name}`, and `IM_NAMES`/`im_name` across `converter.rs`, `hotkey.rs`, `main.rs`, and `hook.rs` (preserving `ConvSettings` `0..12` index semantics and `tray.rs` static `w!("...")` `PCWSTR` menu labels). Remove dead `PENDING_OUTPUT`, `WM_P3BT_OUTPUT`, `send_pending_output()`, the unreachable `wnd_proc` `WM_P3BT_UPDATE_ICON` arm (keeping the active `GetMessageW` loop handler for `PostThreadMessageW`), and unused `Win32_Graphics_Direct2D*`, `DirectWrite`, `Dxgi_Common`, `Foundation_Numerics`, and `Win32_UI_Controls` features in `Cargo.toml`. Make `send_backspace()` call `send_key(VK_BACK)`, unify shared `send_backspaces_and_text`/`send_backspaces_and_raw` logic, and extract a hook output-send helper.
**Acceptance criteria:**
- [ ] Zero duplicate `CS_IDS`, `CS_NAMES`, `IM_NAMES`, or `charset_from_id` tables remain in `phong-3-bao-tap-windows` (outside `tray.rs` static `PCWSTR` menu definitions).
- [ ] Dead `PENDING_OUTPUT`/`WM_P3BT_OUTPUT`/`send_pending_output`, unreachable `wnd_proc` `WM_P3BT_UPDATE_ICON` arm, and unused `Cargo.toml` features are removed, while `PostThreadMessageW` tray icon updates continue working via `GetMessageW` loop.
- [ ] `send.rs` and `hook.rs` compile cleanly and pass all tests.
**Verification:**
- [ ] Tests pass: `cargo test --manifest-path phong-3-bao-tap-windows\Cargo.toml`
- [ ] Build succeeds: `cargo check --manifest-path phong-3-bao-tap-windows\Cargo.toml --features debug_hook`
**Dependencies:** Tasks 6, 7, 8, 11
**Files likely touched:**
- `phong-3-bao-tap-windows/Cargo.toml`
- `phong-3-bao-tap-windows/src/main.rs`
- `phong-3-bao-tap-windows/src/send.rs`
- `phong-3-bao-tap-windows/src/hook.rs`
- `phong-3-bao-tap-windows/src/converter.rs`, `src/hotkey.rs`
**Estimated scope:** M (6 files, mechanical table consolidation + dead code removal)

### Task 13: WebView2/Win32 Hygiene & Zero-Warning Clippy (`phong-3-bao-tap-windows`)
**Description:** Add RAII `ComAptGuard` (`CoInitializeEx`/`CoUninitialize`) in `webview.rs` and reuse it in `gui.rs`; fix `webview.rs:71` with `std::ptr::without_provenance::<u16>(1)` (preserving icon ID `1`); replace raw JSON/HTML/JS interpolation in `app_charset.rs`, `blacklist.rs`, `converter.rs`, and `hotkey.rs` with `serde_json::to_string` + HTML escaping; fix `osd.rs:59` extra `.to_vec()` and `converter.rs` `GlobalFree` on `GlobalLock` null; clear all remaining Clippy warnings across `phong-3-bao-tap-windows` (`hook.rs` `[const { AtomicBool::new(false) }; 256]`, `tray.rs` needless `return`s, `redundant_closure`, `too_many_arguments`, `derivable_impls`, etc.); and enable the strict `cargo clippy -- -D warnings` step in `.github/workflows/build.yml`.
**Acceptance criteria:**
- [ ] `webview.rs` cleanly uninitializes COM on exit via `ComAptGuard` and loads icon ID `1` via `without_provenance::<u16>(1)`.
- [ ] Older WebView2 dialogs escape HTML/JSON/JS payloads safely via `serde_json::to_string` + HTML escaping.
- [ ] `cargo clippy --manifest-path phong-3-bao-tap-windows\Cargo.toml --all-targets -- -D warnings` passes with **0 warnings** under both default features and `--features debug_hook`.
**Verification:**
- [ ] Tests pass: `cargo test --manifest-path phong-3-bao-tap-windows\Cargo.toml` and `--features debug_hook`
- [ ] Strict Clippy passes: `cargo clippy --manifest-path phong-3-bao-tap-windows\Cargo.toml --all-targets -- -D warnings` (default and `--features debug_hook`)
- [ ] Release build & benchmark: `cargo build --release --manifest-path phong-3-bao-tap-windows\Cargo.toml` and `cargo test --release --manifest-path phong-3-bao-tap-engine\Cargo.toml -- --nocapture bench_`
**Dependencies:** Tasks 9, 12
**Files likely touched:**
- `phong-3-bao-tap-windows/src/webview.rs`, `src/gui.rs`, `src/osd.rs`, `src/tray.rs`
- `phong-3-bao-tap-windows/src/app_charset.rs`, `src/blacklist.rs`, `src/converter.rs`, `src/hotkey.rs`
- `.github/workflows/build.yml` (add `cargo clippy -- -D warnings` gate)
**Estimated scope:** M (Clippy + escaping pass across UI files)

### Checkpoint 3: Complete (After Batch 3)
- [ ] `cargo test` passes for both `phong-3-bao-tap-engine` and `phong-3-bao-tap-windows` (default & `--features debug_hook`)
- [ ] `cargo clippy --all-targets -- -D warnings` passes with **0 warnings** on both crates (default & `--features debug_hook`)
- [ ] Release `phong-3-bao-tap.exe` builds cleanly and `Engine::process()` benchmark stays within `≤10%` of [tasks/v1/baseline-metrics.md](../v1/baseline-metrics.md)
- [ ] Manual Windows desktop smoke check: verify `Phong 3 Bão Táp` branding, `VNU`/`VNI Windows`/`VNI Mac` selection, double-byte charset typing, Enter/Tab/`Shift+Enter`, `Gõ tắt` EVKey import/export + typing, and tray/hotkeys
