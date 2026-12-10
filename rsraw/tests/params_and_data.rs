use std::path::PathBuf;

use rsraw::LibRaw;

fn asset(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/assets")
        .join(name)
}

#[test]
fn test_output_params_all_getters_and_setters() {
    let mut lr = LibRaw::new().unwrap();

    // Owned path setters & read-only path getters
    lr.set_output_profile(Some("/tmp/out.icc")).unwrap();
    lr.set_camera_profile(Some("/tmp/cam.icc")).unwrap();
    lr.set_bad_pixels(Some("/tmp/bad.txt")).unwrap();
    lr.set_dark_frame(Some("/tmp/dark.pgm")).unwrap();
    assert_eq!(lr.params().output_profile().as_deref(), Some("/tmp/out.icc"));
    assert_eq!(lr.params().camera_profile().as_deref(), Some("/tmp/cam.icc"));
    assert_eq!(lr.params().bad_pixels().as_deref(), Some("/tmp/bad.txt"));
    assert_eq!(lr.params().dark_frame().as_deref(), Some("/tmp/dark.pgm"));
    lr.set_output_profile::<&str>(None).unwrap();
    lr.set_camera_profile::<&str>(None).unwrap();
    lr.set_bad_pixels::<&str>(None).unwrap();
    lr.set_dark_frame::<&str>(None).unwrap();
    assert!(lr.params().output_profile().is_none());
    assert!(lr.params().camera_profile().is_none());
    assert!(lr.params().bad_pixels().is_none());
    assert!(lr.params().dark_frame().is_none());

    // Every scalar/array getter & setter on OutputParams
    let p = lr.params_mut();
    p.set_greybox([1, 2, 3, 4]);
    assert_eq!(p.greybox(), &[1, 2, 3, 4]);

    p.set_cropbox([10, 20, 300, 400]);
    assert_eq!(p.cropbox(), &[10, 20, 300, 400]);

    p.set_aber([1.0, 0.99, 1.01, 1.0]);
    assert_eq!(p.aber(), &[1.0, 0.99, 1.01, 1.0]);

    p.set_gamm([1.0 / 2.4, 12.92, 0.0, 0.0, 0.0, 0.0]);
    assert_eq!(p.gamm()[1], 12.92);

    p.set_user_mul([2.0, 1.0, 1.5, 1.0]);
    assert_eq!(p.user_mul(), &[2.0, 1.0, 1.5, 1.0]);

    p.set_bright(1.25);
    assert_eq!(p.bright(), 1.25);

    p.set_threshold(100.0);
    assert_eq!(p.threshold(), 100.0);

    p.set_half_size(true);
    assert!(p.half_size());

    p.set_four_color_rgb(true);
    assert!(p.four_color_rgb());

    p.set_highlight(5);
    assert_eq!(p.highlight(), 5);

    p.set_use_auto_wb(true);
    assert!(p.use_auto_wb());

    p.set_use_camera_wb(true);
    assert!(p.use_camera_wb());

    p.set_use_camera_matrix(3);
    assert_eq!(p.use_camera_matrix(), 3);

    p.set_output_color(2);
    assert_eq!(p.output_color(), 2);

    p.set_output_bps(16);
    assert_eq!(p.output_bps(), 16);

    p.set_output_tiff(true);
    assert!(p.output_tiff());

    p.set_output_flags(1);
    assert_eq!(p.output_flags(), 1);

    p.set_user_flip(3);
    assert_eq!(p.user_flip(), 3);

    p.set_user_qual(11);
    assert_eq!(p.user_qual(), 11);

    p.set_user_black(512);
    assert_eq!(p.user_black(), 512);

    p.set_user_cblack([10, 11, 12, 13]);
    assert_eq!(p.user_cblack(), &[10, 11, 12, 13]);

    p.set_user_sat(15000);
    assert_eq!(p.user_sat(), 15000);

    p.set_med_passes(2);
    assert_eq!(p.med_passes(), 2);

    p.set_auto_bright_thr(0.02);
    assert_eq!(p.auto_bright_thr(), 0.02);

    p.set_adjust_maximum_thr(0.8);
    assert_eq!(p.adjust_maximum_thr(), 0.8);

    p.set_no_auto_bright(true);
    assert!(p.no_auto_bright());

    p.set_use_fuji_rotate(0);
    assert_eq!(p.use_fuji_rotate(), 0);

    p.set_use_p1_correction(true);
    assert!(p.use_p1_correction());

    p.set_green_matching(true);
    assert!(p.green_matching());

    p.set_dcb_iterations(4);
    assert_eq!(p.dcb_iterations(), 4);

    p.set_dcb_enhance_fl(true);
    assert!(p.dcb_enhance_fl());

    p.set_fbdd_noiserd(2);
    assert_eq!(p.fbdd_noiserd(), 2);

    p.set_exp_correc(true);
    assert!(p.exp_correc());

    p.set_exp_shift(2.0);
    assert_eq!(p.exp_shift(), 2.0);

    p.set_exp_preser(0.5);
    assert_eq!(p.exp_preser(), 0.5);

    p.set_no_auto_scale(true);
    assert!(p.no_auto_scale());

    p.set_no_interpolation(true);
    assert!(p.no_interpolation());
}

