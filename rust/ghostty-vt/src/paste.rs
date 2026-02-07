use std::os::raw::c_char;

#[no_mangle]
pub extern "C" fn ghostty_paste_is_safe(data: *const c_char, len: usize) -> bool {
    if data.is_null() || len == 0 {
        return true;
    }
    let bytes = unsafe { std::slice::from_raw_parts(data as *const u8, len) };

    if bytes.iter().any(|b| *b == b'\n') {
        return false;
    }

    const NEEDLE: &[u8] = b"\x1b[201~";
    if contains_subslice(bytes, NEEDLE) {
        return false;
    }

    true
}

fn contains_subslice(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() {
        return true;
    }
    if haystack.len() < needle.len() {
        return false;
    }
    let max = haystack.len() - needle.len();
    for i in 0..=max {
        if &haystack[i..i + needle.len()] == needle {
            return true;
        }
    }
    false
}
