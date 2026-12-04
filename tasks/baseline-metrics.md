# Baseline Metrics (`snapshot-28-11-16-46`)

- **Git tag:** `snapshot-28-11-16-46`
- **Commit:** `b75cdc0f5cbee954364212cfceb85f788d84809a`
- **Toolchain:** `cargo 1.100.1` (`stable-x86_64-pc-windows-msvc`), VS 2022 BuildTools `17.14.45`

## Observed Measurements

| Metric | Observed Baseline Value |
|---|---|
| `vnkey-engine` unit/integration tests | 38 passed, 0 failed |
| Release `vnkey.exe` binary size | `1,158,656` bytes |
| `vnkey_debug` string occurrences in release `vnkey.exe` | `2` |
| Idle process `WorkingSet64` (2s after launch, temp `APPDATA`) | `25,071,616` bytes (~23.9 MiB) |
| Idle process `PrivateMemorySize64` (2s after launch) | `4,005,888` bytes (~3.8 MiB) |
| Idle process CPU (2s after launch) | `0.140625` s |
| Active desktop typing RAM/CPU | Pending interactive desktop session in Task 9 (`keybd_event` in headless session did not reach window: `TEXT_LEN=0`) |
| `Engine::process()` (0 macros, `macro_enabled=false`) | `138.61` ns/keystroke |
| `Engine::process()` (1,024 macros, `macro_enabled=false`) | `142.93` ns/keystroke |
| `Engine::process()` (1,024 macros, `macro_enabled=true`) | `163.74` ns/keystroke |

## Engine Micro-Benchmark Reproduction Details *(updated after dual agent review)*

- **Harness path:** `C:\Users\Daniel\.gemini\antigravity\brain\6642302b-d54c-468a-b969-4c9be58d74ba\scratch\baseline_bench`
- **Command:** `cargo run --release --manifest-path "C:\Users\Daniel\.gemini\antigravity\brain\6642302b-d54c-468a-b969-4c9be58d74ba\scratch\baseline_bench\Cargo.toml"`
- **Configuration:** `InputMethod::Telex`, `viet_mode = true`, synthetic macros `k0000`..`k1023` -> `"giá trị {i}"`.
- **Corpus (10 words, 85 keystrokes/round × 2,000 iterations = 170,000 `Engine::process()` calls after 1-round warmup):**
  `["tieengs ", "vieejt ", "dduwowcj ", "khong ", "k0001 ", "k0500 ", "k1023 ", "nguowif ", "thuowngf ", "xinchao "]`
- **Saved baseline binary:** `C:\Users\Daniel\.gemini\antigravity\brain\6642302b-d54c-468a-b969-4c9be58d74ba\scratch\vnkey-baseline.exe`

## Phase 4 Side-by-Side Comparison (`snapshot-28-11-16-46` vs. `dev`)

Measured back-to-back in the same session (3 interleaved 20,000-iteration runs = 1,700,000 `Engine::process()` calls/point; median reported):

| Metric | `snapshot-28-11-16-46` | `dev` | Delta |
|---|---|---|---|
| `Engine::process()` `0` macros (`macro_enabled=false`) | `174.19` ns/key | `167.41` ns/key | `-3.89%` |
| `Engine::process()` `1,024` macros (`macro_enabled=false`) | `155.61` ns/key | `164.11` ns/key | `+5.46%` |
| `Engine::process()` `1,024` macros (`macro_enabled=true`) | `186.68` ns/key | `197.22` ns/key | `+5.65%` |
| `Engine::process()` `2,048` macros (`macro_enabled=true`) | N/A (`186.68` ref @ 1,024) | `193.67` ns/key | `+3.74%` vs `1,024` ref |
| `cargo test --release -- --nocapture bench_` (`dev`, 2,000 iters) | N/A | `163.40` / `181.81` / `198.28` / `224.83` ns/key | In-repo `bench_` check |
| Release `vnkey.exe` binary size | `1,158,656` bytes | `1,261,056` bytes | `+8.84%` |
| Idle `WorkingSet64` (2s, isolated `APPDATA`) | `24,686,592` bytes | `25,579,520` bytes | `+3.62%` |
| Idle `PrivateMemorySize64` (2s) | `4,091,904` bytes | `4,145,152` bytes | `+1.30%` |
| Idle CPU (2s) | `0.171875` s | `0.078125` s | `-54.5%` |
| Release binary strings (`vnkey_debug`, `runas`, `TokenElevation`, `IDM_RUNAS`, `is_elevated`) | `vnkey_debug=2` (and admin UI present) | `0` (only `"run_as_admin"` migration key literal in `config.rs`) | Clean |
| Active desktop typing RAM/CPU | Headless session cannot drive desktop IME apps | Pending interactive desktop check | Deferred to user |
