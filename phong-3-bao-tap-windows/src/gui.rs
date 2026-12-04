//! Cửa sổ cấu hình — tao + wry (WebView2).

use crate::webview::{self, UiEvent};
use crate::ENGINE;
use phong_3_bao_tap_engine::app_charset::{CS_NAMES, cs_index, cs_value};
use std::sync::atomic::{AtomicBool, Ordering};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

static GUI_OPEN: AtomicBool = AtomicBool::new(false);

pub fn open_config_window() {
    if GUI_OPEN.swap(true, Ordering::SeqCst) { return; }
    std::thread::spawn(|| {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run_config()));
        if let Err(e) = r { eprintln!("[gui] panic: {e:?}"); }
        GUI_OPEN.store(false, Ordering::Relaxed);
    });
}

// ── Auto-start (registry) ───────────────────────────────────────────────────

fn is_auto_start_enabled() -> bool {
    use std::os::windows::process::CommandExt;
    std::process::Command::new("reg")
        .args(["query", r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run", "/v", "Phong3BaoTap"])
        .creation_flags(0x08000000).output()
        .map(|o| o.status.success()).unwrap_or(false)
}

fn set_auto_start(enable: bool) {
    use std::os::windows::process::CommandExt;
    if enable {
        let exe = std::env::current_exe().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
        let _ = std::process::Command::new("reg")
            .args(["add", r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                   "/v", "Phong3BaoTap", "/t", "REG_SZ", "/d", &format!("\"{exe}\""), "/f"])
            .creation_flags(0x08000000).output();
    } else {
        let _ = std::process::Command::new("reg")
            .args(["delete", r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                   "/v", "Phong3BaoTap", "/f"])
            .creation_flags(0x08000000).output();
    }
}

// ── HTML ─────────────────────────────────────────────────────────────────────

fn build_html(im: i32, cs: i32, spell: bool, free: bool, modern: bool,
              ede: bool, macro_en: bool, auto_start: bool) -> String {
    let cs_idx = cs_index(cs);
    let cs_opts: String = CS_NAMES.iter().enumerate().map(|(i, n)|
        if i == cs_idx { format!(r#"<option value="{i}" selected>{n}</option>"#) }
        else { format!(r#"<option value="{i}">{n}</option>"#) }
    ).collect();

    let im_names = ["Telex","Simple Telex","VNI","VIQR","MS Vietnamese"];
    let im_opts: String = im_names.iter().enumerate().map(|(i, n)|
        if i == im as usize { format!(r#"<option value="{i}" selected>{n}</option>"#) }
        else { format!(r#"<option value="{i}">{n}</option>"#) }
    ).collect();

    fn ck(v: bool) -> &'static str { if v { "checked" } else { "" } }

    let body = format!(r##"
<div class="container">
  <div style="display:flex;align-items:center;gap:10px">
    <div style="width:36px;height:36px;background:var(--accent);border-radius:8px;display:flex;align-items:center;justify-content:center;color:#fff;font-size:15px;font-weight:700">P3</div>
    <div>
      <div style="font-weight:600;font-size:14px">Phong 3 Bão Táp</div>
      <div style="font-size:11px;color:var(--text-dim)">Phiên bản {ver}</div>
    </div>
    <span style="flex:1"></span>
    <span class="link" onclick="cmd({{cmd:'info'}})">Giới thiệu</span>
  </div>
  <div style="display:flex;gap:12px;align-items:stretch">
    <div style="flex:1;display:flex;flex-direction:column;gap:8px;min-width:0">
      <div class="row" style="gap:8px">
        <div class="group">
          <div class="group-title">Bảng mã</div>
          <select id="cs" onchange="cmd({{cmd:'cs',v:+this.value}})">{cs_opts}</select>
        </div>
        <div class="group">
          <div class="group-title">Kiểu gõ</div>
          <select id="im" onchange="cmd({{cmd:'im',v:+this.value}})">{im_opts}</select>
        </div>
      </div>
      <div class="group" style="flex:1">
        <div class="group-title">Tùy chọn</div>
        <div class="checkbox-grid">
          <label class="cb-item"><input type="checkbox" {spell} onchange="cmd({{cmd:'spell',v:this.checked}})">Kiểm tra chính tả</label>
          <label class="cb-item"><input type="checkbox" {free} onchange="cmd({{cmd:'free',v:this.checked}})">Bỏ dấu tự do</label>
          <label class="cb-item"><input type="checkbox" {modern} onchange="cmd({{cmd:'modern',v:this.checked}})">Kiểu mới (oà, uý)</label>
          <label class="cb-item"><input type="checkbox" {ede} onchange="cmd({{cmd:'ede',v:this.checked}})">Tiếng Tây Nguyên (Êđê)</label>
          <label class="cb-item"><input type="checkbox" {macro_en} onchange="cmd({{cmd:'macro',v:this.checked}})">Gõ tắt (Auto-text)</label>
          <label class="cb-item"><input type="checkbox" {autostart} onchange="cmd({{cmd:'autostart',v:this.checked}})">Khởi động cùng Windows</label>
        </div>
      </div>
    </div>
    <div style="width:150px;display:flex;flex-direction:column;gap:6px">
      <div class="group-title" style="margin:0;padding-left:2px">Công cụ</div>
      <button class="full tool-btn" onclick="cmd({{cmd:'blacklist'}})"><svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="4.93" y1="4.93" x2="19.07" y2="19.07"/></svg> Loại trừ</button>
      <button class="full tool-btn" onclick="cmd({{cmd:'converter'}})"><svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="17 1 21 5 17 9"/><path d="M3 11V9a4 4 0 0 1 4-4h14"/><polyline points="7 23 3 19 7 15"/><path d="M21 13v2a4 4 0 0 1-4 4H3"/></svg> Chuyển mã</button>
      <button class="full tool-btn" onclick="cmd({{cmd:'hotkey'}})"><svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="4" width="20" height="16" rx="2"/><path d="M6 8h.01M10 8h.01M14 8h.01M18 8h.01M6 12h.01M10 12h.01M14 12h.01M18 12h.01M8 16h8"/></svg> Gán phím</button>
      <button class="full tool-btn" onclick="cmd({{cmd:'appcs'}})"><svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="18" height="18" rx="2"/><path d="M3 9h18"/><path d="M9 21V9"/></svg> Bảng mã theo app</button>
      <button class="full tool-btn" onclick="cmd({{cmd:'macrotbl'}})"><svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M11 4H4a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-7"/><path d="M18.5 2.5a2.121 2.121 0 0 1 3 3L12 15l-4 1 1-4 9.5-9.5z"/></svg> Gõ tắt</button>
      <div style="flex:1"></div>
      <button class="full primary" onclick="cmd({{cmd:'close'}})"><svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg> Đóng</button>
      <button class="full danger" onclick="cmd({{cmd:'exit'}})"><svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"><path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4"/><polyline points="16 17 21 12 16 7"/><line x1="21" y1="12" x2="9" y2="12"/></svg> Thoát</button>
    </div>
  </div>
</div>
"##,
        ver = VERSION,
        spell = ck(spell), free = ck(free), modern = ck(modern),
        ede = ck(ede), macro_en = ck(macro_en),
        autostart = ck(auto_start),
    );

    webview::html(&body, "")
}

// ── IPC handler ──────────────────────────────────────────────────────────────

fn handle_ipc(body: &str, proxy: tao::event_loop::EventLoopProxy<UiEvent>) {
    let msg: serde_json::Value = match serde_json::from_str(body) {
        Ok(v) => v, Err(_) => return,
    };
    let cmd = msg["cmd"].as_str().unwrap_or("");
    match cmd {
        "cs" => {
            let idx = msg["v"].as_i64().unwrap_or(0) as usize;
            if let Ok(mut g) = ENGINE.lock() {
                if let Some(s) = g.as_mut() { s.output_charset = cs_value(idx); }
            }
            crate::config::save();
        }
        "im" => {
            let idx = msg["v"].as_i64().unwrap_or(0) as i32;
            if let Ok(mut g) = ENGINE.lock() {
                if let Some(s) = g.as_mut() { s.set_input_method(idx); }
            }
            crate::config::save();
        }
        "spell" => {
            let v = msg["v"].as_bool().unwrap_or(true);
            if let Ok(mut g) = ENGINE.lock() {
                if let Some(s) = g.as_mut() { s.spell_check = v; s.sync_options(); }
            }
            crate::config::save();
        }
        "free" => {
            let v = msg["v"].as_bool().unwrap_or(true);
            if let Ok(mut g) = ENGINE.lock() {
                if let Some(s) = g.as_mut() { s.free_marking = v; s.sync_options(); }
            }
            crate::config::save();
        }
        "modern" => {
            let v = msg["v"].as_bool().unwrap_or(true);
            if let Ok(mut g) = ENGINE.lock() {
                if let Some(s) = g.as_mut() { s.modern_style = v; s.sync_options(); }
            }
            crate::config::save();
        }
        "ede" => {
            let v = msg["v"].as_bool().unwrap_or(false);
            if let Ok(mut g) = ENGINE.lock() {
                if let Some(s) = g.as_mut() { s.ede_mode = v; s.sync_options(); }
            }
            crate::config::save();
        }
        "macro" => {
            let v = msg["v"].as_bool().unwrap_or(false);
            if let Ok(mut g) = ENGINE.lock() {
                if let Some(s) = g.as_mut() { s.macro_enabled = v; s.sync_options(); }
            }
            crate::config::save();
        }
        "macrotbl" => { open_macro_window(); }
        "autostart" => { set_auto_start(msg["v"].as_bool().unwrap_or(false)); }
        "blacklist" => { crate::blacklist::open_blacklist_window(); }
        "converter" => { crate::converter::open_converter_window(); }
        "hotkey" => { crate::hotkey::open_hotkey_window(); }
        "appcs" => { crate::app_charset::open_app_charset_window(); }
        "info" => { crate::info::open_info_window(); }
        "close" => { let _ = proxy.send_event(UiEvent::Close); }
        "exit" => {
            use windows::Win32::Foundation::*;
            use windows::Win32::UI::WindowsAndMessaging::*;
            use windows::core::w;
            unsafe {
                if let Ok(mw) = FindWindowW(w!("Phong3BaoTapHiddenWindow"), w!("Phong 3 Bão Táp")) {
                    let _ = PostMessageW(mw, WM_CLOSE, WPARAM(0), LPARAM(0));
                }
            }
        }
        _ => {}
    }
}

fn run_config() {
    let (im, cs, spell, free, modern, ede, macro_en) = {
        let g = ENGINE.lock().unwrap_or_else(|e| e.into_inner());
        match g.as_ref() {
            Some(s) => (s.input_method, s.output_charset, s.spell_check, s.free_marking, s.modern_style, s.ede_mode, s.macro_enabled),
            None => (0, 1, true, true, true, false, false),
        }
    };
    let auto_start = is_auto_start_enabled();
    let html = build_html(im, cs, spell, free, modern, ede, macro_en, auto_start);
    webview::run_webview(&format!("Phong 3 Bão Táp {VERSION}"), 560.0, 380.0, &html, handle_ipc);
}

// ── Macro management window ──────────────────────────────────────────────────

static MACRO_OPEN: AtomicBool = AtomicBool::new(false);
static MACRO_DIALOG_BUSY: AtomicBool = AtomicBool::new(false);

pub fn open_macro_window() {
    if MACRO_OPEN.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(|| {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(run_macro_window));
        if let Err(e) = r {
            eprintln!("[macro-gui] panic: {e:?}");
        }
        MACRO_OPEN.store(false, Ordering::Relaxed);
    });
}

#[derive(serde::Serialize)]
struct MacroRow<'a> {
    key: &'a str,
    value: &'a str,
}

fn encode_macros_json(table: &phong_3_bao_tap_engine::macro_table::MacroTable) -> String {
    let rows: Vec<MacroRow<'_>> = table
        .iter()
        .map(|(key, value)| MacroRow { key, value })
        .collect();
    serde_json::to_string(&rows)
        .unwrap_or_else(|_| "[]".to_string())
        .replace("</", "<\\/")
}

fn apply_macro_add(
    table: &mut phong_3_bao_tap_engine::macro_table::MacroTable,
    key: &str,
    value: &str,
) -> Result<(String, String), String> {
    table
        .add_validated(key, value)
        .map_err(|e| e.to_string())?;
    Ok((
        key.trim().to_string(),
        phong_3_bao_tap_engine::macro_table::normalize_macro_value(value.trim()),
    ))
}

fn prepare_evkey_import(
    bytes: &[u8],
) -> Result<
    (
        phong_3_bao_tap_engine::macro_table::MacroTable,
        phong_3_bao_tap_engine::macro_table::EvkeyImportStats,
    ),
    String,
> {
    let text = phong_3_bao_tap_engine::macro_table::decode_evkey_bytes(bytes)?;
    let mut table = phong_3_bao_tap_engine::macro_table::MacroTable::new();
    let stats = table.load_from_evkey(&text);
    if stats.imported == 0 || table.is_empty() {
        return Err(format!(
            "Không tìm thấy mục gõ tắt hợp lệ nào để nhập ({})",
            format_import_summary(&stats)
        ));
    }
    Ok((table, stats))
}

fn format_import_summary(stats: &phong_3_bao_tap_engine::macro_table::EvkeyImportStats) -> String {
    format!(
        "đã nhập: {}, trùng ghi đè: {}, sai định dạng: {}, khóa không hợp lệ: {}, vượt 2048: {}, khóa >256B: {}",
        stats.imported,
        stats.overwritten_duplicates,
        stats.skipped_malformed,
        stats.skipped_invalid_key,
        stats.dropped_capacity_limit,
        stats.dropped_key_too_long,
    )
}

fn process_vi_key_for_macro_editor(state: &mut crate::EngineState, ascii: u8) -> (usize, String) {
    state.sync_options();
    state.engine.options.macro_enabled = false;
    let r = state.engine.process(ascii as u32);
    state.engine.options.macro_enabled = state.macro_enabled;
    let t = String::from_utf8_lossy(&r.output).to_string();
    (r.backspaces, t)
}

fn process_vi_bs_for_macro_editor(
    r: &phong_3_bao_tap_engine::engine::ProcessResult,
) -> Option<(usize, String)> {
    if r.processed && r.backspaces > 1 {
        let t = String::from_utf8_lossy(&r.output).to_string();
        Some((r.backspaces.saturating_sub(1), t))
    } else {
        None
    }
}

fn is_macro_window_alive_with<F: FnOnce(isize) -> bool>(
    macro_open: bool,
    owner_hwnd: isize,
    is_window: F,
) -> bool {
    macro_open && owner_hwnd != 0 && is_window(owner_hwnd)
}

fn is_macro_window_alive(owner_hwnd: isize) -> bool {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::IsWindow;
    is_macro_window_alive_with(MACRO_OPEN.load(Ordering::Acquire), owner_hwnd, |h| unsafe {
        IsWindow(HWND(h as *mut std::ffi::c_void)).as_bool()
    })
}

fn build_macro_html(macros_json: &str) -> String {
    let safe_json = macros_json.replace("</", "<\\/");
    let body = format!(
        r##"
<div class="container" style="height:100vh;gap:8px">
  <div style="font-weight:600;font-size:14px">Gõ tắt (Auto-text)</div>
  <div style="font-size:11px;color:var(--text-dim);line-height:1.4">
    Chỉ mở rộng khi đang bật chế độ Tiếng Việt (V). Quy tắc viết hoa: bc → báo cáo, Bc → Báo cáo, BC → BÁO CÁO, T2 → Thứ hai.
  </div>
  <div style="display:flex;gap:8px;align-items:center">
    <input id="mk" placeholder="Viết tắt" style="flex:1;padding:4px 8px;border:1px solid var(--border);border-radius:4px;background:var(--surface);color:var(--text);font-size:12px">
    <input id="mv" placeholder="Nội dung thay thế" style="flex:2;padding:4px 8px;border:1px solid var(--border);border-radius:4px;background:var(--surface);color:var(--text);font-size:12px">
    <button onclick="addMacro()" style="padding:4px 12px;border:1px solid var(--accent);border-radius:4px;background:var(--accent);color:#fff;cursor:pointer;font-size:12px">Thêm</button>
  </div>
  <div style="display:flex;gap:8px;align-items:center">
    <input id="search" placeholder="Tìm kiếm viết tắt hoặc nội dung..." oninput="onSearch()" style="flex:1;padding:4px 8px;border:1px solid var(--border);border-radius:4px;background:var(--surface);color:var(--text);font-size:12px">
  </div>
  <div id="list" style="flex:1;min-height:0;overflow-y:auto;border:1px solid var(--border);border-radius:4px;background:var(--surface);font-size:12px"></div>
  <div id="pager" style="display:flex;align-items:center;gap:6px;font-size:11px;color:var(--text-dim)">
    <button id="prevBtn" onclick="prevPage()" style="padding:2px 8px;border:1px solid var(--border);border-radius:4px;background:var(--surface);color:var(--text);cursor:pointer;font-size:11px">‹ Trước</button>
    <span id="pagerInfo">Trang 1/1 (0 mục)</span>
    <button id="nextBtn" onclick="nextPage()" style="padding:2px 8px;border:1px solid var(--border);border-radius:4px;background:var(--surface);color:var(--text);cursor:pointer;font-size:11px">Sau ›</button>
  </div>
  <div id="status" style="min-height:14px;font-size:11px;line-height:1.35;word-break:break-word"></div>
  <div style="display:flex;gap:8px;justify-content:space-between">
    <div style="display:flex;gap:8px">
      <button onclick="cmd({{cmd:'macro_import'}})" style="padding:4px 12px;border:1px solid var(--border);border-radius:4px;background:var(--surface);color:var(--text);cursor:pointer;font-size:12px">Nhập EVKey...</button>
      <button onclick="cmd({{cmd:'macro_export'}})" style="padding:4px 12px;border:1px solid var(--border);border-radius:4px;background:var(--surface);color:var(--text);cursor:pointer;font-size:12px">Xuất EVKey...</button>
    </div>
    <button onclick="cmd({{cmd:'macro_close'}})" style="padding:4px 16px;border:1px solid var(--border);border-radius:4px;background:var(--surface);color:var(--text);cursor:pointer;font-size:12px">Đóng</button>
  </div>
</div>
<script>
var macros = {safe_json};
var PAGE_SIZE = 50;
var currentPage = 0;

function esc(s){{ return String(s).replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;'); }}
function getFiltered(){{
  var q = (document.getElementById('search').value || '').trim().toLowerCase();
  if (!q) return macros;
  return macros.filter(function(m){{
    return m.key.toLowerCase().indexOf(q) >= 0 || m.value.toLowerCase().indexOf(q) >= 0;
  }});
}}
function render(){{
  var filtered = getFiltered();
  var totalPages = Math.max(1, Math.ceil(filtered.length / PAGE_SIZE));
  if (currentPage >= totalPages) currentPage = totalPages - 1;
  if (currentPage < 0) currentPage = 0;
  var start = currentPage * PAGE_SIZE;
  var pageItems = filtered.slice(start, start + PAGE_SIZE);
  var h = '';
  pageItems.forEach(function(m){{
    h += '<div style="display:flex;align-items:center;padding:4px 8px;border-bottom:1px solid var(--border)">'
      + '<span style="width:110px;font-weight:600;overflow:hidden;text-overflow:ellipsis;white-space:nowrap">' + esc(m.key) + '</span>'
      + '<span style="flex:1;overflow:hidden;text-overflow:ellipsis;white-space:nowrap">' + esc(m.value) + '</span>'
      + '<span data-k="' + esc(m.key) + '" style="cursor:pointer;color:var(--accent);padding:0 6px" onclick="del(this.getAttribute(\'data-k\'))">✕</span>'
      + '</div>';
  }});
  document.getElementById('list').innerHTML = h || '<div style="padding:16px;text-align:center;color:var(--text-dim)">Chưa có mục nào</div>';
  document.getElementById('pagerInfo').textContent = 'Trang ' + (currentPage + 1) + '/' + totalPages + ' (' + filtered.length + '/' + macros.length + ' mục)';
  document.getElementById('prevBtn').disabled = currentPage <= 0;
  document.getElementById('nextBtn').disabled = currentPage >= totalPages - 1;
}}
function onSearch(){{ currentPage = 0; render(); }}
function prevPage(){{ if (currentPage > 0) {{ currentPage--; render(); }} }}
function nextPage(){{ currentPage++; render(); }}
function setMacroStatus(msg, isErr){{
  var el = document.getElementById('status');
  el.textContent = msg || '';
  el.title = msg || '';
  el.style.color = isErr ? '#c42b1c' : '#0f7b0f';
}}
function addMacro(){{
  var k = document.getElementById('mk').value.trim();
  var v = document.getElementById('mv').value.trim();
  if (!k || !v) {{
    setMacroStatus('Vui lòng nhập cả viết tắt và nội dung.', true);
    return;
  }}
  cmd({{cmd:'macro_add', key:k, value:v}});
}}
function del(key){{
  if (!key) return;
  cmd({{cmd:'macro_del', key:key}});
}}
window.__macro_added = function(k, v){{
  var lower = k.toLowerCase();
  var idx = macros.findIndex(function(m){{ return m.key.toLowerCase() === lower; }});
  if (idx >= 0) {{ macros[idx] = {{key:k, value:v}}; }}
  else {{ macros.push({{key:k, value:v}}); }}
  document.getElementById('mk').value = '';
  document.getElementById('mv').value = '';
  render();
  setMacroStatus('Đã lưu: ' + k, false);
}};
window.__macro_deleted = function(k){{
  var lower = k.toLowerCase();
  macros = macros.filter(function(m){{ return m.key.toLowerCase() !== lower; }});
  render();
  setMacroStatus('Đã xóa: ' + k, false);
}};
window.__macro_replaced = function(list, msg){{
  macros = list || [];
  currentPage = 0;
  document.getElementById('search').value = '';
  render();
  setMacroStatus(msg || '', false);
}};
window.__macro_status = setMacroStatus;
render();
// Vietnamese input via IPC (SendInput không hoạt động trong WebView2)
window.__p3bt_apply = function(b, t){{
  var el = document.activeElement;
  if (!el || el.selectionStart === undefined) return;
  var p = el.selectionStart, v = el.value;
  var before = v.substring(0, Math.max(0, p - b)), after = v.substring(p);
  el.value = before + t + after;
  el.selectionStart = el.selectionEnd = before.length + t.length;
  el.dispatchEvent(new Event('input', {{bubbles:true}}));
}};
document.addEventListener('keydown', function(e){{
  if (e.ctrlKey || e.altKey || e.metaKey) return;
  var el = document.activeElement;
  if (!el || (el.tagName !== 'INPUT' && el.tagName !== 'TEXTAREA')) return;
  if (e.key === 'Backspace') {{ cmd({{cmd:'vi_bs'}}); return; }}
  if (e.key === 'Enter') {{
    cmd({{cmd:'vi_reset'}});
    if (el.id === 'mk' || el.id === 'mv') {{ e.preventDefault(); addMacro(); }}
    return;
  }}
  if (['Tab','Escape','ArrowLeft','ArrowRight','ArrowUp','ArrowDown','Home','End','PageUp','PageDown','Delete'].indexOf(e.key) >= 0) {{ cmd({{cmd:'vi_reset'}}); return; }}
  if (e.key === ' ') {{ cmd({{cmd:'vi_space'}}); return; }}
  if (e.key.length !== 1) return;
  var c = e.key.charCodeAt(0);
  if (c < 32 || c > 126) return;
  e.preventDefault();
  cmd({{cmd:'vi_key', key:e.key}});
}});
</script>
"##
    );
    webview::html(&body, "")
}

fn run_macro_window() {
    let macros_json = {
        let g = ENGINE.lock().unwrap_or_else(|e| e.into_inner());
        match g.as_ref() {
            Some(s) => encode_macros_json(&s.engine.macro_table),
            None => "[]".to_string(),
        }
    };
    let html = build_macro_html(&macros_json);
    webview::run_webview_with_hwnd("Gõ tắt — Phong 3 Bão Táp", 540.0, 480.0, &html, handle_macro_ipc);
}

fn eval_status(proxy: &tao::event_loop::EventLoopProxy<UiEvent>, msg: &str, is_err: bool) {
    let msg_json = serde_json::to_string(msg).unwrap_or_else(|_| "\"\"".to_string());
    let _ = proxy.send_event(UiEvent::Eval(format!(
        "window.__macro_status({msg_json}, {is_err})"
    )));
}

fn eval_macro_status(
    proxy: &tao::event_loop::EventLoopProxy<UiEvent>,
    owner_hwnd: isize,
    msg: &str,
    is_err: bool,
) {
    if is_macro_window_alive(owner_hwnd) {
        eval_status(proxy, msg, is_err);
    }
}

fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn to_wide_double_null(pairs: &[(&str, &str)]) -> Vec<u16> {
    let mut buf = Vec::new();
    for (label, pattern) in pairs {
        buf.extend(label.encode_utf16());
        buf.push(0);
        buf.extend(pattern.encode_utf16());
        buf.push(0);
    }
    buf.push(0);
    buf
}

struct BusyGuard;
impl Drop for BusyGuard {
    fn drop(&mut self) {
        MACRO_DIALOG_BUSY.store(false, Ordering::Release);
    }
}

struct ComAptGuard;
impl Drop for ComAptGuard {
    fn drop(&mut self) {
        unsafe {
            #[link(name = "ole32")]
            extern "system" {
                fn CoUninitialize();
            }
            CoUninitialize();
        }
    }
}

fn init_com_apartment() -> Option<ComAptGuard> {
    unsafe {
        #[link(name = "ole32")]
        extern "system" {
            fn CoInitializeEx(pvreserved: *const std::ffi::c_void, dwcoinit: u32) -> i32;
        }
        let hr = CoInitializeEx(std::ptr::null(), 0x2); // COINIT_APARTMENTTHREADED
        if hr >= 0 {
            Some(ComAptGuard)
        } else {
            None
        }
    }
}

fn pick_evkey_open_file(owner_hwnd: isize) -> Option<std::path::PathBuf> {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::Controls::Dialogs::{
        GetOpenFileNameW, OFN_EXPLORER, OFN_FILEMUSTEXIST, OFN_HIDEREADONLY, OFN_NOCHANGEDIR,
        OFN_PATHMUSTEXIST, OPENFILENAMEW,
    };

    let filter = to_wide_double_null(&[
        ("Tệp EVKey / Văn bản (*.txt)", "*.txt"),
        ("Tất cả tệp (*.*)", "*.*"),
    ]);
    let title = to_wide_null("Chọn tệp gõ tắt EVKey để nhập");
    let mut file_buf = vec![0u16; 4096];

    let mut ofn: OPENFILENAMEW = unsafe { std::mem::zeroed() };
    ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
    ofn.hwndOwner = HWND(owner_hwnd as *mut std::ffi::c_void);
    ofn.lpstrFilter = windows::core::PCWSTR(filter.as_ptr());
    ofn.nFilterIndex = 1;
    ofn.lpstrFile = windows::core::PWSTR(file_buf.as_mut_ptr());
    ofn.nMaxFile = file_buf.len() as u32;
    ofn.lpstrTitle = windows::core::PCWSTR(title.as_ptr());
    ofn.Flags = OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_HIDEREADONLY | OFN_NOCHANGEDIR;

    let ok = unsafe { GetOpenFileNameW(&mut ofn).as_bool() };
    if !ok {
        return None;
    }
    let end = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
    Some(std::path::PathBuf::from(OsString::from_wide(&file_buf[..end])))
}

fn pick_evkey_save_file(owner_hwnd: isize) -> Option<std::path::PathBuf> {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::Controls::Dialogs::{
        GetSaveFileNameW, OFN_EXPLORER, OFN_NOCHANGEDIR, OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST,
        OPENFILENAMEW,
    };

    let filter = to_wide_double_null(&[
        ("Tệp EVKey / Văn bản (*.txt)", "*.txt"),
        ("Tất cả tệp (*.*)", "*.*"),
    ]);
    let title = to_wide_null("Xuất bảng gõ tắt EVKey");
    let def_ext = to_wide_null("txt");
    let mut file_buf = vec![0u16; 4096];
    for (i, u) in "macros.txt".encode_utf16().enumerate() {
        file_buf[i] = u;
    }

    let mut ofn: OPENFILENAMEW = unsafe { std::mem::zeroed() };
    ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
    ofn.hwndOwner = HWND(owner_hwnd as *mut std::ffi::c_void);
    ofn.lpstrFilter = windows::core::PCWSTR(filter.as_ptr());
    ofn.nFilterIndex = 1;
    ofn.lpstrFile = windows::core::PWSTR(file_buf.as_mut_ptr());
    ofn.nMaxFile = file_buf.len() as u32;
    ofn.lpstrTitle = windows::core::PCWSTR(title.as_ptr());
    ofn.lpstrDefExt = windows::core::PCWSTR(def_ext.as_ptr());
    ofn.Flags = OFN_EXPLORER | OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;

    let ok = unsafe { GetSaveFileNameW(&mut ofn).as_bool() };
    if !ok {
        return None;
    }
    let end = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
    Some(std::path::PathBuf::from(OsString::from_wide(&file_buf[..end])))
}

fn confirm_replace_macros(owner_hwnd: isize, existing_count: usize, incoming_count: usize) -> bool {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        MessageBoxW, IDYES, MB_DEFBUTTON2, MB_ICONQUESTION, MB_YESNO,
    };

    let msg = format!(
        "Thay thế toàn bộ {existing_count} mục gõ tắt hiện có bằng {incoming_count} mục từ tệp đã chọn?\n\n(Nếu tồn tại, macros.txt hiện tại sẽ được sao lưu thành macros.txt.bak.)"
    );
    let msg_w = to_wide_null(&msg);
    let cap_w = to_wide_null("Xác nhận nhập EVKey — Phong 3 Bão Táp");
    let res = unsafe {
        MessageBoxW(
            HWND(owner_hwnd as *mut std::ffi::c_void),
            windows::core::PCWSTR(msg_w.as_ptr()),
            windows::core::PCWSTR(cap_w.as_ptr()),
            MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2,
        )
    };
    res == IDYES
}

fn handle_macro_import(proxy: tao::event_loop::EventLoopProxy<UiEvent>, owner_hwnd: isize) {
    if MACRO_DIALOG_BUSY.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        let _busy = BusyGuard;
        let _com = init_com_apartment();

        let Some(path) = pick_evkey_open_file(owner_hwnd) else {
            return;
        };
        if !is_macro_window_alive(owner_hwnd) {
            return;
        }

        let bytes = match std::fs::read(&path) {
            Ok(b) => b,
            Err(e) => {
                eval_macro_status(&proxy, owner_hwnd, &format!("Không thể đọc tệp: {e}"), true);
                return;
            }
        };

        let (new_table, stats) = match prepare_evkey_import(&bytes) {
            Ok(res) => res,
            Err(err) => {
                eval_macro_status(&proxy, owner_hwnd, &err, true);
                return;
            }
        };

        if !is_macro_window_alive(owner_hwnd) {
            return;
        }

        let existing_count = {
            let g = ENGINE.lock().unwrap_or_else(|e| e.into_inner());
            g.as_ref().map(|s| s.engine.macro_table.len()).unwrap_or(0)
        };
        if existing_count > 0 && !confirm_replace_macros(owner_hwnd, existing_count, stats.imported) {
            eval_macro_status(&proxy, owner_hwnd, "Đã hủy nhập bảng gõ tắt.", false);
            return;
        }
        if !is_macro_window_alive(owner_hwnd) {
            return;
        }

        if let Err(err) = crate::config::backup_macros_if_exists() {
            eval_macro_status(&proxy, owner_hwnd, &err, true);
            return;
        }

        let (prev_table, macros_json) = {
            let mut g = match ENGINE.lock() {
                Ok(g) => g,
                Err(_) => {
                    eval_macro_status(&proxy, owner_hwnd, "Không thể khóa trạng thái engine.", true);
                    return;
                }
            };
            let Some(s) = g.as_mut() else {
                eval_macro_status(&proxy, owner_hwnd, "Engine chưa sẵn sàng.", true);
                return;
            };
            let prev = std::mem::replace(&mut s.engine.macro_table, new_table);
            let json = encode_macros_json(&s.engine.macro_table);
            (prev, json)
        };

        if let Err(err) = crate::config::save_macros() {
            if let Ok(mut g) = ENGINE.lock() {
                if let Some(s) = g.as_mut() {
                    s.engine.macro_table = prev_table;
                }
            }
            eval_macro_status(&proxy, owner_hwnd, &err, true);
            return;
        }

        if is_macro_window_alive(owner_hwnd) {
            let summary = format!("Nhập thành công — {}", format_import_summary(&stats));
            let summary_json = serde_json::to_string(&summary).unwrap_or_else(|_| "\"\"".to_string());
            let _ = proxy.send_event(UiEvent::Eval(format!(
                "window.__macro_replaced({macros_json}, {summary_json})"
            )));
        }
    });
}

fn handle_macro_export(proxy: tao::event_loop::EventLoopProxy<UiEvent>, owner_hwnd: isize) {
    if MACRO_DIALOG_BUSY.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        let _busy = BusyGuard;
        let _com = init_com_apartment();

        let Some(path) = pick_evkey_save_file(owner_hwnd) else {
            return;
        };

        let (evkey_text, count) = {
            let g = ENGINE.lock().unwrap_or_else(|e| e.into_inner());
            match g.as_ref() {
                Some(s) => (
                    s.engine.macro_table.to_evkey_text(true),
                    s.engine.macro_table.len(),
                ),
                None => {
                    eval_macro_status(&proxy, owner_hwnd, "Engine chưa sẵn sàng.", true);
                    return;
                }
            }
        };

        match std::fs::write(&path, evkey_text.as_bytes()) {
            Ok(()) => eval_macro_status(
                &proxy,
                owner_hwnd,
                &format!("Đã xuất {count} mục gõ tắt ra tệp."),
                false,
            ),
            Err(e) => eval_macro_status(&proxy, owner_hwnd, &format!("Lỗi khi lưu tệp xuất: {e}"), true),
        }
    });
}

fn find_macro_entry(
    table: &phong_3_bao_tap_engine::macro_table::MacroTable,
    key: &str,
) -> Option<(String, String)> {
    let target_lower = key.trim().to_lowercase();
    table
        .iter()
        .find(|(k, _)| k.to_lowercase() == target_lower)
        .map(|(k, v)| (k.to_string(), v.to_string()))
}

fn rollback_macro_entry(
    table: &mut phong_3_bao_tap_engine::macro_table::MacroTable,
    prev_entry: Option<(String, String)>,
    added_key: Option<&str>,
) {
    if let Some((old_k, old_v)) = prev_entry {
        let _ = table.add(&old_k, &old_v);
    } else if let Some(k) = added_key {
        let _ = table.remove(k);
    }
}

fn handle_macro_ipc(
    body: &str,
    proxy: tao::event_loop::EventLoopProxy<UiEvent>,
    owner_hwnd: isize,
) {
    let msg: serde_json::Value = match serde_json::from_str(body) {
        Ok(v) => v,
        Err(_) => return,
    };
    let cmd = msg["cmd"].as_str().unwrap_or("");
    match cmd {
        "macro_add" => {
            let key = msg["key"].as_str().unwrap_or("");
            let value = msg["value"].as_str().unwrap_or("");
            let (stored, prev_entry) = {
                let mut g = ENGINE.lock().unwrap_or_else(|e| e.into_inner());
                let Some(s) = g.as_mut() else {
                    eval_status(&proxy, "Engine chưa sẵn sàng.", true);
                    return;
                };
                let prev = find_macro_entry(&s.engine.macro_table, key);
                match apply_macro_add(&mut s.engine.macro_table, key, value) {
                    Ok(pair) => (pair, prev),
                    Err(err) => {
                        drop(g);
                        eval_status(&proxy, &err, true);
                        return;
                    }
                }
            };

            if let Err(err) = crate::config::save_macros() {
                if let Ok(mut g) = ENGINE.lock() {
                    if let Some(s) = g.as_mut() {
                        rollback_macro_entry(&mut s.engine.macro_table, prev_entry, Some(&stored.0));
                    }
                }
                eval_status(&proxy, &err, true);
                return;
            }

            let k_json = serde_json::to_string(&stored.0).unwrap_or_default();
            let v_json = serde_json::to_string(&stored.1).unwrap_or_default();
            let _ = proxy.send_event(UiEvent::Eval(format!(
                "window.__macro_added({k_json},{v_json})"
            )));
        }
        "macro_del" => {
            let key = msg["key"].as_str().unwrap_or("");
            if key.trim().is_empty() {
                return;
            }
            let prev_entry = {
                let mut g = ENGINE.lock().unwrap_or_else(|e| e.into_inner());
                let Some(s) = g.as_mut() else {
                    return;
                };
                let prev = find_macro_entry(&s.engine.macro_table, key);
                if !s.engine.macro_table.remove(key) {
                    return;
                }
                prev
            };

            if let Err(err) = crate::config::save_macros() {
                if let Ok(mut g) = ENGINE.lock() {
                    if let Some(s) = g.as_mut() {
                        rollback_macro_entry(&mut s.engine.macro_table, prev_entry, None);
                    }
                }
                eval_status(&proxy, &err, true);
                return;
            }

            let k_json = serde_json::to_string(key).unwrap_or_default();
            let _ = proxy.send_event(UiEvent::Eval(format!("window.__macro_deleted({k_json})")));
        }
        "macro_import" => handle_macro_import(proxy, owner_hwnd),
        "macro_export" => handle_macro_export(proxy, owner_hwnd),
        "macro_close" => {
            let _ = proxy.send_event(UiEvent::Close);
        }
        // Vietnamese input via IPC — xử lý phím trong WebView2 input fields (tắt mở rộng macro)
        "vi_key" => {
            let key = msg["key"].as_str().unwrap_or("");
            if key.len() != 1 {
                return;
            }
            let ascii = key.as_bytes()[0];
            let (backs, text) = if let Ok(mut g) = ENGINE.lock() {
                if let Some(s) = g.as_mut() {
                    process_vi_key_for_macro_editor(s, ascii)
                } else {
                    (0, String::new())
                }
            } else {
                (0, String::new())
            };
            let out = if text.is_empty() {
                key.to_string()
            } else {
                text
            };
            let js = format!(
                "window.__p3bt_apply({},{})",
                backs,
                serde_json::to_string(&out).unwrap_or_default()
            );
            let _ = proxy.send_event(UiEvent::Eval(js));
        }
        "vi_bs" => {
            if let Ok(mut g) = ENGINE.lock() {
                if let Some(s) = g.as_mut() {
                    let r = s.engine.process_backspace();
                    if let Some((backs, text)) = process_vi_bs_for_macro_editor(&r) {
                        let js = format!(
                            "window.__p3bt_apply({},{})",
                            backs,
                            serde_json::to_string(&text).unwrap_or_default()
                        );
                        let _ = proxy.send_event(UiEvent::Eval(js));
                    }
                }
            }
        }
        "vi_space" => {
            if let Ok(mut g) = ENGINE.lock() {
                if let Some(s) = g.as_mut() {
                    s.engine.soft_reset();
                }
            }
        }
        "vi_reset" => {
            if let Ok(mut g) = ENGINE.lock() {
                if let Some(s) = g.as_mut() {
                    s.engine.reset();
                }
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use phong_3_bao_tap_engine::macro_table::MacroTable;

    #[test]
    fn test_macro_html_has_search_pagination_hints_and_import_export() {
        let html = build_macro_html("[]");
        assert!(html.contains("height:100vh"));
        assert!(html.contains("min-height:0"));
        assert!(html.contains("var(--surface)"));
        assert!(!html.contains("--bg-card"));
        assert!(!html.contains("max-width:260px"));
        assert!(html.contains("id=\"search\""));
        assert!(html.contains("id=\"pager\""));
        assert!(html.contains("50"));
        assert!(html.contains("macro_add"));
        assert!(html.contains("macro_del"));
        assert!(html.contains("macro_import"));
        assert!(html.contains("macro_export"));
        assert!(html.contains("Tiếng Việt"));
        assert!(html.contains("T2"));
    }

    #[test]
    fn test_macro_unicode_lookup_and_rollback() {
        let mut table = MacroTable::new();
        assert!(table.add("đc", "địa chỉ"));
        let prev = find_macro_entry(&table, "Đc");
        assert_eq!(prev, Some(("đc".to_string(), "địa chỉ".to_string())));

        let (added_k, _) = apply_macro_add(&mut table, "Đc", "tạm thời").unwrap();
        assert_eq!(table.lookup("đc"), Some("tạm thời"));

        rollback_macro_entry(&mut table, prev, Some(&added_k));
        assert_eq!(table.lookup("đc"), Some("địa chỉ"));
    }

    #[test]
    fn test_macro_ipc_vi_key_forces_macro_disabled_during_typing() {
        let mut state = crate::EngineState::new();
        state.macro_enabled = true;
        state.sync_options();
        assert!(state.engine.macro_table.add("bc", "báo cáo"));

        for ch in ['b', 'c', '.'] {
            let (backs, out) = process_vi_key_for_macro_editor(&mut state, ch as u8);
            // Typing `bc.` inside Gõ tắt must never expand `báo cáo.`!
            assert!(!out.contains("báo cáo"), "unexpected macro expansion on '{}': {} ({})", ch, out, backs);
        }
        // User's global macro_enabled preference must remain true
        assert!(state.macro_enabled);
        state.sync_options();
        assert!(state.engine.options.macro_enabled);
    }

    #[test]
    fn test_macro_add_validation_and_value_normalization() {
        let mut table = MacroTable::new();
        assert!(apply_macro_add(&mut table, "a.", "value").is_err());
        assert!(apply_macro_add(&mut table, "a b", "value").is_err());
        assert!(apply_macro_add(&mut table, "a||b", "value").is_err());
        assert!(apply_macro_add(&mut table, "a\nb", "value").is_err());
        assert!(apply_macro_add(&mut table, "ok", "   ").is_err());

        let (k, v) = apply_macro_add(&mut table, " q ", "line1\r\nline2").unwrap();
        assert_eq!(k, "q");
        assert_eq!(v, "line1 line2");
        assert_eq!(table.lookup("q"), Some("line1 line2"));
    }

    #[test]
    fn test_prepare_evkey_import_and_summary() {
        let empty = b"<<\xE1\xBB\xA9ng d\xE1\xBB\xA5ng EVKey>>\nmalformed_no_sep\nbad key||val\n";
        assert!(prepare_evkey_import(empty).is_err());

        let valid = "abc||Alpha\nabc||Beta\nbad key||skip\nx".as_bytes();
        let (table, stats) = prepare_evkey_import(valid).unwrap();
        assert_eq!(stats.imported, 1);
        assert_eq!(stats.overwritten_duplicates, 1);
        assert_eq!(stats.skipped_invalid_key, 1);
        assert_eq!(stats.skipped_malformed, 1);
        assert_eq!(table.lookup("abc"), Some("Beta"));

        let summary = format_import_summary(&stats);
        assert!(summary.contains('1'));
    }

    #[test]
    fn test_gui_charset_mapping_matches_app_charset() {
        use phong_3_bao_tap_engine::app_charset::{CS_IDS, CS_NAMES};

        assert_eq!(CS_IDS.len(), 12);
        assert_eq!(CS_NAMES.len(), 12);

        for (idx, (&id, &name)) in CS_IDS.iter().zip(CS_NAMES.iter()).enumerate() {
            assert_eq!(cs_value(idx), id, "index {idx} ({name}) mapped to wrong charset id");
            assert_eq!(cs_index(id), idx, "charset id {id} ({name}) mapped to wrong dropdown index");
            let html = build_html(0, id, true, true, true, false, false, false);
            let expected_opt = format!(r#"<option value="{idx}" selected>{name}</option>"#);
            assert!(html.contains(&expected_opt), "missing selected option {expected_opt}");
        }

        // Regression check for previously drifted indices 9..11
        assert_eq!(CS_NAMES[9], "VNU");
        assert_eq!(cs_value(9), 25);
        assert_eq!(CS_NAMES[10], "VNI Windows");
        assert_eq!(cs_value(10), 40);
        assert_eq!(CS_NAMES[11], "VNI Mac");
        assert_eq!(cs_value(11), 43);
    }

    #[test]
    fn test_macro_editor_vi_bs_adjustment_and_navigation_reset() {
        let mut state = crate::EngineState::new();
        // Type "hoafn" -> "hoàn" (modern_style=false puts tone on 'a' in 'oàn'), then backspace
        // deletes 'n' and engine repositions tone: "hòa" -> backspaces=3, output="òa"
        state.modern_style = false;
        state.sync_options();
        for ch in "hoafn".bytes() {
            let _ = process_vi_key_for_macro_editor(&mut state, ch);
        }
        let r = state.engine.process_backspace();
        assert!(r.processed && r.backspaces > 1, "expected tone reposition on backspace, got {:?}", (r.processed, r.backspaces));
        let (adj_backs, text) = process_vi_bs_for_macro_editor(&r).expect("should emit adjustment");
        // Native browser Backspace already deleted 1 char, so JS must delete backspaces - 1
        assert_eq!(adj_backs, r.backspaces - 1);
        assert!(!text.is_empty());

        // Single-char backspace (backspaces <= 1) returns None (browser Backspace alone handles it)
        let r_plain = phong_3_bao_tap_engine::engine::ProcessResult {
            backspaces: 1,
            backspaces_bytes: 1,
            output: Vec::new(),
            out_type: phong_3_bao_tap_engine::engine::OutputType::Char,
            processed: true,
        };
        assert!(process_vi_bs_for_macro_editor(&r_plain).is_none());

        // HTML guards negative slice and emits vi_reset for all navigation/delete keys
        let html = build_macro_html("[]");
        assert!(html.contains("Math.max(0, p - b)"));
        for nav in [
            "ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown",
            "Home", "End", "PageUp", "PageDown", "Delete",
        ] {
            assert!(html.contains(nav), "missing vi_reset navigation key {nav}");
        }
    }

    #[test]
    fn test_macro_modal_lifetime_guard() {
        assert!(!is_macro_window_alive_with(false, 123, |_| true));
        assert!(!is_macro_window_alive_with(true, 0, |_| true));
        assert!(!is_macro_window_alive_with(true, 123, |_| false));
        assert!(is_macro_window_alive_with(true, 123, |h| h == 123));
    }
}
