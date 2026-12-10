use std::{borrow::Cow, slice};

use rsraw_sys as sys;

use crate::{
    data::{Area, SensorHighSpeedCrop},
    util::{c_array_to_str, transparent_view},
};

macro_rules! val_getters {
    ($($method:ident -> $ty:ty : $field:ident),* $(,)?) => {
        $(
            #[inline]
            pub fn $method(&self) -> $ty {
                self.0.$field
            }
        )*
    };
}

macro_rules! ref_getters {
    ($($method:ident -> &$ty:ty : $field:ident),* $(,)?) => {
        $(
            #[inline]
            pub fn $method(&self) -> &$ty {
                &self.0.$field
            }
        )*
    };
}

macro_rules! cstr_getters {
    ($($method:ident : $field:ident),* $(,)?) => {
        $(
            #[inline]
            pub fn $method(&self) -> Cow<'_, str> {
                c_array_to_str(&self.0.$field)
            }
        )*
    };
}

transparent_view! {
    /// Vendor makernotes container (`libraw_makernotes_t`, `imgdata.makernotes`).
    pub struct Makernotes(sys::libraw_makernotes_t);
}

impl Makernotes {
    pub fn canon(&self) -> &CanonMakernotes {
        CanonMakernotes::from_ref(&self.0.canon)
    }
    pub fn nikon(&self) -> &NikonMakernotes {
        NikonMakernotes::from_ref(&self.0.nikon)
    }
    pub fn hasselblad(&self) -> &HasselbladMakernotes {
        HasselbladMakernotes::from_ref(&self.0.hasselblad)
    }
    pub fn fuji(&self) -> &FujiInfo {
        FujiInfo::from_ref(&self.0.fuji)
    }
    pub fn olympus(&self) -> &OlympusMakernotes {
        OlympusMakernotes::from_ref(&self.0.olympus)
    }
    pub fn sony(&self) -> &SonyInfo {
        SonyInfo::from_ref(&self.0.sony)
    }
    pub fn kodak(&self) -> &KodakMakernotes {
        KodakMakernotes::from_ref(&self.0.kodak)
    }
    pub fn panasonic(&self) -> &PanasonicMakernotes {
        PanasonicMakernotes::from_ref(&self.0.panasonic)
    }
    pub fn pentax(&self) -> &PentaxMakernotes {
        PentaxMakernotes::from_ref(&self.0.pentax)
    }
    pub fn phaseone(&self) -> &PhaseOneMakernotes {
        PhaseOneMakernotes::from_ref(&self.0.phaseone)
    }
    pub fn ricoh(&self) -> &RicohMakernotes {
        RicohMakernotes::from_ref(&self.0.ricoh)
    }
    pub fn samsung(&self) -> &SamsungMakernotes {
        SamsungMakernotes::from_ref(&self.0.samsung)
    }
    pub fn common(&self) -> &CommonMetadata {
        CommonMetadata::from_ref(&self.0.common)
    }
}

// ============================================================================
// Canon (`libraw_canon_makernotes_t`)
// ============================================================================

transparent_view! {
    pub struct CanonMakernotes(sys::libraw_canon_makernotes_t);
}

