# Spec: Phong 3 Bão Táp (`phong-3-bao-tap`) — Rebrand, Hardening & Code Cleanup (V2)

- **Author:** Daniel Nguyen
- **Date:** 2026-12-04
- **Base Ref:** `fd287d1` (extends V1 [SPEC.md](../v1/SPEC.md) baseline `snapshot-28-11-16-46` / `b75cdc0`)
- **Audit Source:** [messy-code-scan-04122026.md](../../messy-code-scan-04122026.md)
- **Status:** proposed

---

## Objective

Rebrand the entire repository and application from `vnkey` / `VnKey` to `phong-3-bao-tap` ("Phong 3 Bão Táp") and fix the verified correctness, handle-safety, hot-path performance, and Rust/Clippy issues from [messy-code-scan-04122026.md](../../messy-code-scan-04122026.md) while keeping all existing user behavior identical (opens Config on startup, Vietnamese typing inside `Gõ tắt`, standard-user `asInvoker` execution, atomic `config.json` + `macros.txt` persistence, compile-time gated debug hook).

Execution order:

1. **Batch 1 (Execute First) — Full Rebrand to `phong-3-bao-tap` ("Phong 3 Bão Táp"):** Rename **everything** — directory paths (`vnkey-engine/` → `phong-3-bao-tap-engine/`, `vnkey-windows/` → `phong-3-bao-tap-windows/`), crate/package/lib/binary names (`phong-3-bao-tap.exe`, version `1.0.3` / manifest `1.0.3.0`), manifest (`phong-3-bao-tap.manifest`), FFI (`p3bt_*`), window classes, mutex, registry `Run` key, `%APPDATA%\phong-3-bao-tap`, debug log, UI titles, tray tooltip, CI workflow, docs, templates, and tests (preserving GPL-3.0-or-later license & fork attribution in `LICENSE` / `README.md`).
2. **Batch 2 — Critical & Required Correctness / Safety Fixes:** Fix the broken `VNU`/`VNI Windows`/`VNI Mac` charset mapping in `gui.rs`, fix the Win32 `HANDLE` leak + poison panic + per-keystroke `OpenProcess` allocation in `blacklist.rs`/`hook.rs`, pass `backspaces_bytes` for double-byte charsets in `hook.rs`, fix `Gõ tắt` dialog lifetime & `vi_bs` off-by-1, and mark the 3 raw-pointer singleton FFI functions `unsafe extern "C"` in `ffi.rs`.
3. **Batch 3 — Codebase Cleanup, Deduplication & Zero-Warning Clippy:** Centralize charset/input-method tables, remove dead `PENDING_OUTPUT`/`WM_P3BT_OUTPUT` code and unused `Cargo.toml` features, deduplicate `send.rs`/`hook.rs`/`macro_table.rs` helpers, fix `osd.rs`/`converter.rs`/WebView2 escaping & `ComAptGuard` nits, and make `cargo clippy --all-targets -- -D warnings` pass cleanly on both crates.

*(Native Win32 Consolidated UI & Low-RAM Architecture is separated into [tasks/v3/SPEC.md](../v3/SPEC.md) for later implementation.)*

---

## Tech Stack

- **Language:** Rust (edition 2021)
- **Core Engine (`phong-3-bao-tap-engine` / lib `phong_3_bao_tap_engine`):** `once_cell = "1"`
- **Windows App (`phong-3-bao-tap-windows` / bin `phong-3-bao-tap.exe`):** `phong-3-bao-tap-engine`, `tao = "0.35.0"`, `wry = "0.55.0"`, `serde = "1"`, `serde_json = "1"`, `windows = "0.58"` (unused `Direct2D*`, `DirectWrite`, `Dxgi_Common`, `Foundation_Numerics`, and `Win32_UI_Controls` removed in Batch 3), `embed-resource = "3"` (build).

---

## Commands

```powershell
# After Batch 1 renames directories to phong-3-bao-tap-engine\ and phong-3-bao-tap-windows\:

# 1. Run unit & integration tests
cargo test --manifest-path phong-3-bao-tap-engine\Cargo.toml
cargo test --manifest-path phong-3-bao-tap-windows\Cargo.toml
cargo test --manifest-path phong-3-bao-tap-windows\Cargo.toml --features debug_hook

# 2. Strict Clippy gate (zero warnings / errors)
cargo clippy --manifest-path phong-3-bao-tap-engine\Cargo.toml --all-targets -- -D warnings
cargo clippy --manifest-path phong-3-bao-tap-windows\Cargo.toml --all-targets -- -D warnings
cargo clippy --manifest-path phong-3-bao-tap-windows\Cargo.toml --all-targets --features debug_hook -- -D warnings

# 3. Release build & engine benchmark
cargo build --release --manifest-path phong-3-bao-tap-windows\Cargo.toml
cargo test --release --manifest-path phong-3-bao-tap-engine\Cargo.toml -- --nocapture bench_
```