#[test]
fn test_raw_unpack_params_all_getters_and_setters() {
    let mut lr = LibRaw::new().unwrap();
    let rp = lr.rawparams_mut();

    rp.set_use_rawspeed(1);
    assert_eq!(rp.use_rawspeed(), 1);

    rp.set_use_dngsdk(2);
    assert_eq!(rp.use_dngsdk(), 2);

    rp.set_options(0x10);
    assert_eq!(rp.options(), 0x10);

    rp.set_shot_select(1);
    assert_eq!(rp.shot_select(), 1);

    rp.set_specials(0x04);
    assert_eq!(rp.specials(), 0x04);

    rp.set_max_raw_memory_mb(1024);
    assert_eq!(rp.max_raw_memory_mb(), 1024);

    rp.set_sony_arw2_posterization_thr(5);
    assert_eq!(rp.sony_arw2_posterization_thr(), 5);

    rp.set_coolscan_nef_gamma(2.2);
    assert_eq!(rp.coolscan_nef_gamma(), 2.2);

    rp.set_p4shot_order("3102").unwrap();
    assert_eq!(rp.p4shot_order(), "3102");

    rp.set_cr3_maxframes(64);
    assert_eq!(rp.cr3_maxframes(), 64);

    // Read-only accessor via `rawparams()`
    assert_eq!(lr.rawparams().cr3_maxframes(), 64);
}

