//! Bảng mã theo ứng dụng (native Win32 + foreground detection).
//! Logic portable nằm trong `phong_3_bao_tap_engine::app_charset`.

use crate::ui_win32::{self, RectPx, UiFont, VerticalStack};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};

// Re-export từ engine để các module khác không cần đổi import path
pub use phong_3_bao_tap_engine::app_charset::{
    APP_CHARSETS, CS_NAMES, cs_name, from_json, get_current_app_charset, to_json,
};

use phong_3_bao_tap_engine::app_charset::CS_IDS;
use windows::Win32::Foundation::*;
use windows::Win32::UI::Controls::{LVS_REPORT, LVS_SHOWSELALWAYS, LVS_SINGLESEL, WC_LISTVIEWW};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetFocus, SetFocus, VK_DELETE, VK_RETURN};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

/// Cập nhật charset override khi chuyển app (gọi từ hook khi foreground thay đổi).
pub fn update_app_charset() {
    let exe = crate::blacklist::get_foreground_exe_cached().map(|e| e.to_ascii_lowercase());
    phong_3_bao_tap_engine::app_charset::update_app_charset_for(exe.as_deref());
}

// ── Logic thuần cho danh sách & vòng đời ──────────────────────────────────

fn normalize_app_exe(raw: &str) -> Option<String> {
    let trimmed = raw.trim().to_ascii_lowercase();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    }
}

fn sorted_app_charset_rows(map: &HashMap<String, i32>) -> Vec<(String, i32, &'static str)> {
    let mut entries: Vec<_> = map.iter().map(|(exe, &cs)| (exe.clone(), cs)).collect();
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    entries
        .into_iter()
        .map(|(exe, cs)| (exe, cs, cs_name(cs)))
        .collect()
}

fn upsert_app_charset_entry(
    map: &mut HashMap<String, i32>,
    raw_exe: &str,
    cs_id: i32,
) -> Option<String> {
    let exe = normalize_app_exe(raw_exe)?;
    map.insert(exe.clone(), cs_id);
    Some(exe)
}

fn remove_app_charset_by_index(
    map: &mut HashMap<String, i32>,
    idx: usize,
) -> Option<(String, i32)> {
    let mut keys: Vec<String> = map.keys().cloned().collect();
    keys.sort();
    let key = keys.get(idx)?.clone();
    map.remove(&key).map(|cs| (key, cs))
}

static AC_OPEN: AtomicBool = AtomicBool::new(false);
static AC_HWND: AtomicIsize = AtomicIsize::new(0);
static AC_PICK_BUSY: AtomicBool = AtomicBool::new(false);

pub fn open_app_charset_window() {
    ui_win32::spawn_singleton_window(&AC_OPEN, &AC_HWND, "appcs", run_app_charset);
}

#[derive(Debug, Clone, Copy)]
struct AppCharsetLayout {
    client_w: i32,
    client_h: i32,
    grp_list: RectPx,
    lv_apps: RectPx,
    grp_add: RectPx,
    lbl_exe: RectPx,
    edt_exe: RectPx,
    btn_pick: RectPx,
    lbl_cs: RectPx,
    cb_charset: RectPx,
    btn_add: RectPx,
    btn_remove: RectPx,
    btn_close: RectPx,
    lbl_status: RectPx,
}