---

## Project Structure & Batch Details

### Batch 1 (Execute First) — Full Rebrand to `phong-3-bao-tap`
- **Directory & Package Rename:**
  - `vnkey-engine/` → `phong-3-bao-tap-engine/` (`Cargo.toml` package `phong-3-bao-tap-engine`, `[lib] name = "phong_3_bao_tap_engine"`, description updated, `Cargo.lock` regenerated).
  - `vnkey-windows/` → `phong-3-bao-tap-windows/` (`Cargo.toml` package `phong-3-bao-tap-windows`, `[[bin]] name = "phong-3-bao-tap"`, dependency `phong-3-bao-tap-engine = { path = "../phong-3-bao-tap-engine" }`, description updated, `Cargo.lock` regenerated).
  - `vnkey-windows/vnkey.manifest` → `phong-3-bao-tap-windows/phong-3-bao-tap.manifest` (`name="phong-3-bao-tap"`, `version="1.0.3.0"`, update `resources.rc`).
- **FFI & Internal Identifiers:**
  - `phong-3-bao-tap-engine/src/ffi.rs`: rename `vnkey_*` / `VnKeyEngine` exports to `p3bt_*` / `P3btEngine` (update `examples/trace_tone.rs`, `tests/integration.rs`, `src/lib.rs`).
  - `phong-3-bao-tap-windows/src/`:
    - Mutex: `Global\Phong3BaoTapInputMethod`
    - Hidden window class/title: `Phong3BaoTapHiddenWindow` / `Phong 3 Bão Táp`
    - OSD window class: `Phong3BaoTapOSD`
    - Window messages & tag: `WM_P3BT_OUTPUT`, `WM_P3BT_TRAY`, `WM_P3BT_SHOW_CONFIG`, `WM_P3BT_UPDATE_ICON`, `WM_P3BT_REREGISTER_HOTKEYS`, `P3BT_INJECTED_TAG` (`0x50334254` `"P3BT"`)
    - Config dir & fallbacks (`config.rs`): `%APPDATA%\phong-3-bao-tap`, `.unwrap_or("phong-3-bao-tap")`, `"p3bt-config-test-{}-{}"`
    - Registry auto-start value: `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\Phong3BaoTap`
    - Self-exe check (`send.rs`): `"phong-3-bao-tap.exe"`
    - Debug log (`debug_log.rs`): `%TEMP%\phong_3_bao_tap_debug` / `phong_3_bao_tap_debug.log` (matching stem)
    - UI, JS & Tray (`gui.rs`, `tray.rs`, `info.rs`, `blacklist.rs`, `converter.rs`, `hotkey.rs`, `app_charset.rs`): replace all `"VnKey"` titles/tray tooltips/labels with `"Phong 3 Bão Táp"`; rename `window.__vnkey_apply` → `window.__p3bt_apply`; change Config badge `"V"` → `"P3"` (keep tray `v.ico`/`e.ico` as `V`/`E` for Việt/English); in `info.rs`, update `Tác giả` to `"Phong 3 Bão Táp (fork mã nguồn mở GPL-3.0)"` and remove `vnkey.app`/`marixdev/vnkey` URL buttons & `"url"` IPC handler while preserving the standard-user UIPI notice.
- **Repo Metadata, Templates & CI:**
  - Update `.github/workflows/build.yml` (paths, `phong-3-bao-tap.exe`, artifact names, add `cargo test`, remove `marixdev`/SignPath `vnkey` slugs; strict `cargo clippy -- -D warnings` CI gate is enabled in Batch 3 once Clippy errors/warnings are cleared).
  - Update `README.md` (rebrand to `Phong 3 Bão Táp`, remove `vnkey.app`/`marixdev` Code Signing Policy/org links, keep GPL-3.0-or-later license & fork attribution), `CHANGELOG.md` (add top `## 1.0.3-p3bt — 2026-12-04` section for release notes extraction while keeping historical entries below), `tests/firefox_test.py`, `.github/ISSUE_TEMPLATE/bug_report.yml`, `.github/ISSUE_TEMPLATE/feature_request.yml`, `.github/PULL_REQUEST_TEMPLATE.md`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, and `SECURITY.md`.

