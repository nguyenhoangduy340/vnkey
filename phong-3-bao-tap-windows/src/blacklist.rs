//! Cửa sổ loại trừ ứng dụng — tao + wry.

use crate::webview::{self, UiEvent};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex, TryLockError};

use windows::Win32::Foundation::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::PWSTR;

pub static BLACKLIST: LazyLock<Mutex<Vec<String>>> =
    LazyLock::new(|| Mutex::new(Vec::new()));

static BL_OPEN: AtomicBool = AtomicBool::new(false);
static CACHE_GEN: AtomicU64 = AtomicU64::new(0);
static FG_CACHE: LazyLock<Mutex<ForegroundCache>> =
    LazyLock::new(|| Mutex::new(ForegroundCache::default()));

struct OwnedHandle(HANDLE);

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }
}

fn try_lock_mutex<T>(mutex: &Mutex<T>) -> Option<std::sync::MutexGuard<'_, T>> {
    match mutex.try_lock() {
        Ok(guard) => Some(guard),
        Err(TryLockError::Poisoned(e)) => Some(e.into_inner()),
        Err(TryLockError::WouldBlock) => None,
    }
}

fn check_exe_in_blacklist(exe: Option<&str>) -> Option<bool> {
    let Some(exe_name) = exe else {
        return Some(false);
    };
    let list = try_lock_mutex(&BLACKLIST)?;
    Some(list.iter().any(|b| b.eq_ignore_ascii_case(exe_name)))
}

fn resolve_for_hwnd<F, G>(
    hwnd: isize,
    resolve_exe: F,
    try_check: G,
) -> Option<(Option<String>, bool)>
where
    F: FnOnce(isize) -> Option<String>,
    G: FnOnce(Option<&str>) -> Option<bool>,
{
    if hwnd == 0 {
        return Some((None, false));
    }
    let exe = resolve_exe(hwnd);
    let blacklisted = try_check(exe.as_deref())?;
    Some((exe, blacklisted))
}

#[derive(Default)]
struct ForegroundCache {
    valid: bool,
    gen: u64,
    hwnd: isize,
    exe: Option<String>,
    is_blacklisted: bool,
}

impl ForegroundCache {
    fn is_hit(&self, hwnd: isize, gen: u64) -> bool {
        self.valid && self.gen == gen && self.hwnd == hwnd
    }

    fn cached_blacklisted(&self, hwnd: isize, gen: u64) -> Option<bool> {
        self.is_hit(hwnd, gen).then_some(self.is_blacklisted)
    }

    fn store(&mut self, hwnd: isize, gen: u64, exe: Option<String>, is_blacklisted: bool) {
        self.valid = true;
        self.gen = gen;
        self.hwnd = hwnd;
        self.exe = exe;
        self.is_blacklisted = is_blacklisted;
    }

    #[cfg(test)]
    fn is_hwnd_blacklisted<F, G>(
        &mut self,
        hwnd: isize,
        gen: u64,
        resolve_exe: F,
        try_check: G,
    ) -> bool
    where
        F: FnOnce(isize) -> Option<String>,
        G: FnOnce(Option<&str>) -> Option<bool>,
    {
        if let Some(hit) = self.cached_blacklisted(hwnd, gen) {
            return hit;
        }
        let Some((exe, blacklisted)) = resolve_for_hwnd(hwnd, resolve_exe, try_check) else {
            return false;
        };
        self.store(hwnd, gen, exe, blacklisted);
        blacklisted
    }

    fn invalidate(&mut self) {
        self.valid = false;
    }
}

pub fn invalidate_cache() {
    CACHE_GEN.fetch_add(1, Ordering::Release);
    if let Some(mut cache) = try_lock_mutex(&FG_CACHE) {
        cache.invalidate();
    }
}

