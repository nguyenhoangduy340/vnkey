//! Cửa sổ cấu hình (native Win32) & Cửa sổ quản lý Gõ tắt.

use crate::ui_win32::{self, RectPx, UiFont, VerticalStack};
use crate::webview::{self, UiEvent};
use crate::ENGINE;
use phong_3_bao_tap_engine::app_charset::{CS_NAMES, IM_NAMES, cs_index, cs_value};
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Standard-user UIPI boundary notice displayed in Config.
pub const UIPI_NOTICE: &str =
    "Quyền người dùng thường (cửa sổ quyền Admin gõ tiếng Anh theo cơ chế bảo mật Windows UIPI)";

static GUI_OPEN: AtomicBool = AtomicBool::new(false);
static CONFIG_HWND: AtomicIsize = AtomicIsize::new(0);

pub fn open_config_window() {
    if ui_win32::focus_existing_window(&CONFIG_HWND) {
        return;
    }
    if GUI_OPEN.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(|| {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(run_config));
        if let Err(e) = r {
            eprintln!("[gui] panic: {e:?}");
        }
        CONFIG_HWND.store(0, Ordering::SeqCst);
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

struct ConfigViewState {
    im: i32,
    cs: i32,
    spell: bool,
    free: bool,
    modern: bool,
    ede: bool,
    macro_en: bool,
    auto_start: bool,
}

fn config_combo_selections(cfg: &ConfigViewState) -> (usize, usize) {
    let cs_sel = cs_index(cfg.cs).min(CS_NAMES.len().saturating_sub(1));
    let im_sel = (cfg.im.max(0) as usize).min(IM_NAMES.len().saturating_sub(1));
    (cs_sel, im_sel)
}

#[derive(Debug, Clone, Copy)]
struct ConfigLayout {
    client_w: i32,
    client_h: i32,
    grp_typing: RectPx,
    lbl_cs: RectPx,
    cb_cs: RectPx,
    lbl_im: RectPx,
    cb_im: RectPx,
    grp_options: RectPx,
    chk_options: [RectPx; 6],
    grp_tools: RectPx,
    btn_tools: [RectPx; 5],
    lbl_uipi: RectPx,
    btn_close: RectPx,
    btn_exit: RectPx,
}

impl ConfigLayout {
    fn compute(dpi: u32) -> Self {
        let s = |px| ui_win32::scale_px(px, dpi);
        let client_w = s(296);
        let margin = s(8);
        let gap = s(6);
        let title_pad = s(16);
        let pad = s(7);
        let inner_gap = s(4);
        let lbl_w = s(70);
        let row_h = s(22);
        let chk_h = s(18);
        let chk_gap = s(3);
        let tool_h = s(23);

        let mut stack = VerticalStack::new(client_w, margin, gap);

        let mut lbl_cs = RectPx { x: 0, y: 0, w: 0, h: 0 };
        let mut cb_cs = RectPx { x: 0, y: 0, w: 0, h: 0 };
        let mut lbl_im = RectPx { x: 0, y: 0, w: 0, h: 0 };
        let mut cb_im = RectPx { x: 0, y: 0, w: 0, h: 0 };
        let grp_typing = stack.add_group(title_pad, pad, inner_gap, |inner| {
            let r1 = inner.add_row(row_h);
            (lbl_cs, cb_cs) = VerticalStack::split_row(r1, lbl_w, s(6));
            let r2 = inner.add_row(row_h);
            (lbl_im, cb_im) = VerticalStack::split_row(r2, lbl_w, s(6));
        });

        let mut chk_options = [RectPx { x: 0, y: 0, w: 0, h: 0 }; 6];
        let grp_options = stack.add_group(title_pad, pad, chk_gap, |inner| {
            for slot in &mut chk_options {
                *slot = inner.add_row(chk_h);
            }
        });

        let mut btn_tools = [RectPx { x: 0, y: 0, w: 0, h: 0 }; 5];
        let mut lbl_uipi = RectPx { x: 0, y: 0, w: 0, h: 0 };
        let grp_tools = stack.add_group(title_pad, pad, inner_gap, |inner| {
            let r1 = inner.add_row(tool_h);
            let half = (r1.w - inner_gap) / 2;
            (btn_tools[0], btn_tools[1]) = VerticalStack::split_row(r1, half, inner_gap);
            let r2 = inner.add_row(tool_h);
            (btn_tools[2], btn_tools[3]) = VerticalStack::split_row(r2, half, inner_gap);
            btn_tools[4] = inner.add_row(tool_h);
            lbl_uipi = inner.add_row(s(28));
        });

        let actions = stack.add_row(s(25));
        let half = (actions.w - gap) / 2;
        let (btn_close, btn_exit) = VerticalStack::split_row(actions, half, gap);

        Self {
            client_w,
            client_h: stack.total_height(),
            grp_typing,
            lbl_cs,
            cb_cs,
            lbl_im,
            cb_im,
            grp_options,
            chk_options,
            grp_tools,
            btn_tools,
            lbl_uipi,
            btn_close,
            btn_exit,
        }
    }
}

const ID_CB_CS: i32 = 101;
const ID_CB_IM: i32 = 102;
const ID_CHK_SPELL: i32 = 103;
const ID_CHK_FREE: i32 = 104;
const ID_CHK_MODERN: i32 = 105;
const ID_CHK_EDE: i32 = 106;
const ID_CHK_MACRO: i32 = 107;
const ID_CHK_AUTOSTART: i32 = 108;
const ID_BTN_BLACKLIST: i32 = 109;
const ID_BTN_CONVERTER: i32 = 110;
const ID_BTN_HOTKEY: i32 = 111;
const ID_BTN_APPCS: i32 = 112;
const ID_BTN_MACRO: i32 = 113;
const ID_BTN_CLOSE: i32 = 114;
const ID_BTN_EXIT: i32 = 115;

struct ConfigWindowState {
    _font: UiFont,
    _small_font: UiFont,
    lbl_uipi: windows::Win32::Foundation::HWND,
}

fn load_config_view_state() -> ConfigViewState {
    let (im, cs, spell, free, modern, ede, macro_en) = {
        let g = ENGINE.lock().unwrap_or_else(|e| e.into_inner());
        match g.as_ref() {
            Some(s) => (
                s.input_method,
                s.output_charset,
                s.spell_check,
                s.free_marking,
                s.modern_style,
                s.ede_mode,
                s.macro_enabled,
            ),
            None => (0, 1, true, true, true, false, false),
        }
    };
    ConfigViewState {
        im,
        cs,
        spell,
        free,
        modern,
        ede,
        macro_en,
        auto_start: is_auto_start_enabled(),
    }
}

fn handle_config_command(hwnd: windows::Win32::Foundation::HWND, ctrl_id: u16, notify: u16, ctrl_hwnd: windows::Win32::Foundation::HWND) {
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        BM_GETCHECK, CB_GETCURSEL, CBN_SELCHANGE, DestroyWindow, FindWindowW, IDCANCEL, IDOK,
        PostMessageW, SendMessageW, WM_CLOSE,
    };
    use windows::core::w;

    const BN_CLICKED_CODE: u16 = 0;
    let id = ctrl_id as i32;

    match id {
        x if x == IDOK.0 || x == IDCANCEL.0 || x == ID_BTN_CLOSE => {
            if notify == BN_CLICKED_CODE {
                // SAFETY: `hwnd` is the Config window owned by this message loop.
                unsafe {
                    let _ = DestroyWindow(hwnd);
                }
            }
        }
        ID_BTN_EXIT if notify == BN_CLICKED_CODE => {
            // SAFETY: Posts `WM_CLOSE` to the hidden message-pump window to quit cleanly.
            unsafe {
                if let Ok(mw) = FindWindowW(w!("Phong3BaoTapHiddenWindow"), w!("Phong 3 Bão Táp")) {
                    let _ = PostMessageW(mw, WM_CLOSE, WPARAM(0), LPARAM(0));
                }
            }
        }
        ID_CB_CS if notify == CBN_SELCHANGE as u16 => {
            // SAFETY: `ctrl_hwnd` is the `COMBOBOX` handle from `WM_COMMAND`.
            let sel = unsafe { SendMessageW(ctrl_hwnd, CB_GETCURSEL, WPARAM(0), LPARAM(0)).0 };
            if sel >= 0 {
                if let Ok(mut g) = ENGINE.lock() {
                    if let Some(s) = g.as_mut() {
                        s.output_charset = cs_value(sel as usize);
                    }
                }
                crate::config::save();
            }
        }
        ID_CB_IM if notify == CBN_SELCHANGE as u16 => {
            // SAFETY: `ctrl_hwnd` is the `COMBOBOX` handle from `WM_COMMAND`.
            let sel = unsafe { SendMessageW(ctrl_hwnd, CB_GETCURSEL, WPARAM(0), LPARAM(0)).0 };
            if sel >= 0 {
                if let Ok(mut g) = ENGINE.lock() {
                    if let Some(s) = g.as_mut() {
                        s.set_input_method(sel as i32);
                    }
                }
                crate::config::save();
            }
        }
        ID_CHK_SPELL..=ID_CHK_AUTOSTART if notify == BN_CLICKED_CODE => {
            // SAFETY: `ctrl_hwnd` is a `BS_AUTOCHECKBOX` control; `BM_GETCHECK == 1` means checked.
            let checked = unsafe { SendMessageW(ctrl_hwnd, BM_GETCHECK, WPARAM(0), LPARAM(0)).0 == 1 };
            if id == ID_CHK_AUTOSTART {
                set_auto_start(checked);
                return;
            }
            if let Ok(mut g) = ENGINE.lock() {
                if let Some(s) = g.as_mut() {
                    match id {
                        ID_CHK_SPELL => s.spell_check = checked,
                        ID_CHK_FREE => s.free_marking = checked,
                        ID_CHK_MODERN => s.modern_style = checked,
                        ID_CHK_EDE => s.ede_mode = checked,
                        ID_CHK_MACRO => s.macro_enabled = checked,
                        _ => {}
                    }
                    s.sync_options();
                }
            }
            crate::config::save();
        }
        ID_BTN_BLACKLIST if notify == BN_CLICKED_CODE => crate::blacklist::open_blacklist_window(),
        ID_BTN_CONVERTER if notify == BN_CLICKED_CODE => crate::converter::open_converter_window(),
        ID_BTN_HOTKEY if notify == BN_CLICKED_CODE => crate::hotkey::open_hotkey_window(),
        ID_BTN_APPCS if notify == BN_CLICKED_CODE => crate::app_charset::open_app_charset_window(),
        ID_BTN_MACRO if notify == BN_CLICKED_CODE => open_macro_window(),
        _ => {}
    }
}

unsafe extern "system" fn config_wnd_proc(
    hwnd: windows::Win32::Foundation::HWND,
    msg: u32,
    wparam: windows::Win32::Foundation::WPARAM,
    lparam: windows::Win32::Foundation::LPARAM,
) -> windows::Win32::Foundation::LRESULT {
    use windows::Win32::Foundation::{HWND, LRESULT};
    use windows::Win32::Graphics::Gdi::{
        COLOR_BTNFACE, COLOR_GRAYTEXT, GetSysColor, GetSysColorBrush, HDC, SetBkMode, SetTextColor,
        TRANSPARENT,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        DefWindowProcW, DestroyWindow, PostQuitMessage, WM_CLOSE, WM_COMMAND, WM_CTLCOLORSTATIC,
        WM_DESTROY, WM_NCDESTROY,
    };

    match msg {
        WM_COMMAND => {
            let ctrl_id = (wparam.0 & 0xFFFF) as u16;
            let notify = ((wparam.0 >> 16) & 0xFFFF) as u16;
            let ctrl_hwnd = HWND(lparam.0 as *mut std::ffi::c_void);
            handle_config_command(hwnd, ctrl_id, notify, ctrl_hwnd);
            LRESULT(0)
        }
        WM_CTLCOLORSTATIC => {
            if let Some(state) = ui_win32::borrow_user_data::<ConfigWindowState>(hwnd) {
                let target = HWND(lparam.0 as *mut std::ffi::c_void);
                if target == state.lbl_uipi {
                    let hdc = HDC(wparam.0 as *mut std::ffi::c_void);
                    SetBkMode(hdc, TRANSPARENT);
                    SetTextColor(hdc, windows::Win32::Foundation::COLORREF(GetSysColor(COLOR_GRAYTEXT)));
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
            CONFIG_HWND.store(0, Ordering::SeqCst);
            let _ = ui_win32::take_user_data::<ConfigWindowState>(hwnd);
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn run_config() {
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    const SS_CENTERIMAGE: u32 = 0x0200;
    use windows::Win32::UI::WindowsAndMessaging::{
        BM_SETCHECK, BS_AUTOCHECKBOX, BS_DEFPUSHBUTTON, BS_GROUPBOX, BS_PUSHBUTTON, CB_ADDSTRING,
        CB_SETCURSEL, CBS_DROPDOWNLIST, CreateWindowExW, SW_SHOW, SetForegroundWindow, ShowWindow,
        SendMessageW, WINDOW_EX_STYLE, WINDOW_STYLE, WS_CAPTION, WS_CHILD, WS_EX_CONTROLPARENT,
        WS_MINIMIZEBOX, WS_SYSMENU, WS_TABSTOP, WS_VISIBLE, WS_VSCROLL,
    };
    use windows::core::{PCWSTR, w};

    let _com = ui_win32::init_com_apartment();
    ui_win32::init_common_controls();

    let hinstance = ui_win32::module_hinstance();
    let class_name = w!("Phong3BaoTapConfigWin32");
    ui_win32::register_window_class(class_name, Some(config_wnd_proc), hinstance);

    let dpi = ui_win32::system_dpi();
    let font = UiFont::segoe_ui(dpi, 9, false);
    let small_font = UiFont::segoe_ui(dpi, 8, false);
    let layout = ConfigLayout::compute(dpi);

    let style = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
    let ex_style = WINDOW_EX_STYLE(WS_EX_CONTROLPARENT.0);
    let bounds = ui_win32::centered_window_rect(layout.client_w, layout.client_h, style, ex_style);

    let title = ui_win32::to_wide_null(&format!("Phong 3 Bão Táp {VERSION}"));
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

    CONFIG_HWND.store(hwnd.0 as isize, Ordering::SeqCst);

    let child_base = WS_CHILD | WS_VISIBLE;
    let grp_style = child_base | WINDOW_STYLE(BS_GROUPBOX as u32);
    let cb_style = child_base | WS_TABSTOP | WS_VSCROLL | WINDOW_STYLE(CBS_DROPDOWNLIST as u32);
    let chk_style = child_base | WS_TABSTOP | WINDOW_STYLE(BS_AUTOCHECKBOX as u32);
    let btn_style = child_base | WS_TABSTOP | WINDOW_STYLE(BS_PUSHBUTTON as u32);
    let def_btn_style = child_base | WS_TABSTOP | WINDOW_STYLE(BS_DEFPUSHBUTTON as u32);
    let lbl_mid_style = child_base | WINDOW_STYLE(SS_CENTERIMAGE);
    let lbl_wrap_style = child_base;

    let btn_class = w!("BUTTON");
    let static_class = w!("STATIC");
    let combo_class = w!("COMBOBOX");

    let cfg = load_config_view_state();
    let (cs_sel, im_sel) = config_combo_selections(&cfg);

    // Group 1: Bảng mã & Kiểu gõ
    ui_win32::create_child(hwnd, btn_class, "Bảng mã && Kiểu gõ", grp_style, WINDOW_EX_STYLE::default(), layout.grp_typing, 0, &font, hinstance);
    ui_win32::create_child(hwnd, static_class, "Bảng mã:", lbl_mid_style, WINDOW_EX_STYLE::default(), layout.lbl_cs, 0, &font, hinstance);
    let cb_cs_rect = RectPx {
        h: ui_win32::scale_px(180, dpi),
        ..layout.cb_cs
    };
    let cb_cs = ui_win32::create_child(hwnd, combo_class, "", cb_style, WINDOW_EX_STYLE::default(), cb_cs_rect, ID_CB_CS, &font, hinstance);
    for name in CS_NAMES {
        let wname = ui_win32::to_wide_null(name);
        // SAFETY: `cb_cs` is a valid `COMBOBOX` and `wname` is null-terminated UTF-16.
        unsafe {
            SendMessageW(cb_cs, CB_ADDSTRING, WPARAM(0), LPARAM(wname.as_ptr() as isize));
        }
    }
    // SAFETY: Selects the active charset index.
    unsafe {
        SendMessageW(cb_cs, CB_SETCURSEL, WPARAM(cs_sel), LPARAM(0));
    }

    ui_win32::create_child(hwnd, static_class, "Kiểu gõ:", lbl_mid_style, WINDOW_EX_STYLE::default(), layout.lbl_im, 0, &font, hinstance);
    let cb_im_rect = RectPx {
        h: ui_win32::scale_px(140, dpi),
        ..layout.cb_im
    };
    let cb_im = ui_win32::create_child(hwnd, combo_class, "", cb_style, WINDOW_EX_STYLE::default(), cb_im_rect, ID_CB_IM, &font, hinstance);
    for name in IM_NAMES {
        let wname = ui_win32::to_wide_null(name);
        // SAFETY: `cb_im` is a valid `COMBOBOX` and `wname` is null-terminated UTF-16.
        unsafe {
            SendMessageW(cb_im, CB_ADDSTRING, WPARAM(0), LPARAM(wname.as_ptr() as isize));
        }
    }
    // SAFETY: Selects the active input method index.
    unsafe {
        SendMessageW(cb_im, CB_SETCURSEL, WPARAM(im_sel), LPARAM(0));
    }

    // Group 2: Tùy chọn
    ui_win32::create_child(hwnd, btn_class, "Tùy chọn", grp_style, WINDOW_EX_STYLE::default(), layout.grp_options, 0, &font, hinstance);
    let opt_defs = [
        (ID_CHK_SPELL, "Kiểm tra chính tả", cfg.spell),
        (ID_CHK_FREE, "Bỏ dấu tự do", cfg.free),
        (ID_CHK_MODERN, "Kiểu mới (oà, uý)", cfg.modern),
        (ID_CHK_EDE, "Tiếng Tây Nguyên (Êđê)", cfg.ede),
        (ID_CHK_MACRO, "Gõ tắt (Auto-text)", cfg.macro_en),
        (ID_CHK_AUTOSTART, "Khởi động cùng Windows", cfg.auto_start),
    ];
    for (idx, (id, label, checked)) in opt_defs.into_iter().enumerate() {
        let chk = ui_win32::create_child(
            hwnd,
            btn_class,
            label,
            chk_style,
            WINDOW_EX_STYLE::default(),
            layout.chk_options[idx],
            id,
            &font,
            hinstance,
        );
        // SAFETY: Sets initial check state (`BST_CHECKED=1` / `BST_UNCHECKED=0`).
        unsafe {
            SendMessageW(chk, BM_SETCHECK, WPARAM(usize::from(checked)), LPARAM(0));
        }
    }

    // Group 3: Công cụ + compact version/UIPI notice
    ui_win32::create_child(hwnd, btn_class, "Công cụ", grp_style, WINDOW_EX_STYLE::default(), layout.grp_tools, 0, &font, hinstance);
    let tool_defs = [
        (ID_BTN_BLACKLIST, "Loại trừ"),
        (ID_BTN_CONVERTER, "Chuyển mã"),
        (ID_BTN_HOTKEY, "Gán phím"),
        (ID_BTN_APPCS, "Bảng mã theo app"),
        (ID_BTN_MACRO, "Gõ tắt..."),
    ];
    for (idx, (id, label)) in tool_defs.into_iter().enumerate() {
        ui_win32::create_child(
            hwnd,
            btn_class,
            label,
            btn_style,
            WINDOW_EX_STYLE::default(),
            layout.btn_tools[idx],
            id,
            &font,
            hinstance,
        );
    }
    let uipi_text = format!("v{VERSION} — {UIPI_NOTICE}");
    let lbl_uipi = ui_win32::create_child(
        hwnd,
        static_class,
        &uipi_text,
        lbl_wrap_style,
        WINDOW_EX_STYLE::default(),
        layout.lbl_uipi,
        0,
        &small_font,
        hinstance,
    );

    // Action row
    ui_win32::create_child(hwnd, btn_class, "Đóng", def_btn_style, WINDOW_EX_STYLE::default(), layout.btn_close, ID_BTN_CLOSE, &font, hinstance);
    ui_win32::create_child(hwnd, btn_class, "Thoát", btn_style, WINDOW_EX_STYLE::default(), layout.btn_exit, ID_BTN_EXIT, &font, hinstance);

    ui_win32::set_user_data(
        hwnd,
        Box::new(ConfigWindowState {
            _font: font,
            _small_font: small_font,
            lbl_uipi,
        }),
    );

    // SAFETY: Displays and focuses the newly created Config window before entering its message pump.
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
    }
    ui_win32::run_message_loop(hwnd, true);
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
        let _com = webview::init_com_apartment();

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
        let _com = webview::init_com_apartment();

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
            let (sel_cs, sel_im) = config_combo_selections(&ConfigViewState {
                im: 2,
                cs: id,
                spell: true,
                free: true,
                modern: true,
                ede: false,
                macro_en: false,
                auto_start: false,
            });
            assert_eq!(sel_cs, idx, "wrong combo selection for {name}");
            assert_eq!(sel_im, 2);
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
    fn test_config_contains_uipi_notice() {
        assert!(
            UIPI_NOTICE.contains("UIPI") && UIPI_NOTICE.contains("quyền Admin"),
            "Config UI should explain standard-user UIPI boundary"
        );
    }

    #[test]
    fn test_config_layout_compact_vertical_stack() {
        let layout = ConfigLayout::compute(96);
        assert!(layout.client_w > 0 && layout.client_w <= 340, "expected compact width, got {}", layout.client_w);
        assert!(layout.client_h > 0 && layout.client_h <= 420, "expected compact height, got {}", layout.client_h);
        // Boxes are stacked strictly top-to-bottom without overlap
        assert!(layout.grp_typing.y + layout.grp_typing.h < layout.grp_options.y);
        assert!(layout.grp_options.y + layout.grp_options.h < layout.grp_tools.y);
        assert!(layout.grp_tools.y + layout.grp_tools.h < layout.btn_close.y);
        assert_eq!(layout.btn_close.y, layout.btn_exit.y);
        assert!(layout.btn_close.x + layout.btn_close.w < layout.btn_exit.x);
        // Checkboxes sit inside grp_options vertically without horizontal overlap
        for pair in layout.chk_options.windows(2) {
            assert!(pair[0].y + pair[0].h < pair[1].y);
        }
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