impl AppCharsetLayout {
    fn compute(dpi: u32) -> Self {
        let s = |px| ui_win32::scale_px(px, dpi);
        let client_w = s(376);
        let margin = s(8);
        let gap = s(6);
        let title_pad = s(16);
        let pad = s(7);
        let small_gap = s(4);

        let mut stack = VerticalStack::new(client_w, margin, gap);

        let mut lv_apps = RectPx { x: 0, y: 0, w: 0, h: 0 };
        let grp_list = stack.add_group(title_pad, pad, small_gap, |inner| {
            lv_apps = inner.add_row(s(146));
        });

        let mut lbl_exe = RectPx { x: 0, y: 0, w: 0, h: 0 };
        let mut edt_exe = RectPx { x: 0, y: 0, w: 0, h: 0 };
        let mut btn_pick = RectPx { x: 0, y: 0, w: 0, h: 0 };
        let mut lbl_cs = RectPx { x: 0, y: 0, w: 0, h: 0 };
        let mut cb_charset = RectPx { x: 0, y: 0, w: 0, h: 0 };
        let mut btn_add = RectPx { x: 0, y: 0, w: 0, h: 0 };

        let label_w = s(64);
        let right_btn_w = s(88);
        let grp_add = stack.add_group(title_pad, pad, s(5), |inner| {
            let row1 = inner.add_row(s(22));
            let r1;
            (lbl_exe, r1) = VerticalStack::split_row(row1, label_w, small_gap);
            let mid_w = (r1.w - right_btn_w - gap).max(s(80));
            (edt_exe, btn_pick) = VerticalStack::split_row(r1, mid_w, gap);

            let row2 = inner.add_row(s(22));
            let r2;
            (lbl_cs, r2) = VerticalStack::split_row(row2, label_w, small_gap);
            (cb_charset, btn_add) = VerticalStack::split_row(r2, mid_w, gap);
        });

        let act_row = stack.add_row(s(25));
        let rem_w = s(108);
        let close_w = s(76);
        let (btn_remove, rest_act) = VerticalStack::split_row(act_row, rem_w, gap);
        let (_, btn_close) =
            VerticalStack::split_row(rest_act, (rest_act.w - close_w - gap).max(0), gap);

        let lbl_status = stack.add_row(s(16));

        Self {
            client_w,
            client_h: stack.total_height(),
            grp_list,
            lv_apps,
            grp_add,
            lbl_exe,
            edt_exe,
            btn_pick,
            lbl_cs,
            cb_charset,
            btn_add,
            btn_remove,
            btn_close,
            lbl_status,
        }
    }
}

const ID_AC_LV: i32 = 601;
const ID_AC_EDT_EXE: i32 = 602;
const ID_AC_BTN_PICK: i32 = 603;
const ID_AC_CB_CHARSET: i32 = 604;
const ID_AC_BTN_ADD: i32 = 605;
const ID_AC_BTN_REMOVE: i32 = 606;
const ID_AC_BTN_CLOSE: i32 = 607;

const WM_AC_PICK_RESULT: u32 = WM_APP + 1;

struct AppCharsetPickResult {
    exe: Option<String>,
    msg: String,
    is_err: bool,
}

struct AppCharsetWindowState {
    _font: UiFont,
    _small_font: UiFont,
    lv_apps: HWND,
    edt_exe: HWND,
    cb_charset: HWND,
    lbl_status: HWND,
    status_is_err: bool,
}

fn set_ac_status(state: &mut AppCharsetWindowState, msg: &str, is_err: bool) {
    ui_win32::set_status_text(state.lbl_status, &mut state.status_is_err, msg, is_err);
}

fn refresh_app_charset_list(lv_apps: HWND) {
    let rows: Vec<(String, String)> = {
        let map = APP_CHARSETS.lock().unwrap_or_else(|e| e.into_inner());
        sorted_app_charset_rows(&map)
            .into_iter()
            .map(|(exe, _cs, name)| (exe, name.to_string()))
            .collect()
    };
    ui_win32::populate_listview_2col(lv_apps, &rows, false);
}

fn start_cursor_pick(owner_hwnd: isize, state: &mut AppCharsetWindowState) {
    ui_win32::start_cursor_exe_pick(
        &AC_PICK_BUSY,
        &AC_OPEN,
        owner_hwnd,
        WM_AC_PICK_RESULT,
        ui_win32::StatusTarget {
            lbl: state.lbl_status,
            is_err: &mut state.status_is_err,
        },
        "Đang chờ 1.5s — di chuột tới cửa sổ ứng dụng...",
        |exe| match exe {
            Some(name) => match normalize_app_exe(&name) {
                Some(lower) => AppCharsetPickResult {
                    msg: format!("Đã chọn: {lower}"),
                    exe: Some(lower),
                    is_err: false,
                },
                None => AppCharsetPickResult {
                    exe: None,
                    msg: "Không tìm thấy ứng dụng".to_string(),
                    is_err: true,
                },
            },
            None => AppCharsetPickResult {
                exe: None,
                msg: "Không tìm thấy ứng dụng".to_string(),
                is_err: true,
            },
        },
    );
}

