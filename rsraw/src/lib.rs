//! Safe, flat Rust bindings for LibRaw aligned 1:1 with its C/C++ headers.
//!
//! # Quick Start
//!
//! ```no_run
//! use rsraw::LibRaw;
//!
//! let mut lr = LibRaw::from_file("photo.ARW")?;
//! println!(
//!     "{} {} ({}x{})",
//!     lr.idata().make(),
//!     lr.idata().model(),
//!     lr.sizes().width(),
//!     lr.sizes().height(),
//! );
//!
//! lr.unpack()?;
//! lr.params_mut().set_output_bps(16);
//! lr.dcraw_process()?;
//! let img = lr.dcraw_make_mem_image()?;
//! println!("Processed {}x{} ({} bytes)", img.width(), img.height(), img.data_size());
//! # Ok::<(), rsraw::Error>(())
//! ```
//!
//! # Lifetime Safety
//!
//! [`LibRaw::open_buffer`] ties the input slice lifetime to `LibRaw<'buf>`, so
//! the raw file buffer cannot be dropped while LibRaw still references it:
//!
//! ```compile_fail
//! use rsraw::LibRaw;
//!
//! let lr = {
//!     let buf = vec![0u8; 64];
//!     LibRaw::from_buffer(&buf).unwrap()
//! };
//! drop(lr);
//! ```
//!
//! Borrowed pixel views (e.g. `rawdata().raw_image()`) borrow `&self`, so they
//! cannot outlive mutating calls such as `unpack()` or `recycle()`:
//!
//! ```compile_fail
//! use rsraw::LibRaw;
//!
//! let mut lr = LibRaw::new().unwrap();
//! let pixels = lr.rawdata().raw_image();
//! lr.recycle();
//! let _ = pixels;
//! ```

// Cross-platform FFI casts (`c_char`, `time_t`, and C enums whose underlying signedness
// differs between Unix and MSVC) are intentional.
#![allow(clippy::unnecessary_cast)]

mod callbacks;
pub mod consts;
mod data;
mod error;
mod makernotes;
mod metadata;
mod params;
mod processed;
mod util;

use std::{
    borrow::Cow,
    ffi::{c_void, CStr, CString},
    marker::PhantomData,
    mem,
    path::Path,
    ptr::{self, NonNull},
    slice,
};

use rsraw_sys as sys;

pub use callbacks::{DataErrorCallback, ExifParserCallback, ProgressCallback};
pub use consts::{ImageFormat, InternalThumbnailFormat, OpenBayerPattern, ThumbnailFormat};
pub use data::{
    Area, ColorData, DecoderInfo, DngColor, DngLens, DngLevels, DngRawOpcode, GpsInfo, ImageParams,
    ImageSizes, ImgOther, InternalOutputParams, MemImageFormat, NikonLens, P1Color, Ph1Data,
    RawData, RawInsetCrop, SensorHighSpeedCrop, Thumbnail, ThumbnailItem, ThumbsList,
};
pub use error::{Error, Result};
pub use makernotes::{
    AfInfoItem, CanonMakernotes, CommonMetadata, FujiInfo, HasselbladMakernotes, KodakMakernotes,
    Makernotes, NikonMakernotes, OlympusMakernotes, PanasonicMakernotes, PentaxMakernotes,
    PhaseOneMakernotes, RicohMakernotes, SamsungMakernotes, SonyInfo,
};
pub use metadata::{LensInfo, MakernotesLens, ShootingInfo};
pub use params::{OutputParams, RawUnpackParams};
pub use processed::ProcessedImage;

use callbacks::{
    data_error_trampoline, exif_parser_trampoline, progress_trampoline, CallbackState,
};
use util::{c_ptr_to_static_str, fits_allocation, path_to_cstring};

// ============================================================================
// Global LibRaw functions (`libraw.h`)
// ============================================================================

/// LibRaw version string (`libraw_version`).
pub fn version() -> &'static str {
    unsafe { c_ptr_to_static_str(sys::libraw_version()) }.unwrap_or("")
}

/// LibRaw numeric version (`libraw_versionNumber`).
pub fn version_number() -> i32 {
    unsafe { sys::libraw_versionNumber() }
}

/// LibRaw ABI version (`LibRaw::abi_version`).
pub fn abi_version() -> u32 {
    unsafe { sys::libraw_shim_abi_version() }
}

/// Compile-time/runtime capability bitmask (`libraw_capabilities`).
/// See [`consts::capabilities`].
pub fn capabilities() -> u32 {
    unsafe { sys::libraw_capabilities() }
}

/// Number of supported camera models (`libraw_cameraCount`).
pub fn camera_count() -> usize {
    unsafe { sys::libraw_cameraCount() }.max(0) as usize
}

/// List of supported camera model names (`libraw_cameraList`).
pub fn camera_list() -> Vec<&'static str> {
    let ptr = unsafe { sys::libraw_cameraList() };
    if ptr.is_null() {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(camera_count());
    let mut i = 0usize;
    loop {
        let entry = unsafe { *ptr.add(i) };
        if entry.is_null() {
            break;
        }
        if let Some(s) = unsafe { c_ptr_to_static_str(entry) } {
            out.push(s);
        }
        i += 1;
    }
    out
}

/// Map a [`consts::camera_maker`] index to a maker name (`LibRaw::cameramakeridx2maker`).
pub fn camera_maker_index_to_maker(maker: u32) -> Option<&'static str> {
    unsafe { c_ptr_to_static_str(sys::libraw_shim_cameramakeridx2maker(maker)) }
}

