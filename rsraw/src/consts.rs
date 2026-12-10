//! Constants and enums mirroring `libraw_const.h`.

use rsraw_sys as sys;

/// Image format stored inside [`ProcessedImage`](crate::ProcessedImage).
/// Mirrors `enum LibRaw_image_formats`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ImageFormat {
    Jpeg,
    Bitmap,
    JpegXl,
    H265,
    Unknown(u32),
}

impl ImageFormat {
    pub(crate) fn from_raw(raw: sys::LibRaw_image_formats) -> Self {
        match raw as u32 {
            x if x == sys::LibRaw_image_formats_LIBRAW_IMAGE_JPEG as u32 => Self::Jpeg,
            x if x == sys::LibRaw_image_formats_LIBRAW_IMAGE_BITMAP as u32 => Self::Bitmap,
            x if x == sys::LibRaw_image_formats_LIBRAW_IMAGE_JPEGXL as u32 => Self::JpegXl,
            x if x == sys::LibRaw_image_formats_LIBRAW_IMAGE_H265 as u32 => Self::H265,
            other => Self::Unknown(other),
        }
    }
}

/// Thumbnail format reported in [`Thumbnail`](crate::Thumbnail).
/// Mirrors `enum LibRaw_thumbnail_formats`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ThumbnailFormat {
    Unknown,
    Jpeg,
    Bitmap,
    Bitmap16,
    Layer,
    Rollei,
    H265,
    JpegXl,
    Other(u32),
}

impl ThumbnailFormat {
    pub(crate) fn from_raw(raw: sys::LibRaw_thumbnail_formats) -> Self {
        match raw as u32 {
            x if x == sys::LibRaw_thumbnail_formats_LIBRAW_THUMBNAIL_UNKNOWN as u32 => {
                Self::Unknown
            }
            x if x == sys::LibRaw_thumbnail_formats_LIBRAW_THUMBNAIL_JPEG as u32 => Self::Jpeg,
            x if x == sys::LibRaw_thumbnail_formats_LIBRAW_THUMBNAIL_BITMAP as u32 => Self::Bitmap,
            x if x == sys::LibRaw_thumbnail_formats_LIBRAW_THUMBNAIL_BITMAP16 as u32 => {
                Self::Bitmap16
            }
            x if x == sys::LibRaw_thumbnail_formats_LIBRAW_THUMBNAIL_LAYER as u32 => Self::Layer,
            x if x == sys::LibRaw_thumbnail_formats_LIBRAW_THUMBNAIL_ROLLEI as u32 => Self::Rollei,
            x if x == sys::LibRaw_thumbnail_formats_LIBRAW_THUMBNAIL_H265 as u32 => Self::H265,
            x if x == sys::LibRaw_thumbnail_formats_LIBRAW_THUMBNAIL_JPEGXL as u32 => Self::JpegXl,
            other => Self::Other(other),
        }
    }
}

/// Internal thumbnail format reported in [`ThumbnailItem`](crate::ThumbnailItem).
/// Mirrors `enum LibRaw_internal_thumbnail_formats`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InternalThumbnailFormat {
    Unknown,
    KodakThumb,
    KodakYcbcr,
    KodakRgb,
    Jpeg,
    Layer,
    Rollei,
    Ppm,
    Ppm16,
    X3f,
    DngYcbcr,
    JpegXl,
    Other(u32),
}

impl InternalThumbnailFormat {
    pub(crate) fn from_raw(raw: sys::LibRaw_internal_thumbnail_formats) -> Self {
        match raw as u32 {
            x if x
                == sys::LibRaw_internal_thumbnail_formats_LIBRAW_INTERNAL_THUMBNAIL_UNKNOWN
                    as u32 =>
            {
                Self::Unknown
            }
            x if x
                == sys::LibRaw_internal_thumbnail_formats_LIBRAW_INTERNAL_THUMBNAIL_KODAK_THUMB
                    as u32 =>
            {
                Self::KodakThumb
            }
            x if x
                == sys::LibRaw_internal_thumbnail_formats_LIBRAW_INTERNAL_THUMBNAIL_KODAK_YCBCR
                    as u32 =>
            {
                Self::KodakYcbcr
            }
            x if x
                == sys::LibRaw_internal_thumbnail_formats_LIBRAW_INTERNAL_THUMBNAIL_KODAK_RGB
                    as u32 =>
            {
                Self::KodakRgb
            }
            x if x
                == sys::LibRaw_internal_thumbnail_formats_LIBRAW_INTERNAL_THUMBNAIL_JPEG as u32 =>
            {
                Self::Jpeg
            }
            x if x
                == sys::LibRaw_internal_thumbnail_formats_LIBRAW_INTERNAL_THUMBNAIL_LAYER
                    as u32 =>
            {
                Self::Layer
            }
            x if x
                == sys::LibRaw_internal_thumbnail_formats_LIBRAW_INTERNAL_THUMBNAIL_ROLLEI
                    as u32 =>
            {
                Self::Rollei
            }
            x if x
                == sys::LibRaw_internal_thumbnail_formats_LIBRAW_INTERNAL_THUMBNAIL_PPM as u32 =>
            {
                Self::Ppm
            }
            x if x
                == sys::LibRaw_internal_thumbnail_formats_LIBRAW_INTERNAL_THUMBNAIL_PPM16
                    as u32 =>
            {
                Self::Ppm16
            }
            x if x
                == sys::LibRaw_internal_thumbnail_formats_LIBRAW_INTERNAL_THUMBNAIL_X3F as u32 =>
            {
                Self::X3f
            }
            x if x
                == sys::LibRaw_internal_thumbnail_formats_LIBRAW_INTERNAL_THUMBNAIL_DNG_YCBCR
                    as u32 =>
            {
                Self::DngYcbcr
            }
            x if x
                == sys::LibRaw_internal_thumbnail_formats_LIBRAW_INTERNAL_THUMBNAIL_JPEGXL
                    as u32 =>
            {
                Self::JpegXl
            }
            other => Self::Other(other),
        }
    }
}

/// Bayer filter pattern for [`LibRaw::open_bayer`](crate::LibRaw::open_bayer).
/// Mirrors `enum LibRaw_openbayer_patterns`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum OpenBayerPattern {
    Rggb = sys::LibRaw_openbayer_patterns_LIBRAW_OPENBAYER_RGGB as u8,
    Bggr = sys::LibRaw_openbayer_patterns_LIBRAW_OPENBAYER_BGGR as u8,
    Grbg = sys::LibRaw_openbayer_patterns_LIBRAW_OPENBAYER_GRBG as u8,
    Gbrg = sys::LibRaw_openbayer_patterns_LIBRAW_OPENBAYER_GBRG as u8,
}

/// Constants from `enum LibRaw_constructor_flags`.
pub mod constructor_flags {
    use rsraw_sys as sys;

    pub const NONE: u32 = sys::LibRaw_constructor_flags_LIBRAW_OPTIONS_NONE as u32;
    pub const NO_DATAERR_CALLBACK: u32 =
        sys::LibRaw_constructor_flags_LIBRAW_OPTIONS_NO_DATAERR_CALLBACK as u32;
}

/// Constants from `enum LibRaw_runtime_capabilities`.
pub mod capabilities {
    use rsraw_sys as sys;

