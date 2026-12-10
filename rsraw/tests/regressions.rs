//! Regression tests for memory-safety issues where LibRaw's own state goes stale
//! (dangling stream, size fields that no longer describe their buffer, borrowed
//! path pointers). Each test drives LibRaw into that state through the safe API
//! and checks the wrapper either refuses or reports a consistent state.

use std::path::PathBuf;

use rsraw::{Error, LibRaw, OpenBayerParams, OpenBayerPattern};

fn asset(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/assets")
        .join(name)
}

fn read_asset(name: &str) -> Vec<u8> {
    std::fs::read(asset(name)).unwrap()
}

fn bayer_params(width: u16, height: u16) -> OpenBayerParams {
    OpenBayerParams {
        raw_width: width,
        raw_height: height,
        left_margin: 0,
        top_margin: 0,
        right_margin: 0,
        bottom_margin: 0,
        procflags: 0,
        bayer_pattern: OpenBayerPattern::Rggb,
        unused_bits: 0,
        otherflags: 0,
        black_level: 0,
    }
}

/// The instance holds nothing from a previous file: no stream, no metadata, no buffers.
fn assert_recycled(lr: &mut LibRaw<'_>) {
    assert_eq!(lr.progress_flags(), 0);
    assert_eq!(lr.idata().make(), "");
    assert_eq!(lr.sizes().raw_width(), 0);
    assert!(lr.rawdata().raw_image().is_none());
    assert!(lr.image().is_none());
    assert!(lr.thumbnail().thumb().is_none());
    // These read LibRaw's input stream, which must not point at a deleted one.
    assert_eq!(lr.thumb_ok(-1), 0);
    assert!(lr.unpack_thumb().is_err());
    assert!(lr.unpack_thumb_ex(0).is_err());
    assert!(lr.unpack().is_err());
}

/// A failed open must not leave `internal_data.input` pointing at the stream it
/// deleted (LibRaw keeps that pointer; thumbnail calls would read through it).
#[test]
fn failed_open_buffer_leaves_instance_recycled() {
    let nef = read_asset("test-z8.NEF");
    let garbage = vec![0x5au8; 64 * 1024];

    let mut lr = LibRaw::new().unwrap();
    lr.open_buffer(&nef).unwrap();
    lr.unpack_thumb().unwrap();
    assert!(lr.open_buffer(&garbage).is_err());
    assert_recycled(&mut lr);

    // Still usable afterwards.
    lr.open_buffer(&nef).unwrap();
    lr.unpack().unwrap();
    assert!(lr.rawdata().raw_image().is_some());
}

#[test]
fn failed_open_file_leaves_instance_recycled() {
    let mut lr = LibRaw::from_file(asset("test-a7rm4.ARW")).unwrap();
    lr.unpack().unwrap();
    assert!(lr.open_file(asset("does-not-exist.ARW")).is_err());
    assert_recycled(&mut lr);

    let garbage = std::env::temp_dir().join(format!("rsraw-garbage-{}.raw", std::process::id()));
    std::fs::write(&garbage, vec![0x5au8; 64 * 1024]).unwrap();
    let res = lr.open_file(&garbage);
    std::fs::remove_file(&garbage).ok();
    assert!(res.is_err());
    assert_recycled(&mut lr);
}

/// LibRaw's `open_bayer` does not recycle, so raw buffers decoded from the previous
/// file would survive and be described by the new, different sizes.
#[test]
fn open_bayer_recycles_previous_file() {
    let bayer = vec![128u8; 32 * 32];
    let mut lr = LibRaw::from_file(asset("test-z8.NEF")).unwrap();
    lr.unpack().unwrap();
    lr.raw2image().unwrap();
    lr.unpack_thumb().unwrap();
    lr.open_bayer(&bayer, bayer_params(32, 32)).unwrap();

    assert_eq!(lr.idata().make(), "BayerDump");
    assert_eq!(lr.sizes().raw_width(), 32);
    // Nothing from the NEF is left, before the Bayer data is unpacked.
    assert!(lr.rawdata().raw_image().is_none());
    assert!(lr.image().is_none());
    assert!(lr.thumbnail().thumb().is_none());

    lr.unpack().unwrap();
    assert_eq!(lr.rawdata().raw_image().unwrap().len(), 32 * 32);
    lr.raw2image().unwrap();
    assert_eq!(lr.image().unwrap().len(), 32 * 32);
}

