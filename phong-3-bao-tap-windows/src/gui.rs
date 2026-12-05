//! Cửa sổ cấu hình (native Win32) & Cửa sổ quản lý Gõ tắt.

use crate::ui_win32::{self, RectPx, UiFont, VerticalStack};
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

// ── Macro management window (native Win32) ──────────────────────────────────

static MACRO_OPEN: AtomicBool = AtomicBool::new(false);
static MACRO_HWND: AtomicIsize = AtomicIsize::new(0);
static MACRO_EDIT_FOCUSED: AtomicBool = AtomicBool::new(false);
static MACRO_DIALOG_BUSY: AtomicBool = AtomicBool::new(false);

pub fn is_macro_edit_focused() -> bool {
    MACRO_EDIT_FOCUSED.load(Ordering::Acquire)
}

pub fn macro_window_hwnd() -> isize {
    MACRO_HWND.load(Ordering::Acquire)
}

pub fn open_macro_window() {
    if ui_win32::focus_existing_window(&MACRO_HWND) {
        return;
    }
    if MACRO_OPEN.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(|| {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(run_macro_window));
        if let Err(e) = r {
            eprintln!("[macro-gui] panic: {e:?}");
        }
        MACRO_EDIT_FOCUSED.store(false, Ordering::Release);
        MACRO_HWND.store(0, Ordering::SeqCst);
        MACRO_OPEN.store(false, Ordering::Relaxed);
    });
}

fn filter_macros(
    table: &phong_3_bao_tap_engine::macro_table::MacroTable,
    query: &str,
) -> Vec<(String, String)> {
    let q = query.trim().to_lowercase();
    table
        .iter()
        .filter(|(k, v)| {
            q.is_empty() || k.to_lowercase().contains(&q) || v.to_lowercase().contains(&q)
        })
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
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
    is_macro_window_alive_with(MACRO_OPEN.load(Ordering::Acquire), owner_hwnd, |h| {
        // SAFETY: `IsWindow` safely validates whether an arbitrary `HWND` is still alive.
        unsafe { IsWindow(HWND(h as *mut std::ffi::c_void)).as_bool() }
    })
}

const MACRO_HINT_TEXT: &str =
    "Chỉ mở rộng khi bật Tiếng Việt (V). Viết hoa: bc → báo cáo, Bc → Báo cáo, BC → BÁO CÁO, T2 → Thứ hai.";

#[derive(Debug, Clone, Copy)]
struct MacroLayout {
    client_w: i32,
    client_h: i32,
    lbl_hint: RectPx,
    grp_add: RectPx,
    lbl_key: RectPx,
    edt_key: RectPx,
    btn_add: RectPx,
    lbl_val: RectPx,
    edt_val: RectPx,
    grp_list: RectPx,
    lbl_search: RectPx,
    edt_search: RectPx,
    lv_macros: RectPx,
    lbl_count: RectPx,
    btn_delete: RectPx,
    lbl_status: RectPx,
    btn_import: RectPx,
    btn_export: RectPx,
    btn_close: RectPx,
}

impl MacroLayout {
    fn compute(dpi: u32) -> Self {
        let s = |px| ui_win32::scale_px(px, dpi);
        let client_w = s(420);
        let margin = s(8);
        let gap = s(6);
        let title_pad = s(16);
        let pad = s(7);
        let inner_gap = s(5);
        let lbl_w = s(64);
        let row_h = s(22);

        let mut stack = VerticalStack::new(client_w, margin, gap);
        let lbl_hint = stack.add_row(s(28));

        let mut lbl_key = RectPx { x: 0, y: 0, w: 0, h: 0 };
        let mut edt_key = RectPx { x: 0, y: 0, w: 0, h: 0 };
        let mut btn_add = RectPx { x: 0, y: 0, w: 0, h: 0 };
        let mut lbl_val = RectPx { x: 0, y: 0, w: 0, h: 0 };
        let mut edt_val = RectPx { x: 0, y: 0, w: 0, h: 0 };
        let grp_add = stack.add_group(title_pad, pad, inner_gap, |inner| {
            let r1 = inner.add_row(row_h);
            let rest;
            (lbl_key, rest) = VerticalStack::split_row(r1, lbl_w, inner_gap);
            let add_w = s(68);
            let edt_w = (rest.w - add_w - inner_gap).max(0);
            (edt_key, btn_add) = VerticalStack::split_row(rest, edt_w, inner_gap);

            let r2 = inner.add_row(row_h);
            (lbl_val, edt_val) = VerticalStack::split_row(r2, lbl_w, inner_gap);
        });

        let mut lbl_search = RectPx { x: 0, y: 0, w: 0, h: 0 };
        let mut edt_search = RectPx { x: 0, y: 0, w: 0, h: 0 };
        let mut lv_macros = RectPx { x: 0, y: 0, w: 0, h: 0 };
        let mut lbl_count = RectPx { x: 0, y: 0, w: 0, h: 0 };
        let mut btn_delete = RectPx { x: 0, y: 0, w: 0, h: 0 };
        let grp_list = stack.add_group(title_pad, pad, inner_gap, |inner| {
            let r_search = inner.add_row(row_h);
            (lbl_search, edt_search) = VerticalStack::split_row(r_search, lbl_w, inner_gap);
            lv_macros = inner.add_row(s(176));
            let r_footer = inner.add_row(s(24));
            let del_w = s(108);
            let cnt_w = (r_footer.w - del_w - inner_gap).max(0);
            (lbl_count, btn_delete) = VerticalStack::split_row(r_footer, cnt_w, inner_gap);
        });

        let lbl_status = stack.add_row(s(16));

        let actions = stack.add_row(s(25));
        let imp_w = s(104);
        let exp_w = s(104);
        let close_w = s(84);
        let (btn_import, rem) = VerticalStack::split_row(actions, imp_w, gap);
        let (btn_export, _) = VerticalStack::split_row(rem, exp_w, gap);
        let btn_close = RectPx {
            x: actions.x + actions.w - close_w,
            y: actions.y,
            w: close_w,
            h: actions.h,
        };

        Self {
            client_w,
            client_h: stack.total_height(),
            lbl_hint,
            grp_add,
            lbl_key,
            edt_key,
            btn_add,
            lbl_val,
            edt_val,
            grp_list,
            lbl_search,
            edt_search,
            lv_macros,
            lbl_count,
            btn_delete,
            lbl_status,
            btn_import,
            btn_export,
            btn_close,
        }
    }
}

