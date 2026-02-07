#![allow(private_interfaces)]

use std::os::raw::{c_char, c_int, c_void};

use crate::allocator::{AllocatorRef, GhosttyAllocator};
use crate::result::GhosttyResult;

pub type GhosttyMods = u16;

const MOD_SHIFT: GhosttyMods = 1 << 0;
const MOD_CTRL: GhosttyMods = 1 << 1;
const MOD_ALT: GhosttyMods = 1 << 2;
const MOD_SUPER: GhosttyMods = 1 << 3;

#[allow(dead_code)]
const KITTY_FLAG_DISAMBIGUATE: u8 = 1 << 0;
const KITTY_FLAG_REPORT_EVENTS: u8 = 1 << 1;
#[allow(dead_code)]
const KITTY_FLAG_REPORT_ALTERNATES: u8 = 1 << 2;
const KITTY_FLAG_REPORT_ALL: u8 = 1 << 3;
#[allow(dead_code)]
const KITTY_FLAG_REPORT_ASSOCIATED: u8 = 1 << 4;

#[repr(i32)]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum GhosttyKeyAction {
    GHOSTTY_KEY_ACTION_RELEASE = 0,
    GHOSTTY_KEY_ACTION_PRESS = 1,
    GHOSTTY_KEY_ACTION_REPEAT = 2,
}

#[repr(i32)]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[allow(non_camel_case_types)]
pub enum GhosttyKey {
    GHOSTTY_KEY_UNIDENTIFIED = 0,

    GHOSTTY_KEY_BACKQUOTE,
    GHOSTTY_KEY_BACKSLASH,
    GHOSTTY_KEY_BRACKET_LEFT,
    GHOSTTY_KEY_BRACKET_RIGHT,
    GHOSTTY_KEY_COMMA,
    GHOSTTY_KEY_DIGIT_0,
    GHOSTTY_KEY_DIGIT_1,
    GHOSTTY_KEY_DIGIT_2,
    GHOSTTY_KEY_DIGIT_3,
    GHOSTTY_KEY_DIGIT_4,
    GHOSTTY_KEY_DIGIT_5,
    GHOSTTY_KEY_DIGIT_6,
    GHOSTTY_KEY_DIGIT_7,
    GHOSTTY_KEY_DIGIT_8,
    GHOSTTY_KEY_DIGIT_9,
    GHOSTTY_KEY_EQUAL,
    GHOSTTY_KEY_INTL_BACKSLASH,
    GHOSTTY_KEY_INTL_RO,
    GHOSTTY_KEY_INTL_YEN,
    GHOSTTY_KEY_A,
    GHOSTTY_KEY_B,
    GHOSTTY_KEY_C,
    GHOSTTY_KEY_D,
    GHOSTTY_KEY_E,
    GHOSTTY_KEY_F,
    GHOSTTY_KEY_G,
    GHOSTTY_KEY_H,
    GHOSTTY_KEY_I,
    GHOSTTY_KEY_J,
    GHOSTTY_KEY_K,
    GHOSTTY_KEY_L,
    GHOSTTY_KEY_M,
    GHOSTTY_KEY_N,
    GHOSTTY_KEY_O,
    GHOSTTY_KEY_P,
    GHOSTTY_KEY_Q,
    GHOSTTY_KEY_R,
    GHOSTTY_KEY_S,
    GHOSTTY_KEY_T,
    GHOSTTY_KEY_U,
    GHOSTTY_KEY_V,
    GHOSTTY_KEY_W,
    GHOSTTY_KEY_X,
    GHOSTTY_KEY_Y,
    GHOSTTY_KEY_Z,
    GHOSTTY_KEY_MINUS,
    GHOSTTY_KEY_PERIOD,
    GHOSTTY_KEY_QUOTE,
    GHOSTTY_KEY_SEMICOLON,
    GHOSTTY_KEY_SLASH,

    GHOSTTY_KEY_ALT_LEFT,
    GHOSTTY_KEY_ALT_RIGHT,
    GHOSTTY_KEY_BACKSPACE,
    GHOSTTY_KEY_CAPS_LOCK,
    GHOSTTY_KEY_CONTEXT_MENU,
    GHOSTTY_KEY_CONTROL_LEFT,
    GHOSTTY_KEY_CONTROL_RIGHT,
    GHOSTTY_KEY_ENTER,
    GHOSTTY_KEY_META_LEFT,
    GHOSTTY_KEY_META_RIGHT,
    GHOSTTY_KEY_SHIFT_LEFT,
    GHOSTTY_KEY_SHIFT_RIGHT,
    GHOSTTY_KEY_SPACE,
    GHOSTTY_KEY_TAB,
    GHOSTTY_KEY_CONVERT,
    GHOSTTY_KEY_KANA_MODE,
    GHOSTTY_KEY_NON_CONVERT,

