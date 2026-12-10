use std::{
    ffi::{c_char, c_int, c_uint, c_void},
    panic::{catch_unwind, AssertUnwindSafe},
};

use rsraw_sys as sys;

use crate::util::c_ptr_to_str;

/// Callback invoked during LibRaw processing stages.
/// Return `true` to cancel processing (results in [`Error::CancelledByCallback`](crate::Error::CancelledByCallback)).
pub type ProgressCallback = Box<dyn FnMut(u32, i32, i32) -> bool + Send>;

/// Callback invoked when LibRaw encounters a data error while decoding.
pub type DataErrorCallback = Box<dyn FnMut(Option<&str>, i64) + Send>;

/// Callback invoked when LibRaw parses EXIF or makernote tags.
/// Arguments: `(tag, tag_type, len, byte_order, base_offset)`.
pub type ExifParserCallback = Box<dyn FnMut(i32, i32, i32, u32, i64) + Send>;

#[derive(Default)]
pub(crate) struct CallbackState {
    pub(crate) progress: Option<Box<ProgressCallback>>,
    pub(crate) data_error: Option<Box<DataErrorCallback>>,
    pub(crate) exif_parser: Option<Box<ExifParserCallback>>,
    pub(crate) makernotes_parser: Option<Box<ExifParserCallback>>,
}

pub(crate) unsafe extern "C" fn progress_trampoline(
    data: *mut c_void,
    stage: sys::LibRaw_progress,
    iteration: c_int,
    expected: c_int,
) -> c_int {
    if data.is_null() {
        return 0;
    }
    let cb = unsafe { &mut *(data as *mut ProgressCallback) };
    let res = catch_unwind(AssertUnwindSafe(|| cb(stage as u32, iteration, expected)));
    match res {
        Ok(cancel) => i32::from(cancel),
        // Never unwind across FFI; cancel processing cleanly if callback panicked.
        Err(_) => 1,
    }
}

pub(crate) unsafe extern "C" fn data_error_trampoline(
    data: *mut c_void,
    file: *const c_char,
    offset: sys::INT64,
) {
    if data.is_null() {
        return;
    }
    let cb = unsafe { &mut *(data as *mut DataErrorCallback) };
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let name = unsafe { c_ptr_to_str(file) };
        cb(name.as_deref(), offset);
    }));
}

pub(crate) unsafe extern "C" fn exif_parser_trampoline(
    context: *mut c_void,
    tag: c_int,
    tag_type: c_int,
    len: c_int,
    ord: c_uint,
    _ifp: *mut c_void,
    base: sys::INT64,
) {
    if context.is_null() {
        return;
    }
    let cb = unsafe { &mut *(context as *mut ExifParserCallback) };
    let _ = catch_unwind(AssertUnwindSafe(|| {
        cb(tag, tag_type, len, ord, base);
    }));
}
