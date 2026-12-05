# Implementation Plan: `phong-3-bao-tap` Simplification & Simple Telex Default (V4)

Source spec: [tasks/v4/SPEC.md](./SPEC.md)

## Overview

Simplify and lighten `phong-3-bao-tap` (`phong-3-bao-tap-engine` and `phong-3-bao-tap-windows`) for daily personal Windows use by removing four unused features end-to-end — `Tiếng Tây Nguyên` (`ede_mode` and `ede-fonts/`), `Chuyển mã` (`converter.rs` and clipboard hotkey), `Bảng mã theo app` (`app_charset` state, UI, hook lookup, and FFI exports), and unused input methods (`InputMethod::Viqr`, `InputMethod::MsVi`) — while making `Simple Telex` (`1`) the default `Kiểu gõ` with built-in standalone `w → ư` (`KeyEvType::TelexW` in `SIMPLE_TELEX_MAPPING`, keeping `[`/`]`/`{`/`}` literal). All 12 `Bảng mã` options (including `Charset::Viqr = 10`), `Blacklist`, `Phím tắt` (global toggle + custom `Bảng mã`/`Kiểu gõ` hotkeys), and `Macro` remain intact.

## Architecture Decisions

- **Preserve canonical `InputMethod` numeric IDs (`0 = Telex`, `1 = SimpleTelex`, `2 = VNI`):** Rather than renumbering `SimpleTelex` to `0`, only the default changes from `0` to `1` across `InputProcessor::new()`, `EngineState::new()`, `ConfigFile::default()`, and `gui::load_config_view_state` fallback. Existing `config.json` files with `"input_method": 0` keep `Telex`.
- **Heal legacy `input_method` and obsolete `HkKind::Im` hotkeys on load:** `EngineState::set_input_method` normalizes any `im < 0 || im > 2` (including legacy `3`/`4`) to `(1, InputMethod::SimpleTelex)` *before* storing `self.input_method`. `config::apply_config` prunes `HkKind::Im` hotkeys where `im_name(id).is_none()` and flags `needs_rewrite` so `load_from_dir` atomically rewrites `config.json` when healed.
- **Relocate shared lookup catalogs before deleting `app_charset.rs`:** Move `CS_IDS`, `CS_NAMES`, `try_cs_name`, `cs_index`, `cs_value` (dropping unused `cs_name`) to `phong-3-bao-tap-engine/src/charset/mod.rs`, and move `IM_NAMES`, `im_name` to `phong-3-bao-tap-engine/src/input.rs`, preserving the boundary between `InputMethod::Viqr` (removed) and `Charset::Viqr = 10` (retained).
- **Clean v4 C FFI ABI removal:** Remove `ede_mode` from `p3bt_set_options` / `p3bt_engine_set_options`, remove all five `p3bt_app_charset_*` exports, and remove `3`/`4` arms from `p3bt_*_set_input_method`, since this fork targets `phong-3-bao-tap-windows` directly.
- **Built-in `W → ư` without UI toggle or global `auto_non_vn_restore`:** Mapping `b'W'` in `SIMPLE_TELEX_MAPPING` to `KeyEvType::TelexW` enables `w → ư`, `ww → w`, and `u/o/a + w → ư/ơ/ă` while leaving `[`/`]`/`{`/`}` as `WordBreak` literals and keeping `EngineState::new()` `auto_non_vn_restore: false`.
- **Keep `once_cell`, `KeyEvType::EscChar`, and `charset::convert` intact:** `once_cell = "1"` is actively used by `phong-3-bao-tap-engine/src/charset/data.rs` and `phong-3-bao-tap-engine/src/vnlexi.rs` (migrating to `std::sync::LazyLock` is out of scope per `SPEC.md`), and `EscChar`/`charset::convert` remain covered by existing engine tests.
- **Compact Win32 layout & `dlog!` safety:** `ConfigLayout` shrinks to 5 contiguous option checkboxes (`ID_CHK_SPELL..=ID_CHK_AUTOSTART`) and a balanced 3-button single tool row (`Loại trừ`, `Gán phím`, `Gõ tắt...`); `HotkeyLayout` collapses `grp_common` to 1 row (`Chuyển Việt/Anh:`). Replaced `eprintln!` calls and new `dlog!` fallback/pruning logs must bind unused error variables with `_` (e.g. `Err(_e)`) so non-`debug_hook` `-D warnings` builds stay warning-free.

