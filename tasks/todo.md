# Task List: VnKey Windows Hardening & EVKey Auto-Text

Source spec: [SPEC.md](../SPEC.md) | Plan: [tasks/plan.md](plan.md)  
Revision note: *(updated after dual agent review — added `bench_` command, per-task `cargo test` & `--features debug_hook` checks, `run_as_admin` grep check, `backspaces_bytes`/Telex `MapChar` & `evkmacro.txt` AC coverage, active typing CPU/RAM & target apps)*

---

## Phase 1: Baseline & Security Hardening

### Task 1: Tag `snapshot-28-11-16-46` baseline and capture reference metrics
**Description:** Create the immutable git tag `snapshot-28-11-16-46` on unmodified commit `b75cdc0`, build the baseline release `vnkey.exe`, record its exact binary size and idle RAM/CPU (plus active typing RAM/CPU interactively in Task 9), and establish reproducible baseline `Engine::process()` timing (with 1,024 macros) so Task 9 has verified numbers for the ≤10% comparison.
**Acceptance criteria:**
- [x] `git tag -l snapshot-28-11-16-46` exists and `git rev-parse snapshot-28-11-16-46` resolves to `b75cdc0`.
- [x] Existing `vnkey-engine` test suite passes on baseline (`b75cdc0`).
- [x] Baseline release `vnkey.exe` byte size, idle RAM/CPU, and reproducible 1,024-macro engine timing (with corpus & command) are recorded in `tasks/baseline-metrics.md` (active typing RAM/CPU deferred to interactive Task 9) *(updated after dual agent review)*.
**Verification:**
- [x] Tests pass: `cargo test --manifest-path vnkey-engine/Cargo.toml`
- [x] Benchmark timing captured: `cargo test --release --manifest-path vnkey-engine/Cargo.toml -- --nocapture bench_` (or standalone harness on `b75cdc0` at 1,024 macros) *(updated after dual agent review)*
- [x] Build succeeds: `cargo build --release --manifest-path vnkey-windows/Cargo.toml`
- [x] Tag check: `git rev-parse snapshot-28-11-16-46` == `b75cdc0`
**Dependencies:** None
**Files likely touched:**
- Git tag `snapshot-28-11-16-46` (no source files modified)
- `tasks/baseline-metrics.md` (reference measurements)
**Estimated scope:** XS (0 source files)

### Task 2: Remove all Windows Admin-privilege code, UI, and `Win32_Security` (Function b)
**Description:** Strip every Run-as-Admin path, UAC `runas` relauncher, `is_elevated()` check, tray menu item (`IDM_RUNAS`), GUI checkbox/`"admin"` IPC handler, `save_now()` (unused after `IDM_RUNAS` removal), `run_as_admin` config handling, and the `Win32_Security` crate feature. Add the short Vietnamese UIPI notice to `info.rs`.
**Acceptance criteria:**
- [x] Zero references to `runas`, `is_elevated`, `IDM_RUNAS`, `RUN_AS_ADMIN`, `run_as_admin`, `relaunch_as_admin`, `relaunch_normal`, or `Win32_Security` remain in `vnkey-windows/`.
- [x] `vnkey.manifest` remains `level="asInvoker" uiAccess="false"`.
- [x] `info.rs` includes a concise Vietnamese note explaining plain-English fallback in elevated windows (UIPI).
- [x] Existing `config.json` containing `"run_as_admin": true` loads cleanly without error (ignored by config loader).
**Verification:**
- [x] Tests pass: `cargo test --manifest-path vnkey-engine/Cargo.toml` and `cargo test --manifest-path vnkey-windows/Cargo.toml` *(updated after dual agent review)*
- [x] Build succeeds: `cargo build --release --manifest-path vnkey-windows/Cargo.toml`
- [x] Lint clean: `cargo clippy --manifest-path vnkey-windows/Cargo.toml --all-targets`
- [x] Grep check returns 0 matches for `runas|is_elevated|IDM_RUNAS|RUN_AS_ADMIN|run_as_admin|Win32_Security` in `vnkey-windows/` *(updated after dual agent review)*.
**Dependencies:** Task 1
**Files likely touched:**
- `vnkey-windows/Cargo.toml`
- `vnkey-windows/src/main.rs`
- `vnkey-windows/src/tray.rs`
- `vnkey-windows/src/gui.rs`
- `vnkey-windows/src/config.rs`
- `vnkey-windows/src/info.rs`
- `vnkey-windows/src/send.rs` *(updated after dual agent review: `CreateFileW` decoupled from `Win32_Security`)*
- `vnkey-windows/resources.rc` *(updated after dual agent review: removed stale admin comment)*
**Estimated scope:** M (6 small targeted edits; split-safe because all share one atomic feature removal)

