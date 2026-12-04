# Messy Code & Codebase Audit Scan — 2026-12-04

- **Repository:** `vnkey` (`vnkey-engine` + `vnkey-windows`)
- **Reviewed Ref:** `fd287d143ad6364e7bc25f6d975aa7c7a9621832` (clean working tree)
- **Tools Used:** CodeGraph local index (`.codegraph/codegraph.db`, 30 files / 1,062 nodes / 3,583 edges), `addy-ap-code-reviewer`, `/addy-cmd-review` (`addy-sk-code-review-and-quality`), `cargo test`, `cargo clippy`

---

## 1. Baseline Verification Status

- `cargo test --manifest-path vnkey-engine\Cargo.toml`: **44 passed, 0 failed**
- `cargo test --manifest-path vnkey-windows\Cargo.toml`: **15 passed, 0 failed**
- `cargo clippy --manifest-path vnkey-engine\Cargo.toml --all-targets`: **Failed to compile** — 10 `#[deny(clippy::not_unsafe_ptr_arg_deref)]` errors in `vnkey-engine/src/ffi.rs` + 16 warnings
- `cargo clippy --manifest-path vnkey-windows\Cargo.toml --all-targets` (default and `--features debug_hook`): **0 errors, 20 warnings**

---

## 2. Critical Issues

### C1. Corrupted Charset Mapping in Main GUI (`VNU` / `VNI Windows` / `VNI Mac`)
- **Locations:** `vnkey-windows/src/gui.rs:22-24`, `vnkey-windows/src/gui.rs:56-62`
- **Canonical source:** `vnkey-engine/src/app_charset.rs:36-55`
- **Issue:** `gui.rs` duplicates `CS_IDS`, `cs_index`, `cs_value`, and `cs_names`, but its local `CS_IDS` has only **11** elements (`[0, 1, 2, 3, 5, 10, 20, 21, 22, 40, 43]`, missing `25` = VNU), while `cs_names` renders **12** `<option>` entries (`..., "VISCII", "VNU", "VNI Windows", "VNI Mac"`).
  - Selecting **VNU** (index 9) sets `output_charset = 40` (VNI Windows).
  - Selecting **VNI Windows** (index 10) sets `output_charset = 43` (VNI Mac).
  - Selecting **VNI Mac** (index 11) goes out of bounds and falls back to `0` (Unicode).
- **Recommended Fix:** Remove the local `CS_IDS`, `cs_index`, `cs_value`, and `cs_names` in `gui.rs` and reuse `vnkey_engine::app_charset::{CS_IDS, CS_NAMES, cs_index, cs_value}`.

---

## 3. Required Fixes (Correctness, Resource Safety, Hot-Path Performance, FFI)

