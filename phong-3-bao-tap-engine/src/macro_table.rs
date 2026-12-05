//! Bảng macro: ánh xạ viết tắt sang văn bản tiếng Việt đầy đủ.

use std::collections::HashMap;

pub const MAX_MACRO_LEN: usize = 256;
pub const MAX_MACRO_ENTRIES: usize = 2048;
pub const EVKEY_UNICODE_HEADER: &str =
    " <<Đây là dòng làm dấu Unicode, không được sửa hoặc xoá dòng này>> ";

/// Kết quả thống kê khi nạp bảng macro định dạng EVKey (`key||value`).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct EvkeyImportStats {
    pub imported: usize,
    pub overwritten_duplicates: usize,
    pub skipped_malformed: usize,
    pub skipped_invalid_key: usize,
    pub dropped_capacity_limit: usize,
    pub dropped_key_too_long: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MacroKeyError {
    Empty,
    InvalidChars,
    TooLong,
}

/// Kiểm tra khóa macro có hợp lệ không (không rỗng, <= 256 byte, không chứa
/// ký tự ngắt từ `WORD_BREAK_SYMS`, khoảng trắng, ký tự điều khiển, hoặc `||`).
pub fn validate_macro_key(key: &str) -> Result<(), MacroKeyError> {
    if key.is_empty() {
        return Err(MacroKeyError::Empty);
    }
    if key.contains("||")
        || key.chars().any(|c| {
            c.is_whitespace()
                || c.is_control()
                || (c.is_ascii() && crate::input::WORD_BREAK_SYMS.contains(&(c as u8)))
        })
    {
        return Err(MacroKeyError::InvalidChars);
    }
    if key.len() > MAX_MACRO_LEN {
        return Err(MacroKeyError::TooLong);
    }
    Ok(())
}

/// Chuẩn hóa `\r` / `\n` trong giá trị macro thành khoảng trắng để giữ định dạng 1 dòng.
pub fn normalize_macro_value(value: &str) -> String {
    if !value.contains(['\r', '\n']) {
        return value.to_string();
    }
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                out.push(' ');
            }
            '\n' => out.push(' '),
            _ => out.push(c),
        }
    }
    out
}

/// Giải mã byte file EVKey (hỗ trợ UTF-8, UTF-8 BOM, UTF-16 LE BOM, UTF-16 BE BOM).
pub fn decode_evkey_bytes(bytes: &[u8]) -> Result<String, String> {
    if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        if !rest.len().is_multiple_of(2) {
            return Err("Tệp UTF-16 LE không hợp lệ (số byte lẻ)".to_string());
        }
        let units: Vec<u16> = rest
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&c| u16::from_le_bytes(c))
            .collect();
        return String::from_utf16(&units)
            .map_err(|_| "Tệp UTF-16 LE chứa ký tự không hợp lệ".to_string());
    }
    if let Some(rest) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        if !rest.len().is_multiple_of(2) {
            return Err("Tệp UTF-16 BE không hợp lệ (số byte lẻ)".to_string());
        }
        let units: Vec<u16> = rest
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&c| u16::from_be_bytes(c))
            .collect();
        return String::from_utf16(&units)
            .map_err(|_| "Tệp UTF-16 BE chứa ký tự không hợp lệ".to_string());
    }
    let utf8_bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    String::from_utf8(utf8_bytes.to_vec())
        .map_err(|_| "Tệp không phải mã UTF-8 hoặc UTF-16 hợp lệ".to_string())
}

/// Một mục macro
#[derive(Debug, Clone)]
struct MacroEntry {
    key: String,
    value: String,
}

/// Bảng tra macro, so khớp không phân biệt hoa/thường
pub struct MacroTable {
    entries: Vec<MacroEntry>,
    lookup: HashMap<String, usize>,
}