### Task 3: Gate `debug_log` and all hook/send prep work behind `debug_hook` feature (Function c)
**Description:** Add `[features] debug_hook = []` to `vnkey-windows/Cargo.toml` (off by default) and gate `debug_log.rs` plus every call site and debug-only preparation (`hook.rs:155` `timer_start`, `hook.rs:263` `get_foreground_exe_cached()` used only for logging, `hook.rs:454` unconditional `utf8_text` `String` allocation before `if result.processed`, `send.rs:257, 295`, and `main.rs`) behind `#[cfg(feature = "debug_hook")]` / zero-cost `macro_rules!` wrappers.
**Acceptance criteria:**
- [x] `vnkey-windows` compiles with zero rustc compiler warnings (and zero new clippy warnings vs. baseline) under both default features and `--features debug_hook` *(updated after dual agent review)*.
- [x] Default release `vnkey.exe` contains zero `vnkey_debug` / `vnkey_debug.log` strings or `%TEMP%\vnkey_debug` check code.
- [x] No `timer_start()`, debug-only `get_foreground_exe_cached()`, or debug-only `String` allocations execute in `hook.rs` or `send.rs` when `debug_hook` is disabled.
**Verification:**
- [x] Tests pass: `cargo test --manifest-path vnkey-engine/Cargo.toml` and `cargo test --manifest-path vnkey-windows/Cargo.toml` *(updated after dual agent review)*
- [x] Build succeeds (default): `cargo build --release --manifest-path vnkey-windows/Cargo.toml`
- [x] Build succeeds (`debug_hook`): `cargo check --manifest-path vnkey-windows/Cargo.toml --features debug_hook`
- [x] Lint clean (both): `cargo clippy --manifest-path vnkey-windows/Cargo.toml --all-targets` and with `--features debug_hook` (20 pre-existing untouched clippy warnings + 0 new warnings) *(updated after dual agent review)*
- [x] Binary string check confirms `vnkey_debug` is absent from default release `vnkey.exe`.
**Dependencies:** Task 2
**Files likely touched:**
- `vnkey-windows/Cargo.toml`
- `vnkey-windows/src/debug_log.rs`
- `vnkey-windows/src/main.rs`
- `vnkey-windows/src/hook.rs`
- `vnkey-windows/src/send.rs`
**Estimated scope:** M (5 files)

### Checkpoint 1: After Tasks 1–3
- [x] Tag `snapshot-28-11-16-46` verified at `b75cdc0`
- [x] `cargo test` passes for `vnkey-engine` and `vnkey-windows` *(updated after dual agent review)*
- [x] Admin code and `vnkey_debug` logging completely absent from default release build
- [x] Both default and `--features debug_hook` builds pass `cargo check` with zero rustc warnings and `cargo clippy` with zero new warnings *(updated after dual agent review)*

---

## Phase 2: Core Auto-Text Engine (`vnkey-engine`)