    pub const RAWSPEED: u32 = sys::LibRaw_runtime_capabilities_LIBRAW_CAPS_RAWSPEED as u32;
    pub const DNGSDK: u32 = sys::LibRaw_runtime_capabilities_LIBRAW_CAPS_DNGSDK as u32;
    pub const GPRSDK: u32 = sys::LibRaw_runtime_capabilities_LIBRAW_CAPS_GPRSDK as u32;
    pub const UNICODEPATHS: u32 = sys::LibRaw_runtime_capabilities_LIBRAW_CAPS_UNICODEPATHS as u32;
    pub const X3FTOOLS: u32 = sys::LibRaw_runtime_capabilities_LIBRAW_CAPS_X3FTOOLS as u32;
    pub const RPI6BY9: u32 = sys::LibRaw_runtime_capabilities_LIBRAW_CAPS_RPI6BY9 as u32;
    pub const ZLIB: u32 = sys::LibRaw_runtime_capabilities_LIBRAW_CAPS_ZLIB as u32;
    pub const JPEG: u32 = sys::LibRaw_runtime_capabilities_LIBRAW_CAPS_JPEG as u32;
    pub const RAWSPEED3: u32 = sys::LibRaw_runtime_capabilities_LIBRAW_CAPS_RAWSPEED3 as u32;
    pub const RAWSPEED_BITS: u32 =
        sys::LibRaw_runtime_capabilities_LIBRAW_CAPS_RAWSPEED_BITS as u32;
}

/// Constants from `enum LibRaw_progress`.
pub mod progress {
    use rsraw_sys as sys;

    pub const START: u32 = sys::LibRaw_progress_LIBRAW_PROGRESS_START as u32;
    pub const OPEN: u32 = sys::LibRaw_progress_LIBRAW_PROGRESS_OPEN as u32;
    pub const IDENTIFY: u32 = sys::LibRaw_progress_LIBRAW_PROGRESS_IDENTIFY as u32;
    pub const SIZE_ADJUST: u32 = sys::LibRaw_progress_LIBRAW_PROGRESS_SIZE_ADJUST as u32;
    pub const LOAD_RAW: u32 = sys::LibRaw_progress_LIBRAW_PROGRESS_LOAD_RAW as u32;
    pub const RAW2_IMAGE: u32 = sys::LibRaw_progress_LIBRAW_PROGRESS_RAW2_IMAGE as u32;
    pub const REMOVE_ZEROES: u32 = sys::LibRaw_progress_LIBRAW_PROGRESS_REMOVE_ZEROES as u32;
    pub const BAD_PIXELS: u32 = sys::LibRaw_progress_LIBRAW_PROGRESS_BAD_PIXELS as u32;
    pub const DARK_FRAME: u32 = sys::LibRaw_progress_LIBRAW_PROGRESS_DARK_FRAME as u32;
    pub const FOVEON_INTERPOLATE: u32 =
        sys::LibRaw_progress_LIBRAW_PROGRESS_FOVEON_INTERPOLATE as u32;
    pub const SCALE_COLORS: u32 = sys::LibRaw_progress_LIBRAW_PROGRESS_SCALE_COLORS as u32;
    pub const PRE_INTERPOLATE: u32 = sys::LibRaw_progress_LIBRAW_PROGRESS_PRE_INTERPOLATE as u32;
    pub const INTERPOLATE: u32 = sys::LibRaw_progress_LIBRAW_PROGRESS_INTERPOLATE as u32;
    pub const MIX_GREEN: u32 = sys::LibRaw_progress_LIBRAW_PROGRESS_MIX_GREEN as u32;
    pub const MEDIAN_FILTER: u32 = sys::LibRaw_progress_LIBRAW_PROGRESS_MEDIAN_FILTER as u32;
    pub const HIGHLIGHTS: u32 = sys::LibRaw_progress_LIBRAW_PROGRESS_HIGHLIGHTS as u32;
    pub const FUJI_ROTATE: u32 = sys::LibRaw_progress_LIBRAW_PROGRESS_FUJI_ROTATE as u32;
    pub const FLIP: u32 = sys::LibRaw_progress_LIBRAW_PROGRESS_FLIP as u32;
    pub const APPLY_PROFILE: u32 = sys::LibRaw_progress_LIBRAW_PROGRESS_APPLY_PROFILE as u32;
    pub const CONVERT_RGB: u32 = sys::LibRaw_progress_LIBRAW_PROGRESS_CONVERT_RGB as u32;
    pub const STRETCH: u32 = sys::LibRaw_progress_LIBRAW_PROGRESS_STRETCH as u32;
    pub const THUMB_LOAD: u32 = sys::LibRaw_progress_LIBRAW_PROGRESS_THUMB_LOAD as u32;
    pub const THUMB_MASK: u32 = sys::LIBRAW_PROGRESS_THUMB_MASK;
}

/// Constants from `enum LibRaw_warnings`.
pub mod warnings {
    use rsraw_sys as sys;

    pub const NONE: u32 = sys::LibRaw_warnings_LIBRAW_WARN_NONE as u32;
    pub const BAD_CAMERA_WB: u32 = sys::LibRaw_warnings_LIBRAW_WARN_BAD_CAMERA_WB as u32;
    pub const NO_METADATA: u32 = sys::LibRaw_warnings_LIBRAW_WARN_NO_METADATA as u32;
    pub const NO_JPEGLIB: u32 = sys::LibRaw_warnings_LIBRAW_WARN_NO_JPEGLIB as u32;
    pub const NO_EMBEDDED_PROFILE: u32 = sys::LibRaw_warnings_LIBRAW_WARN_NO_EMBEDDED_PROFILE as u32;
    pub const NO_INPUT_PROFILE: u32 = sys::LibRaw_warnings_LIBRAW_WARN_NO_INPUT_PROFILE as u32;
    pub const BAD_OUTPUT_PROFILE: u32 = sys::LibRaw_warnings_LIBRAW_WARN_BAD_OUTPUT_PROFILE as u32;
    pub const NO_BADPIXELMAP: u32 = sys::LibRaw_warnings_LIBRAW_WARN_NO_BADPIXELMAP as u32;
    pub const BAD_DARKFRAME_FILE: u32 = sys::LibRaw_warnings_LIBRAW_WARN_BAD_DARKFRAME_FILE as u32;
    pub const BAD_DARKFRAME_DIM: u32 = sys::LibRaw_warnings_LIBRAW_WARN_BAD_DARKFRAME_DIM as u32;
    pub const RAWSPEED_PROBLEM: u32 = sys::LibRaw_warnings_LIBRAW_WARN_RAWSPEED_PROBLEM as u32;
    pub const RAWSPEED_UNSUPPORTED: u32 =
        sys::LibRaw_warnings_LIBRAW_WARN_RAWSPEED_UNSUPPORTED as u32;
    pub const RAWSPEED_PROCESSED: u32 = sys::LibRaw_warnings_LIBRAW_WARN_RAWSPEED_PROCESSED as u32;
    pub const FALLBACK_TO_AHD: u32 = sys::LibRaw_warnings_LIBRAW_WARN_FALLBACK_TO_AHD as u32;
    pub const PARSEFUJI_PROCESSED: u32 = sys::LibRaw_warnings_LIBRAW_WARN_PARSEFUJI_PROCESSED as u32;
    pub const DNGSDK_PROCESSED: u32 = sys::LibRaw_warnings_LIBRAW_WARN_DNGSDK_PROCESSED as u32;
    pub const DNG_IMAGES_REORDERED: u32 =
        sys::LibRaw_warnings_LIBRAW_WARN_DNG_IMAGES_REORDERED as u32;
    pub const DNG_STAGE2_APPLIED: u32 = sys::LibRaw_warnings_LIBRAW_WARN_DNG_STAGE2_APPLIED as u32;
    pub const DNG_STAGE3_APPLIED: u32 = sys::LibRaw_warnings_LIBRAW_WARN_DNG_STAGE3_APPLIED as u32;
    pub const RAWSPEED3_PROBLEM: u32 = sys::LibRaw_warnings_LIBRAW_WARN_RAWSPEED3_PROBLEM as u32;
    pub const RAWSPEED3_UNSUPPORTED: u32 =
        sys::LibRaw_warnings_LIBRAW_WARN_RAWSPEED3_UNSUPPORTED as u32;
    pub const RAWSPEED3_PROCESSED: u32 = sys::LibRaw_warnings_LIBRAW_WARN_RAWSPEED3_PROCESSED as u32;
    pub const RAWSPEED3_NOTLISTED: u32 = sys::LibRaw_warnings_LIBRAW_WARN_RAWSPEED3_NOTLISTED as u32;
    pub const VENDOR_CROP_SUGGESTED: u32 =
        sys::LibRaw_warnings_LIBRAW_WARN_VENDOR_CROP_SUGGESTED as u32;
    pub const DNG_NOT_PROCESSED: u32 = sys::LibRaw_warnings_LIBRAW_WARN_DNG_NOT_PROCESSED as u32;
    pub const DNG_NOT_PARSED: u32 = sys::LibRaw_warnings_LIBRAW_WARN_DNG_NOT_PARSED as u32;
}