## Dependency Graph

Because `phong-3-bao-tap-windows` depends on `phong-3-bao-tap-engine` via a separate Cargo manifest, foundations in `phong-3-bao-tap-engine` land first (Phase 1, verified independently), followed by Win32 UI/hook/core decoupling (Phase 2, ordered leaf-to-core so the Windows crate compiles cleanly at the end of Task 6), and documentation + full-repo release checks (Phase 3):

```text
Task 1 (Relocate CS_*/IM_* + delete engine app_charset.rs & ede-fonts/)
   ├──► Task 2 (Remove ede_mode from engine & FFI)
   │       └──► Task 3 (Remove Viqr/MsVi + SimpleTelex default & TelexW + tests)
   │               │
   │       [Checkpoint 1: Engine Crate Builds, Tests, Clippy Clean]
   │               │
   ├───────────────┼──► Task 4 (Update gui.rs & tray.rs)
   │               │       │
   └───────────────┴──► Task 5 (Update hotkey.rs & hook.rs)
                           │
                           ▼
                       Task 6 (Update main.rs, config.rs, Cargo.toml + delete converter.rs & app_charset.rs)
                           │
                   [Checkpoint 2: Windows Crate Builds, Tests, Clippy Clean (default + debug_hook)]
                           │
                           ▼
                       Task 7 (Update README.md + static leftover scan + release build)
                           │
                   [Checkpoint 3: Complete & Release-Ready]
```

## Task List

See [tasks/v4/todo.md](./todo.md) for detailed acceptance criteria, exact files touched, dependencies, and verification commands.

### Phase 1: Engine Crate (`phong-3-bao-tap-engine`) & Asset Cleanup
- [x] Task 1: Relocate shared `CS_*`/`IM_*` catalogs and remove engine `app_charset` & `ede-fonts/`
- [x] Task 2: Remove `ede_mode` (`Tiếng Tây Nguyên`) from engine and FFI
- [x] Task 3: Remove `Viqr`/`MsVi` input methods and default engine to `SimpleTelex` with `TelexW`

### Checkpoint 1: Engine Crate Complete
- [x] `cargo test --manifest-path phong-3-bao-tap-engine\Cargo.toml --all-targets` passes
- [x] `cargo clippy --manifest-path phong-3-bao-tap-engine\Cargo.toml --all-targets -- -D warnings` passes with zero warnings
- [x] `ede-fonts/` and `phong-3-bao-tap-engine/src/app_charset.rs` are deleted

### Phase 2: Windows App (`phong-3-bao-tap-windows`) — UI, Hook & Core
- [ ] Task 4: Update `gui.rs` and `tray.rs` for v4 removals, 3-button tool row, and `SimpleTelex` default
- [ ] Task 5: Update `hotkey.rs`, `hook.rs`, and `debug_log.rs` to remove `Chuyển mã` hotkey, per-app charset lookup, `eprintln!`, and log `input_method`/`TelexW` behavior
- [ ] Task 6: Update `main.rs`, `config.rs`, and `Cargo.toml`, and delete Windows `converter.rs` & `app_charset.rs`

### Checkpoint 2: Windows Crate Compiles & Passes Tests
- [ ] `cargo test --manifest-path phong-3-bao-tap-windows\Cargo.toml --all-targets` passes (default and `--features debug_hook`)
- [ ] `cargo clippy --manifest-path phong-3-bao-tap-windows\Cargo.toml --all-targets -- -D warnings` passes (default and `--features debug_hook`)
- [ ] Fresh startup defaults to `Simple Telex` (`1`); legacy `input_method: 3|4` and obsolete `HkKind::Im` hotkeys heal to `1` and rewrite `config.json` while `0` preserves `Telex`

