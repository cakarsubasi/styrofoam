use std::{ffi::CStr, ffi::c_char, slice};

use crate::StyResult;

// Like [slice::from_raw_parts], but also accepts a null pointer for empty slices
pub(crate) unsafe fn slice<'a, T>(ptr: *const T, len: u32) -> &'a [T] {
    if len == 0 {
        &[]
    } else {
        unsafe { slice::from_raw_parts(ptr, len as usize) }
    }
}

pub(crate) unsafe fn cstr<'a>(ptr: *const c_char) -> &'a CStr {
    unsafe { CStr::from_ptr(ptr) }
}

pub(crate) unsafe fn destroy_box<T>(ptr: *mut T) {
    if !ptr.is_null() {
        drop(unsafe { Box::from_raw(ptr) });
    }
}

// The Vulkan two call idiom: query the count with a null `p_out`, then fill the array
pub(crate) unsafe fn enumerate<T>(
    items: impl ExactSizeIterator<Item = T>,
    p_count: *mut u32,
    p_out: *mut T,
) -> StyResult {
    let available = items.len() as u32;
    if p_out.is_null() {
        unsafe { p_count.write(available) };
        return StyResult::Success;
    }
    let written = available.min(unsafe { p_count.read() });
    for (i, item) in items.take(written as usize).enumerate() {
        unsafe { p_out.add(i).write(item) };
    }
    unsafe { p_count.write(written) };
    if written < available {
        StyResult::Incomplete
    } else {
        StyResult::Success
    }
}