    GHOSTTY_KEY_DELETE,
    GHOSTTY_KEY_END,
    GHOSTTY_KEY_HELP,
    GHOSTTY_KEY_HOME,
    GHOSTTY_KEY_INSERT,
    GHOSTTY_KEY_PAGE_DOWN,
    GHOSTTY_KEY_PAGE_UP,

    GHOSTTY_KEY_ARROW_DOWN,
    GHOSTTY_KEY_ARROW_LEFT,
    GHOSTTY_KEY_ARROW_RIGHT,
    GHOSTTY_KEY_ARROW_UP,

    GHOSTTY_KEY_NUM_LOCK,
    GHOSTTY_KEY_NUMPAD_0,
    GHOSTTY_KEY_NUMPAD_1,
    GHOSTTY_KEY_NUMPAD_2,
    GHOSTTY_KEY_NUMPAD_3,
    GHOSTTY_KEY_NUMPAD_4,
    GHOSTTY_KEY_NUMPAD_5,
    GHOSTTY_KEY_NUMPAD_6,
    GHOSTTY_KEY_NUMPAD_7,
    GHOSTTY_KEY_NUMPAD_8,
    GHOSTTY_KEY_NUMPAD_9,
    GHOSTTY_KEY_NUMPAD_ADD,
    GHOSTTY_KEY_NUMPAD_BACKSPACE,
    GHOSTTY_KEY_NUMPAD_CLEAR,
    GHOSTTY_KEY_NUMPAD_CLEAR_ENTRY,
    GHOSTTY_KEY_NUMPAD_COMMA,
    GHOSTTY_KEY_NUMPAD_DECIMAL,
    GHOSTTY_KEY_NUMPAD_DIVIDE,
    GHOSTTY_KEY_NUMPAD_ENTER,
    GHOSTTY_KEY_NUMPAD_EQUAL,
    GHOSTTY_KEY_NUMPAD_MEMORY_ADD,
    GHOSTTY_KEY_NUMPAD_MEMORY_CLEAR,
    GHOSTTY_KEY_NUMPAD_MEMORY_RECALL,
    GHOSTTY_KEY_NUMPAD_MEMORY_STORE,
    GHOSTTY_KEY_NUMPAD_MEMORY_SUBTRACT,
    GHOSTTY_KEY_NUMPAD_MULTIPLY,
    GHOSTTY_KEY_NUMPAD_PAREN_LEFT,
    GHOSTTY_KEY_NUMPAD_PAREN_RIGHT,
    GHOSTTY_KEY_NUMPAD_SUBTRACT,
    GHOSTTY_KEY_NUMPAD_SEPARATOR,
    GHOSTTY_KEY_NUMPAD_UP,
    GHOSTTY_KEY_NUMPAD_DOWN,
    GHOSTTY_KEY_NUMPAD_RIGHT,
    GHOSTTY_KEY_NUMPAD_LEFT,
    GHOSTTY_KEY_NUMPAD_BEGIN,
    GHOSTTY_KEY_NUMPAD_HOME,
    GHOSTTY_KEY_NUMPAD_END,
    GHOSTTY_KEY_NUMPAD_INSERT,
    GHOSTTY_KEY_NUMPAD_DELETE,
    GHOSTTY_KEY_NUMPAD_PAGE_UP,
    GHOSTTY_KEY_NUMPAD_PAGE_DOWN,

    GHOSTTY_KEY_ESCAPE,
    GHOSTTY_KEY_F1,
    GHOSTTY_KEY_F2,
    GHOSTTY_KEY_F3,
    GHOSTTY_KEY_F4,
    GHOSTTY_KEY_F5,
    GHOSTTY_KEY_F6,
    GHOSTTY_KEY_F7,
    GHOSTTY_KEY_F8,
    GHOSTTY_KEY_F9,
    GHOSTTY_KEY_F10,
    GHOSTTY_KEY_F11,
    GHOSTTY_KEY_F12,
    GHOSTTY_KEY_F13,
    GHOSTTY_KEY_F14,
    GHOSTTY_KEY_F15,
    GHOSTTY_KEY_F16,
    GHOSTTY_KEY_F17,
    GHOSTTY_KEY_F18,
    GHOSTTY_KEY_F19,
    GHOSTTY_KEY_F20,
    GHOSTTY_KEY_F21,
    GHOSTTY_KEY_F22,
    GHOSTTY_KEY_F23,
    GHOSTTY_KEY_F24,
    GHOSTTY_KEY_F25,
    GHOSTTY_KEY_FN,
    GHOSTTY_KEY_FN_LOCK,
    GHOSTTY_KEY_PRINT_SCREEN,
    GHOSTTY_KEY_SCROLL_LOCK,
    GHOSTTY_KEY_PAUSE,

