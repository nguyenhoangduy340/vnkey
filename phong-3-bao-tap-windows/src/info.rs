//! Cửa sổ giới thiệu — tao + wry.

use crate::webview::{self, UiEvent};
use std::sync::atomic::{AtomicBool, Ordering};

static INFO_OPEN: AtomicBool = AtomicBool::new(false);

pub fn open_info_window() {
    if INFO_OPEN.swap(true, Ordering::SeqCst) { return; }
    std::thread::spawn(|| {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run_info()));
        if let Err(e) = r { eprintln!("[info] panic: {e:?}"); }
        INFO_OPEN.store(false, Ordering::Relaxed);
    });
}

fn build_html() -> String {
    let ver = crate::gui::VERSION;
    let body = format!(r##"
<div class="container" style="text-align:center">
  <div style="padding:12px 0">
    <div style="font-size:48px">⌨</div>
    <h1 style="font-size:22px;color:var(--accent);margin:8px 0">Phong 3 Bão Táp {ver}</h1>
    <p style="color:var(--text-dim);font-size:13px">Bộ gõ tiếng Việt cho Windows</p>
  </div>
  <div class="group" style="text-align:left">
    <div class="group-title">Thông tin</div>
    <p style="font-size:13px;line-height:1.8;color:var(--text-dim)">
      <b style="color:var(--text)">Tác giả:</b> Phong 3 Bão Táp (fork mã nguồn mở GPL-3.0)<br>
      <b style="color:var(--text)">Giấy phép:</b> GPL-3.0<br>
      <b style="color:var(--text)">Engine:</b> phong-3-bao-tap-engine (Rust)<br>
      <b style="color:var(--text)">GUI:</b> WebView2 + tao/wry<br>
      <b style="color:var(--text)">Quyền hạn:</b> Chạy ở quyền người dùng thường (không yêu cầu Admin; cửa sổ chạy quyền Admin sẽ gõ tiếng Anh mặc định theo cơ chế bảo mật Windows UIPI)
    </p>
  </div>
  <div style="display:flex;gap:8px;justify-content:center">
    <button onclick="cmd({{cmd:'close'}})">Đóng</button>
  </div>
</div>
"##);
    webview::html(&body, "")
}

fn handle_ipc(body: &str, proxy: tao::event_loop::EventLoopProxy<UiEvent>) {
    let msg: serde_json::Value = match serde_json::from_str(body) {
        Ok(v) => v, Err(_) => return,
    };
    let cmd = msg["cmd"].as_str().unwrap_or("");
    match cmd {
        "close" => { let _ = proxy.send_event(UiEvent::Close); }
        _ => {}
    }
}

fn run_info() {
    let html = build_html();
    webview::run_webview("Giới thiệu Phong 3 Bão Táp", 360.0, 420.0, &html, handle_ipc);
}

#[cfg(test)]
mod tests {
    use super::build_html;

    #[test]
    fn test_info_contains_uipi_notice() {
        let html = build_html();
        assert!(
            html.contains("UIPI") || html.contains("quyền Admin"),
            "Info dialog should explain standard-user UIPI boundary"
        );
    }
}
