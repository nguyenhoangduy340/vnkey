# Task List: `phong-3-bao-tap` Simplification & Simple Telex Default (V4)

Source plan: [tasks/v4/plan.md](./plan.md) | Source spec: [tasks/v4/SPEC.md](./SPEC.md)

---

## Phase 1: Engine Crate (`phong-3-bao-tap-engine`) & Asset Cleanup

### Task 1: Relocate shared `CS_*`/`IM_*` catalogs and remove engine `app_charset` & `ede-fonts/`

**Description:** Move the shared charset catalog (`CS_IDS`, `CS_NAMES`, `try_cs_name`, `cs_index`, `cs_value`, dropping unused `cs_name`) into `charset/mod.rs` and the input-method catalog (`IM_NAMES`, `im_name`) into `input.rs`, relocate their unit tests, remove the five `p3bt_app_charset_*` exports from `ffi.rs` and `pub mod app_charset;` from `lib.rs`, and delete `phong-3-bao-tap-engine/src/app_charset.rs` and the `ede-fonts/` directory.

**Acceptance criteria:**
- [ ] `CS_IDS`, `CS_NAMES`, `try_cs_name`, `cs_index`, `cs_value` (with `Charset::Viqr = 10` and `Charset::Utf8Viqr = 11` intact) and unit test live in `phong-3-bao-tap-engine/src/charset/mod.rs`, and `IM_NAMES`, `im_name` and unit test live in `phong-3-bao-tap-engine/src/input.rs`.
- [ ] `phong-3-bao-tap-engine/src/ffi.rs` no longer exports `p3bt_app_charset_from_json`, `p3bt_app_charset_to_json`, `p3bt_app_charset_free_string`, `p3bt_app_charset_update`, or `p3bt_app_charset_get_current`.
- [ ] `phong-3-bao-tap-engine/src/app_charset.rs` and `ede-fonts/` are deleted, and `pub mod app_charset;` is removed from `phong-3-bao-tap-engine/src/lib.rs`.

**Verification:**
- [ ] Tests pass: `cargo test --manifest-path phong-3-bao-tap-engine\Cargo.toml --all-targets`
- [ ] Lint passes: `cargo clippy --manifest-path phong-3-bao-tap-engine\Cargo.toml --all-targets -- -D warnings`
- [ ] Manual check: Confirm `ede-fonts/` and `phong-3-bao-tap-engine/src/app_charset.rs` no longer exist on disk.

**Dependencies:** None

**Files likely touched:**
- `phong-3-bao-tap-engine/src/charset/mod.rs`
- `phong-3-bao-tap-engine/src/input.rs`
- `phong-3-bao-tap-engine/src/ffi.rs`
- `phong-3-bao-tap-engine/src/lib.rs`
- `phong-3-bao-tap-engine/src/app_charset.rs` (delete)
- `ede-fonts/` (delete directory)

**Estimated scope:** Medium (4 modified files + 1 deleted file/dir)

---

### Task 2: Remove `ede_mode` (`Tiếng Tây Nguyên`) from engine and FFI

**Description:** Remove `Options::ede_mode` from `lib.rs`, remove `try_ede`, `emit_ede_char`, and the `ede_mode` dispatch branch from `engine.rs`, and cleanly remove the `ede_mode: i32` parameter from `p3bt_set_options` and `p3bt_engine_set_options` in `ffi.rs`.

**Acceptance criteria:**
- [ ] `Options` in `phong-3-bao-tap-engine/src/lib.rs` no longer has `ede_mode`, and `engine.rs` no longer contains `try_ede`, `emit_ede_char`, or the `self.options.ede_mode` check in `dispatch_event`.
- [ ] `p3bt_set_options` and `p3bt_engine_set_options` in `phong-3-bao-tap-engine/src/ffi.rs` take 5 and 6 parameters respectively (no `ede_mode` parameter).
- [ ] All engine unit and integration tests compile and pass with zero Clippy warnings.

