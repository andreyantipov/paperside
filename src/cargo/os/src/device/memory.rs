//! Where the memory of our code comes from. Picco has 8 MB outside of the chip and little inside, which Wi-Fi and the
//! tasks need. By itself anything small would come from the inside, and an app that runs is made of many small things.

use std::alloc::{GlobalAlloc, Layout, System};
use std::ffi::c_void;

unsafe extern "C" {
    fn heap_caps_malloc(size: usize, kind: u32) -> *mut c_void;
    fn heap_caps_realloc(pointer: *mut c_void, size: usize, kind: u32) -> *mut c_void;
}

/// Of `esp_heap_caps.h`: memory outside of the chip that is read and written in bytes.
const OUTSIDE: u32 = 1 << 10 | 1 << 2;

struct Memory;

/// Only bytes go outside. Atomic instructions of this chip do not work there, and a lock or a counter of references is
/// never made of bytes.
const fn can_be_outside(layout: Layout) -> bool {
    layout.align() == 1
}

// SAFETY: `System` frees with `heap_caps_free`, which takes memory of any kind, and so does `heap_caps_realloc`.
unsafe impl GlobalAlloc for Memory {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if can_be_outside(layout) {
            let pointer = unsafe { heap_caps_malloc(layout.size(), OUTSIDE) };
            if !pointer.is_null() {
                return pointer.cast();
            }
        }
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        unsafe { System.dealloc(pointer, layout) }
    }
    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        if can_be_outside(layout) {
            let pointer = unsafe { heap_caps_realloc(pointer.cast(), size, OUTSIDE) };
            if !pointer.is_null() {
                return pointer.cast();
            }
        }
        unsafe { System.realloc(pointer, layout, size) }
    }
}

#[global_allocator]
static MEMORY: Memory = Memory;