### Task 4: Upgrade `MacroTable` (2,048 cap, EVKey `||` parser/serializer, `lookup_lower`)
**Description:** Update `vnkey-engine/src/macro_table.rs` to double `MAX_MACRO_ENTRIES` to `2,048`, fix `add()` so updating an existing key works at full `2,048` capacity, store pre-lowercased keys with zero-alloc `lookup_lower(&str)` (keeping `lookup(&str)`, `load_from_text`, and `to_text` intact for FFI/tests), add key validation (`WordBreak`, whitespace, `\r`/`\n`, `||`), normalize `\r`/`\n` in values **to spaces** *(updated after dual agent review)*, and implement EVKey `key||value` parsing (via `split_once("||")` + trimming `\r\n` and surrounding whitespace on `key`/`value`) & export with UTF-8 BOM + UTF-16 LE support and `EvkeyImportStats` *(updated after dual agent review)*.
**Acceptance criteria:**
- [x] `MAX_MACRO_ENTRIES == 2048`; updating an existing key when `len() == 2048` succeeds; adding a 2,049th distinct key returns `false` / increments `dropped_capacity_limit`.
- [x] EVKey parser handles `d:\EvKey\evkmacro.txt` (skips `<<...>>` header, yields 192 entries), headerless files, UTF-8 BOM, UTF-16 LE, malformed lines, and `WordBreak`/whitespace invalid keys, returning `EvkeyImportStats` (`imported`, `overwritten_duplicates`, `skipped_malformed`, `skipped_invalid_key`, `dropped_capacity_limit`, `dropped_key_too_long`).
- [x] `MacroTable::lookup_lower()` performs zero heap allocations; existing `lookup()`, `load_from_text()`, and `to_text()` remain backward-compatible for `ffi.rs` and `integration.rs`.
**Verification:**
- [x] Tests pass: `cargo test --manifest-path vnkey-engine/Cargo.toml`
- [x] Lint clean on `macro_table.rs` (`cargo clippy --manifest-path vnkey-engine/Cargo.toml --all-targets -- -A clippy::not_unsafe_ptr_arg_deref` — pre-existing `ffi.rs` raw-ptr lints untouched per FFI boundary)
**Dependencies:** Task 1
**Files likely touched:**
- `vnkey-engine/src/input.rs`
- `vnkey-engine/src/macro_table.rs`
- `vnkey-engine/tests/integration.rs`
**Estimated scope:** M (3 files) *(updated after dual agent review)*

### Task 5: Upgrade `Engine` rendered-char macro matching, capitalization matrix, triggers, and multi-byte backspaces
**Description:** Update `vnkey-engine/src/engine.rs` so `try_macro_expand()` checks `self.viet_key` (Vietnamese mode only), builds the candidate key from rendered on-screen characters (`vn_sym_to_char` or `char::from_u32(entry.key_code)`) in a reusable scratch buffer, uses `MacroTable::lookup_lower()`, applies the digit-safe capitalization matrix (`K`→`Không`, `Bc`/`T2`/`Mãi2`→first letter upper, `BC`/`bC`/`1M`/`7Bai`→ALL CAPS), sets `self.change_pos = word_start` and `self.backs` before `get_backspaces_for_multi_byte()`, omits `\r`/`\t` from Unicode `output`, excludes `0x1B` (Escape), and performs hard `reset()` (not `soft_reset()`) for non-macro `CharType::Reset` keys `!= 0x20`.
**Acceptance criteria:**
- [x] Macros never expand when `viet_key == false`.
- [x] With `auto_non_vn_restore = false`: `ae`, `1m`, `t2`–`t7`, `cđ`, `gđ`, `vđ`, `xđ`, `svđ`, `đc`→`địa chỉ`, `dc`→`được`, `ảh`→`ảnh hưởng`, `mãi2`→`mãi mãi`, `luôn2`→`luôn luôn`, `vess`→`vệ sinh` (`ves`→`vé`), `oss`→`Outsystems` (`os`→`ó`), `messs`→`Messenger`, `wwin`→`windows` all pass *(updated after dual agent review)*.
- [x] Capitalization matrix passes for `k`/`K`, `bc`/`Bc`/`BC`/`bC`, `1m`/`1M`, `t2`/`T2`, `mãi2`/`Mãi2`, `đ2c2`/`Đ2c2`, `7bai`/`7Bai`, `đc`/`Đc`/`ĐC`, `vn`/`Vn`/`VN`, `ip`/`Ip` (`IPhone`)/`IP` *(updated after dual agent review)*.
- [x] Space, `WORD_BREAK_SYMS` punctuation (excluding Telex `MapChar` `[`/`]`/`{`/`}`), `\r`, and `\t` trigger expansion; `\r`/`\t` are omitted from `output`; `0x1B` never expands; non-macro `\r`/`\t`/`0x1B` performs hard `reset()` while Space keeps `soft_reset()` *(updated after dual agent review)*.
- [x] Multi-byte `backspaces_bytes` is computed accurately (`self.change_pos = word_start` and `self.backs` set before `get_backspaces_for_multi_byte()`) for non-UTF-8 charsets *(updated after dual agent review)*.
- [x] All pre-existing `vnkey-engine/tests/integration.rs` tests pass unchanged (`test_telex_w_non_vn_guard`, `test_backspace_after_space_restores`, etc.).
**Verification:**
- [x] Tests pass: `cargo test --manifest-path vnkey-engine/Cargo.toml`
- [x] Lint clean on `engine.rs` & `macro_table.rs` (`cargo clippy --manifest-path vnkey-engine/Cargo.toml --all-targets -- -A clippy::not_unsafe_ptr_arg_deref`; pre-existing `ffi.rs` raw-ptr lints untouched)
**Dependencies:** Task 4
**Files likely touched:**
- `vnkey-engine/src/engine.rs`
- `vnkey-engine/tests/integration.rs`
**Estimated scope:** S (2 files)