**Verification:**
- [ ] Tests pass: `cargo test --manifest-path phong-3-bao-tap-engine\Cargo.toml --all-targets`
- [ ] Lint passes: `cargo clippy --manifest-path phong-3-bao-tap-engine\Cargo.toml --all-targets -- -D warnings`
- [ ] Manual check: Grep `phong-3-bao-tap-engine/` for `ede_mode`, `try_ede`, `emit_ede_char` returns zero matches.

**Dependencies:** Task 1

**Files likely touched:**
- `phong-3-bao-tap-engine/src/lib.rs`
- `phong-3-bao-tap-engine/src/engine.rs`
- `phong-3-bao-tap-engine/src/ffi.rs`

**Estimated scope:** Small (3 files)

---

### Task 3: Remove `Viqr`/`MsVi` input methods and default engine to `SimpleTelex` with `TelexW`

**Description:** Remove `InputMethod::Viqr`, `InputMethod::MsVi`, and `VIQR_MAPPING` from `input.rs`, shrink `IM_NAMES` to `["Telex", "Simple Telex", "VNI"]`, map `b'W'` in `SIMPLE_TELEX_MAPPING` to `KeyEvType::TelexW` (keeping `[`/`]`/`{`/`}` unmapped as literal `WordBreak` chars), default `InputProcessor::new()` to `InputMethod::SimpleTelex`, drop `3`/`4` arms in `ffi.rs`, and update `tests/integration.rs` (including the 3 skipped `w` tests at lines 155–168 and new `SimpleTelex` coverage).

**Acceptance criteria:**
- [ ] `InputMethod` retains only `Telex`, `SimpleTelex`, `Vni`, and `UserDefined`; `IM_NAMES` has 3 entries (`["Telex", "Simple Telex", "VNI"]`); `ffi.rs` `p3bt_*_set_input_method` accepts only `0..=2`.
- [ ] `InputProcessor::new()` (and `Engine::new()`) defaults to `InputMethod::SimpleTelex`, where `w → ư`, `ww → w`, `u/o/a + w → ư/ơ/ă`, and `[` / `]` / `{` / `}` stay literal characters.
- [ ] `tests/integration.rs` removes `InputMethod::Viqr`, implements the 3 previously skipped `w` tests (matching existing `process_telex_w` semantics), tests `SimpleTelex` standalone `w` + literal brackets + `Engine::new()` default, and keeps `Telex`, `Vni`, and `Charset::Viqr` (`10`) tests passing.

**Verification:**
- [ ] Tests pass: `cargo test --manifest-path phong-3-bao-tap-engine\Cargo.toml --all-targets`
- [ ] Lint passes: `cargo clippy --manifest-path phong-3-bao-tap-engine\Cargo.toml --all-targets -- -D warnings`
- [ ] Manual check: Confirm `phong-3-bao-tap-engine/Cargo.toml` retains `once_cell = "1"` and `KeyEvType::EscChar` (`VNE_COUNT = 20`) is unchanged.

**Dependencies:** Task 1, Task 2

**Files likely touched:**
- `phong-3-bao-tap-engine/src/input.rs`
- `phong-3-bao-tap-engine/src/ffi.rs`
- `phong-3-bao-tap-engine/tests/integration.rs`

**Estimated scope:** Medium (3 files)

---

### Checkpoint: After Tasks 1–3 (Engine Crate Complete)
- [ ] `cargo test --manifest-path phong-3-bao-tap-engine\Cargo.toml --all-targets` passes
- [ ] `cargo clippy --manifest-path phong-3-bao-tap-engine\Cargo.toml --all-targets -- -D warnings` passes
- [ ] `ede-fonts/` and `phong-3-bao-tap-engine/src/app_charset.rs` are deleted
- [ ] Note: `phong-3-bao-tap-windows` will fail to compile until Tasks 4–6 complete the Windows migration

---

## Phase 2: Windows App (`phong-3-bao-tap-windows`) — UI, Hook & Core

### Task 4: Update `gui.rs` and `tray.rs` for v4 removals, 3-button tool row, and `SimpleTelex` default

