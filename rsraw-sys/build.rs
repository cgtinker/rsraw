use std::{env, fs, path::Path};

/// Set to regenerate the bindings with bindgen even when a pregenerated file exists.
const REGENERATE_ENV: &str = "RSRAW_REGENERATE_BINDINGS";

fn main() {
    let dir = env::var_os("OUT_DIR").unwrap();
    println!("cargo:rerun-if-env-changed={REGENERATE_ENV}");
    println!("cargo:rerun-if-changed=shim/libraw_shim.h");
    println!("cargo:rerun-if-changed=shim/libraw_shim.cpp");
    println!("cargo:rerun-if-changed=LibRaw/libraw/libraw.h");
    println!("cargo:rerun-if-changed=LibRaw/libraw/libraw_types.h");
    println!("cargo:rerun-if-changed=LibRaw/libraw/libraw_const.h");
    println!("cargo:rerun-if-changed=LibRaw/libraw/libraw_version.h");

    bindings(&dir);
    build();
}

fn build() {
    let mut libraw = cc::Build::new();
    let compiler = libraw.get_compiler();
    if compiler.is_like_msvc() {
        // Static lib, no __declspec(dllimport) on the C API; WIN32 selects the
        // Win32 code paths the LibRaw MSVC makefile builds with.
        libraw.flag("/EHsc");
        libraw.define("WIN32", None);
        libraw.define("LIBRAW_NODLL", None);
    } else {
        // thread safety
        libraw.flag("-pthread");
        // The shim uses lambdas; older Apple clang still defaults to C++98.
        libraw.std("c++14");
    }

    // Zero-fill LibRaw's buffers. A truncated or corrupt file can leave a decoder
    // stopping early, and the Rust side hands out the raw, thumbnail and image buffers
    // as slices, which must never expose uninitialized memory.
    libraw.define("LIBRAW_CALLOC_RAWSTORE", None);
    libraw.define("LIBRAW_USE_CALLOC_INSTEAD_OF_MALLOC", None);

    libraw.cpp(true);
    libraw.include("LibRaw/");
    libraw.include("shim/");

    libraw.file("LibRaw/src/decoders/canon_600.cpp");
    libraw.file("LibRaw/src/decoders/crx.cpp");
    libraw.file("LibRaw/src/decoders/decoders_dcraw.cpp");
    libraw.file("LibRaw/src/decoders/decoders_libraw.cpp");
    libraw.file("LibRaw/src/decoders/decoders_libraw_dcrdefs.cpp");
    libraw.file("LibRaw/src/decoders/dng.cpp");
    libraw.file("LibRaw/src/decoders/fp_dng.cpp");
    libraw.file("LibRaw/src/decoders/fuji_compressed.cpp");
    libraw.file("LibRaw/src/decoders/generic.cpp");
    libraw.file("LibRaw/src/decoders/kodak_decoders.cpp");
    libraw.file("LibRaw/src/decoders/load_mfbacks.cpp");
    libraw.file("LibRaw/src/decoders/nikonhe.cpp");
    libraw.file("LibRaw/src/decoders/olympus14.cpp");
    libraw.file("LibRaw/src/decoders/pana8.cpp");
    libraw.file("LibRaw/src/decoders/smal.cpp");
    libraw.file("LibRaw/src/decoders/sony_arw6.cpp");
    libraw.file("LibRaw/src/decoders/sonycc.cpp");
    libraw.file("LibRaw/src/decoders/unpack.cpp");
    libraw.file("LibRaw/src/decoders/unpack_thumb.cpp");
    libraw.file("LibRaw/src/decompressors/losslessjpeg.cpp");
    libraw.file("LibRaw/src/demosaic/aahd_demosaic.cpp");
    libraw.file("LibRaw/src/demosaic/ahd_demosaic.cpp");
    libraw.file("LibRaw/src/demosaic/dcb_demosaic.cpp");
    libraw.file("LibRaw/src/demosaic/dht_demosaic.cpp");
    libraw.file("LibRaw/src/demosaic/misc_demosaic.cpp");
    libraw.file("LibRaw/src/demosaic/xtrans_demosaic.cpp");
    libraw.file("LibRaw/src/integration/dngsdk_glue.cpp");
    libraw.file("LibRaw/src/integration/rawspeed_glue.cpp");
    libraw.file("LibRaw/src/metadata/adobepano.cpp");
    libraw.file("LibRaw/src/metadata/canon.cpp");
    libraw.file("LibRaw/src/metadata/ciff.cpp");
    libraw.file("LibRaw/src/metadata/cr3_parser.cpp");
    libraw.file("LibRaw/src/metadata/epson.cpp");
    libraw.file("LibRaw/src/metadata/exif_gps.cpp");
    libraw.file("LibRaw/src/metadata/fuji.cpp");
    libraw.file("LibRaw/src/metadata/hasselblad_model.cpp");
    libraw.file("LibRaw/src/metadata/identify.cpp");
    libraw.file("LibRaw/src/metadata/identify_tools.cpp");
    libraw.file("LibRaw/src/metadata/kodak.cpp");
    libraw.file("LibRaw/src/metadata/leica.cpp");
    libraw.file("LibRaw/src/metadata/makernotes.cpp");
    libraw.file("LibRaw/src/metadata/mediumformat.cpp");
    libraw.file("LibRaw/src/metadata/minolta.cpp");
    libraw.file("LibRaw/src/metadata/misc_parsers.cpp");
    libraw.file("LibRaw/src/metadata/nikon.cpp");
    libraw.file("LibRaw/src/metadata/normalize_model.cpp");
    libraw.file("LibRaw/src/metadata/olympus.cpp");
    libraw.file("LibRaw/src/metadata/p1.cpp");
    libraw.file("LibRaw/src/metadata/pentax.cpp");
    libraw.file("LibRaw/src/metadata/samsung.cpp");
    libraw.file("LibRaw/src/metadata/sony.cpp");
    libraw.file("LibRaw/src/metadata/tiff.cpp");
    libraw.file("LibRaw/src/postprocessing/aspect_ratio.cpp");
    libraw.file("LibRaw/src/postprocessing/dcraw_process.cpp");
    libraw.file("LibRaw/src/postprocessing/mem_image.cpp");
    libraw.file("LibRaw/src/postprocessing/postprocessing_aux.cpp");
    libraw.file("LibRaw/src/postprocessing/postprocessing_utils.cpp");
    libraw.file("LibRaw/src/postprocessing/postprocessing_utils_dcrdefs.cpp");
    libraw.file("LibRaw/src/preprocessing/ext_preprocess.cpp");
    libraw.file("LibRaw/src/preprocessing/raw2image.cpp");
    libraw.file("LibRaw/src/preprocessing/subtract_black.cpp");
    libraw.file("LibRaw/src/tables/cameralist.cpp");
    libraw.file("LibRaw/src/tables/colorconst.cpp");
    libraw.file("LibRaw/src/tables/colordata.cpp");
    libraw.file("LibRaw/src/tables/wblists.cpp");
    libraw.file("LibRaw/src/utils/curves.cpp");
    libraw.file("LibRaw/src/utils/decoder_info.cpp");
    libraw.file("LibRaw/src/utils/init_close_utils.cpp");
    libraw.file("LibRaw/src/utils/open.cpp");
    libraw.file("LibRaw/src/utils/phaseone_processing.cpp");
    libraw.file("LibRaw/src/utils/read_utils.cpp");
    libraw.file("LibRaw/src/utils/thumb_utils.cpp");
    libraw.file("LibRaw/src/utils/utils_dcraw.cpp");
    libraw.file("LibRaw/src/utils/utils_libraw.cpp");
    libraw.file("LibRaw/src/write/apply_profile.cpp");
    libraw.file("LibRaw/src/write/file_write.cpp");
    libraw.file("LibRaw/src/write/tiff_writer.cpp");
    libraw.file("LibRaw/src/x3f/x3f_parse_process.cpp");
    libraw.file("LibRaw/src/x3f/x3f_utils_patched.cpp");
    libraw.file("LibRaw/src/libraw_c_api.cpp");
    libraw.file("LibRaw/src/libraw_datastream.cpp");
    libraw.file("shim/libraw_shim.cpp");

    libraw.warnings(false);
    libraw.extra_warnings(false);
    libraw.flag_if_supported("-Wno-format-truncation");
    libraw.flag_if_supported("-Wno-unused-result");
    libraw.flag_if_supported("-Wno-format-overflow");

    libraw.compile("raw");
}

