#![allow(private_interfaces)]

use std::ffi::c_void;
use std::os::raw::c_char;

use crate::allocator::{AllocatorRef, GhosttyAllocator};
use crate::result::GhosttyResult;

const MAX_BUF: usize = 2048;

#[repr(i32)]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum GhosttyOscCommandType {
    GHOSTTY_OSC_COMMAND_INVALID = 0,
    GHOSTTY_OSC_COMMAND_CHANGE_WINDOW_TITLE = 1,
    GHOSTTY_OSC_COMMAND_CHANGE_WINDOW_ICON = 2,
    GHOSTTY_OSC_COMMAND_SEMANTIC_PROMPT = 3,
    GHOSTTY_OSC_COMMAND_CLIPBOARD_CONTENTS = 4,
    GHOSTTY_OSC_COMMAND_REPORT_PWD = 5,
    GHOSTTY_OSC_COMMAND_MOUSE_SHAPE = 6,
    GHOSTTY_OSC_COMMAND_COLOR_OPERATION = 7,
    GHOSTTY_OSC_COMMAND_KITTY_COLOR_PROTOCOL = 8,
    GHOSTTY_OSC_COMMAND_SHOW_DESKTOP_NOTIFICATION = 9,
    GHOSTTY_OSC_COMMAND_HYPERLINK_START = 10,
    GHOSTTY_OSC_COMMAND_HYPERLINK_END = 11,
    GHOSTTY_OSC_COMMAND_CONEMU_SLEEP = 12,
    GHOSTTY_OSC_COMMAND_CONEMU_SHOW_MESSAGE_BOX = 13,
    GHOSTTY_OSC_COMMAND_CONEMU_CHANGE_TAB_TITLE = 14,
    GHOSTTY_OSC_COMMAND_CONEMU_PROGRESS_REPORT = 15,
    GHOSTTY_OSC_COMMAND_CONEMU_WAIT_INPUT = 16,
    GHOSTTY_OSC_COMMAND_CONEMU_GUIMACRO = 17,
    GHOSTTY_OSC_COMMAND_CONEMU_RUN_PROCESS = 18,
    GHOSTTY_OSC_COMMAND_CONEMU_OUTPUT_ENVIRONMENT_VARIABLE = 19,
    GHOSTTY_OSC_COMMAND_CONEMU_XTERM_EMULATION = 20,
    GHOSTTY_OSC_COMMAND_CONEMU_COMMENT = 21,
    GHOSTTY_OSC_COMMAND_KITTY_TEXT_SIZING = 22,
}

#[repr(i32)]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum GhosttyOscCommandData {
    GHOSTTY_OSC_DATA_INVALID = 0,
    GHOSTTY_OSC_DATA_CHANGE_WINDOW_TITLE_STR = 1,
}

#[repr(C)]
struct GhosttyOscCommandInner {
    command_type: GhosttyOscCommandType,
    title_ptr: *const c_char,
}

pub type GhosttyOscCommand = *mut GhosttyOscCommandInner;

#[repr(C)]
struct GhosttyOscParserInner {
    allocator: *const GhosttyAllocator,
    buffer: [u8; MAX_BUF + 1],
    len: usize,
    heap_buf: Vec<u8>,
    command: GhosttyOscCommandInner,
}

pub type GhosttyOscParser = *mut GhosttyOscParserInner;

#[no_mangle]
pub extern "C" fn ghostty_osc_new(
    allocator: *const GhosttyAllocator,
    parser_out: *mut GhosttyOscParser,
) -> GhosttyResult {
    if parser_out.is_null() {
        return GhosttyResult::GHOSTTY_INVALID_VALUE;
    }

    let alloc = AllocatorRef::new(allocator);
    let ptr = unsafe { alloc.alloc_box::<GhosttyOscParserInner>() };
    if ptr.is_null() {
        return GhosttyResult::GHOSTTY_OUT_OF_MEMORY;
    }

    unsafe {
        *ptr = GhosttyOscParserInner {
            allocator,
            buffer: [0u8; MAX_BUF + 1],
            len: 0,
            heap_buf: Vec::new(),
            command: GhosttyOscCommandInner {
                command_type: GhosttyOscCommandType::GHOSTTY_OSC_COMMAND_INVALID,
                title_ptr: std::ptr::null(),
            },
        };
        *parser_out = ptr;
    }

    GhosttyResult::GHOSTTY_SUCCESS
}

