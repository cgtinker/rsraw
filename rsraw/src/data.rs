use std::{borrow::Cow, slice};

use rsraw_sys as sys;

use crate::{
    consts::{InternalThumbnailFormat, ThumbnailFormat},
    util::{c_array_to_str, fits_allocation, raw_slice_with_pitch, transparent_view},
};

// ============================================================================
// Pure POD C structs (no raw pointers, no c_char arrays) — re-exported verbatim
// ============================================================================

/// Mirrors `libraw_raw_inset_crop_t` (`cleft`, `ctop`, `cwidth`, `cheight`).
pub type RawInsetCrop = sys::libraw_raw_inset_crop_t;

/// Mirrors `libraw_area_t` (`t`, `l`, `b`, `r`).
pub type Area = sys::libraw_area_t;

/// Mirrors `libraw_sensor_highspeed_crop_t` (`cleft`, `ctop`, `cwidth`, `cheight`).
pub type SensorHighSpeedCrop = sys::libraw_sensor_highspeed_crop_t;

/// Mirrors `libraw_dng_color_t`.
pub type DngColor = sys::libraw_dng_color_t;

/// Mirrors `struct ph1_t`.
pub type Ph1Data = sys::ph1_t;

/// Mirrors `libraw_P1_color_t`.
pub type P1Color = sys::libraw_P1_color_t;

/// Mirrors `libraw_nikonlens_t`.
pub type NikonLens = sys::libraw_nikonlens_t;

/// Mirrors `libraw_dnglens_t`.
pub type DngLens = sys::libraw_dnglens_t;

/// Mirrors `libraw_internal_output_params_t`.
pub type InternalOutputParams = sys::libraw_internal_output_params_t;

/// Decoder information returned by [`LibRaw::get_decoder_info`](crate::LibRaw::get_decoder_info).
/// Mirrors `libraw_decoder_info_t`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecoderInfo {
    pub decoder_name: &'static str,
    pub decoder_flags: u32,
}

/// Output format returned by [`LibRaw::get_mem_image_format`](crate::LibRaw::get_mem_image_format).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemImageFormat {
    pub width: u32,
    pub height: u32,
    pub colors: u32,
    pub bps: u32,
}

// ============================================================================
// ImageParams (`libraw_iparams_t`)
// ============================================================================

transparent_view! {
    /// Image identification parameters (`libraw_iparams_t`, `imgdata.idata`).
    pub struct ImageParams(sys::libraw_iparams_t);
}

impl ImageParams {
    pub fn guard(&self) -> &[u8; 4] {
        // SAFETY: `[c_char; 4]` and `[u8; 4]` have identical size and alignment.
        unsafe { &*(&self.0.guard as *const _ as *const [u8; 4]) }
    }

    pub fn make(&self) -> Cow<'_, str> {
        c_array_to_str(&self.0.make)
    }

    pub fn model(&self) -> Cow<'_, str> {
        c_array_to_str(&self.0.model)
    }

    pub fn software(&self) -> Cow<'_, str> {
        c_array_to_str(&self.0.software)
    }

    pub fn normalized_make(&self) -> Cow<'_, str> {
        c_array_to_str(&self.0.normalized_make)
    }

    pub fn normalized_model(&self) -> Cow<'_, str> {
        c_array_to_str(&self.0.normalized_model)
    }

    pub fn maker_index(&self) -> u32 {
        self.0.maker_index
    }

    pub fn raw_count(&self) -> u32 {
        self.0.raw_count
    }

    pub fn dng_version(&self) -> u32 {
        self.0.dng_version
    }

    pub fn is_foveon(&self) -> bool {
        self.0.is_foveon != 0
    }

    pub fn colors(&self) -> i32 {
        self.0.colors
    }

    pub fn filters(&self) -> u32 {
        self.0.filters
    }

    pub fn xtrans(&self) -> &[[u8; 6]; 6] {
        // SAFETY: `[[c_char; 6]; 6]` and `[[u8; 6]; 6]` have identical size and alignment.
        unsafe { &*(&self.0.xtrans as *const _ as *const [[u8; 6]; 6]) }
    }

    pub fn xtrans_abs(&self) -> &[[u8; 6]; 6] {
        // SAFETY: `[[c_char; 6]; 6]` and `[[u8; 6]; 6]` have identical size and alignment.
        unsafe { &*(&self.0.xtrans_abs as *const _ as *const [[u8; 6]; 6]) }
    }

    pub fn cdesc(&self) -> Cow<'_, str> {
        c_array_to_str(&self.0.cdesc)
    }

    pub fn xmpdata(&self) -> Option<&[u8]> {
        if self.0.xmpdata.is_null() || self.0.xmplen == 0 {
            None
        } else {
            Some(unsafe {
                slice::from_raw_parts(self.0.xmpdata as *const u8, self.0.xmplen as usize)
            })
        }
    }
}

