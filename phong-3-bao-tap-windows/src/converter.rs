//! Cửa sổ chuyển đổi bảng mã (native Win32).
//! Chức năng chuyển mã clipboard (gọi từ WM_HOTKEY) vẫn giữ nguyên.

use crate::ui_win32::{self, RectPx, UiFont, VerticalStack};
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{LazyLock, Mutex};

use phong_3_bao_tap_engine::app_charset::{CS_IDS, CS_NAMES};
use phong_3_bao_tap_engine::charset::Charset;
use windows::Win32::Foundation::*;
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::Memory::*;
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Debug)]
pub struct ConvSettings {
    pub from_charset: usize,
    pub to_charset: usize,
    pub hotkey_vk: u32,
    pub hotkey_modifiers: u32,
}

impl Default for ConvSettings {
    fn default() -> Self {
        Self { from_charset: 0, to_charset: 6, hotkey_vk: 0, hotkey_modifiers: 0 }
    }
}

pub static CONV_SETTINGS: LazyLock<Mutex<ConvSettings>> =
    LazyLock::new(|| Mutex::new(ConvSettings::default()));

static CONV_OPEN: AtomicBool = AtomicBool::new(false);
static CONV_HWND: AtomicIsize = AtomicIsize::new(0);

fn conv_charset_from_idx(idx: usize) -> Charset {
    let id = CS_IDS.get(idx).copied().unwrap_or(0);
    Charset::from_id(id).unwrap_or(Charset::Unicode)
}

fn is_same_charset_pair(from_idx: usize, to_idx: usize) -> bool {
    let from_id = CS_IDS.get(from_idx).copied().unwrap_or(0);
    let to_id = CS_IDS.get(to_idx).copied().unwrap_or(0);
    from_id == to_id
}

fn swap_conv_charsets(settings: &mut ConvSettings) -> (usize, usize) {
    std::mem::swap(&mut settings.from_charset, &mut settings.to_charset);
    (settings.from_charset, settings.to_charset)
}

fn normalize_crlf(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev_cr = false;
    for ch in s.chars() {
        if ch == '\n' && !prev_cr {
            out.push('\r');
        }
        out.push(ch);
        prev_cr = ch == '\r';
    }
    out
}

// ── Chuyển mã clipboard (gọi từ WM_HOTKEY) ──────────────────────────────

pub fn convert_clipboard() {
    let (from_idx, to_idx) = {
        let s = match CONV_SETTINGS.lock() { Ok(s) => s, Err(_) => return };
        (s.from_charset, s.to_charset)
    };
    if is_same_charset_pair(from_idx, to_idx) { return; }
    let from_cs = conv_charset_from_idx(from_idx);
    let to_cs = conv_charset_from_idx(to_idx);
    let from_name = CS_NAMES.get(from_idx).unwrap_or(&"?");
    let to_name = CS_NAMES.get(to_idx).unwrap_or(&"?");
    if let Some(text) = get_clipboard_text() {
        if let Some(converted) = do_convert(&text, from_cs, to_cs) {
            set_clipboard_text(&converted);
            crate::osd::show(&format!("✔ Clipboard: {from_name} → {to_name}"));
        } else {
            crate::osd::show(&format!("✘ Lỗi chuyển mã {from_name} → {to_name}"));
        }
    }
}

fn do_convert(text: &str, from: Charset, to: Charset) -> Option<String> {
    let (src_bytes, actual_from) = match from {
        Charset::Unicode | Charset::Utf8 => (text.as_bytes().to_vec(), Charset::Utf8),
        Charset::NcrDec | Charset::NcrHex | Charset::Viqr => (text.as_bytes().to_vec(), from),
        _ => (text.chars().map(|c| (c as u32) as u8).collect(), from),
    };
    let result = phong_3_bao_tap_engine::charset::convert(&src_bytes, actual_from, to).ok()?;
    match to {
        Charset::Unicode => {
            let mut u16buf = Vec::with_capacity(result.len() / 2);
            let mut i = 0;
            while i + 1 < result.len() {
                u16buf.push(u16::from_le_bytes([result[i], result[i + 1]]));
                i += 2;
            }
            Some(String::from_utf16_lossy(&u16buf))
        }
        Charset::Utf8 | Charset::NcrDec | Charset::NcrHex | Charset::Viqr =>
            String::from_utf8(result).ok(),
        _ => Some(result.iter().map(|&b| b as char).collect()),
    }
}

