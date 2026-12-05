# `vnkey` v4 Simplification & Simple Telex Default

* **Author:** Daniel Nguyen
* **Date:** 2026-12-05

## Overview

Simplify and lighten the `vnkey` Windows Vietnamese IME (`phong-3-bao-tap-engine` and `phong-3-bao-tap-windows`) for daily personal use by removing four unused features end-to-end:

1. **Tiếng Tây Nguyên (`ede_mode`)** — engine handling (`try_ede`, `emit_ede_char`), UI checkbox/tray item, config key, and `ede-fonts/`.
2. **Chuyển mã (`converter.rs`)** — converter dialog, GUI button, tray item, global clipboard hotkey (`HOTKEY_ID_CONVERT`), hotkey UI controls, and `conv_*` / `hk_conv_*` config keys.
3. **Bảng mã theo app (`app_charset`)** — Windows per-app dialog, foreground hook lookup, and `APP_CHARSETS` state/config/FFI exports (while relocating shared `CS_IDS`/`CS_NAMES` and `IM_NAMES` lookup helpers).
4. **Unused `Kiểu gõ` (`InputMethod::Viqr`, `InputMethod::MsVi`)** — VIQR and MS Vietnamese mappings, UI/tray/hotkey/FFI arms, leaving `Telex`, `Simple Telex`, and `VNI` intact.

At the same time, make `Simple Telex` the default `Kiểu gõ` and build standalone `w → ư` (`TelexW` behavior with `ww → w`, `u/o/a + w`, while keeping `[` / `]` / `{` / `}` as literal brackets) directly into `Simple Telex` with no extra UI checkbox. All `Bảng mã` options, `Blacklist`, `Phím tắt`, and `Macro` stay intact.

## Analysis

Synthesized across all 7 Goldfish lenses (`egm-design`, `egm-codebase-details`, `egm-zoom-out`, `egm-comprehension`, `egm-implementation-readiness`, `egm-structural`, `egm-inventive-catalyst` — all completed).

### Resolved Architectural Decisions

1. **Windows `auto_non_vn_restore` stays `false` (`main.rs:64`)**
   * `EngineState::new()` keeps `auto_non_vn_restore: false` so `Telex` and `VNI` behavior on Windows does not change.
   * Because the user types `ww → w` intentionally for English `w`-words (such as `windows`), built-in `TelexW` (`w → ư` and `ww → w`) satisfies daily usage without enabling `auto_non_vn_restore` globally.

2. **`InputMethod` integer IDs remain stable; default moves to `1` (`SimpleTelex`)**
   * Canonical IDs stay fixed across the engine, `config.json`, tray menu, and `custom_hotkeys`: `0 = Telex`, `1 = SimpleTelex`, `2 = VNI`.
   * All four default sites (`InputProcessor::new()`, `EngineState::new()`, `ConfigFile::default()`, and `gui.rs:187`) move from `0` to `1` (`SimpleTelex`).
   * Existing `config.json` files with `"input_method": 0` keep `Telex` without an ID swap.
   * `EngineState::set_input_method` (`main.rs:83-94`) normalizes unsupported IDs (`< 0` or `> 2`, including legacy `3`/`4`) to `1` (`SimpleTelex`) *before* storing `self.input_method`.
   * `config::apply_config` (`config.rs:269-281`) prunes obsolete `HkKind::Im` hotkeys (`im_name(id).is_none()`), and `needs_rewrite` triggers a rewrite when normalizing legacy `input_method` or pruned hotkeys.

3. **Clean v4 removal in C FFI (`ffi.rs`)**
   * Because this fork is built solely for the Windows desktop app (`phong-3-bao-tap-windows`, which does not call `ffi.rs`), remove the `ede_mode` parameter from `p3bt_set_options` (`ffi.rs:147`) and `p3bt_engine_set_options` (`ffi.rs:366`), remove all five `p3bt_app_charset_*` exports (`ffi.rs:569-624`), and drop the `3` / `4` arms from `p3bt_*_set_input_method`.

### Major Implementation Details

* **Relocating shared lookup helpers & protecting `Charset::Viqr` (`M2`):**
  * Relocate `CS_IDS`, `CS_NAMES`, `try_cs_name`, `cs_index`, `cs_value` from `phong-3-bao-tap-engine/src/app_charset.rs` into `charset/mod.rs` (drop `cs_name` if unused after removing Windows `app_charset.rs`), and relocate `IM_NAMES` + `im_name` into `input.rs`. Then delete `app_charset.rs` in both crates and `pub mod app_charset;` in `lib.rs:11`.
  * Preserve `Charset::Viqr` (`10`), `Charset::Utf8Viqr` (`11`), and `IDM_CS_VIQR` (`260`) — only `InputMethod::Viqr` (`Kiểu gõ`) is removed, not `Bảng mã`.
  * Keep `blacklist::get_foreground_exe_cached()` (`blacklist.rs:177`) because `send::update_backspace_method()` (`send.rs:90`) depends on it; simplify `hook.rs:636-646` `effective_output_charset(macro_editor_active, default_cs)` so the Macro editor still forces Unicode (`0`).