    GHOSTTY_KEY_BROWSER_BACK,
    GHOSTTY_KEY_BROWSER_FAVORITES,
    GHOSTTY_KEY_BROWSER_FORWARD,
    GHOSTTY_KEY_BROWSER_HOME,
    GHOSTTY_KEY_BROWSER_REFRESH,
    GHOSTTY_KEY_BROWSER_SEARCH,
    GHOSTTY_KEY_BROWSER_STOP,
    GHOSTTY_KEY_EJECT,
    GHOSTTY_KEY_LAUNCH_APP_1,
    GHOSTTY_KEY_LAUNCH_APP_2,
    GHOSTTY_KEY_LAUNCH_MAIL,
    GHOSTTY_KEY_MEDIA_PLAY_PAUSE,
    GHOSTTY_KEY_MEDIA_SELECT,
    GHOSTTY_KEY_MEDIA_STOP,
    GHOSTTY_KEY_MEDIA_TRACK_NEXT,
    GHOSTTY_KEY_MEDIA_TRACK_PREVIOUS,
    GHOSTTY_KEY_POWER,
    GHOSTTY_KEY_SLEEP,
    GHOSTTY_KEY_AUDIO_VOLUME_DOWN,
    GHOSTTY_KEY_AUDIO_VOLUME_MUTE,
    GHOSTTY_KEY_AUDIO_VOLUME_UP,
    GHOSTTY_KEY_WAKE_UP,

    GHOSTTY_KEY_COPY,
    GHOSTTY_KEY_CUT,
    GHOSTTY_KEY_PASTE,
}

#[repr(C)]
struct GhosttyKeyEventInner {
    action: GhosttyKeyAction,
    key: GhosttyKey,
    mods: GhosttyMods,
    consumed_mods: GhosttyMods,
    composing: bool,
    utf8_ptr: *const c_char,
    utf8_len: usize,
    unshifted_codepoint: u32,
    allocator: *const GhosttyAllocator,
}

pub type GhosttyKeyEvent = *mut GhosttyKeyEventInner;

#[no_mangle]
pub extern "C" fn ghostty_key_event_new(
    allocator: *const GhosttyAllocator,
    event_out: *mut GhosttyKeyEvent,
) -> GhosttyResult {
    if event_out.is_null() {
        return GhosttyResult::GHOSTTY_INVALID_VALUE;
    }

    let alloc = AllocatorRef::new(allocator);
    let ptr = unsafe { alloc.alloc_box::<GhosttyKeyEventInner>() };
    if ptr.is_null() {
        return GhosttyResult::GHOSTTY_OUT_OF_MEMORY;
    }

    unsafe {
        *ptr = GhosttyKeyEventInner {
            action: GhosttyKeyAction::GHOSTTY_KEY_ACTION_PRESS,
            key: GhosttyKey::GHOSTTY_KEY_UNIDENTIFIED,
            mods: 0,
            consumed_mods: 0,
            composing: false,
            utf8_ptr: std::ptr::null(),
            utf8_len: 0,
            unshifted_codepoint: 0,
            allocator,
        };
        *event_out = ptr;
    }

    GhosttyResult::GHOSTTY_SUCCESS
}

#[no_mangle]
pub extern "C" fn ghostty_key_event_free(event: GhosttyKeyEvent) {
    if event.is_null() {
        return;
    }
    unsafe {
        let allocator = (*event).allocator;
        let alloc = AllocatorRef::new(allocator);
        alloc.free_box(event);
    }
}

#[no_mangle]
pub extern "C" fn ghostty_key_event_set_action(event: GhosttyKeyEvent, action: GhosttyKeyAction) {
    if event.is_null() {
        return;
    }
    unsafe {
        (*event).action = action;
    }
}

#[no_mangle]
pub extern "C" fn ghostty_key_event_get_action(event: GhosttyKeyEvent) -> GhosttyKeyAction {
    if event.is_null() {
        return GhosttyKeyAction::GHOSTTY_KEY_ACTION_RELEASE;
    }
    unsafe { (*event).action }
}

#[no_mangle]
pub extern "C" fn ghostty_key_event_set_key(event: GhosttyKeyEvent, key: GhosttyKey) {
    if event.is_null() {
        return;
    }
    unsafe {
        (*event).key = key;
    }
}

#[no_mangle]
pub extern "C" fn ghostty_key_event_get_key(event: GhosttyKeyEvent) -> GhosttyKey {
    if event.is_null() {
        return GhosttyKey::GHOSTTY_KEY_UNIDENTIFIED;
    }
    unsafe { (*event).key }
}