// ============================================================================
// ImageSizes (`libraw_image_sizes_t`)
// ============================================================================

transparent_view! {
    /// Image dimensions and crop margins (`libraw_image_sizes_t`, `imgdata.sizes`).
    pub struct ImageSizes(sys::libraw_image_sizes_t);
}

impl ImageSizes {
    pub fn raw_height(&self) -> u16 {
        self.0.raw_height
    }

    pub fn raw_width(&self) -> u16 {
        self.0.raw_width
    }

    pub fn height(&self) -> u16 {
        self.0.height
    }

    pub fn width(&self) -> u16 {
        self.0.width
    }

    pub fn top_margin(&self) -> u16 {
        self.0.top_margin
    }

    pub fn left_margin(&self) -> u16 {
        self.0.left_margin
    }

    pub fn iheight(&self) -> u16 {
        self.0.iheight
    }

    pub fn iwidth(&self) -> u16 {
        self.0.iwidth
    }

    pub fn raw_pitch(&self) -> u32 {
        self.0.raw_pitch
    }

    pub fn pixel_aspect(&self) -> f64 {
        self.0.pixel_aspect
    }

    pub fn flip(&self) -> i32 {
        self.0.flip
    }

    pub fn mask(&self) -> &[[i32; 4]; 8] {
        &self.0.mask
    }

    pub fn raw_aspect(&self) -> u16 {
        self.0.raw_aspect
    }

    pub fn raw_inset_crops(&self) -> &[RawInsetCrop; 2] {
        &self.0.raw_inset_crops
    }
}

// ============================================================================
// ColorData (`libraw_colordata_t`), DngLevels, DngRawOpcode
// ============================================================================

transparent_view! {
    /// Raw DNG opcode binary blob (`libraw_dng_rawopcode_t`).
    pub struct DngRawOpcode(sys::libraw_dng_rawopcode_t);
}

impl DngRawOpcode {
    pub fn len(&self) -> u32 {
        self.0.len
    }

    pub fn is_empty(&self) -> bool {
        self.0.len == 0 || self.0.data.is_null()
    }

    pub fn data(&self) -> Option<&[u8]> {
        if self.0.data.is_null() || self.0.len == 0 {
            None
        } else {
            Some(unsafe { slice::from_raw_parts(self.0.data as *const u8, self.0.len as usize) })
        }
    }
}

transparent_view! {
    /// DNG black/white levels and crop metadata (`libraw_dng_levels_t`).
    pub struct DngLevels(sys::libraw_dng_levels_t);
}

impl DngLevels {
    pub fn parsedfields(&self) -> u32 {
        self.0.parsedfields
    }

    pub fn dng_cblack(&self) -> &[u32; 4104] {
        &self.0.dng_cblack
    }

    pub fn dng_black(&self) -> u32 {
        self.0.dng_black
    }

    pub fn dng_fcblack(&self) -> &[f32; 4104] {
        &self.0.dng_fcblack
    }

    pub fn dng_fblack(&self) -> f32 {
        self.0.dng_fblack
    }

    pub fn dng_whitelevel(&self) -> &[u32; 4] {
        &self.0.dng_whitelevel
    }

    pub fn default_crop(&self) -> &[u16; 4] {
        &self.0.default_crop
    }

    pub fn user_crop(&self) -> &[f32; 4] {
        &self.0.user_crop
    }

    pub fn preview_colorspace(&self) -> u32 {
        self.0.preview_colorspace
    }

    pub fn analogbalance(&self) -> &[f32; 4] {
        &self.0.analogbalance
    }

    pub fn asshotneutral(&self) -> &[f32; 4] {
        &self.0.asshotneutral
    }

    pub fn baseline_exposure(&self) -> f32 {
        self.0.baseline_exposure
    }

    pub fn linear_response_limit(&self) -> f32 {
        self.0.LinearResponseLimit
    }

    pub fn rawopcodes(&self) -> &[DngRawOpcode; 3] {
        DngRawOpcode::from_array(&self.0.rawopcodes)
    }
}

transparent_view! {
    /// Color calibration, white balance, black levels, and ICC profile (`libraw_colordata_t`).
    pub struct ColorData(sys::libraw_colordata_t);
}

impl ColorData {
    pub fn curve(&self) -> &[u16; 65536] {
        &self.0.curve
    }