impl CanonMakernotes {
    val_getters! {
        color_data_ver -> i32 : ColorDataVer,
        color_data_sub_ver -> i32 : ColorDataSubVer,
        specular_white_level -> i32 : SpecularWhiteLevel,
        normal_white_level -> i32 : NormalWhiteLevel,
        average_black_level -> i32 : AverageBlackLevel,
        metering_mode -> i16 : MeteringMode,
        spot_metering_mode -> i16 : SpotMeteringMode,
        flash_metering_mode -> u8 : FlashMeteringMode,
        flash_exposure_lock -> i16 : FlashExposureLock,
        exposure_mode -> i16 : ExposureMode,
        ae_setting -> i16 : AESetting,
        image_stabilization -> i16 : ImageStabilization,
        flash_mode -> i16 : FlashMode,
        flash_activity -> i16 : FlashActivity,
        flash_bits -> i16 : FlashBits,
        manual_flash_output -> i16 : ManualFlashOutput,
        flash_output -> i16 : FlashOutput,
        flash_guide_number -> i16 : FlashGuideNumber,
        continuous_drive -> i16 : ContinuousDrive,
        sensor_width -> i16 : SensorWidth,
        sensor_height -> i16 : SensorHeight,
        af_micro_adj_mode -> i32 : AFMicroAdjMode,
        af_micro_adj_value -> f32 : AFMicroAdjValue,
        makernotes_flip -> i16 : MakernotesFlip,
        auto_rotate_mode -> i16 : AutoRotateMode,
        record_mode -> i16 : RecordMode,
        sraw_quality -> i16 : SRAWQuality,
        wbi -> u32 : wbi,
        rf_lens_id -> i16 : RF_lensID,
        auto_lighting_optimizer -> i32 : AutoLightingOptimizer,
        highlight_tone_priority -> i32 : HighlightTonePriority,
        quality -> i16 : Quality,
        canon_log -> i32 : CanonLog,
        as_shot_ct -> i32 : AsShotCT,
        default_crop_absolute -> Area : DefaultCropAbsolute,
        recommended_image_area -> Area : RecommendedImageArea,
        left_optical_black -> Area : LeftOpticalBlack,
        upper_optical_black -> Area : UpperOpticalBlack,
        active_area -> Area : ActiveArea,
    }

    ref_getters! {
        channel_black_level -> &[i32; 4] : ChannelBlackLevel,
        multishot -> &[u32; 4] : multishot,
        iso_gain -> &[i16; 2] : ISOgain,
    }
}

// ============================================================================
// Nikon (`libraw_nikon_makernotes_t`)
// ============================================================================

transparent_view! {
    pub struct NikonMakernotes(sys::libraw_nikon_makernotes_t);
}

impl NikonMakernotes {
    val_getters! {
        exposure_bracket_value -> f64 : ExposureBracketValue,
        active_d_lighting -> u16 : ActiveDLighting,
        shooting_mode -> u16 : ShootingMode,
        vibration_reduction -> u8 : VibrationReduction,
        vr_mode -> u8 : VRMode,
        flash_mode -> u8 : FlashMode,
        flash_exposure_compensation2 -> i8 : FlashExposureCompensation2,
        flash_exposure_compensation3 -> i8 : FlashExposureCompensation3,
        flash_exposure_compensation4 -> i8 : FlashExposureCompensation4,
        flash_source -> u8 : FlashSource,
        external_flash_flags -> u8 : ExternalFlashFlags,
        flash_control_commander_mode -> u8 : FlashControlCommanderMode,
        flash_output_and_compensation -> u8 : FlashOutputAndCompensation,
        flash_focal_length -> u8 : FlashFocalLength,
        flash_gn_distance -> u8 : FlashGNDistance,
        flash_color_filter -> u8 : FlashColorFilter,
        nef_compression -> u16 : NEFCompression,
        exposure_mode -> i32 : ExposureMode,
        exposure_program -> i32 : ExposureProgram,
        n_me_shots -> i32 : nMEshots,
        me_gain_on -> i32 : MEgainOn,
        af_fine_tune -> u8 : AFFineTune,
        af_fine_tune_index -> u8 : AFFineTuneIndex,
        af_fine_tune_adj -> i8 : AFFineTuneAdj,
        lens_data_version -> u32 : LensDataVersion,
        flash_info_version -> u32 : FlashInfoVersion,
        color_balance_version -> u32 : ColorBalanceVersion,
        key -> u8 : key,
        high_speed_crop_format -> u16 : HighSpeedCropFormat,
        sensor_high_speed_crop -> SensorHighSpeedCrop : SensorHighSpeedCrop,
        sensor_width -> u16 : SensorWidth,
        sensor_height -> u16 : SensorHeight,
        active_d_lighting_alt -> u16 : Active_D_Lighting,
        picture_control_version -> u32 : PictureControlVersion,
        shot_info_version -> u32 : ShotInfoVersion,
        burst_table_0x0056_ver -> u16 : BurstTable_0x0056_ver,
        burst_table_0x0056_gid -> u16 : BurstTable_0x0056_gid,
        burst_table_0x0056_fnum -> u8 : BurstTable_0x0056_fnum,
        makernotes_flip -> i16 : MakernotesFlip,
        roll_angle -> f64 : RollAngle,
        pitch_angle -> f64 : PitchAngle,
        yaw_angle -> f64 : YawAngle,
    }