/// Constants from `enum LibRaw_processing_options` (`rawparams.options`).
pub mod raw_options {
    use rsraw_sys as sys;

    pub const PENTAX_PS_ALLFRAMES: u32 =
        sys::LibRaw_processing_options_LIBRAW_RAWOPTIONS_PENTAX_PS_ALLFRAMES as u32;
    pub const CONVERTFLOAT_TO_INT: u32 =
        sys::LibRaw_processing_options_LIBRAW_RAWOPTIONS_CONVERTFLOAT_TO_INT as u32;
    pub const ARQ_SKIP_CHANNEL_SWAP: u32 =
        sys::LibRaw_processing_options_LIBRAW_RAWOPTIONS_ARQ_SKIP_CHANNEL_SWAP as u32;
    pub const NO_ROTATE_FOR_KODAK_THUMBNAILS: u32 =
        sys::LibRaw_processing_options_LIBRAW_RAWOPTIONS_NO_ROTATE_FOR_KODAK_THUMBNAILS as u32;
    pub const LEGACY_SAMSUNG3_DECODER: u32 =
        sys::LibRaw_processing_options_LIBRAW_RAWOPTIONS_LEGACY_SAMSUNG3_DECODER as u32;
    pub const USE_PPM16_THUMBS: u32 =
        sys::LibRaw_processing_options_LIBRAW_RAWOPTIONS_USE_PPM16_THUMBS as u32;
    pub const DONT_CHECK_DNG_ILLUMINANT: u32 =
        sys::LibRaw_processing_options_LIBRAW_RAWOPTIONS_DONT_CHECK_DNG_ILLUMINANT as u32;
    pub const DNGSDK_ZEROCOPY: u32 =
        sys::LibRaw_processing_options_LIBRAW_RAWOPTIONS_DNGSDK_ZEROCOPY as u32;
    pub const ZEROFILTERS_FOR_MONOCHROMETIFFS: u32 =
        sys::LibRaw_processing_options_LIBRAW_RAWOPTIONS_ZEROFILTERS_FOR_MONOCHROMETIFFS as u32;
    pub const DNG_ADD_ENHANCED: u32 =
        sys::LibRaw_processing_options_LIBRAW_RAWOPTIONS_DNG_ADD_ENHANCED as u32;
    pub const DNG_ADD_PREVIEWS: u32 =
        sys::LibRaw_processing_options_LIBRAW_RAWOPTIONS_DNG_ADD_PREVIEWS as u32;
    pub const DNG_PREFER_LARGEST_IMAGE: u32 =
        sys::LibRaw_processing_options_LIBRAW_RAWOPTIONS_DNG_PREFER_LARGEST_IMAGE as u32;
    pub const DNG_STAGE2: u32 = sys::LibRaw_processing_options_LIBRAW_RAWOPTIONS_DNG_STAGE2 as u32;
    pub const DNG_STAGE3: u32 = sys::LibRaw_processing_options_LIBRAW_RAWOPTIONS_DNG_STAGE3 as u32;
    pub const DNG_ALLOWSIZECHANGE: u32 =
        sys::LibRaw_processing_options_LIBRAW_RAWOPTIONS_DNG_ALLOWSIZECHANGE as u32;
    pub const DNG_DISABLEWBADJUST: u32 =
        sys::LibRaw_processing_options_LIBRAW_RAWOPTIONS_DNG_DISABLEWBADJUST as u32;
    pub const PROVIDE_NONSTANDARD_WB: u32 =
        sys::LibRaw_processing_options_LIBRAW_RAWOPTIONS_PROVIDE_NONSTANDARD_WB as u32;
    pub const CAMERAWB_FALLBACK_TO_DAYLIGHT: u32 =
        sys::LibRaw_processing_options_LIBRAW_RAWOPTIONS_CAMERAWB_FALLBACK_TO_DAYLIGHT as u32;
    pub const CHECK_THUMBNAILS_KNOWN_VENDORS: u32 =
        sys::LibRaw_processing_options_LIBRAW_RAWOPTIONS_CHECK_THUMBNAILS_KNOWN_VENDORS as u32;
    pub const CHECK_THUMBNAILS_ALL_VENDORS: u32 =
        sys::LibRaw_processing_options_LIBRAW_RAWOPTIONS_CHECK_THUMBNAILS_ALL_VENDORS as u32;
    pub const DNG_STAGE2_IFPRESENT: u32 =
        sys::LibRaw_processing_options_LIBRAW_RAWOPTIONS_DNG_STAGE2_IFPRESENT as u32;
    pub const DNG_STAGE3_IFPRESENT: u32 =
        sys::LibRaw_processing_options_LIBRAW_RAWOPTIONS_DNG_STAGE3_IFPRESENT as u32;
    pub const DNG_ADD_MASKS: u32 =
        sys::LibRaw_processing_options_LIBRAW_RAWOPTIONS_DNG_ADD_MASKS as u32;
    pub const CANON_IGNORE_MAKERNOTES_ROTATION: u32 =
        sys::LibRaw_processing_options_LIBRAW_RAWOPTIONS_CANON_IGNORE_MAKERNOTES_ROTATION as u32;
    pub const ALLOW_JPEGXL_PREVIEWS: u32 =
        sys::LibRaw_processing_options_LIBRAW_RAWOPTIONS_ALLOW_JPEGXL_PREVIEWS as u32;
    pub const CANON_CHECK_CAMERA_AUTO_ROTATION_MODE: u32 =
        sys::LibRaw_processing_options_LIBRAW_RAWOPTIONS_CANON_CHECK_CAMERA_AUTO_ROTATION_MODE
            as u32;
    pub const DNG_STAGE23_IFPRESENT_JPGJXL: u32 =
        sys::LibRaw_processing_options_LIBRAW_RAWOPTIONS_DNG_STAGE23_IFPRESENT_JPGJXL as u32;
    pub const CANON_CHECK_ASSHOT_CCT: u32 =
        sys::LibRaw_processing_options_LIBRAW_RAWOPTIONS_CANON_CHECK_ASSHOT_CCT as u32;
    pub const CR3_DYNAMIC_FRAME_LIMIT: u32 =
        sys::LibRaw_processing_options_LIBRAW_RAWOPTIONS_CR3_DYNAMIC_FRAME_LIMIT as u32;
    pub const PANASONIC_CROP_TO_USER_CROP: u32 =
        sys::LibRaw_processing_options_LIBRAW_RAWOPTIONS_PANASONIC_CROP_TO_USER_CROP as u32;
}