#[no_mangle]
pub extern "C" fn ghostty_key_event_set_mods(event: GhosttyKeyEvent, mods: GhosttyMods) {
    if event.is_null() {
        return;
    }
    unsafe {
        (*event).mods = mods;
    }
}

#[no_mangle]
pub extern "C" fn ghostty_key_event_get_mods(event: GhosttyKeyEvent) -> GhosttyMods {
    if event.is_null() {
        return 0;
    }
    unsafe { (*event).mods }
}

#[no_mangle]
pub extern "C" fn ghostty_key_event_set_consumed_mods(
    event: GhosttyKeyEvent,
    consumed_mods: GhosttyMods,
) {
    if event.is_null() {
        return;
    }
    unsafe {
        (*event).consumed_mods = consumed_mods;
    }
}

#[no_mangle]
pub extern "C" fn ghostty_key_event_get_consumed_mods(event: GhosttyKeyEvent) -> GhosttyMods {
    if event.is_null() {
        return 0;
    }
    unsafe { (*event).consumed_mods }
}

#[no_mangle]
pub extern "C" fn ghostty_key_event_set_composing(event: GhosttyKeyEvent, composing: bool) {
    if event.is_null() {
        return;
    }
    unsafe {
        (*event).composing = composing;
    }
}

#[no_mangle]
pub extern "C" fn ghostty_key_event_get_composing(event: GhosttyKeyEvent) -> bool {
    if event.is_null() {
        return false;
    }
    unsafe { (*event).composing }
}

#[no_mangle]
pub extern "C" fn ghostty_key_event_set_utf8(
    event: GhosttyKeyEvent,
    utf8: *const c_char,
    len: usize,
) {
    if event.is_null() {
        return;
    }
    unsafe {
        if utf8.is_null() || len == 0 {
            (*event).utf8_ptr = std::ptr::null();
            (*event).utf8_len = 0;
        } else {
            (*event).utf8_ptr = utf8;
            (*event).utf8_len = len;
        }
    }
}

#[no_mangle]
pub extern "C" fn ghostty_key_event_get_utf8(
    event: GhosttyKeyEvent,
    len_out: *mut usize,
) -> *const c_char {
    if event.is_null() {
        return std::ptr::null();
    }
    unsafe {
        if !len_out.is_null() {
            *len_out = (*event).utf8_len;
        }
        if (*event).utf8_len == 0 {
            return std::ptr::null();
        }
        (*event).utf8_ptr
    }
}

#[no_mangle]
pub extern "C" fn ghostty_key_event_set_unshifted_codepoint(
    event: GhosttyKeyEvent,
    codepoint: u32,
) {
    if event.is_null() {
        return;
    }
    unsafe {
        (*event).unshifted_codepoint = codepoint;
    }
}

#[no_mangle]
pub extern "C" fn ghostty_key_event_get_unshifted_codepoint(event: GhosttyKeyEvent) -> u32 {
    if event.is_null() {
        return 0;
    }
    unsafe { (*event).unshifted_codepoint }
}

#[repr(i32)]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum GhosttyOptionAsAlt {
    GHOSTTY_OPTION_AS_ALT_FALSE = 0,
    GHOSTTY_OPTION_AS_ALT_TRUE = 1,
    GHOSTTY_OPTION_AS_ALT_LEFT = 2,
    GHOSTTY_OPTION_AS_ALT_RIGHT = 3,
}

pub type GhosttyKittyKeyFlags = u8;

#[repr(i32)]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum GhosttyKeyEncoderOption {
    GHOSTTY_KEY_ENCODER_OPT_CURSOR_KEY_APPLICATION = 0,
    GHOSTTY_KEY_ENCODER_OPT_KEYPAD_KEY_APPLICATION = 1,
    GHOSTTY_KEY_ENCODER_OPT_IGNORE_KEYPAD_WITH_NUMLOCK = 2,
    GHOSTTY_KEY_ENCODER_OPT_ALT_ESC_PREFIX = 3,
    GHOSTTY_KEY_ENCODER_OPT_MODIFY_OTHER_KEYS_STATE_2 = 4,
    GHOSTTY_KEY_ENCODER_OPT_KITTY_FLAGS = 5,
    GHOSTTY_KEY_ENCODER_OPT_MACOS_OPTION_AS_ALT = 6,
}

#[repr(C)]
struct GhosttyKeyEncoderInner {
    cursor_key_application: bool,
    keypad_key_application: bool,
    ignore_keypad_with_numlock: bool,
    alt_esc_prefix: bool,
    modify_other_keys_state_2: bool,
    kitty_flags: GhosttyKittyKeyFlags,
    macos_option_as_alt: GhosttyOptionAsAlt,
    allocator: *const GhosttyAllocator,
}

pub type GhosttyKeyEncoder = *mut GhosttyKeyEncoderInner;

