use std::{
    fmt::{self, Debug, Formatter},
    mem::align_of,
    ptr::NonNull,
    slice,
};

use rsraw_sys as sys;

use crate::consts::ImageFormat;

/// Owned wrapper around `libraw_processed_image_t`.
///
/// Returned by [`LibRaw::dcraw_make_mem_image`](crate::LibRaw::dcraw_make_mem_image) and
/// [`LibRaw::dcraw_make_mem_thumb`](crate::LibRaw::dcraw_make_mem_thumb), and automatically
/// freed with `libraw_dcraw_clear_mem` on drop.
pub struct ProcessedImage {
    raw: NonNull<sys::libraw_processed_image_t>,
}

// SAFETY: `libraw_processed_image_t` is an independent immutable heap allocation
// owned exclusively by `ProcessedImage`.
unsafe impl Send for ProcessedImage {}
unsafe impl Sync for ProcessedImage {}

impl ProcessedImage {
    /// # Safety
    /// `ptr` must be a valid non-null pointer allocated by `libraw_dcraw_make_mem_image`
    /// or `libraw_dcraw_make_mem_thumb`.
    pub(crate) unsafe fn from_raw(ptr: NonNull<sys::libraw_processed_image_t>) -> Self {
        Self { raw: ptr }
    }

    #[inline]
    fn as_ref(&self) -> &sys::libraw_processed_image_t {
        unsafe { self.raw.as_ref() }
    }

    /// Format of the image (`libraw_processed_image_t::type`).
    #[inline]
    pub fn image_type(&self) -> ImageFormat {
        ImageFormat::from_raw(self.as_ref().type_)
    }

    #[inline]
    pub fn width(&self) -> u16 {
        self.as_ref().width
    }

    #[inline]
    pub fn height(&self) -> u16 {
        self.as_ref().height
    }

    #[inline]
    pub fn colors(&self) -> u16 {
        self.as_ref().colors
    }

    #[inline]
    pub fn bits(&self) -> u16 {
        self.as_ref().bits
    }

    #[inline]
    pub fn data_size(&self) -> usize {
        self.as_ref().data_size as usize
    }

    /// Raw byte buffer (`data[0..data_size]`). Valid for all image formats
    /// (8-bit/16-bit bitmaps, JPEG, JPEG-XL, H265).
    #[inline]
    pub fn data(&self) -> &[u8] {
        let len = self.data_size();
        if len == 0 {
            return &[];
        }
        unsafe { slice::from_raw_parts(self.as_ref().data.as_ptr(), len) }
    }

    /// Native-endian 16-bit sample slice when `image_type() == ImageFormat::Bitmap`,
    /// `bits() == 16`, `data_size()` is even, and the buffer is 2-byte aligned.
    #[inline]
    pub fn data_u16(&self) -> Option<&[u16]> {
        if self.image_type() != ImageFormat::Bitmap || self.bits() != 16 {
            return None;
        }
        let byte_len = self.data_size();
        if !byte_len.is_multiple_of(2) {
            return None;
        }
        let ptr = self.as_ref().data.as_ptr();
        if !(ptr as usize).is_multiple_of(align_of::<u16>()) {
            return None;
        }
        if byte_len == 0 {
            return Some(&[]);
        }
        Some(unsafe { slice::from_raw_parts(ptr as *const u16, byte_len / 2) })
    }
}

impl Drop for ProcessedImage {
    fn drop(&mut self) {
        unsafe { sys::libraw_dcraw_clear_mem(self.raw.as_ptr()) }
    }
}

impl Debug for ProcessedImage {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("ProcessedImage")
            .field("type", &self.image_type())
            .field("width", &self.width())
            .field("height", &self.height())
            .field("colors", &self.colors())
            .field("bits", &self.bits())
            .field("data_size", &self.data_size())
            .finish()
    }
}
