# Spec: `phong-3-bao-tap` Simplification & Simple Telex Default — V4

- **Author:** Daniel Nguyen
- **Date:** 2026-12-05
- **Depends on:** [tasks/v3/SPEC.md](../v3/SPEC.md) (Native Win32 Compact UI & Low-RAM Architecture)
- **Source Brief:** [tasks/v4/concepts_brief.md](./concepts_brief.md)
- **Status:** implemented

---

## Objective

Simplify and lighten `phong-3-bao-tap` (`phong-3-bao-tap-engine` and `phong-3-bao-tap-windows`) for daily personal Windows use by removing four unused features end-to-end while changing `Simple Telex` to be the default input method with built-in standalone `W → ư`.

Specifically:
1. **Remove `Tiếng Tây Nguyên` (`ede_mode`)** across engine (`try_ede`, `emit_ede_char`, `Options::ede_mode`), Windows UI/tray/config, C FFI, and `ede-fonts/`.
2. **Remove `Chuyển mã` (`converter.rs`)** across Windows GUI, tray menu, clipboard hotkey (`HOTKEY_ID_CONVERT`), hotkey settings UI, config keys (`conv_*`, `hk_conv_*`), and converter-only Win32 Cargo features.
3. **Remove `Bảng mã theo app` (`app_charset`)** across Windows UI, foreground hook lookup, `APP_CHARSETS` state/config, and C FFI `p3bt_app_charset_*` exports, while relocating shared `CS_IDS` / `CS_NAMES` and `IM_NAMES` helpers to `charset/mod.rs` and `input.rs`.
4. **Remove unused `Kiểu gõ` (`InputMethod::Viqr` and `InputMethod::MsVi`)** across engine, Windows UI, tray menu, hotkeys, and C FFI, keeping `Telex` (`0`), `Simple Telex` (`1`), and `VNI` (`2`) intact.
5. **Default to `Simple Telex` with built-in `W → ư`:** Set `Simple Telex` (`1`) as the default `Kiểu gõ` across engine and Windows config/UI, map `W` in `SIMPLE_TELEX_MAPPING` to `KeyEvType::TelexW` (`w → ư`, `ww → w`, `u/o/a + w`) while keeping `[` / `]` / `{` / `}` as literal brackets and without adding any extra UI toggle.

---

## Tech Stack

- **Language:** Rust (edition 2021)
- **Engine Crate (`phong-3-bao-tap-engine` v1.0.3):** `once_cell = "1"` (used by `charset/data.rs` and `vnlexi.rs`; kept unless migrated to `std::sync::LazyLock` separately)
- **Windows App Crate (`phong-3-bao-tap-windows` v1.0.3):** `phong-3-bao-tap-engine` (path), `serde = "1"` (`derive`), `serde_json = "1"`, `windows = "0.58"`, `embed-resource = "3"`
  - **Removed `windows` features:** `Win32_System_DataExchange`, `Win32_System_Memory` (used exclusively by `converter.rs`)
  - **Retained `windows` features:** `Win32_Foundation`, `Win32_UI_WindowsAndMessaging`, `Win32_UI_Input_KeyboardAndMouse`, `Win32_UI_Shell`, `Win32_UI_Controls`, `Win32_UI_Controls_Dialogs`, `Win32_System_LibraryLoader`, `Win32_System_Threading`, `Win32_System_Console`, `Win32_Storage_FileSystem`, `Win32_Graphics_Gdi`

---

## Commands

Both crates have separate manifests (no root `Cargo.toml` workspace):

```powershell
# Engine unit + integration tests
cargo test --manifest-path phong-3-bao-tap-engine\Cargo.toml --all-targets

# Windows app tests (default and debug_hook feature)
cargo test --manifest-path phong-3-bao-tap-windows\Cargo.toml --all-targets
cargo test --manifest-path phong-3-bao-tap-windows\Cargo.toml --all-targets --features debug_hook

# Zero-warning lint checks
cargo clippy --manifest-path phong-3-bao-tap-engine\Cargo.toml --all-targets -- -D warnings
cargo clippy --manifest-path phong-3-bao-tap-windows\Cargo.toml --all-targets -- -D warnings
cargo clippy --manifest-path phong-3-bao-tap-windows\Cargo.toml --all-targets --features debug_hook -- -D warnings

# Release build
cargo build --release --manifest-path phong-3-bao-tap-windows\Cargo.toml
```

---

## Project Structure