pub fn is_foreground_blacklisted() -> bool {
    let hwnd = unsafe { GetForegroundWindow() }.0 as isize;
    let cur_gen = CACHE_GEN.load(Ordering::Acquire);
    if let Some(cache) = try_lock_mutex(&FG_CACHE) {
        if let Some(hit) = cache.cached_blacklisted(hwnd, cur_gen) {
            return hit;
        }
    }
    let Some((exe, blacklisted)) = resolve_for_hwnd(
        hwnd,
        |h| exe_from_hwnd(HWND(h as _)),
        check_exe_in_blacklist,
    ) else {
        return false;
    };
    if CACHE_GEN.load(Ordering::Acquire) == cur_gen {
        if let Some(mut cache) = try_lock_mutex(&FG_CACHE) {
            cache.store(hwnd, cur_gen, exe, blacklisted);
        }
    }
    blacklisted
}

fn exe_from_hwnd(hwnd: HWND) -> Option<String> {
    if hwnd.0.is_null() {
        return None;
    }
    unsafe {
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == 0 {
            return None;
        }
        let process = OwnedHandle(
            OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?,
        );
        let mut buf = [0u16; 512];
        let mut len = buf.len() as u32;
        QueryFullProcessImageNameW(
            process.0,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        )
        .ok()?;
        let path = String::from_utf16_lossy(&buf[..len as usize]);
        path.rsplit('\\').next().map(|s| s.to_string())
    }
}

pub fn get_foreground_exe_cached() -> Option<String> {
    let hwnd = unsafe { GetForegroundWindow() }.0 as isize;
    let cur_gen = CACHE_GEN.load(Ordering::Acquire);
    if let Some(cache) = try_lock_mutex(&FG_CACHE) {
        if cache.is_hit(hwnd, cur_gen) {
            return cache.exe.clone();
        }
    }
    let exe = exe_from_hwnd(HWND(hwnd as _));
    if let Some(blacklisted) = check_exe_in_blacklist(exe.as_deref()) {
        if CACHE_GEN.load(Ordering::Acquire) == cur_gen {
            if let Some(mut cache) = try_lock_mutex(&FG_CACHE) {
                cache.store(hwnd, cur_gen, exe.clone(), blacklisted);
            }
        }
    }
    exe
}

pub fn get_exe_under_cursor() -> Option<String> {
    unsafe {
        let mut pt = POINT::default();
        GetCursorPos(&mut pt).ok()?;
        let hwnd = WindowFromPoint(pt);
        exe_from_hwnd(hwnd)
    }
}

fn add_to_blacklist(name: &str) {
    {
        let mut list = BLACKLIST.lock().unwrap_or_else(|e| e.into_inner());
        if !list.iter().any(|b| b.eq_ignore_ascii_case(name)) {
            list.push(name.to_string());
        }
    }
    invalidate_cache();
}

fn remove_from_blacklist(idx: usize) {
    {
        let mut list = BLACKLIST.lock().unwrap_or_else(|e| e.into_inner());
        if idx < list.len() {
            list.remove(idx);
        }
    }
    invalidate_cache();
}

// ── Cửa sổ WebView ──────────────────────────────────────────────────────

pub fn open_blacklist_window() {
    if BL_OPEN.swap(true, Ordering::SeqCst) { return; }
    std::thread::spawn(|| {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(run_blacklist));
        if let Err(e) = r { eprintln!("[blacklist] panic: {e:?}"); }
        BL_OPEN.store(false, Ordering::Relaxed);
    });
}

fn list_json() -> String {
    let list = BLACKLIST.lock().unwrap_or_else(|e| e.into_inner());
    webview::json_for_script(&*list)
}