fn handle_ac_add(state: &mut AppCharsetWindowState) {
    let raw = ui_win32::get_window_text(state.edt_exe);
    // SAFETY: Queries active selection index from `cb_charset` owned by this thread.
    let sel = unsafe { SendMessageW(state.cb_charset, CB_GETCURSEL, WPARAM(0), LPARAM(0)).0 };
    let cs_id = if sel >= 0 {
        CS_IDS.get(sel as usize).copied().unwrap_or(0)
    } else {
        0
    };

    let added = {
        let mut map = APP_CHARSETS.lock().unwrap_or_else(|e| e.into_inner());
        upsert_app_charset_entry(&mut map, &raw, cs_id)
    };
    let Some(exe) = added else {
        set_ac_status(state, "Vui lòng nhập tên file .exe.", true);
        return;
    };
    crate::config::save();
    ui_win32::set_window_text(state.edt_exe, "");
    refresh_app_charset_list(state.lv_apps);
    set_ac_status(state, &format!("Đã lưu: {exe} ({})", cs_name(cs_id)), false);
}

fn handle_ac_remove(state: &mut AppCharsetWindowState) {
    let Some(idx) = ui_win32::listview_selected_index(state.lv_apps) else {
        set_ac_status(state, "Vui lòng chọn một ứng dụng để xóa.", true);
        return;
    };
    let removed = {
        let mut map = APP_CHARSETS.lock().unwrap_or_else(|e| e.into_inner());
        remove_app_charset_by_index(&mut map, idx)
    };
    if let Some((exe, _)) = removed {
        crate::config::save();
        refresh_app_charset_list(state.lv_apps);
        set_ac_status(state, &format!("Đã xóa: {exe}"), false);
    }
}

fn handle_app_charset_command(
    hwnd: HWND,
    ctrl_id: u16,
    notify: u16,
    state: &mut AppCharsetWindowState,
) {
    const BN_CLICKED_CODE: u16 = 0;
    if notify != BN_CLICKED_CODE {
        return;
    }
    match ctrl_id as i32 {
        ID_AC_BTN_ADD => handle_ac_add(state),
        x if x == IDCANCEL.0 || x == ID_AC_BTN_CLOSE => {
            // SAFETY: Destroys the `Bảng mã theo app` dialog owned by this thread.
            unsafe {
                let _ = DestroyWindow(hwnd);
            }
        }
        ID_AC_BTN_PICK => start_cursor_pick(hwnd.0 as isize, state),
        ID_AC_BTN_REMOVE => handle_ac_remove(state),
        _ => {}
    }
}