### Batch 2 — Critical & Required Fixes
- **Charset Mapping Fix (`gui.rs` & shared tables):** Replace local 11-item `CS_IDS` / `cs_names` in `gui.rs` with `phong_3_bao_tap_engine::app_charset::{CS_IDS, CS_NAMES, cs_index, cs_value}` (fixing `VNU` `25`, `VNI Windows` `40`, `VNI Mac` `43`).
- **Handle Leak, Poison Panic & Cached Foreground Lookup (`blacklist.rs`, `hook.rs`, `config.rs`):**
  - Wrap Win32 `HANDLE` in an RAII `OwnedHandle` (`CloseHandle` on `Drop`).
  - Extract one `exe_from_hwnd(HWND)` helper for both foreground and cursor lookups.
  - Cache foreground `(valid: bool, hwnd: isize, exe: Option<String>, is_blacklisted: bool)` (using an explicit `valid: bool` flag so `HWND(0)` never collides with a sentinel) invalidated on foreground change or blacklist edits (`add`/`remove`/`pick`/`config::apply_config`). In `ll_keyboard_proc`, use `try_lock()` without marking the cache valid if lock contention occurs — yielding **0** `OpenProcess` calls and **0** heap allocations per steady-state keystroke, and zero `.unwrap()` panics. (Keep existing `is_vm_app()` ordering at `hook.rs:175` unchanged.)
- **Double-Byte Backspaces (`hook.rs`):** Pass `result.backspaces_bytes` to `send::send_output()` when `raw_bytes.is_some()` and `effective_cs` is `40 | 41 | 42 | 43`.
- **Macro Dialog Lifetime & Editor Backspace (`gui.rs`):**
  - In `handle_macro_import`, verify `IsWindow` + `MACRO_OPEN` **both** after `pick_evkey_open_file` (before `confirm_replace_macros`) **and** after `confirm_replace_macros` (before `backup_macros_if_exists` and `ENGINE` mutation), plus before `UiEvent::Eval`. In `handle_macro_export`, allow writing the already-confirmed file to disk and guard `eval_status` on `MACRO_OPEN`/`IsWindow`.
  - Keep native browser `Backspace` in `Gõ tắt` and pass `r.backspaces.saturating_sub(1)` from `vi_bs` (when `r.backspaces > 1`) with `Math.max(0, p - b)` in `window.__p3bt_apply`; emit `vi_reset` on `ArrowLeft`/`ArrowRight`/`ArrowUp`/`ArrowDown`/`Home`/`End`/`PageUp`/`PageDown`/`Delete`.
- **FFI Clippy Safety (`ffi.rs`):** Mark `p3bt_process`, `p3bt_backspace`, and `p3bt_add_macro` as `pub unsafe extern "C" fn` with `# Safety` docs.

