use std::{
    borrow::Cow,
    ffi::{c_char, CStr, CString},
    mem::{align_of, size_of},
    path::Path,
    slice,
};

use crate::error::{Error, Result};

/// Safely decode a fixed-size C `char[N]` array into a UTF-8 string (lossy).
/// Bounded by `buf.len()`, so an unterminated buffer can never over-read.
#[inline]
pub(crate) fn c_array_to_str(buf: &[c_char]) -> Cow<'_, str> {
    // SAFETY: `c_char` and `u8` both have size 1 and alignment 1.
    let bytes = unsafe { slice::from_raw_parts(buf.as_ptr() as *const u8, buf.len()) };
    let len = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..len])
}

/// Safely decode a nullable C string pointer into a borrowed UTF-8 string (lossy).
///
/// # Safety
/// If `ptr` is non-null, it must point to a valid NUL-terminated C string that
/// remains valid for `'a`.
#[inline]
pub(crate) unsafe fn c_ptr_to_str<'a>(ptr: *const c_char) -> Option<Cow<'a, str>> {
    if ptr.is_null() {
        None
    } else {
        Some(unsafe { CStr::from_ptr(ptr) }.to_string_lossy())
    }
}

/// Safely decode a nullable static C string pointer into `&'static str`.
///
/// # Safety
/// If `ptr` is non-null, it must point to a valid NUL-terminated static UTF-8 C string.
#[inline]
pub(crate) unsafe fn c_ptr_to_static_str(ptr: *const c_char) -> Option<&'static str> {
    if ptr.is_null() {
        None
    } else {
        unsafe { CStr::from_ptr(ptr) }.to_str().ok()
    }
}

/// Convert a filesystem `Path` to a `CString` for C APIs taking `const char*`.
pub(crate) fn path_to_cstring(path: &Path) -> Result<CString> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        CString::new(path.as_os_str().as_bytes()).map_err(|_| Error::InvalidPath)
    }
    #[cfg(not(unix))]
    {
        let s = path.to_str().ok_or(Error::InvalidPath)?;
        CString::new(s.as_bytes()).map_err(|_| Error::InvalidPath)
    }
}

/// Build a sound slice for one of LibRaw's raw pixel buffers (`raw_image`,
/// `color3_image`, `color4_image`, `float_image`, `float3_image`, `float4_image`).
///
/// LibRaw stores rows with byte stride `raw_pitch` (falling back to
/// `raw_width * size_of::<T>()` when `raw_pitch == 0`).
///
/// # Safety
/// If `ptr` is non-null, it must point to an active LibRaw raw buffer allocated
/// for at least `stride_elems * raw_height` elements of `T` valid for `'a`.
#[inline]
pub(crate) unsafe fn raw_slice_with_pitch<'a, T>(
    ptr: *const T,
    raw_width: u16,
    raw_height: u16,
    raw_pitch: u32,
) -> Option<&'a [T]> {
    if ptr.is_null() {
        return None;
    }
    if !(ptr as usize).is_multiple_of(align_of::<T>()) {
        return None;
    }
    let elem_size = size_of::<T>();
    let stride_elems = if raw_pitch != 0 && (raw_pitch as usize).is_multiple_of(elem_size) {
        (raw_pitch as usize) / elem_size
    } else {
        raw_width as usize
    };
    let len = stride_elems.checked_mul(raw_height as usize)?;
    if len == 0 {
        return None;
    }
    Some(unsafe { slice::from_raw_parts(ptr, len) })
}