#[no_mangle]
pub extern "C" fn ghostty_osc_free(parser: GhosttyOscParser) {
    if parser.is_null() {
        return;
    }
    unsafe {
        let alloc = AllocatorRef::new((*parser).allocator);
        alloc.free_box(parser);
    }
}

#[no_mangle]
pub extern "C" fn ghostty_osc_reset(parser: GhosttyOscParser) {
    if parser.is_null() {
        return;
    }
    unsafe {
        (*parser).len = 0;
        (*parser).heap_buf.clear();
        (*parser).command.command_type = GhosttyOscCommandType::GHOSTTY_OSC_COMMAND_INVALID;
        (*parser).command.title_ptr = std::ptr::null();
    }
}

#[no_mangle]
pub extern "C" fn ghostty_osc_next(parser: GhosttyOscParser, byte: u8) {
    if parser.is_null() {
        return;
    }
    unsafe {
        let p = &mut *parser;
        if !p.heap_buf.is_empty() {
            p.heap_buf.push(byte);
            return;
        }

        if p.len >= MAX_BUF {
            p.heap_buf.reserve(MAX_BUF + 128);
            p.heap_buf.extend_from_slice(&p.buffer[..p.len]);
            p.heap_buf.push(byte);
            return;
        }
        p.buffer[p.len] = byte;
        p.len += 1;
    }
}

#[no_mangle]
pub extern "C" fn ghostty_osc_end(parser: GhosttyOscParser, _terminator: u8) -> GhosttyOscCommand {
    if parser.is_null() {
        return std::ptr::null_mut();
    }
    unsafe {
        let p = &mut *parser;
        parse_command(p);
        &mut p.command as *mut GhosttyOscCommandInner
    }
}

#[no_mangle]
pub extern "C" fn ghostty_osc_command_type(command: GhosttyOscCommand) -> GhosttyOscCommandType {
    if command.is_null() {
        return GhosttyOscCommandType::GHOSTTY_OSC_COMMAND_INVALID;
    }
    unsafe { (*command).command_type }
}

#[no_mangle]
pub extern "C" fn ghostty_osc_command_data(
    command: GhosttyOscCommand,
    data: GhosttyOscCommandData,
    out: *mut c_void,
) -> bool {
    if command.is_null() || out.is_null() {
        return false;
    }
    unsafe {
        match data {
            GhosttyOscCommandData::GHOSTTY_OSC_DATA_CHANGE_WINDOW_TITLE_STR => {
                if (*command).command_type
                    == GhosttyOscCommandType::GHOSTTY_OSC_COMMAND_CHANGE_WINDOW_TITLE
                    && !(*command).title_ptr.is_null()
                {
                    let out_ptr = out as *mut *const c_char;
                    *out_ptr = (*command).title_ptr;
                    true
                } else {
                    false
                }
            }
            _ => false,
        }
    }
}

