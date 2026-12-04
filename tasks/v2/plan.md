# Implementation Plan: Phong 3 Bão Táp (`phong-3-bao-tap`) — Rebrand, Hardening & Code Cleanup (V2)

Source spec: [SPEC.md](SPEC.md)  
Audit source: [messy-code-scan-04122026.md](../../messy-code-scan-04122026.md)  
Deferred V3 spec: [tasks/v3/SPEC.md](../v3/SPEC.md)

## Overview

Execute Batches 1–3 from [SPEC.md](SPEC.md) in strict dependency order: first rebrand all folders, crates, binaries, FFI exports, OS identifiers, UI strings, CI, templates, and docs from `vnkey`/`VnKey` to `phong-3-bao-tap`/`Phong 3 Bão Táp` (Batch 1), then fix the critical/required correctness, handle-leak, hot-path hook, and FFI safety bugs (Batch 2), and finally consolidate duplicated tables/helpers, remove dead code/unused dependencies, harden WebView2 escaping + COM cleanup, and reach zero Clippy warnings under `-D warnings` (Batch 3). All existing user-facing behavior stays unchanged.

## Dependency Graph

```text
Phase 1: Batch 1 — Full Rebrand (Execute First)
  Task 1 (Engine crate rename + FFI p3bt_*)
    └──► Task 2 (Windows crate/manifest rename + core runtime identifiers)
            ├──► Task 3 (Tray, Info, Main Config/Macro UI rebrand)
            └──► Task 4 (Converter, Blacklist, Hotkey, AppCharset UI rebrand)
                    │
                    ├── (Tasks 1–4) ──► Task 5 (CI, docs, templates, Cargo.lock, CodeGraph)
                    │
                    ▼ [Checkpoint 1: Both crates build & test under new names]
Phase 2: Batch 2 — Critical & Required Fixes
  ├──► Task 6 (gui.rs VNU charset bug fix using app_charset)
  ├──► Task 7 (blacklist.rs RAII OwnedHandle + cached foreground HWND in hook.rs)
  ├──► Task 8 (hook.rs double-byte backspaces_bytes)
  ├──► Task 9 (gui.rs Gõ tắt dialog lifetime + vi_bs off-by-1 + vi_reset)
  └──► Task 10 (ffi.rs unsafe extern "C" signatures)
          │
          ▼ [Checkpoint 2: All tests + regression checks pass, FFI Clippy errors = 0]
Phase 3: Batch 3 — Cleanup, Deduplication & Zero-Warning Clippy
  Task 11 (Engine Charset::from_id, try_cs_name, IM_NAMES, MacroTable upsert_entry, engine Clippy clean)
    └──► Task 12 (Windows table consolidation, dead code & Cargo.toml cleanup, send/hook dedup)
            └──► Task 13 (ComAptGuard, WebView2 escaping, osd/converter nits, -D warnings clean)
                    │
                    ▼ [Checkpoint 3: Full test, Clippy -D warnings, release binary & bench]
```

## Architecture Decisions

- **Rebrand before bug fixes (Batch 1 first):** Renaming directories, package names, and `p3bt_*`/`WM_P3BT_*` symbols upfront prevents merge/path conflicts and ensures every subsequent test and Clippy run targets `phong-3-bao-tap-engine` and `phong-3-bao-tap-windows`.
- **Keep [tasks/v3/SPEC.md](../v3/SPEC.md) (V3 / Batch 4) separate and deferred:** Batches 1–3 keep the existing WebView2 UI working identically (fixing its `VNU` bug, modal lifetime, `vi_bs` off-by-1, `ComAptGuard`, and escaping so it is safe and Clippy-clean today), while leaving the pure-Win32 rewrite cleanly isolated for later.
- **Single source of truth for charsets & IM names:** `phong_3_bao_tap_engine::charset::Charset::from_id` and `phong_3_bao_tap_engine::app_charset` own all charset/IM mappings (`cs_name` keeps `"UTF-8"` fallback; `try_cs_name` handles unknown IDs for `main.rs`/`hotkey.rs`; `tray.rs` retains static `w!("...")` `PCWSTR` menu labels).
- **Zero-syscall / zero-alloc steady-state keyboard hook:** Cache `(valid: bool, hwnd: isize, exe: Option<String>, is_blacklisted: bool)` in `blacklist.rs` and refresh only when `GetForegroundWindow()` changes or `BLACKLIST` mutates (never marking valid if `try_lock()` contends). Keep `main.rs`'s active `GetMessageW` `WM_P3BT_UPDATE_ICON` loop handler and remove the unreachable `wnd_proc` arm.
- **Preserve GPL-3.0-or-later license & fork attribution:** Remove `vnkey.app` / `marixdev/vnkey` product links and SignPath org slugs while keeping required GPL-3.0 licensing and upstream fork attribution in `LICENSE` / `README.md`.

## Task List

Detailed acceptance criteria, verification commands, and file lists live in [todo.md](todo.md).