    pub fn cblack(&self) -> &[u32; 4104] {
        &self.0.cblack
    }

    pub fn black(&self) -> u32 {
        self.0.black
    }

    pub fn data_maximum(&self) -> u32 {
        self.0.data_maximum
    }

    pub fn maximum(&self) -> u32 {
        self.0.maximum
    }

    pub fn linear_max(&self) -> &[u32; 4] {
        &self.0.linear_max
    }

    pub fn fmaximum(&self) -> f32 {
        self.0.fmaximum
    }

    pub fn fnorm(&self) -> f32 {
        self.0.fnorm
    }

    pub fn white(&self) -> &[[u16; 8]; 8] {
        &self.0.white
    }

    pub fn cam_mul(&self) -> &[f32; 4] {
        &self.0.cam_mul
    }

    pub fn pre_mul(&self) -> &[f32; 4] {
        &self.0.pre_mul
    }

    pub fn cmatrix(&self) -> &[[f32; 4]; 3] {
        &self.0.cmatrix
    }

    pub fn ccm(&self) -> &[[f32; 4]; 3] {
        &self.0.ccm
    }

    pub fn rgb_cam(&self) -> &[[f32; 4]; 3] {
        &self.0.rgb_cam
    }

    pub fn cam_xyz(&self) -> &[[f32; 3]; 4] {
        &self.0.cam_xyz
    }

    pub fn phase_one_data(&self) -> &Ph1Data {
        &self.0.phase_one_data
    }

    pub fn flash_used(&self) -> f32 {
        self.0.flash_used
    }

    pub fn canon_ev(&self) -> f32 {
        self.0.canon_ev
    }

    pub fn model2(&self) -> Cow<'_, str> {
        c_array_to_str(&self.0.model2)
    }

    pub fn unique_camera_model(&self) -> Cow<'_, str> {
        c_array_to_str(&self.0.UniqueCameraModel)
    }

    pub fn localized_camera_model(&self) -> Cow<'_, str> {
        c_array_to_str(&self.0.LocalizedCameraModel)
    }

    pub fn image_unique_id(&self) -> Cow<'_, str> {
        c_array_to_str(&self.0.ImageUniqueID)
    }

    pub fn raw_data_unique_id(&self) -> Cow<'_, str> {
        c_array_to_str(&self.0.RawDataUniqueID)
    }

    pub fn original_raw_filename(&self) -> Cow<'_, str> {
        c_array_to_str(&self.0.OriginalRawFileName)
    }

    pub fn profile(&self) -> Option<&[u8]> {
        if self.0.profile.is_null() || self.0.profile_length == 0 {
            None
        } else {
            Some(unsafe {
                slice::from_raw_parts(self.0.profile as *const u8, self.0.profile_length as usize)
            })
        }
    }

    pub fn black_stat(&self) -> &[u32; 8] {
        &self.0.black_stat
    }

    pub fn dng_color(&self) -> &[DngColor; 2] {
        &self.0.dng_color
    }

    pub fn dng_levels(&self) -> &DngLevels {
        DngLevels::from_ref(&self.0.dng_levels)
    }

    pub fn wb_coeffs(&self) -> &[[i32; 4]; 256] {
        &self.0.WB_Coeffs
    }

    pub fn wbct_coeffs(&self) -> &[[f32; 5]; 64] {
        &self.0.WBCT_Coeffs
    }

    pub fn as_shot_wb_applied(&self) -> i32 {
        self.0.as_shot_wb_applied
    }

    pub fn p1_color(&self) -> &[P1Color; 2] {
        &self.0.P1_color
    }

    pub fn raw_bps(&self) -> u32 {
        self.0.raw_bps
    }

    pub fn exif_color_space(&self) -> i32 {
        self.0.ExifColorSpace
    }

    pub fn as_shot_wb_corr(&self) -> &[f32; 4] {
        &self.0.as_shot_wb_corr
    }
}

// ============================================================================
// ImgOther (`libraw_imgother_t`) & GpsInfo (`libraw_gps_info_t`)
// ============================================================================

transparent_view! {
    /// Parsed EXIF GPS metadata (`libraw_gps_info_t`).
    pub struct GpsInfo(sys::libraw_gps_info_t);
}

impl GpsInfo {
    pub fn latitude(&self) -> &[f32; 3] {
        &self.0.latitude
    }

    pub fn longitude(&self) -> &[f32; 3] {
        &self.0.longitude
    }

    pub fn gpstimestamp(&self) -> &[f32; 3] {
        &self.0.gpstimestamp
    }