- `ede-fonts/` — **Delete** entire directory (~46 `.ttf` Ede fonts).
- `phong-3-bao-tap-engine/src/`:
  - `app_charset.rs` — **Delete** after relocating `CS_IDS`, `CS_NAMES`, `try_cs_name`, `cs_index`, `cs_value` to `charset/mod.rs` and `IM_NAMES`, `im_name` to `input.rs` (drop `cs_name` if unused).
  - `lib.rs` — Remove `pub mod app_charset;` and `Options::ede_mode`; update crate doc comment.
  - `input.rs` — Remove `InputMethod::Viqr`, `InputMethod::MsVi`, and `VIQR_MAPPING`; set `SIMPLE_TELEX_MAPPING` `b'W'` to `KeyEvType::TelexW` (keeping `[`/`]`/`{`/`}` unmapped); set `InputProcessor::new()` default to `InputMethod::SimpleTelex`; house `IM_NAMES` and `im_name`.
  - `engine.rs` — Remove `try_ede`, `emit_ede_char`, and the `ede_mode` dispatch branch in `dispatch_event`.
  - `charset/mod.rs` — House `CS_IDS`, `CS_NAMES`, `try_cs_name`, `cs_index`, `cs_value` (preserving `Charset::Viqr = 10` and `Charset::Utf8Viqr = 11`).
  - `ffi.rs` — Clean v4 ABI removal: remove `ede_mode` parameter from `p3bt_set_options` and `p3bt_engine_set_options`, remove `p3bt_app_charset_*` exports, and remove `3`/`4` arms in `p3bt_*_set_input_method`.
  - `tests/integration.rs` — Remove `InputMethod::Viqr` usage; implement the 3 skipped `w` tests (`integration.rs:155-168`); add `SimpleTelex` standalone `w → ư`, `ww → w`, `u/o/a + w`, and literal `[`/`]`/`{`/`}` tests.
- `phong-3-bao-tap-windows/src/`:
  - `converter.rs` — **Delete**.
  - `app_charset.rs` — **Delete**.
  - `main.rs` — Default `EngineState::new()` to `InputMethod::SimpleTelex` (`input_method: 1`), keep `auto_non_vn_restore: false`, remove `ede_mode`, remove `HOTKEY_ID_CONVERT` handling, and normalize unsupported `im` (`< 0` or `> 2`) to `1` (`SimpleTelex`) *before* assigning `self.input_method` in `set_input_method`.
  - `config.rs` — Remove `ede_mode`, `conv_*`, `hk_conv_*`, `conv_hotkey_*`, and `app_charsets` from `ConfigFile` (`#[serde(default)]` ignores old keys on load and omits them on save); default `input_method` to `1`; prune obsolete `HkKind::Im` hotkeys (`im_name(id).is_none()`) and rewrite when normalized; update `config.rs` tests.
  - `hook.rs` — Remove `update_app_charset()` calls and per-app charset lookup; simplify `effective_output_charset(macro_editor_active, default_cs)` (Macro editor still forces `0 = Unicode`); keep `blacklist::get_foreground_exe_cached()` for `send::update_backspace_method()`.
  - `gui.rs` — Remove `Tiếng Tây Nguyên` checkbox (`chk_options` 6 → 5, contiguous IDs) and `Chuyển mã` / `Bảng mã theo app` buttons (`btn_tools` 5 → 3 in a balanced single row: `Loại trừ`, `Gán phím`, `Gõ tắt...`); update `load_config_view_state` fallback (`im = 1`) and `ConfigLayout` tests.
  - `tray.rs` — Remove `VIQR`, `MS Vietnamese`, `Tiếng Tây Nguyên`, `Chuyển mã`, and `Bảng mã theo app` menu items and command handlers while keeping `IDM_CS_VIQR` in `Bảng mã`.
  - `hotkey.rs` — Remove `CaptureTarget::Convert`, `HOTKEY_ID_CONVERT`, `conv_vk`/`conv_mods`, `grp_common` convert row (`HotkeyLayout` collapses `Chung` to 1 row), `CONV_SETTINGS`, and `HkKind::Im` entries beyond `Telex`/`SimpleTelex`/`VNI`; replace `eprintln!` with `dlog!`; update layout tests.
  - `debug_log.rs` — Add `dlog!` observability for legacy `input_method`/hotkey fallback and `TelexW` / `ww` behavior under `debug_hook`.
- `README.md` — Update documented features, `Kiểu gõ` defaults, and `Công cụ` list to match v4.

---

## Code Style

- Preserve existing `// SAFETY:` comments around all `unsafe` Win32/FFI blocks and keep `unsafe` tightly scoped.
- Preserve canonical numeric `InputMethod` IDs (`0 = Telex`, `1 = SimpleTelex`, `2 = VNI`) and explicit normalization before state mutation:

```rust
pub fn set_input_method(&mut self, im: i32) {
    let (normalized_id, method) = match im {
        0 => (0, InputMethod::Telex),
        1 => (1, InputMethod::SimpleTelex),
        2 => (2, InputMethod::Vni),
        _ => (1, InputMethod::SimpleTelex),
    };
    self.input_method = normalized_id;
    self.engine.set_input_method(method);
}
```

- Keep `ConfigLayout` / `HotkeyLayout` pure geometry structs (`compute(dpi)`) covered by unit tests so DPI scaling stays verifiable without launching Win32 windows.

---

## Testing Strategy

1. **Engine tests (`phong-3-bao-tap-engine`):**
   - Unit tests for relocated `CS_IDS` / `CS_NAMES` / `IM_NAMES` lookups (`try_cs_name`, `cs_index`, `cs_value`, `im_name`) and `InputProcessor::new()` defaulting to `InputMethod::SimpleTelex`.
   - Integration tests in `tests/integration.rs`: fill in the 3 skipped `w` tests (`155-168`), add `SimpleTelex` tests (`w → ư`, `ww → w`, `uw`/`ow`/`aw`, literal `[`/`]`/`{`/`}`), verify `Telex` and `VNI` remain intact, and verify `Charset::Viqr` (`10`) remains functional.