* **`SimpleTelex` + `TelexW` behavior & tests (`M1`):**
  * Changing `SIMPLE_TELEX_MAPPING` `b'W'` (`input.rs:110`) from `HookAll` to `TelexW` provides `w → ư`, `ww → w`, and `u/o/a + w` while keeping `[` / `]` / `{` / `}` as literal `WordBreak` characters.
  * Preserve existing `process_telex_w` engine semantics, fill in the three empty `w` tests at `integration.rs:155-168`, and add `SimpleTelex` coverage (`w → ư`, `ww → w`, `u/o/a + w`, literal `[`/`]`/`{`/`}`, and `Telex` vs. `SimpleTelex` default behavior).

* **Win32 Config & Hotkey dialog layouts (`M3`):**
  * `ConfigLayout` (`gui.rs`) shrinks `chk_options` from 6 to 5 checkboxes (`ID_CHK_SPELL..=ID_CHK_AUTOSTART` contiguous IDs) and `btn_tools` from 5 buttons to 3 (`Loại trừ`, `Gán phím`, `Gõ tắt...`) arranged as a single balanced 3-button row (verify `DrawTextW` fit at 96 DPI and scaled DPIs).
  * `HotkeyLayout` (`hotkey.rs`) shrinks `grp_common` ("Chung") to 1 row (`Chuyển Việt/Anh:`), removing `lbl_conv`, `box_conv`, `btn_conv_set`, `btn_conv_clr`, `CaptureTarget::Convert`, `HOTKEY_ID_CONVERT`, and `CONV_SETTINGS` references, and updates layout unit tests.

* **Dead-weight pruning & observability (`M4`, `M5`, `M6`):**
  * Remove unused `once_cell` from `phong-3-bao-tap-engine/Cargo.toml` and verify/remove `converter.rs`-only Win32 clipboard features (`Win32_System_DataExchange`, `Win32_System_Memory`) from `phong-3-bao-tap-windows/Cargo.toml`.
  * Keep `KeyEvType::EscChar` (`VNE_COUNT = 20`) and `charset::convert` / `decode_*` in the engine to preserve `UserDefined` keymap indices and existing `charset` integration tests (`integration.rs:450-562`), unless explicitly pruned later.
  * Update `test_migrate_legacy_config_json` (`config.rs:480-535`) for dropped keys and legacy `input_method: 3|4` normalization; add `dlog!` tracing for fallback/pruning and replace `eprintln!` in `hotkey.rs` with `dlog!`.
  * Update stale comments and docs in `lib.rs:3`, `input.rs:2`, `ffi.rs`, and `README.md`, and run a repo-wide grep for `ede`, `viqr`, `msvi`, `ms_vi`, `app_charset`, `converter`, and `conv_` before finalizing deletions.

### TRIZ Inventive Contradictions & Resolutions

| Contradiction | TRIZ Principle | Resolution Without Compromise |
| --- | --- | --- |
| Making `SimpleTelex` default & removing `Viqr`/`MsVi` vs. preserving `config.json` and `custom_hotkeys` IDs | Intermediary + Beforehand Cushioning | Keep canonical IDs (`0=Telex, 1=SimpleTelex, 2=VNI`), change only the default to `1`, normalize `3`/`4` → `1`, prune invalid `HkKind::Im` hotkeys on load, and drop obsolete JSON keys via `#[serde(default)]`. |
| Building standalone `w → ư` into `SimpleTelex` vs. avoiding unintended UI toggles or changing `Telex`/`VNI` behavior | Extraction | Reuse `KeyEvType::TelexW` directly in `SIMPLE_TELEX_MAPPING` (keeping `[`/`]`/`{`/`}` literal) while leaving Windows `auto_non_vn_restore: false` untouched so `ww → w` handles English `w`-words cleanly. |
| Deleting `app_charset.rs`, `converter.rs`, `ede_mode` vs. keeping shared catalogs & balanced Win32 layout | Segmentation + Extraction | Move `CS_IDS`/`CS_NAMES`/`IM_NAMES` out of `app_charset.rs` into `charset/mod.rs` and `input.rs` before deleting `app_charset.rs`; rebalance `ConfigLayout` to 5 checkboxes and a 3-button tool row. |
| Removing `InputMethod::Viqr` & `converter.rs` vs. keeping `Bảng mã` intact | Segmentation | Enforce strict boundary between `Kiểu gõ` (`InputMethod::Viqr`, removed) and `Bảng mã` (`Charset::Viqr = 10`, `charset::from_utf8`, preserved). |

