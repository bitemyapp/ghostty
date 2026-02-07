#[repr(i32)]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum GhosttyResult {
    GHOSTTY_SUCCESS = 0,
    GHOSTTY_OUT_OF_MEMORY = -1,
    GHOSTTY_INVALID_VALUE = -2,
}
