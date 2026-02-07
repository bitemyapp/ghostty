use std::alloc::{alloc, dealloc, Layout};
use std::ffi::c_void;

#[repr(C)]
pub struct GhosttyAllocatorVtable {
    pub alloc: Option<
        unsafe extern "C" fn(
            ctx: *mut c_void,
            len: usize,
            alignment: u8,
            ret_addr: usize,
        ) -> *mut c_void,
    >,
    pub resize: Option<
        unsafe extern "C" fn(
            ctx: *mut c_void,
            memory: *mut c_void,
            memory_len: usize,
            alignment: u8,
            new_len: usize,
            ret_addr: usize,
        ) -> bool,
    >,
    pub remap: Option<
        unsafe extern "C" fn(
            ctx: *mut c_void,
            memory: *mut c_void,
            memory_len: usize,
            alignment: u8,
            new_len: usize,
            ret_addr: usize,
        ) -> *mut c_void,
    >,
    pub free: Option<
        unsafe extern "C" fn(
            ctx: *mut c_void,
            memory: *mut c_void,
            memory_len: usize,
            alignment: u8,
            ret_addr: usize,
        ) -> (),
    >,
}

#[repr(C)]
pub struct GhosttyAllocator {
    pub ctx: *mut c_void,
    pub vtable: *const GhosttyAllocatorVtable,
}

#[derive(Copy, Clone)]
pub struct AllocatorRef {
    ptr: *const GhosttyAllocator,
}

impl AllocatorRef {
    pub const fn new(ptr: *const GhosttyAllocator) -> Self {
        Self { ptr }
    }

    unsafe fn vtable(&self) -> Option<&GhosttyAllocatorVtable> {
        if self.ptr.is_null() {
            return None;
        }
        let vtable = (*self.ptr).vtable;
        if vtable.is_null() {
            return None;
        }
        Some(&*vtable)
    }

    pub unsafe fn alloc(&self, size: usize, align: usize) -> *mut u8 {
        if size == 0 {
            return std::ptr::null_mut();
        }
        if let Some(vtable) = self.vtable() {
            if let Some(alloc_fn) = vtable.alloc {
                return alloc_fn((*self.ptr).ctx, size, align as u8, 0) as *mut u8;
            }
        }
        default_alloc(size, align)
    }

    pub unsafe fn free(&self, ptr: *mut u8, size: usize, align: usize) {
        if ptr.is_null() {
            return;
        }
        if let Some(vtable) = self.vtable() {
            if let Some(free_fn) = vtable.free {
                free_fn((*self.ptr).ctx, ptr as *mut c_void, size, align as u8, 0);
                return;
            }
        }
        default_free(ptr, size, align)
    }

    pub unsafe fn alloc_box<T>(&self) -> *mut T {
        let size = std::mem::size_of::<T>();
        let align = std::mem::align_of::<T>();
        self.alloc(size, align) as *mut T
    }

    pub unsafe fn free_box<T>(&self, ptr: *mut T) {
        let size = std::mem::size_of::<T>();
        let align = std::mem::align_of::<T>();
        self.free(ptr as *mut u8, size, align);
    }
}

unsafe fn default_alloc(size: usize, align: usize) -> *mut u8 {
    let align = align.max(1);
    let layout = match Layout::from_size_align(size, align) {
        Ok(layout) => layout,
        Err(_) => return std::ptr::null_mut(),
    };
    unsafe { alloc(layout) }
}

unsafe fn default_free(ptr: *mut u8, size: usize, align: usize) {
    let align = align.max(1);
    let layout = match Layout::from_size_align(size, align) {
        Ok(layout) => layout,
        Err(_) => return,
    };
    unsafe { dealloc(ptr, layout) }
}
