# Đóng góp cho Phong 3 Bão Táp

Cảm ơn bạn quan tâm đến Phong 3 Bão Táp (`phong-3-bao-tap`)! Dưới đây là hướng dẫn để đóng góp cho dự án.

## Báo lỗi (Bug Report)

Mở issue mới với mẫu `bug_report.yml` kèm các thông tin:

- Hệ điều hành và phiên bản Windows (VD: Windows 11 24H2, Windows 10 22H2)
- Phiên bản Phong 3 Bão Táp
- Kiểu gõ đang dùng (Telex, VNI, …)
- Các bước để tái hiện lỗi
- Kết quả mong đợi vs kết quả thực tế

## Đề xuất tính năng

Mở issue mới với mẫu `feature_request.yml` mô tả tính năng bạn muốn và lý do.

## Gửi Pull Request

1. **Fork** repo và tạo branch từ `master`
2. Đặt tên branch rõ ràng: `fix/ten-loi` hoặc `feat/tinh-nang-moi`
3. Đảm bảo code biên dịch thành công và test pass:
   ```bash
   cd phong-3-bao-tap-engine && cargo test
   ```
4. Mỗi PR nên tập trung vào **một vấn đề duy nhất**
5. Viết commit message rõ ràng theo format:
   ```
   fix: mô tả ngắn gọn
   feat: mô tả ngắn gọn
   ```

## Kiến trúc dự án

```
phong-3-bao-tap-engine/    Rust     Core engine
phong-3-bao-tap-windows/   Rust     Ứng dụng Windows (Win32 + WebView2)
```

- **phong-3-bao-tap-engine** là thư viện xử lý tiếng Việt cốt lõi dùng chung cho `phong-3-bao-tap-windows`.

## Môi trường phát triển

### Yêu cầu
- Rust toolchain (stable)

### Windows
```powershell
cd phong-3-bao-tap-windows
cargo build --release
```

## Quy tắc ứng xử

Dự án tuân theo [Quy tắc ứng xử](CODE_OF_CONDUCT.md). Bằng việc đóng góp, bạn đồng ý tuân thủ quy tắc này.

## Giấy phép

Phong 3 Bão Táp sử dụng [GPL-3.0](LICENSE). Mọi đóng góp đều được phát hành theo giấy phép này.
