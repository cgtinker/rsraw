use std::borrow::Cow;

use rsraw_sys as sys;

use crate::{
    data::{DngLens, NikonLens},
    util::{c_array_to_str, transparent_view},
};

transparent_view! {
    /// Lens metadata (`libraw_lensinfo_t`, `imgdata.lens`).
    pub struct LensInfo(sys::libraw_lensinfo_t);
}

impl LensInfo {
    pub fn min_focal(&self) -> f32 {
        self.0.MinFocal
    }

    pub fn max_focal(&self) -> f32 {
        self.0.MaxFocal
    }

    pub fn max_ap4_min_focal(&self) -> f32 {
        self.0.MaxAp4MinFocal
    }

    pub fn max_ap4_max_focal(&self) -> f32 {
        self.0.MaxAp4MaxFocal
    }

    pub fn exif_max_ap(&self) -> f32 {
        self.0.EXIF_MaxAp
    }

    pub fn lens_make(&self) -> Cow<'_, str> {
        c_array_to_str(&self.0.LensMake)
    }

    pub fn lens(&self) -> Cow<'_, str> {
        c_array_to_str(&self.0.Lens)
    }

    pub fn lens_serial(&self) -> Cow<'_, str> {
        c_array_to_str(&self.0.LensSerial)
    }

    pub fn internal_lens_serial(&self) -> Cow<'_, str> {
        c_array_to_str(&self.0.InternalLensSerial)
    }

    pub fn focal_length_in_35mm_format(&self) -> u16 {
        self.0.FocalLengthIn35mmFormat
    }

    pub fn nikon(&self) -> &NikonLens {
        &self.0.nikon
    }

    pub fn dng(&self) -> &DngLens {
        &self.0.dng
    }

    pub fn makernotes(&self) -> &MakernotesLens {
        MakernotesLens::from_ref(&self.0.makernotes)
    }
}

transparent_view! {
    /// Lens metadata parsed from vendor makernotes (`libraw_makernotes_lens_t`).
    pub struct MakernotesLens(sys::libraw_makernotes_lens_t);
}

impl MakernotesLens {
    pub fn lens_id(&self) -> u64 {
        self.0.LensID
    }

    pub fn lens(&self) -> Cow<'_, str> {
        c_array_to_str(&self.0.Lens)
    }

    pub fn lens_format(&self) -> u16 {
        self.0.LensFormat
    }

    pub fn lens_mount(&self) -> u16 {
        self.0.LensMount
    }

    pub fn cam_id(&self) -> u64 {
        self.0.CamID
    }

    pub fn camera_format(&self) -> u16 {
        self.0.CameraFormat
    }

    pub fn camera_mount(&self) -> u16 {
        self.0.CameraMount
    }

    pub fn body(&self) -> Cow<'_, str> {
        c_array_to_str(&self.0.body)
    }

    pub fn focal_type(&self) -> i16 {
        self.0.FocalType
    }

    pub fn lens_features_pre(&self) -> Cow<'_, str> {
        c_array_to_str(&self.0.LensFeatures_pre)
    }

    pub fn lens_features_suf(&self) -> Cow<'_, str> {
        c_array_to_str(&self.0.LensFeatures_suf)
    }

    pub fn min_focal(&self) -> f32 {
        self.0.MinFocal
    }

    pub fn max_focal(&self) -> f32 {
        self.0.MaxFocal
    }

    pub fn max_ap4_min_focal(&self) -> f32 {
        self.0.MaxAp4MinFocal
    }

    pub fn max_ap4_max_focal(&self) -> f32 {
        self.0.MaxAp4MaxFocal
    }

    pub fn min_ap4_min_focal(&self) -> f32 {
        self.0.MinAp4MinFocal
    }

    pub fn min_ap4_max_focal(&self) -> f32 {
        self.0.MinAp4MaxFocal
    }

    pub fn max_ap(&self) -> f32 {
        self.0.MaxAp
    }

    pub fn min_ap(&self) -> f32 {
        self.0.MinAp
    }

    pub fn cur_focal(&self) -> f32 {
        self.0.CurFocal
    }

    pub fn cur_ap(&self) -> f32 {
        self.0.CurAp
    }

    pub fn max_ap4_cur_focal(&self) -> f32 {
        self.0.MaxAp4CurFocal
    }

    pub fn min_ap4_cur_focal(&self) -> f32 {
        self.0.MinAp4CurFocal
    }

    pub fn min_focus_distance(&self) -> f32 {
        self.0.MinFocusDistance
    }

    pub fn focus_range_index(&self) -> f32 {
        self.0.FocusRangeIndex
    }

    pub fn lens_f_stops(&self) -> f32 {
        self.0.LensFStops
    }

    pub fn teleconverter_id(&self) -> u64 {
        self.0.TeleconverterID
    }

    pub fn teleconverter(&self) -> Cow<'_, str> {
        c_array_to_str(&self.0.Teleconverter)
    }

    pub fn adapter_id(&self) -> u64 {
        self.0.AdapterID
    }

    pub fn adapter(&self) -> Cow<'_, str> {
        c_array_to_str(&self.0.Adapter)
    }

    pub fn attachment_id(&self) -> u64 {
        self.0.AttachmentID
    }

    pub fn attachment(&self) -> Cow<'_, str> {
        c_array_to_str(&self.0.Attachment)
    }

    pub fn focal_units(&self) -> u16 {
        self.0.FocalUnits
    }

    pub fn focal_length_in_35mm_format(&self) -> f32 {
        self.0.FocalLengthIn35mmFormat
    }
}

transparent_view! {
    /// Camera shooting mode and body serial info (`libraw_shootinginfo_t`, `imgdata.shootinginfo`).
    pub struct ShootingInfo(sys::libraw_shootinginfo_t);
}

impl ShootingInfo {
    pub fn drive_mode(&self) -> i16 {
        self.0.DriveMode
    }

    pub fn focus_mode(&self) -> i16 {
        self.0.FocusMode
    }

    pub fn metering_mode(&self) -> i16 {
        self.0.MeteringMode
    }

    pub fn af_point(&self) -> i16 {
        self.0.AFPoint
    }

    pub fn exposure_mode(&self) -> i16 {
        self.0.ExposureMode
    }

    pub fn exposure_program(&self) -> i16 {
        self.0.ExposureProgram
    }

    pub fn image_stabilization(&self) -> i16 {
        self.0.ImageStabilization
    }

    pub fn body_serial(&self) -> Cow<'_, str> {
        c_array_to_str(&self.0.BodySerial)
    }

    pub fn internal_body_serial(&self) -> Cow<'_, str> {
        c_array_to_str(&self.0.InternalBodySerial)
    }
}
