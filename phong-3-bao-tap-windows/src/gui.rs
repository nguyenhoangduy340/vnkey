//! Cửa sổ cấu hình (native Win32).

use crate::ui_win32::{self, RectPx, UiFont, VerticalStack};
use crate::ENGINE;
use phong_3_bao_tap_engine::charset::{CS_NAMES, cs_index, cs_value};
use phong_3_bao_tap_engine::input::IM_NAMES;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Standard-user UIPI boundary notice displayed in Config.
pub const UIPI_NOTICE: &str =
    "Quyền người dùng thường (cửa sổ quyền Admin gõ tiếng Anh theo cơ chế bảo mật Windows UIPI)";

static GUI_OPEN: AtomicBool = AtomicBool::new(false);
static CONFIG_HWND: AtomicIsize = AtomicIsize::new(0);

pub fn open_config_window() {
    ui_win32::spawn_singleton_window(&GUI_OPEN, &CONFIG_HWND, "gui", run_config);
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

struct ConfigViewState {
    im: i32,
    cs: i32,
    spell: bool,
    free: bool,
    modern: bool,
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
    chk_options: [RectPx; 5],
    grp_tools: RectPx,
    btn_tools: [RectPx; 3],
    lbl_uipi: RectPx,
    btn_close: RectPx,
    btn_exit: RectPx,
}

impl ConfigLayout {
    fn compute(dpi: u32) -> Self {
        let s = |px| ui_win32::scale_px(px, dpi);
        let client_w = s(316);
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

        let mut chk_options = [RectPx { x: 0, y: 0, w: 0, h: 0 }; 5];
        let grp_options = stack.add_group(title_pad, pad, chk_gap, |inner| {
            for slot in &mut chk_options {
                *slot = inner.add_row(chk_h);
            }
        });

        let mut btn_tools = [RectPx { x: 0, y: 0, w: 0, h: 0 }; 3];
        let mut lbl_uipi = RectPx { x: 0, y: 0, w: 0, h: 0 };
        let grp_tools = stack.add_group(title_pad, pad, inner_gap, |inner| {
            let r1 = inner.add_row(tool_h);
            let btn_w = (r1.w - inner_gap * 2) / 3;
            let last_w = r1.w - (btn_w + inner_gap) * 2;
            btn_tools[0] = RectPx { x: r1.x, y: r1.y, w: btn_w, h: r1.h };
            btn_tools[1] = RectPx { x: r1.x + btn_w + inner_gap, y: r1.y, w: btn_w, h: r1.h };
            btn_tools[2] = RectPx { x: r1.x + (btn_w + inner_gap) * 2, y: r1.y, w: last_w, h: r1.h };
            lbl_uipi = inner.add_row(s(40));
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
const ID_CHK_MACRO: i32 = 106;
const ID_CHK_AUTOSTART: i32 = 107;
const ID_BTN_BLACKLIST: i32 = 108;
const ID_BTN_HOTKEY: i32 = 109;
const ID_BTN_MACRO: i32 = 110;
const ID_BTN_CLOSE: i32 = 111;
const ID_BTN_EXIT: i32 = 112;

struct ConfigWindowState {
    _font: UiFont,
    _small_font: UiFont,
    lbl_uipi: windows::Win32::Foundation::HWND,
}

fn load_config_view_state() -> ConfigViewState {
    let (im, cs, spell, free, modern, macro_en) = {
        let g = ENGINE.lock().unwrap_or_else(|e| e.into_inner());
        match g.as_ref() {
            Some(s) => (
                s.input_method,
                s.output_charset,
                s.spell_check,
                s.free_marking,
                s.modern_style,
                s.macro_enabled,
            ),
            None => (1, 1, true, true, true, false),
        }
    };
    ConfigViewState {
        im,
        cs,
        spell,
        free,
        modern,
        macro_en,
        auto_start: is_auto_start_enabled(),
    }
}

fn handle_config_command(
    hwnd: windows::Win32::Foundation::HWND,
    ctrl_id: u16,
    notify: u16,
    ctrl_hwnd: windows::Win32::Foundation::HWND,
) {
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
                        ID_CHK_MACRO => s.macro_enabled = checked,
                        _ => {}
                    }
                    s.sync_options();
                }
            }
            crate::config::save();
        }
        ID_BTN_BLACKLIST if notify == BN_CLICKED_CODE => crate::blacklist::open_blacklist_window(),
        ID_BTN_HOTKEY if notify == BN_CLICKED_CODE => crate::hotkey::open_hotkey_window(),
        ID_BTN_MACRO if notify == BN_CLICKED_CODE => crate::macro_gui::open_macro_window(),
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
                if HWND(lparam.0 as *mut std::ffi::c_void) == state.lbl_uipi {
                    return ui_win32::paint_gray_static_text(wparam);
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
    use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
    use windows::Win32::UI::WindowsAndMessaging::{
        BM_SETCHECK, BS_AUTOCHECKBOX, BS_DEFPUSHBUTTON, BS_GROUPBOX, BS_PUSHBUTTON,
        CBS_DROPDOWNLIST, CreateWindowExW, SW_SHOW, SendMessageW, SetForegroundWindow, ShowWindow,
        WINDOW_EX_STYLE, WINDOW_STYLE, WS_CAPTION, WS_CHILD, WS_EX_CONTROLPARENT, WS_MINIMIZEBOX,
        WS_SYSMENU, WS_TABSTOP, WS_VISIBLE, WS_VSCROLL,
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
    ui_win32::populate_combo(cb_cs, CS_NAMES, cs_sel);

    ui_win32::create_child(hwnd, static_class, "Kiểu gõ:", lbl_mid_style, WINDOW_EX_STYLE::default(), layout.lbl_im, 0, &font, hinstance);
    let cb_im_rect = RectPx {
        h: ui_win32::scale_px(140, dpi),
        ..layout.cb_im
    };
    let cb_im = ui_win32::create_child(hwnd, combo_class, "", cb_style, WINDOW_EX_STYLE::default(), cb_im_rect, ID_CB_IM, &font, hinstance);
    ui_win32::populate_combo(cb_im, IM_NAMES, im_sel);

    // Group 2: Tùy chọn
    ui_win32::create_child(hwnd, btn_class, "Tùy chọn", grp_style, WINDOW_EX_STYLE::default(), layout.grp_options, 0, &font, hinstance);
    let opt_defs = [
        (ID_CHK_SPELL, "Kiểm tra chính tả", cfg.spell),
        (ID_CHK_FREE, "Bỏ dấu tự do", cfg.free),
        (ID_CHK_MODERN, "Kiểu mới (oà, uý)", cfg.modern),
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
        (ID_BTN_HOTKEY, "Gán phím"),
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

    // SAFETY: Displays, focuses, and moves keyboard focus to `cb_cs` before entering the message pump.
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
        let _ = SetFocus(cb_cs);
    }
    ui_win32::run_message_loop(hwnd, true);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gui_charset_and_im_mapping_matches_engine() {
        use phong_3_bao_tap_engine::charset::{CS_IDS, CS_NAMES};
        use phong_3_bao_tap_engine::input::IM_NAMES;

        assert_eq!(CS_IDS.len(), 12);
        assert_eq!(CS_NAMES.len(), 12);
        assert_eq!(IM_NAMES, ["Telex", "Simple Telex", "VNI"]);

        for (idx, (&id, &name)) in CS_IDS.iter().zip(CS_NAMES.iter()).enumerate() {
            assert_eq!(cs_value(idx), id, "index {idx} ({name}) mapped to wrong charset id");
            assert_eq!(cs_index(id), idx, "charset id {id} ({name}) mapped to wrong dropdown index");
            let (sel_cs, sel_im) = config_combo_selections(&ConfigViewState {
                im: 1,
                cs: id,
                spell: true,
                free: true,
                modern: true,
                macro_en: false,
                auto_start: false,
            });
            assert_eq!(sel_cs, idx, "wrong combo selection for {name}");
            assert_eq!(sel_im, 1);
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
        use windows::Win32::Foundation::{HWND, RECT};
        use windows::Win32::Graphics::Gdi::{
            DrawTextW, DT_CALCRECT, DT_WORDBREAK, GetDC, ReleaseDC, SelectObject,
        };

        let layout = ConfigLayout::compute(96);
        assert!(layout.client_w >= 316 && layout.client_w <= 340, "expected widened compact width, got {}", layout.client_w);
        assert!(layout.client_h > 0 && layout.client_h <= 420, "expected compact height, got {}", layout.client_h);
        assert!(layout.lbl_uipi.h >= 40, "UIPI label height {} too short for wrapped text", layout.lbl_uipi.h);

        // Measure actual wrapped height of the full UIPI notice using Segoe UI 8pt at 96 DPI.
        let small_font = UiFont::segoe_ui(96, 8, false);
        let notice = format!("v{VERSION} — {UIPI_NOTICE}");
        let mut wide = ui_win32::to_wide_null(&notice);
        let mut rc = RECT {
            left: 0,
            top: 0,
            right: layout.lbl_uipi.w,
            bottom: 0,
        };
        // SAFETY: Measures wrapped text height against the screen DC using a valid `HFONT`.
        let measured_h = unsafe {
            let hdc = GetDC(HWND::default());
            let prev = SelectObject(hdc, small_font.handle());
            let text_len = wide.len() - 1;
            let h = DrawTextW(hdc, &mut wide[..text_len], &mut rc, DT_CALCRECT | DT_WORDBREAK);
            let _ = SelectObject(hdc, prev);
            let _ = ReleaseDC(HWND::default(), hdc);
            h
        };
        assert!(
            layout.lbl_uipi.h >= measured_h,
            "lbl_uipi.h ({}) < measured wrapped height ({measured_h}) at width {}",
            layout.lbl_uipi.h,
            layout.lbl_uipi.w
        );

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
        // Three tool buttons sit on one horizontal row without overlap and fit their labels
        assert_eq!(layout.btn_tools.len(), 3);
        for pair in layout.btn_tools.windows(2) {
            assert_eq!(pair[0].y, pair[1].y);
            assert!(pair[0].x + pair[0].w < pair[1].x);
        }
        let body_font = UiFont::segoe_ui(96, 9, false);
        for (rect, label) in layout.btn_tools.iter().zip(["Loại trừ", "Gán phím", "Gõ tắt..."]) {
            let mut btn_wide = ui_win32::to_wide_null(label);
            let mut btn_rc = RECT::default();
            // SAFETY: Measures single-line button text width using a valid `HFONT`.
            let text_w = unsafe {
                let hdc = GetDC(HWND::default());
                let prev = SelectObject(hdc, body_font.handle());
                let len = btn_wide.len() - 1;
                let _ = DrawTextW(hdc, &mut btn_wide[..len], &mut btn_rc, DT_CALCRECT);
                let _ = SelectObject(hdc, prev);
                let _ = ReleaseDC(HWND::default(), hdc);
                btn_rc.right - btn_rc.left
            };
            assert!(
                rect.w >= text_w + 12,
                "button {label:?} width ({}) too narrow for text ({text_w})",
                rect.w
            );
        }
    }
}