const ID_MACRO_EDT_KEY: i32 = 201;
const ID_MACRO_EDT_VAL: i32 = 202;
const ID_MACRO_BTN_ADD: i32 = 203;
const ID_MACRO_EDT_SEARCH: i32 = 204;
const ID_MACRO_LV: i32 = 205;
const ID_MACRO_BTN_DEL: i32 = 206;
const ID_MACRO_BTN_IMPORT: i32 = 207;
const ID_MACRO_BTN_EXPORT: i32 = 208;
const ID_MACRO_BTN_CLOSE: i32 = 209;

const WM_MACRO_STATUS: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 1;
const WM_MACRO_IMPORT_DONE: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 2;

struct MacroWindowState {
    _font: UiFont,
    _small_font: UiFont,
    lbl_hint: windows::Win32::Foundation::HWND,
    edt_key: windows::Win32::Foundation::HWND,
    edt_val: windows::Win32::Foundation::HWND,
    edt_search: windows::Win32::Foundation::HWND,
    lv_macros: windows::Win32::Foundation::HWND,
    lbl_count: windows::Win32::Foundation::HWND,
    lbl_status: windows::Win32::Foundation::HWND,
    status_is_err: bool,
    displayed_rows: Vec<(String, String)>,
}

fn get_control_text(hwnd: windows::Win32::Foundation::HWND) -> String {
    use windows::Win32::UI::WindowsAndMessaging::{GetWindowTextLengthW, GetWindowTextW};
    // SAFETY: `hwnd` is a valid child `EDIT` owned by this thread.
    unsafe {
        let len = GetWindowTextLengthW(hwnd);
        if len <= 0 {
            return String::new();
        }
        let mut buf = vec![0u16; (len as usize) + 1];
        let copied = GetWindowTextW(hwnd, &mut buf);
        String::from_utf16_lossy(&buf[..copied as usize])
    }
}

fn set_control_text(hwnd: windows::Win32::Foundation::HWND, text: &str) {
    use windows::Win32::UI::WindowsAndMessaging::SetWindowTextW;
    let wide = ui_win32::to_wide_null(text);
    // SAFETY: `hwnd` is a valid child control and `wide` is null-terminated UTF-16.
    unsafe {
        let _ = SetWindowTextW(hwnd, windows::core::PCWSTR(wide.as_ptr()));
    }
}

fn set_macro_status(state: &mut MacroWindowState, msg: &str, is_err: bool) {
    use windows::Win32::Graphics::Gdi::InvalidateRect;
    state.status_is_err = is_err;
    set_control_text(state.lbl_status, msg);
    // SAFETY: Forces `WM_CTLCOLORSTATIC` redraw so error/success color updates immediately.
    unsafe {
        let _ = InvalidateRect(state.lbl_status, None, true);
    }
}

