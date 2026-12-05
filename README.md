# Phong 3 Bão Táp — Bộ gõ tiếng Việt cho Windows & macOS (Apple Silicon)

[![License: GPL v3](https://img.shields.io/badge/license-GPL--3.0-blue)](LICENSE)

**Phong 3 Bão Táp** (`phong-3-bao-tap`) là bộ gõ tiếng Việt mã nguồn mở cho **Windows** và **macOS (Apple Silicon M-series)**, phát triển (fork) từ dự án mã nguồn mở VnKey (GPL-3.0-or-later) với engine viết bằng **Rust**.

## Kiến trúc

```text
phong-3-bao-tap-engine/    (Rust)    Core engine xử lý tiếng Việt & bảng gõ tắt
phong-3-bao-tap-windows/   (Rust)    Ứng dụng Windows — Native Win32
phong-3-bao-tap-macos/     (Swift)   Ứng dụng macOS (Apple Silicon) — Native AppKit + CGEventTap
```

## Tính năng

- **Kiểu gõ:** Simple Telex (mặc định, hỗ trợ `w` → `ư`, `ww` → `w`, giữ nguyên `[`/`]`/`{`/`}`), Telex, VNI
- **Bảng mã:** Unicode, UTF-8, NCR Decimal/Hex, CP-1258, VIQR, TCVN3, VPS, VISCII, VNU, VNI Windows, VNI Mac
- **Gõ tắt (Auto-text):** tương thích định dạng EVKey (`key||value`), tối đa 2.048 mục, lưu riêng tại `%APPDATA%\phong-3-bao-tap\macros.txt`
- **Tùy chọn:** Kiểm tra chính tả, Bỏ dấu tự do, Kiểu mới (oà, uý), Gõ tắt (Auto-text), Khởi động cùng Windows
- **Công cụ:** Loại trừ ứng dụng, gán phím tắt (Chuyển Việt/Anh và chuyển nhanh bảng mã/kiểu gõ), quản lý gõ tắt
- **Chạy quyền người dùng thường (`asInvoker`)**, 100% offline, không gửi dữ liệu ra ngoài

## Cài đặt / Build từ mã nguồn

### Windows
```powershell
cd phong-3-bao-tap-windows
cargo build --release
# → target\release\phong-3-bao-tap.exe
```

### macOS (Apple Silicon — M-series, macOS 13+)
- **Cài đặt từ file phát hành:** Tải `Phong-3-Bao-Tap-macOS-arm64.dmg`, kéo `Phong 3 Bao Tap.app` vào `Applications`.
  - Do bản build dùng ad-hoc signing, lần mở đầu tiên chạy `xattr -cr "/Applications/Phong 3 Bao Tap.app"` (hoặc chuột phải → **Open**) và cấp quyền **Accessibility** (`System Settings → Privacy & Security → Accessibility`).
- **Build & đóng gói `.dmg` từ mã nguồn (trên Mac Apple Silicon):**
```bash
rustup target add aarch64-apple-darwin
./phong-3-bao-tap-macos/scripts/package_dmg.sh
# → phong-3-bao-tap-macos/dist/Phong-3-Bao-Tap-macOS-arm64.dmg
```

## Sử dụng

| Thao tác | Cách thực hiện |
|----------|---------------|
| Chuyển Việt/Anh | `Ctrl+Shift` (hoặc phím tắt tuỳ chỉnh) hoặc click trái icon tray |
| Mở menu | Click phải icon tray |
| Mở cấu hình | Double-click icon tray |

## Cấu trúc dự án

```text
phong-3-bao-tap-engine/    Rust engine — core xử lý tiếng Việt
  src/
    engine.rs              Engine chính (process key, backspace, reset)
    input.rs               Định nghĩa kiểu gõ (Telex, Simple Telex, VNI, …)
    vnlexi.rs              Xử lý ngữ pháp tiếng Việt (âm, vần, thanh)
    macro_table.rs         Bảng gõ tắt & parser/serializer EVKey
    charset/               Chuyển đổi bảng mã & danh mục bảng mã
    ffi.rs                 Giao diện C FFI
  tests/integration.rs     Test cases

phong-3-bao-tap-windows/   Ứng dụng Windows (Native Win32)
  src/
    main.rs                Entry point, message pump
    hook.rs                WH_KEYBOARD_LL keyboard hook
    send.rs                SendInput (backspace + Unicode text)
    tray.rs                System tray icon + context menu
    gui.rs                 Cửa sổ cấu hình chính (Win32)
    ui_win32.rs            Trợ giúp Win32 & DPI layout dùng chung
    macro_gui.rs           Cửa sổ quản lý Gõ tắt & import/export EVKey
    osd.rs                 OSD toast notification
    config.rs              Đọc/ghi config.json & macros.txt
    blacklist.rs           Loại trừ ứng dụng
    hotkey.rs              Gán phím tắt
    debug_log.rs           Ghi log gỡ lỗi (feature debug_hook)
```

## Test

```powershell
cargo test --manifest-path phong-3-bao-tap-engine\Cargo.toml
cargo test --manifest-path phong-3-bao-tap-windows\Cargo.toml
```

Trên macOS (Apple Silicon):
```bash
swift test --package-path phong-3-bao-tap-macos
```

## Giấy phép & Bản quyền

Toàn bộ dự án được phát hành theo giấy phép **GPL-3.0-or-later** (xem [LICENSE](LICENSE)).

## Privacy Policy

This program is 100% offline and does not transfer any information to other networked systems.

## Lời cảm ơn

Dự án được phát triển từ mã nguồn mở VnKey (GPL-3.0-or-later) và lấy cảm hứng từ [Unikey](https://www.unikey.org/) của Phạm Kim Long cùng các bộ gõ tiếng Việt mã nguồn mở khác.
