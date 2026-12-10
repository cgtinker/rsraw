use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
};

use rsraw::{
    abi_version, camera_count, camera_list, camera_maker_index_to_maker, capabilities, consts,
    strerror, strprogress, version, version_number, Error, ImageFormat, LibRaw, OpenBayerParams,
    OpenBayerPattern, ThumbnailFormat,
};

fn asset(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/assets")
        .join(name)
}

#[test]
fn test_global_helpers() {
    let ver = version();
    assert!(!ver.is_empty(), "version should not be empty");
    assert!(version_number() > 0);
    assert!(abi_version() > 0);
    let _caps = capabilities();

    let count = camera_count();
    assert!(count > 400, "expected >400 cameras, got {count}");
    let list = camera_list();
    assert_eq!(list.len(), count);
    assert!(list.iter().any(|c| c.contains("Nikon")));

    assert_eq!(
        camera_maker_index_to_maker(consts::camera_maker::NIKON),
        Some("Nikon")
    );
    assert_eq!(
        camera_maker_index_to_maker(consts::camera_maker::SONY),
        Some("Sony")
    );
    assert_eq!(camera_maker_index_to_maker(999_999), None);

    assert!(!strerror(0).is_empty());
    assert!(!strprogress(consts::progress::OPEN).is_empty());
}

#[test]
fn test_open_errors_and_recycle() {
    // Nonexistent file
    let err = LibRaw::from_file(asset("does-not-exist.RAW"))
        .err()
        .unwrap();
    assert!(matches!(err, Error::Io | Error::System(_)));
    assert!(!err.to_string().is_empty());

    // Empty / invalid buffer
    let empty: &[u8] = &[];
    let err = LibRaw::from_buffer(empty).err().unwrap();
    assert!(!err.to_string().is_empty());

    let junk = [0xdeu8; 256];
    let err = LibRaw::from_buffer(&junk).err().unwrap();
    assert_eq!(err, Error::FileUnsupported);
    assert!(!err.is_fatal());

    // Recycle & re-open a second file on the same handle
    let buf1 = std::fs::read(asset("test-z8.NEF")).unwrap();
    let lr = LibRaw::from_buffer(&buf1).unwrap();
    assert_eq!(lr.idata().make(), "Nikon");

    let mut lr = lr.into_recycled();
    drop(buf1); // Safe because `into_recycled()` released the borrow!
    lr.open_file(asset("test-a7rm4.ARW")).unwrap();
    assert_eq!(lr.idata().make(), "Sony");
}