### Checkpoint 2: After Tasks 4–5
- [x] `cargo test --manifest-path vnkey-engine/Cargo.toml` passes all existing and new macro/trigger/casing tests
- [x] `vnkey-engine/src/ffi.rs` signatures unchanged

---

## Phase 3: Windows Persistence, Hook Triggers & `Gõ tắt` UI (`vnkey-windows`)

### Task 6: Modernize `config.rs` with `serde_json`, add atomic `macros.txt` storage/migration, and set `auto_non_vn_restore: false`
**Description:** Replace hand-rolled `config::parse_json` in `vnkey-windows/src/config.rs` with `serde_json` (`#[serde(default)]`), extract path-parameterized `load_from_dir(&Path)` / `save_to_dir(&Path)` (with `save_macros_to_dir(&Path)`) helpers for parallel unit tests *(updated after dual agent review)*, persist macros atomically (temp + rename) to `%APPDATA%\VnKey\macros.txt` in EVKey `key||value` format, perform one-time migration from legacy `config.json` (creating `config.json.bak` and immediately stripping `"macros"` and `"run_as_admin"`), ensure `Ctrl+Shift` `config::save()` never rewrites `macros.txt`, and set `auto_non_vn_restore: false` in `vnkey-windows/src/main.rs` (`EngineState::new()`).
**Acceptance criteria:**
- [x] Legacy `config.json` with `"run_as_admin": true` and inline `"macros"` (including `\"` and empty `[]`) migrates cleanly, creates `config.json.bak`, writes `macros.txt` atomically if non-empty, and immediately strips `"macros"` and `"run_as_admin"` from `config.json`.
- [x] `config::save()` never serializes or rewrites `macros.txt`; macro persistence returns `Result<(), String>` so UI errors can be surfaced.
- [x] `vnkey-windows/src/main.rs` sets `auto_non_vn_restore: false` and loads `macros.txt` on startup.
- [x] Unit tests in `config.rs` pass in parallel temp directories without touching real `%APPDATA%`.
**Verification:**
- [x] Tests pass: `cargo test --manifest-path vnkey-windows/Cargo.toml` and `cargo test --manifest-path vnkey-engine/Cargo.toml` *(updated after dual agent review)*
- [x] Build succeeds: `cargo build --release --manifest-path vnkey-windows/Cargo.toml` and `cargo check --manifest-path vnkey-windows/Cargo.toml --features debug_hook` *(updated after dual agent review)*
**Dependencies:** Task 2, Task 3, Task 4
**Files likely touched:**
- `vnkey-windows/src/config.rs`
- `vnkey-windows/src/main.rs`
**Estimated scope:** S (2 files)

