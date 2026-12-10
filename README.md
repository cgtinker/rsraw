# rsraw

Safe, flat, zero-dependency Rust bindings for [LibRaw](https://www.libraw.org/), aligned 1:1 with LibRaw's C/C++ headers (`libraw.h`, `libraw_types.h`, `libraw_const.h`).

## Workspace Structure

- **`rsraw-sys`**: Compiles the vendored `LibRaw` git submodule as a static library via `cc` and generates allowlisted FFI bindings via `bindgen` (plus a small C shim for public `LibRaw` C++ class methods not in `libraw_c_api.cpp`).
- **`rsraw`**: Safe, flat Rust API with zero external runtime dependencies beyond `rsraw-sys`. All public types and functions are exported at the crate root (`rsraw::*`).

## Quick Start

```rust
use rsraw::LibRaw;

fn main() -> rsraw::Result<()> {
    let mut lr = LibRaw::from_file("photo.ARW")?;

    println!(
        "{} {} — {}x{}, ISO {}, f/{}",
        lr.idata().make(),
        lr.idata().model(),
        lr.sizes().width(),
        lr.sizes().height(),
        lr.other().iso_speed(),
        lr.other().aperture(),
    );

    // Unpack raw sensor data
    lr.unpack()?;
    if let Some(raw) = lr.rawdata().raw_image() {
        println!("Raw Bayer samples: {}", raw.len());
    }

    // Configure postprocessing parameters directly matching `libraw_output_params_t`
    lr.params_mut().set_use_camera_wb(true);
    lr.params_mut().set_output_bps(16);
    lr.dcraw_process()?;

    let img = lr.dcraw_make_mem_image()?;
    println!(
        "Processed {}x{} ({}ch, {}bps, {} bytes)",
        img.width(),
        img.height(),
        img.colors(),
        img.bits(),
        img.data_size(),
    );
    Ok(())
}
```

### Opening from Memory

`LibRaw<'buf>` tracks the lifetime of any borrowed input slice passed to `from_buffer` / `open_buffer` / `open_bayer`:

```rust
use rsraw::LibRaw;

let bytes = std::fs::read("photo.NEF").unwrap();
let mut lr = LibRaw::from_buffer(&bytes).unwrap();
lr.unpack().unwrap();

// Release the borrow and reuse the handle if needed:
let mut lr = lr.into_recycled();
drop(bytes);
```

## Building & Testing

Clone with submodules initialized:

```bash
git clone --recurse-submodules https://github.com/cgtinker/rsraw.git
cargo test --workspace
```

### Requirements

- Rust (stable)
- C++ compiler (Clang, GCC, or MSVC)
- `libclang` for `bindgen`, **except on Windows MSVC** (`x86_64-pc-windows-msvc`, `aarch64-pc-windows-msvc`): those targets use the pregenerated bindings in `rsraw-sys/src/bindings/<target>.rs`, so MSVC alone is enough

To refresh pregenerated bindings (e.g. after updating LibRaw or the shim), build with `RSRAW_REGENERATE_BINDINGS=1` on that target and commit the updated file. CI regenerates the MSVC bindings on Windows and fails if the committed files are stale.

## License

The Rust bindings (`rsraw` and `rsraw-sys`) are licensed under the [MIT License](LICENSE).

The bundled LibRaw library is dual-licensed under the GNU Lesser General Public License v2.1 (LGPL-2.1) and the Common Development and Distribution License v1.0 (CDDL-1.0); see `rsraw-sys/LibRaw/COPYRIGHT`, `LICENSE.LGPL`, and `LICENSE.CDDL`.