#[test]
fn test_metadata_header_parity_z8_and_a7rm4() {
    // Nikon Z 8 via open_file
    let lr = LibRaw::from_file(asset("test-z8.NEF")).unwrap();
    assert_eq!(lr.idata().make(), "Nikon");
    assert_eq!(lr.idata().model(), "Z 8");
    assert_eq!(lr.idata().normalized_make(), "Nikon");
    assert_eq!(lr.idata().normalized_model(), "Z 8");
    assert_eq!(lr.idata().software(), "Ver.02.00");
    assert_eq!(lr.idata().maker_index(), consts::camera_maker::NIKON);
    assert_eq!(lr.idata().colors(), 3);
    assert_eq!(lr.idata().raw_count(), 1);
    assert_eq!(lr.idata().dng_version(), 0);
    assert!(!lr.idata().is_foveon());
    assert_eq!(lr.idata().cdesc(), "RGBG");
    assert_eq!(lr.sizes().width(), 8280);
    assert_eq!(lr.sizes().height(), 5520);
    assert_eq!(lr.other().iso_speed(), 250.0);
    assert!((lr.other().shutter() - 0.01).abs() < 1e-5);
    assert_eq!(lr.other().aperture(), 3.5);
    assert_eq!(lr.other().focal_len(), 105.0);
    assert_eq!(lr.other().artist(), "HEXILEE");
    assert_eq!(lr.lens().lens_make(), "NIKON");
    assert_eq!(lr.lens().lens(), "NIKKOR Z MC 105mm f/2.8 VR S");
    assert_eq!(lr.lens().focal_length_in_35mm_format(), 105);
    assert_eq!(
        lr.lens().makernotes().lens_mount(),
        consts::camera_mount::NIKON_Z
    );
    assert_eq!(lr.lens().min_focal(), 105.0);
    assert_eq!(lr.lens().max_focal(), 105.0);
    assert_eq!(
        lr.lens().makernotes().focal_type(),
        consts::lens_focal_type::UNDEFINED
    );
    assert!(lr.makernotes().nikon().sensor_width() > 0);
    assert!(!lr.unpack_function_name().is_empty());
    let dec = lr.get_decoder_info().unwrap();
    assert!(!dec.decoder_name.is_empty());
    assert!(!lr.is_floating_point());
    assert!(!lr.have_fpdata());
    assert!(!lr.is_fuji_rotated());
    assert!(!lr.is_sraw());
    assert_eq!(lr.sraw_midpoint(), 0);
    assert!(!lr.is_nikon_sraw());
    assert!(!lr.is_coolscan_nef());
    assert!(lr.is_jpeg_thumb());
    assert_ne!(lr.progress_flags(), 0);
    let _warnings = lr.process_warnings();

    // Sony ILCE-7RM4 via open_buffer (also verifies open_file == open_buffer)
    let buf = std::fs::read(asset("test-a7rm4.ARW")).unwrap();
    let lr = LibRaw::from_buffer(&buf).unwrap();
    assert_eq!(lr.idata().make(), "Sony");
    assert_eq!(lr.idata().model(), "ILCE-7RM4");
    assert_eq!(lr.idata().maker_index(), consts::camera_maker::SONY);
    assert_eq!(lr.sizes().width(), 9568);
    assert_eq!(lr.sizes().height(), 6376);
    assert_eq!(lr.other().iso_speed(), 320.0);
    assert_eq!(lr.other().aperture(), 4.0);
    assert_eq!(lr.other().focal_len(), 40.0);
    assert_eq!(lr.other().artist(), "hexilee");
    assert_eq!(lr.lens().lens(), "40mm F1.4 DG HSM | Art 018");
    assert_eq!(
        lr.lens().makernotes().lens_mount(),
        consts::camera_mount::SONY_E
    );
    assert!(lr.makernotes().sony().file_format() > 0);
    assert!(lr.thumbs_list().thumbcount() > 0);
}

#[test]
fn test_unpack_raw_buffers_and_raw2image() {
    let mut lr = LibRaw::from_file(asset("test-z8.NEF")).unwrap();

    // Before unpack, raw_image and image must be None (no UB!)
    assert!(lr.rawdata().raw_image().is_none());
    assert!(lr.image().is_none());

    // Verify adjust_sizes_info_only() independently, then recycle & re-open for unpack()
    lr.adjust_sizes_info_only().unwrap();
    assert_eq!(lr.sizes().iwidth(), 8280);
    assert_eq!(lr.sizes().iheight(), 5520);
    lr.recycle();
    lr.open_file(asset("test-z8.NEF")).unwrap();

    lr.unpack().unwrap();
    assert_eq!(lr.error_count(), 0);

    let raw_w = lr.rawdata().sizes().raw_width() as usize;
    let raw_h = lr.rawdata().sizes().raw_height() as usize;
    let raw_pitch = lr.rawdata().sizes().raw_pitch() as usize;
    let raw_img = lr.rawdata().raw_image().expect("Bayer raw_image present");
    let expected_len = if raw_pitch != 0 {
        (raw_pitch / 2) * raw_h
    } else {
        raw_w * raw_h
    };
    assert_eq!(raw_img.len(), expected_len);
    assert!(raw_img.iter().any(|&v| v != 0));

    // CFA color lookup
    let c00 = lr.color_at(0, 0);
    assert!((0..=3).contains(&c00));

    // subtract_black + raw2image + image() + free_image()
    lr.subtract_black();
    lr.raw2image().unwrap();
    let img4 = lr.image().expect("image buffer allocated after raw2image");
    assert_eq!(
        img4.len(),
        lr.sizes().iwidth() as usize * lr.sizes().iheight() as usize
    );

    lr.free_image();
    assert!(lr.image().is_none());

    // raw2image_ex (both false and true), adjust_maximum, adjust_to_raw_inset_crop,
    // convert_float_to_int (no-op on integer raw), recycle_datastream
    lr.raw2image_ex(false).unwrap();
    assert!(lr.image().is_some());
    lr.free_image();
    lr.raw2image_ex(true).unwrap();
    assert!(lr.image().is_some());
    lr.adjust_maximum().unwrap();
    // Changing width/height under an allocated image is refused.
    assert!(matches!(
        lr.adjust_to_raw_inset_crop(0xFFFF, 0.55),
        Err(Error::OutOfOrderCall)
    ));
    lr.free_image();
    let crop_idx = lr.adjust_to_raw_inset_crop(0xFFFF, 0.55).unwrap();
    assert!(crop_idx >= 0);
    lr.convert_float_to_int(4096.0, 32767.0, 16383.0).unwrap();
    lr.recycle_datastream();
}