// ── Clipboard helpers ────────────────────────────────────────────────────

const CF_UNICODETEXT: u32 = 13;

fn get_clipboard_text() -> Option<String> {
    unsafe {
        OpenClipboard(HWND::default()).ok()?;
        let result = (|| {
            let handle = GetClipboardData(CF_UNICODETEXT).ok()?;
            let hmem: HGLOBAL = HGLOBAL(handle.0 as _);
            let ptr = GlobalLock(hmem) as *const u16;
            if ptr.is_null() { return None; }
            let mut len = 0usize;
            while *ptr.add(len) != 0 { len += 1; }
            let slice = std::slice::from_raw_parts(ptr, len);
            let s = String::from_utf16_lossy(slice);
            let _ = GlobalUnlock(hmem);
            Some(s)
        })();
        let _ = CloseClipboard();
        result
    }
}

fn set_clipboard_text(text: &str) {
    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let byte_len = wide.len() * 2;
    unsafe {
        if OpenClipboard(HWND::default()).is_err() { return; }
        let _ = EmptyClipboard();
        if let Ok(hmem) = GlobalAlloc(GMEM_MOVEABLE, byte_len) {
            let ptr = GlobalLock(hmem) as *mut u16;
            if !ptr.is_null() {
                std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr, wide.len());
                let _ = GlobalUnlock(hmem);
                if SetClipboardData(CF_UNICODETEXT, HANDLE(hmem.0 as _)).is_err() {
                    let _ = GlobalFree(hmem);
                }
            } else {
                let _ = GlobalFree(hmem);
            }
        }
        let _ = CloseClipboard();
    }
}

// ── Cửa sổ Win32 ───────────────────────────────────────────────────────────

pub fn open_converter_window() {
    if ui_win32::focus_existing_window(&CONV_HWND) {
        return;
    }
    if CONV_OPEN.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(|| {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(run_converter));
        if let Err(e) = r {
            eprintln!("[converter] panic: {e:?}");
        }
        CONV_HWND.store(0, Ordering::SeqCst);
        CONV_OPEN.store(false, Ordering::Relaxed);
    });
}

#[derive(Debug, Clone, Copy)]
struct ConverterLayout {
    client_w: i32,
    client_h: i32,
    grp_charset: RectPx,
    lbl_from: RectPx,
    cb_from: RectPx,
    btn_swap: RectPx,
    lbl_to: RectPx,
    cb_to: RectPx,
    grp_text: RectPx,
    edt_text: RectPx,
    btn_conv_text: RectPx,
    btn_conv_clip: RectPx,
    btn_close: RectPx,
    lbl_status: RectPx,
}

impl ConverterLayout {
    fn compute(dpi: u32) -> Self {
        let s = |px| ui_win32::scale_px(px, dpi);
        let client_w = s(380);
        let margin = s(8);
        let gap = s(6);
        let title_pad = s(16);
        let pad = s(7);
        let small_gap = s(4);

        let mut stack = VerticalStack::new(client_w, margin, gap);

        let mut lbl_from = RectPx { x: 0, y: 0, w: 0, h: 0 };
        let mut cb_from = RectPx { x: 0, y: 0, w: 0, h: 0 };
        let mut btn_swap = RectPx { x: 0, y: 0, w: 0, h: 0 };
        let mut lbl_to = RectPx { x: 0, y: 0, w: 0, h: 0 };
        let mut cb_to = RectPx { x: 0, y: 0, w: 0, h: 0 };
        let grp_charset = stack.add_group(title_pad, pad, small_gap, |inner| {
            let row = inner.add_row(s(22));
            let r1;
            (lbl_from, r1) = VerticalStack::split_row(row, s(44), small_gap);
            let r2;
            (cb_from, r2) = VerticalStack::split_row(r1, s(114), gap);
            let r3;
            (btn_swap, r3) = VerticalStack::split_row(r2, s(30), gap);
            (lbl_to, cb_to) = VerticalStack::split_row(r3, s(32), small_gap);
        });

        let mut edt_text = RectPx { x: 0, y: 0, w: 0, h: 0 };
        let grp_text = stack.add_group(title_pad, pad, small_gap, |inner| {
            edt_text = inner.add_row(s(164));
        });

        let btn_row = stack.add_row(s(25));
        let (btn_conv_text, rest) = VerticalStack::split_row(btn_row, s(128), gap);
        let (btn_conv_clip, btn_close) = VerticalStack::split_row(rest, s(128), gap);

        let lbl_status = stack.add_row(s(16));

        Self {
            client_w,
            client_h: stack.total_height(),
            grp_charset,
            lbl_from,
            cb_from,
            btn_swap,
            lbl_to,
            cb_to,
            grp_text,
            edt_text,
            btn_conv_text,
            btn_conv_clip,
            btn_close,
            lbl_status,
        }
    }
}