impl MacroTable {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            lookup: HashMap::new(),
        }
    }

    /// Chèn mới hoặc ghi đè một mục đã chuẩn hóa.
    /// Trả `Some(true)` nếu thêm mới, `Some(false)` nếu ghi đè, `None` nếu đầy bảng.
    fn upsert_entry(&mut self, key: &str, clean_value: String) -> Option<bool> {
        let lower_key = key.to_lowercase();
        if let Some(&idx) = self.lookup.get(&lower_key) {
            self.entries[idx].key = key.to_string();
            self.entries[idx].value = clean_value;
            Some(false)
        } else if self.entries.len() >= MAX_MACRO_ENTRIES {
            None
        } else {
            let idx = self.entries.len();
            self.entries.push(MacroEntry {
                key: key.to_string(),
                value: clean_value,
            });
            self.lookup.insert(lower_key, idx);
            Some(true)
        }
    }

    /// Thêm mục macro. Trả false nếu bảng đầy (khi thêm khóa mới) hoặc key quá dài.
    pub fn add(&mut self, key: &str, value: &str) -> bool {
        if key.len() > MAX_MACRO_LEN {
            return false;
        }
        let clean_value = normalize_macro_value(value);
        self.upsert_entry(key, clean_value).is_some()
    }

    /// Thêm mục macro có kiểm tra khóa hợp lệ (cho UI / nhập tay).
    /// Trả `Ok(true)` nếu thêm mới, `Ok(false)` nếu ghi đè khóa cũ.
    pub fn add_validated(&mut self, key: &str, value: &str) -> Result<bool, &'static str> {
        let key = key.trim();
        let value = normalize_macro_value(value.trim());
        if value.is_empty() {
            return Err("Nội dung thay thế không được để trống");
        }
        match validate_macro_key(key) {
            Ok(()) => {}
            Err(MacroKeyError::Empty) => return Err("Từ viết tắt không được để trống"),
            Err(MacroKeyError::InvalidChars) => {
                return Err("Từ viết tắt không được chứa khoảng trắng, dấu câu ngắt từ hoặc '||'")
            }
            Err(MacroKeyError::TooLong) => return Err("Từ viết tắt vượt quá 256 byte"),
        }
        self.upsert_entry(key, value)
            .ok_or("Bảng gõ tắt đã đạt giới hạn tối đa 2048 mục")
    }

    /// Tra macro theo key đã chuyển chữ thường (không cấp phát heap).
    pub fn lookup_lower(&self, lower_key: &str) -> Option<&str> {
        self.lookup
            .get(lower_key)
            .map(|&idx| self.entries[idx].value.as_str())
    }

    /// Tra macro theo key (không phân biệt hoa/thường)
    pub fn lookup(&self, key: &str) -> Option<&str> {
        let lower_key = key.to_lowercase();
        self.lookup_lower(&lower_key)
    }

    /// Duyệt tất cả các mục (key, value) hiện có.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.entries
            .iter()
            .map(|e| (e.key.as_str(), e.value.as_str()))
    }

    /// Xóa macro theo key
    pub fn remove(&mut self, key: &str) -> bool {
        let lower_key = key.to_lowercase();
        if let Some(&idx) = self.lookup.get(&lower_key) {
            self.entries.swap_remove(idx);
            self.lookup.remove(&lower_key);
            // Cập nhật chỉ mục của mục đã hoán đổi
            if idx < self.entries.len() {
                let swapped_key = self.entries[idx].key.to_lowercase();
                self.lookup.insert(swapped_key, idx);
            }
            true
        } else {
            false
        }
    }

    /// Xóa tất cả macro
    pub fn clear(&mut self) {
        self.entries.clear();
        self.lookup.clear();
    }

    /// Số lượng macro
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Nạp bảng macro từ văn bản EVKey (`key||value`), ghi đè toàn bộ bảng hiện tại.
    pub fn load_from_evkey(&mut self, text: &str) -> EvkeyImportStats {
        self.clear();
        let mut stats = EvkeyImportStats::default();
        let text = text.strip_prefix('\u{FEFF}').unwrap_or(text);

        for raw_line in text.lines() {
            let line = raw_line.trim_end_matches('\r');
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if !line.contains("||") {
                let marker = trimmed.trim_matches(|c: char| c.is_control() || c.is_whitespace());
                if marker.starts_with("<<") && marker.ends_with(">>") {
                    continue;
                }
                stats.skipped_malformed += 1;
                continue;
            }
            let Some((raw_key, raw_val)) = line.split_once("||") else {
                stats.skipped_malformed += 1;
                continue;
            };
            let key = raw_key.trim();
            let val = normalize_macro_value(raw_val.trim());
            if key.is_empty() || val.is_empty() {
                stats.skipped_malformed += 1;
                continue;
            }
            match validate_macro_key(key) {
                Ok(()) => {}
                Err(MacroKeyError::Empty) => {
                    stats.skipped_malformed += 1;
                    continue;
                }
                Err(MacroKeyError::InvalidChars) => {
                    stats.skipped_invalid_key += 1;
                    continue;
                }
                Err(MacroKeyError::TooLong) => {
                    stats.dropped_key_too_long += 1;
                    continue;
                }
            }

            match self.upsert_entry(key, val) {
                Some(true) => stats.imported += 1,
                Some(false) => stats.overwritten_duplicates += 1,
                None => stats.dropped_capacity_limit += 1,
            }
        }
        stats
    }

    /// Xuất tất cả macro theo định dạng EVKey (`key||value`), tuỳ chọn kèm dòng đánh dấu Unicode.
    pub fn to_evkey_text(&self, with_header: bool) -> String {
        let mut result = String::new();
        if with_header {
            result.push_str(EVKEY_UNICODE_HEADER);
            result.push('\n');
        }
        for entry in &self.entries {
            result.push_str(&entry.key);
            result.push_str("||");
            result.push_str(&normalize_macro_value(&entry.value));
            result.push('\n');
        }
        result
    }

    /// Tải macro từ văn bản. Định dạng: mỗi dòng "key\tvalue"
    pub fn load_from_text(&mut self, text: &str) {
        self.clear();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((key, value)) = line.split_once('\t') {
                let key = key.trim();
                let value = value.trim();
                if !key.is_empty() && !value.is_empty() {
                    self.add(key, value);
                }
            }
        }
    }

    /// Xuất tất cả macro thành văn bản. Định dạng: mỗi dòng "key\tvalue"
    pub fn to_text(&self) -> String {
        let mut result = String::new();
        for entry in &self.entries {
            result.push_str(&entry.key);
            result.push('\t');
            result.push_str(&entry.value);
            result.push('\n');
        }
        result
    }

    /// Trả danh sách tất cả macro dưới dạng JSON array.
    /// Định dạng: [{"key":"bc","value":"báo cáo"}, ...]
    pub fn to_json(&self) -> String {
        let mut result = String::from("[");
        for (i, entry) in self.entries.iter().enumerate() {
            if i > 0 {
                result.push(',');
            }
            result.push_str("{\"key\":\"");
            push_json_escaped(&mut result, &entry.key);
            result.push_str("\",\"value\":\"");
            push_json_escaped(&mut result, &entry.value);
            result.push_str("\"}");
        }
        result.push(']');
        result
    }

    /// Tải macro từ JSON array: [{"key":"bc","value":"báo cáo"}, ...]
    /// Đối xứng với `to_json` (hỗ trợ `\" \\ \/ \n \r \t \b \f \uXXXX`).
    pub fn load_from_json(&mut self, json: &str) {
        self.clear();
        let mut pos = 0;
        while pos < json.len() {
            let Some(k_off) = json[pos..].find("\"key\":\"") else { break };
            let k_start = pos + k_off + 7;
            let Some(k_len) = find_unescaped_quote(&json[k_start..]) else { break };
            let key = json_unescape(&json[k_start..k_start + k_len]);
            let after_key = k_start + k_len;
            let Some(v_off) = json[after_key..].find("\"value\":\"") else { break };
            let v_start = after_key + v_off + 9;
            let Some(v_len) = find_unescaped_quote(&json[v_start..]) else { break };
            let value = json_unescape(&json[v_start..v_start + v_len]);
            if !key.is_empty() && !value.is_empty() {
                self.add(&key, &value);
            }
            pos = v_start + v_len + 1;
        }
    }
}