/// Constants from `enum LibRaw_rawspecial_t` (`rawparams.specials`).
pub mod raw_special {
    use rsraw_sys as sys;

    pub const SONYARW2_NONE: u32 = sys::LibRaw_rawspecial_t_LIBRAW_RAWSPECIAL_SONYARW2_NONE as u32;
    pub const SONYARW2_BASEONLY: u32 =
        sys::LibRaw_rawspecial_t_LIBRAW_RAWSPECIAL_SONYARW2_BASEONLY as u32;
    pub const SONYARW2_DELTAONLY: u32 =
        sys::LibRaw_rawspecial_t_LIBRAW_RAWSPECIAL_SONYARW2_DELTAONLY as u32;
    pub const SONYARW2_DELTAZEROBASE: u32 =
        sys::LibRaw_rawspecial_t_LIBRAW_RAWSPECIAL_SONYARW2_DELTAZEROBASE as u32;
    pub const SONYARW2_DELTATOVALUE: u32 =
        sys::LibRaw_rawspecial_t_LIBRAW_RAWSPECIAL_SONYARW2_DELTATOVALUE as u32;
    pub const SONYARW2_ALLFLAGS: u32 =
        sys::LibRaw_rawspecial_t_LIBRAW_RAWSPECIAL_SONYARW2_ALLFLAGS as u32;
    pub const NODP2Q_INTERPOLATERG: u32 =
        sys::LibRaw_rawspecial_t_LIBRAW_RAWSPECIAL_NODP2Q_INTERPOLATERG as u32;
    pub const NODP2Q_INTERPOLATEAF: u32 =
        sys::LibRaw_rawspecial_t_LIBRAW_RAWSPECIAL_NODP2Q_INTERPOLATEAF as u32;
    pub const SRAW_NO_RGB: u32 = sys::LibRaw_rawspecial_t_LIBRAW_RAWSPECIAL_SRAW_NO_RGB as u32;
    pub const SRAW_NO_INTERPOLATE: u32 =
        sys::LibRaw_rawspecial_t_LIBRAW_RAWSPECIAL_SRAW_NO_INTERPOLATE as u32;
}

/// Constants from `enum LibRaw_rawspeed_bits_t`.
pub mod rawspeed_bits {
    use rsraw_sys as sys;

    pub const V1_USE: u32 = sys::LibRaw_rawspeed_bits_t_LIBRAW_RAWSPEEDV1_USE as u32;
    pub const V1_FAILONUNKNOWN: u32 =
        sys::LibRaw_rawspeed_bits_t_LIBRAW_RAWSPEEDV1_FAILONUNKNOWN as u32;
    pub const V1_IGNOREERRORS: u32 =
        sys::LibRaw_rawspeed_bits_t_LIBRAW_RAWSPEEDV1_IGNOREERRORS as u32;
    pub const V3_USE: u32 = sys::LibRaw_rawspeed_bits_t_LIBRAW_RAWSPEEDV3_USE as u32;
    pub const V3_FAILONUNKNOWN: u32 =
        sys::LibRaw_rawspeed_bits_t_LIBRAW_RAWSPEEDV3_FAILONUNKNOWN as u32;
    pub const V3_IGNOREERRORS: u32 =
        sys::LibRaw_rawspeed_bits_t_LIBRAW_RAWSPEEDV3_IGNOREERRORS as u32;
}

/// Constants from `enum LibRaw_decoder_flags`.
pub mod decoder_flags {
    use rsraw_sys as sys;

    pub const HASCURVE: u32 = sys::LibRaw_decoder_flags_LIBRAW_DECODER_HASCURVE as u32;
    pub const SONYARW2: u32 = sys::LibRaw_decoder_flags_LIBRAW_DECODER_SONYARW2 as u32;
    pub const TRYRAWSPEED: u32 = sys::LibRaw_decoder_flags_LIBRAW_DECODER_TRYRAWSPEED as u32;
    pub const OWNALLOC: u32 = sys::LibRaw_decoder_flags_LIBRAW_DECODER_OWNALLOC as u32;
    pub const FIXEDMAXC: u32 = sys::LibRaw_decoder_flags_LIBRAW_DECODER_FIXEDMAXC as u32;
    pub const ADOBECOPYPIXEL: u32 = sys::LibRaw_decoder_flags_LIBRAW_DECODER_ADOBECOPYPIXEL as u32;
    pub const LEGACY_WITH_MARGINS: u32 =
        sys::LibRaw_decoder_flags_LIBRAW_DECODER_LEGACY_WITH_MARGINS as u32;
    pub const THREE_CHANNEL: u32 = sys::LibRaw_decoder_flags_LIBRAW_DECODER_3CHANNEL as u32;
    pub const SINAR4SHOT: u32 = sys::LibRaw_decoder_flags_LIBRAW_DECODER_SINAR4SHOT as u32;
    pub const FLATDATA: u32 = sys::LibRaw_decoder_flags_LIBRAW_DECODER_FLATDATA as u32;
    pub const FLAT_BG2_SWAPPED: u32 =
        sys::LibRaw_decoder_flags_LIBRAW_DECODER_FLAT_BG2_SWAPPED as u32;
    pub const UNSUPPORTED_FORMAT: u32 =
        sys::LibRaw_decoder_flags_LIBRAW_DECODER_UNSUPPORTED_FORMAT as u32;
    pub const NOTSET: u32 = sys::LibRaw_decoder_flags_LIBRAW_DECODER_NOTSET as u32;
    pub const TRYRAWSPEED3: u32 = sys::LibRaw_decoder_flags_LIBRAW_DECODER_TRYRAWSPEED3 as u32;
}

/// Constants from `enum LibRaw_dngfields_marks`.
pub mod dng_fields {
    use rsraw_sys as sys;

    pub const FORWARDMATRIX: u32 = sys::LibRaw_dngfields_marks_LIBRAW_DNGFM_FORWARDMATRIX as u32;
    pub const ILLUMINANT: u32 = sys::LibRaw_dngfields_marks_LIBRAW_DNGFM_ILLUMINANT as u32;
    pub const COLORMATRIX: u32 = sys::LibRaw_dngfields_marks_LIBRAW_DNGFM_COLORMATRIX as u32;
    pub const CALIBRATION: u32 = sys::LibRaw_dngfields_marks_LIBRAW_DNGFM_CALIBRATION as u32;
    pub const ANALOGBALANCE: u32 = sys::LibRaw_dngfields_marks_LIBRAW_DNGFM_ANALOGBALANCE as u32;
    pub const BLACK: u32 = sys::LibRaw_dngfields_marks_LIBRAW_DNGFM_BLACK as u32;
    pub const WHITE: u32 = sys::LibRaw_dngfields_marks_LIBRAW_DNGFM_WHITE as u32;
    pub const OPCODE2: u32 = sys::LibRaw_dngfields_marks_LIBRAW_DNGFM_OPCODE2 as u32;
    pub const LINTABLE: u32 = sys::LibRaw_dngfields_marks_LIBRAW_DNGFM_LINTABLE as u32;
    pub const CROPORIGIN: u32 = sys::LibRaw_dngfields_marks_LIBRAW_DNGFM_CROPORIGIN as u32;
    pub const CROPSIZE: u32 = sys::LibRaw_dngfields_marks_LIBRAW_DNGFM_CROPSIZE as u32;
    pub const PREVIEWCS: u32 = sys::LibRaw_dngfields_marks_LIBRAW_DNGFM_PREVIEWCS as u32;
    pub const ASSHOTNEUTRAL: u32 = sys::LibRaw_dngfields_marks_LIBRAW_DNGFM_ASSHOTNEUTRAL as u32;
    pub const BASELINEEXPOSURE: u32 =
        sys::LibRaw_dngfields_marks_LIBRAW_DNGFM_BASELINEEXPOSURE as u32;
    pub const LINEARRESPONSELIMIT: u32 =
        sys::LibRaw_dngfields_marks_LIBRAW_DNGFM_LINEARRESPONSELIMIT as u32;
    pub const USERCROP: u32 = sys::LibRaw_dngfields_marks_LIBRAW_DNGFM_USERCROP as u32;
    pub const OPCODE1: u32 = sys::LibRaw_dngfields_marks_LIBRAW_DNGFM_OPCODE1 as u32;
    pub const OPCODE3: u32 = sys::LibRaw_dngfields_marks_LIBRAW_DNGFM_OPCODE3 as u32;
}