fn parse_command(parser: &mut GhosttyOscParserInner) {
    parser.command.command_type = GhosttyOscCommandType::GHOSTTY_OSC_COMMAND_INVALID;
    parser.command.title_ptr = std::ptr::null();

    let len = if parser.heap_buf.is_empty() {
        parser.len
    } else {
        parser.heap_buf.len()
    };
    if len == 0 {
        return;
    }

    let (sep_idx, payload_ptr, payload) = if parser.heap_buf.is_empty() {
        let bytes = &parser.buffer[..len];
        let sep_idx = match bytes.iter().position(|b| *b == b';') {
            Some(idx) => idx,
            None => return,
        };
        parser.buffer[len] = 0;
        let payload_start = sep_idx + 1;
        let payload = if payload_start <= len {
            &parser.buffer[payload_start..len]
        } else {
            &[]
        };
        let payload_ptr = unsafe { parser.buffer.as_ptr().add(payload_start) as *const c_char };
        (sep_idx, payload_ptr, payload)
    } else {
        let bytes = &parser.heap_buf[..len];
        let sep_idx = match bytes.iter().position(|b| *b == b';') {
            Some(idx) => idx,
            None => return,
        };
        if parser.heap_buf.last().copied() != Some(0) {
            parser.heap_buf.push(0);
        }
        let payload_start = sep_idx + 1;
        let payload = if payload_start <= len {
            &parser.heap_buf[payload_start..len]
        } else {
            &[]
        };
        let payload_ptr = unsafe { parser.heap_buf.as_ptr().add(payload_start) as *const c_char };
        (sep_idx, payload_ptr, payload)
    };

    let code = if parser.heap_buf.is_empty() {
        parse_u32(&parser.buffer[..sep_idx])
    } else {
        parse_u32(&parser.heap_buf[..sep_idx])
    };
    let Some(code) = code else {
        return;
    };

    parser.command.command_type = match code {
        0 | 2 => {
            parser.command.title_ptr = payload_ptr;
            GhosttyOscCommandType::GHOSTTY_OSC_COMMAND_CHANGE_WINDOW_TITLE
        }
        1 => GhosttyOscCommandType::GHOSTTY_OSC_COMMAND_CHANGE_WINDOW_ICON,
        3 => GhosttyOscCommandType::GHOSTTY_OSC_COMMAND_SEMANTIC_PROMPT,
        4 | 5 | 10..=19 | 104..=119 => GhosttyOscCommandType::GHOSTTY_OSC_COMMAND_COLOR_OPERATION,
        6 => GhosttyOscCommandType::GHOSTTY_OSC_COMMAND_MOUSE_SHAPE,
        7 => GhosttyOscCommandType::GHOSTTY_OSC_COMMAND_REPORT_PWD,
        8 => {
            if payload.is_empty() || payload.ends_with(b";") {
                GhosttyOscCommandType::GHOSTTY_OSC_COMMAND_HYPERLINK_END
            } else {
                GhosttyOscCommandType::GHOSTTY_OSC_COMMAND_HYPERLINK_START
            }
        }
        9 => parse_osc9(payload)
            .unwrap_or(GhosttyOscCommandType::GHOSTTY_OSC_COMMAND_SHOW_DESKTOP_NOTIFICATION),
        21 => GhosttyOscCommandType::GHOSTTY_OSC_COMMAND_KITTY_COLOR_PROTOCOL,
        22 => GhosttyOscCommandType::GHOSTTY_OSC_COMMAND_MOUSE_SHAPE,
        52 => GhosttyOscCommandType::GHOSTTY_OSC_COMMAND_CLIPBOARD_CONTENTS,
        66 => GhosttyOscCommandType::GHOSTTY_OSC_COMMAND_KITTY_TEXT_SIZING,
        133 => GhosttyOscCommandType::GHOSTTY_OSC_COMMAND_SEMANTIC_PROMPT,
        777 => GhosttyOscCommandType::GHOSTTY_OSC_COMMAND_SHOW_DESKTOP_NOTIFICATION,
        _ => GhosttyOscCommandType::GHOSTTY_OSC_COMMAND_INVALID,
    };
}

fn parse_u32(bytes: &[u8]) -> Option<u32> {
    if bytes.is_empty() {
        return None;
    }
    let mut value: u32 = 0;
    for &b in bytes {
        if b < b'0' || b > b'9' {
            return None;
        }
        value = value.saturating_mul(10).saturating_add((b - b'0') as u32);
    }
    Some(value)
}

