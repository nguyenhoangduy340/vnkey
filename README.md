# VnKey — Bộ gõ tiếng Việt cho Windows

[![License: GPL v3](https://img.shields.io/badge/license-GPL--3.0-blue)](LICENSE)

VnKey là bộ gõ tiếng Việt mã nguồn mở cho **Windows**, engine viết bằng **Rust**.

**Website:** [https://vnkey.app](https://vnkey.app)

## Kiến trúc

```
vnkey-engine/    (Rust)    Core engine xử lý tiếng Việt & bảng gõ tắt
vnkey-windows/   (Rust)    Ứng dụng Windows — Win32 + WebView2
```

## Tính năng

- **Kiểu gõ:** Telex, Simple Telex, VNI, VIQR (Windows có thêm MS Vietnamese)
- **Bảng mã:** 15 bảng mã — Unicode UTF-8, TCVN3, VNI Windows, VISCII, VPS, VIQR, NCR, CP-1258, …
- **Kiểm tra chính tả** — tự phục hồi ký tự ASCII nếu từ không hợp lệ
- **Bỏ dấu tự do** — đặt dấu thanh ở vị trí tuỳ ý
- **Kiểu mới** (oà, uý) — theo quy tắc chính tả hiện đại
- **Chuyển đổi bảng mã clipboard** — chuyển text giữa Unicode và các bảng mã legacy
- **Cấu hình chung** `config.json` — dùng chung trên mọi nền tảng

## Cài đặt

### Windows

Tải `vnkey.exe` từ [trang phát hành](https://github.com/marixdev/vnkey/releases) — chạy trực tiếp, không cần cài đặt.

Hoặc build từ source:
```powershell
cd vnkey-windows
cargo build --release
# → target\release\vnkey.exe
```

## Sử dụng

### Windows

| Thao tác | Cách thực hiện |
|----------|---------------|
| Chuyển Việt/Anh | `Ctrl+Shift` hoặc click trái icon tray |
| Mở menu | Click phải icon tray |
| Mở cấu hình | Double-click icon tray |

## Cấu trúc dự án

```
vnkey-engine/              Rust engine — core xử lý tiếng Việt
  src/
    engine.rs              Engine chính (process key, backspace, reset)
    input.rs               Định nghĩa kiểu gõ (Telex, VNI, …)
    vnlexi.rs              Xử lý ngữ pháp tiếng Việt (âm, vần, thanh)
    macro_table.rs         Bảng gõ tắt & parser/serializer EVKey
    charset/               Chuyển đổi bảng mã
  tests/integration.rs     Test cases

vnkey-windows/             Ứng dụng Windows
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

```bash
cd vnkey-engine
cargo test
```

## Giấy phép

Toàn bộ dự án được phát hành theo giấy phép **GPL-3.0-or-later**.

## Privacy Policy

This program will not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it.

## Code Signing Policy

Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by [SignPath Foundation](https://signpath.org/).

- Committers and reviewers: [Members](https://github.com/orgs/marixdev/people)
- Approvers: [Owners](https://github.com/orgs/marixdev/people?query=role%3Aowner)
- Privacy policy: see [Privacy Policy](#privacy-policy) above

## Lời cảm ơn

Dự án lấy cảm hứng từ [Unikey](https://www.unikey.org/) của Phạm Kim Long và các bộ gõ tiếng Việt khác.
