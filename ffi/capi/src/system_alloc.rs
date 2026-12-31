// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

#[cfg(not(test))]
#[global_allocator]
static GLOBAL: imp::SystemAlloc = imp::SystemAlloc;

/// Minimum alignment guaranteed by Win32 `HeapAlloc` (`MEMORY_ALLOCATION_ALIGNMENT`).
#[cfg(any(windows, test))]
const WINDOWS_MIN_ALIGN: usize = if cfg!(target_pointer_width = "64") {
    16
} else {
    8
};

/// Computes the total Win32 `HeapAlloc` size needed for an over-aligned allocation
/// storing the original raw pointer immediately before the returned aligned pointer.
#[cfg(any(windows, test))]
#[inline]
fn windows_aligned_total_size(size: usize, align: usize) -> Option<usize> {
    size.checked_add(align - 1)?
        .checked_add(core::mem::size_of::<*mut u8>())
}

/// Computes the byte offset from `raw_addr` to the first `align`-aligned address
/// that leaves at least `size_of::<*mut u8>()` bytes before it for the header.
#[cfg(any(windows, test))]
#[inline]
fn windows_align_offset(raw_addr: usize, align: usize) -> usize {
    let mask = align - 1;
    let header_end = raw_addr.wrapping_add(core::mem::size_of::<*mut u8>());
    let aligned = header_end.wrapping_add(mask) & !mask;
    aligned.wrapping_sub(raw_addr)
}

#[cfg(unix)]
mod imp {
    use core::alloc::{GlobalAlloc, Layout};
    use core::ffi::{c_int, c_void};
    use core::mem::size_of;
    use core::ptr;

    #[link(name = "c")]
    unsafe extern "C" {
        fn posix_memalign(memptr: *mut *mut c_void, alignment: usize, size: usize) -> c_int;
        fn free(ptr: *mut c_void);
    }

    pub(crate) struct SystemAlloc;

    // SAFETY: `posix_memalign` returns a pointer aligned to at least `layout.align()`
    // (rounded up to `size_of::<*mut c_void>()`, both powers of two) covering at least
    // `layout.size()` bytes, or a non-zero error code on failure; `free` releases it.
    unsafe impl GlobalAlloc for SystemAlloc {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            let mut ptr = ptr::null_mut();
            let align = layout.align().max(size_of::<*mut c_void>());
            // SAFETY: `align` is a power of two and a multiple of `size_of::<*mut c_void>()`.
            let ret = unsafe { posix_memalign(&raw mut ptr, align, layout.size()) };
            if ret == 0 {
                ptr.cast()
            } else {
                ptr::null_mut()
            }
        }

        unsafe fn dealloc(&self, ptr: *mut u8, _layout: Layout) {
            // SAFETY: `ptr` was allocated by `posix_memalign` via this allocator.
            unsafe { free(ptr.cast()) };
        }
    }
}

#[cfg(windows)]
mod imp {
    use super::{WINDOWS_MIN_ALIGN, windows_align_offset, windows_aligned_total_size};
    use core::alloc::{GlobalAlloc, Layout};
    use core::ffi::{c_int, c_void};
    use core::ptr;

    type Handle = *mut c_void;
    type Bool = c_int;
    type Dword = u32;