fn parse_osc9(payload: &[u8]) -> Option<GhosttyOscCommandType> {
    let sep = payload.iter().position(|b| *b == b';');
    let Some(sep_idx) = sep else {
        return None;
    };
    let code = parse_u32(&payload[..sep_idx])?;
    match code {
        1 => Some(GhosttyOscCommandType::GHOSTTY_OSC_COMMAND_CONEMU_SLEEP),
        2 => Some(GhosttyOscCommandType::GHOSTTY_OSC_COMMAND_CONEMU_SHOW_MESSAGE_BOX),
        3 => Some(GhosttyOscCommandType::GHOSTTY_OSC_COMMAND_CONEMU_CHANGE_TAB_TITLE),
        4 => Some(GhosttyOscCommandType::GHOSTTY_OSC_COMMAND_CONEMU_PROGRESS_REPORT),
        5 => Some(GhosttyOscCommandType::GHOSTTY_OSC_COMMAND_CONEMU_WAIT_INPUT),
        6 => Some(GhosttyOscCommandType::GHOSTTY_OSC_COMMAND_CONEMU_GUIMACRO),
        7 => Some(GhosttyOscCommandType::GHOSTTY_OSC_COMMAND_CONEMU_RUN_PROCESS),
        8 => Some(GhosttyOscCommandType::GHOSTTY_OSC_COMMAND_CONEMU_OUTPUT_ENVIRONMENT_VARIABLE),
        10 => Some(GhosttyOscCommandType::GHOSTTY_OSC_COMMAND_CONEMU_XTERM_EMULATION),
        11 => Some(GhosttyOscCommandType::GHOSTTY_OSC_COMMAND_CONEMU_COMMENT),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::{c_void, CStr};

    use super::*;

    fn parse_bytes(bytes: &[u8]) -> (GhosttyOscParser, GhosttyOscCommand) {
        let mut parser: GhosttyOscParser = std::ptr::null_mut();
        assert_eq!(
            ghostty_osc_new(std::ptr::null(), &mut parser as *mut GhosttyOscParser),
            GhosttyResult::GHOSTTY_SUCCESS
        );
        for &b in bytes {
            ghostty_osc_next(parser, b);
        }
        let cmd = ghostty_osc_end(parser, 0x07);
        (parser, cmd)
    }

    #[test]
    fn change_window_title_basic() {
        let (parser, cmd) = parse_bytes(b"0;hello");
        assert_eq!(
            ghostty_osc_command_type(cmd),
            GhosttyOscCommandType::GHOSTTY_OSC_COMMAND_CHANGE_WINDOW_TITLE
        );

        let mut title_ptr: *const c_char = std::ptr::null();
        assert!(ghostty_osc_command_data(
            cmd,
            GhosttyOscCommandData::GHOSTTY_OSC_DATA_CHANGE_WINDOW_TITLE_STR,
            &mut title_ptr as *mut _ as *mut c_void,
        ));

        let title = unsafe { CStr::from_ptr(title_ptr) }
            .to_str()
            .expect("title should be valid utf-8");
        assert_eq!(title, "hello");
        ghostty_osc_free(parser);
    }

    #[test]
    fn change_window_title_over_max_buf() {
        let title = "a".repeat(MAX_BUF + 64);
        let mut seq = Vec::with_capacity(2 + title.len());
        seq.extend_from_slice(b"0;");
        seq.extend_from_slice(title.as_bytes());

        let (parser, cmd) = parse_bytes(&seq);
        assert_eq!(
            ghostty_osc_command_type(cmd),
            GhosttyOscCommandType::GHOSTTY_OSC_COMMAND_CHANGE_WINDOW_TITLE
        );

        let mut title_ptr: *const c_char = std::ptr::null();
        assert!(ghostty_osc_command_data(
            cmd,
            GhosttyOscCommandData::GHOSTTY_OSC_DATA_CHANGE_WINDOW_TITLE_STR,
            &mut title_ptr as *mut _ as *mut c_void,
        ));

        let parsed = unsafe { CStr::from_ptr(title_ptr) }
            .to_str()
            .expect("title should be valid utf-8");
        assert_eq!(parsed, title);
        ghostty_osc_free(parser);
    }
}