### Batch 3 — Cleanup, Deduplication & Zero-Warning Clippy
- **Table & Helper Consolidation:**
  - Add `Charset::from_id(id: i32) -> Option<Charset>` on `Charset`, `app_charset::try_cs_name(id: i32) -> Option<&'static str>` (preserving `cs_name`'s `"UTF-8"` fallback while giving `main.rs`/`hotkey.rs` exact unknown-ID handling), and canonical `IM_NAMES` / `im_name`; remove duplicate tables/functions in `converter.rs`, `hotkey.rs`, `main.rs`, `hook.rs`, `ffi.rs` (preserving `converter.rs` `0..12` index semantics on `ConvSettings`). Keep `tray.rs`'s static `w!("...")` `PCWSTR` Win32 menu items.
  - `send_backspace()` delegates to `send_key(VK_BACK)`; merge shared logic in `send_backspaces_and_text` & `send_backspaces_and_raw`; extract hook output helper.
  - Extract `MacroTable::upsert_entry` in `macro_table.rs`; remove unused `vnlexi::VN_STD_CHAR_OFFSET`.
- **Dead Code & Unused Dependencies:**
  - Remove `PENDING_OUTPUT`, `WM_P3BT_OUTPUT`, `send_pending_output()`, and the unreachable `wnd_proc` `WM_P3BT_UPDATE_ICON` arm in `main.rs` (keeping the active `GetMessageW` loop handler since `hook.rs` uses `PostThreadMessageW`).
  - Remove unused `Win32_Graphics_Direct2D*`, `Win32_Graphics_DirectWrite`, `Win32_Graphics_Dxgi_Common`, `Foundation_Numerics`, and `Win32_UI_Controls` features from `phong-3-bao-tap-windows/Cargo.toml`.
- **WebView2 & Win32 Hygiene + Clippy Cleanliness:**
  - Add `ComAptGuard` (`CoInitializeEx`/`CoUninitialize`) to `webview.rs` (shared with `gui.rs`), and fix `webview.rs:71` with `std::ptr::without_provenance::<u16>(1)` (NOT `std::ptr::dangling`).
  - Escape JSON/HTML/JS via `serde_json::to_string` + HTML escaping in `app_charset.rs`, `blacklist.rs`, `converter.rs`, `hotkey.rs`.
  - Fix `osd.rs` extra `.to_vec()`, `converter.rs` `GlobalFree` on `GlobalLock` null, `engine.rs` `if_same_then_else`, `hook.rs` `[const { AtomicBool::new(false) }; 256]`, clear **all** Clippy warnings under `--all-targets -- -D warnings` (including `examples/` and `tests/`), and add the `cargo clippy -- -D warnings` gate to `.github/workflows/build.yml`.

---

## Code Style

```rust
struct OwnedHandle(HANDLE);

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe { let _ = CloseHandle(self.0); }
        }
    }
}
```

- Keep `unsafe` tightly scoped to Win32 FFI / raw-pointer boundaries with `// SAFETY:` comments.
- Zero `OpenProcess` calls, zero `.unwrap()`, and zero heap allocations on steady-state `WH_KEYBOARD_LL` keystrokes.
- Clean up all opened Win32 handles, GDI objects, and COM apartments cleanly.

---

## Testing Strategy

1. **Core & Windows Unit/Integration Tests:**
   - Pass all 44 `phong-3-bao-tap-engine` tests and 15 `phong-3-bao-tap-windows` tests after rebranding (preserving `test_info_contains_uipi_notice` and updating `dlog` test to `phong_3_bao_tap_debug`).
   - Add regression tests in **Batch 2** for: `gui`/`app_charset` alignment (`VNU = 25`, `VNI Windows = 40`, `VNI Mac = 43`), double-byte `effective_backspaces`, foreground `HWND` blacklist cache hit/invalidation, and `Gõ tắt` `vi_bs` adjustment + modal lifetime guard.
   - Add regression tests in **Batch 3** for: `Charset::from_id` roundtrip across all 19 charsets + invalid IDs, and `app_charset::try_cs_name` / `im_name`.
2. **Clippy & Build Gates:**
   - `cargo clippy --all-targets -- -D warnings` passes with 0 errors and 0 warnings on both crates (default and `--features debug_hook`) once Batch 3 finishes.
3. **Release & Benchmark Verification (vs. [tasks/v1/baseline-metrics.md](../v1/baseline-metrics.md)):**
   - Release binary `phong-3-bao-tap.exe` builds cleanly (`cargo build --release`) and `Engine::process()` stays within `≤10%` of baseline.

---

## Boundaries

- **Always:** Keep existing user-facing behavior (opens Config on launch, Vietnamese typing in `Gõ tắt`, standard-user UIPI notice), preserve `config.json`/`macros.txt` schema compatibility, keep `level="asInvoker" uiAccess="false"`, keep `Global\Phong3BaoTapInputMethod` single-instance semantics, keep 100% offline execution, preserve GPL-3.0-or-later license & fork attribution, and pass `cargo test` + `cargo clippy -- -D warnings`.
- **Ask first:** Adding any new external crate dependencies; removing any user-facing feature.
- **Never:** Reintroduce UAC/`runas`/`Win32_Security`, ship default-build keystroke logging, or retain upstream `VnKey` branding/URLs in runtime identifiers or UI.

---

## Success Criteria

- [ ] **Batch 1 (Execute First):** Directories, Cargo packages/libs/bin (`phong-3-bao-tap.exe`), FFI (`p3bt_*`), manifest, tray, UI, mutex, registry `Run`, `%APPDATA%\phong-3-bao-tap`, debug log, CI, templates, and docs fully rebranded to `phong-3-bao-tap` / `Phong 3 Bão Táp`; all tests pass.
- [ ] **Batch 2:** `VNU` (`25`), `VNI Windows` (`40`), and `VNI Mac` (`43`) map correctly; `blacklist.rs` uses RAII `OwnedHandle` + cached foreground `HWND` (0 `OpenProcess` calls per steady-state keystroke); double-byte charsets pass `backspaces_bytes`; `Gõ tắt` dialog lifetime & `vi_bs` fixed; `ffi.rs` functions marked `unsafe extern "C"`.
- [ ] **Batch 3:** Dead `PENDING_OUTPUT`/`WM_P3BT_OUTPUT` and unused `Cargo.toml` features removed; helpers deduplicated; WebView2 escaping + `ComAptGuard` fixed; `cargo clippy --all-targets -- -D warnings` passes with **0 warnings** on both crates (default + `--features debug_hook`).

---

## Out of Scope (Deferred)

- **Native Win32 Consolidated UI & Low-RAM Architecture (V3 / Batch 4):** Separated into [tasks/v3/SPEC.md](../v3/SPEC.md) for later implementation.
- **Automatic migration from legacy `%APPDATA%\VnKey` to `%APPDATA%\phong-3-bao-tap`:** Clean break per fork rebrand unless requested.
- **`MacroTable::load_from_json()`, `decode_evkey_bytes` (`is_multiple_of`/`as_chunks`), `hook.rs` `is_vm_app()` ordering, and 3 pre-existing skipped test stubs in `tests/integration.rs`:** Left untouched in V2.

---

## Open Questions

None.