/// Constants from `enum LibRaw_output_flags`.
pub mod output_flags {
    use rsraw_sys as sys;

    pub const NONE: i32 = sys::LibRaw_output_flags_LIBRAW_OUTPUT_FLAGS_NONE as i32;
    pub const PPMMETA: i32 = sys::LibRaw_output_flags_LIBRAW_OUTPUT_FLAGS_PPMMETA as i32;
}

/// Constants from `enum LibRaw_As_Shot_WB_Applied_codes`.
pub mod as_shot_wb {
    use rsraw_sys as sys;

    pub const APPLIED: i32 = sys::LibRaw_As_Shot_WB_Applied_codes_LIBRAW_ASWB_APPLIED as i32;
    pub const CANON: i32 = sys::LibRaw_As_Shot_WB_Applied_codes_LIBRAW_ASWB_CANON as i32;
    pub const NIKON: i32 = sys::LibRaw_As_Shot_WB_Applied_codes_LIBRAW_ASWB_NIKON as i32;
    pub const NIKON_SRAW: i32 = sys::LibRaw_As_Shot_WB_Applied_codes_LIBRAW_ASWB_NIKON_SRAW as i32;
    pub const PENTAX: i32 = sys::LibRaw_As_Shot_WB_Applied_codes_LIBRAW_ASWB_PENTAX as i32;
    pub const SONY: i32 = sys::LibRaw_As_Shot_WB_Applied_codes_LIBRAW_ASWB_SONY as i32;
    pub const USE_CORRECTION: i32 =
        sys::LibRaw_As_Shot_WB_Applied_codes_LIBRAW_ASWB_USE_CORRECTION as i32;
}

/// Constants from `enum LibRaw_colorspace`.
pub mod colorspace {
    use rsraw_sys as sys;

    pub const NOT_FOUND: u32 = sys::LibRaw_colorspace_LIBRAW_COLORSPACE_NotFound as u32;
    pub const SRGB: u32 = sys::LibRaw_colorspace_LIBRAW_COLORSPACE_sRGB as u32;
    pub const ADOBE_RGB: u32 = sys::LibRaw_colorspace_LIBRAW_COLORSPACE_AdobeRGB as u32;
    pub const WIDE_GAMUT_RGB: u32 = sys::LibRaw_colorspace_LIBRAW_COLORSPACE_WideGamutRGB as u32;
    pub const PRO_PHOTO_RGB: u32 = sys::LibRaw_colorspace_LIBRAW_COLORSPACE_ProPhotoRGB as u32;
    pub const ICC: u32 = sys::LibRaw_colorspace_LIBRAW_COLORSPACE_ICC as u32;
    pub const UNCALIBRATED: u32 = sys::LibRaw_colorspace_LIBRAW_COLORSPACE_Uncalibrated as u32;
    pub const CAMERA_LINEAR_UNI_WB: u32 =
        sys::LibRaw_colorspace_LIBRAW_COLORSPACE_CameraLinearUniWB as u32;
    pub const CAMERA_LINEAR: u32 = sys::LibRaw_colorspace_LIBRAW_COLORSPACE_CameraLinear as u32;
    pub const CAMERA_GAMMA_UNI_WB: u32 =
        sys::LibRaw_colorspace_LIBRAW_COLORSPACE_CameraGammaUniWB as u32;
    pub const CAMERA_GAMMA: u32 = sys::LibRaw_colorspace_LIBRAW_COLORSPACE_CameraGamma as u32;
    pub const MONOCHROME_LINEAR: u32 =
        sys::LibRaw_colorspace_LIBRAW_COLORSPACE_MonochromeLinear as u32;
    pub const MONOCHROME_GAMMA: u32 =
        sys::LibRaw_colorspace_LIBRAW_COLORSPACE_MonochromeGamma as u32;
    pub const REC2020: u32 = sys::LibRaw_colorspace_LIBRAW_COLORSPACE_Rec2020 as u32;
    pub const UNKNOWN: u32 = sys::LibRaw_colorspace_LIBRAW_COLORSPACE_Unknown as u32;
}

/// Constants from `enum LibRaw_whitebalance_code`.
pub mod whitebalance {
    use rsraw_sys as sys;

    pub const UNKNOWN: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_Unknown as u32;
    pub const DAYLIGHT: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_Daylight as u32;
    pub const FLUORESCENT: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_Fluorescent as u32;
    pub const TUNGSTEN: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_Tungsten as u32;
    pub const FLASH: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_Flash as u32;
    pub const FINE_WEATHER: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_FineWeather as u32;
    pub const CLOUDY: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_Cloudy as u32;
    pub const SHADE: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_Shade as u32;
    pub const FL_D: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_FL_D as u32;
    pub const FL_N: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_FL_N as u32;
    pub const FL_W: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_FL_W as u32;
    pub const FL_WW: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_FL_WW as u32;
    pub const FL_L: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_FL_L as u32;
    pub const ILL_A: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_Ill_A as u32;
    pub const ILL_B: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_Ill_B as u32;
    pub const ILL_C: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_Ill_C as u32;
    pub const D55: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_D55 as u32;
    pub const D65: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_D65 as u32;
    pub const D75: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_D75 as u32;
    pub const D50: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_D50 as u32;
    pub const STUDIO_TUNGSTEN: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_StudioTungsten as u32;
    pub const SUNSET: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_Sunset as u32;
    pub const UNDERWATER: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_Underwater as u32;
    pub const FLUORESCENT_HIGH: u32 =
        sys::LibRaw_whitebalance_code_LIBRAW_WBI_FluorescentHigh as u32;
    pub const HT_MERCURY: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_HT_Mercury as u32;
    pub const AS_SHOT: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_AsShot as u32;
    pub const AUTO: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_Auto as u32;
    pub const CUSTOM: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_Custom as u32;
    pub const AUTO1: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_Auto1 as u32;
    pub const AUTO2: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_Auto2 as u32;
    pub const AUTO3: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_Auto3 as u32;
    pub const AUTO4: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_Auto4 as u32;
    pub const CUSTOM1: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_Custom1 as u32;
    pub const CUSTOM2: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_Custom2 as u32;
    pub const CUSTOM3: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_Custom3 as u32;
    pub const CUSTOM4: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_Custom4 as u32;
    pub const CUSTOM5: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_Custom5 as u32;
    pub const CUSTOM6: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_Custom6 as u32;
    pub const PC_SET1: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_PC_Set1 as u32;
    pub const PC_SET2: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_PC_Set2 as u32;
    pub const PC_SET3: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_PC_Set3 as u32;
    pub const PC_SET4: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_PC_Set4 as u32;
    pub const PC_SET5: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_PC_Set5 as u32;
    pub const MEASURED: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_Measured as u32;
    pub const BW: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_BW as u32;
    pub const KELVIN: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_Kelvin as u32;
    pub const OTHER: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_Other as u32;
    pub const NONE: u32 = sys::LibRaw_whitebalance_code_LIBRAW_WBI_None as u32;
}

