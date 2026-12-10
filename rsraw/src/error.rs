use std::{
    error::Error as StdError,
    fmt::{self, Display, Formatter},
};

use rsraw_sys as sys;

use crate::util::c_ptr_to_static_str;

pub type Result<T> = std::result::Result<T, Error>;

/// Error returned by LibRaw operations.
///
/// Mirrors `enum LibRaw_errors` from `libraw_const.h` plus system `errno`
/// values returned by LibRaw C functions and Rust-side validation errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Unspecified,
    FileUnsupported,
    RequestForNonexistentImage,
    OutOfOrderCall,
    NoThumbnail,
    UnsupportedThumbnail,
    InputClosed,
    NotImplemented,
    RequestForNonexistentThumbnail,
    InsufficientMemory,
    Data,
    Io,
    CancelledByCallback,
    BadCrop,
    TooBig,
    MempoolOverflow,
    VersionMismatch,
    /// Positive system `errno` returned by LibRaw (e.g., `ENOENT`, `ENOMEM`, `EINVAL`).
    System(i32),
    /// Path could not be represented as a NUL-terminated C string.
    InvalidPath,
    /// Caller-supplied buffer was smaller than required.
    BufferTooSmall,
    /// A parameter or argument failed Rust-side validation before reaching LibRaw
    /// (for example `output_bps` other than 8 or 16, or a misaligned 16-bit buffer).
    InvalidParameter,
    /// Unrecognized LibRaw error code.
    Unknown(i32),
}

impl Error {
    /// Convert a raw LibRaw return code into `None` (on `LIBRAW_SUCCESS`) or `Some(Error)`.
    pub fn from_code(code: i32) -> Option<Self> {
        if code == sys::LibRaw_errors_LIBRAW_SUCCESS as i32 {
            return None;
        }
        if code > 0 {
            return Some(Self::System(code));
        }
        Some(match code {
            x if x == sys::LibRaw_errors_LIBRAW_UNSPECIFIED_ERROR as i32 => Self::Unspecified,
            x if x == sys::LibRaw_errors_LIBRAW_FILE_UNSUPPORTED as i32 => Self::FileUnsupported,
            x if x == sys::LibRaw_errors_LIBRAW_REQUEST_FOR_NONEXISTENT_IMAGE as i32 => {
                Self::RequestForNonexistentImage
            }
            x if x == sys::LibRaw_errors_LIBRAW_OUT_OF_ORDER_CALL as i32 => Self::OutOfOrderCall,
            x if x == sys::LibRaw_errors_LIBRAW_NO_THUMBNAIL as i32 => Self::NoThumbnail,
            x if x == sys::LibRaw_errors_LIBRAW_UNSUPPORTED_THUMBNAIL as i32 => {
                Self::UnsupportedThumbnail
            }
            x if x == sys::LibRaw_errors_LIBRAW_INPUT_CLOSED as i32 => Self::InputClosed,
            x if x == sys::LibRaw_errors_LIBRAW_NOT_IMPLEMENTED as i32 => Self::NotImplemented,
            x if x == sys::LibRaw_errors_LIBRAW_REQUEST_FOR_NONEXISTENT_THUMBNAIL as i32 => {
                Self::RequestForNonexistentThumbnail
            }
            x if x == sys::LibRaw_errors_LIBRAW_UNSUFFICIENT_MEMORY as i32 => {
                Self::InsufficientMemory
            }
            x if x == sys::LibRaw_errors_LIBRAW_DATA_ERROR as i32 => Self::Data,
            x if x == sys::LibRaw_errors_LIBRAW_IO_ERROR as i32 => Self::Io,
            x if x == sys::LibRaw_errors_LIBRAW_CANCELLED_BY_CALLBACK as i32 => {
                Self::CancelledByCallback
            }
            x if x == sys::LibRaw_errors_LIBRAW_BAD_CROP as i32 => Self::BadCrop,
            x if x == sys::LibRaw_errors_LIBRAW_TOO_BIG as i32 => Self::TooBig,
            x if x == sys::LibRaw_errors_LIBRAW_MEMPOOL_OVERFLOW as i32 => Self::MempoolOverflow,
            x if x == sys::LibRaw_errors_LIBRAW_VERSION_MISMATCH as i32 => Self::VersionMismatch,
            other => Self::Unknown(other),
        })
    }

    /// Check a raw LibRaw C API return code, returning `Ok(())` on `LIBRAW_SUCCESS`.
    #[inline]
    pub fn check(code: i32) -> Result<()> {
        match Self::from_code(code) {
            None => Ok(()),
            Some(err) => Err(err),
        }
    }