    ref_getters! {
        image_stabilization -> &[u8; 7] : ImageStabilization,
        flash_exposure_compensation -> &[u8; 4] : FlashExposureCompensation,
        external_flash_exposure_comp -> &[u8; 4] : ExternalFlashExposureComp,
        flash_exposure_bracket_value -> &[u8; 4] : FlashExposureBracketValue,
        flash_firmware -> &[u8; 2] : FlashFirmware,
        flash_group_control_mode -> &[u8; 4] : FlashGroupControlMode,
        flash_group_output_and_compensation -> &[u8; 4] : FlashGroupOutputAndCompensation,
        me_wb -> &[f64; 4] : ME_WB,
        nef_bit_depth -> &[u16; 4] : NEFBitDepth,
    }

    cstr_getters! {
        flash_setting : FlashSetting,
        flash_type : FlashType,
        picture_control_name : PictureControlName,
        picture_control_base : PictureControlBase,
        shot_info_firmware : ShotInfoFirmware,
    }

    pub fn burst_table_0x0056(&self) -> Option<&[u8]> {
        if self.0.BurstTable_0x0056.is_null() || self.0.BurstTable_0x0056_len == 0 {
            None
        } else {
            Some(unsafe {
                slice::from_raw_parts(
                    self.0.BurstTable_0x0056,
                    self.0.BurstTable_0x0056_len as usize,
                )
            })
        }
    }
}

// ============================================================================
// Hasselblad (`libraw_hasselblad_makernotes_t`)
// ============================================================================

transparent_view! {
    pub struct HasselbladMakernotes(sys::libraw_hasselblad_makernotes_t);
}

impl HasselbladMakernotes {
    val_getters! {
        base_iso -> i32 : BaseISO,
        gain -> f64 : Gain,
        sensor_code -> i32 : SensorCode,
        sensor_sub_code -> i32 : SensorSubCode,
        coating_code -> i32 : CoatingCode,
        format -> i32 : format,
    }

    pub fn uncropped(&self) -> bool {
        self.0.uncropped != 0
    }

    ref_getters! {
        n_ifd_cm -> &[i32; 2] : nIFD_CM,
        recommended_crop -> &[i32; 2] : RecommendedCrop,
        mn_color_matrix -> &[[f64; 3]; 4] : mnColorMatrix,
    }

    cstr_getters! {
        sensor : Sensor,
        sensor_unit : SensorUnit,
        host_body : HostBody,
        capture_sequence_initiator : CaptureSequenceInitiator,
        sensor_unit_connector : SensorUnitConnector,
    }
}

// ============================================================================
// Fuji (`libraw_fuji_info_t`)
// ============================================================================

transparent_view! {
    pub struct FujiInfo(sys::libraw_fuji_info_t);
}

impl FujiInfo {
    val_getters! {
        expo_mid_point_shift -> f32 : ExpoMidPointShift,
        dynamic_range -> u16 : DynamicRange,
        film_mode -> u16 : FilmMode,
        dynamic_range_setting -> u16 : DynamicRangeSetting,
        development_dynamic_range -> u16 : DevelopmentDynamicRange,
        auto_dynamic_range -> u16 : AutoDynamicRange,
        d_range_priority -> u16 : DRangePriority,
        d_range_priority_auto -> u16 : DRangePriorityAuto,
        d_range_priority_fixed -> u16 : DRangePriorityFixed,
        brightness_compensation -> f32 : BrightnessCompensation,
        focus_mode -> u16 : FocusMode,
        af_mode -> u16 : AFMode,
        priority_settings -> u16 : PrioritySettings,
        focus_settings -> u32 : FocusSettings,
        af_c_settings -> u32 : AF_C_Settings,
        focus_warning -> u16 : FocusWarning,
        flash_mode -> u16 : FlashMode,
        wb_preset -> u16 : WB_Preset,
        shutter_type -> u16 : ShutterType,
        exr_mode -> u16 : ExrMode,
        macro_mode -> u16 : Macro,
        rating -> u32 : Rating,
        crop_mode -> u16 : CropMode,
        raf_data_generation -> i32 : RAFDataGeneration,
        raf_data_version -> u16 : RAFDataVersion,
        drive_mode -> i16 : DriveMode,
        auto_bracketing -> i32 : AutoBracketing,
        sequence_number -> i32 : SequenceNumber,
        series_length -> i32 : SeriesLength,
        image_count -> i32 : ImageCount,
    }

