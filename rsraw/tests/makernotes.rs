use std::path::PathBuf;

use rsraw::LibRaw;

fn asset(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/assets")
        .join(name)
}

#[test]
fn test_all_makernotes_accessors() {
    let lr_nikon = LibRaw::from_file(asset("test-z8.NEF")).unwrap();
    let lr_sony = LibRaw::from_file(asset("test-a7rm4.ARW")).unwrap();

    let mn = lr_nikon.makernotes();

    // Canon
    let c = mn.canon();
    let _ = (
        c.color_data_ver(),
        c.color_data_sub_ver(),
        c.specular_white_level(),
        c.normal_white_level(),
        c.channel_black_level(),
        c.average_black_level(),
        c.multishot(),
        c.metering_mode(),
        c.spot_metering_mode(),
        c.flash_metering_mode(),
        c.flash_exposure_lock(),
        c.exposure_mode(),
        c.ae_setting(),
        c.image_stabilization(),
        c.flash_mode(),
        c.flash_activity(),
        c.flash_bits(),
        c.manual_flash_output(),
        c.flash_output(),
        c.flash_guide_number(),
        c.continuous_drive(),
        c.sensor_width(),
        c.sensor_height(),
        c.af_micro_adj_mode(),
        c.af_micro_adj_value(),
        c.makernotes_flip(),
        c.auto_rotate_mode(),
        c.record_mode(),
        c.sraw_quality(),
        c.wbi(),
        c.rf_lens_id(),
        c.auto_lighting_optimizer(),
        c.highlight_tone_priority(),
        c.quality(),
        c.canon_log(),
        c.as_shot_ct(),
        c.default_crop_absolute(),
        c.recommended_image_area(),
        c.left_optical_black(),
        c.upper_optical_black(),
        c.active_area(),
        c.iso_gain(),
    );

    // Nikon (live data from Z 8)
    let n = mn.nikon();
    assert!(n.sensor_width() > 0);
    assert!(n.sensor_height() > 0);
    let _ = (
        n.exposure_bracket_value(),
        n.active_d_lighting(),
        n.shooting_mode(),
        n.image_stabilization(),
        n.vibration_reduction(),
        n.vr_mode(),
        n.flash_setting(),
        n.flash_type(),
        n.flash_exposure_compensation(),
        n.external_flash_exposure_comp(),
        n.flash_exposure_bracket_value(),
        n.flash_mode(),
        n.flash_exposure_compensation2(),
        n.flash_exposure_compensation3(),
        n.flash_exposure_compensation4(),
        n.flash_source(),
        n.flash_firmware(),
        n.external_flash_flags(),
        n.flash_control_commander_mode(),
        n.flash_output_and_compensation(),
        n.flash_focal_length(),
        n.flash_gn_distance(),
        n.flash_group_control_mode(),
        n.flash_group_output_and_compensation(),
        n.flash_color_filter(),
        n.nef_compression(),
        n.exposure_mode(),
        n.exposure_program(),
        n.n_me_shots(),
        n.me_gain_on(),
        n.me_wb(),
        n.af_fine_tune(),
        n.af_fine_tune_index(),
        n.af_fine_tune_adj(),
        n.lens_data_version(),
        n.flash_info_version(),
        n.color_balance_version(),
        n.key(),
        n.nef_bit_depth(),
        n.high_speed_crop_format(),
        n.sensor_high_speed_crop(),
        n.active_d_lighting_alt(),
        n.picture_control_version(),
        n.picture_control_name(),
        n.picture_control_base(),
        n.shot_info_version(),
        n.shot_info_firmware(),
        n.burst_table_0x0056(),
        n.burst_table_0x0056_ver(),
        n.burst_table_0x0056_gid(),
        n.burst_table_0x0056_fnum(),
        n.makernotes_flip(),
        n.roll_angle(),
        n.pitch_angle(),
        n.yaw_angle(),
    );

    // Hasselblad
    let h = mn.hasselblad();
    let _ = (
        h.base_iso(),
        h.gain(),
        h.sensor(),
        h.sensor_unit(),
        h.host_body(),
        h.sensor_code(),
        h.sensor_sub_code(),
        h.coating_code(),
        h.uncropped(),
        h.capture_sequence_initiator(),
        h.sensor_unit_connector(),
        h.format(),
        h.n_ifd_cm(),
        h.recommended_crop(),
        h.mn_color_matrix(),
    );

    // Fuji
    let f = mn.fuji();
    let _ = (
        f.expo_mid_point_shift(),
        f.dynamic_range(),
        f.film_mode(),
        f.dynamic_range_setting(),
        f.development_dynamic_range(),
        f.auto_dynamic_range(),
        f.d_range_priority(),
        f.d_range_priority_auto(),
        f.d_range_priority_fixed(),
        f.fuji_model(),
        f.fuji_model2(),
        f.brightness_compensation(),
        f.focus_mode(),
        f.af_mode(),
        f.focus_pixel(),
        f.priority_settings(),
        f.focus_settings(),
        f.af_c_settings(),
        f.focus_warning(),
        f.image_stabilization(),
        f.flash_mode(),
        f.wb_preset(),
        f.shutter_type(),
        f.exr_mode(),
        f.macro_mode(),
        f.rating(),
        f.crop_mode(),
        f.serial_signature(),
        f.sensor_id(),
        f.raf_version(),
        f.raf_data_generation(),
        f.raf_data_version(),
        f.is_tsner_dts(),
        f.drive_mode(),
        f.black_level(),
        f.raf_data_image_size_table(),
        f.auto_bracketing(),
        f.sequence_number(),
        f.series_length(),
        f.pixel_shift_offset(),
        f.image_count(),
    );

    // Olympus
    let o = mn.olympus();
    let _ = (
        o.camera_type2(),
        o.valid_bits(),
        o.tag_x640(),
        o.tag_x641(),
        o.tag_x642(),
        o.tag_x643(),
        o.tag_x644(),
        o.tag_x645(),
        o.tag_x646(),
        o.tag_x647(),
        o.tag_x648(),
        o.tag_x649(),
        o.tag_x650(),
        o.tag_x651(),
        o.tag_x652(),
        o.tag_x653(),
        o.sensor_calibration(),
        o.drive_mode(),
        o.color_space(),
        o.focus_mode(),
        o.auto_focus(),
        o.af_point(),
        o.af_areas(),
        o.af_point_selected(),
        o.af_result(),
        o.af_fine_tune(),
        o.af_fine_tune_adj(),
        o.special_mode(),
        o.zoom_step_count(),
        o.focus_step_count(),
        o.focus_step_infinity(),
        o.focus_step_near(),
        o.focus_distance(),
        o.aspect_frame(),
        o.stacked_image(),
        o.is_live_nd(),
        o.live_nd_factor(),
        o.panorama_mode(),
        o.panorama_frame_num(),
    );

    // Sony (live data from ILCE-7RM4)
    let s = lr_sony.makernotes().sony();
    assert!(s.file_format() > 0);
    let _ = (
        s.camera_type(),
        s.sony_0x9400_version(),
        s.sony_0x9400_release_mode2(),
        s.sony_0x9400_sequence_image_number(),
        s.sony_0x9400_sequence_length1(),
        s.sony_0x9400_sequence_file_number(),
        s.sony_0x9400_sequence_length2(),
        s.af_area_mode_setting(),
        s.af_area_mode(),
        s.flexible_spot_position(),
        s.af_point_selected(),
        s.af_point_selected_0x201e(),
        s.n_af_points_used(),
        s.af_points_used(),
        s.af_tracking(),
        s.af_type(),
        s.focus_location(),
        s.focus_position(),
        s.af_micro_adj_value(),
        s.af_micro_adj_on(),
        s.af_micro_adj_registered_lenses(),
        s.variable_low_pass_filter(),
        s.long_exposure_noise_reduction(),
        s.high_iso_noise_reduction(),
        s.hdr(),
        s.group2010(),
        s.group9050(),
        s.len_group9050(),
        s.real_iso_offset(),
        s.metering_mode_offset(),
        s.exposure_program_offset(),
        s.release_mode2_offset(),
        s.minolta_cam_id(),
        s.firmware(),
        s.image_count3_offset(),
        s.image_count3(),
        s.electronic_front_curtain_shutter(),
        s.metering_mode2(),
        s.sony_date_time(),
        s.shot_number_since_power_up(),
        s.pixel_shift_group_prefix(),
        s.pixel_shift_group_id(),
        s.n_shots_in_pixel_shift_group(),
        s.num_in_pixel_shift_group(),
        s.prd_image_height(),
        s.prd_image_width(),
        s.prd_total_bps(),
        s.prd_active_bps(),
        s.prd_storage_method(),
        s.prd_bayer_pattern(),
        s.sony_raw_file_type(),
        s.raw_file_type(),
        s.raw_size_type(),
        s.quality(),
        s.meta_version(),
        s.aspect_ratio(),
    );

    // Kodak
    let k = mn.kodak();
    let _ = (
        k.black_level_top(),
        k.black_level_bottom(),
        k.offset_left(),
        k.offset_top(),
        k.clip_black(),
        k.clip_white(),
        k.romm_cam_daylight(),
        k.romm_cam_tungsten(),
        k.romm_cam_fluorescent(),
        k.romm_cam_flash(),
        k.romm_cam_custom(),
        k.romm_cam_auto(),
        k.val018percent(),
        k.val100percent(),
        k.val170percent(),
        k.maker_note_kodak8a(),
        k.iso_calibration_gain(),
        k.analog_iso(),
    );

    // Panasonic
    let pa = mn.panasonic();
    let _ = (
        pa.compression(),
        pa.black_level_dim(),
        pa.black_level(),
        pa.multishot(),
        pa.gamma(),
        pa.high_iso_multiplier(),
        pa.focus_step_near(),
        pa.focus_step_count(),
        pa.zoom_position(),
        pa.lens_manufacturer(),
    );

    // Pentax
    let pe = mn.pentax();
    let _ = (
        pe.drive_mode(),
        pe.focus_mode(),
        pe.af_point_selected(),
        pe.af_point_selected_area(),
        pe.af_points_in_focus_version(),
        pe.af_points_in_focus(),
        pe.focus_position(),
        pe.dynamic_range_expansion(),
        pe.af_adjustment(),
        pe.af_point_mode(),
        pe.multi_exposure(),
        pe.quality(),
    );

    // Phase One
    let p1 = mn.phaseone();
    let _ = (
        p1.software(),
        p1.system_type(),
        p1.firmware_string(),
        p1.system_model(),
    );

    // Ricoh
    let r = mn.ricoh();
    let _ = (
        r.af_status(),
        r.af_area_x_position(),
        r.af_area_y_position(),
        r.af_area_mode(),
        r.sensor_width(),
        r.sensor_height(),
        r.cropped_image_width(),
        r.cropped_image_height(),
        r.wide_adapter(),
        r.crop_mode(),
        r.nd_filter(),
        r.auto_bracketing(),
        r.macro_mode(),
        r.flash_mode(),
        r.flash_exposure_comp(),
        r.manual_flash_output(),
    );

    // Samsung
    let sa = mn.samsung();
    let _ = (
        sa.image_size_full(),
        sa.image_size_crop(),
        sa.color_space(),
        sa.key(),
        sa.digital_gain(),
        sa.device_type(),
        sa.lens_firmware(),
    );

    // CommonMetadata & AfInfoItem
    let cm = mn.common();
    let _ = (
        cm.flash_ec(),
        cm.flash_gn(),
        cm.camera_temperature(),
        cm.sensor_temperature(),
        cm.sensor_temperature2(),
        cm.lens_temperature(),
        cm.ambient_temperature(),
        cm.battery_temperature(),
        cm.exif_ambient_temperature(),
        cm.exif_humidity(),
        cm.exif_pressure(),
        cm.exif_water_depth(),
        cm.exif_acceleration(),
        cm.exif_camera_elevation_angle(),
        cm.real_iso(),
        cm.exif_exposure_index(),
        cm.color_space(),
        cm.firmware(),
        cm.exposure_calibration_shift(),
        cm.afcount(),
    );
    for af in cm.afdata() {
        let _ = (af.tag(), af.order(), af.version(), af.length(), af.data());
    }
}
