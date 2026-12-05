//! Shared native Win32 UI helpers (Common Controls v6, DPI, fonts, vertical stack layout).

use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::Once;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CreateFontW, DeleteObject, GetDC, GetDeviceCaps, ReleaseDC, CLEARTYPE_QUALITY,
    CLIP_DEFAULT_PRECIS, COLOR_BTNFACE, DEFAULT_CHARSET, DEFAULT_PITCH, FF_DONTCARE, FW_BOLD,
    FW_NORMAL, HBRUSH, HFONT, LOGPIXELSY, OUT_DEFAULT_PRECIS,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::{
    InitCommonControlsEx, ICC_LISTVIEW_CLASSES, ICC_STANDARD_CLASSES, INITCOMMONCONTROLSEX,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AdjustWindowRectEx, CreateWindowExW, GetMessageW, GetSystemMetrics, GetWindowLongPtrW,
    GetWindowTextLengthW, GetWindowTextW, IsDialogMessageW, IsIconic, IsWindow, LoadCursorW,
    LoadIconW, RegisterClassW, SendMessageW, SetForegroundWindow, SetWindowLongPtrW,
    SetWindowTextW, ShowWindow, TranslateMessage, DispatchMessageW, CS_HREDRAW, CS_VREDRAW,
    GWLP_USERDATA, IDC_ARROW, MSG, SM_CXSCREEN, SM_CYSCREEN, SW_RESTORE, WINDOW_EX_STYLE,
    WINDOW_STYLE, WM_SETFONT, WNDCLASSW, WNDPROC,
};

static COMCTL_INIT: Once = Once::new();

/// Initialize Windows Common Controls v6 (`ICC_STANDARD_CLASSES | ICC_LISTVIEW_CLASSES`) once.
pub fn init_common_controls() {
    COMCTL_INIT.call_once(|| {
        let icc = INITCOMMONCONTROLSEX {
            dwSize: std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_STANDARD_CLASSES | ICC_LISTVIEW_CLASSES,
        };
        // SAFETY: `icc` is a valid, properly sized `INITCOMMONCONTROLSEX` struct.
        unsafe {
            let _ = InitCommonControlsEx(&icc);
        }
    });
}

/// RAII guard releasing the COM STA apartment on thread exit.
pub struct ComAptGuard;

impl Drop for ComAptGuard {
    fn drop(&mut self) {
        // SAFETY: Paired with a successful `CoInitializeEx` on the same thread.
        unsafe {
            #[link(name = "ole32")]
            extern "system" {
                fn CoUninitialize();
            }
            CoUninitialize();
        }
    }
}

/// Initialize COM STA on the current thread and return an RAII cleanup guard.
pub fn init_com_apartment() -> Option<ComAptGuard> {
    // SAFETY: `COINIT_APARTMENTTHREADED` (`0x2`) initializes STA for the current UI thread.
    unsafe {
        #[link(name = "ole32")]
        extern "system" {
            fn CoInitializeEx(pvreserved: *const std::ffi::c_void, dwcoinit: u32) -> i32;
        }
        let hr = CoInitializeEx(std::ptr::null(), 0x2);
        if hr >= 0 {
            Some(ComAptGuard)
        } else {
            None
        }
    }
}

/// Encode a UTF-8 string as a null-terminated UTF-16 `Vec<u16>`.
pub fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Encode a slice of filter strings into a double-null-terminated UTF-16 buffer.
pub fn to_wide_double_null(items: &[&str]) -> Vec<u16> {
    let mut out = Vec::new();
    for item in items {
        out.extend(item.encode_utf16());
        out.push(0);
    }
    out.push(0);
    out
}

/// Query the current system vertical DPI (falls back to 96).
pub fn system_dpi() -> u32 {
    // SAFETY: `GetDC(HWND::default())` obtains the screen DC and is paired with `ReleaseDC`.
    unsafe {
        let hdc = GetDC(HWND::default());
        if hdc.is_invalid() {
            return 96;
        }
        let dpi = GetDeviceCaps(hdc, LOGPIXELSY);
        let _ = ReleaseDC(HWND::default(), hdc);
        if dpi > 0 { dpi as u32 } else { 96 }
    }
}

/// Scale a 96-DPI pixel count to `dpi` with half-up rounding.
pub fn scale_px(px: i32, dpi: u32) -> i32 {
    if dpi == 0 || dpi == 96 {
        px
    } else if px >= 0 {
        (px * dpi as i32 + 48) / 96
    } else {
        (px * dpi as i32 - 48) / 96
    }
}

/// Compact rectangle in client/window coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RectPx {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

/// Top-to-bottom vertical stack builder that computes tight box bounds without wasted space.
#[derive(Debug, Clone)]
pub struct VerticalStack {
    x: i32,
    w: i32,
    margin_bottom: i32,
    gap: i32,
    y: i32,
    has_items: bool,
}

