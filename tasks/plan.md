# Implementation Plan: VnKey Windows Hardening & EVKey Auto-Text

Source spec: [SPEC.md](../SPEC.md)  
Revision note: *(updated after dual agent review — aligned `Boundaries`, `Out of Scope`, `webview.rs` owner `HWND`, and `WordBreak`/backup/dialog/trigger details with `SPEC.md` and `tasks/todo.md`)*

## Overview
Deliver all three V1 upgrades on the `dev` branch for **VnKey on Windows** (`vnkey-windows` + shared `vnkey-engine`) while preserving existing behavior against the `snapshot-28-11-16-46` (`b75cdc0`) baseline within a **≤10% performance margin**:
1. **Function (b):** Complete removal of Windows Admin-privilege/UAC features and `Win32_Security`.
2. **Function (c):** Compile-time `debug_hook` feature gate removing `%TEMP%\vnkey_debug` keystroke logging and prep-work allocations from default/release builds.
3. **Function (a):** EVKey `key||value` replace-import & export via native Win32 dialogs, `2,048` macro cap, atomic `%APPDATA%\VnKey\macros.txt` storage with `serde_json` migration from `config.json`, paginated/searchable WebView2 `Gõ tắt` UI with incremental IPC, rendered-char macro matching, `auto_non_vn_restore: false` on Windows, Vietnamese-mode-only Space/punctuation/Enter/Tab triggers, and the digit-safe capitalization matrix.

## Dependency Graph

```text
Task 1 (Tag snapshot-28-11-16-46 & capture baseline metrics)
  │
  ├──► Task 2 (Function b: Admin removal in vnkey-windows)
  │       │
  │       └──► Task 3 (Function c: debug_hook feature gate in vnkey-windows)
  │               │
  │               ├──► Task 6 (config.rs serde_json migration & macros.txt + main.rs auto_non_vn_restore=false)
  │               │       │
  │               │       └──► Task 8 (Gõ tắt WebView2 UI, incremental IPC, native Open/Save dialogs)
  │               │
  │               └──► Task 7 (hook.rs Enter/Tab/viet_mode/!shift triggers)
  │
  └──► Task 4 (vnkey-engine MacroTable: 2048 cap, EVKey || parser/serializer, lookup_lower)
          │
          └──► Task 5 (vnkey-engine Engine: rendered-char match, casing matrix, reset/triggers, bytes)
                  │
                  └──► (feeds Tasks 6, 7, 8) ──► Task 9 (Side-by-side regression & ≤10% perf verification)
```

## Architecture Decisions
- **Keep `vnkey-engine` `Options::default().auto_non_vn_restore` intact:** Override `auto_non_vn_restore: false` strictly in `vnkey-windows/src/main.rs` (`EngineState::new()`) so non-Windows consumers and existing `vnkey-engine` tests (`test_telex_w_non_vn_guard`) remain green.
- **Keep `serde_json` scoped to `vnkey-windows`:** Use `vnkey-windows`'s existing `serde_json` dependency in `config.rs` for safe legacy `config.json` migration/save, keeping `vnkey-engine` dependency-free (`once_cell` only).
- **Decouple `macros.txt` from `config.json`:** Store macros in `%APPDATA%\VnKey\macros.txt` (EVKey `key||value` format) with atomic temp+rename writes so `Ctrl+Shift` mode toggles never rewrite 2,048 macros or stall `ENGINE.lock()` in the keyboard hook.
- **Zero-allocation hot paths:** Use a reusable scratch buffer in `Engine` + zero-alloc `MacroTable::lookup_lower()`, and gate all `debug_log` calls *and* prep work (`timer_start`, `get_foreground_exe_cached`, `utf8_text` alloc) behind `#[cfg(feature = "debug_hook")]`.
- **Preserve FFI & existing `MacroTable` API:** Keep `load_from_text`, `to_text`, and `lookup()` unchanged for `vnkey-engine/src/ffi.rs` and `integration.rs`.
- **Scope, Boundaries & Offloaded Details *(updated after dual agent review)*:** Strict Windows-only V1 (`vnkey-macos/`, `vnkey-fcitx5/`, `vnkey-ibus/` untouched; VNI collisions & elevated UIPI windows out of scope); 100% offline with zero network calls; no new third-party crates (`Win32_UI_Controls_Dialogs` only); conditional `macros.txt.bak` backup (only if `macros.txt` exists) and temp-table validation before replace confirmation. Exact `Commands`, `Project Structure`, `Testing Strategy`, and `Success Criteria` checklists live in [SPEC.md](../SPEC.md) and [tasks/todo.md](todo.md).

## Task List

See [tasks/todo.md](todo.md) for detailed acceptance criteria, verification commands, and file lists.