    pub fn altitude(&self) -> f32 {
        self.0.altitude
    }

    pub fn altref(&self) -> u8 {
        self.0.altref as u8
    }

    pub fn latref(&self) -> u8 {
        self.0.latref as u8
    }

    pub fn longref(&self) -> u8 {
        self.0.longref as u8
    }

    pub fn gpsstatus(&self) -> u8 {
        self.0.gpsstatus as u8
    }

    pub fn gpsparsed(&self) -> bool {
        self.0.gpsparsed != 0
    }
}

transparent_view! {
    /// Exposure, timestamp, GPS, description, and artist (`libraw_imgother_t`, `imgdata.other`).
    pub struct ImgOther(sys::libraw_imgother_t);
}

impl ImgOther {
    pub fn iso_speed(&self) -> f32 {
        self.0.iso_speed
    }

    pub fn shutter(&self) -> f32 {
        self.0.shutter
    }

    pub fn aperture(&self) -> f32 {
        self.0.aperture
    }

    pub fn focal_len(&self) -> f32 {
        self.0.focal_len
    }

    /// Capture UNIX timestamp (`time_t` cast to `i64`).
    pub fn timestamp(&self) -> i64 {
        self.0.timestamp as i64
    }

    pub fn shot_order(&self) -> u32 {
        self.0.shot_order
    }

    pub fn gpsdata(&self) -> &[u32; 32] {
        &self.0.gpsdata
    }

    pub fn parsed_gps(&self) -> &GpsInfo {
        GpsInfo::from_ref(&self.0.parsed_gps)
    }

    pub fn desc(&self) -> Cow<'_, str> {
        c_array_to_str(&self.0.desc)
    }

    pub fn artist(&self) -> Cow<'_, str> {
        c_array_to_str(&self.0.artist)
    }

    pub fn analogbalance(&self) -> &[f32; 4] {
        &self.0.analogbalance
    }
}

// ============================================================================
// Thumbnail (`libraw_thumbnail_t`) & ThumbsList (`libraw_thumbnail_list_t`)
// ============================================================================

transparent_view! {
    /// Currently unpacked thumbnail (`libraw_thumbnail_t`, `imgdata.thumbnail`).
    pub struct Thumbnail(sys::libraw_thumbnail_t);
}

impl Thumbnail {
    pub fn tformat(&self) -> ThumbnailFormat {
        ThumbnailFormat::from_raw(self.0.tformat)
    }

    pub fn twidth(&self) -> u16 {
        self.0.twidth
    }

    pub fn theight(&self) -> u16 {
        self.0.theight
    }

    pub fn tlength(&self) -> u32 {
        self.0.tlength
    }

    pub fn tcolors(&self) -> i32 {
        self.0.tcolors
    }

    /// The unpacked thumbnail bytes (`thumbnail.thumb`, `tlength` bytes).
    ///
    /// `None` when no thumbnail is unpacked, or when `tlength` exceeds the buffer
    /// LibRaw actually allocated (checked against the allocation, not trusted).
    pub fn thumb(&self) -> Option<&[u8]> {
        let ptr = self.0.thumb as *const u8;
        let len = self.0.tlength as usize;
        // SAFETY: `thumb` is null or a block from LibRaw's memory manager.
        if ptr.is_null() || len == 0 || !unsafe { fits_allocation(ptr, len) } {
            None
        } else {
            Some(unsafe { slice::from_raw_parts(ptr, len) })
        }
    }
}

transparent_view! {
    /// Descriptor for an embedded thumbnail entry (`libraw_thumbnail_item_t`).
    pub struct ThumbnailItem(sys::libraw_thumbnail_item_t);
}

impl ThumbnailItem {
    pub fn tformat(&self) -> InternalThumbnailFormat {
        InternalThumbnailFormat::from_raw(self.0.tformat)
    }

    pub fn twidth(&self) -> u16 {
        self.0.twidth
    }

    pub fn theight(&self) -> u16 {
        self.0.theight
    }

    pub fn tflip(&self) -> u16 {
        self.0.tflip
    }

    pub fn tlength(&self) -> u32 {
        self.0.tlength
    }

    pub fn tmisc(&self) -> u32 {
        self.0.tmisc
    }

    pub fn toffset(&self) -> i64 {
        self.0.toffset
    }
}

transparent_view! {
    /// List of embedded thumbnails (`libraw_thumbnail_list_t`, `imgdata.thumbs_list`).
    pub struct ThumbsList(sys::libraw_thumbnail_list_t);
}

impl ThumbsList {
    pub fn thumbcount(&self) -> usize {
        self.0.thumbcount.max(0).min(self.0.thumblist.len() as i32) as usize
    }