impl VerticalStack {
    pub fn new(total_w: i32, margin: i32, gap: i32) -> Self {
        Self {
            x: margin,
            w: (total_w - margin * 2).max(0),
            margin_bottom: margin,
            gap,
            y: margin,
            has_items: false,
        }
    }

    fn inner(x: i32, y: i32, w: i32, margin_bottom: i32, gap: i32) -> Self {
        Self {
            x,
            w: w.max(0),
            margin_bottom,
            gap,
            y,
            has_items: false,
        }
    }

    /// Append a full-width row of height `h` and return its bounds.
    pub fn add_row(&mut self, h: i32) -> RectPx {
        let y = if self.has_items { self.y + self.gap } else { self.y };
        self.y = y + h;
        self.has_items = true;
        RectPx {
            x: self.x,
            y,
            w: self.w,
            h,
        }
    }

    /// Append a `GROUPBOX` whose height wraps tightly around the controls laid out by `build`.
    pub fn add_group<F>(&mut self, title_pad: i32, pad: i32, inner_gap: i32, build: F) -> RectPx
    where
        F: FnOnce(&mut VerticalStack),
    {
        let start_y = if self.has_items { self.y + self.gap } else { self.y };
        let mut inner = VerticalStack::inner(
            self.x + pad,
            start_y + title_pad,
            self.w - pad * 2,
            pad,
            inner_gap,
        );
        build(&mut inner);
        let group_h = if inner.has_items {
            (inner.y - start_y) + pad
        } else {
            title_pad + pad
        };
        self.y = start_y + group_h;
        self.has_items = true;
        RectPx {
            x: self.x,
            y: start_y,
            w: self.w,
            h: group_h,
        }
    }

    /// Total client height required to enclose all stacked items with `margin_bottom`.
    pub fn total_height(&self) -> i32 {
        self.y + self.margin_bottom
    }

    /// Split a row horizontally into `[left, right]` with `gap` between them.
    #[allow(dead_code)]
    pub fn split_row(rect: RectPx, left_w: i32, gap: i32) -> (RectPx, RectPx) {
        let lw = left_w.clamp(0, rect.w);
        let rx = rect.x + lw + gap;
        let rw = (rect.w - lw - gap).max(0);
        (
            RectPx { x: rect.x, y: rect.y, w: lw, h: rect.h },
            RectPx { x: rx, y: rect.y, w: rw, h: rect.h },
        )
    }
}

/// RAII wrapper for a Win32 `HFONT`.
pub struct UiFont(HFONT);

impl UiFont {
    /// Create a ClearType Segoe UI font scaled for `dpi`.
    pub fn segoe_ui(dpi: u32, pt: i32, bold: bool) -> Self {
        let height = -((pt * dpi.max(96) as i32 + 36) / 72);
        let weight = if bold { FW_BOLD.0 } else { FW_NORMAL.0 } as i32;
        // SAFETY: `CreateFontW` takes a static wide string literal `"Segoe UI"` and valid constants.
        let font = unsafe {
            CreateFontW(
                height,
                0,
                0,
                0,
                weight,
                0,
                0,
                0,
                DEFAULT_CHARSET.0 as u32,
                OUT_DEFAULT_PRECIS.0 as u32,
                CLIP_DEFAULT_PRECIS.0 as u32,
                CLEARTYPE_QUALITY.0 as u32,
                (FF_DONTCARE.0 | DEFAULT_PITCH.0) as u32,
                w!("Segoe UI"),
            )
        };
        Self(font)
    }

    pub fn handle(&self) -> HFONT {
        self.0
    }

    pub fn wparam(&self) -> WPARAM {
        WPARAM(self.0 .0 as usize)
    }
}

impl Drop for UiFont {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            // SAFETY: `self.0` was created by `CreateFontW` and is owned exclusively by `UiFont`.
            unsafe {
                let _ = DeleteObject(self.0);
            }
        }
    }
}

/// Testable helper for focusing an already-open `HWND` tracked by `raw_hwnd`.
pub fn focus_existing_window_with<F>(raw_hwnd: &AtomicIsize, is_valid_and_focus: F) -> bool
where
    F: FnOnce(HWND) -> bool,
{
    let raw = raw_hwnd.load(Ordering::SeqCst);
    if raw == 0 {
        return false;
    }
    let hwnd = HWND(raw as *mut std::ffi::c_void);
    if is_valid_and_focus(hwnd) {
        true
    } else {
        let _ = raw_hwnd.compare_exchange(raw, 0, Ordering::SeqCst, Ordering::SeqCst);
        false
    }
}