**Description:** Update `gui.rs` and `tray.rs` to import relocated helpers from `phong_3_bao_tap_engine::{charset, input}`, remove all `Tiếng Tây Nguyên` (`ede_mode`), `Chuyển mã`, `Bảng mã theo app`, `VIQR` input method, and `MS Vietnamese` controls/menu items, make `ID_CHK_SPELL..=ID_CHK_AUTOSTART` contiguous (`103..=107`), rebalance `ConfigLayout` to 5 checkboxes and a single 3-button row (`Loại trừ`, `Gán phím`, `Gõ tắt...`), default `load_config_view_state` fallback `im` to `1`, and update `gui.rs` layout/mapping tests.

**Acceptance criteria:**
- [ ] `gui.rs` has 5 contiguous option checkboxes (`chk_options: [RectPx; 5]`), 3 balanced single-row tool buttons (`btn_tools: [RectPx; 3]`), fallback `im = 1`, and updated `ConfigLayout` + `DrawTextW` fit unit tests.
- [ ] `tray.rs` `Kiểu gõ` submenu contains only `Telex`, `Simple Telex`, and `VNI` (using explicit ID matching instead of `IDM_IM_TELEX + im as u16`), `Tùy chọn` omits `Tiếng Tây Nguyên`, main menu omits `Chuyển mã` and `Bảng mã theo app`, and `Bảng mã` retains all 12 charsets including `IDM_CS_VIQR`.
- [ ] Neither `gui.rs` nor `tray.rs` references `ede_mode`, `converter`, `app_charset`, `IDM_IM_VIQR`, or `IDM_IM_MSVI`.

**Verification:**
- [ ] Manual check: Inspect `ConfigLayout::compute(96)` and `ConfigLayout::compute(144)` math to verify equal 3-button row widths (`~92px` at 96 DPI) with no overlap.
- [ ] Build/test deferred to Checkpoint 2 (immediately after Task 6 finishes decoupling `main.rs`/`config.rs`).

**Dependencies:** Task 1, Task 2, Task 3

**Files likely touched:**
- `phong-3-bao-tap-windows/src/gui.rs`
- `phong-3-bao-tap-windows/src/tray.rs`

**Estimated scope:** Small (2 files)

---

### Task 5: Update `hotkey.rs`, `hook.rs`, and `debug_log.rs` for v4 removals and `TelexW` observability

**Description:** Update `hotkey.rs` to import from `phong_3_bao_tap_engine::{charset, input}`, remove `HOTKEY_ID_CONVERT`, `CaptureTarget::Convert`, `conv_vk`/`conv_mods`, the convert row in `grp_common` (collapsing `HotkeyLayout` to 1 row), and `CONV_SETTINGS` coupling, replace `eprintln!` with `crate::dlog!` (binding errors as `_e`), and update `hotkey.rs` unit tests. Update `hook.rs` and `debug_log.rs` to remove `update_app_charset()` and `get_current_app_charset()` calls, simplify `effective_output_charset(macro_editor_active, default_cs)` (keeping Macro editor `0 = Unicode` and `blacklist::get_foreground_exe_cached()` for `send::update_backspace_method()`), log active `input_method` and `w`/`W` (`TelexW`/`ww`) results in `log_engine_result` under `debug_hook`, and update `hook.rs` tests.

**Acceptance criteria:**
- [ ] `hotkey.rs` `grp_common` contains only `Chuyển Việt/Anh:`, `custom_combo_entries()` lists only the 12 charsets + 3 input methods (`Telex`, `Simple Telex`, `VNI`), zero `eprintln!` calls remain, and `hotkey.rs` unit tests match the 1-row layout.
- [ ] `hook.rs` no longer references `crate::app_charset`, `effective_output_charset(macro_editor_active, default_cs)` forces `0` when `macro_editor_active` is `true` and returns `default_cs` otherwise, and `send::update_backspace_method()` still updates on foreground change.
- [ ] `debug_log::log_engine_result` (and its `hook.rs` call site) logs active `input_method` and `w`/`W` (`TelexW` / `ww` revert) outcome under `--features debug_hook`, with zero unused-variable warnings when `debug_hook` is off.
- [ ] `hook.rs` unit tests (`test_self_vietnamese_gate_and_macro_editor_suppression`, `test_effective_backspaces_double_byte_vs_unicode_and_single_byte`) reflect the updated signature and pass once Task 6 compiles.