## Goals vs. Non-Goals

* **In-Scope Goals:**
  * Remove `Tiếng Tây Nguyên` (`ede_mode`, `try_ede`, `emit_ede_char`, UI/tray/config, and `ede-fonts/`).
  * Remove `Chuyển mã` (`converter.rs`, GUI button, tray item, `HOTKEY_ID_CONVERT`, hotkey UI/config keys).
  * Remove `Bảng mã theo app` (`phong-3-bao-tap-windows/src/app_charset.rs`, foreground hook lookup, `APP_CHARSETS` state/config), relocating shared `CS_IDS`/`CS_NAMES` and `IM_NAMES` helpers.
  * Remove `InputMethod::Viqr` and `InputMethod::MsVi` across engine, UI, tray, hotkeys, and FFI.
  * Cleanly remove `ede_mode` and `p3bt_app_charset_*` from `ffi.rs`.
  * Make `Simple Telex` (`1`) the default `Kiểu gõ` and map `W` in `SIMPLE_TELEX_MAPPING` to `KeyEvType::TelexW` while keeping `[` / `]` / `{` / `}` literal and adding tests.
* **Out-of-Scope Non-Goals:**
  * Removing `Bảng mã` options (including `Charset::Viqr = 10`), `Blacklist`, `Phím tắt` (other than removing the `Chuyển mã` hotkey row), or `Macro`.
  * Enabling `auto_non_vn_restore` on Windows or adding a new UI toggle for `W → ư`.
  * Removing `Telex` (`0`) or `VNI` (`2`) from `Kiểu gõ`.

## Alternatives Weighed

* **Separate UI checkbox for `W → ư` in `Simple Telex`:** Rejected by author; adds UI surface back into `Tùy chọn` when built-in `TelexW` behavior with literal `[` / `]` / `{` / `}` is desired.
* **Collapsing `Bảng mã` to a single Unicode mode and removing `Telex` from UI:** Deferred by author in favor of the four low-risk end-to-end removals plus the `Simple Telex` default and `W → ư` update.
* **Renumbering `SimpleTelex` to ID `0`:** Rejected during review because it silently swaps input methods for existing `config.json` and `custom_hotkeys` users; keeping `0=Telex, 1=SimpleTelex, 2=VNI` preserves compatibility.
* **Preserving C FFI `_reserved` parameter and `p3bt_app_charset_*` stubs:** Rejected by author because this fork is built solely for the Windows app.

## Key Decisions & Staging for Next Steps

All blockers from the Goldfish review are resolved:

* **Windows `auto_non_vn_restore`:** Keep `false` in `EngineState::new()`; `ww → w` handles English `w`-words.
* **Input method IDs & default:** Preserve `0=Telex, 1=SimpleTelex, 2=VNI`, set all 4 defaults to `1`, normalize `3`/`4` → `1` before storing, prune `id >= 3` hotkeys.
* **C FFI ABI (`ffi.rs`):** Clean removal of `ede_mode` parameter, `p3bt_app_charset_*` exports, and `3`/`4` input-method arms.
* **UI layout & minor cleanup:** 3-button single row in `ConfigLayout`, 1-row `grp_common` in `HotkeyLayout`, prune unused `once_cell` and `converter.rs`-only Windows Cargo features while retaining `EscChar` and `charset::convert` for existing test coverage.

Two-slice implementation staging for `/egm-draft`:

1. **Slice 1 (`phong-3-bao-tap-engine` & `ede-fonts/`):** Relocate `CS_*`/`IM_*` helpers; delete `app_charset.rs` and `ede-fonts/`; remove `ede_mode`, `Viqr`, `MsVi`, `ffi.rs` `ede_mode`/`p3bt_app_charset_*`; default `InputProcessor::new()` to `SimpleTelex` with `b'W' → KeyEvType::TelexW`; prune `once_cell`; fill in skipped `w` tests and add `SimpleTelex` tests.
2. **Slice 2 (`phong-3-bao-tap-windows` & Docs):** Delete `converter.rs` and `app_charset.rs`; update `main.rs`, `config.rs`, `hook.rs`, `tray.rs`, `gui.rs`, `hotkey.rs`, `Cargo.toml`, and `README.md`.
3. **Verification (both Cargo manifests):**
   * `cargo test --manifest-path phong-3-bao-tap-engine/Cargo.toml --all-targets`
   * `cargo test --manifest-path phong-3-bao-tap-windows/Cargo.toml --all-targets`
   * `cargo clippy --manifest-path phong-3-bao-tap-engine/Cargo.toml --all-targets -- -D warnings`
   * `cargo clippy --manifest-path phong-3-bao-tap-windows/Cargo.toml --all-targets -- -D warnings`
   * `cargo build --release --manifest-path phong-3-bao-tap-windows/Cargo.toml`