### Phase 1: Batch 1 — Full Rebrand to `phong-3-bao-tap` (Execute First)
- [x] Task 1: Rename `vnkey-engine/` → `phong-3-bao-tap-engine/` and rebrand crate, lib, FFI (`p3bt_*`), examples, and tests
- [x] Task 2: Rename `vnkey-windows/` → `phong-3-bao-tap-windows/`, `vnkey.manifest` → `phong-3-bao-tap.manifest`, and rebrand core OS/runtime identifiers
- [x] Task 3: Rebrand tray, info, and Config/Macro UI titles & remove upstream URLs (`tray.rs`, `info.rs`, `gui.rs`)
- [x] Task 4: Rebrand secondary WebView2 dialogs (`blacklist.rs`, `converter.rs`, `hotkey.rs`, `app_charset.rs`)
- [x] Task 5: Update CI workflow, `README.md`, `CHANGELOG.md`, GitHub templates/community docs, and `tests/firefox_test.py`

### Checkpoint 1: After Batch 1 (Tasks 1–5)
- [x] Both renamed crates compile and pass all 44 + 15 tests; release `phong-3-bao-tap.exe` builds; grep confirms zero unintended `vnkey`/`VnKey` identifiers in source/UI/CI

### Phase 2: Batch 2 — Critical & Required Fixes
- [x] Task 6: Fix `gui.rs` `VNU` (`25`) / `VNI Windows` / `VNI Mac` charset bug using `app_charset`
- [x] Task 7: Fix `blacklist.rs` `HANDLE` leak (`OwnedHandle`), poison panic, and uncached `hook.rs` foreground lookup
- [x] Task 8: Pass `result.backspaces_bytes` for double-byte charsets (`40..=43`) in `hook.rs`
- [x] Task 9: Fix `gui.rs` `Gõ tắt` cross-thread modal lifetime checks and `vi_bs` off-by-1 + navigation `vi_reset`
- [x] Task 10: Mark `p3bt_process`, `p3bt_backspace`, and `p3bt_add_macro` as `unsafe extern "C"` in `ffi.rs`

### Checkpoint 2: After Batch 2 (Tasks 6–10)
- [x] All existing + new Batch 2 regression tests pass; `phong-3-bao-tap-engine` Clippy has 0 errors

### Phase 3: Batch 3 — Cleanup, Deduplication & Zero-Warning Clippy
- [ ] Task 11: Add `Charset::from_id`, `try_cs_name` & `IM_NAMES`, deduplicate `MacroTable::upsert_entry`, remove unused `vnlexi::VN_STD_CHAR_OFFSET`, and clear all engine Clippy warnings
- [ ] Task 12: Consolidate Windows charset/IM tables, remove dead `PENDING_OUTPUT`/`WM_P3BT_OUTPUT`, duplicate `wnd_proc` `WM_P3BT_UPDATE_ICON` arm & unused `Cargo.toml` features, and deduplicate `send.rs` & `hook.rs`
- [ ] Task 13: Add `ComAptGuard` & `without_provenance` icon fix to `webview.rs`, escape WebView2 JSON/HTML/JS in older dialogs, fix `osd.rs`/`converter.rs` nits, and clear all Windows Clippy warnings

### Checkpoint 3: Complete (After Batch 3)
- [ ] All `SPEC.md` Success Criteria verified (`cargo test`, `cargo clippy -- -D warnings` on default & `--features debug_hook`, release `phong-3-bao-tap.exe` build, `Engine::process()` benchmark `≤10%` of baseline)
- [ ] Carry-over desktop smoke verification checklist run on Windows

## Risks and Mitigations

| Risk | Impact | Mitigation |
|---|---|---|
| Directory renames (`git mv`) break workspace build mid-task | Medium | Rename `phong-3-bao-tap-engine` in Task 1 (updating `vnkey-windows/Cargo.toml` path) then rename `phong-3-bao-tap-windows` immediately in Task 2 |
| `PostThreadMessageW` icon updates silently drop if `GetMessageW` loop handler is deleted | High | Remove unreachable `wnd_proc` `WM_P3BT_UPDATE_ICON` arm and keep the active `GetMessageW` loop check |
| `std::ptr::dangling::<u16>()` evaluates to `2` and breaks `MAKEINTRESOURCEW(1)` icon | Medium | Use `std::ptr::without_provenance::<u16>(1)` in `webview.rs:71` |
| Cached `blacklist` state goes stale when UI edits blacklist or `try_lock` fails | Medium | Invalidate cache on `add`/`remove`/`pick`/`config::apply_config`, use `valid: bool` instead of `0` sentinel, and never mark valid when `try_lock()` contends |
| `MacroTable::upsert_entry` subtly changes `EvkeyImportStats` counts | Medium | Preserve exact `imported` vs `overwritten_duplicates` distinction and verify with `test_macro_evkey_import_export_and_encodings` + `test_macro_capacity_2048_and_update_at_cap` |
| WebView2 `serde_json` escaping changes single-quote JS eval strings | Low | Pass `serde_json::to_string` outputs directly as JS function arguments inside `UiEvent::Eval` rather than single-quoted templates |

## Open Questions

None.
