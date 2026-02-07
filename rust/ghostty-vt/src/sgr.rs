#![allow(private_interfaces)]

use crate::allocator::{AllocatorRef, GhosttyAllocator};
use crate::color::{GhosttyColorPaletteIndex, GhosttyColorRgb};
use crate::result::GhosttyResult;

const MAX_PARAMS: usize = 24;

#[repr(i32)]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum GhosttySgrAttributeTag {
    GHOSTTY_SGR_ATTR_UNSET = 0,
    GHOSTTY_SGR_ATTR_UNKNOWN = 1,
    GHOSTTY_SGR_ATTR_BOLD = 2,
    GHOSTTY_SGR_ATTR_RESET_BOLD = 3,
    GHOSTTY_SGR_ATTR_ITALIC = 4,
    GHOSTTY_SGR_ATTR_RESET_ITALIC = 5,
    GHOSTTY_SGR_ATTR_FAINT = 6,
    GHOSTTY_SGR_ATTR_UNDERLINE = 7,
    GHOSTTY_SGR_ATTR_RESET_UNDERLINE = 8,
    GHOSTTY_SGR_ATTR_UNDERLINE_COLOR = 9,
    GHOSTTY_SGR_ATTR_UNDERLINE_COLOR_256 = 10,
    GHOSTTY_SGR_ATTR_RESET_UNDERLINE_COLOR = 11,
    GHOSTTY_SGR_ATTR_OVERLINE = 12,
    GHOSTTY_SGR_ATTR_RESET_OVERLINE = 13,
    GHOSTTY_SGR_ATTR_BLINK = 14,
    GHOSTTY_SGR_ATTR_RESET_BLINK = 15,
    GHOSTTY_SGR_ATTR_INVERSE = 16,
    GHOSTTY_SGR_ATTR_RESET_INVERSE = 17,
    GHOSTTY_SGR_ATTR_INVISIBLE = 18,
    GHOSTTY_SGR_ATTR_RESET_INVISIBLE = 19,
    GHOSTTY_SGR_ATTR_STRIKETHROUGH = 20,
    GHOSTTY_SGR_ATTR_RESET_STRIKETHROUGH = 21,
    GHOSTTY_SGR_ATTR_DIRECT_COLOR_FG = 22,
    GHOSTTY_SGR_ATTR_DIRECT_COLOR_BG = 23,
    GHOSTTY_SGR_ATTR_BG_8 = 24,
    GHOSTTY_SGR_ATTR_FG_8 = 25,
    GHOSTTY_SGR_ATTR_RESET_FG = 26,
    GHOSTTY_SGR_ATTR_RESET_BG = 27,
    GHOSTTY_SGR_ATTR_BRIGHT_BG_8 = 28,
    GHOSTTY_SGR_ATTR_BRIGHT_FG_8 = 29,
    GHOSTTY_SGR_ATTR_BG_256 = 30,
    GHOSTTY_SGR_ATTR_FG_256 = 31,
}

#[repr(i32)]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum GhosttySgrUnderline {
    GHOSTTY_SGR_UNDERLINE_NONE = 0,
    GHOSTTY_SGR_UNDERLINE_SINGLE = 1,
    GHOSTTY_SGR_UNDERLINE_DOUBLE = 2,
    GHOSTTY_SGR_UNDERLINE_CURLY = 3,
    GHOSTTY_SGR_UNDERLINE_DOTTED = 4,
    GHOSTTY_SGR_UNDERLINE_DASHED = 5,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Default)]