/// Define a `#[repr(transparent)]` borrowed view over a `rsraw_sys` C struct.
macro_rules! transparent_view {
    ($(#[$meta:meta])* $vis:vis struct $name:ident($inner:ty);) => {
        $(#[$meta])*
        #[repr(transparent)]
        $vis struct $name($inner);

        impl $name {
            #[inline]
            #[allow(dead_code)]
            pub(crate) fn from_ref(inner: &$inner) -> &Self {
                // SAFETY: `Self` is `#[repr(transparent)]` over `$inner`.
                unsafe { &*(inner as *const $inner as *const Self) }
            }

            #[inline]
            #[allow(dead_code)]
            pub(crate) fn from_mut(inner: &mut $inner) -> &mut Self {
                // SAFETY: `Self` is `#[repr(transparent)]` over `$inner`.
                unsafe { &mut *(inner as *mut $inner as *mut Self) }
            }

            #[inline]
            #[allow(dead_code)]
            pub(crate) fn from_slice(inner: &[$inner]) -> &[Self] {
                // SAFETY: `Self` is `#[repr(transparent)]` over `$inner`.
                unsafe {
                    ::std::slice::from_raw_parts(inner.as_ptr() as *const Self, inner.len())
                }
            }

            #[inline]
            #[allow(dead_code)]
            pub(crate) fn from_array<const N: usize>(inner: &[$inner; N]) -> &[Self; N] {
                // SAFETY: `Self` is `#[repr(transparent)]` over `$inner`.
                unsafe { &*(inner as *const [$inner; N] as *const [Self; N]) }
            }
        }
    };
}

pub(crate) use transparent_view;

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    #[test]
    fn test_c_array_to_str_variants() {
        // Normal NUL-terminated string
        let mut buf = [0 as c_char; 8];
        for (d, &b) in buf.iter_mut().zip(b"Nikon\0".iter()) {
            *d = b as c_char;
        }
        assert_eq!(c_array_to_str(&buf), "Nikon");

        // Unterminated buffer must stop at buf.len() without over-reading
        let full = [b'A' as c_char; 4];
        assert_eq!(c_array_to_str(&full), "AAAA");

        // Empty buffer
        assert_eq!(c_array_to_str(&[]), "");

        // Invalid UTF-8 produces replacement character lossily
        let invalid = [0xffu8 as c_char, b'x' as c_char, 0 as c_char];
        assert_eq!(c_array_to_str(&invalid), "\u{FFFD}x");
    }

    #[test]
    fn test_c_ptr_helpers() {
        unsafe {
            assert_eq!(c_ptr_to_str(std::ptr::null()), None);
            assert_eq!(c_ptr_to_static_str(std::ptr::null()), None);

            let s = CString::new("hello").unwrap();
            assert_eq!(c_ptr_to_str(s.as_ptr()).as_deref(), Some("hello"));
            assert_eq!(c_ptr_to_static_str(c"static".as_ptr()), Some("static"));
        }
    }

    #[test]
    fn test_path_to_cstring() {
        let ok = path_to_cstring(Path::new("/tmp/test.arw")).unwrap();
        assert_eq!(ok.to_str().unwrap(), "/tmp/test.arw");
        assert_eq!(
            path_to_cstring(Path::new("bad\x00path")),
            Err(Error::InvalidPath)
        );
    }

    #[test]
    fn test_raw_slice_with_pitch() {
        let data = [1u16, 2, 3, 4, 5, 6, 7, 8];
        unsafe {
            assert!(raw_slice_with_pitch::<u16>(std::ptr::null(), 4, 2, 8).is_none());
            assert!(raw_slice_with_pitch(data.as_ptr(), 4, 0, 8).is_none());
            // Exact pitch
            let s = raw_slice_with_pitch(data.as_ptr(), 4, 2, 8).unwrap();
            assert_eq!(s.len(), 8);
            // Zero pitch falls back to raw_width
            let s2 = raw_slice_with_pitch(data.as_ptr(), 4, 2, 0).unwrap();
            assert_eq!(s2.len(), 8);
            // Unaligned pointer rejected
            let unaligned = (data.as_ptr() as *const u8).add(1) as *const u16;
            assert!(raw_slice_with_pitch(unaligned, 2, 1, 4).is_none());
        }
    }
}