/// If `raw_hwnd` refers to a live Win32 window, restore (if minimized) and foreground it.
#[allow(dead_code)]
pub fn focus_existing_window(raw_hwnd: &AtomicIsize) -> bool {
    focus_existing_window_with(raw_hwnd, |hwnd| {
        // SAFETY: `IsWindow`, `IsIconic`, `ShowWindow`, and `SetForegroundWindow` tolerate any `HWND`.
        unsafe {
            if !IsWindow(hwnd).as_bool() {
                return false;
            }
            if IsIconic(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_RESTORE);
            }
            let _ = SetForegroundWindow(hwnd);
            true
        }
    })
}

/// Current module `HINSTANCE`.
#[allow(dead_code)]
pub fn module_hinstance() -> HINSTANCE {
    // SAFETY: `GetModuleHandleW(None)` returns the current executable's module handle.
    unsafe { GetModuleHandleW(None).unwrap_or_default().into() }
}

/// Register a standard dialog-style Win32 window class (safe if already registered).
#[allow(dead_code)]
pub fn register_window_class(class_name: PCWSTR, wnd_proc: WNDPROC, hinstance: HINSTANCE) {
    // SAFETY: Registers a static class name with standard arrow cursor, resource icon #1, and `COLOR_BTNFACE`.
    unsafe {
        let icon = LoadIconW(
            hinstance,
            PCWSTR(std::ptr::without_provenance::<u16>(1)),
        )
        .unwrap_or_default();
        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: wnd_proc,
            hInstance: hinstance,
            hIcon: icon,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hbrBackground: HBRUSH((COLOR_BTNFACE.0 + 1) as *mut std::ffi::c_void),
            lpszClassName: class_name,
            ..Default::default()
        };
        let _ = RegisterClassW(&wc);
    }
}

/// Compute outer window bounds centered on screen for an exact `client_w x client_h` client area.
#[allow(dead_code)]
pub fn centered_window_rect(
    client_w: i32,
    client_h: i32,
    style: WINDOW_STYLE,
    ex_style: WINDOW_EX_STYLE,
) -> RectPx {
    let mut rc = RECT {
        left: 0,
        top: 0,
        right: client_w,
        bottom: client_h,
    };
    // SAFETY: `AdjustWindowRectEx` updates `rc` in place; `GetSystemMetrics` queries screen dimensions.
    unsafe {
        let _ = AdjustWindowRectEx(&mut rc, style, false, ex_style);
        let win_w = rc.right - rc.left;
        let win_h = rc.bottom - rc.top;
        let sx = GetSystemMetrics(SM_CXSCREEN);
        let sy = GetSystemMetrics(SM_CYSCREEN);
        RectPx {
            x: ((sx - win_w) / 2).max(0),
            y: ((sy - win_h) / 2).max(0),
            w: win_w,
            h: win_h,
        }
    }
}

/// Create a native child control and apply `font`.
#[allow(dead_code)]
#[allow(clippy::too_many_arguments)]
pub fn create_child(
    parent: HWND,
    class_name: PCWSTR,
    text: &str,
    style: WINDOW_STYLE,
    ex_style: WINDOW_EX_STYLE,
    rect: RectPx,
    id: i32,
    font: &UiFont,
    hinstance: HINSTANCE,
) -> HWND {
    let wide = to_wide_null(text);
    // SAFETY: `parent` is a valid parent `HWND`, `wide` is null-terminated, and `id` is cast to `HMENU` child ID.
    unsafe {
        let child = CreateWindowExW(
            ex_style,
            class_name,
            PCWSTR(wide.as_ptr()),
            style,
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            parent,
            windows::Win32::UI::WindowsAndMessaging::HMENU(id as isize as *mut std::ffi::c_void),
            hinstance,
            None,
        )
        .unwrap_or_default();
        if !child.is_invalid() && !font.handle().is_invalid() {
            SendMessageW(child, WM_SETFONT, font.wparam(), LPARAM(1));
        }
        child
    }
}

/// Store a heap-allocated state `Box<T>` into `GWLP_USERDATA`.
#[allow(dead_code)]
pub fn set_user_data<T>(hwnd: HWND, state: Box<T>) {
    let ptr = Box::into_raw(state) as isize;
    // SAFETY: `hwnd` is a valid window owned by this module; `take_user_data` reclaims `ptr` on `WM_NCDESTROY`.
    unsafe {
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, ptr);
    }
}

/// Borrow `&mut T` from `GWLP_USERDATA` during window procedure handling.
///
/// # Safety
/// Must only be called on the UI thread owning `hwnd` before `WM_NCDESTROY` reclaims the pointer,
/// and `T` must match the type originally passed to [`set_user_data`].
#[allow(dead_code)]
pub unsafe fn borrow_user_data<'a, T>(hwnd: HWND) -> Option<&'a mut T> {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut T;
    if ptr.is_null() {
        None
    } else {
        Some(&mut *ptr)
    }
}