**Verification:**
- [ ] Manual check: Verify `dlog!` calls in `hotkey.rs` use `Err(_e)` or `#[cfg(feature = "debug_hook")]` and `debug_log.rs` builds cleanly in both default and `debug_hook` modes.
- [ ] Build/test deferred to Checkpoint 2 (immediately after Task 6 completes).

**Dependencies:** Task 1, Task 3

**Files likely touched:**
- `phong-3-bao-tap-windows/src/hotkey.rs`
- `phong-3-bao-tap-windows/src/hook.rs`
- `phong-3-bao-tap-windows/src/debug_log.rs`

**Estimated scope:** Small (3 files)

---

### Task 6: Update `main.rs`, `config.rs`, and `Cargo.toml`, and delete Windows `converter.rs` & `app_charset.rs`

**Description:** Update `main.rs` (`EngineState::new()` defaults to `InputMethod::SimpleTelex` with `input_method: 1` and `auto_non_vn_restore: false`; `set_input_method` normalizes `< 0` or `> 2` to `1` before storing `self.input_method`; remove `ede_mode`, `HOTKEY_ID_CONVERT`, `mod converter;`, `mod app_charset;`; add `dlog!` tracing on fallback), update `config.rs` (`ConfigFile` drops `ede_mode`, `conv_*`, `hk_conv_*`, `conv_hotkey_*`, `app_charsets`; default `input_method = 1`; prune obsolete `HkKind::Im` hotkeys with `im_name(id).is_none()` and rewrite `config.json` when `input_method` normalized or hotkeys pruned; update tests), remove `Win32_System_DataExchange` and `Win32_System_Memory` from `phong-3-bao-tap-windows/Cargo.toml`, and delete `converter.rs` and `app_charset.rs`.

**Acceptance criteria:**
- [ ] `phong-3-bao-tap-windows/src/converter.rs` and `phong-3-bao-tap-windows/src/app_charset.rs` are deleted, and `Win32_System_DataExchange` / `Win32_System_Memory` are removed from `phong-3-bao-tap-windows/Cargo.toml`.
- [ ] `EngineState::new()` and `ConfigFile::default()` default to `input_method = 1` (`SimpleTelex`) with `auto_non_vn_restore: false`; `set_input_method` normalizes unsupported IDs (`< 0` or `> 2`) to `1` before setting `self.input_method` and logs fallback under `debug_hook`.
- [ ] `config::load_from_dir` ignores/drops removed v3 JSON keys, preserves `input_method: 0` (`Telex`), normalizes `input_method: 3|4` to `1`, prunes `HkKind::Im` hotkeys with `im_name(id).is_none()`, rewrites `config.json` when normalized/pruned, and all `config.rs` + crate tests pass.

**Verification:**
- [ ] Tests pass (default): `cargo test --manifest-path phong-3-bao-tap-windows\Cargo.toml --all-targets`
- [ ] Tests pass (`debug_hook`): `cargo test --manifest-path phong-3-bao-tap-windows\Cargo.toml --all-targets --features debug_hook`
- [ ] Lint passes (default): `cargo clippy --manifest-path phong-3-bao-tap-windows\Cargo.toml --all-targets -- -D warnings`
- [ ] Lint passes (`debug_hook`): `cargo clippy --manifest-path phong-3-bao-tap-windows\Cargo.toml --all-targets --features debug_hook -- -D warnings`

**Dependencies:** Task 4, Task 5

**Files likely touched:**
- `phong-3-bao-tap-windows/src/main.rs`
- `phong-3-bao-tap-windows/src/config.rs`
- `phong-3-bao-tap-windows/Cargo.toml`
- `phong-3-bao-tap-windows/src/converter.rs` (delete)
- `phong-3-bao-tap-windows/src/app_charset.rs` (delete)

**Estimated scope:** Medium (5 files)

---