    pub fn is_tsner_dts(&self) -> bool {
        self.0.isTSNERDTS != 0
    }

    ref_getters! {
        focus_pixel -> &[u16; 2] : FocusPixel,
        image_stabilization -> &[u16; 3] : ImageStabilization,
        black_level -> &[u16; 9] : BlackLevel,
        raf_data_image_size_table -> &[u32; 32] : RAFData_ImageSizeTable,
        pixel_shift_offset -> &[f32; 2] : PixelShiftOffset,
    }

    cstr_getters! {
        fuji_model : FujiModel,
        fuji_model2 : FujiModel2,
        serial_signature : SerialSignature,
        sensor_id : SensorID,
        raf_version : RAFVersion,
    }
}

// ============================================================================
// Olympus (`libraw_olympus_makernotes_t`)
// ============================================================================

transparent_view! {
    pub struct OlympusMakernotes(sys::libraw_olympus_makernotes_t);
}

impl OlympusMakernotes {
    val_getters! {
        valid_bits -> u16 : ValidBits,
        tag_x640 -> u32 : tagX640,
        tag_x641 -> u32 : tagX641,
        tag_x642 -> u32 : tagX642,
        tag_x643 -> u32 : tagX643,
        tag_x644 -> u32 : tagX644,
        tag_x645 -> u32 : tagX645,
        tag_x646 -> u32 : tagX646,
        tag_x647 -> u32 : tagX647,
        tag_x648 -> u32 : tagX648,
        tag_x649 -> u32 : tagX649,
        tag_x650 -> u32 : tagX650,
        tag_x651 -> u32 : tagX651,
        tag_x652 -> u32 : tagX652,
        tag_x653 -> u32 : tagX653,
        color_space -> u16 : ColorSpace,
        auto_focus -> u16 : AutoFocus,
        af_point -> u16 : AFPoint,
        af_result -> u16 : AFResult,
        af_fine_tune -> u8 : AFFineTune,
        zoom_step_count -> u16 : ZoomStepCount,
        focus_step_count -> u16 : FocusStepCount,
        focus_step_infinity -> u16 : FocusStepInfinity,
        focus_step_near -> u16 : FocusStepNear,
        focus_distance -> f64 : FocusDistance,
        live_nd_factor -> u32 : LiveNDfactor,
        panorama_mode -> u16 : Panorama_mode,
        panorama_frame_num -> u16 : Panorama_frameNum,
    }

    pub fn is_live_nd(&self) -> bool {
        self.0.isLiveND != 0
    }

    ref_getters! {
        sensor_calibration -> &[i32; 2] : SensorCalibration,
        drive_mode -> &[u16; 5] : DriveMode,
        focus_mode -> &[u16; 2] : FocusMode,
        af_areas -> &[u32; 64] : AFAreas,
        af_point_selected -> &[f64; 5] : AFPointSelected,
        af_fine_tune_adj -> &[i16; 3] : AFFineTuneAdj,
        special_mode -> &[u32; 3] : SpecialMode,
        aspect_frame -> &[u16; 4] : AspectFrame,
        stacked_image -> &[u32; 2] : StackedImage,
    }

    cstr_getters! {
        camera_type2 : CameraType2,
    }
}

// ============================================================================
// Sony (`libraw_sony_info_t`)
// ============================================================================