/// Constants from `enum LibRaw_lens_focal_types`.
pub mod lens_focal_type {
    use rsraw_sys as sys;

    pub const UNDEFINED: i16 = sys::LibRaw_lens_focal_types_LIBRAW_FT_UNDEFINED as i16;
    pub const PRIME_LENS: i16 = sys::LibRaw_lens_focal_types_LIBRAW_FT_PRIME_LENS as i16;
    pub const ZOOM_LENS: i16 = sys::LibRaw_lens_focal_types_LIBRAW_FT_ZOOM_LENS as i16;
    pub const ZOOM_LENS_CONSTANT_APERTURE: i16 =
        sys::LibRaw_lens_focal_types_LIBRAW_FT_ZOOM_LENS_CONSTANT_APERTURE as i16;
    pub const ZOOM_LENS_VARIABLE_APERTURE: i16 =
        sys::LibRaw_lens_focal_types_LIBRAW_FT_ZOOM_LENS_VARIABLE_APERTURE as i16;
}

/// Constants from `enum LibRawImageAspects`.
pub mod image_aspect {
    use rsraw_sys as sys;

    pub const UNKNOWN: u16 = sys::LibRawImageAspects_LIBRAW_IMAGE_ASPECT_UNKNOWN as u16;
    pub const OTHER: u16 = sys::LibRawImageAspects_LIBRAW_IMAGE_ASPECT_OTHER as u16;
    pub const ASPECT_3TO2: u16 = sys::LibRawImageAspects_LIBRAW_IMAGE_ASPECT_3to2 as u16;
    pub const ASPECT_1TO1: u16 = sys::LibRawImageAspects_LIBRAW_IMAGE_ASPECT_1to1 as u16;
    pub const ASPECT_4TO3: u16 = sys::LibRawImageAspects_LIBRAW_IMAGE_ASPECT_4to3 as u16;
    pub const ASPECT_16TO9: u16 = sys::LibRawImageAspects_LIBRAW_IMAGE_ASPECT_16to9 as u16;
    pub const ASPECT_5TO4: u16 = sys::LibRawImageAspects_LIBRAW_IMAGE_ASPECT_5to4 as u16;
    pub const ASPECT_7TO6: u16 = sys::LibRawImageAspects_LIBRAW_IMAGE_ASPECT_7to6 as u16;
    pub const ASPECT_6TO5: u16 = sys::LibRawImageAspects_LIBRAW_IMAGE_ASPECT_6to5 as u16;
    pub const ASPECT_7TO5: u16 = sys::LibRawImageAspects_LIBRAW_IMAGE_ASPECT_7to5 as u16;
}

/// Constants from `enum LibRaw_camera_mounts`.
pub mod camera_mount {
    use rsraw_sys as sys;

    pub const UNKNOWN: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_Unknown as u16;
    pub const ALPA: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_Alpa as u16;
    pub const C: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_C as u16;
    pub const CANON_EF_M: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_Canon_EF_M as u16;
    pub const CANON_EF_S: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_Canon_EF_S as u16;
    pub const CANON_EF: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_Canon_EF as u16;
    pub const CANON_RF: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_Canon_RF as u16;
    pub const CONTAX_N: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_Contax_N as u16;
    pub const CONTAX645: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_Contax645 as u16;
    pub const FT: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_FT as u16;
    pub const MFT: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_mFT as u16;
    pub const FUJI_GF: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_Fuji_GF as u16;
    pub const FUJI_GX: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_Fuji_GX as u16;
    pub const FUJI_X: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_Fuji_X as u16;
    pub const HASSELBLAD_H: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_Hasselblad_H as u16;
    pub const HASSELBLAD_V: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_Hasselblad_V as u16;
    pub const HASSELBLAD_XCD: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_Hasselblad_XCD as u16;
    pub const LEICA_M: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_Leica_M as u16;
    pub const LEICA_R: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_Leica_R as u16;
    pub const LEICA_S: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_Leica_S as u16;
    pub const LEICA_SL: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_Leica_SL as u16;
    pub const LEICA_TL: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_Leica_TL as u16;
    pub const LPS_L: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_LPS_L as u16;
    pub const MAMIYA67: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_Mamiya67 as u16;
    pub const MAMIYA645: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_Mamiya645 as u16;
    pub const MINOLTA_A: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_Minolta_A as u16;
    pub const NIKON_CX: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_Nikon_CX as u16;
    pub const NIKON_F: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_Nikon_F as u16;
    pub const NIKON_Z: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_Nikon_Z as u16;
    pub const PHASEONE_IXM_MV: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_PhaseOne_iXM_MV as u16;
    pub const PHASEONE_IXM_RS: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_PhaseOne_iXM_RS as u16;
    pub const PHASEONE_IXM: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_PhaseOne_iXM as u16;
    pub const PENTAX_645: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_Pentax_645 as u16;
    pub const PENTAX_K: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_Pentax_K as u16;
    pub const PENTAX_Q: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_Pentax_Q as u16;
    pub const RICOH_MODULE: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_RicohModule as u16;
    pub const ROLLEI_BAYONET: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_Rollei_bayonet as u16;
    pub const SAMSUNG_NX_M: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_Samsung_NX_M as u16;
    pub const SAMSUNG_NX: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_Samsung_NX as u16;
    pub const SIGMA_X3F: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_Sigma_X3F as u16;
    pub const SONY_E: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_Sony_E as u16;
    pub const LF: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_LF as u16;
    pub const DIGITAL_BACK: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_DigitalBack as u16;
    pub const FIXED_LENS: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_FixedLens as u16;
    pub const IL_UM: u16 = sys::LibRaw_camera_mounts_LIBRAW_MOUNT_IL_UM as u16;
}

/// Constants from `enum LibRaw_camera_formats`.
pub mod camera_format {
    use rsraw_sys as sys;