    pub fn thumblist(&self) -> &[ThumbnailItem] {
        let count = self.thumbcount();
        ThumbnailItem::from_slice(&self.0.thumblist[..count])
    }
}

// ============================================================================
// RawData (`libraw_rawdata_t`)
// ============================================================================

transparent_view! {
    /// Unpacked raw sensor buffers and saved raw metadata (`libraw_rawdata_t`, `imgdata.rawdata`).
    pub struct RawData(sys::libraw_rawdata_t);
}

impl RawData {
    pub fn iparams(&self) -> &ImageParams {
        ImageParams::from_ref(&self.0.iparams)
    }

    pub fn sizes(&self) -> &ImageSizes {
        ImageSizes::from_ref(&self.0.sizes)
    }

    pub fn ioparams(&self) -> &InternalOutputParams {
        &self.0.ioparams
    }

    pub fn color(&self) -> &ColorData {
        ColorData::from_ref(&self.0.color)
    }

    /// Single-channel Bayer/monochrome raw buffer (`rawdata.raw_image`).
    /// Row stride is `sizes().raw_pitch() / 2` (or `sizes().raw_width()` when `raw_pitch == 0`).
    pub fn raw_image(&self) -> Option<&[u16]> {
        unsafe {
            raw_slice_with_pitch(
                self.0.raw_image,
                self.0.raw_alloc as *const _,
                self.0.sizes.raw_width,
                self.0.sizes.raw_height,
                self.0.sizes.raw_pitch,
            )
        }
    }

    /// 4-channel 16-bit raw buffer (`rawdata.color4_image`).
    pub fn color4_image(&self) -> Option<&[[u16; 4]]> {
        unsafe {
            raw_slice_with_pitch(
                self.0.color4_image,
                self.0.raw_alloc as *const _,
                self.0.sizes.raw_width,
                self.0.sizes.raw_height,
                self.0.sizes.raw_pitch,
            )
        }
    }

    /// 3-channel 16-bit raw buffer (`rawdata.color3_image`).
    pub fn color3_image(&self) -> Option<&[[u16; 3]]> {
        unsafe {
            raw_slice_with_pitch(
                self.0.color3_image,
                self.0.raw_alloc as *const _,
                self.0.sizes.raw_width,
                self.0.sizes.raw_height,
                self.0.sizes.raw_pitch,
            )
        }
    }

    /// Single-channel floating-point Bayer raw buffer (`rawdata.float_image`).
    pub fn float_image(&self) -> Option<&[f32]> {
        unsafe {
            raw_slice_with_pitch(
                self.0.float_image,
                self.0.raw_alloc as *const _,
                self.0.sizes.raw_width,
                self.0.sizes.raw_height,
                self.0.sizes.raw_pitch,
            )
        }
    }

    /// 3-channel floating-point raw buffer (`rawdata.float3_image`).
    pub fn float3_image(&self) -> Option<&[[f32; 3]]> {
        unsafe {
            raw_slice_with_pitch(
                self.0.float3_image,
                self.0.raw_alloc as *const _,
                self.0.sizes.raw_width,
                self.0.sizes.raw_height,
                self.0.sizes.raw_pitch,
            )
        }
    }

    /// 4-channel floating-point raw buffer (`rawdata.float4_image`).
    pub fn float4_image(&self) -> Option<&[[f32; 4]]> {
        unsafe {
            raw_slice_with_pitch(
                self.0.float4_image,
                self.0.raw_alloc as *const _,
                self.0.sizes.raw_width,
                self.0.sizes.raw_height,
                self.0.sizes.raw_pitch,
            )
        }
    }

    /// Phase One per-row column black levels (`rawdata.ph1_cblack`, length `raw_height`).
    pub fn ph1_cblack(&self) -> Option<&[[i16; 2]]> {
        if self.0.ph1_cblack.is_null() || self.0.sizes.raw_height == 0 {
            None
        } else {
            Some(unsafe {
                slice::from_raw_parts(self.0.ph1_cblack, self.0.sizes.raw_height as usize)
            })
        }
    }

    /// Phase One per-column row black levels (`rawdata.ph1_rblack`, length `raw_width`).
    pub fn ph1_rblack(&self) -> Option<&[[i16; 2]]> {
        if self.0.ph1_rblack.is_null() || self.0.sizes.raw_width == 0 {
            None
        } else {
            Some(unsafe {
                slice::from_raw_parts(self.0.ph1_rblack, self.0.sizes.raw_width as usize)
            })
        }
    }
}