pub struct GhosttySgrUnknown {
    pub full_ptr: *const u16,
    pub full_len: usize,
    pub partial_ptr: *const u16,
    pub partial_len: usize,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub union GhosttySgrAttributeValue {
    pub unknown: GhosttySgrUnknown,
    pub underline: GhosttySgrUnderline,
    pub underline_color: GhosttyColorRgb,
    pub underline_color_256: GhosttyColorPaletteIndex,
    pub direct_color_fg: GhosttyColorRgb,
    pub direct_color_bg: GhosttyColorRgb,
    pub bg_8: GhosttyColorPaletteIndex,
    pub fg_8: GhosttyColorPaletteIndex,
    pub bright_bg_8: GhosttyColorPaletteIndex,
    pub bright_fg_8: GhosttyColorPaletteIndex,
    pub bg_256: GhosttyColorPaletteIndex,
    pub fg_256: GhosttyColorPaletteIndex,
    pub _padding: [u64; 8],
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct GhosttySgrAttribute {
    pub tag: GhosttySgrAttributeTag,
    pub value: GhosttySgrAttributeValue,
}

#[repr(C)]
struct GhosttySgrParserInner {
    params_ptr: *mut u16,
    params_len: usize,
    params_sep: SepList,
    idx: usize,
    allocator: *const GhosttyAllocator,
}

pub type GhosttySgrParser = *mut GhosttySgrParserInner;

#[derive(Copy, Clone, Default)]
struct SepList {
    bits: u32,
}

impl SepList {
    fn is_set(&self, idx: usize) -> bool {
        if idx >= MAX_PARAMS {
            return false;
        }
        (self.bits & (1u32 << idx)) != 0
    }

    fn set(&mut self, idx: usize) {
        if idx >= MAX_PARAMS {
            return;
        }
        self.bits |= 1u32 << idx;
    }
}

#[no_mangle]
pub extern "C" fn ghostty_sgr_new(
    allocator: *const GhosttyAllocator,
    parser_out: *mut GhosttySgrParser,
) -> GhosttyResult {
    if parser_out.is_null() {
        return GhosttyResult::GHOSTTY_INVALID_VALUE;
    }

    let alloc = AllocatorRef::new(allocator);
    let ptr = unsafe { alloc.alloc_box::<GhosttySgrParserInner>() };
    if ptr.is_null() {
        return GhosttyResult::GHOSTTY_OUT_OF_MEMORY;
    }

    unsafe {
        *ptr = GhosttySgrParserInner {
            params_ptr: std::ptr::null_mut(),
            params_len: 0,
            params_sep: SepList::default(),
            idx: 0,
            allocator,
        };
        *parser_out = ptr;
    }

    GhosttyResult::GHOSTTY_SUCCESS
}

#[no_mangle]
pub extern "C" fn ghostty_sgr_free(parser: GhosttySgrParser) {
    if parser.is_null() {
        return;
    }
    unsafe {
        let alloc = AllocatorRef::new((*parser).allocator);
        if !(*parser).params_ptr.is_null() && (*parser).params_len > 0 {
            let size = (*parser).params_len * std::mem::size_of::<u16>();
            alloc.free(
                (*parser).params_ptr as *mut u8,
                size,
                std::mem::align_of::<u16>(),
            );
        }
        alloc.free_box(parser);
    }
}

#[no_mangle]
pub extern "C" fn ghostty_sgr_reset(parser: GhosttySgrParser) {
    if parser.is_null() {
        return;
    }
    unsafe {
        (*parser).idx = 0;
    }
}

#[no_mangle]
pub extern "C" fn ghostty_sgr_set_params(
    parser: GhosttySgrParser,
    params: *const u16,
    separators: *const u8,
    len: usize,
) -> GhosttyResult {
    if parser.is_null() {
        return GhosttyResult::GHOSTTY_INVALID_VALUE;
    }
    if params.is_null() && len > 0 {
        return GhosttyResult::GHOSTTY_INVALID_VALUE;
    }
    if len > MAX_PARAMS {
        return GhosttyResult::GHOSTTY_INVALID_VALUE;
    }

    unsafe {
        let alloc = AllocatorRef::new((*parser).allocator);
        if !(*parser).params_ptr.is_null() && (*parser).params_len > 0 {
            let size = (*parser).params_len * std::mem::size_of::<u16>();
            alloc.free(
                (*parser).params_ptr as *mut u8,
                size,
                std::mem::align_of::<u16>(),
            );
            (*parser).params_ptr = std::ptr::null_mut();
            (*parser).params_len = 0;
        }

        if len > 0 {
            let size = len * std::mem::size_of::<u16>();
            let mem = alloc.alloc(size, std::mem::align_of::<u16>()) as *mut u16;
            if mem.is_null() {
                return GhosttyResult::GHOSTTY_OUT_OF_MEMORY;
            }
            std::ptr::copy_nonoverlapping(params, mem, len);
            (*parser).params_ptr = mem;
            (*parser).params_len = len;
        }

        let mut sep = SepList::default();
        if !separators.is_null() {
            let sep_slice = std::slice::from_raw_parts(separators, len);
            for (i, &ch) in sep_slice.iter().enumerate() {
                if ch == b':' {
                    sep.set(i);
                }
            }
        }
        (*parser).params_sep = sep;
        (*parser).idx = 0;
    }

    GhosttyResult::GHOSTTY_SUCCESS
}

#[no_mangle]
pub extern "C" fn ghostty_sgr_next(
    parser: GhosttySgrParser,
    attr_out: *mut GhosttySgrAttribute,
) -> bool {
    if parser.is_null() || attr_out.is_null() {
        return false;
    }

    unsafe {
        let parser_ref = &mut *parser;
        match next_attr(parser_ref) {
            Some(attr) => {
                *attr_out = attr;
                true
            }
            None => false,
        }
    }
}

#[no_mangle]
pub extern "C" fn ghostty_sgr_unknown_full(
    unknown: GhosttySgrUnknown,
    ptr_out: *mut *const u16,
) -> usize {
    if !ptr_out.is_null() {
        unsafe { *ptr_out = unknown.full_ptr };
    }
    unknown.full_len
}

#[no_mangle]
pub extern "C" fn ghostty_sgr_unknown_partial(
    unknown: GhosttySgrUnknown,
    ptr_out: *mut *const u16,
) -> usize {
    if !ptr_out.is_null() {
        unsafe { *ptr_out = unknown.partial_ptr };
    }
    unknown.partial_len
}

#[no_mangle]
pub extern "C" fn ghostty_sgr_attribute_tag(attr: GhosttySgrAttribute) -> GhosttySgrAttributeTag {
    attr.tag
}

#[no_mangle]
pub extern "C" fn ghostty_sgr_attribute_value(
    attr: *mut GhosttySgrAttribute,
) -> *mut GhosttySgrAttributeValue {
    if attr.is_null() {
        return std::ptr::null_mut();
    }
    unsafe { &mut (*attr).value as *mut GhosttySgrAttributeValue }
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn ghostty_wasm_alloc_sgr_attribute() -> *mut GhosttySgrAttribute {
    let layout = std::alloc::Layout::new::<GhosttySgrAttribute>();
    unsafe { std::alloc::alloc(layout) as *mut GhosttySgrAttribute }
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn ghostty_wasm_free_sgr_attribute(attr: *mut GhosttySgrAttribute) {
    if attr.is_null() {
        return;
    }
    let layout = std::alloc::Layout::new::<GhosttySgrAttribute>();
    unsafe { std::alloc::dealloc(attr as *mut u8, layout) };
}

fn next_attr(parser: &mut GhosttySgrParserInner) -> Option<GhosttySgrAttribute> {
    if parser.idx >= parser.params_len {
        let idx = parser.idx;
        parser.idx += 1;
        if idx == 0 {
            return Some(attr_simple(GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_UNSET));
        }
        return None;
    }

    let params = unsafe { std::slice::from_raw_parts(parser.params_ptr, parser.params_len) };
    let slice = &params[parser.idx..];
    let colon = parser.params_sep.is_set(parser.idx);
    parser.idx += 1;

    if slice.is_empty() {
        return None;
    }

    if colon {
        match slice[0] {
            4 | 38 | 48 | 58 => {}
            _ => {
                let start = parser.idx;
                while parser.params_sep.is_set(parser.idx) {
                    parser.idx += 1;
                }
                parser.idx += 1;
                let partial_len = std::cmp::min(parser.idx - start + 1, slice.len());
                return Some(attr_unknown(params, &slice[0..partial_len]));
            }
        }
    }

    let attr = match slice[0] {
        0 => Some(attr_simple(GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_UNSET)),
        1 => Some(attr_simple(GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_BOLD)),
        2 => Some(attr_simple(GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_FAINT)),
        3 => Some(attr_simple(GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_ITALIC)),
        4 => {
            if colon {
                if slice.len() < 2 || parser.is_colon() {
                    parser.consume_unknown_colon();
                    return Some(attr_unknown(params, slice));
                }

                parser.idx += 1;
                let underline = match slice[1] {
                    0 => GhosttySgrUnderline::GHOSTTY_SGR_UNDERLINE_NONE,
                    1 => GhosttySgrUnderline::GHOSTTY_SGR_UNDERLINE_SINGLE,
                    2 => GhosttySgrUnderline::GHOSTTY_SGR_UNDERLINE_DOUBLE,
                    3 => GhosttySgrUnderline::GHOSTTY_SGR_UNDERLINE_CURLY,
                    4 => GhosttySgrUnderline::GHOSTTY_SGR_UNDERLINE_DOTTED,
                    5 => GhosttySgrUnderline::GHOSTTY_SGR_UNDERLINE_DASHED,
                    _ => GhosttySgrUnderline::GHOSTTY_SGR_UNDERLINE_SINGLE,
                };
                return Some(attr_with_underline(underline));
            }
            Some(attr_with_underline(
                GhosttySgrUnderline::GHOSTTY_SGR_UNDERLINE_SINGLE,
            ))
        }
        5 | 6 => Some(attr_simple(GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_BLINK)),
        7 => Some(attr_simple(
            GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_INVERSE,
        )),
        8 => Some(attr_simple(
            GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_INVISIBLE,
        )),
        9 => Some(attr_simple(
            GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_STRIKETHROUGH,
        )),
        21 => Some(attr_with_underline(
            GhosttySgrUnderline::GHOSTTY_SGR_UNDERLINE_DOUBLE,
        )),
        22 => Some(attr_simple(
            GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_RESET_BOLD,
        )),
        23 => Some(attr_simple(
            GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_RESET_ITALIC,
        )),
        24 => Some(attr_with_underline(
            GhosttySgrUnderline::GHOSTTY_SGR_UNDERLINE_NONE,
        )),
        25 => Some(attr_simple(
            GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_RESET_BLINK,
        )),
        27 => Some(attr_simple(
            GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_RESET_INVERSE,
        )),
        28 => Some(attr_simple(
            GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_RESET_INVISIBLE,
        )),
        29 => Some(attr_simple(
            GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_RESET_STRIKETHROUGH,
        )),
        30..=37 => Some(attr_with_palette(
            GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_FG_8,
            (slice[0] - 30) as u8,
        )),
        38 => {
            if slice.len() >= 2 {
                match slice[1] {
                    2 => parse_direct_color(parser, slice, colon, true),
                    5 => {
                        if slice.len() >= 3 {
                            parser.idx += 2;
                            return Some(attr_with_palette(
                                GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_FG_256,
                                slice[2] as u8,
                            ));
                        }
                        None
                    }
                    _ => None,
                }
            } else {
                None
            }
        }
        39 => Some(attr_simple(
            GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_RESET_FG,
        )),
        40..=47 => Some(attr_with_palette(
            GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_BG_8,
            (slice[0] - 40) as u8,
        )),
        48 => {
            if slice.len() >= 2 {
                match slice[1] {
                    2 => parse_direct_color(parser, slice, colon, false),
                    5 => {
                        if slice.len() >= 3 {
                            parser.idx += 2;
                            return Some(attr_with_palette(
                                GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_BG_256,
                                slice[2] as u8,
                            ));
                        }
                        None
                    }
                    _ => None,
                }
            } else {
                None
            }
        }
        49 => Some(attr_simple(
            GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_RESET_BG,
        )),
        53 => Some(attr_simple(
            GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_OVERLINE,
        )),
        55 => Some(attr_simple(
            GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_RESET_OVERLINE,
        )),
        58 => {
            if slice.len() >= 2 {
                match slice[1] {
                    2 => parse_direct_color(parser, slice, colon, true).map(|mut attr| {
                        attr.tag =
                            wire_tag(GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_UNDERLINE_COLOR);
                        attr
                    }),
                    5 => {
                        if slice.len() >= 3 {
                            parser.idx += 2;
                            return Some(attr_with_palette(
                                GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_UNDERLINE_COLOR_256,
                                slice[2] as u8,
                            ));
                        }
                        None
                    }
                    _ => None,
                }
            } else {
                None
            }
        }
        59 => Some(attr_simple(
            GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_RESET_UNDERLINE_COLOR,
        )),
        90..=97 => Some(attr_with_palette(
            GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_BRIGHT_FG_8,
            (slice[0] - 82) as u8,
        )),
        100..=107 => Some(attr_with_palette(
            GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_BRIGHT_BG_8,
            (slice[0] - 92) as u8,
        )),
        _ => None,
    };

    if let Some(attr) = attr {
        return Some(attr);
    }

    Some(attr_unknown(params, slice))
}

fn attr_simple(tag: GhosttySgrAttributeTag) -> GhosttySgrAttribute {
    GhosttySgrAttribute {
        tag: wire_tag(tag),
        value: GhosttySgrAttributeValue {
            _padding: [0u64; 8],
        },
    }
}

fn attr_with_underline(underline: GhosttySgrUnderline) -> GhosttySgrAttribute {
    GhosttySgrAttribute {
        tag: wire_tag(GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_UNDERLINE),
        value: GhosttySgrAttributeValue { underline },
    }
}

fn attr_with_palette(tag: GhosttySgrAttributeTag, value: u8) -> GhosttySgrAttribute {
    let mut v = GhosttySgrAttributeValue {
        _padding: [0u64; 8],
    };
    match tag {
        GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_BG_8 => v.bg_8 = value,
        GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_FG_8 => v.fg_8 = value,
        GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_BRIGHT_BG_8 => v.bright_bg_8 = value,
        GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_BRIGHT_FG_8 => v.bright_fg_8 = value,
        GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_BG_256 => v.bg_256 = value,
        GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_FG_256 => v.fg_256 = value,
        GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_UNDERLINE_COLOR_256 => {
            v.underline_color_256 = value
        }
        _ => v.fg_8 = value,
    }
    GhosttySgrAttribute {
        tag: wire_tag(tag),
        value: v,
    }
}

fn attr_unknown(full: &[u16], partial: &[u16]) -> GhosttySgrAttribute {
    GhosttySgrAttribute {
        tag: wire_tag(GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_UNKNOWN),
        value: GhosttySgrAttributeValue {
            unknown: GhosttySgrUnknown {
                full_ptr: full.as_ptr(),
                full_len: full.len(),
                partial_ptr: partial.as_ptr(),
                partial_len: partial.len(),
            },
        },
    }
}

fn parse_direct_color(
    parser: &mut GhosttySgrParserInner,
    slice: &[u16],
    colon: bool,
    fg: bool,
) -> Option<GhosttySgrAttribute> {
    if slice.len() < 5 {
        return None;
    }

    if !colon {
        parser.idx += 4;
        let color = GhosttyColorRgb {
            r: slice[2] as u8,
            g: slice[3] as u8,
            b: slice[4] as u8,
        };
        return Some(attr_with_color(fg, color));
    }

    let count = parser.count_colon();
    match count {
        3 => {
            parser.idx += 4;
            let color = GhosttyColorRgb {
                r: slice[2] as u8,
                g: slice[3] as u8,
                b: slice[4] as u8,
            };
            Some(attr_with_color(fg, color))
        }
        4 => {
            parser.idx += 5;
            let color = GhosttyColorRgb {
                r: slice[3] as u8,
                g: slice[4] as u8,
                b: slice[5] as u8,
            };
            Some(attr_with_color(fg, color))
        }
        _ => {
            parser.consume_unknown_colon();
            None
        }
    }
}

fn attr_with_color(fg: bool, color: GhosttyColorRgb) -> GhosttySgrAttribute {
    if fg {
        GhosttySgrAttribute {
            tag: wire_tag(GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_DIRECT_COLOR_FG),
            value: GhosttySgrAttributeValue {
                direct_color_fg: color,
            },
        }
    } else {
        GhosttySgrAttribute {
            tag: wire_tag(GhosttySgrAttributeTag::GHOSTTY_SGR_ATTR_DIRECT_COLOR_BG),
            value: GhosttySgrAttributeValue {
                direct_color_bg: color,
            },
        }
    }
}

// Match the current Zig C ABI tag numbering used by src/terminal/c/sgr.zig.
// The published header has an extra RESET_UNDERLINE enum value, so tags after
// UNDERLINE are shifted by +1 there. We intentionally mirror Zig runtime values
// for byte-for-byte parity during the coexistence phase.
fn wire_tag(tag: GhosttySgrAttributeTag) -> GhosttySgrAttributeTag {
    let raw = tag as i32;
    let wire = if raw <= 7 { raw } else { raw - 1 };
    unsafe { std::mem::transmute(wire) }
}

impl GhosttySgrParserInner {
    fn is_colon(&self) -> bool {
        self.params_sep.is_set(self.idx)
    }

    fn count_colon(&self) -> usize {
        let mut count = 0;
        let mut idx = self.idx;
        while idx < self.params_len.saturating_sub(1) && self.params_sep.is_set(idx) {
            count += 1;
            idx += 1;
        }
        count
    }

    fn consume_unknown_colon(&mut self) {
        let count = self.count_colon();
        self.idx += count + 1;
    }
}
