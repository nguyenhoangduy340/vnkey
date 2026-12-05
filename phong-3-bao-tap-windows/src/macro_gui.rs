//! Cửa sổ quản lý Gõ tắt (native Win32).

use crate::ui_win32::{self, RectPx, UiFont, VerticalStack};
use crate::ENGINE;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};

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

struct MacroFocusResetGuard;
impl Drop for MacroFocusResetGuard {
    fn drop(&mut self) {
        MACRO_EDIT_FOCUSED.store(false, Ordering::Release);
    }
}

pub fn open_macro_window() {
    ui_win32::spawn_singleton_window(&MACRO_OPEN, &MACRO_HWND, "macro-gui", run_macro_window);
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

fn is_macro_window_alive(owner_hwnd: isize) -> bool {
    ui_win32::is_window_alive(&MACRO_OPEN, owner_hwnd)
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

fn set_macro_status(state: &mut MacroWindowState, msg: &str, is_err: bool) {
    ui_win32::set_status_text(state.lbl_status, &mut state.status_is_err, msg, is_err);
}

fn refresh_macro_list(state: &mut MacroWindowState) {
    let query = ui_win32::get_window_text(state.edt_search);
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

    ui_win32::populate_listview_2col(state.lv_macros, &rows, false);
    state.displayed_rows = rows;
    ui_win32::set_window_text(
        state.lbl_count,
        &format!("Hiển thị {}/{} mục", state.displayed_rows.len(), total),
    );
}

fn handle_macro_add_cmd(state: &mut MacroWindowState) {
    use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;

    let key = ui_win32::get_window_text(state.edt_key);
    let value = ui_win32::get_window_text(state.edt_val);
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

    ui_win32::set_window_text(state.edt_key, "");
    ui_win32::set_window_text(state.edt_val, "");
    refresh_macro_list(state);
    set_macro_status(state, &format!("Đã lưu: {}", stored.0), false);
    // SAFETY: Returns focus to `Viết tắt` after saving for rapid entry.
    unsafe {
        let _ = SetFocus(state.edt_key);
    }
}

fn handle_macro_delete_cmd(state: &mut MacroWindowState) {
    let Some(sel) = ui_win32::listview_selected_index(state.lv_macros) else {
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
    ui_win32::post_app_payload(&MACRO_OPEN, owner_hwnd, msg_id, (text, is_err));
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
    use windows::Win32::Foundation::{HWND, LRESULT};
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
            if lparam.0 != 0 {
                let hdr = &*(lparam.0 as *const NMHDR);
                if hdr.idFrom == ID_MACRO_LV as usize && hdr.code == NM_DBLCLK {
                    if let Some(state) = ui_win32::borrow_user_data::<MacroWindowState>(hwnd) {
                        if let Some(sel) = ui_win32::listview_selected_index(state.lv_macros) {
                            if let Some((k, v)) = state.displayed_rows.get(sel).cloned() {
                                ui_win32::set_window_text(state.edt_key, &k);
                                ui_win32::set_window_text(state.edt_val, &v);
                                let _ = SetFocus(state.edt_val);
                            }
                        }
                    }
                }
            }
            LRESULT(0)
        }
        WM_MACRO_STATUS => {
            if let Some(payload) = ui_win32::take_app_payload::<(String, bool)>(lparam) {
                if let Some(state) = ui_win32::borrow_user_data::<MacroWindowState>(hwnd) {
                    set_macro_status(state, &payload.0, payload.1);
                }
            }
            LRESULT(0)
        }
        WM_MACRO_IMPORT_DONE => {
            if let Some(payload) = ui_win32::take_app_payload::<(String, bool)>(lparam) {
                if let Some(state) = ui_win32::borrow_user_data::<MacroWindowState>(hwnd) {
                    ui_win32::set_window_text(state.edt_search, "");
                    refresh_macro_list(state);
                    set_macro_status(state, &payload.0, payload.1);
                }
            }
            LRESULT(0)
        }
        WM_CTLCOLORSTATIC => {
            if let Some(state) = ui_win32::borrow_user_data::<MacroWindowState>(hwnd) {
                let target = HWND(lparam.0 as *mut std::ffi::c_void);
                if target == state.lbl_hint || target == state.lbl_count {
                    return ui_win32::paint_gray_static_text(wparam);
                }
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
        LVS_REPORT, LVS_SHOWSELALWAYS, LVS_SINGLESEL, WC_LISTVIEWW,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetFocus, SetFocus, VK_RETURN};
    use windows::Win32::UI::WindowsAndMessaging::{
        BS_GROUPBOX, BS_PUSHBUTTON, CreateWindowExW, DispatchMessageW, ES_AUTOHSCROLL,
        GetMessageW, IsDialogMessageW, MSG, PostMessageW, SW_SHOW, SetForegroundWindow,
        ShowWindow, TranslateMessage, WINDOW_EX_STYLE, WINDOW_STYLE, WS_BORDER, WS_CAPTION,
        WS_CHILD, WS_EX_CLIENTEDGE, WS_EX_CONTROLPARENT, WS_MINIMIZEBOX, WS_SYSMENU, WS_TABSTOP,
        WS_VISIBLE, WS_VSCROLL, WM_COMMAND, WM_KEYDOWN,
    };
    use windows::core::{PCWSTR, w};

    const SS_CENTERIMAGE: u32 = 0x0200;

    let _focus_guard = MacroFocusResetGuard;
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
    ui_win32::init_listview_2col(lv_macros, "Viết tắt", col0_w, "Nội dung thay thế", col1_w);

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