/// Reclaim and drop `Box<T>` from `GWLP_USERDATA` (typically in `WM_NCDESTROY`).
///
/// # Safety
/// Must only be called once for a `GWLP_USERDATA` pointer created by [`set_user_data::<T>`].
#[allow(dead_code)]
pub unsafe fn take_user_data<T>(hwnd: HWND) -> Option<Box<T>> {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut T;
    if ptr.is_null() {
        None
    } else {
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
        Some(Box::from_raw(ptr))
    }
}

/// Read UTF-8 text from a Win32 control `HWND`.
#[allow(dead_code)]
pub fn get_window_text(hwnd: HWND) -> String {
    // SAFETY: `hwnd` is a valid control `HWND` owned by the calling thread.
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

/// Set UTF-8 text on a Win32 control `HWND`.
#[allow(dead_code)]
pub fn set_window_text(hwnd: HWND, text: &str) {
    let wide = to_wide_null(text);
    // SAFETY: `hwnd` is a valid control `HWND` and `wide` is null-terminated UTF-16.
    unsafe {
        let _ = SetWindowTextW(hwnd, PCWSTR(wide.as_ptr()));
    }
}

/// Run a standard Win32 message loop for `hwnd`.
#[allow(dead_code)]
pub fn run_message_loop(hwnd: HWND, use_is_dialog_msg: bool) {
    // SAFETY: Standard Win32 `GetMessageW` loop on the thread that created `hwnd`.
    unsafe {
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, HWND::default(), 0, 0).as_bool() {
            if use_is_dialog_msg && IsDialogMessageW(hwnd, &msg).as_bool() {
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

    #[test]
    fn test_to_wide_null_and_double_null() {
        assert_eq!(to_wide_null("AB"), vec![b'A' as u16, b'B' as u16, 0]);
        assert_eq!(to_wide_null(""), vec![0]);

        let dn = to_wide_double_null(&["Text", "*.txt"]);
        assert_eq!(
            dn,
            vec![
                b'T' as u16, b'e' as u16, b'x' as u16, b't' as u16, 0,
                b'*' as u16, b'.' as u16, b't' as u16, b'x' as u16, b't' as u16, 0,
                0,
            ]
        );
    }

    #[test]
    fn test_scale_px_rounding() {
        assert_eq!(scale_px(10, 96), 10);
        assert_eq!(scale_px(10, 144), 15);
        assert_eq!(scale_px(10, 192), 20);
        assert_eq!(scale_px(10, 0), 10);
        assert_eq!(scale_px(-10, 144), -15);
    }

    #[test]
    fn test_vertical_stack_compact_geometry() {
        let mut stack = VerticalStack::new(300, 10, 8);
        let mut row1 = RectPx { x: 0, y: 0, w: 0, h: 0 };
        let mut row2 = RectPx { x: 0, y: 0, w: 0, h: 0 };

        let grp = stack.add_group(18, 8, 6, |inner| {
            row1 = inner.add_row(24);
            row2 = inner.add_row(24);
        });
        assert_eq!(grp, RectPx { x: 10, y: 10, w: 280, h: 80 }); // 18 + 24 + 6 + 24 + 8
        assert_eq!(row1, RectPx { x: 18, y: 28, w: 264, h: 24 });
        assert_eq!(row2, RectPx { x: 18, y: 58, w: 264, h: 24 });

        let btn = stack.add_row(28);
        assert_eq!(btn, RectPx { x: 10, y: 98, w: 280, h: 28 }); // 10 + 80 + 8 = 98
        assert_eq!(stack.total_height(), 136); // 98 + 28 + 10

        let (left, right) = VerticalStack::split_row(btn, 136, 8);
        assert_eq!(left, RectPx { x: 10, y: 98, w: 136, h: 28 });
        assert_eq!(right, RectPx { x: 154, y: 98, w: 136, h: 28 });
    }

    #[test]
    fn test_focus_existing_window_with_valid_and_stale() {
        let slot = AtomicIsize::new(0);
        assert!(!focus_existing_window_with(&slot, |_| true));

        slot.store(42, Ordering::SeqCst);
        assert!(!focus_existing_window_with(&slot, |_| false));
        assert_eq!(slot.load(Ordering::SeqCst), 0);

        slot.store(77, Ordering::SeqCst);
        assert!(focus_existing_window_with(&slot, |h| h.0 as isize == 77));
        assert_eq!(slot.load(Ordering::SeqCst), 77);
    }

    #[test]
    fn test_common_controls_com_and_font_raii() {
        init_common_controls();
        let dpi = system_dpi();
        assert!(dpi >= 96);
        let font = UiFont::segoe_ui(dpi, 9, false);
        assert!(!font.handle().is_invalid());
        assert_ne!(font.wparam().0, 0);
        let _com = init_com_apartment();
    }
}