const ID_CONV_CB_FROM: i32 = 401;
const ID_CONV_BTN_SWAP: i32 = 402;
const ID_CONV_CB_TO: i32 = 403;
const ID_CONV_EDT_TEXT: i32 = 404;
const ID_CONV_BTN_TEXT: i32 = 405;
const ID_CONV_BTN_CLIP: i32 = 406;
const ID_CONV_BTN_CLOSE: i32 = 407;

struct ConverterWindowState {
    _font: UiFont,
    _small_font: UiFont,
    cb_from: HWND,
    cb_to: HWND,
    edt_text: HWND,
    lbl_status: HWND,
    status_is_err: bool,
}

fn set_conv_status(state: &mut ConverterWindowState, msg: &str, is_err: bool) {
    use windows::Win32::Graphics::Gdi::InvalidateRect;
    state.status_is_err = is_err;
    ui_win32::set_window_text(state.lbl_status, msg);
    // SAFETY: Forces `WM_CTLCOLORSTATIC` redraw to apply success/error color.
    unsafe {
        let _ = InvalidateRect(state.lbl_status, None, true);
    }
}

fn handle_conv_text(state: &mut ConverterWindowState) {
    let text = ui_win32::get_window_text(state.edt_text);
    if text.is_empty() {
        set_conv_status(state, "Chưa nhập văn bản", true);
        return;
    }
    let (from_idx, to_idx) = {
        let s = CONV_SETTINGS.lock().unwrap_or_else(|e| e.into_inner());
        (s.from_charset, s.to_charset)
    };
    if is_same_charset_pair(from_idx, to_idx) {
        set_conv_status(state, "Bảng mã nguồn và đích giống nhau", true);
        return;
    }
    match do_convert(&text, conv_charset_from_idx(from_idx), conv_charset_from_idx(to_idx)) {
        Some(result) => {
            ui_win32::set_window_text(state.edt_text, &normalize_crlf(&result));
            let from_n = CS_NAMES.get(from_idx).unwrap_or(&"?");
            let to_n = CS_NAMES.get(to_idx).unwrap_or(&"?");
            set_conv_status(state, &format!("✔ Đã chuyển {from_n} → {to_n}"), false);
        }
        None => set_conv_status(state, "✘ Lỗi chuyển mã", true),
    }
}

fn handle_conv_clip(state: &mut ConverterWindowState) {
    let (from_idx, to_idx) = {
        let s = CONV_SETTINGS.lock().unwrap_or_else(|e| e.into_inner());
        (s.from_charset, s.to_charset)
    };
    if is_same_charset_pair(from_idx, to_idx) {
        set_conv_status(state, "Bảng mã nguồn và đích giống nhau", true);
        return;
    }
    match get_clipboard_text() {
        Some(text) => match do_convert(
            &text,
            conv_charset_from_idx(from_idx),
            conv_charset_from_idx(to_idx),
        ) {
            Some(result) => {
                set_clipboard_text(&result);
                let f = CS_NAMES.get(from_idx).unwrap_or(&"?");
                let t = CS_NAMES.get(to_idx).unwrap_or(&"?");
                set_conv_status(state, &format!("✔ Clipboard: {f} → {t}"), false);
            }
            None => set_conv_status(state, "✘ Lỗi chuyển mã clipboard", true),
        },
        None => set_conv_status(state, "✘ Clipboard trống", true),
    }
}