#[no_mangle]
pub extern "C" fn ghostty_key_encoder_new(
    allocator: *const GhosttyAllocator,
    encoder_out: *mut GhosttyKeyEncoder,
) -> GhosttyResult {
    if encoder_out.is_null() {
        return GhosttyResult::GHOSTTY_INVALID_VALUE;
    }

    let alloc = AllocatorRef::new(allocator);
    let ptr = unsafe { alloc.alloc_box::<GhosttyKeyEncoderInner>() };
    if ptr.is_null() {
        return GhosttyResult::GHOSTTY_OUT_OF_MEMORY;
    }

    unsafe {
        *ptr = GhosttyKeyEncoderInner {
            cursor_key_application: false,
            keypad_key_application: false,
            ignore_keypad_with_numlock: false,
            alt_esc_prefix: false,
            modify_other_keys_state_2: false,
            kitty_flags: 0,
            macos_option_as_alt: GhosttyOptionAsAlt::GHOSTTY_OPTION_AS_ALT_FALSE,
            allocator,
        };
        *encoder_out = ptr;
    }

    GhosttyResult::GHOSTTY_SUCCESS
}

#[no_mangle]
pub extern "C" fn ghostty_key_encoder_free(encoder: GhosttyKeyEncoder) {
    if encoder.is_null() {
        return;
    }
    unsafe {
        let allocator = (*encoder).allocator;
        let alloc = AllocatorRef::new(allocator);
        alloc.free_box(encoder);
    }
}

#[no_mangle]
pub extern "C" fn ghostty_key_encoder_setopt(
    encoder: GhosttyKeyEncoder,
    option: GhosttyKeyEncoderOption,
    value: *const c_void,
) {
    if encoder.is_null() || value.is_null() {
        return;
    }

    unsafe {
        match option {
            GhosttyKeyEncoderOption::GHOSTTY_KEY_ENCODER_OPT_CURSOR_KEY_APPLICATION => {
                (*encoder).cursor_key_application = *(value as *const u8) != 0;
            }
            GhosttyKeyEncoderOption::GHOSTTY_KEY_ENCODER_OPT_KEYPAD_KEY_APPLICATION => {
                (*encoder).keypad_key_application = *(value as *const u8) != 0;
            }
            GhosttyKeyEncoderOption::GHOSTTY_KEY_ENCODER_OPT_IGNORE_KEYPAD_WITH_NUMLOCK => {
                (*encoder).ignore_keypad_with_numlock = *(value as *const u8) != 0;
            }
            GhosttyKeyEncoderOption::GHOSTTY_KEY_ENCODER_OPT_ALT_ESC_PREFIX => {
                (*encoder).alt_esc_prefix = *(value as *const u8) != 0;
            }
            GhosttyKeyEncoderOption::GHOSTTY_KEY_ENCODER_OPT_MODIFY_OTHER_KEYS_STATE_2 => {
                (*encoder).modify_other_keys_state_2 = *(value as *const u8) != 0;
            }
            GhosttyKeyEncoderOption::GHOSTTY_KEY_ENCODER_OPT_KITTY_FLAGS => {
                (*encoder).kitty_flags = *(value as *const u8);
            }
            GhosttyKeyEncoderOption::GHOSTTY_KEY_ENCODER_OPT_MACOS_OPTION_AS_ALT => {
                let val = *(value as *const c_int);
                (*encoder).macos_option_as_alt = match val {
                    0 => GhosttyOptionAsAlt::GHOSTTY_OPTION_AS_ALT_FALSE,
                    1 => GhosttyOptionAsAlt::GHOSTTY_OPTION_AS_ALT_TRUE,
                    2 => GhosttyOptionAsAlt::GHOSTTY_OPTION_AS_ALT_LEFT,
                    3 => GhosttyOptionAsAlt::GHOSTTY_OPTION_AS_ALT_RIGHT,
                    _ => (*encoder).macos_option_as_alt,
                };
            }
        }
    }
}

#[no_mangle]
pub extern "C" fn ghostty_key_encoder_encode(
    encoder: GhosttyKeyEncoder,
    event: GhosttyKeyEvent,
    out_buf: *mut c_char,
    out_buf_size: usize,
    out_len: *mut usize,
) -> GhosttyResult {
    if encoder.is_null() || event.is_null() {
        return GhosttyResult::GHOSTTY_INVALID_VALUE;
    }

    let encoder_ref = unsafe { &*encoder };
    let event_ref = unsafe { &*event };

    let bytes = if encoder_ref.kitty_flags != 0 {
        encode_kitty(event_ref, encoder_ref.kitty_flags)
    } else {
        encode_legacy(event_ref, encoder_ref)
    };

    let data = bytes.unwrap_or_default();
    if !out_len.is_null() {
        unsafe { *out_len = data.len() };
    }

    if data.is_empty() {
        return GhosttyResult::GHOSTTY_SUCCESS;
    }

    if out_buf.is_null() || out_buf_size < data.len() {
        return GhosttyResult::GHOSTTY_OUT_OF_MEMORY;
    }

    unsafe {
        std::ptr::copy_nonoverlapping(data.as_ptr(), out_buf as *mut u8, data.len());
    }

    GhosttyResult::GHOSTTY_SUCCESS
}

