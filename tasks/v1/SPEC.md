# Spec: VnKey Windows Hardening & EVKey Auto-Text — V1

* **Author:** Daniel Nguyen
* **Date:** 2026-12-02
* **Branch:** `dev` (baseline commit `b75cdc0` → tag `snapshot-28-11-16-46`)
* **Source Brief:** [concepts_brief.md](file:///C:/Users/Daniel/.gemini/antigravity/brain/6642302b-d54c-468a-b969-4c9be58d74ba/concepts_brief.md)
* **Revision Note:** *(Updated after dual-agent review & debate — patched 8 verified gaps across import validation, `config.json` `serde_json` migration, `MacroTable`/multi-byte fixes, Enter/Tab hard-reset & `!shift` guards, digit capitalization `T2`/`Mãi2`, `Gõ tắt` dialog safety, full `debug_hook` hot-path gating, and baseline benchmark/test methodology. Each patched requirement is tagged inline below.)*

---

## Objective

Deliver three coordinated upgrades to **VnKey on Windows** (`vnkey-windows` + shared `vnkey-engine`), focused on Telex typing, while preserving existing functionality against the `snapshot-28-11-16-46` baseline within a **≤10% performance margin**:

1. **Function (a) — EVKey Auto-Text ("Gõ tắt") Import/Export, Storage & Engine Upgrades**
   - **EVKey `key||value` Import & Export:** Add native Windows Open/Save dialogs (`GetOpenFileNameW` / `GetSaveFileNameW`) in the `Gõ tắt` WebView2 window, passing `OFN_NOCHANGEDIR` and the WebView2 window's `HWND` as modal owner *(updated after dual-agent review & debate)*.
     - **Import (Replace):** Replaces the entire macro table. Skips EVKey header markers (e.g., `<<...>>`), empty lines, and lines without `||`, splits each line with `split_once("||")`, trims `\r\n` and surrounding whitespace on `key`/`value`, handles UTF-8 (with or without BOM) and UTF-16 LE, rejects keys containing `WordBreak` chars, whitespace, `\r`/`\n`, or `||` *(updated after dual-agent review & debate)*, and validates into a temporary `MacroTable` before mutating state (aborts if 0 valid entries). **After** temporary validation succeeds (`valid > 0`), requires UI confirmation if replacing a non-empty table, backs up the previous `macros.txt` to `macros.txt.bak` **only if `macros.txt` already exists** *(updated after dual-agent review & debate)*, and displays structured import counts (`imported`, `overwritten_duplicates`, `skipped_malformed`, `skipped_invalid_key`, `dropped_capacity_limit`, `dropped_key_too_long`) *(updated after dual-agent review & debate)*.
     - **Export:** Writes the current macro table in EVKey `key||value` UTF-8 format (with the EVKey Unicode header line) via native Save dialog (`OFN_NOCHANGEDIR` + owner `HWND`).
   - **Expanded Capacity:** Double `MAX_MACRO_ENTRIES` from `1,024` to `2,048` in `vnkey-engine/src/macro_table.rs`. Fix `MacroTable::add()` to check for an existing `lower_key` **before** rejecting at capacity `2,048` so updates to existing keys succeed at full capacity; keep `load_from_text`, `to_text`, and `lookup()` intact for `ffi.rs` and existing tests *(updated after dual-agent review & debate)*.
   - **Dedicated Storage & One-Time Migration:** Move macro persistence out of `%APPDATA%\VnKey\config.json` into `%APPDATA%\VnKey\macros.txt` (EVKey `key||value` format, normalizing any `\r`/`\n` in values to spaces) using atomic temp-file + rename writes. Replace the hand-rolled `config::parse_json` in `vnkey-windows/src/config.rs` with `serde_json` (already a `vnkey-windows` dependency) so legacy `"macros"` entries with `\"` or multi-line JSON migrate without corruption *(updated after dual-agent review & debate)*. On startup, if `macros.txt` does not exist and `config.json` contains inline `"macros"`, back up `config.json` to `config.json.bak`, write `macros.txt` if non-empty, and immediately rewrite `config.json` with `"macros"` (even `"macros": []`) stripped *(updated after dual-agent review & debate)*. Toggling `Ctrl+Shift` (`viet_mode`) must never serialize or rewrite the macro table.
   - **Responsive WebView2 UI:** Upgrade the `Gõ tắt` dialog with a `MACRO_OPEN` (`AtomicBool`) single-instance guard *(updated after dual-agent review & debate)*, client-side JS search/filtering and pagination (50–100 rows per page), and incremental IPC (`macro_add`, `macro_del`, `macro_import`, `macro_export`) instead of sending/rendering the full 2,048-row table on every edit. Validate `macro_add` keys against `WordBreak`/whitespace/`\r`/`\n`/`||`, normalize `\r`/`\n` in values, force `macro_enabled = false` in `Gõ tắt`'s `vi_key` IPC handler so typing punctuation inside the editor never self-expands macros *(updated after dual-agent review & debate)*, and surface persistence/capacity errors in the UI rather than ignoring them silently.
   - **Rendered-Character Macro Matching:** Update `Engine::try_macro_expand()` in `vnkey-engine/src/engine.rs` to match against rendered on-screen characters (`vn_sym_to_char(entry.vn_sym, entry.tone, entry.caps)` for `vn_sym != NonVnChar`, else `char::from_u32(entry.key_code)`) *(updated after dual-agent review & debate)* using a reusable scratch buffer (zero hot-path heap allocation) and a zero-alloc `MacroTable::lookup_lower(&str)` with pre-lowercased keys *(updated after dual-agent review & debate)*. Set `self.change_pos = word_start` and `self.backs = backspaces` before calling `get_backspaces_for_multi_byte()` so `backspaces_bytes` is computed accurately for multi-byte charsets instead of hardcoding `0` *(updated after dual-agent review & debate)*. This ensures:
     - `đ`-based keys (`đc`, `cđ`, `gđ`, `vđ`, `xđ`, `svđ`, `đ2c2`, etc.) match distinctly from ASCII `d` keys (`dc` → `được` vs. `đc` → `địa chỉ`).
     - Accented vowel keys (`ảh`, `mãi2`, `luôn2`) match accurately.
     - Telex tone-reverted keys (`v-e-s-s` → `ves` → `vệ sinh`, `o-s-s` → `os` → `Outsystems`, `m-e-s-s-s` → `mess` → `Messenger`) expand on trigger while valid Vietnamese words (`v-e-s` → `vé`, `o-s` → `ó`) stay untouched.
   - **Disable `auto_non_vn_restore` on Windows:** Set `auto_non_vn_restore: false` in `vnkey-windows/src/main.rs` (`EngineState::new()`) so typing `a-r-h` stays `ảh` unconditionally (user types `wwin` for `win`, including `evkmacro.txt:165` `win||windows`), while keeping `vnkey-engine`'s `Options::default()` unchanged so existing `vnkey-engine` unit tests and non-Windows consumers are unaffected.
   - **Triggers & Vietnamese-Mode Guard:**
     - Enforce **Vietnamese mode only** (`self.viet_key` in `vnkey-engine` AND `state.viet_mode` in `vnkey-windows/src/hook.rs`) so macros never expand in English mode.
     - Expand on **Space**, **punctuation** (`WORD_BREAK_SYMS` in `input.rs`, noting `[`, `]`, `{`, `}` are `MapChar` in Telex) *(updated after dual-agent review & debate)*, **Enter** (`VK_RETURN`), and **Tab** (`VK_TAB`). Explicitly exclude **Escape** (`0x1B`).
     - For `VK_RETURN` and `VK_TAB`: expand macros **only when `!shift`** (`!ctrl && !alt && !win && !shift`) so `Shift+Enter` / `Shift+Tab` never have Shift clobbered by `SendInput`'s `Shift+Left` *(updated after dual-agent review & debate)*. When Enter/Tab/Escape does **not** expand a macro, perform a **hard `reset()`** (not `soft_reset()`) so Backspace on a new line never restores the prior word *(updated after dual-agent review & debate)*. When Enter/Tab *does* expand, keep `\r`/`\t` out of Unicode `ProcessResult::output` and emit the real `VK_RETURN`/`VK_TAB` key via `send_key()` (or `call_next` for console/Office apps) strictly *after* `send_output()` completes.
   - **Capitalization Matrix:**
     - Count `char::is_uppercase()` across the typed key rather than relying on `is_lowercase()` *(updated after dual-agent review & debate)*:
     - All lowercase / zero uppercase chars (e.g., `bc`, `ae`, `vn`, `1m`, `t2`) → macro value as-is (`báo cáo`, `anh em`, `Việt Nam`, `một mình`, `thứ hai`).
     - 1-letter uppercase key (e.g., `K`, `R`) → capitalize only the first letter of the first word (`Không`, `Rồi`).
     - 2+ char key where **index 0 is uppercase and zero other chars are uppercase** (`upper_count == 1 && first_is_upper`, including digit-containing keys like `T2`, `Mãi2`, `Lau2`, `Đ2c2` and `Bc`, `Ae`, `Cbi`) → capitalize only the first letter of the first word (`Thứ hai`, `Mãi mãi`, `Báo cáo`, `Anh em`, `Chuẩn bị`), preserving the rest of the phrase's casing *(updated after dual-agent review & debate)*.
     - Any other key containing uppercase (`upper_count >= 2` such as `BC`, `CNTT`, `ĐC`, `ẢH`, or non-leading uppercase such as `bC`, `1M`, `7Bai`) → ALL CAPS entire expansion (`BÁO CÁO`, `CÔNG NGHỆ THÔNG TIN`, `MỘT MÌNH`, `THẤT BẠI`).
     - Update the example hint in `gui.rs` to reflect the new matrix and note that auto-text operates in Vietnamese mode only.

2. **Function (b) — Complete Removal of Windows Admin Privileges**
   - Remove all Run-as-Admin state, UAC `ShellExecuteW(..., "runas", ...)` relaunchers, `is_elevated()` (`OpenProcessToken` / `TokenElevation`), tray menu item (`IDM_RUNAS`), config checkbox (`"Chạy với quyền Admin"`), `"admin"` IPC handler, `save_now()` (unused after `IDM_RUNAS` removal), and the `Win32_Security` crate feature in `vnkey-windows/Cargo.toml`.
   - Silently ignore `"run_as_admin"` when loading legacy `config.json` and omit it on save (stripping it automatically).
   - Keep `vnkey.manifest` at `level="asInvoker" uiAccess="false"`. Add a short Vietnamese note in `info.rs` ("Giới thiệu") explaining that Windows UIPI prevents non-admin typing in elevated windows (plain-English fallback).

3. **Function (c) — Compile-Time Gate for `%TEMP%\vnkey_debug` Keystroke Logger**
   - Add `[features] debug_hook = []` to `vnkey-windows/Cargo.toml` (disabled by default).
   - Gate `vnkey-windows/src/debug_log.rs` and **all** call sites and prep work in `main.rs`, `hook.rs`, and `send.rs` using `#[cfg(feature = "debug_hook")]` and/or zero-cost `macro_rules!` wrappers—explicitly including `hook.rs:155` (`timer_start`), `hook.rs:263` (`get_foreground_exe_cached()` used only for logging), `hook.rs:454` (`utf8_text` `String` allocation before `if result.processed`), `send.rs:257, 295`, and all `log_*` calls—so default/release builds compile out **all** keystroke logging, `%TEMP%\vnkey_debug` file checks, `Instant::now()` timers, and `format!(...)` allocations *(updated after dual-agent review & debate)*. Non-PII hook telemetry is intentionally omitted in default release builds (only UI-facing persistence/import errors are surfaced) *(updated after dual-agent review & debate)*.
   - Verify zero compiler warnings in both default builds and `--features debug_hook` builds.

---

## Tech Stack

- **Language:** Rust (edition 2021)
- **Core Engine:** `vnkey-engine` (`once_cell = "1"`)
- **Windows App:** `vnkey-windows`
  - `windows = "0.58"` — remove `Win32_Security`; add `Win32_UI_Controls_Dialogs` (for `GetOpenFileNameW` / `GetSaveFileNameW`)
  - `tao = "0.35.0"`, `wry = "0.55.0"` (WebView2 UI)
  - `serde = "1"`, `serde_json = "1"`
  - `embed-resource = "3"` (build dependency)
- **Target OS:** Windows 10/11 (`x86_64-pc-windows-msvc`), standard user (`asInvoker`), 100% offline.

---

## Commands

```powershell
# 0. Tag unmodified baseline before any implementation
git tag snapshot-28-11-16-46 b75cdc0

# 1. Run core engine tests
cargo test --manifest-path vnkey-engine/Cargo.toml

# 2. Run Windows crate tests (default — debug_hook OFF)
cargo test --manifest-path vnkey-windows/Cargo.toml

# 3. Build Windows release binary (default — debug_hook OFF, zero keystroke logging)
cargo build --release --manifest-path vnkey-windows/Cargo.toml

# 4. Verify opt-in debug_hook build compiles cleanly with zero warnings
cargo check --manifest-path vnkey-windows/Cargo.toml --features debug_hook

# 5. Lint / check warnings
cargo clippy --manifest-path vnkey-engine/Cargo.toml --all-targets
cargo clippy --manifest-path vnkey-windows/Cargo.toml --all-targets
cargo clippy --manifest-path vnkey-windows/Cargo.toml --all-targets --features debug_hook

# 6. Run engine performance benchmark (dev at 1,024 & 2,048 macros vs. snapshot-28-11-16-46 at 1,024 macros)
# Note: snapshot-28-11-16-46 has no bench_ tests and caps at 1,024; run a standalone/copied
# release micro-benchmark across both commits for apples-to-apples comparison (updated after dual-agent review & debate).
cargo test --release --manifest-path vnkey-engine/Cargo.toml -- --nocapture bench_
```

---

## Project Structure

```text
vnkey-engine/
  src/
    macro_table.rs    → Raise MAX_MACRO_ENTRIES to 2048, fix add() overwrite at cap,
                        EVKey || parser/serializer (keeping load_from_text/to_text/lookup for FFI),
                        pre-lowercased keys + zero-alloc lookup_lower(), structured import stats
    engine.rs         → Rendered-char try_macro_expand() with scratch buffer, viet_key guard,
                        hard reset() for non-macro Reset keys != 0x20, Enter/Tab handling,
                        digit-safe capitalization matrix, accurate backspaces_bytes
    ffi.rs            → Preserve existing C FFI signatures (no breaking changes)
  tests/
    integration.rs    → Unit/integration tests for macros, capitalization, Telex collisions,
                        evkmacro.txt entries, and timing micro-benchmark

vnkey-windows/
  Cargo.toml          → Remove Win32_Security; add Win32_UI_Controls_Dialogs;
                        add [features] debug_hook = []
  vnkey.manifest      → Keep level="asInvoker" uiAccess="false"
  src/
    main.rs           → Remove startup UAC elevation; set auto_non_vn_restore: false;
                        gate debug_log::init/log; load macros from macros.txt
    tray.rs           → Remove RUN_AS_ADMIN, IDM_RUNAS, is_elevated, relaunch_*
    webview.rs        → Expose WebView2 owner HWND helper (or pass HWND to IPC) for modal
                        Win32 Open/Save dialogs (updated after dual agent review)
    gui.rs            → Remove admin checkbox/IPC/relaunch_*; upgrade Gõ tắt window
                        (MACRO_OPEN guard, OFN_NOCHANGEDIR + owner HWND dialogs,
                        disable macro_enabled in vi_key, JS search/pagination, incremental IPC)
    config.rs         → Use serde_json; strip run_as_admin & save_now; decouple macro persistence
                        to %APPDATA%\VnKey\macros.txt with atomic writes, config.json.bak
                        one-time migration, and path-parameterized helpers for cargo test
    hook.rs           → Enforce viet_mode on macro triggers; route VK_RETURN & VK_TAB through
                        engine.process() only when !shift (hard reset if unexpanded, post-output
                        send_key if expanded); gate all debug_log & prep calls (L155, L263, L454)
    send.rs           → Gate debug_log & timer_start calls behind debug_hook
    debug_log.rs      → Compile-time gated behind #[cfg(feature = "debug_hook")] with zero-cost
                        no-op macros/stubs when disabled
    info.rs           → Add short Vietnamese UIPI note explaining standard-user behavior

# Untouched (Out of Scope):
vnkey-macos/
vnkey-fcitx5/
vnkey-ibus/
```

---

## Code Style

- Follow existing Rust 2021 idioms in `vnkey-engine` and `vnkey-windows`: `snake_case` functions/variables, `SCREAMING_SNAKE_CASE` constants/statics, `CamelCase` types, minimal dependencies, and Vietnamese/English comments matching surrounding files.
- Keep `unsafe` blocks tightly scoped around Win32 FFI calls and document invariants.
- Avoid heap allocations in `WH_KEYBOARD_LL` (`hook.rs`) and `Engine::try_macro_expand()`.
- Example style for zero-cost `debug_hook` call-site gating:

```rust
#[macro_export]
macro_rules! dlog {
    ($($arg:tt)*) => {{
        #[cfg(feature = "debug_hook")]
        {
            $crate::debug_log::log(&format!($($arg)*));
        }
    }};
}
```

---

## Testing Strategy

1. **Unit & Integration Tests (`vnkey-engine/tests/integration.rs`):**
   - Preserve and pass **all** existing tests (including `test_telex_w_non_vn_guard` and `test_backspace_after_space_restores`, since `vnkey-engine`'s `Options::default()` and Space `soft_reset()` remain unchanged).
   - Add comprehensive macro tests with `auto_non_vn_restore = false` covering:
     - All categories from `d:\EvKey\evkmacro.txt`: pure ASCII (`ae`), digits (`1m`, `t2`–`t7`, `7bai`), `đ`-keys vs. ASCII `d`-keys (`đc` → `địa chỉ` vs. `dc` → `được`, `cđ`, `svđ`, `đ2c2`), accented vowel keys (`ảh`, `mãi2`, `luôn2`), Telex double-key revert (`vess` → `vệ sinh` while `ves` → `vé`; `oss` → `Outsystems` while `os` → `ó`; `messs` → `Messenger`), plus explicit `wwin` → `win` → `windows` coverage *(updated after dual-agent review & debate)*.
     - Full capitalization matrix: `k`/`K`, `bc`/`Bc`/`BC`/`bC`, `1m`/`1M`, `t2`/`T2`, `mãi2`/`Mãi2`, `đ2c2`/`Đ2c2`, `7bai`/`7Bai`, `đc`/`Đc`/`ĐC`, `vn`/`Vn`/`VN`, `ip`/`Ip` (`IPhone`)/`IP` *(updated after dual-agent review & debate)*.
     - Triggers: Space, punctuation (`WORD_BREAK_SYMS` excluding Telex `MapChar` `[`/`]`/`{`/`}`), Enter (`\r`), Tab (`\t`), **no** expansion on Escape (`0x1B`) or English mode (`viet_key = false`), **hard `reset()`** after non-macro Enter/Tab so Backspace on the next line never restores the prior word, and multi-byte `backspaces_bytes` accuracy (`Shift+Enter`/`Shift+Tab` `!shift` filtering is verified in `hook.rs` / manual Windows checks) *(updated after dual agent review)*.
     - Capacity limit (`2,048` entries accepted, updating an existing key at `2,048` succeeds, `2,049`th new key rejected cleanly) and EVKey `||` parser (header skipping, headerless files, UTF-8 BOM, UTF-16 LE, malformed lines, `WordBreak`/whitespace invalid keys, duplicates) *(updated after dual-agent review & debate)*.
2. **Windows Unit Tests (`vnkey-windows`):**
   - Extract path-parameterized config/migration helpers (`load_from_dir(&Path)` / `save_to_dir(&Path)`) so tests run safely in parallel temp directories without touching `%APPDATA%` *(updated after dual-agent review & debate)*.
   - Config migration from legacy `config.json` (including `"run_as_admin": true`, escaped quotes `\"` in inline `"macros"`, and empty `"macros": []`) → `macros.txt` created atomically, `config.json.bak` backed up, `"run_as_admin"` and `"macros"` stripped immediately on migration/save *(updated after dual-agent review & debate)*.
   - Verify `debug_log` compiles out in default build (no `vnkey_debug` string in release binary) and compiles cleanly with `--features debug_hook`.
3. **Side-by-Side Regression & Performance Benchmark vs. `snapshot-28-11-16-46`:**
   - Build both `snapshot-28-11-16-46` and `dev` release binaries (`vnkey.exe`).
   - Compare objectively *(updated after dual-agent review & debate)*:
     - `Engine::process()` micro-benchmark (µs/keystroke): compare `snapshot-28-11-16-46` at `1,024` macros vs. `dev` at `1,024` and `2,048` macros (using a standalone/shared bench harness since `snapshot-28-11-16-46` lacks `bench_` tests and caps at `1,024`).
     - Release binary size (`vnkey.exe` bytes).
     - Idle RAM and active typing CPU/RAM in Task Manager / PowerShell `Get-Process`.
     - Manual side-by-side typing checks in Notepad, Chrome/Firefox, VS Code, and PowerShell (old features: Telex tones/vowels, backspace undo, `Ctrl+Shift` toggle, clipboard conversion, blacklist, app charset, custom hotkeys, Êđê mode; plus `Shift+Enter` newline in chat/browser and `Gõ tắt` editor typing).

---

## Boundaries

- **Always:**
  - Tag `b75cdc0` as `snapshot-28-11-16-46` before modifying any source file.
  - Run `cargo test` for both `vnkey-engine` and `vnkey-windows`, plus `--features debug_hook` compile check, before considering any task done.
  - Use atomic write (temp file + rename) when saving `macros.txt`, create `macros.txt.bak` before replace-on-import (if `macros.txt` exists), and create `config.json.bak` before one-time migration *(updated after dual-agent review & debate)*.
  - Keep the application 100% offline with zero network calls.
  - Keep all changes within ≤10% of `snapshot-28-11-16-46` on performance metrics.
- **Ask first:**
  - Adding any new third-party crates to `Cargo.toml` (only standard `windows` crate feature `Win32_UI_Controls_Dialogs` is pre-approved).
  - Changing any C FFI function signature in `vnkey-engine/src/ffi.rs`.
  - Modifying `vnkey-macos/`, `vnkey-fcitx5/`, or `vnkey-ibus/`.
- **Never:**
  - Introduce any UAC elevation, `runas`, `requireAdministrator`, `uiAccess="true"`, or `Win32_Security` token calls.
  - Ship `%TEMP%\vnkey_debug` keystroke logging in default/release builds.
  - Modify `vnkey-engine`'s `Options::default().auto_non_vn_restore` (override only in `vnkey-windows/src/main.rs`).
  - Commit secrets or remove/weaken existing passing tests in `vnkey-engine/tests/integration.rs`.

---

## Success Criteria

- [ ] Git tag `snapshot-28-11-16-46` points to unmodified commit `b75cdc0`.
- [ ] **Function (a):** Importing `d:\EvKey\evkmacro.txt` (192 entries) via native Windows Open dialog succeeds, reports counts, persists to `%APPDATA%\VnKey\macros.txt`, and exports cleanly back to EVKey `||` format via native Save dialog.
- [ ] **Function (a):** Up to `2,048` macros load, render with search/pagination without UI lag, and `Ctrl+Shift` toggles do not rewrite `macros.txt` or embed macros in `config.json`.
- [ ] **Function (a):** `đc` → `địa chỉ`, `dc` → `được`, `ảh` → `ảnh hưởng`, `mãi2` → `mãi mãi`, `luôn2` → `luôn luôn`, `vess` → `vệ sinh` (`ves` → `vé`), `oss` → `Outsystems` (`os` → `ó`), `messs` → `Messenger`, `wwin` → `windows` all work in Telex; Enter, Tab, Space, and punctuation trigger expansion in Vietnamese mode only; Escape and `Shift+Enter`/`Shift+Tab` never expand; non-macro Enter/Tab hard-resets the engine; capitalization matches the specified matrix (`K` → `Không`, `Bc` → `Báo cáo`, `T2` → `Thứ hai`, `Mãi2` → `Mãi mãi`, `BC`/`bC`/`1M`/`7Bai` → ALL CAPS) *(updated after dual-agent review & debate)*.
- [ ] **Function (a):** `Gõ tắt` dialog blocks macro self-expansion in its own `vi_key` inputs, enforces `MACRO_OPEN`, uses `OFN_NOCHANGEDIR` + owner `HWND`, and rejects `WordBreak`/whitespace/`||` keys *(updated after dual-agent review & debate)*.
- [ ] **Function (b):** Zero occurrences of `runas`, `is_elevated`, `IDM_RUNAS`, `RUN_AS_ADMIN`, `run_as_admin`, or `Win32_Security` remain in `vnkey-windows/`; legacy `config.json` with `"run_as_admin": true` loads cleanly via `serde_json` and strips the key on save.
- [ ] **Function (c):** Default release `vnkey.exe` contains zero `vnkey_debug` file-check, keystroke-logging, or debug-prep allocations (`--features debug_hook` still builds with zero warnings).
- [ ] **Regression & Performance:** All existing tests pass; side-by-side manual tests match `snapshot-28-11-16-46` on existing features; per-keystroke latency (baseline `1,024` vs. `dev` `1,024`/`2,048`), idle RAM, CPU, and binary size stay within **≤10%** of `snapshot-28-11-16-46` *(updated after dual-agent review & debate)*.

---

## Out of Scope (Deferred)

- **macOS / Linux (Fcitx5, IBus) EVKey UI & storage updates:** Deferred — user targets Windows only in V1.
- **VNI-specific macro collision handling (`lau2`/`song2` vs. VNI tone `2`):** Deferred — user types Telex only in V1.
- **Typing Vietnamese inside Windows elevated (Admin) windows:** Permanently out of scope — Windows UIPI boundary accepted to eliminate all admin privileges.
- **Macro keys containing `WordBreak` punctuation (e.g., `/addr`, `.sig`):** Deferred — not present in `evkmacro.txt`; keys with `WordBreak` chars, whitespace, `\r`/`\n`, or `||` are counted under `skipped_invalid_key` on import and rejected on manual add *(updated after dual-agent review & debate)*.

---

## Open Questions

None — all decisions from `concepts_brief.md` are resolved.