transparent_view! {
    pub struct SonyInfo(sys::libraw_sony_info_t);
}

impl SonyInfo {
    val_getters! {
        camera_type -> u16 : CameraType,
        sony_0x9400_version -> u8 : Sony0x9400_version,
        sony_0x9400_release_mode2 -> u8 : Sony0x9400_ReleaseMode2,
        sony_0x9400_sequence_image_number -> u32 : Sony0x9400_SequenceImageNumber,
        sony_0x9400_sequence_length1 -> u8 : Sony0x9400_SequenceLength1,
        sony_0x9400_sequence_file_number -> u32 : Sony0x9400_SequenceFileNumber,
        sony_0x9400_sequence_length2 -> u8 : Sony0x9400_SequenceLength2,
        af_area_mode_setting -> u8 : AFAreaModeSetting,
        af_area_mode -> u16 : AFAreaMode,
        af_point_selected -> u8 : AFPointSelected,
        af_point_selected_0x201e -> u8 : AFPointSelected_0x201e,
        n_af_points_used -> i16 : nAFPointsUsed,
        af_tracking -> u8 : AFTracking,
        af_type -> u8 : AFType,
        focus_position -> u16 : FocusPosition,
        af_micro_adj_value -> i8 : AFMicroAdjValue,
        af_micro_adj_on -> i8 : AFMicroAdjOn,
        af_micro_adj_registered_lenses -> u8 : AFMicroAdjRegisteredLenses,
        variable_low_pass_filter -> u16 : VariableLowPassFilter,
        long_exposure_noise_reduction -> u32 : LongExposureNoiseReduction,
        high_iso_noise_reduction -> u16 : HighISONoiseReduction,
        group2010 -> u16 : group2010,
        group9050 -> u16 : group9050,
        len_group9050 -> u16 : len_group9050,
        real_iso_offset -> u16 : real_iso_offset,
        metering_mode_offset -> u16 : MeteringMode_offset,
        exposure_program_offset -> u16 : ExposureProgram_offset,
        release_mode2_offset -> u16 : ReleaseMode2_offset,
        minolta_cam_id -> u32 : MinoltaCamID,
        firmware -> f32 : firmware,
        image_count3_offset -> u16 : ImageCount3_offset,
        image_count3 -> u32 : ImageCount3,
        electronic_front_curtain_shutter -> u32 : ElectronicFrontCurtainShutter,
        metering_mode2 -> u16 : MeteringMode2,
        shot_number_since_power_up -> u32 : ShotNumberSincePowerUp,
        pixel_shift_group_prefix -> u16 : PixelShiftGroupPrefix,
        pixel_shift_group_id -> u32 : PixelShiftGroupID,
        prd_image_height -> u16 : prd_ImageHeight,
        prd_image_width -> u16 : prd_ImageWidth,
        prd_total_bps -> u16 : prd_Total_bps,
        prd_active_bps -> u16 : prd_Active_bps,
        prd_storage_method -> u16 : prd_StorageMethod,
        prd_bayer_pattern -> u16 : prd_BayerPattern,
        sony_raw_file_type -> u16 : SonyRawFileType,
        raw_file_type -> u16 : RAWFileType,
        raw_size_type -> u16 : RawSizeType,
        quality -> u32 : Quality,
        file_format -> u16 : FileFormat,
        aspect_ratio -> f32 : AspectRatio,
    }

    pub fn n_shots_in_pixel_shift_group(&self) -> i8 {
        self.0.nShotsInPixelShiftGroup as i8
    }

    pub fn num_in_pixel_shift_group(&self) -> i8 {
        self.0.numInPixelShiftGroup as i8
    }

    ref_getters! {
        flexible_spot_position -> &[u16; 2] : FlexibleSpotPosition,
        af_points_used -> &[u8; 10] : AFPointsUsed,
        focus_location -> &[u16; 4] : FocusLocation,
        hdr -> &[u16; 2] : HDR,
    }

    cstr_getters! {
        sony_date_time : SonyDateTime,
        meta_version : MetaVersion,
    }
}