#[test]
fn test_thumbnails() {
    for file in ["test-z8.NEF", "test-a7rm4.ARW"] {
        let mut lr = LibRaw::from_file(asset(file)).unwrap();
        let count = lr.thumbs_list().thumbcount();
        assert!(count > 0, "{file} should have embedded thumbnails");
        assert_eq!(lr.thumbs_list().thumblist().len(), count);

        for i in 0..count {
            lr.unpack_thumb_ex(i as i32).unwrap();
            let thumb = lr.thumbnail();
            assert_ne!(thumb.tformat(), ThumbnailFormat::Unknown);
            let bytes = thumb.thumb().expect("unpacked thumbnail bytes");
            assert_eq!(bytes.len(), thumb.tlength() as usize);
        }

        lr.unpack_thumb().unwrap();
        assert!(lr.thumb_ok(-1) >= 0);
        let mem_thumb = lr.dcraw_make_mem_thumb().unwrap();
        assert!(matches!(
            mem_thumb.image_type(),
            ImageFormat::Jpeg | ImageFormat::Bitmap
        ));
        assert!(!mem_thumb.data().is_empty());
    }
}

#[test]
fn test_dcraw_process_8bit_16bit_and_copy_mem_image() {
    let mut lr = LibRaw::from_file(asset("test-z8.NEF")).unwrap();
    lr.unpack().unwrap();

    // Fast half-size 16-bit processing
    lr.params_mut().set_half_size(true);
    lr.params_mut().set_use_camera_wb(true);
    lr.params_mut().set_output_bps(16);
    lr.dcraw_process().unwrap();

    let img16 = lr.dcraw_make_mem_image().unwrap();
    assert_eq!(img16.image_type(), ImageFormat::Bitmap);
    assert_eq!(img16.colors(), 3);
    assert_eq!(img16.bits(), 16);
    assert_eq!(img16.width(), 4140);
    assert_eq!(img16.height(), 2760);
    let expected_bytes = 4140 * 2760 * 3 * 2;
    assert_eq!(img16.data_size(), expected_bytes);
    assert_eq!(img16.data().len(), expected_bytes);
    let samples = img16.data_u16().expect("16-bit bitmap exposes &[u16]");
    assert_eq!(samples.len(), 4140 * 2760 * 3);

    // Check get_mem_image_format + copy_mem_image bounds check and copy
    let fmt = lr.get_mem_image_format();
    assert_eq!(fmt.width, 4140);
    assert_eq!(fmt.height, 2760);
    assert_eq!(fmt.colors, 3);
    assert_eq!(fmt.bps, 16);

    let mut small = vec![0u8; 16];
    let stride = (fmt.width * fmt.colors * (fmt.bps / 8)) as usize;
    assert_eq!(
        lr.copy_mem_image(&mut small, stride, false),
        Err(Error::BufferTooSmall)
    );
    let mut exact = vec![0u8; stride * fmt.height as usize];
    lr.copy_mem_image(&mut exact, stride, false).unwrap();
    assert_eq!(exact.as_slice(), img16.data());

    // Verify BGR swap in copy_mem_image
    let mut bgr = vec![0u8; stride * fmt.height as usize];
    lr.copy_mem_image(&mut bgr, stride, true).unwrap();
    // First pixel: R(0..2) <-> B(4..6), G(2..4) unchanged
    assert_eq!(&bgr[0..2], &exact[4..6]);
    assert_eq!(&bgr[2..4], &exact[2..4]);
    assert_eq!(&bgr[4..6], &exact[0..2]);

    // 16-bit output is written as u16: misaligned buffers and odd strides are rejected
    let mut padded = vec![0u8; stride * fmt.height as usize + 2];
    assert_eq!(
        lr.copy_mem_image(&mut padded[1..], stride, false),
        Err(Error::InvalidParameter)
    );
    let mut wide = vec![0u8; (stride + 1) * fmt.height as usize];
    assert_eq!(
        lr.copy_mem_image(&mut wide, stride + 1, false),
        Err(Error::InvalidParameter)
    );

    // LibRaw only supports 8 or 16 bits per sample; anything else would overflow its buffers
    for bps in [0, 1, 12, 32, -8] {
        lr.params_mut().set_output_bps(bps);
        assert_eq!(
            lr.dcraw_make_mem_image().err(),
            Some(Error::InvalidParameter)
        );
        assert_eq!(
            lr.copy_mem_image(&mut exact, stride, false),
            Err(Error::InvalidParameter)
        );
        assert_eq!(
            lr.dcraw_ppm_tiff_writer(std::env::temp_dir().join("rsraw_test_bad_bps.ppm")),
            Err(Error::InvalidParameter)
        );
    }

    // Debug formatting on ProcessedImage
    let dbg = format!("{img16:?}");
    assert!(dbg.contains("ProcessedImage"));
    assert!(dbg.contains("4140"));

    // 8-bit output_bps
    lr.params_mut().set_output_bps(8);
    let img8 = lr.dcraw_make_mem_image().unwrap();
    assert_eq!(img8.bits(), 8);
    assert!(img8.data_u16().is_none());
    assert_eq!(img8.data().len(), 4140 * 2760 * 3);

    // Writers: dcraw_ppm_tiff_writer & dcraw_thumb_writer
    let tmp_dir = std::env::temp_dir();
    let ppm_path = tmp_dir.join("rsraw_test_out.ppm");
    let thumb_path = tmp_dir.join("rsraw_test_thumb.jpg");
    lr.dcraw_ppm_tiff_writer(&ppm_path).unwrap();
    assert!(std::fs::metadata(&ppm_path).unwrap().len() > 0);
    let _ = std::fs::remove_file(&ppm_path);

    lr.unpack_thumb().unwrap();
    lr.dcraw_thumb_writer(&thumb_path).unwrap();
    let written_thumb = std::fs::read(&thumb_path).unwrap();
    assert!(written_thumb.starts_with(&[0xff, 0xd8]));
    let _ = std::fs::remove_file(&thumb_path);
}