### R1. Kernel Handle Leak, Lock Panic Risk, and Uncached Hot-Path `OpenProcess`
- **Locations:** `vnkey-windows/src/blacklist.rs:17-59`, `vnkey-windows/src/hook.rs:227`, `vnkey-windows/src/hook.rs:260-270`
- **Issues:**
  1. **Handle leak:** Both `get_foreground_exe` (`blacklist.rs:30-35`) and `get_exe_under_cursor` (`blacklist.rs:51-56`) open a `HANDLE` via `OpenProcess`, then use `QueryFullProcessImageNameW(...).ok()?` *before* `CloseHandle(process)` — leaking the handle if `QueryFullProcessImageNameW` fails.
  2. **Duplicated Win32 lookup:** `get_foreground_exe` and `get_exe_under_cursor` duplicate the entire `GetWindowThreadProcessId` → `OpenProcess` → `QueryFullProcessImageNameW` → `CloseHandle` → basename logic.
  3. **Misleading uncached function on keyboard hook hot-path:** `get_foreground_exe_cached()` (`blacklist.rs:40`) has **no cache** and simply calls `get_foreground_exe()`. Meanwhile, `is_foreground_blacklisted()` (`blacklist.rs:17-21`) runs on **every keyboard hook event** (`hook.rs:227`), performing `OpenProcess` + `QueryFullProcessImageNameW` + a `String` heap allocation on every keydown/keyup (risking `LowLevelHooksTimeout` and violating `SPEC.md`'s no-allocation hook rule).
  4. **Poison panic across FFI:** `blacklist.rs:19` calls `BLACKLIST.lock().unwrap()` inside `WH_KEYBOARD_LL` instead of non-panicking handling.
- **Recommended Fix:**
  - Wrap `HANDLE` in an RAII `Drop` guard so `CloseHandle` always runs.
  - Extract one `exe_from_hwnd(HWND) -> Option<String>` helper shared by foreground and cursor lookups.
  - Cache foreground `HWND → (exe, is_blacklisted)` (and refresh on `LAST_FOREGROUND` change or blacklist edits) so `ll_keyboard_proc` reads an `AtomicBool` / cached state with zero syscalls or heap allocations per keystroke.
  - Replace `.unwrap()` with `try_lock()` / `.unwrap_or_else(|e| e.into_inner())`.

### R2. Double-Byte Charsets Under-Delete in Windows Hook (`backspaces_bytes` Ignored)
- **Locations:** `vnkey-windows/src/hook.rs:410`, `445`, `513`, `565`; `vnkey-windows/src/send.rs:288-291`
- **Reference:** `vnkey-engine/src/engine.rs:550-570`, `656-659`
- **Issue:** For double-byte charsets (`VNI-Win` = 40, `BKHCM2` = 41, `VietWare-X` = 42, `VNI-Mac` = 43), `send_backspaces_and_raw` emits one `KEYEVENTF_UNICODE` event per byte (`raw_bytes`). `vnkey-engine` calculates `result.backspaces_bytes` specifically for these charsets, but `hook.rs` always passes `result.backspaces` (UTF-8 char count) to `send::send_output()`, under-deleting previously typed double-byte Vietnamese characters.
- **Recommended Fix:** Pass `result.backspaces_bytes` when `raw_bytes.is_some()` and `effective_cs` is `40 | 41 | 42 | 43`.

### R3. Cross-Thread Modal Dialog Lifetime & Macro Editor `Backspace` Off-by-One
- **Locations:** `vnkey-windows/src/gui.rs:623-731` (dialogs), `vnkey-windows/src/gui.rs:438` & `866-881` (`vi_bs`)
- **Issues:**
  1. `handle_macro_import` and `handle_macro_export` spawn a background thread and pass `owner_hwnd` to `GetOpenFileNameW`, `GetSaveFileNameW`, and `MessageBoxW`. Cross-thread modal ownership does not block the `Gõ tắt` WebView2 thread; if the user closes `Gõ tắt` while the file picker is open, the worker can invoke `MessageBoxW` on a destroyed `HWND` or mutate `ENGINE.macro_table` after the UI closed.
  2. In `Gõ tắt`'s JS `keydown` handler (`gui.rs:438`), `Backspace` is not `preventDefault()`'d, so the browser deletes 1 character, and then `vi_bs` (`gui.rs:874`) sends the full `r.backspaces` (which already includes that deleted character) to `__vnkey_apply` whenever `r.backspaces > 1`, deleting 1 extra character during tone-reposition backspaces.
- **Recommended Fix:**
  - Verify `IsWindow` / `MACRO_OPEN` before `MessageBoxW` and before mutating `ENGINE` (or marshal dialog/messagebox execution onto the `Gõ tắt` event loop cleanly).
  - Either `e.preventDefault()` on `Backspace` when `vi_bs` handles it or pass `r.backspaces.saturating_sub(1)` to `__vnkey_apply` (or handle single-char deletion consistently). Also emit `vi_reset` on Arrow/Home/End navigation keys (`gui.rs:434-451`).

### R4. Clippy `not_unsafe_ptr_arg_deref` Compile Errors in `vnkey-engine` FFI
- **Locations:** `vnkey-engine/src/ffi.rs:53-80` (`vnkey_process`), `84-110` (`vnkey_backspace`), `167-182` (`vnkey_add_macro`)
- **Issue:** These three `pub extern "C" fn` functions dereference raw pointer parameters inside `unsafe` blocks without being marked `unsafe fn` (unlike `vnkey_engine_process`, `vnkey_engine_backspace`, and `vnkey_engine_add_macro` in the same file), causing `cargo clippy --manifest-path vnkey-engine\Cargo.toml --all-targets` to fail with 10 errors.
- **Recommended Fix:** Mark them `pub unsafe extern "C" fn` with `# Safety` doc comments (identical C ABI), or add `#[allow(clippy::not_unsafe_ptr_arg_deref)]` + `# Safety` docs if strict signature immutability is preferred.

---

## 4. Optional Cleanups (Duplication, Dead Code, Security Hygiene, Clippy Warnings)

### O1. Consolidate Remaining Duplicated Charset & Input-Method Tables
- **Locations:**
  - `vnkey-windows/src/converter.rs:32-47` (`CS_IDS`, `CS_LABELS`, `charset_from_id`)
  - `vnkey-windows/src/hotkey.rs:170-189` (`CS_IDS`, `CS_NAMES`, `IM_NAMES`)
  - `vnkey-windows/src/main.rs:299-316` (44-element sparse `cs_names` array + `im_names`)
  - `vnkey-windows/src/hook.rs:611-630` (`convert_output` inline match)
  - `vnkey-engine/src/ffi.rs:486-509` (`charset_from_id`)
- **Fix:** Add `Charset::from_id(i32) -> Option<Charset>` on `vnkey_engine::charset::Charset` and expose `IM_NAMES` / `im_name` cleanly; reuse `vnkey_engine::app_charset` everywhere in `vnkey-windows`.

### O2. Deduplicate `send.rs`, `hook.rs`, `macro_table.rs`, and `webview.rs` Helpers
- **Locations:**
  - `vnkey-windows/src/send.rs:176-201`: `send_backspace()` duplicates `send_key(VK_BACK)`.
  - `vnkey-windows/src/send.rs:226-302`: `send_backspaces_and_text` and `send_backspaces_and_raw` share identical console routing, Firefox `U+202F` prefixing, `build_backspace_inputs`, and `SendInput` dispatch.
  - `vnkey-windows/src/hook.rs:404-411`, `439-446`, `506-514`, `554-565`: extract a helper to convert `result.output` with `effective_cs` and send output after dropping the `ENGINE` mutex guard.
  - `vnkey-windows/src/webview.rs:34-40` & `gui.rs:500-526`: pair `CoInitializeEx` in `webview.rs` with an RAII `CoUninitialize` guard (shared helper).
  - `vnkey-engine/src/macro_table.rs:126-183`, `283-298`: extract a private `upsert_entry` helper; also `load_from_json` (`#L382-L413`) is unused by `config.rs` and breaks on escaped `\"` quotes.

### O3. Remove Dead Code & Unused Dependencies
- **Locations:**
  - `vnkey-windows/src/main.rs:25, 45, 201-202, 252-255` and `vnkey-windows/src/send.rs:149-162`: `WM_VNKEY_OUTPUT`, `PENDING_OUTPUT`, and `send_pending_output()` are never written to or posted.
  - `vnkey-windows/src/main.rs:203-206` vs `264-268`: `WM_VNKEY_UPDATE_ICON` is handled redundantly in both the `GetMessageW` loop and `wnd_proc`.
  - `vnkey-windows/Cargo.toml:38-42`: `Win32_Graphics_Direct2D`, `Win32_Graphics_Direct2D_Common`, `Win32_Graphics_DirectWrite`, `Win32_Graphics_Dxgi_Common`, `Foundation_Numerics` are never used in `vnkey-windows/src/`.

### O4. XSS / JS String Escaping in Older WebView2 Dialogs
- **Locations:**
  - `vnkey-windows/src/app_charset.rs:40, 98, 165-167` (`list_json` raw `format!`, `innerHTML` without HTML escaping, `replace('\'', "\\'")` without `\` escaping)
  - `vnkey-windows/src/blacklist.rs:116, 183` (`innerHTML` and `UiEvent::Eval` without escaping)
  - `vnkey-windows/src/converter.rs:258` (manual `.replace(...)` instead of `serde_json::to_string`)
  - `vnkey-windows/src/hotkey.rs:198, 421, 431` (raw JSON/JS interpolation)
- **Fix:** Match `Gõ tắt` (`gui.rs`): serialize IPC payloads with `serde_json::to_string` and escape HTML text in JS (`esc(...)` or `textContent`).

### O5. Clippy & Rust Idiom Warnings
- `vnkey-engine/src/engine.rs:893-896`: `clippy::if_same_then_else` (merge identical `VowelSeq::Nil` arms).
- `vnkey-windows/src/hook.rs:35`: `clippy::declare_interior_mutable_const` — replace `const FALSE: AtomicBool` with `[const { AtomicBool::new(false) }; 256]`.
- `vnkey-engine/src/macro_table.rs:74-96`: `is_multiple_of(2)` / `as_chunks::<2>()` require Rust 1.87+/1.88+; `% 2 != 0` / `chunks_exact(2)` preserve compatibility with older toolchains.
- Remaining minor Clippy warnings (`missing_transmute_annotations`, `needless_return` in `tray.rs` and `engine.rs`, `redundant_closure` in `open_*_window`, `derivable_impls` in `charset/mod.rs` and `hotkey.rs`, `needless_late_init` in `send.rs`, `too_many_arguments` in `gui.rs:54`, `manual_dangling_ptr` in `webview.rs:71`, `doc_lazy_continuation` in `hook.rs:90`).

---

## 5. Nits

- `vnkey-windows/src/osd.rs:59`: `&mut wide[..wide.len() - 1].to_vec()` allocates a second `Vec<u16>` unnecessarily (`&mut wide[..wide.len() - 1]` works in place).
- `vnkey-windows/src/converter.rs:126-133`: `set_clipboard_text` should call `GlobalFree` if `GlobalLock` returns null.
- `vnkey-engine/src/vnlexi.rs:130`: unused `pub const VN_STD_CHAR_OFFSET: u32 = 0x100` (conflicts in name with `charset/mod.rs:116` `0x10000`).
- `vnkey-engine/tests/integration.rs:155-168`: three empty skipped test stubs (`test_telex_ww_then_continue_typing`, `test_telex_w_consecutive`, `test_telex_w_undo_with_tone`).
- `vnkey-windows/src/main.rs:123`: `Global\VnKeyInputMethod` mutex when running as `asInvoker` (may fail with `ERROR_ACCESS_DENIED` in hardened multi-session setups compared to `Local\`).

---

## 6. RAM Usage Investigation (~10 MB vs EVKey's ~6 MB)

Per `tasks/baseline-metrics.md`, `vnkey.exe`'s idle `PrivateMemorySize64` is ~**3.95 MiB** (`4,145,152` bytes) and `WorkingSet64` is ~**24.4 MiB** (Task Manager's active private working set column typically shows ~10 MB). The difference from EVKey (~6 MB) is **not** Rust overhead (both Rust and C++ compile to native code with no GC):

1. **WebView2 (`tao` + `wry`) vs. native Win32 dialogs:** EVKey uses pure Win32 `DialogBox`/`GDI` controls (`user32`/`comctl32`/`gdi32`). `vnkey-windows` embeds `tao` + `wry` (`WebView2Loader.dll` + COM/OLE + Edge WebView2 host) and `serde_json`.
2. **Startup WebView2 launch:** `main.rs:195` calls `gui::open_config_window()` immediately on startup, loading WebView2/COM/WinRT DLLs into `vnkey.exe`'s address space on every launch.
3. **Pages stay resident after close:** Closing the WebView2 window does not unload `WebView2Loader.dll`/COM DLLs or trim the working set (and `webview.rs:39` omits `CoUninitialize`).