/// Human-readable error description (`libraw_strerror`).
pub fn strerror(code: i32) -> &'static str {
    unsafe { c_ptr_to_static_str(sys::libraw_strerror(code)) }.unwrap_or("unknown error")
}

/// Human-readable name for a [`consts::progress`] stage (`libraw_strprogress`).
pub fn strprogress(stage: u32) -> &'static str {
    unsafe { c_ptr_to_static_str(sys::libraw_strprogress(stage as sys::LibRaw_progress)) }
        .unwrap_or("unknown progress stage")
}

// ============================================================================
// OpenBayerParams
// ============================================================================

/// Parameters for [`LibRaw::open_bayer`] (mirrors `libraw_open_bayer`).
#[derive(Debug, Clone, Copy)]
pub struct OpenBayerParams {
    pub raw_width: u16,
    pub raw_height: u16,
    pub left_margin: u16,
    pub top_margin: u16,
    pub right_margin: u16,
    pub bottom_margin: u16,
    pub procflags: u8,
    pub bayer_pattern: OpenBayerPattern,
    pub unused_bits: u32,
    pub otherflags: u32,
    pub black_level: u32,
}

// ============================================================================
// LibRaw handle (`libraw_data_t*`)
// ============================================================================

/// Safe, flat handle owning a `libraw_data_t` instance (`libraw_init` / `libraw_close`).
///
/// The lifetime `'buf` tracks any borrowed input slice passed to [`open_buffer`](Self::open_buffer)
/// or [`open_bayer`](Self::open_bayer). Instances opened from files use `LibRaw<'static>`.
pub struct LibRaw<'buf> {
    raw: NonNull<sys::libraw_data_t>,
    // Backing storage for caller-owned `char*` path fields in `imgdata.params`.
    output_profile: Option<CString>,
    camera_profile: Option<CString>,
    bad_pixels: Option<CString>,
    dark_frame: Option<CString>,
    callbacks: CallbackState,
    _buf: PhantomData<&'buf [u8]>,
}

// SAFETY: A `LibRaw` instance owns its underlying C++ `LibRaw` object exclusively
// and may be moved across threads (LibRaw documents thread safety across distinct
// instances). It is intentionally NOT `Sync`.
unsafe impl Send for LibRaw<'_> {}

impl<'buf> LibRaw<'buf> {
    /// Allocate a new LibRaw processor with default flags (`libraw_init(0)`).
    pub fn new() -> Result<Self> {
        Self::with_flags(consts::constructor_flags::NONE)
    }

    /// Allocate a new LibRaw processor with [`consts::constructor_flags`] (`libraw_init(flags)`).
    pub fn with_flags(flags: u32) -> Result<Self> {
        let ptr = unsafe { sys::libraw_init(flags) };
        let raw = NonNull::new(ptr).ok_or(Error::InsufficientMemory)?;
        Ok(Self {
            raw,
            output_profile: None,
            camera_profile: None,
            bad_pixels: None,
            dark_frame: None,
            callbacks: CallbackState::default(),
            _buf: PhantomData,
        })
    }

    /// Convenience constructor: initialize and open a raw image from an in-memory slice.
    pub fn from_buffer(buf: &'buf [u8]) -> Result<Self> {
        let mut lr = Self::new()?;
        lr.open_buffer(buf)?;
        Ok(lr)
    }

    #[inline]
    fn as_ref(&self) -> &sys::libraw_data_t {
        unsafe { self.raw.as_ref() }
    }

    #[inline]
    fn as_mut(&mut self) -> &mut sys::libraw_data_t {
        unsafe { self.raw.as_mut() }
    }

    // ------------------------------------------------------------------------
    // Opening & lifecycle
    // ------------------------------------------------------------------------

    /// Open a raw file from disk (`libraw_open_wfile` on Windows MSVC, `libraw_open_file`
    /// elsewhere).
    ///
    /// LibRaw only defines `libraw_open_wfile` when `LIBRAW_WIN32_UNICODEPATHS` is set, which
    /// MSVC always enables but MinGW toolchains may not, so other Windows targets fall back to
    /// the narrow (ANSI code page) path API.
    ///
    /// On failure the instance is left recycled (as after [`recycle`](Self::recycle)), with no
    /// file open. LibRaw itself can keep a pointer to the stream it just deleted.
    pub fn open_file<P: AsRef<Path>>(&mut self, path: P) -> Result<()> {
        let path = path.as_ref();
        #[cfg(all(windows, target_env = "msvc"))]
        {
            use std::os::windows::ffi::OsStrExt;
            let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
            if wide.contains(&0) {
                return Err(Error::InvalidPath);
            }
            wide.push(0);
            Error::check(unsafe { sys::libraw_shim_open_wfile(self.raw.as_ptr(), wide.as_ptr()) })
        }
        #[cfg(not(all(windows, target_env = "msvc")))]
        {
            let cpath = path_to_cstring(path)?;
            Error::check(unsafe { sys::libraw_shim_open_file(self.raw.as_ptr(), cpath.as_ptr()) })
        }
    }

    /// Open a raw image from an in-memory byte slice (`libraw_open_buffer`).
    ///
    /// LibRaw keeps a pointer into `buf` until [`recycle_datastream`](Self::recycle_datastream),
    /// [`recycle`](Self::recycle), or drop; Rust's `'buf` lifetime enforces this safely.
    ///
    /// On failure the instance is left recycled, as with [`open_file`](Self::open_file).
    pub fn open_buffer(&mut self, buf: &'buf [u8]) -> Result<()> {
        Error::check(unsafe {
            sys::libraw_shim_open_buffer(
                self.raw.as_ptr(),
                buf.as_ptr() as *const c_void,
                buf.len(),
            )
        })
    }