    /// Return the underlying LibRaw or `errno` integer code, if this error originated from C.
    pub fn code(&self) -> Option<i32> {
        Some(match *self {
            Self::Unspecified => sys::LibRaw_errors_LIBRAW_UNSPECIFIED_ERROR as i32,
            Self::FileUnsupported => sys::LibRaw_errors_LIBRAW_FILE_UNSUPPORTED as i32,
            Self::RequestForNonexistentImage => {
                sys::LibRaw_errors_LIBRAW_REQUEST_FOR_NONEXISTENT_IMAGE as i32
            }
            Self::OutOfOrderCall => sys::LibRaw_errors_LIBRAW_OUT_OF_ORDER_CALL as i32,
            Self::NoThumbnail => sys::LibRaw_errors_LIBRAW_NO_THUMBNAIL as i32,
            Self::UnsupportedThumbnail => sys::LibRaw_errors_LIBRAW_UNSUPPORTED_THUMBNAIL as i32,
            Self::InputClosed => sys::LibRaw_errors_LIBRAW_INPUT_CLOSED as i32,
            Self::NotImplemented => sys::LibRaw_errors_LIBRAW_NOT_IMPLEMENTED as i32,
            Self::RequestForNonexistentThumbnail => {
                sys::LibRaw_errors_LIBRAW_REQUEST_FOR_NONEXISTENT_THUMBNAIL as i32
            }
            Self::InsufficientMemory => sys::LibRaw_errors_LIBRAW_UNSUFFICIENT_MEMORY as i32,
            Self::Data => sys::LibRaw_errors_LIBRAW_DATA_ERROR as i32,
            Self::Io => sys::LibRaw_errors_LIBRAW_IO_ERROR as i32,
            Self::CancelledByCallback => sys::LibRaw_errors_LIBRAW_CANCELLED_BY_CALLBACK as i32,
            Self::BadCrop => sys::LibRaw_errors_LIBRAW_BAD_CROP as i32,
            Self::TooBig => sys::LibRaw_errors_LIBRAW_TOO_BIG as i32,
            Self::MempoolOverflow => sys::LibRaw_errors_LIBRAW_MEMPOOL_OVERFLOW as i32,
            Self::VersionMismatch => sys::LibRaw_errors_LIBRAW_VERSION_MISMATCH as i32,
            Self::System(errno) => errno,
            Self::Unknown(code) => code,
            Self::InvalidPath | Self::BufferTooSmall | Self::InvalidParameter => return None,
        })
    }

    /// Returns `true` for fatal LibRaw errors (`LIBRAW_FATAL_ERROR(ec): ec < -100000`).
    /// After a fatal error, processing of the current file cannot continue and
    /// `recycle()` should be called before reusing the `LibRaw` handle.
    #[inline]
    pub fn is_fatal(&self) -> bool {
        matches!(self.code(), Some(code) if code < -100_000)
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPath => write!(f, "invalid path for LibRaw C string"),
            Self::BufferTooSmall => write!(f, "destination buffer is too small"),
            Self::InvalidParameter => write!(f, "invalid parameter"),
            Self::System(errno) => {
                let io_err = std::io::Error::from_raw_os_error(*errno);
                write!(f, "libraw system error ({errno}): {io_err}")
            }
            other => {
                if let Some(code) = other.code() {
                    let msg = unsafe { c_ptr_to_static_str(sys::libraw_strerror(code)) }
                        .unwrap_or("unknown LibRaw error");
                    write!(f, "libraw error ({code}): {msg}")
                } else {
                    write!(f, "{other:?}")
                }
            }
        }
    }
}

impl StdError for Error {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_all_codes_roundtrip_and_display() {
        assert_eq!(Error::from_code(0), None);
        assert!(Error::check(0).is_ok());

        let non_fatal = [
            Error::Unspecified,
            Error::FileUnsupported,
            Error::RequestForNonexistentImage,
            Error::OutOfOrderCall,
            Error::NoThumbnail,
            Error::UnsupportedThumbnail,
            Error::InputClosed,
            Error::NotImplemented,
            Error::RequestForNonexistentThumbnail,
        ];
        for err in non_fatal {
            let code = err.code().unwrap();
            assert_eq!(Error::from_code(code), Some(err));
            assert_eq!(Error::check(code), Err(err));
            assert!(!err.is_fatal());
            assert!(!err.to_string().is_empty());
        }

        let fatal = [
            Error::InsufficientMemory,
            Error::Data,
            Error::Io,
            Error::CancelledByCallback,
            Error::BadCrop,
            Error::TooBig,
            Error::MempoolOverflow,
            Error::VersionMismatch,
        ];
        for err in fatal {
            let code = err.code().unwrap();
            assert_eq!(Error::from_code(code), Some(err));
            assert_eq!(Error::check(code), Err(err));
            assert!(err.is_fatal());
            assert!(!err.to_string().is_empty());
        }

        // System errno (positive)
        let sys_err = Error::from_code(2).unwrap();
        assert_eq!(sys_err, Error::System(2));
        assert_eq!(sys_err.code(), Some(2));
        assert!(!sys_err.is_fatal());
        assert!(sys_err.to_string().contains("system error"));

        // Unknown negative code
        let unk = Error::from_code(-4242).unwrap();
        assert_eq!(unk, Error::Unknown(-4242));
        assert_eq!(unk.code(), Some(-4242));
        assert!(!unk.is_fatal());
        assert!(!unk.to_string().is_empty());

        // Rust-side errors without LibRaw code
        assert_eq!(Error::InvalidPath.code(), None);
        assert!(!Error::InvalidPath.is_fatal());
        assert!(!Error::InvalidPath.to_string().is_empty());

        assert_eq!(Error::BufferTooSmall.code(), None);
        assert!(!Error::BufferTooSmall.is_fatal());
        assert!(!Error::BufferTooSmall.to_string().is_empty());
        assert_eq!(Error::InvalidParameter.code(), None);
        assert!(!Error::InvalidParameter.is_fatal());
        assert!(!Error::InvalidParameter.to_string().is_empty());
    }
}