unsafe extern "system" fn app_charset_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_COMMAND => {
            let ctrl_id = (wparam.0 & 0xFFFF) as u16;
            let notify = ((wparam.0 >> 16) & 0xFFFF) as u16;
            if let Some(state) = ui_win32::borrow_user_data::<AppCharsetWindowState>(hwnd) {
                handle_app_charset_command(hwnd, ctrl_id, notify, state);
            }
            LRESULT(0)
        }
        WM_AC_PICK_RESULT => {
            if let Some(payload) = ui_win32::take_app_payload::<AppCharsetPickResult>(lparam) {
                if let Some(state) = ui_win32::borrow_user_data::<AppCharsetWindowState>(hwnd) {
                    if let Some(exe) = &payload.exe {
                        ui_win32::set_window_text(state.edt_exe, exe);
                    }
                    set_ac_status(state, &payload.msg, payload.is_err);
                }
            }
            LRESULT(0)
        }
        WM_CTLCOLORSTATIC => {
            if let Some(state) = ui_win32::borrow_user_data::<AppCharsetWindowState>(hwnd) {
                if let Some(res) = ui_win32::handle_ctlcolor_status(
                    wparam,
                    lparam,
                    state.lbl_status,
                    state.status_is_err,
                ) {
                    return res;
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
            ui_win32::drain_app_payloads::<AppCharsetPickResult>(hwnd, WM_AC_PICK_RESULT);
            AC_HWND.store(0, Ordering::SeqCst);
            let _ = ui_win32::take_user_data::<AppCharsetWindowState>(hwnd);
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn run_app_charset() {
    const SS_CENTERIMAGE: u32 = 0x0200;

    let _com = ui_win32::init_com_apartment();
    ui_win32::init_common_controls();

    let hinstance = ui_win32::module_hinstance();
    let class_name = w!("Phong3BaoTapAppCharsetWin32");
    ui_win32::register_window_class(class_name, Some(app_charset_wnd_proc), hinstance);

    let dpi = ui_win32::system_dpi();
    let font = UiFont::segoe_ui(dpi, 9, false);
    let small_font = UiFont::segoe_ui(dpi, 8, false);
    let layout = AppCharsetLayout::compute(dpi);

    let style = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
    let ex_style = WINDOW_EX_STYLE(WS_EX_CONTROLPARENT.0);
    let bounds = ui_win32::centered_window_rect(layout.client_w, layout.client_h, style, ex_style);

    let title = ui_win32::to_wide_null("Bảng mã theo ứng dụng — Phong 3 Bão Táp");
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

    AC_HWND.store(hwnd.0 as isize, Ordering::SeqCst);

    let child_base = WS_CHILD | WS_VISIBLE;
    let grp_style = child_base | WINDOW_STYLE(BS_GROUPBOX as u32);
    let btn_style = child_base | WS_TABSTOP | WINDOW_STYLE(BS_PUSHBUTTON as u32);
    let edt_style = child_base | WS_TABSTOP | WINDOW_STYLE(ES_AUTOHSCROLL as u32);
    let edt_ex = WINDOW_EX_STYLE(WS_EX_CLIENTEDGE.0);
    let cb_style = child_base | WS_TABSTOP | WS_VSCROLL | WINDOW_STYLE(CBS_DROPDOWNLIST as u32);
    let lbl_mid = child_base | WINDOW_STYLE(SS_CENTERIMAGE);
    let lv_style = child_base
        | WS_TABSTOP
        | WS_BORDER
        | WS_VSCROLL
        | WINDOW_STYLE(LVS_REPORT | LVS_SINGLESEL | LVS_SHOWSELALWAYS);

    let btn_class = w!("BUTTON");
    let static_class = w!("STATIC");
    let edit_class = w!("EDIT");
    let combo_class = w!("COMBOBOX");

    ui_win32::create_child(hwnd, btn_class, "Danh sách", grp_style, WINDOW_EX_STYLE::default(), layout.grp_list, 0, &font, hinstance);
    let lv_apps = ui_win32::create_child(hwnd, WC_LISTVIEWW, "", lv_style, WINDOW_EX_STYLE::default(), layout.lv_apps, ID_AC_LV, &font, hinstance);

    let col0_w = ui_win32::scale_px(176, dpi);
    let col1_w = (layout.lv_apps.w - col0_w - ui_win32::scale_px(22, dpi)).max(ui_win32::scale_px(110, dpi));
    ui_win32::init_listview_2col(lv_apps, "Ứng dụng", col0_w, "Bảng mã", col1_w);

    ui_win32::create_child(hwnd, btn_class, "Thêm ứng dụng", grp_style, WINDOW_EX_STYLE::default(), layout.grp_add, 0, &font, hinstance);
    ui_win32::create_child(hwnd, static_class, "Ứng dụng:", lbl_mid, WINDOW_EX_STYLE::default(), layout.lbl_exe, 0, &font, hinstance);
    let edt_exe = ui_win32::create_child(hwnd, edit_class, "", edt_style, edt_ex, layout.edt_exe, ID_AC_EDT_EXE, &font, hinstance);
    ui_win32::create_child(hwnd, btn_class, "Chọn (1.5s)", btn_style, WINDOW_EX_STYLE::default(), layout.btn_pick, ID_AC_BTN_PICK, &font, hinstance);

    ui_win32::create_child(hwnd, static_class, "Bảng mã:", lbl_mid, WINDOW_EX_STYLE::default(), layout.lbl_cs, 0, &font, hinstance);
    let cb_charset = ui_win32::create_child(
        hwnd,
        combo_class,
        "",
        cb_style,
        WINDOW_EX_STYLE::default(),
        RectPx { h: ui_win32::scale_px(180, dpi), ..layout.cb_charset },
        ID_AC_CB_CHARSET,
        &font,
        hinstance,
    );
    ui_win32::populate_combo(cb_charset, CS_NAMES, 0);
    ui_win32::create_child(hwnd, btn_class, "Thêm", btn_style, WINDOW_EX_STYLE::default(), layout.btn_add, ID_AC_BTN_ADD, &font, hinstance);

    ui_win32::create_child(hwnd, btn_class, "Xóa mục chọn", btn_style, WINDOW_EX_STYLE::default(), layout.btn_remove, ID_AC_BTN_REMOVE, &font, hinstance);
    ui_win32::create_child(hwnd, btn_class, "Đóng", btn_style, WINDOW_EX_STYLE::default(), layout.btn_close, ID_AC_BTN_CLOSE, &font, hinstance);
    let lbl_status = ui_win32::create_child(hwnd, static_class, "", lbl_mid, WINDOW_EX_STYLE::default(), layout.lbl_status, 0, &small_font, hinstance);

    refresh_app_charset_list(lv_apps);
    ui_win32::set_user_data(
        hwnd,
        Box::new(AppCharsetWindowState {
            _font: font,
            _small_font: small_font,
            lv_apps,
            edt_exe,
            cb_charset,
            lbl_status,
            status_is_err: false,
        }),
    );

    // SAFETY: Shows, focuses, and pumps messages for `Bảng mã theo app`, routing `Enter` in `edt_exe` to `Thêm`.
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
        let _ = SetFocus(edt_exe);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, HWND::default(), 0, 0).as_bool() {
            if msg.message == WM_KEYDOWN {
                let vk = msg.wParam.0 as u16;
                let focused = GetFocus();
                if vk == VK_RETURN.0 && focused == edt_exe {
                    let _ = PostMessageW(hwnd, WM_COMMAND, WPARAM(ID_AC_BTN_ADD as usize), LPARAM(0));
                    continue;
                }
                if vk == VK_DELETE.0 && focused == lv_apps {
                    let _ = PostMessageW(hwnd, WM_COMMAND, WPARAM(ID_AC_BTN_REMOVE as usize), LPARAM(0));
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_sorted_rows_upsert_and_index_removal() {
        let mut map = HashMap::new();
        assert_eq!(upsert_app_charset_entry(&mut map, "   ", 0), None);
        assert_eq!(
            upsert_app_charset_entry(&mut map, "  WinWord.EXE ", 40),
            Some("winword.exe".to_string())
        );
        assert_eq!(
            upsert_app_charset_entry(&mut map, "code.exe", 0),
            Some("code.exe".to_string())
        );

        let rows = sorted_app_charset_rows(&map);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].0, "code.exe");
        assert_eq!(rows[0].1, 0);
        assert_eq!(rows[1].0, "winword.exe");
        assert_eq!(rows[1].1, 40);

        let removed = remove_app_charset_by_index(&mut map, 0);
        assert_eq!(removed, Some(("code.exe".to_string(), 0)));
        assert_eq!(map.len(), 1);
        assert_eq!(remove_app_charset_by_index(&mut map, 5), None);
    }

    #[test]
    fn test_window_alive_guard_and_layout() {
        assert!(!ui_win32::is_window_alive_with(false, 123, |_| true));
        assert!(!ui_win32::is_window_alive_with(true, 0, |_| true));
        assert!(!ui_win32::is_window_alive_with(true, 123, |_| false));
        assert!(ui_win32::is_window_alive_with(true, 123, |h| h == 123));

        let layout = AppCharsetLayout::compute(96);
        assert!(layout.client_w > 0 && layout.client_w <= 420);
        assert!(layout.client_h > 0 && layout.client_h <= 380);
        assert!(layout.grp_list.y + layout.grp_list.h < layout.grp_add.y);
        assert!(layout.grp_add.y + layout.grp_add.h < layout.btn_remove.y);
        assert_eq!(layout.btn_remove.y, layout.btn_close.y);
        assert!(layout.btn_remove.y + layout.btn_remove.h < layout.lbl_status.y);
    }
}