    /// Open a raw Bayer dump buffer (`libraw_open_bayer`).
    ///
    /// Recycles the instance first, as the other opens do (LibRaw's `open_bayer` does not, and
    /// data decoded from a previous file would otherwise be described by the new sizes). On
    /// failure the instance is left recycled.
    pub fn open_bayer(&mut self, data: &'buf [u8], params: OpenBayerParams) -> Result<()> {
        let datalen = u32::try_from(data.len()).map_err(|_| Error::TooBig)?;
        Error::check(unsafe {
            sys::libraw_shim_open_bayer(
                self.raw.as_ptr(),
                data.as_ptr(),
                datalen,
                params.raw_width,
                params.raw_height,
                params.left_margin,
                params.top_margin,
                params.right_margin,
                params.bottom_margin,
                params.procflags,
                params.bayer_pattern as u8,
                params.unused_bits,
                params.otherflags,
                params.black_level,
            )
        })
    }

    /// Close the active datastream while retaining unpacked data (`libraw_recycle_datastream`).
    pub fn recycle_datastream(&mut self) {
        unsafe { sys::libraw_recycle_datastream(self.raw.as_ptr()) }
    }

    /// Free all allocated data and reset the instance for opening another file (`libraw_recycle`).
    pub fn recycle(&mut self) {
        unsafe { sys::libraw_recycle(self.raw.as_ptr()) }
    }