    pub const UNKNOWN: u16 = sys::LibRaw_camera_formats_LIBRAW_FORMAT_Unknown as u16;
    pub const APSC: u16 = sys::LibRaw_camera_formats_LIBRAW_FORMAT_APSC as u16;
    pub const FF: u16 = sys::LibRaw_camera_formats_LIBRAW_FORMAT_FF as u16;
    pub const MF: u16 = sys::LibRaw_camera_formats_LIBRAW_FORMAT_MF as u16;
    pub const APSH: u16 = sys::LibRaw_camera_formats_LIBRAW_FORMAT_APSH as u16;
    pub const ONE_INCH: u16 = sys::LibRaw_camera_formats_LIBRAW_FORMAT_1INCH as u16;
    pub const ONE_DIV_2P3_INCH: u16 = sys::LibRaw_camera_formats_LIBRAW_FORMAT_1div2p3INCH as u16;
    pub const ONE_DIV_1P7_INCH: u16 = sys::LibRaw_camera_formats_LIBRAW_FORMAT_1div1p7INCH as u16;
    pub const FT: u16 = sys::LibRaw_camera_formats_LIBRAW_FORMAT_FT as u16;
    pub const CROP645: u16 = sys::LibRaw_camera_formats_LIBRAW_FORMAT_CROP645 as u16;
    pub const LEICA_S: u16 = sys::LibRaw_camera_formats_LIBRAW_FORMAT_LeicaS as u16;
    pub const F645: u16 = sys::LibRaw_camera_formats_LIBRAW_FORMAT_645 as u16;
    pub const F66: u16 = sys::LibRaw_camera_formats_LIBRAW_FORMAT_66 as u16;
    pub const F69: u16 = sys::LibRaw_camera_formats_LIBRAW_FORMAT_69 as u16;
    pub const LF: u16 = sys::LibRaw_camera_formats_LIBRAW_FORMAT_LF as u16;
    pub const LEICA_DMR: u16 = sys::LibRaw_camera_formats_LIBRAW_FORMAT_Leica_DMR as u16;
    pub const F67: u16 = sys::LibRaw_camera_formats_LIBRAW_FORMAT_67 as u16;
    pub const SIGMA_APSC: u16 = sys::LibRaw_camera_formats_LIBRAW_FORMAT_SigmaAPSC as u16;
    pub const SIGMA_MERRILL: u16 = sys::LibRaw_camera_formats_LIBRAW_FORMAT_SigmaMerrill as u16;
    pub const SIGMA_APSH: u16 = sys::LibRaw_camera_formats_LIBRAW_FORMAT_SigmaAPSH as u16;
    pub const F3648: u16 = sys::LibRaw_camera_formats_LIBRAW_FORMAT_3648 as u16;
    pub const F68: u16 = sys::LibRaw_camera_formats_LIBRAW_FORMAT_68 as u16;
    pub const TYPE_14: u16 = sys::LibRaw_camera_formats_LIBRAW_FORMAT_Type_14 as u16;
}

/// Constants from `enum LibRaw_cameramaker_index`.
pub mod camera_maker {
    use rsraw_sys as sys;

    pub const UNKNOWN: u32 = sys::LibRaw_cameramaker_index_LIBRAW_CAMERAMAKER_Unknown as u32;
    pub const APPLE: u32 = sys::LibRaw_cameramaker_index_LIBRAW_CAMERAMAKER_Apple as u32;
    pub const CANON: u32 = sys::LibRaw_cameramaker_index_LIBRAW_CAMERAMAKER_Canon as u32;
    pub const DJI: u32 = sys::LibRaw_cameramaker_index_LIBRAW_CAMERAMAKER_DJI as u32;
    pub const EPSON: u32 = sys::LibRaw_cameramaker_index_LIBRAW_CAMERAMAKER_Epson as u32;
    pub const FUJIFILM: u32 = sys::LibRaw_cameramaker_index_LIBRAW_CAMERAMAKER_Fujifilm as u32;
    pub const GOOGLE: u32 = sys::LibRaw_cameramaker_index_LIBRAW_CAMERAMAKER_Google as u32;
    pub const GOPRO: u32 = sys::LibRaw_cameramaker_index_LIBRAW_CAMERAMAKER_GoPro as u32;
    pub const HASSELBLAD: u32 = sys::LibRaw_cameramaker_index_LIBRAW_CAMERAMAKER_Hasselblad as u32;
    pub const KODAK: u32 = sys::LibRaw_cameramaker_index_LIBRAW_CAMERAMAKER_Kodak as u32;
    pub const LEAF: u32 = sys::LibRaw_cameramaker_index_LIBRAW_CAMERAMAKER_Leaf as u32;
    pub const LEICA: u32 = sys::LibRaw_cameramaker_index_LIBRAW_CAMERAMAKER_Leica as u32;
    pub const MAMIYA: u32 = sys::LibRaw_cameramaker_index_LIBRAW_CAMERAMAKER_Mamiya as u32;
    pub const MINOLTA: u32 = sys::LibRaw_cameramaker_index_LIBRAW_CAMERAMAKER_Minolta as u32;
    pub const NIKON: u32 = sys::LibRaw_cameramaker_index_LIBRAW_CAMERAMAKER_Nikon as u32;
    pub const OLYMPUS: u32 = sys::LibRaw_cameramaker_index_LIBRAW_CAMERAMAKER_Olympus as u32;
    pub const OM_DIGITAL: u32 = sys::LibRaw_cameramaker_index_LIBRAW_CAMERAMAKER_OmDigital as u32;
    pub const PANASONIC: u32 = sys::LibRaw_cameramaker_index_LIBRAW_CAMERAMAKER_Panasonic as u32;
    pub const PENTAX: u32 = sys::LibRaw_cameramaker_index_LIBRAW_CAMERAMAKER_Pentax as u32;
    pub const PHASE_ONE: u32 = sys::LibRaw_cameramaker_index_LIBRAW_CAMERAMAKER_PhaseOne as u32;
    pub const RICOH: u32 = sys::LibRaw_cameramaker_index_LIBRAW_CAMERAMAKER_Ricoh as u32;
    pub const SAMSUNG: u32 = sys::LibRaw_cameramaker_index_LIBRAW_CAMERAMAKER_Samsung as u32;
    pub const SIGMA: u32 = sys::LibRaw_cameramaker_index_LIBRAW_CAMERAMAKER_Sigma as u32;
    pub const SONY: u32 = sys::LibRaw_cameramaker_index_LIBRAW_CAMERAMAKER_Sony as u32;
    pub const THE_LAST_ONE: u32 =
        sys::LibRaw_cameramaker_index_LIBRAW_CAMERAMAKER_TheLastOne as u32;
}

/// Constants from `enum LibRaw_dng_processing`.
pub mod dng_processing {
    use rsraw_sys as sys;

    pub const NONE: i32 = sys::LibRaw_dng_processing_LIBRAW_DNG_NONE as i32;
    pub const FLOAT: i32 = sys::LibRaw_dng_processing_LIBRAW_DNG_FLOAT as i32;
    pub const LINEAR: i32 = sys::LibRaw_dng_processing_LIBRAW_DNG_LINEAR as i32;
    pub const DEFLATE: i32 = sys::LibRaw_dng_processing_LIBRAW_DNG_DEFLATE as i32;
    pub const XTRANS: i32 = sys::LibRaw_dng_processing_LIBRAW_DNG_XTRANS as i32;
    pub const OTHER: i32 = sys::LibRaw_dng_processing_LIBRAW_DNG_OTHER as i32;
    pub const EIGHT_BIT: i32 = sys::LibRaw_dng_processing_LIBRAW_DNG_8BIT as i32;
    pub const ALL: i32 = sys::LibRaw_dng_processing_LIBRAW_DNG_ALL as i32;
    pub const DEFAULT: i32 = sys::LibRaw_dng_processing_LIBRAW_DNG_DEFAULT as i32;
}

/// Constants from `enum LibRaw_ExifTagTypes`.
pub mod exif_tag_type {
    use rsraw_sys as sys;