fn encode_legacy(
    event: &GhosttyKeyEventInner,
    encoder: &GhosttyKeyEncoderInner,
) -> Option<Vec<u8>> {
    if event.action == GhosttyKeyAction::GHOSTTY_KEY_ACTION_RELEASE {
        return None;
    }

    let utf8 = if event.utf8_len == 0 || event.utf8_ptr.is_null() {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(event.utf8_ptr as *const u8, event.utf8_len) }
    };

    let binding_mods = event.mods & !event.consumed_mods;

    if let Some(byte) = ctrl_seq(utf8, event.unshifted_codepoint, binding_mods) {
        if (binding_mods & MOD_ALT) != 0 && encoder.alt_esc_prefix {
            return Some(vec![0x1b, byte]);
        }
        return Some(vec![byte]);
    }

    if let Some(byte) =
        legacy_alt_prefix_byte(utf8, event.unshifted_codepoint, binding_mods, encoder)
    {
        return Some(vec![0x1b, byte]);
    }

    if utf8.is_empty() {
        return None;
    }

    Some(utf8.to_vec())
}

fn legacy_alt_prefix_byte(
    utf8: &[u8],
    unshifted_codepoint: u32,
    binding_mods: GhosttyMods,
    encoder: &GhosttyKeyEncoderInner,
) -> Option<u8> {
    if !encoder.alt_esc_prefix || (binding_mods & MOD_ALT) == 0 {
        return None;
    }

    if utf8.len() == 1 {
        return Some(utf8[0]);
    }

    if (1..=u8::MAX as u32).contains(&unshifted_codepoint) {
        return Some(unshifted_codepoint as u8);
    }

    None
}

fn ctrl_seq(utf8: &[u8], unshifted_codepoint: u32, binding_mods: GhosttyMods) -> Option<u8> {
    if (binding_mods & MOD_CTRL) == 0 {
        return None;
    }

    let mut ch = if utf8.len() == 1 {
        utf8[0]
    } else {
        return None;
    };

    // Use unshifted codepoint for uppercase ASCII letters so ctrl+Shift+<letter>
    // can still map to the expected C0 byte.
    if ch.is_ascii_uppercase() && (1..=u8::MAX as u32).contains(&unshifted_codepoint) {
        ch = unshifted_codepoint as u8;
    }

    let mut mods = binding_mods & !MOD_ALT;
    if (mods & MOD_SHIFT) != 0 && !ch.is_ascii_uppercase() && ch != b'@' {
        mods &= !MOD_SHIFT;
    }
    if mods != MOD_CTRL {
        return None;
    }

    match ch {
        b' ' => Some(0),
        b'/' => Some(31),
        b'0' => Some(48),
        b'1' => Some(49),
        b'2' => Some(0),
        b'3' => Some(27),
        b'4' => Some(28),
        b'5' => Some(29),
        b'6' => Some(30),
        b'7' => Some(31),
        b'8' => Some(127),
        b'9' => Some(57),
        b'?' => Some(127),
        b'@' => Some(0),
        b'\\' => Some(28),
        b']' => Some(29),
        b'^' => Some(30),
        b'_' => Some(31),
        b'a' => Some(1),
        b'b' => Some(2),
        b'c' => Some(3),
        b'd' => Some(4),
        b'e' => Some(5),
        b'f' => Some(6),
        b'g' => Some(7),
        b'h' => Some(8),
        b'j' => Some(10),
        b'k' => Some(11),
        b'l' => Some(12),
        b'n' => Some(14),
        b'o' => Some(15),
        b'p' => Some(16),
        b'q' => Some(17),
        b'r' => Some(18),
        b's' => Some(19),
        b't' => Some(20),
        b'u' => Some(21),
        b'v' => Some(22),
        b'w' => Some(23),
        b'x' => Some(24),
        b'y' => Some(25),
        b'z' => Some(26),
        b'~' => Some(30),
        _ => None,
    }
}