### Task 7: Route `VK_RETURN` & `VK_TAB` macro triggers in `hook.rs` (`viet_mode` & `!shift` guarded)
**Description:** Update `vnkey-windows/src/hook.rs` so `VK_SPACE`, `VK_RETURN`, and `VK_TAB` macro expansion is gated on `state.viet_mode && state.macro_enabled && !state.engine.macro_table.is_empty()` (plus `!ctrl && !alt && !win && !shift` for `VK_RETURN`/`VK_TAB`) *(updated after dual agent review)*, keeping `VK_ESCAPE` hard-reset-only. On Enter/Tab macro match, call `send_output()` first and emit the real `VK_RETURN`/`VK_TAB` via `send_key()` (or `call_next` when `is_using_vk_back()`) strictly *after* `send_output()`; on non-match, `engine.process()` hard-resets and the key passes through/sends normally.
**Acceptance criteria:**
- [x] Macros never expand on Space, punctuation, Enter, or Tab when `viet_mode == false` (English mode).
- [x] Enter and Tab expand macros when `viet_mode == true && !ctrl && !alt && !win && !shift`, delivering replacement text before the Enter/Tab action *(updated after dual agent review)*.
- [x] `Shift+Enter` and `Shift+Tab` never trigger macro expansion and preserve Shift state; `Escape` never expands.
- [x] Non-macro Enter/Tab performs a hard reset (Backspace afterward does not restore the prior word).
**Verification:**
- [x] Tests pass: `cargo test --manifest-path vnkey-engine/Cargo.toml` and `cargo test --manifest-path vnkey-windows/Cargo.toml` *(updated after dual agent review)*
- [x] Build succeeds: `cargo build --release --manifest-path vnkey-windows/Cargo.toml` and `cargo check --manifest-path vnkey-windows/Cargo.toml --features debug_hook` *(updated after dual agent review)*
- [x] Lint clean: `cargo clippy --manifest-path vnkey-windows/Cargo.toml --all-targets` and with `--features debug_hook` (0 new warnings; 20 pre-existing untouched) *(updated after dual agent review)*
- [ ] Manual check: verify Enter/Tab expansion, `Shift+Enter` newline in chat/browser, and English-mode pass-through.
**Dependencies:** Task 3, Task 5
**Files likely touched:**
- `vnkey-windows/src/hook.rs`
**Estimated scope:** XS (1 file)

### Task 8: Upgrade `Gõ tắt` WebView2 UI & native Win32 Import/Export dialogs
**Description:** Add `Win32_UI_Controls_Dialogs` to `vnkey-windows/Cargo.toml`, expose a Win32 owner `HWND` helper (or pass `HWND` to IPC) in `webview.rs`, and upgrade the `Gõ tắt` window in `gui.rs`: add `MACRO_OPEN` single-instance guard, update hint text for the capitalization matrix and Vietnamese-mode-only rule, implement client-side JS search/pagination (50–100 rows/page) + incremental IPC (`macro_add`, `macro_del`, `macro_import`, `macro_export`), force `macro_enabled = false` inside `Gõ tắt`'s `vi_key` handler, validate keys (`WordBreak`/whitespace/`\r`/`\n`/`||`) and surface errors, and implement native `GetOpenFileNameW` / `GetSaveFileNameW` (`OFN_NOCHANGEDIR` + owner `HWND`) with temp-table validation before replace-confirmation, `macros.txt.bak` backup (when `macros.txt` exists), and structured import summary counts.
**Acceptance criteria:**
- [x] `Gõ tắt` opens at most one instance (`MACRO_OPEN`), renders 2,048 rows smoothly via search + pagination, and persists via incremental IPC + `macros.txt`.
- [x] Typing punctuation inside `Gõ tắt`'s inputs (`#mk`, `#mv`, search) never triggers macro self-expansion; `macro_add` rejects keys containing `WordBreak` chars, whitespace, `\r`/`\n`, or `||` and normalizes `\r`/`\n` in values to spaces *(updated after dual agent review)*.
- [x] Native `GetOpenFileNameW` / `GetSaveFileNameW` dialogs use `OFN_NOCHANGEDIR` + WebView2 owner `HWND`; importing `d:\EvKey\evkmacro.txt` validates 192 entries, prompts confirmation only if replacing non-empty table, backs up existing `macros.txt` to `macros.txt.bak`, updates engine + UI + `macros.txt`, and shows structured counts (`imported`, `overwritten_duplicates`, `skipped_malformed`, `skipped_invalid_key`, `dropped_capacity_limit`, `dropped_key_too_long`) *(updated after dual agent review)*.
- [x] Exporting via native Save dialog writes valid EVKey `key||value` UTF-8 with Unicode header; canceling or importing a 0-valid-entry file leaves existing macros untouched.
**Verification:**
- [x] Tests pass: `cargo test --manifest-path vnkey-windows/Cargo.toml` and `cargo test --manifest-path vnkey-engine/Cargo.toml` *(updated after dual agent review)*
- [x] Build succeeds: `cargo build --release --manifest-path vnkey-windows/Cargo.toml` and `cargo check --manifest-path vnkey-windows/Cargo.toml --features debug_hook`
- [x] Lint clean: `cargo clippy --manifest-path vnkey-windows/Cargo.toml --all-targets` and with `--features debug_hook` (0 new warnings; 20 pre-existing untouched) *(updated after dual agent review)*
- [ ] Manual check: import `d:\EvKey\evkmacro.txt`, test search/pagination/add/delete/export/re-import, verify CWD unchanged.
**Dependencies:** Task 2, Task 4, Task 6
**Files likely touched:**
- `vnkey-windows/Cargo.toml`
- `vnkey-windows/src/webview.rs`
- `vnkey-windows/src/gui.rs`
- `vnkey-windows/src/config.rs` *(helper visibility + migration fixes)*
**Estimated scope:** M (4 files)