#[test]
fn failed_open_bayer_leaves_instance_recycled() {
    let small = vec![0u8; 8 * 8];
    let wide = vec![0u8; 32 * 32 * 3];
    let mut lr = LibRaw::from_file(asset("test-z8.NEF")).unwrap();
    lr.unpack().unwrap();

    // Rejected before LibRaw creates its stream.
    assert!(lr.open_bayer(&small, bayer_params(8, 8)).is_err());
    assert_recycled(&mut lr);

    // Rejected after LibRaw installed its stream (24 bits per pixel is unsupported).
    assert!(lr.open_bayer(&wide, bayer_params(32, 32)).is_err());
    assert_recycled(&mut lr);
}

/// `unpack_thumb_ex` sets `tlength` from the thumbnail list before decoding. When the
/// decode then fails, the old (smaller) buffer was left described by the new length.
#[test]
fn failed_unpack_thumb_ex_does_not_keep_stale_length() {
    let nef = read_asset("test-z8.NEF");
    let probe = LibRaw::from_buffer(&nef).unwrap();
    let list = probe.thumbs_list();
    let count = list.thumbcount() as usize;
    assert!(count >= 2, "test asset needs at least two thumbnails");
    let items = &list.thumblist()[..count];
    let end = |i: usize| items[i].toffset() as usize + items[i].tlength() as usize;
    // The largest thumbnail fails once the file is cut halfway through it; the
    // smallest one that still lies before the cut decodes fine.
    let big = (0..count).max_by_key(|&i| items[i].tlength()).unwrap();
    let cut = items[big].toffset() as usize + items[big].tlength() as usize / 2;
    let small = (0..count)
        .filter(|&i| i != big && end(i) <= cut)
        .min_by_key(|&i| items[i].tlength())
        .expect("a thumbnail before the cut");
    let small_len = items[small].tlength() as usize;
    drop(probe);

    let truncated = &nef[..cut];
    let mut lr = LibRaw::from_buffer(truncated).unwrap();
    lr.unpack_thumb_ex(small as i32).unwrap();
    assert_eq!(lr.thumbnail().thumb().unwrap().len(), small_len);

    assert!(lr.unpack_thumb_ex(big as i32).is_err());
    assert_eq!(lr.thumbnail().tlength(), 0);
    assert!(lr.thumbnail().thumb().is_none());
    assert!(lr.dcraw_make_mem_thumb().is_err());

    // A later successful unpack replaces the empty state.
    lr.unpack_thumb_ex(small as i32).unwrap();
    assert_eq!(lr.thumbnail().thumb().unwrap().len(), small_len);
}

#[test]
fn failed_unpack_thumb_ex_after_closing_input() {
    let mut lr = LibRaw::from_file(asset("test-z8.NEF")).unwrap();
    lr.unpack_thumb_ex(0).unwrap();
    assert!(lr.thumbnail().thumb().is_some());
    lr.recycle_datastream();
    assert!(matches!(lr.unpack_thumb_ex(1), Err(Error::InputClosed)));
    assert_eq!(lr.thumbnail().tlength(), 0);
    assert!(lr.thumbnail().thumb().is_none());
}

/// The PPM/TIFF writer reads `width * height` pixels; a half-size `raw2image` buffer
/// holds a quarter of that.
#[test]
fn ppm_tiff_writer_requires_processed_image() {
    let out = std::env::temp_dir().join(format!("rsraw-regress-{}.ppm", std::process::id()));
    let mut lr = LibRaw::from_file(asset("test-z8.NEF")).unwrap();
    lr.params_mut().set_half_size(true);
    lr.unpack().unwrap();
    lr.raw2image().unwrap();
    let before = lr.image_dimensions().unwrap();
    assert!(u32::from(lr.sizes().width()) > before.0);

    assert!(matches!(
        lr.dcraw_ppm_tiff_writer(&out),
        Err(Error::OutOfOrderCall)
    ));
    let mut dst = vec![0u8; 16];
    assert!(matches!(
        lr.copy_mem_image(&mut dst, 16, false),
        Err(Error::OutOfOrderCall)
    ));
    assert!(lr.dcraw_make_mem_image().is_err());
    assert_eq!(lr.image_dimensions(), Some(before));

    lr.dcraw_process().unwrap();
    let (iw, ih) = (lr.sizes().iwidth(), lr.sizes().iheight());
    lr.dcraw_ppm_tiff_writer(&out).unwrap();
    std::fs::remove_file(&out).ok();
    // LibRaw sets these to the output size and does not restore them.
    assert_eq!((lr.sizes().iwidth(), lr.sizes().iheight()), (iw, ih));
}