fn refresh_macro_list(state: &mut MacroWindowState) {
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::Graphics::Gdi::InvalidateRect;
    use windows::Win32::UI::Controls::{
        LVIF_TEXT, LVITEMW, LVM_DELETEALLITEMS, LVM_INSERTITEMW, LVM_SETITEMTEXTW,
    };
    use windows::Win32::UI::WindowsAndMessaging::{SendMessageW, WM_SETREDRAW};

    let query = get_control_text(state.edt_search);
    let (rows, total) = {
        let g = ENGINE.lock().unwrap_or_else(|e| e.into_inner());
        match g.as_ref() {
            Some(s) => (
                filter_macros(&s.engine.macro_table, &query),
                s.engine.macro_table.len(),
            ),
            None => (Vec::new(), 0),
        }
    };

    // SAFETY: Populates the `SysListView32` owned by this thread using valid null-terminated UTF-16 buffers.
    unsafe {
        SendMessageW(state.lv_macros, WM_SETREDRAW, WPARAM(0), LPARAM(0));
        SendMessageW(state.lv_macros, LVM_DELETEALLITEMS, WPARAM(0), LPARAM(0));

        for (idx, (k, v)) in rows.iter().enumerate() {
            let mut key_w = ui_win32::to_wide_null(k);
            let mut item = LVITEMW {
                mask: LVIF_TEXT,
                iItem: idx as i32,
                iSubItem: 0,
                pszText: windows::core::PWSTR(key_w.as_mut_ptr()),
                ..Default::default()
            };
            let inserted = SendMessageW(
                state.lv_macros,
                LVM_INSERTITEMW,
                WPARAM(0),
                LPARAM(&mut item as *mut LVITEMW as isize),
            )
            .0;
            if inserted >= 0 {
                let mut val_w = ui_win32::to_wide_null(v);
                let mut sub = LVITEMW {
                    mask: LVIF_TEXT,
                    iItem: inserted as i32,
                    iSubItem: 1,
                    pszText: windows::core::PWSTR(val_w.as_mut_ptr()),
                    ..Default::default()
                };
                SendMessageW(
                    state.lv_macros,
                    LVM_SETITEMTEXTW,
                    WPARAM(inserted as usize),
                    LPARAM(&mut sub as *mut LVITEMW as isize),
                );
            }
        }

        SendMessageW(state.lv_macros, WM_SETREDRAW, WPARAM(1), LPARAM(0));
        let _ = InvalidateRect(state.lv_macros, None, true);
    }

    state.displayed_rows = rows;
    set_control_text(
        state.lbl_count,
        &format!("Hiển thị {}/{} mục", state.displayed_rows.len(), total),
    );
}

fn selected_macro_index(lv: windows::Win32::Foundation::HWND) -> Option<usize> {
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::UI::Controls::{LVM_GETNEXTITEM, LVNI_SELECTED};
    use windows::Win32::UI::WindowsAndMessaging::SendMessageW;

    // SAFETY: Queries selected item index on the `SysListView32` owned by this thread.
    let idx = unsafe {
        SendMessageW(
            lv,
            LVM_GETNEXTITEM,
            WPARAM(usize::MAX),
            LPARAM(LVNI_SELECTED as isize),
        )
        .0
    };
    if idx >= 0 {
        Some(idx as usize)
    } else {
        None
    }
}