2. **Windows crate tests (`phong-3-bao-tap-windows`, default + `--features debug_hook`):**
   - `config.rs`: verify default `input_method == 1`, legacy `config.json` with removed keys (`ede_mode`, `conv_*`, `hk_conv_*`, `app_charsets`) loads cleanly and drops them on save, `input_method: 3|4` normalizes to `1` (`SimpleTelex`), `input_method: 0` stays `0` (`Telex`), and `HkKind::Im` hotkeys with `id >= 3` are pruned.
   - `gui.rs` and `hotkey.rs`: update layout/combo tests for 5 checkboxes, 3 tool buttons, 3 input methods (`0..=2`), and 1-row `grp_common`.
   - `hook.rs`: update `effective_output_charset` unit tests.
3. **Static & Binary Verification:**
   - Repo-wide grep confirming zero unintended leftovers (`ede_mode`, `try_ede`, `app_charset`, `converter`, `HOTKEY_ID_CONVERT`, `InputMethod::Viqr`, `InputMethod::MsVi`).
   - Zero-warning `cargo clippy --all-targets -- -D warnings` on both crates (and `--features debug_hook`).
   - Release build succeeds and produces a smaller `phong-3-bao-tap.exe` than v3.

---

## Boundaries

- **Always:**
  - Keep canonical IDs `0 = Telex`, `1 = SimpleTelex`, `2 = VNI` immutable across engine, FFI, `config.json`, tray, and hotkeys.
  - Keep all `Bảng mã` options (including `Charset::Viqr = 10`), `Blacklist`, `Phím tắt` (global toggle + `Bảng mã`/`Kiểu gõ` custom hotkeys), and `Macro` working.
  - Keep `level="asInvoker" uiAccess="false"`, offline execution, `auto_non_vn_restore: false` in Windows `EngineState::new()`, and zero Clippy warnings.
- **Ask first:**
  - Removing `KeyEvType::EscChar` (`VNE_COUNT` change) or `charset::convert` / `decode_*` from `phong-3-bao-tap-engine`.
  - Removing `once_cell` by migrating `charset/data.rs` and `vnlexi.rs` to `std::sync::LazyLock`.
  - Changing `process_telex_w` behavior for consonant + `w` (`"two"`) or `"wow"` revert.
- **Never:**
  - Add a UI checkbox/toggle for `W → ư` in `Simple Telex`.
  - Re-introduce `Tiếng Tây Nguyên`, `Chuyển mã`, `Bảng mã theo app`, `VIQR` input method, or `MS Vietnamese`.
  - Store unvalidated `3`/`4` `input_method` IDs in `EngineState` or silently swap `0` (`Telex`) and `1` (`SimpleTelex`).

---

## Success Criteria

- [x] `ede-fonts/`, `phong-3-bao-tap-engine/src/app_charset.rs`, `phong-3-bao-tap-windows/src/app_charset.rs`, and `phong-3-bao-tap-windows/src/converter.rs` are deleted.
- [x] `Tiếng Tây Nguyên`, `Chuyển mã`, `Bảng mã theo app`, `InputMethod::Viqr`, and `InputMethod::MsVi` are absent from the Windows Config dialog, Hotkey dialog, Tray menu, `config.json` output, and `ffi.rs`.
- [x] Fresh startup with no `config.json` defaults to `Simple Telex` (`input_method = 1`); legacy configs with `input_method: 3|4` heal to `1`, while `input_method: 0` preserves `Telex`.
- [x] In `Simple Telex`, typing `w` alone produces `ư`, `ww` reverts to `w`, `u/o/a + w` produces `ư/ơ/ă`, and `[` / `]` / `{` / `}` stay literal characters.
- [x] All `cargo test` and `cargo clippy --all-targets -- -D warnings` checks pass on both crates (default and `--features debug_hook`), and `cargo build --release --manifest-path phong-3-bao-tap-windows/Cargo.toml` succeeds.

---

## Out of Scope (Deferred)

- Collapsing `Bảng mã` down to a single Unicode option and stripping legacy charset tables (`TCVN3`, `VNI-Win`, `VISCII`, etc.) and `charset::convert` / `decode_*` from `phong-3-bao-tap-engine`.
- Removing `Telex` (`0`) from the Windows UI.
- Migrating `once_cell::sync::Lazy` in `charset/data.rs` and `vnlexi.rs` to `std::sync::LazyLock`.
- Changing `process_telex_w` quirks (`WordForm::C` + `w` `c1_offset` or `"wow"` revert) or enabling `auto_non_vn_restore` on Windows.

---

## Open Questions

- None blocking; confirm the defaults recorded under **Boundaries -> Ask first** (3-button single row in `ConfigLayout`, keeping `once_cell`, `EscChar`, and `charset::convert` intact for now) or flag any adjustments before planning.