/// `image()` follows the buffer's real layout: `iwidth x iheight` before
/// interpolation, `width x height` after.
#[test]
fn image_dimensions_follow_processing_stage() {
    let mut lr = LibRaw::from_file(asset("test-a7rm4.ARW")).unwrap();
    assert!(lr.image_dimensions().is_none());
    lr.params_mut().set_half_size(true);
    lr.unpack().unwrap();

    lr.raw2image().unwrap();
    let s = lr.sizes();
    let raw = (u32::from(s.iwidth()), u32::from(s.iheight()));
    assert_eq!(lr.image_dimensions(), Some(raw));
    assert_eq!(lr.image().unwrap().len(), (raw.0 * raw.1) as usize);

    lr.dcraw_process().unwrap();
    let s = lr.sizes();
    let processed = (u32::from(s.width()), u32::from(s.height()));
    assert_eq!(lr.image_dimensions(), Some(processed));
    assert_eq!(
        lr.image().unwrap().len(),
        (processed.0 * processed.1) as usize
    );
    let fmt = lr.get_mem_image_format();
    let mut dst = vec![0u8; (fmt.width * fmt.height * fmt.colors) as usize];
    lr.copy_mem_image(&mut dst, (fmt.width * fmt.colors) as usize, false)
        .unwrap();

    lr.free_image();
    assert!(lr.image_dimensions().is_none());
}

/// Changing the crop under an allocated image would leave `width`/`height` larger
/// than the buffer.
#[test]
fn adjust_to_raw_inset_crop_rejected_after_processing() {
    let mut lr = LibRaw::from_file(asset("test-a7rm4.ARW")).unwrap();
    lr.params_mut().set_half_size(true);
    lr.unpack().unwrap();
    lr.dcraw_process().unwrap();
    let dims = lr.image_dimensions();
    assert!(matches!(
        lr.adjust_to_raw_inset_crop(0xFFFF, 0.55),
        Err(Error::OutOfOrderCall)
    ));
    assert_eq!(lr.image_dimensions(), dims);
}

/// Path params used to live in `imgdata.params` as pointers into the owning
/// instance's strings, so swapping params between instances made one use the
/// other's paths (and read them after the other was dropped).
#[test]
fn swapping_params_cannot_share_path_storage() {
    // A bad-pixel map covering a block of the sensor changes the processed output.
    let bad = std::env::temp_dir().join(format!("rsraw-bad-{}.txt", std::process::id()));
    let mut map = String::new();
    for row in 200..260 {
        for col in 200..260 {
            map.push_str(&format!("{col} {row} 0\n"));
        }
    }
    std::fs::write(&bad, map).unwrap();

    fn process(lr: &mut LibRaw<'_>) -> u64 {
        lr.params_mut().set_half_size(true);
        lr.unpack().unwrap();
        lr.dcraw_process().unwrap();
        // FNV-1a over the processed pixels.
        lr.image()
            .unwrap()
            .iter()
            .flatten()
            .fold(0xcbf29ce484222325u64, |h, &v| {
                (h ^ u64::from(v)).wrapping_mul(0x100000001b3)
            })
    }
    let open = || LibRaw::from_file(asset("test-a7rm4.ARW")).unwrap();

    let reference = process(&mut open());
    let with_map = {
        let mut lr = open();
        lr.set_bad_pixels(Some(&bad)).unwrap();
        process(&mut lr)
    };
    assert_ne!(
        reference, with_map,
        "bad-pixel map should change the output"
    );

    let mut a = open();
    let mut b = open();
    a.set_bad_pixels(Some(&bad)).unwrap();
    std::mem::swap(a.params_mut(), b.params_mut());
    // Each instance keeps using its own paths.
    assert_eq!(process(&mut b), reference);
    assert!(b.bad_pixels().is_none());
    assert_eq!(process(&mut a), with_map);

    // Dropping the instance whose params were swapped away is harmless.
    let mut c = open();
    let mut d = open();
    c.set_bad_pixels(Some(&bad)).unwrap();
    std::mem::swap(c.params_mut(), d.params_mut());
    drop(c);
    assert_eq!(process(&mut d), reference);

    std::fs::remove_file(&bad).ok();
}
