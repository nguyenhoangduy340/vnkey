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
| Idle process WorkingSet64 (2s after launch, temp `APPDATA`) | `25,071,616` bytes (~23.9 MiB) |
| Idle process PrivateMemorySize64 (2s after launch) | `4,005,888` bytes (~3.8 MiB) |
| Idle process CPU (2s after launch) | `0.140625` s |
| `Engine::process()` (0 macros, `macro_enabled=false`) | `138.61` ns/keystroke |
| `Engine::process()` (1,024 macros, `macro_enabled=false`) | `142.93` ns/keystroke |
| `Engine::process()` (1,024 macros, `macro_enabled=true`) | `163.74` ns/keystroke |
