use std::os::raw::c_uchar;

#[repr(C)]
#[derive(Copy, Clone, Debug, Default)]
pub struct GhosttyColorRgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

pub type GhosttyColorPaletteIndex = c_uchar;

#[no_mangle]
pub extern "C" fn ghostty_color_rgb_get(
    color: GhosttyColorRgb,
    r: *mut u8,
    g: *mut u8,
    b: *mut u8,
) {
    unsafe {
        if !r.is_null() {
            *r = color.r;
        }
        if !g.is_null() {
            *g = color.g;
        }
        if !b.is_null() {
            *b = color.b;
        }
    }
}
