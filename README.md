# Phong 3 Bão Táp — Bộ gõ tiếng Việt cho Windows

[![License: GPL v3](https://img.shields.io/badge/license-GPL--3.0-blue)](LICENSE)

**Phong 3 Bão Táp** (`phong-3-bao-tap`) là bộ gõ tiếng Việt mã nguồn mở cho **Windows**, phát triển (fork) từ dự án mã nguồn mở VnKey (GPL-3.0-or-later) với engine viết bằng **Rust**.

## Kiến trúc

```text
phong-3-bao-tap-engine/    (Rust)    Core engine xử lý tiếng Việt & bảng gõ tắt
phong-3-bao-tap-windows/   (Rust)    Ứng dụng Windows — Win32 + WebView2
```

## Tính năng

- **Kiểu gõ:** Telex, Simple Telex, VNI, VIQR, MS Vietnamese
- **Bảng mã:** Unicode, UTF-8, NCR Decimal/Hex, CP-1258, VIQR, TCVN3, VPS, VISCII, VNU, VNI Windows, VNI Mac
- **Gõ tắt (Auto-text):** tương thích định dạng EVKey (`key||value`), tối đa 2.048 mục, lưu riêng tại `%APPDATA%\phong-3-bao-tap\macros.txt`
- **Kiểm tra chính tả, Bỏ dấu tự do, Kiểu mới (oà, uý), Tiếng Tây Nguyên (Êđê)**
- **Chuyển đổi bảng mã clipboard & văn bản**, loại trừ ứng dụng, bảng mã theo ứng dụng, phím tắt tuỳ chỉnh
- **Chạy quyền người dùng thường (`asInvoker`)**, 100% offline, không gửi dữ liệu ra ngoài

## Cài đặt / Build từ mã nguồn

```powershell
cd phong-3-bao-tap-windows
cargo build --release
# → target\release\phong-3-bao-tap.exe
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
    input.rs               Định nghĩa kiểu gõ (Telex, VNI, …)
    vnlexi.rs              Xử lý ngữ pháp tiếng Việt (âm, vần, thanh)
    macro_table.rs         Bảng gõ tắt & parser/serializer EVKey
    charset/               Chuyển đổi bảng mã
  tests/integration.rs     Test cases

phong-3-bao-tap-windows/   Ứng dụng Windows
  src/
    main.rs                Entry point, message pump
    hook.rs                WH_KEYBOARD_LL keyboard hook
    send.rs                SendInput (backspace + Unicode text)
    tray.rs                System tray icon + context menu
    gui.rs                 Cửa sổ cấu hình & Gõ tắt (WebView2)
    webview.rs             Shared WebView2 + owner HWND helper
    osd.rs                 OSD toast notification
    info.rs                Cửa sổ giới thiệu
    config.rs              Đọc/ghi config.json & macros.txt
    converter.rs           Chuyển đổi bảng mã clipboard
    blacklist.rs           Loại trừ ứng dụng
    hotkey.rs              Gán phím tắt
```

## Test

```powershell
cargo test --manifest-path phong-3-bao-tap-engine\Cargo.toml
cargo test --manifest-path phong-3-bao-tap-windows\Cargo.toml
```

## Giấy phép & Bản quyền

Toàn bộ dự án được phát hành theo giấy phép **GPL-3.0-or-later** (xem [LICENSE](LICENSE)).

## Privacy Policy

This program is 100% offline and does not transfer any information to other networked systems.

## Lời cảm ơn

Dự án được phát triển từ mã nguồn mở VnKey (GPL-3.0-or-later) và lấy cảm hứng từ [Unikey](https://www.unikey.org/) của Phạm Kim Long cùng các bộ gõ tiếng Việt mã nguồn mở khác.
