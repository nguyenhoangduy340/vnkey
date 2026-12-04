# Chính sách bảo mật — Phong 3 Bão Táp

## Phiên bản được hỗ trợ

| Phiên bản | Hỗ trợ |
| --------- | ------ |
| 1.0.x     | ✅      |
| < 1.0     | ❌      |

## Báo cáo lỗ hổng bảo mật

Nếu bạn phát hiện lỗ hổng bảo mật trong Phong 3 Bão Táp, **vui lòng KHÔNG mở issue công khai**.

Thay vào đó, hãy báo cáo qua kênh riêng tư:

- **GitHub Private Vulnerability Reporting** (mục Security Advisories của repository).

Vui lòng cung cấp:

1. Mô tả lỗ hổng
2. Các bước để tái hiện
3. Phiên bản Phong 3 Bão Táp và hệ điều hành bị ảnh hưởng
4. Mức độ nghiêm trọng theo đánh giá của bạn

## Quy trình xử lý

- Xác nhận nhận báo cáo trong vòng **48 giờ**
- Đánh giá và phân loại mức độ nghiêm trọng
- Phát hành bản vá và thông báo công khai

## Lưu ý về Phong 3 Bão Táp

Phong 3 Bão Táp là bộ gõ tiếng Việt chạy với quyền hạn bình thường (không yêu cầu admin/root). Trên Windows, ứng dụng sử dụng keyboard hook (`SetWindowsHookEx`) để xử lý phím — đây là API chuẩn của Windows cho input method.