    const HEAP_ZERO_MEMORY: Dword = 0x0000_0008;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetProcessHeap() -> Handle;
        fn HeapAlloc(h_heap: Handle, dw_flags: Dword, dw_bytes: usize) -> *mut c_void;
        fn HeapReAlloc(
            h_heap: Handle,
            dw_flags: Dword,
            lp_mem: *mut c_void,
            dw_bytes: usize,
        ) -> *mut c_void;
        fn HeapFree(h_heap: Handle, dw_flags: Dword, lp_mem: *mut c_void) -> Bool;
    }

    pub(crate) struct SystemAlloc;

    impl SystemAlloc {
        unsafe fn alloc_with_flags(&self, layout: Layout, flags: Dword) -> *mut u8 {
            // SAFETY: `GetProcessHeap` is always safe to call and returns a handle or null.
            let heap = unsafe { GetProcessHeap() };
            if heap.is_null() {
                return ptr::null_mut();
            }

            if layout.align() <= WINDOWS_MIN_ALIGN {
                // SAFETY: `heap` is valid and non-null; `HeapAlloc` guarantees `WINDOWS_MIN_ALIGN`.
                return unsafe { HeapAlloc(heap, flags, layout.size()).cast() };
            }

            let Some(total) = windows_aligned_total_size(layout.size(), layout.align()) else {
                return ptr::null_mut();
            };
            // SAFETY: `heap` is valid and non-null.
            let raw = unsafe { HeapAlloc(heap, flags, total).cast::<u8>() };
            if raw.is_null() {
                return ptr::null_mut();
            }

            let offset = windows_align_offset(raw as usize, layout.align());
            // SAFETY: `offset` is at least `size_of::<*mut u8>()` and at most
            // `size_of::<*mut u8>() + layout.align() - 1`, so `aligned` is within the
            // allocated block with `layout.size()` bytes following it, and `aligned - size_of::<*mut u8>()`
            // is within the block and aligned for `*mut u8` since `layout.align() > WINDOWS_MIN_ALIGN >= size_of::<*mut u8>()`.
            unsafe {
                let aligned = raw.add(offset);
                aligned.cast::<*mut u8>().sub(1).write(raw);
                aligned
            }
        }
    }

    // SAFETY: Allocations respect `layout.align()` and `layout.size()` using Win32 `HeapAlloc`,
    // storing the original pointer immediately before over-aligned pointers so `dealloc` can
    // pass the original pointer to `HeapFree`.
    unsafe impl GlobalAlloc for SystemAlloc {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            // SAFETY: Caller upholds `GlobalAlloc::alloc` preconditions.
            unsafe { self.alloc_with_flags(layout, 0) }
        }

        unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
            // SAFETY: Caller upholds `GlobalAlloc::alloc_zeroed` preconditions.
            unsafe { self.alloc_with_flags(layout, HEAP_ZERO_MEMORY) }
        }

        unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
            // SAFETY: `GetProcessHeap` is always safe to call.
            let heap = unsafe { GetProcessHeap() };
            if heap.is_null() {
                return;
            }
            if layout.align() <= WINDOWS_MIN_ALIGN {
                // SAFETY: `ptr` was returned directly by `HeapAlloc` on the process heap.
                unsafe {
                    HeapFree(heap, 0, ptr.cast());
                }
            } else {
                // SAFETY: `alloc_with_flags` stored the raw `HeapAlloc` pointer right before `ptr`.
                unsafe {
                    let raw = ptr.cast::<*mut u8>().sub(1).read();
                    HeapFree(heap, 0, raw.cast());
                }
            }
        }

        unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
            if layout.align() <= WINDOWS_MIN_ALIGN {
                // SAFETY: `GetProcessHeap` is always safe to call.
                let heap = unsafe { GetProcessHeap() };
                if heap.is_null() {
                    return ptr::null_mut();
                }
                // SAFETY: `ptr` was returned directly by `HeapAlloc`, and `layout.align() <= WINDOWS_MIN_ALIGN`.
                return unsafe { HeapReAlloc(heap, 0, ptr.cast(), new_size).cast() };
            }

            let Ok(new_layout) = Layout::from_size_align(new_size, layout.align()) else {
                return ptr::null_mut();
            };
            // SAFETY: `new_layout` has non-zero size per `GlobalAlloc::realloc` contract.
            let new_ptr = unsafe { self.alloc(new_layout) };
            if !new_ptr.is_null() {
                // SAFETY: Both allocations are valid for at least `min(layout.size(), new_size)` bytes and do not overlap.
                unsafe {
                    ptr::copy_nonoverlapping(ptr, new_ptr, layout.size().min(new_size));
                    self.dealloc(ptr, layout);
                }
            }
            new_ptr
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::alloc::{GlobalAlloc, Layout};

    #[test]
    fn test_system_alloc_roundtrip() {
        let alloc = imp::SystemAlloc;
        for align in [1, 2, 4, 8, 16, 32, 64, 128, 256] {
            for size in [1, 7, 16, 64, 1024] {
                let layout = Layout::from_size_align(size, align).unwrap();
                unsafe {
                    let ptr = alloc.alloc(layout);
                    assert!(!ptr.is_null());
                    assert_eq!((ptr as usize) % align, 0);
                    core::ptr::write_bytes(ptr, 0xAB, size);

                    let new_size = size * 2;
                    let ptr = alloc.realloc(ptr, layout, new_size);
                    assert!(!ptr.is_null());
                    assert_eq!((ptr as usize) % align, 0);
                    let slice = core::slice::from_raw_parts(ptr, size);
                    assert!(slice.iter().all(|&b| b == 0xAB));

                    let new_layout = Layout::from_size_align(new_size, align).unwrap();
                    alloc.dealloc(ptr, new_layout);

                    let zptr = alloc.alloc_zeroed(layout);
                    assert!(!zptr.is_null());
                    assert_eq!((zptr as usize) % align, 0);
                    let zslice = core::slice::from_raw_parts(zptr, size);
                    assert!(zslice.iter().all(|&b| b == 0));
                    alloc.dealloc(zptr, layout);
                }
            }
        }
    }

    #[test]
    fn test_windows_overaligned_offset_math() {
        let ptr_size = core::mem::size_of::<*mut u8>();
        assert!(WINDOWS_MIN_ALIGN >= ptr_size);
        for align in [32usize, 64, 128, 256, 4096] {
            assert!(align > WINDOWS_MIN_ALIGN);
            for size in [1usize, 15, 64, 1000] {
                let total = windows_aligned_total_size(size, align).unwrap();
                for rem in 0..align {
                    let raw_addr = 0x10000usize + rem;
                    let offset = windows_align_offset(raw_addr, align);
                    let aligned_addr = raw_addr + offset;
                    assert_eq!(aligned_addr % align, 0);
                    assert!(offset >= ptr_size);
                    assert_eq!((aligned_addr - ptr_size) % ptr_size, 0);
                    assert!(offset + size <= total);
                }
            }
        }
        assert_eq!(windows_aligned_total_size(usize::MAX, 64), None);
    }
}