// ============================================================================
// Kodak (`libraw_kodak_makernotes_t`)
// ============================================================================

transparent_view! {
    pub struct KodakMakernotes(sys::libraw_kodak_makernotes_t);
}

impl KodakMakernotes {
    val_getters! {
        black_level_top -> u16 : BlackLevelTop,
        black_level_bottom -> u16 : BlackLevelBottom,
        offset_left -> i16 : offset_left,
        offset_top -> i16 : offset_top,
        clip_black -> u16 : clipBlack,
        clip_white -> u16 : clipWhite,
        val018percent -> u16 : val018percent,
        val100percent -> u16 : val100percent,
        val170percent -> u16 : val170percent,
        maker_note_kodak8a -> i16 : MakerNoteKodak8a,
        iso_calibration_gain -> f32 : ISOCalibrationGain,
        analog_iso -> f32 : AnalogISO,
    }

    ref_getters! {
        romm_cam_daylight -> &[[f32; 3]; 3] : romm_camDaylight,
        romm_cam_tungsten -> &[[f32; 3]; 3] : romm_camTungsten,
        romm_cam_fluorescent -> &[[f32; 3]; 3] : romm_camFluorescent,
        romm_cam_flash -> &[[f32; 3]; 3] : romm_camFlash,
        romm_cam_custom -> &[[f32; 3]; 3] : romm_camCustom,
        romm_cam_auto -> &[[f32; 3]; 3] : romm_camAuto,
    }
}

// ============================================================================
// Panasonic (`libraw_panasonic_makernotes_t`)
// ============================================================================

transparent_view! {
    pub struct PanasonicMakernotes(sys::libraw_panasonic_makernotes_t);
}

impl PanasonicMakernotes {
    val_getters! {
        compression -> u16 : Compression,
        black_level_dim -> u16 : BlackLevelDim,
        multishot -> u32 : Multishot,
        gamma -> f32 : gamma,
        focus_step_near -> i16 : FocusStepNear,
        focus_step_count -> i16 : FocusStepCount,
        zoom_position -> u32 : ZoomPosition,
        lens_manufacturer -> u32 : LensManufacturer,
    }

    ref_getters! {
        black_level -> &[f32; 8] : BlackLevel,
        high_iso_multiplier -> &[i32; 3] : HighISOMultiplier,
    }
}

// ============================================================================
// Pentax (`libraw_pentax_makernotes_t`)
// ============================================================================

transparent_view! {
    pub struct PentaxMakernotes(sys::libraw_pentax_makernotes_t);
}

impl PentaxMakernotes {
    val_getters! {
        af_point_selected_area -> u16 : AFPointSelected_Area,
        af_points_in_focus_version -> i32 : AFPointsInFocus_version,
        af_points_in_focus -> u32 : AFPointsInFocus,
        focus_position -> u16 : FocusPosition,
        af_adjustment -> i16 : AFAdjustment,
        af_point_mode -> u8 : AFPointMode,
        multi_exposure -> u8 : MultiExposure,
        quality -> u16 : Quality,
    }

    ref_getters! {
        drive_mode -> &[u8; 4] : DriveMode,
        focus_mode -> &[u16; 2] : FocusMode,
        af_point_selected -> &[u16; 2] : AFPointSelected,
        dynamic_range_expansion -> &[u8; 4] : DynamicRangeExpansion,
    }
}

// ============================================================================
// Phase One (`libraw_p1_makernotes_t`)
// ============================================================================

transparent_view! {
    pub struct PhaseOneMakernotes(sys::libraw_p1_makernotes_t);
}

impl PhaseOneMakernotes {
    cstr_getters! {
        software : Software,
        system_type : SystemType,
        firmware_string : FirmwareString,
        system_model : SystemModel,
    }
}

// ============================================================================
// Ricoh (`libraw_ricoh_makernotes_t`)
// ============================================================================

transparent_view! {
    pub struct RicohMakernotes(sys::libraw_ricoh_makernotes_t);
}