    pub const UNKNOWN: i32 = sys::LibRaw_ExifTagTypes_LIBRAW_EXIFTAG_TYPE_UNKNOWN as i32;
    pub const BYTE: i32 = sys::LibRaw_ExifTagTypes_LIBRAW_EXIFTAG_TYPE_BYTE as i32;
    pub const ASCII: i32 = sys::LibRaw_ExifTagTypes_LIBRAW_EXIFTAG_TYPE_ASCII as i32;
    pub const SHORT: i32 = sys::LibRaw_ExifTagTypes_LIBRAW_EXIFTAG_TYPE_SHORT as i32;
    pub const LONG: i32 = sys::LibRaw_ExifTagTypes_LIBRAW_EXIFTAG_TYPE_LONG as i32;
    pub const RATIONAL: i32 = sys::LibRaw_ExifTagTypes_LIBRAW_EXIFTAG_TYPE_RATIONAL as i32;
    pub const SBYTE: i32 = sys::LibRaw_ExifTagTypes_LIBRAW_EXIFTAG_TYPE_SBYTE as i32;
    pub const UNDEFINED: i32 = sys::LibRaw_ExifTagTypes_LIBRAW_EXIFTAG_TYPE_UNDEFINED as i32;
    pub const SSHORT: i32 = sys::LibRaw_ExifTagTypes_LIBRAW_EXIFTAG_TYPE_SSHORT as i32;
    pub const SLONG: i32 = sys::LibRaw_ExifTagTypes_LIBRAW_EXIFTAG_TYPE_SLONG as i32;
    pub const SRATIONAL: i32 = sys::LibRaw_ExifTagTypes_LIBRAW_EXIFTAG_TYPE_SRATIONAL as i32;
    pub const FLOAT: i32 = sys::LibRaw_ExifTagTypes_LIBRAW_EXIFTAG_TYPE_FLOAT as i32;
    pub const DOUBLE: i32 = sys::LibRaw_ExifTagTypes_LIBRAW_EXIFTAG_TYPE_DOUBLE as i32;
    pub const IFD: i32 = sys::LibRaw_ExifTagTypes_LIBRAW_EXIFTAG_TYPE_IFD as i32;
    pub const UNICODE: i32 = sys::LibRaw_ExifTagTypes_LIBRAW_EXIFTAG_TYPE_UNICODE as i32;
    pub const COMPLEX: i32 = sys::LibRaw_ExifTagTypes_LIBRAW_EXIFTAG_TYPE_COMPLEX as i32;
    pub const LONG8: i32 = sys::LibRaw_ExifTagTypes_LIBRAW_EXIFTAG_TYPE_LONG8 as i32;
    pub const SLONG8: i32 = sys::LibRaw_ExifTagTypes_LIBRAW_EXIFTAG_TYPE_SLONG8 as i32;
    pub const IFD8: i32 = sys::LibRaw_ExifTagTypes_LIBRAW_EXIFTAG_TYPE_IFD8 as i32;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_image_format_from_raw() {
        assert_eq!(
            ImageFormat::from_raw(sys::LibRaw_image_formats_LIBRAW_IMAGE_JPEG),
            ImageFormat::Jpeg
        );
        assert_eq!(
            ImageFormat::from_raw(sys::LibRaw_image_formats_LIBRAW_IMAGE_BITMAP),
            ImageFormat::Bitmap
        );
        assert_eq!(
            ImageFormat::from_raw(sys::LibRaw_image_formats_LIBRAW_IMAGE_JPEGXL),
            ImageFormat::JpegXl
        );
        assert_eq!(
            ImageFormat::from_raw(sys::LibRaw_image_formats_LIBRAW_IMAGE_H265),
            ImageFormat::H265
        );
        assert_eq!(
            ImageFormat::from_raw(999 as sys::LibRaw_image_formats),
            ImageFormat::Unknown(999)
        );
    }

    #[test]
    fn test_thumbnail_format_from_raw() {
        assert_eq!(
            ThumbnailFormat::from_raw(sys::LibRaw_thumbnail_formats_LIBRAW_THUMBNAIL_UNKNOWN),
            ThumbnailFormat::Unknown
        );
        assert_eq!(
            ThumbnailFormat::from_raw(sys::LibRaw_thumbnail_formats_LIBRAW_THUMBNAIL_JPEG),
            ThumbnailFormat::Jpeg
        );
        assert_eq!(
            ThumbnailFormat::from_raw(sys::LibRaw_thumbnail_formats_LIBRAW_THUMBNAIL_BITMAP),
            ThumbnailFormat::Bitmap
        );
        assert_eq!(
            ThumbnailFormat::from_raw(sys::LibRaw_thumbnail_formats_LIBRAW_THUMBNAIL_BITMAP16),
            ThumbnailFormat::Bitmap16
        );
        assert_eq!(
            ThumbnailFormat::from_raw(sys::LibRaw_thumbnail_formats_LIBRAW_THUMBNAIL_LAYER),
            ThumbnailFormat::Layer
        );
        assert_eq!(
            ThumbnailFormat::from_raw(sys::LibRaw_thumbnail_formats_LIBRAW_THUMBNAIL_ROLLEI),
            ThumbnailFormat::Rollei
        );
        assert_eq!(
            ThumbnailFormat::from_raw(sys::LibRaw_thumbnail_formats_LIBRAW_THUMBNAIL_H265),
            ThumbnailFormat::H265
        );
        assert_eq!(
            ThumbnailFormat::from_raw(sys::LibRaw_thumbnail_formats_LIBRAW_THUMBNAIL_JPEGXL),
            ThumbnailFormat::JpegXl
        );
        assert_eq!(
            ThumbnailFormat::from_raw(999 as sys::LibRaw_thumbnail_formats),
            ThumbnailFormat::Other(999)
        );
    }

    #[test]
    fn test_internal_thumbnail_format_from_raw() {
        use sys::*;
        let pairs = [
            (
                LibRaw_internal_thumbnail_formats_LIBRAW_INTERNAL_THUMBNAIL_UNKNOWN,
                InternalThumbnailFormat::Unknown,
            ),
            (
                LibRaw_internal_thumbnail_formats_LIBRAW_INTERNAL_THUMBNAIL_KODAK_THUMB,
                InternalThumbnailFormat::KodakThumb,
            ),
            (
                LibRaw_internal_thumbnail_formats_LIBRAW_INTERNAL_THUMBNAIL_KODAK_YCBCR,
                InternalThumbnailFormat::KodakYcbcr,
            ),
            (
                LibRaw_internal_thumbnail_formats_LIBRAW_INTERNAL_THUMBNAIL_KODAK_RGB,
                InternalThumbnailFormat::KodakRgb,
            ),
            (
                LibRaw_internal_thumbnail_formats_LIBRAW_INTERNAL_THUMBNAIL_JPEG,
                InternalThumbnailFormat::Jpeg,
            ),
            (
                LibRaw_internal_thumbnail_formats_LIBRAW_INTERNAL_THUMBNAIL_LAYER,
                InternalThumbnailFormat::Layer,
            ),
            (
                LibRaw_internal_thumbnail_formats_LIBRAW_INTERNAL_THUMBNAIL_ROLLEI,
                InternalThumbnailFormat::Rollei,
            ),
            (
                LibRaw_internal_thumbnail_formats_LIBRAW_INTERNAL_THUMBNAIL_PPM,
                InternalThumbnailFormat::Ppm,
            ),
            (
                LibRaw_internal_thumbnail_formats_LIBRAW_INTERNAL_THUMBNAIL_PPM16,
                InternalThumbnailFormat::Ppm16,
            ),
            (
                LibRaw_internal_thumbnail_formats_LIBRAW_INTERNAL_THUMBNAIL_X3F,
                InternalThumbnailFormat::X3f,
            ),
            (
                LibRaw_internal_thumbnail_formats_LIBRAW_INTERNAL_THUMBNAIL_DNG_YCBCR,
                InternalThumbnailFormat::DngYcbcr,
            ),
            (
                LibRaw_internal_thumbnail_formats_LIBRAW_INTERNAL_THUMBNAIL_JPEGXL,
                InternalThumbnailFormat::JpegXl,
            ),
        ];
        for (raw, expected) in pairs {
            assert_eq!(InternalThumbnailFormat::from_raw(raw), expected);
        }
        assert_eq!(
            InternalThumbnailFormat::from_raw(999 as LibRaw_internal_thumbnail_formats),
            InternalThumbnailFormat::Other(999)
        );
    }
}