    /// Recycle the instance and release its `'buf` borrow, returning a `LibRaw<'static>`.
    pub fn into_recycled(mut self) -> LibRaw<'static> {
        self.recycle();
        // Move fields out without running Drop on `self`.
        let this = std::mem::ManuallyDrop::new(self);
        unsafe {
            LibRaw {
                raw: this.raw,
                output_profile: ptr::read(&this.output_profile),
                camera_profile: ptr::read(&this.camera_profile),
                bad_pixels: ptr::read(&this.bad_pixels),
                dark_frame: ptr::read(&this.dark_frame),
                callbacks: ptr::read(&this.callbacks),
                _buf: PhantomData,
            }
        }
    }

    // ------------------------------------------------------------------------
    // Unpacking & postprocessing
    // ------------------------------------------------------------------------

    /// Unpack raw sensor data into `rawdata` (`libraw_unpack`).
    pub fn unpack(&mut self) -> Result<()> {
        Error::check(unsafe { sys::libraw_unpack(self.raw.as_ptr()) })
    }

    /// Unpack the default thumbnail into `thumbnail` (`libraw_unpack_thumb`).
    ///
    /// On failure `thumbnail` is marked empty (`tlength == 0`, format unknown): LibRaw can
    /// fail after updating the size fields but not the buffer, or the other way round.
    pub fn unpack_thumb(&mut self) -> Result<()> {
        Error::check(unsafe { sys::libraw_shim_unpack_thumb(self.raw.as_ptr()) })
    }

    /// Unpack the `index`-th thumbnail from `thumbs_list` (`libraw_unpack_thumb_ex`).
    ///
    /// On failure `thumbnail` is marked empty, as with [`unpack_thumb`](Self::unpack_thumb).
    pub fn unpack_thumb_ex(&mut self, index: i32) -> Result<()> {
        Error::check(unsafe { sys::libraw_shim_unpack_thumb_ex(self.raw.as_ptr(), index) })
    }

    /// Subtract black level from raw data (`libraw_subtract_black`).
    pub fn subtract_black(&mut self) {
        unsafe { sys::libraw_subtract_black(self.raw.as_ptr()) }
    }

    /// Copy unpacked raw data into the 4-channel `image` buffer (`libraw_raw2image`).
    pub fn raw2image(&mut self) -> Result<()> {
        Error::check(unsafe { sys::libraw_raw2image(self.raw.as_ptr()) })
    }

    /// Like [`raw2image`](Self::raw2image) with explicit black-subtraction flag (`LibRaw::raw2image_ex`).
    pub fn raw2image_ex(&mut self, do_subtract_black: bool) -> Result<()> {
        Error::check(unsafe {
            sys::libraw_shim_raw2image_ex(self.raw.as_ptr(), i32::from(do_subtract_black))
        })
    }

    /// Free the 4-channel `image` buffer allocated by `raw2image`/`dcraw_process` (`libraw_free_image`).
    pub fn free_image(&mut self) {
        unsafe { sys::libraw_free_image(self.raw.as_ptr()) }
    }

    /// Compute final output dimensions in `sizes` without decoding (`libraw_adjust_sizes_info_only`).
    ///
    /// Returns [`Error::OutOfOrderCall`] while the `image` buffer is allocated (after
    /// [`raw2image`](Self::raw2image) or [`dcraw_process`](Self::dcraw_process)): LibRaw
    /// rewrites `iwidth`/`iheight` in place without resizing that buffer, which would make
    /// [`image`](Self::image) and [`copy_mem_image`](Self::copy_mem_image) read past its end.
    /// Call [`free_image`](Self::free_image) first.
    pub fn adjust_sizes_info_only(&mut self) -> Result<()> {
        if !self.as_ref().image.is_null() {
            return Err(Error::OutOfOrderCall);
        }
        Error::check(unsafe { sys::libraw_adjust_sizes_info_only(self.raw.as_ptr()) })
    }

    /// Adjust margins to a vendor raw inset crop (`libraw_adjust_to_raw_inset_crop`).
    /// Returns the 1-based index of the applied crop (`0` if none applied).
    ///
    /// Returns [`Error::OutOfOrderCall`] while the `image` buffer is allocated: LibRaw changes
    /// `width`/`height` without resizing it. Call [`free_image`](Self::free_image) first.
    pub fn adjust_to_raw_inset_crop(&mut self, mask: u32, maxcrop: f32) -> Result<i32> {
        if !self.as_ref().image.is_null() {
            return Err(Error::OutOfOrderCall);
        }
        let rc = unsafe { sys::libraw_adjust_to_raw_inset_crop(self.raw.as_ptr(), mask, maxcrop) };
        if rc < 0 {
            Err(Error::from_code(rc).unwrap_or(Error::Unknown(rc)))
        } else {
            Ok(rc)
        }
    }

    /// Adjust `color.maximum` based on `params.adjust_maximum_thr` (`LibRaw::adjust_maximum`).
    pub fn adjust_maximum(&mut self) -> Result<()> {
        Error::check(unsafe { sys::libraw_shim_adjust_maximum(self.raw.as_ptr()) })
    }

    /// Convert floating-point raw data to 16-bit integer raw data (`LibRaw::convertFloatToInt`).
    ///
    /// Fails with [`Error::TooBig`] when the converted data would exceed
    /// `max_raw_memory_mb`, or [`Error::InsufficientMemory`] if allocation fails.
    pub fn convert_float_to_int(&mut self, dmin: f32, dmax: f32, dtarget: f32) -> Result<()> {
        Error::check(unsafe {
            sys::libraw_shim_convert_float_to_int(self.raw.as_ptr(), dmin, dmax, dtarget)
        })
    }

    /// Run dcraw-compatible postprocessing pipeline (`libraw_dcraw_process`).
    ///
    /// The paths set with [`set_output_profile`](Self::set_output_profile),
    /// [`set_camera_profile`](Self::set_camera_profile), [`set_bad_pixels`](Self::set_bad_pixels)
    /// and [`set_dark_frame`](Self::set_dark_frame) are passed to LibRaw for this call only.
    pub fn dcraw_process(&mut self) -> Result<()> {
        self.set_path_params(true);
        let rc = unsafe { sys::libraw_dcraw_process(self.raw.as_ptr()) };
        self.set_path_params(false);
        Error::check(rc)
    }

    /// Point `params`' path fields at the owned strings (`bind`), or null them.
    ///
    /// They are bound only around `dcraw_process`, the one LibRaw call that reads them, so
    /// nothing done through [`params_mut`](Self::params_mut) (e.g. `mem::swap` with another
    /// instance's params) can leave LibRaw holding a pointer to strings it does not own.
    fn set_path_params(&mut self, bind: bool) {
        fn ptr(s: &Option<CString>, bind: bool) -> *mut std::ffi::c_char {
            match s {
                Some(s) if bind => s.as_ptr() as *mut _,
                _ => ptr::null_mut(),
            }
        }
        let (o, c, b, d) = (
            ptr(&self.output_profile, bind),
            ptr(&self.camera_profile, bind),
            ptr(&self.bad_pixels, bind),
            ptr(&self.dark_frame, bind),
        );
        let p = &mut self.as_mut().params;
        p.output_profile = o;
        p.camera_profile = c;
        p.bad_pixels = b;
        p.dark_frame = d;
    }

    /// Render the processed image into an owned [`ProcessedImage`] (`libraw_dcraw_make_mem_image`).
    ///
    /// Returns [`Error::InvalidParameter`] unless `output_bps` is 8 or 16, and
    /// [`Error::OutOfOrderCall`] if postprocessing stopped before the image has its final
    /// dimensions (see [`copy_mem_image`](Self::copy_mem_image)).
    pub fn dcraw_make_mem_image(&mut self) -> Result<ProcessedImage> {
        self.checked_mem_image_format()?;
        let mut errc: i32 = 0;
        let ptr = unsafe { sys::libraw_dcraw_make_mem_image(self.raw.as_ptr(), &mut errc) };
        if let Some(err) = Error::from_code(errc) {
            if !ptr.is_null() {
                unsafe { sys::libraw_dcraw_clear_mem(ptr) };
            }
            return Err(err);
        }
        let non_null = NonNull::new(ptr).ok_or(Error::InsufficientMemory)?;
        Ok(unsafe { ProcessedImage::from_raw(non_null) })
    }

    /// Render the unpacked thumbnail into an owned [`ProcessedImage`] (`libraw_dcraw_make_mem_thumb`).
    pub fn dcraw_make_mem_thumb(&mut self) -> Result<ProcessedImage> {
        let mut errc: i32 = 0;
        let ptr = unsafe { sys::libraw_dcraw_make_mem_thumb(self.raw.as_ptr(), &mut errc) };
        if let Some(err) = Error::from_code(errc) {
            if !ptr.is_null() {
                unsafe { sys::libraw_dcraw_clear_mem(ptr) };
            }
            return Err(err);
        }
        let non_null = NonNull::new(ptr).ok_or(Error::InsufficientMemory)?;
        Ok(unsafe { ProcessedImage::from_raw(non_null) })
    }

    /// Query dimensions and format that [`copy_mem_image`](Self::copy_mem_image) will write
    /// (`LibRaw::get_mem_image_format`).
    pub fn get_mem_image_format(&self) -> MemImageFormat {
        let (mut w, mut h, mut c, mut bps) = (0i32, 0i32, 0i32, 0i32);
        unsafe {
            sys::libraw_shim_get_mem_image_format(
                self.raw.as_ptr(),
                &mut w,
                &mut h,
                &mut c,
                &mut bps,
            );
        }
        MemImageFormat {
            width: w.max(0) as u32,
            height: h.max(0) as u32,
            colors: c.max(0) as u32,
            bps: bps.max(0) as u32,
        }
    }

    /// Copy the processed image directly into a caller-provided buffer (`LibRaw::copy_mem_image`).
    ///
    /// Validates that `stride` holds a full row, that `dst.len() >= stride * height`, and for
    /// 16-bit output that `dst` and `stride` are 2-byte aligned. Returns
    /// [`Error::InvalidParameter`] unless `output_bps` is 8 or 16, and
    /// [`Error::OutOfOrderCall`] if postprocessing stopped before the image has its final
    /// dimensions (e.g. cancelled between `PRE_INTERPOLATE` and `FUJI_ROTATE`).
    pub fn copy_mem_image(&mut self, dst: &mut [u8], stride: usize, bgr: bool) -> Result<()> {
        let fmt = self.checked_mem_image_format()?;
        let bytes_per_sample = (fmt.bps as usize) / 8;
        let row_bytes = (fmt.width as usize)
            .checked_mul(fmt.colors as usize)
            .and_then(|v| v.checked_mul(bytes_per_sample))
            .ok_or(Error::TooBig)?;
        if stride < row_bytes {
            return Err(Error::BufferTooSmall);
        }
        let total = stride
            .checked_mul(fmt.height as usize)
            .ok_or(Error::TooBig)?;
        if dst.len() < total {
            return Err(Error::BufferTooSmall);
        }
        if bytes_per_sample == 2
            && (!stride.is_multiple_of(2) || dst.as_ptr().align_offset(mem::align_of::<u16>()) != 0)
        {
            return Err(Error::InvalidParameter);
        }
        let stride_i32 = i32::try_from(stride).map_err(|_| Error::TooBig)?;
        Error::check(unsafe {
            sys::libraw_shim_copy_mem_image(
                self.raw.as_ptr(),
                dst.as_mut_ptr() as *mut c_void,
                stride_i32,
                i32::from(bgr),
            )
        })
    }

    /// The format `LibRaw::copy_mem_image` will write, checked against the image buffer.
    ///
    /// `copy_mem_image` and `dcraw_ppm_tiff_writer` read `sizes.height` rows of `sizes.width`
    /// pixels from `image` and write `idata.colors` samples of 1 or 2 bytes (2 for any
    /// `output_bps != 8`) per pixel, while callers size their buffers from
    /// `get_mem_image_format`, which predicts post-rotation dimensions until `FUJI_ROTATE` has
    /// run. So the stage must be reached, the prediction must match the real output, and the
    /// pixels read must fit the buffer LibRaw actually allocated (see [`image`](Self::image)).
    fn checked_mem_image_format(&self) -> Result<MemImageFormat> {
        let d = self.as_ref();
        if !matches!(d.params.output_bps, 8 | 16) {
            return Err(Error::InvalidParameter);
        }
        let (width, height) = self.image_dimensions().ok_or(Error::OutOfOrderCall)?;
        if (d.progress_flags & consts::progress::THUMB_MASK) < consts::progress::PRE_INTERPOLATE {
            return Err(Error::OutOfOrderCall);
        }
        let fmt = self.get_mem_image_format();
        let (out_width, out_height) = if d.sizes.flip & 4 != 0 {
            (height, width)
        } else {
            (width, height)
        };
        if fmt.width != out_width
            || fmt.height != out_height
            || !(1..=4).contains(&d.idata.colors)
            || fmt.colors != d.idata.colors as u32
        {
            return Err(Error::OutOfOrderCall);
        }
        Ok(fmt)
    }

    /// Write the processed image as PPM or TIFF (`libraw_dcraw_ppm_tiff_writer`).
    ///
    /// Returns [`Error::InvalidParameter`] unless `output_bps` is 8 or 16, and
    /// [`Error::OutOfOrderCall`] before postprocessing has reached `PRE_INTERPOLATE` (the
    /// writer reads `sizes.width * sizes.height` pixels, which e.g. a half-size
    /// [`raw2image`](Self::raw2image) buffer does not hold). `sizes.iwidth`/`iheight` are
    /// restored afterwards; LibRaw leaves them set to the output size.
    pub fn dcraw_ppm_tiff_writer<P: AsRef<Path>>(&mut self, path: P) -> Result<()> {
        self.checked_mem_image_format()?;
        let cpath = path_to_cstring(path.as_ref())?;
        Error::check(unsafe {
            sys::libraw_shim_dcraw_ppm_tiff_writer(self.raw.as_ptr(), cpath.as_ptr())
        })
    }

    /// Write the unpacked thumbnail to disk (`libraw_dcraw_thumb_writer`).
    pub fn dcraw_thumb_writer<P: AsRef<Path>>(&mut self, path: P) -> Result<()> {
        let cpath = path_to_cstring(path.as_ref())?;
        Error::check(unsafe { sys::libraw_dcraw_thumb_writer(self.raw.as_ptr(), cpath.as_ptr()) })
    }

    // ------------------------------------------------------------------------
    // Query & predicate helpers
    // ------------------------------------------------------------------------

    /// Name of the internal unpack function selected for this file (`libraw_unpack_function_name`).
    pub fn unpack_function_name(&self) -> &'static str {
        unsafe { c_ptr_to_static_str(sys::libraw_unpack_function_name(self.raw.as_ptr())) }
            .unwrap_or("")
    }

    /// Decoder name and capability flags (`libraw_get_decoder_info`).
    pub fn get_decoder_info(&self) -> Result<DecoderInfo> {
        let mut info = sys::libraw_decoder_info_t {
            decoder_name: ptr::null(),
            decoder_flags: 0,
        };
        Error::check(unsafe { sys::libraw_get_decoder_info(self.raw.as_ptr(), &mut info) })?;
        let decoder_name = unsafe { c_ptr_to_static_str(info.decoder_name) }.unwrap_or("");
        Ok(DecoderInfo {
            decoder_name,
            decoder_flags: info.decoder_flags,
        })
    }

    /// Color index (0..=3, or 6 for non-CFA) at `(row, col)` (`libraw_COLOR`).
    ///
    /// Negative coordinates are wrapped into the X-Trans 6x6 period first: LibRaw's `fcol`
    /// indexes its `xtrans` table with `(row + 6) % 6`, which goes out of bounds below -6.
    pub fn color_at(&self, row: i32, col: i32) -> i32 {
        let (row, col) = if self.as_ref().idata.filters == 9 {
            (row.rem_euclid(6), col.rem_euclid(6))
        } else {
            (row, col)
        };
        unsafe { sys::libraw_COLOR(self.raw.as_ptr(), row, col) }
    }

    /// Number of non-fatal data errors encountered during unpacking (`LibRaw::error_count`).
    pub fn error_count(&self) -> i32 {
        unsafe { sys::libraw_shim_error_count(self.raw.as_ptr()) }
    }

    /// Check whether a valid thumbnail exists within `max_size` bytes (`-1` for no limit)
    /// (`LibRaw::thumbOK`). Returns `Ok(true)` if OK, `Ok(false)` if not, or `Err` on error.
    pub fn thumb_ok(&mut self, max_size: i64) -> i32 {
        unsafe { sys::libraw_shim_thumb_ok(self.raw.as_ptr(), max_size) }
    }

    pub fn is_fuji_rotated(&self) -> bool {
        unsafe { sys::libraw_shim_is_fuji_rotated(self.raw.as_ptr()) != 0 }
    }

    pub fn is_sraw(&self) -> bool {
        unsafe { sys::libraw_shim_is_sraw(self.raw.as_ptr()) != 0 }
    }

    pub fn sraw_midpoint(&self) -> i32 {
        unsafe { sys::libraw_shim_sraw_midpoint(self.raw.as_ptr()) }
    }

    pub fn is_nikon_sraw(&self) -> bool {
        unsafe { sys::libraw_shim_is_nikon_sraw(self.raw.as_ptr()) != 0 }
    }

    pub fn is_coolscan_nef(&self) -> bool {
        unsafe { sys::libraw_shim_is_coolscan_nef(self.raw.as_ptr()) != 0 }
    }

    pub fn is_jpeg_thumb(&self) -> bool {
        unsafe { sys::libraw_shim_is_jpeg_thumb(self.raw.as_ptr()) != 0 }
    }

    pub fn is_floating_point(&self) -> bool {
        unsafe { sys::libraw_shim_is_floating_point(self.raw.as_ptr()) != 0 }
    }

    pub fn have_fpdata(&self) -> bool {
        unsafe { sys::libraw_shim_have_fpdata(self.raw.as_ptr()) != 0 }
    }

    /// Request fast cancellation of in-progress decoding/processing (`LibRaw::setCancelFlag`).
    pub fn set_cancel_flag(&mut self) {
        unsafe { sys::libraw_shim_set_cancel_flag(self.raw.as_ptr()) }
    }

    /// Clear the cancellation flag (`LibRaw::clearCancelFlag`).
    pub fn clear_cancel_flag(&mut self) {
        unsafe { sys::libraw_shim_clear_cancel_flag(self.raw.as_ptr()) }
    }

    // ------------------------------------------------------------------------
    // Safe owned path setters for `imgdata.params`
    // ------------------------------------------------------------------------

    /// Set `params.output_profile` (owned by this instance; passed to LibRaw during
    /// [`dcraw_process`](Self::dcraw_process)).
    pub fn set_output_profile<P: AsRef<Path>>(&mut self, path: Option<P>) -> Result<()> {
        self.output_profile = match path {
            Some(p) => Some(path_to_cstring(p.as_ref())?),
            None => None,
        };
        Ok(())
    }

    /// Set `params.camera_profile` (owned by this instance; passed to LibRaw during
    /// [`dcraw_process`](Self::dcraw_process)).
    pub fn set_camera_profile<P: AsRef<Path>>(&mut self, path: Option<P>) -> Result<()> {
        self.camera_profile = match path {
            Some(p) => Some(path_to_cstring(p.as_ref())?),
            None => None,
        };
        Ok(())
    }

    /// Set `params.bad_pixels` (owned by this instance; passed to LibRaw during
    /// [`dcraw_process`](Self::dcraw_process)).
    pub fn set_bad_pixels<P: AsRef<Path>>(&mut self, path: Option<P>) -> Result<()> {
        self.bad_pixels = match path {
            Some(p) => Some(path_to_cstring(p.as_ref())?),
            None => None,
        };
        Ok(())
    }

    /// Set `params.dark_frame` (owned by this instance; passed to LibRaw during
    /// [`dcraw_process`](Self::dcraw_process)).
    pub fn set_dark_frame<P: AsRef<Path>>(&mut self, path: Option<P>) -> Result<()> {
        self.dark_frame = match path {
            Some(p) => Some(path_to_cstring(p.as_ref())?),
            None => None,
        };
        Ok(())
    }

    /// Path set with [`set_output_profile`](Self::set_output_profile).
    pub fn output_profile(&self) -> Option<Cow<'_, str>> {
        self.output_profile.as_deref().map(CStr::to_string_lossy)
    }

    /// Path set with [`set_camera_profile`](Self::set_camera_profile).
    pub fn camera_profile(&self) -> Option<Cow<'_, str>> {
        self.camera_profile.as_deref().map(CStr::to_string_lossy)
    }

    /// Path set with [`set_bad_pixels`](Self::set_bad_pixels).
    pub fn bad_pixels(&self) -> Option<Cow<'_, str>> {
        self.bad_pixels.as_deref().map(CStr::to_string_lossy)
    }

    /// Path set with [`set_dark_frame`](Self::set_dark_frame).
    pub fn dark_frame(&self) -> Option<Cow<'_, str>> {
        self.dark_frame.as_deref().map(CStr::to_string_lossy)
    }

    // ------------------------------------------------------------------------
    // Safe C callbacks (`libraw_set_*_handler`)
    // ------------------------------------------------------------------------

    /// Register a progress callback (`libraw_set_progress_handler`).
    /// Returning `true` cancels processing with [`Error::CancelledByCallback`].
    pub fn set_progress_handler<F>(&mut self, callback: F)
    where
        F: FnMut(u32, i32, i32) -> bool + Send + 'static,
    {
        let mut boxed: Box<ProgressCallback> = Box::new(Box::new(callback));
        let ptr = (&mut *boxed) as *mut ProgressCallback as *mut c_void;
        self.callbacks.progress = Some(boxed);
        unsafe {
            sys::libraw_set_progress_handler(self.raw.as_ptr(), Some(progress_trampoline), ptr);
        }
    }

    /// Remove the progress callback.
    pub fn clear_progress_handler(&mut self) {
        unsafe {
            sys::libraw_set_progress_handler(self.raw.as_ptr(), None, ptr::null_mut());
        }
        self.callbacks.progress = None;
    }

    /// Register a data error callback (`libraw_set_dataerror_handler`).
    pub fn set_dataerror_handler<F>(&mut self, callback: F)
    where
        F: FnMut(Option<&str>, i64) + Send + 'static,
    {
        let mut boxed: Box<DataErrorCallback> = Box::new(Box::new(callback));
        let ptr = (&mut *boxed) as *mut DataErrorCallback as *mut c_void;
        self.callbacks.data_error = Some(boxed);
        unsafe {
            sys::libraw_set_dataerror_handler(self.raw.as_ptr(), Some(data_error_trampoline), ptr);
        }
    }

    /// Remove the data error callback.
    pub fn clear_dataerror_handler(&mut self) {
        unsafe {
            sys::libraw_set_dataerror_handler(self.raw.as_ptr(), None, ptr::null_mut());
        }
        self.callbacks.data_error = None;
    }

    /// Register an EXIF parser callback (`libraw_set_exifparser_handler`).
    pub fn set_exifparser_handler<F>(&mut self, callback: F)
    where
        F: FnMut(i32, i32, i32, u32, i64) + Send + 'static,
    {
        let mut boxed: Box<ExifParserCallback> = Box::new(Box::new(callback));
        let ptr = (&mut *boxed) as *mut ExifParserCallback as *mut c_void;
        self.callbacks.exif_parser = Some(boxed);
        unsafe {
            sys::libraw_set_exifparser_handler(
                self.raw.as_ptr(),
                Some(exif_parser_trampoline),
                ptr,
            );
        }
    }

    /// Remove the EXIF parser callback.
    pub fn clear_exifparser_handler(&mut self) {
        unsafe {
            sys::libraw_set_exifparser_handler(self.raw.as_ptr(), None, ptr::null_mut());
        }
        self.callbacks.exif_parser = None;
    }

    /// Register a makernotes parser callback (`libraw_set_makernotes_handler`).
    pub fn set_makernotes_handler<F>(&mut self, callback: F)
    where
        F: FnMut(i32, i32, i32, u32, i64) + Send + 'static,
    {
        let mut boxed: Box<ExifParserCallback> = Box::new(Box::new(callback));
        let ptr = (&mut *boxed) as *mut ExifParserCallback as *mut c_void;
        self.callbacks.makernotes_parser = Some(boxed);
        unsafe {
            sys::libraw_set_makernotes_handler(
                self.raw.as_ptr(),
                Some(exif_parser_trampoline),
                ptr,
            );
        }
    }

    /// Remove the makernotes parser callback.
    pub fn clear_makernotes_handler(&mut self) {
        unsafe {
            sys::libraw_set_makernotes_handler(self.raw.as_ptr(), None, ptr::null_mut());
        }
        self.callbacks.makernotes_parser = None;
    }

    // ------------------------------------------------------------------------
    // Top-level `libraw_data_t` field views
    // ------------------------------------------------------------------------

    /// 4-channel 16-bit working buffer (`imgdata.image`), row-major with the
    /// [`image_dimensions`](Self::image_dimensions) layout.
    /// Populated after [`raw2image`](Self::raw2image) or [`dcraw_process`](Self::dcraw_process).
    pub fn image(&self) -> Option<&[[u16; 4]]> {
        let (width, height) = self.image_dimensions()?;
        let len = width as usize * height as usize;
        // SAFETY: `image_dimensions` checked that `len` pixels fit the allocation.
        Some(unsafe { slice::from_raw_parts(self.as_ref().image, len) })
    }

    /// `(width, height)` of the pixels in the `image` buffer, or `None` if there is none.
    ///
    /// That is `sizes.iwidth x sizes.iheight` after [`raw2image`](Self::raw2image) (half size
    /// when shrinking), and `sizes.width x sizes.height` once [`dcraw_process`](Self::dcraw_process)
    /// has passed `PRE_INTERPOLATE` (which also covers Fuji rotation and pixel-aspect stretch,
    /// where LibRaw replaces the buffer and updates only `width`/`height`).
    ///
    /// The result is checked against the size of the buffer LibRaw actually allocated, so
    /// fields left stale by LibRaw give `None` rather than an out-of-bounds view.
    pub fn image_dimensions(&self) -> Option<(u32, u32)> {
        let d = self.as_ref();
        if d.image.is_null() {
            return None;
        }
        let interpolated =
            (d.progress_flags & consts::progress::THUMB_MASK) >= consts::progress::PRE_INTERPOLATE;
        let (width, height) = if interpolated {
            (d.sizes.width, d.sizes.height)
        } else {
            (d.sizes.iwidth, d.sizes.iheight)
        };
        let len = usize::from(width) * usize::from(height);
        // SAFETY: a non-null `image` is a block from LibRaw's memory manager.
        if len == 0 || !unsafe { fits_allocation(d.image as *const [u16; 4], len) } {
            return None;
        }
        Some((u32::from(width), u32::from(height)))
    }

    pub fn sizes(&self) -> &ImageSizes {
        ImageSizes::from_ref(&self.as_ref().sizes)
    }

    pub fn idata(&self) -> &ImageParams {
        ImageParams::from_ref(&self.as_ref().idata)
    }

    pub fn lens(&self) -> &LensInfo {
        LensInfo::from_ref(&self.as_ref().lens)
    }

    pub fn makernotes(&self) -> &Makernotes {
        Makernotes::from_ref(&self.as_ref().makernotes)
    }

    pub fn shootinginfo(&self) -> &ShootingInfo {
        ShootingInfo::from_ref(&self.as_ref().shootinginfo)
    }

    pub fn params(&self) -> &OutputParams {
        OutputParams::from_ref(&self.as_ref().params)
    }

    pub fn params_mut(&mut self) -> &mut OutputParams {
        OutputParams::from_mut(&mut self.as_mut().params)
    }

    pub fn rawparams(&self) -> &RawUnpackParams {
        RawUnpackParams::from_ref(&self.as_ref().rawparams)
    }

    pub fn rawparams_mut(&mut self) -> &mut RawUnpackParams {
        RawUnpackParams::from_mut(&mut self.as_mut().rawparams)
    }

    pub fn progress_flags(&self) -> u32 {
        self.as_ref().progress_flags
    }

    pub fn process_warnings(&self) -> u32 {
        self.as_ref().process_warnings
    }

    pub fn color(&self) -> &ColorData {
        ColorData::from_ref(&self.as_ref().color)
    }

    pub fn other(&self) -> &ImgOther {
        ImgOther::from_ref(&self.as_ref().other)
    }

    pub fn thumbnail(&self) -> &Thumbnail {
        Thumbnail::from_ref(&self.as_ref().thumbnail)
    }

    pub fn thumbs_list(&self) -> &ThumbsList {
        ThumbsList::from_ref(&self.as_ref().thumbs_list)
    }

    pub fn rawdata(&self) -> &RawData {
        RawData::from_ref(&self.as_ref().rawdata)
    }
}