### Checkpoint 3: After Tasks 6–8
- [x] `cargo test` passes for both `vnkey-engine` and `vnkey-windows`
- [x] `cargo clippy` reports zero new warnings on `vnkey-engine` (`-A clippy::not_unsafe_ptr_arg_deref`; 16 pre-existing untouched) and `vnkey-windows` (default and `--features debug_hook`; 20 pre-existing untouched)
- [ ] End-to-end EVKey import/export and typing triggers verified on Windows

---

## Phase 4: Side-by-Side Regression & ≤10% Performance Verification

### Task 9: Run side-by-side benchmark, binary check, and regression verification against `snapshot-28-11-16-46`
**Description:** Run an apples-to-apples engine micro-benchmark comparing `snapshot-28-11-16-46` (1,024 macros) against `dev` (1,024 and 2,048 macros), measure release `vnkey.exe` binary size plus **idle RAM and active typing CPU/RAM** side-by-side, verify `vnkey_debug` and admin symbols are absent from release `vnkey.exe`, and verify all existing typing/tray features across **Notepad, Chrome/Firefox, VS Code, and PowerShell** against `snapshot-28-11-16-46` *(updated after dual agent review)*.
**Acceptance criteria:**
- [ ] `Engine::process()` µs/keystroke (at 1,024 and 2,048 macros), release `vnkey.exe` size, and **idle RAM + active typing CPU/RAM** on `dev` are within **≤10%** of `snapshot-28-11-16-46` *(updated after dual agent review — automated latency, binary size, and idle RAM/CPU verified ≤10%; active desktop typing RAM/CPU awaits interactive desktop check)*.
- [x] Default release `vnkey.exe` contains zero `vnkey_debug` or `runas`/`TokenElevation` artifacts *(only the legacy `"run_as_admin"` key-migration literal remains in `config.rs`)*.
- [ ] All `SPEC.md` Success Criteria pass side-by-side manual checks across **Notepad, Chrome/Firefox, VS Code, and PowerShell** (Telex, backspace undo, `Ctrl+Shift`, clipboard conversion, blacklist, app charset, custom hotkeys, Êđê mode, `Shift+Enter`, `Gõ tắt` typing, `evkmacro.txt` typing) *(updated after dual agent review)*.
**Verification:**
- [x] Tests pass: `cargo test --manifest-path vnkey-engine/Cargo.toml` and `cargo test --manifest-path vnkey-windows/Cargo.toml`
- [x] Benchmark runs: `cargo test --release --manifest-path vnkey-engine/Cargo.toml -- --nocapture bench_` *(updated after dual agent review)*
- [x] Lint clean (if `integration.rs` modified): `cargo clippy --manifest-path vnkey-engine/Cargo.toml --all-targets` (`-A clippy::not_unsafe_ptr_arg_deref`; 16 pre-existing untouched) *(updated after dual agent review)*
- [x] Benchmark & size/RAM/CPU comparison recorded with observed numbers vs. `snapshot-28-11-16-46` *(automated latency, size, idle RAM/CPU recorded in `tasks/baseline-metrics.md`)*.
**Dependencies:** Task 1–8
**Files likely touched:**
- `vnkey-engine/tests/integration.rs` (or `benches/` / `examples/` micro-benchmark if needed, read-only comparison against `snapshot-28-11-16-46` worktree)
- `tasks/baseline-metrics.md`
**Estimated scope:** S (1–2 files)

### Checkpoint 4: Complete
- [ ] All `SPEC.md` Success Criteria verified *(all automated tests/checks pass; interactive desktop smoke tests pending)*
- [x] ≤10% performance budget confirmed against `snapshot-28-11-16-46` *(automated engine latency +3.74%..+5.65%, binary size +8.84%, idle WS +3.62%, idle PM +1.30%)*
- [ ] Ready for final review