### Phase 3: Documentation & Final Verification
- [ ] Task 7: Update `README.md` (v3+v4 drift cleanup) and run static grep, release build, and size check

### Checkpoint 3: Complete
- [ ] All `cargo test`, `cargo clippy -- -D warnings`, and release build checks pass on both crates
- [ ] Release `phong-3-bao-tap-windows\target\release\phong-3-bao-tap.exe` is smaller than the v3 baseline (`679,424` bytes)
- [ ] Repo-wide grep confirms zero unintended leftovers (`ede_mode`, `try_ede`, `app_charset`, `converter`, `HOTKEY_ID_CONVERT`, `InputMethod::Viqr`, `InputMethod::MsVi`)
- [ ] Ready for human review

## Risks and Mitigations

| Risk | Impact | Mitigation |
| --- | --- | --- |
| Temporarily broken `phong-3-bao-tap-windows` compilation between Phase 1 (Task 1) and Phase 2 (Task 6) due to removed engine exports (`app_charset`, `Options::ede_mode`, `Viqr`/`MsVi`) | Medium | Keep Phase 1 isolated to `phong-3-bao-tap-engine` (verified independently at Checkpoint 1) and order Phase 2 leaf-to-core (`gui.rs`/`tray.rs` → `hotkey.rs`/`hook.rs` → `main.rs`/`config.rs`/`Cargo.toml`) so the Windows crate compiles cleanly immediately at Task 6. |
| Changing `Engine::new()` / `EngineState::new()` default from `Telex` (`0`) to `SimpleTelex` (`1`) breaks tests assuming `[`/`]` map chars or `Telex` by default | Medium | Verify every test in `tests/integration.rs` and `phong-3-bao-tap-windows/src/*.rs`; existing `Telex` `[`/`]` tests already call `set_input_method(InputMethod::Telex)`, and `hook.rs:843` (`"aws"`) continues to work under `SimpleTelex` + `TelexW`. |
| Unverified assumptions in the 3 skipped `w` tests (`integration.rs:155-168`: `wwa`, consecutive `w`, `w` undo with tone) | Medium | Inspect `process_telex_w` (`engine.rs:1735-1794`) execution during Task 3 without modifying `process_telex_w` behavior (`SPEC.md` Ask first), and verify exact outputs via `cargo test`. |
| `dlog!` macro does not evaluate format args when `debug_hook` is disabled, causing unused-variable Clippy errors under `-D warnings` | Low | Follow `send.rs:353` convention (`Err(_e)`) or `#[cfg(feature = "debug_hook")]` blocks, and verify both default and `--features debug_hook` Clippy checks in Tasks 5–7. |
| `ConfigLayout` 3-button row or DPI scaling clips Vietnamese button labels (`Loại trừ`, `Gán phím`, `Gõ tắt...`) | Low | Split `(r1.w - inner_gap * 2) / 3` cleanly (~92px per button at 96 DPI) and assert `DrawTextW` width fit in `gui.rs` unit tests. |
| `tray.rs` unchecked-by-arithmetic selection (`IDM_IM_TELEX + im as u16`) wraps or breaks if `im` is out of range | Low | Replace arithmetic ID calculation with explicit `(u16, i32, PCWSTR)` matching (`*im_val == im`), matching `cs_items`. |

## Open Questions

- None. (`once_cell = "1"` stays in `phong-3-bao-tap-engine/Cargo.toml` per `SPEC.md`, `debug_log.rs` logs `input_method` + `TelexW` / `ww` behavior under `debug_hook`, Task 7 cleans both v3 and v4 drift in `README.md`, and Task 7 checks release `.exe` size against the `679,424`-byte v3 baseline.)