impl LibRaw<'static> {
    /// Convenience constructor: initialize and open a raw file from disk.
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self> {
        let mut lr = Self::new()?;
        lr.open_file(path)?;
        Ok(lr)
    }
}

impl Drop for LibRaw<'_> {
    fn drop(&mut self) {
        unsafe {
            // Detach Rust-owned pointers and callbacks before destroying the C++ object.
            let p = &mut self.as_mut().params;
            p.output_profile = ptr::null_mut();
            p.camera_profile = ptr::null_mut();
            p.bad_pixels = ptr::null_mut();
            p.dark_frame = ptr::null_mut();

            sys::libraw_set_progress_handler(self.raw.as_ptr(), None, ptr::null_mut());
            sys::libraw_set_dataerror_handler(self.raw.as_ptr(), None, ptr::null_mut());
            sys::libraw_set_exifparser_handler(self.raw.as_ptr(), None, ptr::null_mut());
            sys::libraw_set_makernotes_handler(self.raw.as_ptr(), None, ptr::null_mut());

            sys::libraw_close(self.raw.as_ptr());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The allocation checks only protect anything if the C runtime answers.
    #[test]
    fn alloc_size_is_known_for_libraw_buffers() {
        let asset = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/assets/test-a7rm4.ARW");
        let mut lr = LibRaw::from_file(asset).unwrap();
        lr.params_mut().set_half_size(true);
        lr.unpack().unwrap();
        lr.unpack_thumb().unwrap();
        lr.raw2image().unwrap();
        let d = lr.as_ref();
        let pixels = usize::from(d.sizes.iwidth) * usize::from(d.sizes.iheight);
        let image = unsafe { util::alloc_capacity(d.image as *const [u16; 4]) };
        let thumb = unsafe { util::alloc_capacity(d.thumbnail.thumb as *const u8) };
        let raw = unsafe { util::alloc_capacity(d.rawdata.raw_alloc as *const u8) };
        if cfg!(any(
            target_os = "macos",
            target_os = "linux",
            target_os = "android",
            target_os = "freebsd",
            windows
        )) {
            assert!(image.unwrap() >= pixels);
            assert!(thumb.unwrap() >= d.thumbnail.tlength as usize);
            let raw_bytes = d.sizes.raw_pitch as usize * usize::from(d.sizes.raw_height);
            assert!(raw.unwrap() >= raw_bytes);
            // Less the memory manager's padding: near what LibRaw asked for (allocators
            // round large blocks up to whole pages).
            assert!(thumb.unwrap() < d.thumbnail.tlength as usize + 64 * 1024);
        }
        assert_eq!(unsafe { util::alloc_capacity::<u8>(ptr::null()) }, Some(0));
    }
}