#[test]
fn test_callbacks_progress_and_exif() {
    let exif_tags = Arc::new(AtomicUsize::new(0));
    let mn_tags = Arc::new(AtomicUsize::new(0));
    let progress_calls = Arc::new(AtomicUsize::new(0));

    let mut lr = LibRaw::with_flags(consts::constructor_flags::NO_DATAERR_CALLBACK).unwrap();
    {
        let exif_tags = Arc::clone(&exif_tags);
        lr.set_exifparser_handler(move |_tag, _ty, _len, _ord, _base| {
            exif_tags.fetch_add(1, Ordering::Relaxed);
        });
    }
    {
        let mn_tags = Arc::clone(&mn_tags);
        lr.set_makernotes_handler(move |_tag, _ty, _len, _ord, _base| {
            mn_tags.fetch_add(1, Ordering::Relaxed);
        });
    }
    let data_errors = Arc::new(AtomicUsize::new(0));
    {
        let data_errors = Arc::clone(&data_errors);
        lr.set_dataerror_handler(move |_file, _offset| {
            data_errors.fetch_add(1, Ordering::Relaxed);
        });
    }

    lr.open_file(asset("test-z8.NEF")).unwrap();
    assert!(exif_tags.load(Ordering::Relaxed) > 0);
    assert!(mn_tags.load(Ordering::Relaxed) > 0);
    assert_eq!(data_errors.load(Ordering::Relaxed), 0);

    // Cancel flag set/clear tested around unpack() where LibRaw checks _exitflag
    lr.set_cancel_flag();
    assert_eq!(lr.unpack(), Err(Error::CancelledByCallback));
    lr.clear_cancel_flag();
    lr.recycle();
    lr.open_file(asset("test-z8.NEF")).unwrap();

    lr.unpack().unwrap();
    lr.params_mut().set_half_size(true);

    // Cancel during dcraw_process via progress callback
    {
        let progress_calls = Arc::clone(&progress_calls);
        lr.set_progress_handler(move |_stage, _iter, _expected| {
            progress_calls.fetch_add(1, Ordering::Relaxed);
            true // request cancellation immediately
        });
    }
    let res = lr.dcraw_process();
    assert_eq!(res, Err(Error::CancelledByCallback));
    assert!(progress_calls.load(Ordering::Relaxed) > 0);

    // Clear callbacks and verify normal cleanup
    lr.clear_progress_handler();
    lr.clear_dataerror_handler();
    lr.clear_exifparser_handler();
    lr.clear_makernotes_handler();
}