impl RicohMakernotes {
    val_getters! {
        af_status -> u16 : AFStatus,
        af_area_mode -> u16 : AFAreaMode,
        sensor_width -> u32 : SensorWidth,
        sensor_height -> u32 : SensorHeight,
        cropped_image_width -> u32 : CroppedImageWidth,
        cropped_image_height -> u32 : CroppedImageHeight,
        wide_adapter -> u16 : WideAdapter,
        crop_mode -> u16 : CropMode,
        nd_filter -> u16 : NDFilter,
        auto_bracketing -> u16 : AutoBracketing,
        macro_mode -> u16 : MacroMode,
        flash_mode -> u16 : FlashMode,
        flash_exposure_comp -> f64 : FlashExposureComp,
        manual_flash_output -> f64 : ManualFlashOutput,
    }

    ref_getters! {
        af_area_x_position -> &[u32; 2] : AFAreaXPosition,
        af_area_y_position -> &[u32; 2] : AFAreaYPosition,
    }
}

// ============================================================================
// Samsung (`libraw_samsung_makernotes_t`)
// ============================================================================

transparent_view! {
    pub struct SamsungMakernotes(sys::libraw_samsung_makernotes_t);
}

impl SamsungMakernotes {
    val_getters! {
        digital_gain -> f64 : DigitalGain,
        device_type -> i32 : DeviceType,
    }

    ref_getters! {
        image_size_full -> &[u32; 4] : ImageSizeFull,
        image_size_crop -> &[u32; 4] : ImageSizeCrop,
        color_space -> &[i32; 2] : ColorSpace,
        key -> &[u32; 11] : key,
    }

    cstr_getters! {
        lens_firmware : LensFirmware,
    }
}

// ============================================================================
// Common Metadata (`libraw_metadata_common_t`) & AfInfoItem (`libraw_afinfo_item_t`)
// ============================================================================

transparent_view! {
    /// Raw AF info data block (`libraw_afinfo_item_t`).
    pub struct AfInfoItem(sys::libraw_afinfo_item_t);
}

impl AfInfoItem {
    val_getters! {
        tag -> u32 : AFInfoData_tag,
        order -> i16 : AFInfoData_order,
        version -> u32 : AFInfoData_version,
        length -> u32 : AFInfoData_length,
    }

    pub fn data(&self) -> Option<&[u8]> {
        if self.0.AFInfoData.is_null() || self.0.AFInfoData_length == 0 {
            None
        } else {
            Some(unsafe {
                slice::from_raw_parts(self.0.AFInfoData, self.0.AFInfoData_length as usize)
            })
        }
    }
}

transparent_view! {
    /// Common camera/sensor metadata (`libraw_metadata_common_t`, `makernotes.common`).
    pub struct CommonMetadata(sys::libraw_metadata_common_t);
}

impl CommonMetadata {
    val_getters! {
        flash_ec -> f32 : FlashEC,
        flash_gn -> f32 : FlashGN,
        camera_temperature -> f32 : CameraTemperature,
        sensor_temperature -> f32 : SensorTemperature,
        sensor_temperature2 -> f32 : SensorTemperature2,
        lens_temperature -> f32 : LensTemperature,
        ambient_temperature -> f32 : AmbientTemperature,
        battery_temperature -> f32 : BatteryTemperature,
        exif_ambient_temperature -> f32 : exifAmbientTemperature,
        exif_humidity -> f32 : exifHumidity,
        exif_pressure -> f32 : exifPressure,
        exif_water_depth -> f32 : exifWaterDepth,
        exif_acceleration -> f32 : exifAcceleration,
        exif_camera_elevation_angle -> f32 : exifCameraElevationAngle,
        real_iso -> f32 : real_ISO,
        exif_exposure_index -> f32 : exifExposureIndex,
        color_space -> u16 : ColorSpace,
        exposure_calibration_shift -> f32 : ExposureCalibrationShift,
        afcount -> i32 : afcount,
    }

    cstr_getters! {
        firmware : firmware,
    }

    pub fn afdata(&self) -> &[AfInfoItem; 4] {
        AfInfoItem::from_array(&self.0.afdata)
    }
}