### Checkpoint: After Tasks 4–6 (Windows App Complete)
- [ ] `cargo test --manifest-path phong-3-bao-tap-windows\Cargo.toml --all-targets` passes (both default and `--features debug_hook`)
- [ ] `cargo clippy --manifest-path phong-3-bao-tap-windows\Cargo.toml --all-targets -- -D warnings` passes (both default and `--features debug_hook`)
- [ ] `phong-3-bao-tap-windows/src/converter.rs` and `phong-3-bao-tap-windows/src/app_charset.rs` are deleted
- [ ] Review with human before final polish/release build if needed

---

## Phase 3: Documentation & Final Verification

### Task 7: Update `README.md` (v3+v4 cleanup) and run static grep + release size verification

**Description:** Update `README.md` to match both v3 native Win32 architecture (`ui_win32.rs`, `macro_gui.rs`, `debug_log.rs`, removing `WebView2`, `webview.rs`, `info.rs`) and v4 removals/defaults (`Kiểu gõ`: Telex, Simple Telex [mặc định], VNI; remove `Tiếng Tây Nguyên (Êđê)`, `Chuyển đổi bảng mã clipboard & văn bản`, `bảng mã theo ứng dụng`, and `converter.rs`), then run a repo-wide static leftover search, full test & Clippy suites on both crates, and verify the release binary builds smaller than the v3 baseline (`679,424` bytes).

**Acceptance criteria:**
- [ ] `README.md` accurately documents the native Win32 UI and v4 `Kiểu gõ` (`Telex`, `Simple Telex`, `VNI`), `Tùy chọn`, `Công cụ`, and project files without referencing removed v3/v4 items.
- [ ] Repo-wide grep finds zero unintended references to `ede_mode`, `try_ede`, `emit_ede_char`, `app_charset`, `APP_CHARSETS`, `converter`, `HOTKEY_ID_CONVERT`, `InputMethod::Viqr`, `InputMethod::MsVi`, `VIQR_MAPPING`, `IDM_IM_VIQR`, `IDM_IM_MSVI`, `conv_from`, `conv_to`, or `hk_conv`.
- [ ] All engine and Windows test suites, `-D warnings` Clippy checks (default + `--features debug_hook`), and the release build succeed, with `phong-3-bao-tap-windows\target\release\phong-3-bao-tap.exe` strictly smaller than `679,424` bytes.

**Verification:**
- [ ] Static scan: `Get-ChildItem -Recurse -Include *.rs,README.md phong-3-bao-tap-engine,phong-3-bao-tap-windows,README.md | Select-String -Pattern 'ede_mode|try_ede|emit_ede_char|app_charset|APP_CHARSETS|converter|HOTKEY_ID_CONVERT|InputMethod::Viqr|InputMethod::MsVi|VIQR_MAPPING|IDM_IM_VIQR|IDM_IM_MSVI|conv_from|conv_to|hk_conv'` returns 0 matches.
- [ ] Engine tests & Clippy: `cargo test --manifest-path phong-3-bao-tap-engine\Cargo.toml --all-targets` and `cargo clippy --manifest-path phong-3-bao-tap-engine\Cargo.toml --all-targets -- -D warnings` pass.
- [ ] Windows tests & Clippy: `cargo test` and `cargo clippy --all-targets -- -D warnings` pass with default features and `--features debug_hook`.
- [ ] Release build & size check: `cargo build --release --manifest-path phong-3-bao-tap-windows\Cargo.toml` succeeds and `(Get-Item phong-3-bao-tap-windows\target\release\phong-3-bao-tap.exe).Length -lt 679424` is `True`.

**Dependencies:** Task 3, Task 6

**Files likely touched:**
- `README.md`

**Estimated scope:** Small (1 file + full-repo verification)

---

### Checkpoint: After Task 7 (Complete & Release-Ready)
- [ ] All acceptance criteria in `tasks/v4/SPEC.md` and `tasks/v4/todo.md` are met
- [ ] Both Cargo crates build, test, and pass Clippy (`-D warnings`) cleanly
- [ ] Release binary built, verified `< 679,424` bytes, and ready for final manual smoke check