/// Vị trí dấu `"` đầu tiên không bị thoát bằng `\`.
fn find_unescaped_quote(s: &str) -> Option<usize> {
    let mut escaped = false;
    for (i, b) in s.bytes().enumerate() {
        if escaped {
            escaped = false;
        } else if b == b'\\' {
            escaped = true;
        } else if b == b'"' {
            return Some(i);
        }
    }
    None
}

/// Giải mã chuỗi JSON đã thoát ký tự (ngược với `push_json_escaped`).
fn json_unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('t') => out.push('\t'),
            Some('b') => out.push('\x08'),
            Some('f') => out.push('\x0C'),
            Some('u') => {
                let hex: String = chars.by_ref().take(4).collect();
                match u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                    Some(ch) => out.push(ch),
                    None => {
                        out.push_str("\\u");
                        out.push_str(&hex);
                    }
                }
            }
            Some(other) => out.push(other), // \" \\ \/
            None => out.push('\\'),
        }
    }
    out
}

/// Ghi chuỗi đã thoát ký tự JSON hợp lệ (kể cả `\t`, `\r`, và ký tự điều khiển `< 0x20`).
fn push_json_escaped(out: &mut String, s: &str) {
    use std::fmt::Write as _;
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\x08' => out.push_str("\\b"),
            '\x0C' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
}

impl Default for MacroTable {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_to_json_load_from_json_round_trip() {
        let mut table = MacroTable::new();
        table.add("k1", "a\tb\"c\\d\x01e");
        table.add("k2", "b\u{e1}o c\u{e1}o");
        let json = table.to_json();
        let mut back = MacroTable::new();
        back.load_from_json(&json);
        assert_eq!(back.len(), 2);
        assert_eq!(back.lookup("k1"), Some("a\tb\"c\\d\x01e"));
        assert_eq!(back.lookup("k2"), Some("b\u{e1}o c\u{e1}o"));
    }

    #[test]
    fn test_to_json_escapes_tabs_cr_and_control_chars() {
        let mut table = MacroTable::new();
        table.add("k1", "a\tb\"c\\d\x01e");
        let json = table.to_json();
        assert_eq!(json, r#"[{"key":"k1","value":"a\tb\"c\\d\u0001e"}]"#);
    }
}