### Phase 1: Baseline & Security Hardening (Functions b & c)
- [x] Task 1: Tag `snapshot-28-11-16-46` baseline and record reference binary/perf metrics
- [x] Task 2: Remove all Windows Admin-privilege code, UI, and `Win32_Security` (Function b)
- [x] Task 3: Gate `debug_log` and all hook/send prep work behind `debug_hook` feature (Function c)

### Checkpoint 1: Foundation & Hardening
- [x] Baseline tagged at `b75cdc0`, Admin features removed, default & `--features debug_hook` builds pass with zero rustc compiler warnings and zero new clippy warnings *(updated after dual agent review)*

### Phase 2: Core Auto-Text Engine (`vnkey-engine`)
- [x] Task 4: Upgrade `MacroTable` to 2,048 cap, EVKey `||` parser/serializer, and `lookup_lower`
- [x] Task 5: Upgrade `Engine` rendered-char macro expansion, capitalization matrix, triggers, and multi-byte backspaces

### Checkpoint 2: Engine Parity & New Macro Behavior
- [x] All existing + new `vnkey-engine` tests (including `evkmacro.txt` categories, `T2`/`Mãi2`, triggers, and `wwin`) pass

### Phase 3: Windows Persistence, Hook Triggers & `Gõ tắt` UI (`vnkey-windows`)
- [x] Task 6: Migrate `config.rs` to `serde_json`, add atomic `macros.txt` persistence/migration, and set `auto_non_vn_restore: false`
- [x] Task 7: Route `VK_RETURN` & `VK_TAB` macro triggers in `hook.rs` (`viet_mode` & `!shift` guarded)
- [x] Task 8: Upgrade `Gõ tắt` WebView2 UI (search, pagination, incremental IPC, `vi_key` guard) and native Win32 Import/Export

### Checkpoint 3: Full Windows Build & Unit Tests
- [x] `cargo test` passes for `vnkey-engine` and `vnkey-windows`, `cargo clippy` produces zero new warnings (pre-existing untouched), both default and `--features debug_hook` release builds succeed

### Phase 4: Side-by-Side Regression & ≤10% Performance Verification
- [x] Task 9: Run side-by-side performance benchmarks, binary checks, and regression verification against `snapshot-28-11-16-46` *(automated benchmarks/size/idle RAM/CPU complete; interactive desktop typing deferred to manual check)*

### Checkpoint 4: Final Sign-Off
- [ ] All `SPEC.md` Success Criteria met within ≤10% performance budget *(automated budget confirmed; interactive desktop smoke tests pending)*

## Risks and Mitigations
| Risk | Impact | Mitigation |
|---|---|---|
| `Shift+Enter` / `Shift+Tab` clobbered by `SendInput` `Shift+Left` | High | Gate Enter/Tab macro expansion on `!shift` in `hook.rs`; reset & pass through when Shift is held |
| Non-macro Enter/Tab calling `soft_reset()` lets Backspace restore old word | High | Hard `reset()` in `engine.rs` for `CharType::Reset` when `key_code != 0x20` (preserving Space `soft_reset()`) |
| `MacroTable::add()` rejects existing-key update at 2,048 cap | Medium | Check `self.lookup.contains_key(&lower_key)` before `len() >= MAX_MACRO_ENTRIES` |
| `T2`/`Mãi2` misclassified as ALL CAPS due to digit non-lowercase chars | Medium | Count `char::is_uppercase()` explicitly (`upper_count == 1 && first_is_upper` → `FirstUpper`) |
| Legacy `config.json` with `\"` breaks during migration | Medium | Parse & write `config.json` via `serde_json`; back up to `config.json.bak` before stripping `"macros"` |
| `Gõ tắt` `vi_key` self-expands punctuation inside the macro editor | Medium | Force `macro_enabled = false` inside `handle_macro_ipc`'s `vi_key` branch; add `MACRO_OPEN` guard and reject `WordBreak`/whitespace/`\r`/`\n`/`||` keys (`skipped_invalid_key`) *(updated after dual agent review)* |
| `GetOpenFileNameW`/`GetSaveFileNameW` mutates process CWD or lacks modal parent | Low | Pass `OFN_NOCHANGEDIR` and expose WebView2 owner `HWND` from `webview.rs`; validate into temp `MacroTable` before replace confirmation & conditional `macros.txt.bak` *(updated after dual agent review)* |
| `VK_RETURN`/`VK_TAB` ordering or `Escape` expansion | High | Keep `\r`/`\t` out of `ProcessResult::output`, emit `send_key()`/`call_next` strictly after `send_output()`, and exclude `0x1B` *(updated after dual agent review)* |
| `snapshot-28-11-16-46` has no `bench_` test and caps at 1,024 | Low | Run identical standalone/copied micro-benchmark against `snapshot-28-11-16-46` (1,024) and `dev` (1,024 & 2,048) |

## Open Questions
None.