fn build_html() -> String {
    let body = r##"
<div class="container" style="height:100vh;display:flex;flex-direction:column">
  <div style="display:flex;align-items:center;gap:8px;margin-bottom:2px">
    <div style="width:28px;height:28px;background:var(--danger);border-radius:6px;display:flex;align-items:center;justify-content:center">
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="4.93" y1="4.93" x2="19.07" y2="19.07"/></svg>
    </div>
    <div style="font-weight:600;font-size:14px">Loại trừ ứng dụng</div>
  </div>

  <div class="group" style="flex:1;display:flex;flex-direction:column;min-height:0">
    <div class="group-title">Danh sách</div>
    <div class="list-box" id="listbox" style="flex:1;max-height:none;overflow-y:auto"></div>
  </div>

  <div style="display:flex;gap:8px;align-items:center">
    <input type="text" id="inp" placeholder="Tên file .exe (vd: notepad.exe)" style="flex:1"
           onkeydown="if(event.key==='Enter')addApp()">
    <button onclick="addApp()" style="min-width:60px">Thêm</button>
  </div>

  <div style="display:flex;gap:8px">
    <button class="full" onclick="cmd({cmd:'pick'})" style="gap:6px">
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="3"/><circle cx="12" cy="12" r="8"/><line x1="12" y1="2" x2="12" y2="4"/><line x1="12" y1="20" x2="12" y2="22"/><line x1="2" y1="12" x2="4" y2="12"/><line x1="20" y1="12" x2="22" y2="12"/></svg> Chọn bằng chuột
    </button>
    <button class="full danger" onclick="removeSelected()">Xóa mục chọn</button>
    <button onclick="cmd({cmd:'close'})">Đóng</button>
  </div>

  <div id="status" class="status"></div>
</div>
"##;

    let script = format!(r#"
var selected = -1;
function esc(s) {{ return String(s).replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;'); }}
function renderList(items) {{
    var box = document.getElementById('listbox');
    if (!items.length) {{ box.innerHTML = '<div class="empty">Chưa có ứng dụng nào</div>'; return; }}
    box.innerHTML = items.map(function(name, i) {{
        return '<div class="item'+(i===selected?' selected':'')+'" onclick="selectItem('+i+')">'+esc(name)+'</div>';
    }}).join('');
}}
function selectItem(i) {{ selected = (selected === i ? -1 : i); renderList(currentList); }}
var currentList = {init};
renderList(currentList);
function addApp() {{
    var inp = document.getElementById('inp');
    var name = inp.value.trim();
    if (!name) return;
    inp.value = ''; cmd({{cmd:'add', name:name}});
}}
function removeSelected() {{
    if (selected < 0) return; cmd({{cmd:'remove', idx:selected}});
    selected = -1;
}}
function updateList(items) {{ currentList = items; renderList(items); }}
function setStatus(msg) {{ document.getElementById('status').textContent = msg; }}
"#, init = list_json());

    webview::html(body, &script)
}

fn handle_ipc(body: &str, proxy: tao::event_loop::EventLoopProxy<UiEvent>) {
    let msg: serde_json::Value = match serde_json::from_str(body) {
        Ok(v) => v, Err(_) => return,
    };
    let cmd = msg["cmd"].as_str().unwrap_or("");
    match cmd {
        "add" => {
            let name = msg["name"].as_str().unwrap_or("").trim().to_lowercase();
            if name.is_empty() { return; }
            add_to_blacklist(&name);
            crate::config::save();
            let _ = proxy.send_event(UiEvent::Eval(format!("updateList({})", list_json())));
        }
        "remove" => {
            let idx = msg["idx"].as_i64().unwrap_or(-1);
            if idx >= 0 {
                remove_from_blacklist(idx as usize);
            }
            crate::config::save();
            let _ = proxy.send_event(UiEvent::Eval(format!("updateList({})", list_json())));
        }
        "pick" => {
            let proxy2 = proxy.clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(1500));
                let exe = get_exe_under_cursor();
                match exe {
                    Some(name) => {
                        let lower = name.to_lowercase();
                        add_to_blacklist(&lower);
                        crate::config::save();
                        let status_json = webview::json_for_script(&format!("Đã thêm: {lower}"));
                        let _ = proxy2.send_event(UiEvent::Eval(format!(
                            "updateList({});setStatus({status_json})", list_json())));
                    }
                    None => {
                        let _ = proxy2.send_event(UiEvent::Eval(
                            "setStatus('Không tìm thấy ứng dụng')".into()));
                    }
                }
            });
        }
        "close" => { let _ = proxy.send_event(UiEvent::Close); }
        _ => {}
    }
}