fn encode_kitty(event: &GhosttyKeyEventInner, flags: u8) -> Option<Vec<u8>> {
    let entry = find_kitty_entry(event.key).or_else(|| {
        if event.unshifted_codepoint > 0 {
            Some(KittyEntry {
                key: event.key,
                code: event.unshifted_codepoint as u32,
                final_byte: b'u',
                modifier: false,
            })
        } else {
            None
        }
    })?;

    if event.composing && !entry.modifier {
        return None;
    }

    let report_events =
        (flags & KITTY_FLAG_REPORT_EVENTS) != 0 || (flags & KITTY_FLAG_REPORT_ALL) != 0;

    if !report_events {
        if event.action != GhosttyKeyAction::GHOSTTY_KEY_ACTION_PRESS {
            return None;
        }
    }

    let mods = kitty_modifier_value(event.mods);
    let event_type = match event.action {
        GhosttyKeyAction::GHOSTTY_KEY_ACTION_PRESS => 1,
        GhosttyKeyAction::GHOSTTY_KEY_ACTION_REPEAT => 2,
        GhosttyKeyAction::GHOSTTY_KEY_ACTION_RELEASE => 3,
    };

    let mut out = String::new();
    out.push('\x1b');
    out.push('[');
    out.push_str(&entry.code.to_string());
    out.push(';');
    out.push_str(&mods.to_string());
    if report_events {
        out.push(':');
        out.push_str(&event_type.to_string());
    }
    out.push(entry.final_byte as char);

    Some(out.into_bytes())
}

fn kitty_modifier_value(mods: GhosttyMods) -> u8 {
    let mut bits = 0u8;
    if (mods & MOD_SHIFT) != 0 {
        bits |= 1;
    }
    if (mods & MOD_ALT) != 0 {
        bits |= 2;
    }
    if (mods & MOD_CTRL) != 0 {
        bits |= 4;
    }
    if (mods & MOD_SUPER) != 0 {
        bits |= 8;
    }
    1 + bits
}

#[derive(Copy, Clone)]
struct KittyEntry {
    key: GhosttyKey,
    code: u32,
    final_byte: u8,
    modifier: bool,
}

const KITTY_ENTRIES: &[KittyEntry] = &[
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_ESCAPE,
        code: 27,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_ENTER,
        code: 13,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_TAB,
        code: 9,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_BACKSPACE,
        code: 127,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_INSERT,
        code: 2,
        final_byte: b'~',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_DELETE,
        code: 3,
        final_byte: b'~',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_ARROW_LEFT,
        code: 1,
        final_byte: b'D',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_ARROW_RIGHT,
        code: 1,
        final_byte: b'C',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_ARROW_UP,
        code: 1,
        final_byte: b'A',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_ARROW_DOWN,
        code: 1,
        final_byte: b'B',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_PAGE_UP,
        code: 5,
        final_byte: b'~',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_PAGE_DOWN,
        code: 6,
        final_byte: b'~',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_HOME,
        code: 1,
        final_byte: b'H',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_END,
        code: 1,
        final_byte: b'F',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_CAPS_LOCK,
        code: 57358,
        final_byte: b'u',
        modifier: true,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_SCROLL_LOCK,
        code: 57359,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_NUM_LOCK,
        code: 57360,
        final_byte: b'u',
        modifier: true,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_PRINT_SCREEN,
        code: 57361,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_PAUSE,
        code: 57362,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_F1,
        code: 1,
        final_byte: b'P',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_F2,
        code: 1,
        final_byte: b'Q',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_F3,
        code: 13,
        final_byte: b'~',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_F4,
        code: 1,
        final_byte: b'S',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_F5,
        code: 15,
        final_byte: b'~',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_F6,
        code: 17,
        final_byte: b'~',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_F7,
        code: 18,
        final_byte: b'~',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_F8,
        code: 19,
        final_byte: b'~',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_F9,
        code: 20,
        final_byte: b'~',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_F10,
        code: 21,
        final_byte: b'~',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_F11,
        code: 23,
        final_byte: b'~',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_F12,
        code: 24,
        final_byte: b'~',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_F13,
        code: 57376,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_F14,
        code: 57377,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_F15,
        code: 57378,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_F16,
        code: 57379,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_F17,
        code: 57380,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_F18,
        code: 57381,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_F19,
        code: 57382,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_F20,
        code: 57383,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_F21,
        code: 57384,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_F22,
        code: 57385,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_F23,
        code: 57386,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_F24,
        code: 57387,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_F25,
        code: 57388,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_NUMPAD_0,
        code: 57399,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_NUMPAD_1,
        code: 57400,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_NUMPAD_2,
        code: 57401,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_NUMPAD_3,
        code: 57402,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_NUMPAD_4,
        code: 57403,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_NUMPAD_5,
        code: 57404,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_NUMPAD_6,
        code: 57405,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_NUMPAD_7,
        code: 57406,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_NUMPAD_8,
        code: 57407,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_NUMPAD_9,
        code: 57408,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_NUMPAD_DECIMAL,
        code: 57409,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_NUMPAD_DIVIDE,
        code: 57410,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_NUMPAD_MULTIPLY,
        code: 57411,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_NUMPAD_SUBTRACT,
        code: 57412,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_NUMPAD_ADD,
        code: 57413,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_NUMPAD_ENTER,
        code: 57414,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_NUMPAD_EQUAL,
        code: 57415,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_NUMPAD_SEPARATOR,
        code: 57416,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_NUMPAD_LEFT,
        code: 57417,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_NUMPAD_RIGHT,
        code: 57418,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_NUMPAD_UP,
        code: 57419,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_NUMPAD_DOWN,
        code: 57420,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_NUMPAD_PAGE_UP,
        code: 57421,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_NUMPAD_PAGE_DOWN,
        code: 57422,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_NUMPAD_HOME,
        code: 57423,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_NUMPAD_END,
        code: 57424,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_NUMPAD_INSERT,
        code: 57425,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_NUMPAD_DELETE,
        code: 57426,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_NUMPAD_BEGIN,
        code: 57427,
        final_byte: b'u',
        modifier: false,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_SHIFT_LEFT,
        code: 57441,
        final_byte: b'u',
        modifier: true,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_SHIFT_RIGHT,
        code: 57447,
        final_byte: b'u',
        modifier: true,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_CONTROL_LEFT,
        code: 57442,
        final_byte: b'u',
        modifier: true,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_CONTROL_RIGHT,
        code: 57448,
        final_byte: b'u',
        modifier: true,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_META_LEFT,
        code: 57444,
        final_byte: b'u',
        modifier: true,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_META_RIGHT,
        code: 57450,
        final_byte: b'u',
        modifier: true,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_ALT_LEFT,
        code: 57443,
        final_byte: b'u',
        modifier: true,
    },
    KittyEntry {
        key: GhosttyKey::GHOSTTY_KEY_ALT_RIGHT,
        code: 57449,
        final_byte: b'u',
        modifier: true,
    },
];