#[test]
fn test_open_bayer_and_param_safety() {
    let mut lr = LibRaw::new().unwrap();

    // Safe p4shot_order validation
    lr.rawparams_mut().set_p4shot_order("3102").unwrap();
    assert_eq!(lr.rawparams().p4shot_order(), "3102");
    lr.rawparams_mut().set_p4shot_order("01").unwrap();
    assert_eq!(lr.rawparams().p4shot_order(), "01");
    assert_eq!(
        lr.rawparams_mut().set_p4shot_order("12345"),
        Err(Error::InvalidPath)
    );
    assert_eq!(
        lr.rawparams_mut().set_p4shot_order("1\x002"),
        Err(Error::InvalidPath)
    );

    // Owned path setters keep storage alive even after temporary PathBuf is dropped
    {
        let p = PathBuf::from("/tmp/nonexistent-profile.icc");
        lr.set_output_profile(Some(&p)).unwrap();
        lr.set_camera_profile(Some(&p)).unwrap();
        lr.set_bad_pixels(Some(&p)).unwrap();
        lr.set_dark_frame(Some(&p)).unwrap();
    }
    assert_eq!(
        lr.output_profile().as_deref(),
        Some("/tmp/nonexistent-profile.icc")
    );
    lr.set_output_profile::<&str>(None).unwrap();
    assert!(lr.output_profile().is_none());

    // Synthetic 32x32 8-bit Bayer image via open_bayer
    let bayer = vec![128u8; 32 * 32];
    let mut blr = LibRaw::new().unwrap();
    blr.open_bayer(
        &bayer,
        OpenBayerParams {
            raw_width: 32,
            raw_height: 32,
            left_margin: 0,
            top_margin: 0,
            right_margin: 0,
            bottom_margin: 0,
            procflags: 0,
            bayer_pattern: OpenBayerPattern::Rggb,
            unused_bits: 0,
            otherflags: 0,
            black_level: 0,
        },
    )
    .unwrap();
    assert_eq!(blr.sizes().width(), 32);
    assert_eq!(blr.sizes().height(), 32);
    blr.unpack().unwrap();
    assert_eq!(blr.rawdata().raw_image().unwrap().len(), 32 * 32);
}

#[test]
fn test_mem_image_requires_processing() {
    let mut lr = LibRaw::from_file(asset("test-z8.NEF")).unwrap();
    lr.unpack().unwrap();
    assert_eq!(lr.dcraw_make_mem_image().err(), Some(Error::OutOfOrderCall));
    let mut buf = vec![0u8; 64];
    assert_eq!(
        lr.copy_mem_image(&mut buf, 8, false),
        Err(Error::OutOfOrderCall)
    );
}

#[test]
fn test_adjust_sizes_info_only_rejected_while_image_allocated() {
    let mut lr = LibRaw::from_file(asset("test-z8.NEF")).unwrap();
    lr.unpack().unwrap();
    lr.raw2image().unwrap();
    let len = lr.image().unwrap().len();
    assert_eq!(lr.adjust_sizes_info_only(), Err(Error::OutOfOrderCall));
    assert_eq!(lr.image().unwrap().len(), len);

    lr.free_image();
    lr.adjust_sizes_info_only().unwrap();
}

#[test]
fn test_color_at_negative_coordinates() {
    let mut lr = LibRaw::from_file(asset("test-z8.NEF")).unwrap();
    lr.unpack().unwrap();
    for (row, col) in [(-1, -1), (-7, 0), (0, -100), (i32::MIN, i32::MIN)] {
        assert!((0..=6).contains(&lr.color_at(row, col)));
    }
}
