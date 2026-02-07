use std::ffi::c_void;

#[no_mangle]
pub extern "C" fn ghostty_wasm_alloc_opaque() -> *mut *mut c_void {
    let layout = std::alloc::Layout::new::<*mut c_void>();
    unsafe { std::alloc::alloc(layout) as *mut *mut c_void }
}

#[no_mangle]
pub extern "C" fn ghostty_wasm_free_opaque(ptr: *mut *mut c_void) {
    if ptr.is_null() {
        return;
    }
    let layout = std::alloc::Layout::new::<*mut c_void>();
    unsafe { std::alloc::dealloc(ptr as *mut u8, layout) };
}

#[no_mangle]
pub extern "C" fn ghostty_wasm_alloc_u8_array(len: usize) -> *mut u8 {
    if len == 0 {
        return std::ptr::null_mut();
    }
    let layout = match std::alloc::Layout::array::<u8>(len) {
        Ok(layout) => layout,
        Err(_) => return std::ptr::null_mut(),
    };
    unsafe { std::alloc::alloc(layout) }
}

#[no_mangle]
pub extern "C" fn ghostty_wasm_free_u8_array(ptr: *mut u8, len: usize) {
    if ptr.is_null() || len == 0 {
        return;
    }
    let layout = match std::alloc::Layout::array::<u8>(len) {
        Ok(layout) => layout,
        Err(_) => return,
    };
    unsafe { std::alloc::dealloc(ptr, layout) };
}

#[no_mangle]
pub extern "C" fn ghostty_wasm_alloc_u16_array(len: usize) -> *mut u16 {
    if len == 0 {
        return std::ptr::null_mut();
    }
    let layout = match std::alloc::Layout::array::<u16>(len) {
        Ok(layout) => layout,
        Err(_) => return std::ptr::null_mut(),
    };
    unsafe { std::alloc::alloc(layout) as *mut u16 }
}

#[no_mangle]
pub extern "C" fn ghostty_wasm_free_u16_array(ptr: *mut u16, len: usize) {
    if ptr.is_null() || len == 0 {
        return;
    }
    let layout = match std::alloc::Layout::array::<u16>(len) {
        Ok(layout) => layout,
        Err(_) => return,
    };
    unsafe { std::alloc::dealloc(ptr as *mut u8, layout) };
}

#[no_mangle]
pub extern "C" fn ghostty_wasm_alloc_u8() -> *mut u8 {
    let layout = std::alloc::Layout::new::<u8>();
    unsafe { std::alloc::alloc(layout) }
}

#[no_mangle]
pub extern "C" fn ghostty_wasm_free_u8(ptr: *mut u8) {
    if ptr.is_null() {
        return;
    }
    let layout = std::alloc::Layout::new::<u8>();
    unsafe { std::alloc::dealloc(ptr, layout) };
}

#[no_mangle]
pub extern "C" fn ghostty_wasm_alloc_usize() -> *mut usize {
    let layout = std::alloc::Layout::new::<usize>();
    unsafe { std::alloc::alloc(layout) as *mut usize }
}

#[no_mangle]
pub extern "C" fn ghostty_wasm_free_usize(ptr: *mut usize) {
    if ptr.is_null() {
        return;
    }
    let layout = std::alloc::Layout::new::<usize>();
    unsafe { std::alloc::dealloc(ptr as *mut u8, layout) };
}