fn run_blacklist() {
    let html = build_html();
    webview::run_webview("Loại trừ ứng dụng – Phong 3 Bão Táp", 420.0, 440.0, &html, handle_ipc);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_foreground_cache_hit_hwnd_zero_contention_and_invalidation() {
        let mut cache = ForegroundCache::default();
        let mut resolve_calls = 0usize;
        let mut list_calls = 0usize;
        let mut list = vec!["notepad.exe".to_string()];

        // 1. First query with HWND(0) must NOT hit uninitialized valid=false cache even though hwnd==0
        let first_zero = cache.is_hwnd_blacklisted(
            0,
            0,
            |_| {
                resolve_calls += 1;
                None
            },
            |_| {
                list_calls += 1;
                Some(false)
            },
        );
        assert!(!first_zero);
        assert_eq!(resolve_calls, 0);
        assert!(cache.valid);
        assert_eq!(cache.hwnd, 0);

        // 2. Second query with HWND(0) hits cache (no list check needed)
        let prev_list_calls = list_calls;
        let second_zero = cache.is_hwnd_blacklisted(
            0,
            0,
            |_| {
                resolve_calls += 1;
                None
            },
            |_| {
                list_calls += 1;
                Some(false)
            },
        );
        assert!(!second_zero);
        assert_eq!(resolve_calls, 0);
        assert_eq!(list_calls, prev_list_calls);

        // 3. Switch to HWND(0x100) for notepad.exe -> resolves once, matches blacklist
        let hit_bl = cache.is_hwnd_blacklisted(
            0x100,
            0,
            |_| {
                resolve_calls += 1;
                Some("Notepad.exe".into())
            },
            |exe| {
                list_calls += 1;
                Some(exe.is_some_and(|e| list.iter().any(|b| b.eq_ignore_ascii_case(e))))
            },
        );
        assert!(hit_bl);
        assert_eq!(resolve_calls, 1);

        // 4. Steady-state keystrokes on same HWND(0x100) -> 0 resolve calls, 0 list calls
        let list_calls_before_steady = list_calls;
        for _ in 0..5 {
            let still_bl = cache.is_hwnd_blacklisted(
                0x100,
                0,
                |_| {
                    resolve_calls += 1;
                    Some("Notepad.exe".into())
                },
                |_| {
                    list_calls += 1;
                    Some(false)
                },
            );
            assert!(still_bl);
        }
        assert_eq!(resolve_calls, 1);
        assert_eq!(list_calls, list_calls_before_steady);

        // 5. Blacklist edit invalidates cache via invalidate() / generation bump
        list.clear();
        cache.invalidate();
        let after_inv = cache.is_hwnd_blacklisted(
            0x100,
            1,
            |_| {
                resolve_calls += 1;
                Some("Notepad.exe".into())
            },
            |exe| {
                list_calls += 1;
                Some(exe.is_some_and(|e| list.iter().any(|b| b.eq_ignore_ascii_case(e))))
            },
        );
        assert!(!after_inv);
        assert_eq!(resolve_calls, 2);

        // 6. Contention (try_lock returns None) on new HWND must return false WITHOUT caching valid=true for that HWND
        list.push("calc.exe".into());
        let contended = cache.is_hwnd_blacklisted(
            0x200,
            1,
            |_| {
                resolve_calls += 1;
                Some("calc.exe".into())
            },
            |_| None,
        );
        assert!(!contended);
        assert_eq!(resolve_calls, 3);
        assert_ne!(cache.hwnd, 0x200);

        // Next keystroke after contention resolves again and caches true
        let uncontended = cache.is_hwnd_blacklisted(
            0x200,
            1,
            |_| {
                resolve_calls += 1;
                Some("calc.exe".into())
            },
            |exe| Some(exe.is_some_and(|e| list.iter().any(|b| b.eq_ignore_ascii_case(e)))),
        );
        assert!(uncontended);
        assert_eq!(resolve_calls, 4);
    }
}