fn handle_converter_command(
    hwnd: HWND,
    ctrl_id: u16,
    notify: u16,
    ctrl_hwnd: HWND,
    state: &mut ConverterWindowState,
) {
    const BN_CLICKED_CODE: u16 = 0;
    let id = ctrl_id as i32;

    match id {
        ID_CONV_CB_FROM if notify == CBN_SELCHANGE as u16 => {
            // SAFETY: `ctrl_hwnd` is the `COMBOBOX` from `WM_COMMAND`.
            let sel = unsafe { SendMessageW(ctrl_hwnd, CB_GETCURSEL, WPARAM(0), LPARAM(0)).0 };
            if sel >= 0 {
                if let Ok(mut s) = CONV_SETTINGS.lock() {
                    s.from_charset = sel as usize;
                }
                crate::config::save();
            }
        }
        ID_CONV_CB_TO if notify == CBN_SELCHANGE as u16 => {
            // SAFETY: `ctrl_hwnd` is the `COMBOBOX` from `WM_COMMAND`.
            let sel = unsafe { SendMessageW(ctrl_hwnd, CB_GETCURSEL, WPARAM(0), LPARAM(0)).0 };
            if sel >= 0 {
                if let Ok(mut s) = CONV_SETTINGS.lock() {
                    s.to_charset = sel as usize;
                }
                crate::config::save();
            }
        }
        ID_CONV_BTN_SWAP if notify == BN_CLICKED_CODE => {
            let (f, t) = {
                let mut s = CONV_SETTINGS.lock().unwrap_or_else(|e| e.into_inner());
                swap_conv_charsets(&mut s)
            };
            crate::config::save();
            // SAFETY: Updates both `COMBOBOX` selections owned by this thread.
            unsafe {
                SendMessageW(state.cb_from, CB_SETCURSEL, WPARAM(f), LPARAM(0));
                SendMessageW(state.cb_to, CB_SETCURSEL, WPARAM(t), LPARAM(0));
            }
        }
        ID_CONV_BTN_TEXT if notify == BN_CLICKED_CODE => handle_conv_text(state),
        ID_CONV_BTN_CLIP if notify == BN_CLICKED_CODE => handle_conv_clip(state),
        x if (x == IDCANCEL.0 || x == ID_CONV_BTN_CLOSE) && notify == BN_CLICKED_CODE => {
            // SAFETY: Destroys the `Chuyển mã` dialog owned by this thread.
            unsafe {
                let _ = DestroyWindow(hwnd);
            }
        }
        _ => {}
    }
}