/// Pregenerated bindings live in `src/bindings/<target>.rs`. When one exists for the
/// current target it is used as-is, so that target needs no libclang at build time.
/// Other targets (or `RSRAW_REGENERATE_BINDINGS=1`) run bindgen, which needs libclang;
/// regenerating also refreshes the pregenerated file so it can be committed.
fn bindings(out_dir: impl AsRef<Path>) {
    let path = out_dir.as_ref().join("bindings.rs");
    let target = env::var("TARGET").unwrap();
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let pregenerated = Path::new(&manifest_dir)
        .join("src/bindings")
        .join(format!("{target}.rs"));
    println!("cargo:rerun-if-changed={}", pregenerated.display());

    let regenerate = env::var_os(REGENERATE_ENV).is_some_and(|v| !v.is_empty() && v != "0");
    if pregenerated.exists() && !regenerate {
        fs::copy(&pregenerated, &path).expect("Couldn't copy pregenerated bindings!");
        return;
    }

    let mut builder = bindgen::Builder::default()
        .header("shim/libraw_shim.h")
        .clang_arg("-ILibRaw")
        .use_core()
        .ctypes_prefix("libc")
        .generate_comments(true)
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .derive_eq(true)
        .no_partialeq("libraw_callbacks_t")
        .size_t_is_usize(true)
        .allowlist_function("libraw_.*")
        .allowlist_type("libraw_.*|LibRaw.*|LIBRAW_.*|ph1_t")
        .allowlist_var("LIBRAW_.*")
        // C library types come from `libc` (re-exported in lib.rs) instead of being
        // generated from the system headers, so the output depends only on LibRaw and the
        // target ABI. That keeps a pregenerated file reproducible on any machine.
        // Blocklisting is not recursive-safe on its own, so the C library's internal types
        // behind them (`__sFILE`, `_iobuf`, `_IO_FILE`, `__time64_t`, ...) are blocked too.
        .blocklist_type("FILE|time_t|wchar_t|fpos_t|__.*|_iobuf|_IO_.*")
        .raw_line("pub use libc::{time_t, wchar_t, FILE};");
    if target.ends_with("-windows-msvc") {
        // Match the defines the library is compiled with (see `build`).
        builder = builder.clang_arg("-DWIN32").clang_arg("-DLIBRAW_NODLL");
    }
    let bindings = builder.generate().expect("Unable to generate bindings");

    bindings
        .write_to_file(&path)
        .expect("Couldn't write bindings!");
    if regenerate {
        fs::create_dir_all(pregenerated.parent().unwrap()).unwrap();
        fs::copy(&path, &pregenerated).expect("Couldn't update pregenerated bindings!");
    }
}