#[test]
fn test_all_data_and_metadata_accessors() {
    let mut lr = LibRaw::from_file(asset("test-z8.NEF")).unwrap();
    lr.unpack().unwrap();
    lr.unpack_thumb().unwrap();

    // ImageParams (`idata`)
    let id = lr.idata();
    assert_eq!(id.guard().len(), 4);
    assert_eq!(id.make(), "Nikon");
    assert_eq!(id.model(), "Z 8");
    assert_eq!(id.software(), "Ver.02.00");
    assert_eq!(id.normalized_make(), "Nikon");
    assert_eq!(id.normalized_model(), "Z 8");
    assert!(id.maker_index() > 0);
    assert_eq!(id.raw_count(), 1);
    assert_eq!(id.dng_version(), 0);
    assert!(!id.is_foveon());
    assert_eq!(id.colors(), 3);
    assert_ne!(id.filters(), 0);
    assert_eq!(id.xtrans().len(), 6);
    assert_eq!(id.xtrans_abs().len(), 6);
    assert_eq!(id.cdesc(), "RGBG");
    let _ = id.xmpdata();

    // ImageSizes (`sizes`)
    let sz = lr.sizes();
    assert!(sz.raw_height() >= sz.height());
    assert!(sz.raw_width() >= sz.width());
    let _ = sz.top_margin();
    let _ = sz.left_margin();
    assert!(sz.iheight() > 0);
    assert!(sz.iwidth() > 0);
    assert!(sz.raw_pitch() > 0);
    assert!(sz.pixel_aspect() > 0.0);
    let _ = sz.flip();
    assert_eq!(sz.mask().len(), 8);
    let _ = sz.raw_aspect();
    assert_eq!(sz.raw_inset_crops().len(), 2);

    // ColorData (`color`) + DngLevels + DngRawOpcode
    let c = lr.color();
    assert_eq!(c.curve().len(), 65536);
    assert_eq!(c.cblack().len(), 4104);
    let _ = c.black();
    let _ = c.data_maximum();
    assert!(c.maximum() > 0);
    assert_eq!(c.linear_max().len(), 4);
    let _ = c.fmaximum();
    let _ = c.fnorm();
    assert_eq!(c.white().len(), 8);
    assert_eq!(c.cam_mul().len(), 4);
    assert_eq!(c.pre_mul().len(), 4);
    assert_eq!(c.cmatrix().len(), 3);
    assert_eq!(c.ccm().len(), 3);
    assert_eq!(c.rgb_cam().len(), 3);
    assert_eq!(c.cam_xyz().len(), 4);
    let _ = c.phase_one_data().format;
    let _ = c.flash_used();
    let _ = c.canon_ev();
    let _ = c.model2();
    let _ = c.unique_camera_model();
    let _ = c.localized_camera_model();
    let _ = c.image_unique_id();
    let _ = c.raw_data_unique_id();
    let _ = c.original_raw_filename();
    let _ = c.profile();
    assert_eq!(c.black_stat().len(), 8);
    assert_eq!(c.dng_color().len(), 2);
    assert_eq!(c.wb_coeffs().len(), 256);
    assert_eq!(c.wbct_coeffs().len(), 64);
    let _ = c.as_shot_wb_applied();
    assert_eq!(c.p1_color().len(), 2);
    assert!(c.raw_bps() > 0);
    let _ = c.exif_color_space();
    assert_eq!(c.as_shot_wb_corr().len(), 4);

    let dl = c.dng_levels();
    let _ = dl.parsedfields();
    assert_eq!(dl.dng_cblack().len(), 4104);
    let _ = dl.dng_black();
    assert_eq!(dl.dng_fcblack().len(), 4104);
    let _ = dl.dng_fblack();
    assert_eq!(dl.dng_whitelevel().len(), 4);
    assert_eq!(dl.default_crop().len(), 4);
    assert_eq!(dl.user_crop().len(), 4);
    let _ = dl.preview_colorspace();
    assert_eq!(dl.analogbalance().len(), 4);
    assert_eq!(dl.asshotneutral().len(), 4);
    let _ = dl.baseline_exposure();
    let _ = dl.linear_response_limit();
    for op in dl.rawopcodes() {
        let expected_len = (!op.is_empty()).then_some(op.len() as usize);
        assert_eq!(op.data().map(|d| d.len()), expected_len);
    }

    // ImgOther (`other`) + GpsInfo
    let o = lr.other();
    assert_eq!(o.iso_speed(), 250.0);
    assert!(o.shutter() > 0.0);
    assert_eq!(o.aperture(), 3.5);
    assert_eq!(o.focal_len(), 105.0);
    assert!(o.timestamp() > 0);
    let _ = o.shot_order();
    assert_eq!(o.gpsdata().len(), 32);
    let _ = o.desc();
    assert_eq!(o.artist(), "HEXILEE");
    assert_eq!(o.analogbalance().len(), 4);

    let g = o.parsed_gps();
    assert_eq!(g.latitude().len(), 3);
    assert_eq!(g.longitude().len(), 3);
    assert_eq!(g.gpstimestamp().len(), 3);
    let _ = g.altitude();
    let _ = g.altref();
    let _ = g.latref();
    let _ = g.longref();
    let _ = g.gpsstatus();
    let _ = g.gpsparsed();

    // Thumbnail & ThumbsList & ThumbnailItem
    let th = lr.thumbnail();
    let _ = th.tformat();
    assert!(th.twidth() > 0);
    assert!(th.theight() > 0);
    assert!(th.tlength() > 0);
    let _ = th.tcolors();
    assert!(th.thumb().is_some());

    let tl = lr.thumbs_list();
    assert!(tl.thumbcount() > 0);
    for item in tl.thumblist() {
        let _ = item.tformat();
        let _ = item.twidth();
        let _ = item.theight();
        let _ = item.tflip();
        let _ = item.tlength();
        let _ = item.tmisc();
        let _ = item.toffset();
    }

    // RawData
    let rd = lr.rawdata();
    assert_eq!(rd.iparams().make(), "Nikon");
    assert!(rd.sizes().raw_width() > 0);
    let _ = rd.ioparams().shrink;
    assert!(rd.color().maximum() > 0);
    assert!(rd.raw_image().is_some());
    assert!(rd.color4_image().is_none());
    assert!(rd.color3_image().is_none());
    assert!(rd.float_image().is_none());
    assert!(rd.float3_image().is_none());
    assert!(rd.float4_image().is_none());
    assert!(rd.ph1_cblack().is_none());
    assert!(rd.ph1_rblack().is_none());

    // LensInfo + MakernotesLens
    let l = lr.lens();
    assert_eq!(l.min_focal(), 105.0);
    assert_eq!(l.max_focal(), 105.0);
    assert_eq!(l.max_ap4_min_focal(), 2.8);
    assert_eq!(l.max_ap4_max_focal(), 2.8);
    let _ = l.exif_max_ap();
    assert_eq!(l.lens_make(), "NIKON");
    assert_eq!(l.lens(), "NIKKOR Z MC 105mm f/2.8 VR S");
    assert_eq!(l.lens_serial().trim(), "20044280");
    let _ = l.internal_lens_serial();
    assert_eq!(l.focal_length_in_35mm_format(), 105);
    let _ = l.nikon().LensIDNumber;
    let _ = l.dng().MinFocal;

    let ml = l.makernotes();
    let _ = ml.lens_id();
    let _ = ml.lens();
    let _ = ml.lens_format();
    let _ = ml.lens_mount();
    let _ = ml.cam_id();
    let _ = ml.camera_format();
    let _ = ml.camera_mount();
    let _ = ml.body();
    let _ = ml.focal_type();
    let _ = ml.lens_features_pre();
    let _ = ml.lens_features_suf();
    let _ = ml.min_focal();
    let _ = ml.max_focal();
    let _ = ml.max_ap4_min_focal();
    let _ = ml.max_ap4_max_focal();
    let _ = ml.min_ap4_min_focal();
    let _ = ml.min_ap4_max_focal();
    let _ = ml.max_ap();
    let _ = ml.min_ap();
    let _ = ml.cur_focal();
    let _ = ml.cur_ap();
    let _ = ml.max_ap4_cur_focal();
    let _ = ml.min_ap4_cur_focal();
    let _ = ml.min_focus_distance();
    let _ = ml.focus_range_index();
    let _ = ml.lens_f_stops();
    let _ = ml.teleconverter_id();
    let _ = ml.teleconverter();
    let _ = ml.adapter_id();
    let _ = ml.adapter();
    let _ = ml.attachment_id();
    let _ = ml.attachment();
    let _ = ml.focal_units();
    let _ = ml.focal_length_in_35mm_format();

    // ShootingInfo
    let si = lr.shootinginfo();
    let _ = si.drive_mode();
    let _ = si.focus_mode();
    let _ = si.metering_mode();
    let _ = si.af_point();
    let _ = si.exposure_mode();
    let _ = si.exposure_program();
    let _ = si.image_stabilization();
    let _ = si.body_serial();
    let _ = si.internal_body_serial();
}