unsafe extern "system" fn converter_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    use windows::Win32::Graphics::Gdi::{
        COLOR_BTNFACE, GetSysColorBrush, HDC, SetBkMode, SetTextColor, TRANSPARENT,
    };

    match msg {
        WM_COMMAND => {
            let ctrl_id = (wparam.0 & 0xFFFF) as u16;
            let notify = ((wparam.0 >> 16) & 0xFFFF) as u16;
            let ctrl_hwnd = HWND(lparam.0 as *mut std::ffi::c_void);
            if let Some(state) = ui_win32::borrow_user_data::<ConverterWindowState>(hwnd) {
                handle_converter_command(hwnd, ctrl_id, notify, ctrl_hwnd, state);
            }
            LRESULT(0)
        }
        WM_CTLCOLORSTATIC => {
            if let Some(state) = ui_win32::borrow_user_data::<ConverterWindowState>(hwnd) {
                if HWND(lparam.0 as *mut std::ffi::c_void) == state.lbl_status {
                    let hdc = HDC(wparam.0 as *mut std::ffi::c_void);
                    SetBkMode(hdc, TRANSPARENT);
                    let color = if state.status_is_err {
                        COLORREF(0x001C_2BC4)
                    } else {
                        COLORREF(0x000F_7B0F)
                    };
                    SetTextColor(hdc, color);
                    return LRESULT(GetSysColorBrush(COLOR_BTNFACE).0 as isize);
                }
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_CLOSE => {
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            LRESULT(0)
        }
        WM_NCDESTROY => {
            CONV_HWND.store(0, Ordering::SeqCst);
            let _ = ui_win32::take_user_data::<ConverterWindowState>(hwnd);
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn populate_charset_combo(cb: HWND, selected: usize) {
    for name in CS_NAMES {
        let wname = ui_win32::to_wide_null(name);
        // SAFETY: `cb` is a valid `COMBOBOX` and `wname` is null-terminated UTF-16.
        unsafe {
            SendMessageW(cb, CB_ADDSTRING, WPARAM(0), LPARAM(wname.as_ptr() as isize));
        }
    }
    let clamped = selected.min(CS_NAMES.len().saturating_sub(1));
    // SAFETY: Selects the active charset index in `cb`.
    unsafe {
        SendMessageW(cb, CB_SETCURSEL, WPARAM(clamped), LPARAM(0));
    }
}

fn run_converter() {
    use windows::core::{PCWSTR, w};

    const SS_CENTERIMAGE: u32 = 0x0200;

    let _com = ui_win32::init_com_apartment();
    ui_win32::init_common_controls();

    let hinstance = ui_win32::module_hinstance();
    let class_name = w!("Phong3BaoTapConverterWin32");
    ui_win32::register_window_class(class_name, Some(converter_wnd_proc), hinstance);

    let dpi = ui_win32::system_dpi();
    let font = UiFont::segoe_ui(dpi, 9, false);
    let small_font = UiFont::segoe_ui(dpi, 8, false);
    let layout = ConverterLayout::compute(dpi);

    let style = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
    let ex_style = WINDOW_EX_STYLE(WS_EX_CONTROLPARENT.0);
    let bounds = ui_win32::centered_window_rect(layout.client_w, layout.client_h, style, ex_style);

    let title = ui_win32::to_wide_null("Chuyển mã — Phong 3 Bão Táp");
    // SAFETY: `class_name` is registered above and `title` is null-terminated UTF-16.
    let hwnd = unsafe {
        CreateWindowExW(
            ex_style,
            class_name,
            PCWSTR(title.as_ptr()),
            style,
            bounds.x,
            bounds.y,
            bounds.w,
            bounds.h,
            None,
            None,
            hinstance,
            None,
        )
        .unwrap_or_default()
    };
    if hwnd.is_invalid() {
        return;
    }

    CONV_HWND.store(hwnd.0 as isize, Ordering::SeqCst);

    let (from_idx, to_idx) = {
        let s = CONV_SETTINGS.lock().unwrap_or_else(|e| e.into_inner());
        (s.from_charset, s.to_charset)
    };

    let child_base = WS_CHILD | WS_VISIBLE;
    let grp_style = child_base | WINDOW_STYLE(BS_GROUPBOX as u32);
    let cb_style = child_base | WS_TABSTOP | WS_VSCROLL | WINDOW_STYLE(CBS_DROPDOWNLIST as u32);
    let btn_style = child_base | WS_TABSTOP | WINDOW_STYLE(BS_PUSHBUTTON as u32);
    let edt_style = child_base
        | WS_TABSTOP
        | WS_VSCROLL
        | WINDOW_STYLE((ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN) as u32);
    let lbl_mid = child_base | WINDOW_STYLE(SS_CENTERIMAGE);

    let btn_class = w!("BUTTON");
    let static_class = w!("STATIC");
    let combo_class = w!("COMBOBOX");
    let edit_class = w!("EDIT");

    ui_win32::create_child(hwnd, btn_class, "Bảng mã", grp_style, WINDOW_EX_STYLE::default(), layout.grp_charset, 0, &font, hinstance);
    ui_win32::create_child(hwnd, static_class, "Nguồn:", lbl_mid, WINDOW_EX_STYLE::default(), layout.lbl_from, 0, &font, hinstance);
    let cb_from = ui_win32::create_child(
        hwnd,
        combo_class,
        "",
        cb_style,
        WINDOW_EX_STYLE::default(),
        RectPx { h: ui_win32::scale_px(180, dpi), ..layout.cb_from },
        ID_CONV_CB_FROM,
        &font,
        hinstance,
    );
    populate_charset_combo(cb_from, from_idx);

    ui_win32::create_child(hwnd, btn_class, "⇄", btn_style, WINDOW_EX_STYLE::default(), layout.btn_swap, ID_CONV_BTN_SWAP, &font, hinstance);
    ui_win32::create_child(hwnd, static_class, "Đích:", lbl_mid, WINDOW_EX_STYLE::default(), layout.lbl_to, 0, &font, hinstance);
    let cb_to = ui_win32::create_child(
        hwnd,
        combo_class,
        "",
        cb_style,
        WINDOW_EX_STYLE::default(),
        RectPx { h: ui_win32::scale_px(180, dpi), ..layout.cb_to },
        ID_CONV_CB_TO,
        &font,
        hinstance,
    );
    populate_charset_combo(cb_to, to_idx);

    ui_win32::create_child(hwnd, btn_class, "Văn bản", grp_style, WINDOW_EX_STYLE::default(), layout.grp_text, 0, &font, hinstance);
    let edt_text = ui_win32::create_child(
        hwnd,
        edit_class,
        "",
        edt_style,
        WINDOW_EX_STYLE(WS_EX_CLIENTEDGE.0),
        layout.edt_text,
        ID_CONV_EDT_TEXT,
        &font,
        hinstance,
    );

    ui_win32::create_child(hwnd, btn_class, "Chuyển văn bản", btn_style, WINDOW_EX_STYLE::default(), layout.btn_conv_text, ID_CONV_BTN_TEXT, &font, hinstance);
    ui_win32::create_child(hwnd, btn_class, "Chuyển clipboard", btn_style, WINDOW_EX_STYLE::default(), layout.btn_conv_clip, ID_CONV_BTN_CLIP, &font, hinstance);
    ui_win32::create_child(hwnd, btn_class, "Đóng", btn_style, WINDOW_EX_STYLE::default(), layout.btn_close, ID_CONV_BTN_CLOSE, &font, hinstance);
    let lbl_status = ui_win32::create_child(hwnd, static_class, "", lbl_mid, WINDOW_EX_STYLE::default(), layout.lbl_status, 0, &small_font, hinstance);

    ui_win32::set_user_data(
        hwnd,
        Box::new(ConverterWindowState {
            _font: font,
            _small_font: small_font,
            cb_from,
            cb_to,
            edt_text,
            lbl_status,
            status_is_err: false,
        }),
    );

    // SAFETY: Displays and focuses the `Chuyển mã` dialog before pumping messages.
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
    }
    ui_win32::run_message_loop(hwnd, true);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_do_convert_representative_charsets_and_same_guard() {
        let sample = "Tiếng Việt mẫu";
        let tcvn3 = do_convert(sample, Charset::Unicode, Charset::Tcvn3).expect("Unicode->TCVN3");
        let back_from_tcvn3 =
            do_convert(&tcvn3, Charset::Tcvn3, Charset::Unicode).expect("TCVN3->Unicode");
        assert_eq!(back_from_tcvn3, sample);

        let vni = do_convert(sample, Charset::Unicode, Charset::VniWin).expect("Unicode->VNI");
        let back_from_vni =
            do_convert(&vni, Charset::VniWin, Charset::Unicode).expect("VNI->Unicode");
        assert_eq!(back_from_vni, sample);

        let viqr = do_convert(sample, Charset::Unicode, Charset::Viqr).expect("Unicode->VIQR");
        assert_ne!(viqr, sample);
        let back_from_viqr =
            do_convert(&viqr, Charset::Viqr, Charset::Unicode).expect("VIQR->Unicode");
        assert_eq!(back_from_viqr, sample);

        assert!(is_same_charset_pair(0, 0));
        assert!(!is_same_charset_pair(0, 6));
    }

    #[test]
    fn test_swap_conv_charsets_and_layout() {
        let mut settings = ConvSettings {
            from_charset: 0,
            to_charset: 6,
            hotkey_vk: 0,
            hotkey_modifiers: 0,
        };
        assert_eq!(swap_conv_charsets(&mut settings), (6, 0));
        assert_eq!(settings.from_charset, 6);
        assert_eq!(settings.to_charset, 0);

        assert_eq!(normalize_crlf("a\nb\r\nc"), "a\r\nb\r\nc");

        let layout = ConverterLayout::compute(96);
        assert!(layout.client_w > 0 && layout.client_w <= 420);
        assert!(layout.client_h > 0 && layout.client_h <= 360);
        assert!(layout.grp_charset.y + layout.grp_charset.h < layout.grp_text.y);
        assert!(layout.grp_text.y + layout.grp_text.h < layout.btn_conv_text.y);
        assert_eq!(layout.btn_conv_text.y, layout.btn_conv_clip.y);
        assert_eq!(layout.btn_conv_clip.y, layout.btn_close.y);
        assert!(layout.btn_conv_text.y + layout.btn_conv_text.h < layout.lbl_status.y);
    }
}