fn find_kitty_entry(key: GhosttyKey) -> Option<KittyEntry> {
    for entry in KITTY_ENTRIES {
        if entry.key == key {
            return Some(*entry);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encoder(alt_esc_prefix: bool) -> GhosttyKeyEncoderInner {
        GhosttyKeyEncoderInner {
            cursor_key_application: false,
            keypad_key_application: false,
            ignore_keypad_with_numlock: false,
            alt_esc_prefix,
            modify_other_keys_state_2: false,
            kitty_flags: 0,
            macos_option_as_alt: GhosttyOptionAsAlt::GHOSTTY_OPTION_AS_ALT_FALSE,
            allocator: std::ptr::null(),
        }
    }

    fn event(
        action: GhosttyKeyAction,
        mods: GhosttyMods,
        consumed_mods: GhosttyMods,
        utf8: &[u8],
    ) -> GhosttyKeyEventInner {
        GhosttyKeyEventInner {
            action,
            key: GhosttyKey::GHOSTTY_KEY_UNIDENTIFIED,
            mods,
            consumed_mods,
            composing: false,
            utf8_ptr: if utf8.is_empty() {
                std::ptr::null()
            } else {
                utf8.as_ptr() as *const c_char
            },
            utf8_len: utf8.len(),
            unshifted_codepoint: 0,
            allocator: std::ptr::null(),
        }
    }

    #[test]
    fn legacy_ignores_release() {
        let e = event(GhosttyKeyAction::GHOSTTY_KEY_ACTION_RELEASE, 0, 0, b"a");
        let enc = encoder(false);
        assert!(encode_legacy(&e, &enc).is_none());
    }

    #[test]
    fn legacy_alt_prefixes_when_enabled() {
        let e = event(GhosttyKeyAction::GHOSTTY_KEY_ACTION_PRESS, MOD_ALT, 0, b"c");
        let enc = encoder(true);
        assert_eq!(encode_legacy(&e, &enc), Some(vec![0x1b, b'c']));
    }

    #[test]
    fn legacy_ctrl_maps_to_c0() {
        let e = event(
            GhosttyKeyAction::GHOSTTY_KEY_ACTION_PRESS,
            MOD_CTRL,
            0,
            b"c",
        );
        let enc = encoder(false);
        assert_eq!(encode_legacy(&e, &enc), Some(vec![0x03]));
    }

    #[test]
    fn legacy_ctrl_alt_prefixes_c0_when_enabled() {
        let e = event(
            GhosttyKeyAction::GHOSTTY_KEY_ACTION_PRESS,
            MOD_CTRL | MOD_ALT,
            0,
            b"c",
        );
        let enc = encoder(true);
        assert_eq!(encode_legacy(&e, &enc), Some(vec![0x1b, 0x03]));
    }
}