fn handle_macro_add_cmd(state: &mut MacroWindowState) {
    use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;

    let key = get_control_text(state.edt_key);
    let value = get_control_text(state.edt_val);
    if key.trim().is_empty() || value.trim().is_empty() {
        set_macro_status(state, "Vui lòng nhập cả viết tắt và nội dung.", true);
        return;
    }

    let (stored, prev_entry) = {
        let mut g = ENGINE.lock().unwrap_or_else(|e| e.into_inner());
        let Some(s) = g.as_mut() else {
            set_macro_status(state, "Engine chưa sẵn sàng.", true);
            return;
        };
        let prev = find_macro_entry(&s.engine.macro_table, &key);
        match apply_macro_add(&mut s.engine.macro_table, &key, &value) {
            Ok(pair) => {
                s.engine.reset();
                (pair, prev)
            }
            Err(err) => {
                drop(g);
                set_macro_status(state, &err, true);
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
        set_macro_status(state, &err, true);
        return;
    }

    set_control_text(state.edt_key, "");
    set_control_text(state.edt_val, "");
    refresh_macro_list(state);
    set_macro_status(state, &format!("Đã lưu: {}", stored.0), false);
    // SAFETY: Returns focus to `Viết tắt` after saving for rapid entry.
    unsafe {
        let _ = SetFocus(state.edt_key);
    }
}

fn handle_macro_delete_cmd(state: &mut MacroWindowState) {
    let Some(sel) = selected_macro_index(state.lv_macros) else {
        set_macro_status(state, "Vui lòng chọn một mục để xóa.", true);
        return;
    };
    let Some((key, _)) = state.displayed_rows.get(sel).cloned() else {
        return;
    };

    let prev_entry = {
        let mut g = ENGINE.lock().unwrap_or_else(|e| e.into_inner());
        let Some(s) = g.as_mut() else {
            set_macro_status(state, "Engine chưa sẵn sàng.", true);
            return;
        };
        let prev = find_macro_entry(&s.engine.macro_table, &key);
        if !s.engine.macro_table.remove(&key) {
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
        set_macro_status(state, &err, true);
        return;
    }

    refresh_macro_list(state);
    set_macro_status(state, &format!("Đã xóa: {key}"), false);
}

fn post_macro_message(owner_hwnd: isize, msg_id: u32, text: String, is_err: bool) {
    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

    if !is_macro_window_alive(owner_hwnd) {
        return;
    }
    let payload = Box::into_raw(Box::new((text, is_err)));
    // SAFETY: `owner_hwnd` was checked with `IsWindow`; if `PostMessageW` fails, `payload` is freed immediately.
    let res = unsafe {
        PostMessageW(
            HWND(owner_hwnd as *mut std::ffi::c_void),
            msg_id,
            WPARAM(0),
            LPARAM(payload as isize),
        )
    };
    if res.is_err() {
        // SAFETY: `PostMessageW` rejected ownership, so reclaim `payload` here to avoid leaking.
        unsafe {
            drop(Box::from_raw(payload));
        }
    }
}

fn handle_macro_command(
    hwnd: windows::Win32::Foundation::HWND,
    ctrl_id: u16,
    notify: u16,
    state: &mut MacroWindowState,
) {
    use windows::Win32::UI::WindowsAndMessaging::{
        DestroyWindow, EN_CHANGE, EN_KILLFOCUS, EN_SETFOCUS, IDCANCEL, IDOK,
    };

    const BN_CLICKED_CODE: u16 = 0;
    let id = ctrl_id as i32;

    if matches!(id, ID_MACRO_EDT_KEY | ID_MACRO_EDT_VAL | ID_MACRO_EDT_SEARCH) {
        if notify == EN_SETFOCUS as u16 {
            MACRO_EDIT_FOCUSED.store(true, Ordering::Release);
            return;
        }
        if notify == EN_KILLFOCUS as u16 {
            MACRO_EDIT_FOCUSED.store(false, Ordering::Release);
            return;
        }
        if id == ID_MACRO_EDT_SEARCH && notify == EN_CHANGE as u16 {
            refresh_macro_list(state);
            return;
        }
    }

    match id {
        x if (x == IDOK.0 || x == IDCANCEL.0 || x == ID_MACRO_BTN_CLOSE)
            && notify == BN_CLICKED_CODE =>
        {
            if x == IDOK.0 {
                handle_macro_add_cmd(state);
            } else {
                // SAFETY: Closes and destroys the `Gõ tắt` dialog owned by this thread.
                unsafe {
                    let _ = DestroyWindow(hwnd);
                }
            }
        }
        ID_MACRO_BTN_ADD if notify == BN_CLICKED_CODE => handle_macro_add_cmd(state),
        ID_MACRO_BTN_DEL if notify == BN_CLICKED_CODE => handle_macro_delete_cmd(state),
        ID_MACRO_BTN_IMPORT if notify == BN_CLICKED_CODE => {
            handle_macro_import(hwnd.0 as isize);
        }
        ID_MACRO_BTN_EXPORT if notify == BN_CLICKED_CODE => {
            handle_macro_export(hwnd.0 as isize);
        }
        _ => {}
    }
}

unsafe extern "system" fn macro_wnd_proc(
    hwnd: windows::Win32::Foundation::HWND,
    msg: u32,
    wparam: windows::Win32::Foundation::WPARAM,
    lparam: windows::Win32::Foundation::LPARAM,
) -> windows::Win32::Foundation::LRESULT {
    use windows::Win32::Foundation::{COLORREF, HWND, LRESULT};
    use windows::Win32::Graphics::Gdi::{
        COLOR_BTNFACE, COLOR_GRAYTEXT, GetSysColor, GetSysColorBrush, HDC, SetBkMode,
        SetTextColor, TRANSPARENT,
    };
    use windows::Win32::UI::Controls::{NMHDR, NM_DBLCLK};
    use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
    use windows::Win32::UI::WindowsAndMessaging::{
        DefWindowProcW, DestroyWindow, PostQuitMessage, WM_CLOSE, WM_COMMAND, WM_CTLCOLORSTATIC,
        WM_DESTROY, WM_NCDESTROY, WM_NOTIFY,
    };

    match msg {
        WM_COMMAND => {
            let ctrl_id = (wparam.0 & 0xFFFF) as u16;
            let notify = ((wparam.0 >> 16) & 0xFFFF) as u16;
            if let Some(state) = ui_win32::borrow_user_data::<MacroWindowState>(hwnd) {
                handle_macro_command(hwnd, ctrl_id, notify, state);
            }
            LRESULT(0)
        }
        WM_NOTIFY => {
            let hdr = &*(lparam.0 as *const NMHDR);
            if hdr.idFrom == ID_MACRO_LV as usize && hdr.code == NM_DBLCLK {
                if let Some(state) = ui_win32::borrow_user_data::<MacroWindowState>(hwnd) {
                    if let Some(sel) = selected_macro_index(state.lv_macros) {
                        if let Some((k, v)) = state.displayed_rows.get(sel).cloned() {
                            set_control_text(state.edt_key, &k);
                            set_control_text(state.edt_val, &v);
                            let _ = SetFocus(state.edt_val);
                        }
                    }
                }
            }
            LRESULT(0)
        }
        WM_MACRO_STATUS => {
            if lparam.0 != 0 {
                let payload = Box::from_raw(lparam.0 as *mut (String, bool));
                if let Some(state) = ui_win32::borrow_user_data::<MacroWindowState>(hwnd) {
                    set_macro_status(state, &payload.0, payload.1);
                }
            }
            LRESULT(0)
        }
        WM_MACRO_IMPORT_DONE => {
            if lparam.0 != 0 {
                let payload = Box::from_raw(lparam.0 as *mut (String, bool));
                if let Some(state) = ui_win32::borrow_user_data::<MacroWindowState>(hwnd) {
                    set_control_text(state.edt_search, "");
                    refresh_macro_list(state);
                    set_macro_status(state, &payload.0, payload.1);
                }
            }
            LRESULT(0)
        }
        WM_CTLCOLORSTATIC => {
            if let Some(state) = ui_win32::borrow_user_data::<MacroWindowState>(hwnd) {
                let target = HWND(lparam.0 as *mut std::ffi::c_void);
                let hdc = HDC(wparam.0 as *mut std::ffi::c_void);
                if target == state.lbl_hint || target == state.lbl_count {
                    SetBkMode(hdc, TRANSPARENT);
                    SetTextColor(hdc, COLORREF(GetSysColor(COLOR_GRAYTEXT)));
                    return LRESULT(GetSysColorBrush(COLOR_BTNFACE).0 as isize);
                }
                if target == state.lbl_status {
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
            MACRO_EDIT_FOCUSED.store(false, Ordering::Release);
            PostQuitMessage(0);
            LRESULT(0)
        }
        WM_NCDESTROY => {
            MACRO_EDIT_FOCUSED.store(false, Ordering::Release);
            MACRO_HWND.store(0, Ordering::SeqCst);
            let _ = ui_win32::take_user_data::<MacroWindowState>(hwnd);
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn run_macro_window() {
    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::UI::Controls::{
        LVCFMT_LEFT, LVCF_FMT, LVCF_TEXT, LVCF_WIDTH, LVCOLUMNW, LVM_INSERTCOLUMNW,
        LVM_SETEXTENDEDLISTVIEWSTYLE, LVS_EX_FULLROWSELECT, LVS_EX_GRIDLINES, LVS_REPORT,
        LVS_SHOWSELALWAYS, LVS_SINGLESEL, WC_LISTVIEWW,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetFocus, SetFocus, VK_RETURN};
    use windows::Win32::UI::WindowsAndMessaging::{
        BS_GROUPBOX, BS_PUSHBUTTON, CreateWindowExW, DispatchMessageW, ES_AUTOHSCROLL,
        GetMessageW, IsDialogMessageW, MSG, PostMessageW, SW_SHOW, SendMessageW,
        SetForegroundWindow, ShowWindow, TranslateMessage, WINDOW_EX_STYLE, WINDOW_STYLE,
        WS_BORDER, WS_CAPTION, WS_CHILD, WS_EX_CLIENTEDGE, WS_EX_CONTROLPARENT, WS_MINIMIZEBOX,
        WS_SYSMENU, WS_TABSTOP, WS_VISIBLE, WS_VSCROLL, WM_COMMAND, WM_KEYDOWN,
    };
    use windows::core::{PCWSTR, PWSTR, w};

    const SS_CENTERIMAGE: u32 = 0x0200;

    let _com = ui_win32::init_com_apartment();
    ui_win32::init_common_controls();

    let hinstance = ui_win32::module_hinstance();
    let class_name = w!("Phong3BaoTapMacroWin32");
    ui_win32::register_window_class(class_name, Some(macro_wnd_proc), hinstance);

    let dpi = ui_win32::system_dpi();
    let font = UiFont::segoe_ui(dpi, 9, false);
    let small_font = UiFont::segoe_ui(dpi, 8, false);
    let layout = MacroLayout::compute(dpi);

    let style = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
    let ex_style = WINDOW_EX_STYLE(WS_EX_CONTROLPARENT.0);
    let bounds = ui_win32::centered_window_rect(layout.client_w, layout.client_h, style, ex_style);

    let title = ui_win32::to_wide_null("Gõ tắt — Phong 3 Bão Táp");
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

    MACRO_HWND.store(hwnd.0 as isize, Ordering::SeqCst);

    let child_base = WS_CHILD | WS_VISIBLE;
    let grp_style = child_base | WINDOW_STYLE(BS_GROUPBOX as u32);
    let btn_style = child_base | WS_TABSTOP | WINDOW_STYLE(BS_PUSHBUTTON as u32);
    let edt_style = child_base | WS_TABSTOP | WINDOW_STYLE(ES_AUTOHSCROLL as u32);
    let edt_ex = WINDOW_EX_STYLE(WS_EX_CLIENTEDGE.0);
    let lbl_mid = child_base | WINDOW_STYLE(SS_CENTERIMAGE);
    let lv_style = child_base
        | WS_TABSTOP
        | WS_BORDER
        | WS_VSCROLL
        | WINDOW_STYLE(LVS_REPORT | LVS_SINGLESEL | LVS_SHOWSELALWAYS);

    let btn_class = w!("BUTTON");
    let static_class = w!("STATIC");
    let edit_class = w!("EDIT");

    let lbl_hint = ui_win32::create_child(
        hwnd,
        static_class,
        MACRO_HINT_TEXT,
        child_base,
        WINDOW_EX_STYLE::default(),
        layout.lbl_hint,
        0,
        &small_font,
        hinstance,
    );

    ui_win32::create_child(
        hwnd,
        btn_class,
        "Thêm / cập nhật mục gõ tắt",
        grp_style,
        WINDOW_EX_STYLE::default(),
        layout.grp_add,
        0,
        &font,
        hinstance,
    );
    ui_win32::create_child(hwnd, static_class, "Viết tắt:", lbl_mid, WINDOW_EX_STYLE::default(), layout.lbl_key, 0, &font, hinstance);
    let edt_key = ui_win32::create_child(hwnd, edit_class, "", edt_style, edt_ex, layout.edt_key, ID_MACRO_EDT_KEY, &font, hinstance);
    ui_win32::create_child(hwnd, btn_class, "Thêm", btn_style, WINDOW_EX_STYLE::default(), layout.btn_add, ID_MACRO_BTN_ADD, &font, hinstance);
    ui_win32::create_child(hwnd, static_class, "Thay thế:", lbl_mid, WINDOW_EX_STYLE::default(), layout.lbl_val, 0, &font, hinstance);
    let edt_val = ui_win32::create_child(hwnd, edit_class, "", edt_style, edt_ex, layout.edt_val, ID_MACRO_EDT_VAL, &font, hinstance);

    ui_win32::create_child(
        hwnd,
        btn_class,
        "Danh sách gõ tắt",
        grp_style,
        WINDOW_EX_STYLE::default(),
        layout.grp_list,
        0,
        &font,
        hinstance,
    );
    ui_win32::create_child(hwnd, static_class, "Tìm kiếm:", lbl_mid, WINDOW_EX_STYLE::default(), layout.lbl_search, 0, &font, hinstance);
    let edt_search = ui_win32::create_child(hwnd, edit_class, "", edt_style, edt_ex, layout.edt_search, ID_MACRO_EDT_SEARCH, &font, hinstance);
    let lv_macros = ui_win32::create_child(
        hwnd,
        WC_LISTVIEWW,
        "",
        lv_style,
        WINDOW_EX_STYLE::default(),
        layout.lv_macros,
        ID_MACRO_LV,
        &font,
        hinstance,
    );

    let col0_w = ui_win32::scale_px(110, dpi);
    let col1_w = (layout.lv_macros.w - col0_w - ui_win32::scale_px(22, dpi)).max(ui_win32::scale_px(120, dpi));
    let mut col0_txt = ui_win32::to_wide_null("Viết tắt");
    let mut col1_txt = ui_win32::to_wide_null("Nội dung thay thế");
    // SAFETY: Configures extended styles and 2 report columns on `lv_macros` with valid null-terminated UTF-16 headers.
    unsafe {
        let ex_lv = (LVS_EX_FULLROWSELECT | LVS_EX_GRIDLINES) as isize;
        SendMessageW(lv_macros, LVM_SETEXTENDEDLISTVIEWSTYLE, WPARAM(ex_lv as usize), LPARAM(ex_lv));

        let mut c0 = LVCOLUMNW {
            mask: LVCF_FMT | LVCF_WIDTH | LVCF_TEXT,
            fmt: LVCFMT_LEFT,
            cx: col0_w,
            pszText: PWSTR(col0_txt.as_mut_ptr()),
            ..Default::default()
        };
        SendMessageW(lv_macros, LVM_INSERTCOLUMNW, WPARAM(0), LPARAM(&mut c0 as *mut LVCOLUMNW as isize));

        let mut c1 = LVCOLUMNW {
            mask: LVCF_FMT | LVCF_WIDTH | LVCF_TEXT,
            fmt: LVCFMT_LEFT,
            cx: col1_w,
            pszText: PWSTR(col1_txt.as_mut_ptr()),
            ..Default::default()
        };
        SendMessageW(lv_macros, LVM_INSERTCOLUMNW, WPARAM(1), LPARAM(&mut c1 as *mut LVCOLUMNW as isize));
    }

    let lbl_count = ui_win32::create_child(hwnd, static_class, "", lbl_mid, WINDOW_EX_STYLE::default(), layout.lbl_count, 0, &small_font, hinstance);
    ui_win32::create_child(hwnd, btn_class, "Xóa mục chọn", btn_style, WINDOW_EX_STYLE::default(), layout.btn_delete, ID_MACRO_BTN_DEL, &font, hinstance);

    let lbl_status = ui_win32::create_child(hwnd, static_class, "", lbl_mid, WINDOW_EX_STYLE::default(), layout.lbl_status, 0, &small_font, hinstance);

    ui_win32::create_child(hwnd, btn_class, "Nhập EVKey...", btn_style, WINDOW_EX_STYLE::default(), layout.btn_import, ID_MACRO_BTN_IMPORT, &font, hinstance);
    ui_win32::create_child(hwnd, btn_class, "Xuất EVKey...", btn_style, WINDOW_EX_STYLE::default(), layout.btn_export, ID_MACRO_BTN_EXPORT, &font, hinstance);
    ui_win32::create_child(hwnd, btn_class, "Đóng", btn_style, WINDOW_EX_STYLE::default(), layout.btn_close, ID_MACRO_BTN_CLOSE, &font, hinstance);

    let mut state = Box::new(MacroWindowState {
        _font: font,
        _small_font: small_font,
        lbl_hint,
        edt_key,
        edt_val,
        edt_search,
        lv_macros,
        lbl_count,
        lbl_status,
        status_is_err: false,
        displayed_rows: Vec::new(),
    });
    refresh_macro_list(&mut state);
    ui_win32::set_user_data(hwnd, state);

    // SAFETY: Displays, focuses, and pumps messages for the `Gõ tắt` dialog, routing `Enter` on input `EDIT`s to `Thêm`.
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
        let _ = SetFocus(edt_key);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, HWND::default(), 0, 0).as_bool() {
            if msg.message == WM_KEYDOWN && msg.wParam.0 as u16 == VK_RETURN.0 {
                let focused = GetFocus();
                if focused == edt_key || focused == edt_val {
                    let _ = PostMessageW(hwnd, WM_COMMAND, WPARAM(ID_MACRO_BTN_ADD as usize), LPARAM(0));
                    continue;
                }
                if focused == edt_search {
                    continue;
                }
            }
            if IsDialogMessageW(hwnd, &msg).as_bool() {
                continue;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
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

    let filter = ui_win32::to_wide_double_null(&[
        "Tệp EVKey / Văn bản (*.txt)",
        "*.txt",
        "Tất cả tệp (*.*)",
        "*.*",
    ]);
    let title = ui_win32::to_wide_null("Chọn tệp gõ tắt EVKey để nhập");
    let mut file_buf = vec![0u16; 4096];

    // SAFETY: `OPENFILENAMEW` is zero-initialized with `lStructSize` set and null-terminated UTF-16 buffers.
    let mut ofn: OPENFILENAMEW = unsafe { std::mem::zeroed() };
    ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
    ofn.hwndOwner = HWND(owner_hwnd as *mut std::ffi::c_void);
    ofn.lpstrFilter = windows::core::PCWSTR(filter.as_ptr());
    ofn.nFilterIndex = 1;
    ofn.lpstrFile = windows::core::PWSTR(file_buf.as_mut_ptr());
    ofn.nMaxFile = file_buf.len() as u32;
    ofn.lpstrTitle = windows::core::PCWSTR(title.as_ptr());
    ofn.Flags = OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_HIDEREADONLY | OFN_NOCHANGEDIR;

    // SAFETY: Runs modal `GetOpenFileNameW` on a COM STA thread with `OFN_NOCHANGEDIR`.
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

    let filter = ui_win32::to_wide_double_null(&[
        "Tệp EVKey / Văn bản (*.txt)",
        "*.txt",
        "Tất cả tệp (*.*)",
        "*.*",
    ]);
    let title = ui_win32::to_wide_null("Xuất bảng gõ tắt EVKey");
    let def_ext = ui_win32::to_wide_null("txt");
    let mut file_buf = vec![0u16; 4096];
    for (i, u) in "macros.txt".encode_utf16().enumerate() {
        file_buf[i] = u;
    }

    // SAFETY: `OPENFILENAMEW` is zero-initialized with `lStructSize` set and null-terminated UTF-16 buffers.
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

    // SAFETY: Runs modal `GetSaveFileNameW` on a COM STA thread with `OFN_NOCHANGEDIR`.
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
    let msg_w = ui_win32::to_wide_null(&msg);
    let cap_w = ui_win32::to_wide_null("Xác nhận nhập EVKey — Phong 3 Bão Táp");
    // SAFETY: Displays modal confirmation `MessageBoxW` owned by `owner_hwnd`.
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

fn handle_macro_import(owner_hwnd: isize) {
    if MACRO_DIALOG_BUSY.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        let _busy = BusyGuard;
        let _com = ui_win32::init_com_apartment();

        let Some(path) = pick_evkey_open_file(owner_hwnd) else {
            return;
        };
        if !is_macro_window_alive(owner_hwnd) {
            return;
        }

        let bytes = match std::fs::read(&path) {
            Ok(b) => b,
            Err(e) => {
                post_macro_message(owner_hwnd, WM_MACRO_STATUS, format!("Không thể đọc tệp: {e}"), true);
                return;
            }
        };

        let (new_table, stats) = match prepare_evkey_import(&bytes) {
            Ok(res) => res,
            Err(err) => {
                post_macro_message(owner_hwnd, WM_MACRO_STATUS, err, true);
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
            post_macro_message(owner_hwnd, WM_MACRO_STATUS, "Đã hủy nhập bảng gõ tắt.".to_string(), false);
            return;
        }
        if !is_macro_window_alive(owner_hwnd) {
            return;
        }

        if let Err(err) = crate::config::backup_macros_if_exists() {
            post_macro_message(owner_hwnd, WM_MACRO_STATUS, err, true);
            return;
        }

        let prev_table = {
            let mut g = match ENGINE.lock() {
                Ok(g) => g,
                Err(_) => {
                    post_macro_message(owner_hwnd, WM_MACRO_STATUS, "Không thể khóa trạng thái engine.".to_string(), true);
                    return;
                }
            };
            let Some(s) = g.as_mut() else {
                post_macro_message(owner_hwnd, WM_MACRO_STATUS, "Engine chưa sẵn sàng.".to_string(), true);
                return;
            };
            std::mem::replace(&mut s.engine.macro_table, new_table)
        };

        if let Err(err) = crate::config::save_macros() {
            if let Ok(mut g) = ENGINE.lock() {
                if let Some(s) = g.as_mut() {
                    s.engine.macro_table = prev_table;
                }
            }
            post_macro_message(owner_hwnd, WM_MACRO_STATUS, err, true);
            return;
        }

        let summary = format!("Nhập thành công — {}", format_import_summary(&stats));
        post_macro_message(owner_hwnd, WM_MACRO_IMPORT_DONE, summary, false);
    });
}

fn handle_macro_export(owner_hwnd: isize) {
    if MACRO_DIALOG_BUSY.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        let _busy = BusyGuard;
        let _com = ui_win32::init_com_apartment();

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
                    post_macro_message(owner_hwnd, WM_MACRO_STATUS, "Engine chưa sẵn sàng.".to_string(), true);
                    return;
                }
            }
        };

        match std::fs::write(&path, evkey_text.as_bytes()) {
            Ok(()) => post_macro_message(
                owner_hwnd,
                WM_MACRO_STATUS,
                format!("Đã xuất {count} mục gõ tắt ra tệp."),
                false,
            ),
            Err(e) => post_macro_message(
                owner_hwnd,
                WM_MACRO_STATUS,
                format!("Lỗi khi lưu tệp xuất: {e}"),
                true,
            ),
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

#[cfg(test)]
mod tests {
    use super::*;
    use phong_3_bao_tap_engine::macro_table::MacroTable;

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
    fn test_macro_modal_lifetime_guard() {
        assert!(!is_macro_window_alive_with(false, 123, |_| true));
        assert!(!is_macro_window_alive_with(true, 0, |_| true));
        assert!(!is_macro_window_alive_with(true, 123, |_| false));
        assert!(is_macro_window_alive_with(true, 123, |h| h == 123));
    }

    #[test]
    fn test_macro_filter_rows_and_layout() {
        let mut table = MacroTable::new();
        assert!(table.add("bc", "báo cáo"));
        assert!(table.add("đc", "địa chỉ"));
        assert!(table.add("t2", "Thứ hai"));

        assert_eq!(filter_macros(&table, "").len(), 3);
        assert_eq!(filter_macros(&table, "  BC ").len(), 1);
        assert_eq!(filter_macros(&table, "địa").len(), 1);
        assert_eq!(filter_macros(&table, "xyz").len(), 0);

        let layout = MacroLayout::compute(96);
        assert!(layout.client_w > 0 && layout.client_w <= 460);
        assert!(layout.client_h > 0 && layout.client_h <= 460);
        assert!(layout.lbl_hint.y + layout.lbl_hint.h < layout.grp_add.y);
        assert!(layout.grp_add.y + layout.grp_add.h < layout.grp_list.y);
        assert!(layout.grp_list.y + layout.grp_list.h < layout.lbl_status.y);
        assert!(layout.lbl_status.y + layout.lbl_status.h < layout.btn_import.y);
        assert_eq!(layout.btn_import.y, layout.btn_export.y);
        assert_eq!(layout.btn_export.y, layout.btn_close.y);
    }
}
