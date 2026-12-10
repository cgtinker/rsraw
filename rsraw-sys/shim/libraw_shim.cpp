#include <errno.h>
#include <new>
#include "libraw_shim.h"

#if defined(_WIN32)
#include <malloc.h>
#define RSRAW_HEAP_USABLE_SIZE(p) _msize(p)
#elif defined(__APPLE__)
#include <malloc/malloc.h>
#define RSRAW_HEAP_USABLE_SIZE(p) malloc_size(p)
#elif defined(__linux__) || defined(__ANDROID__)
#include <malloc.h>
#define RSRAW_HEAP_USABLE_SIZE(p) malloc_usable_size(p)
#elif defined(__FreeBSD__)
#include <malloc_np.h>
#define RSRAW_HEAP_USABLE_SIZE(p) malloc_usable_size(p)
#endif

// Every entry point is `extern "C"` and called from Rust, so no C++ exception
// may escape: unwinding across that boundary aborts the process (or is UB).
// LibRaw's own C API relies on each LibRaw method catching internally, but some
// methods wrapped here (e.g. convertFloatToInt) throw LibRaw_exceptions or
// std::bad_alloc straight through, so each shim body is guarded.

namespace {

LibRaw *self(libraw_data_t *lr) { return static_cast<LibRaw *>(lr->parent_class); }

// Same mapping (and recycle) as LibRaw's internal EXCEPTION_HANDLER macro.
int map_exception(LibRaw *ip, LibRaw_exceptions e) {
  int ret;
  switch (e) {
  case LIBRAW_EXCEPTION_MEMPOOL:
    ret = LIBRAW_MEMPOOL_OVERFLOW;
    break;
  case LIBRAW_EXCEPTION_ALLOC:
    ret = LIBRAW_UNSUFFICIENT_MEMORY;
    break;
  case LIBRAW_EXCEPTION_TOOBIG:
    ret = LIBRAW_TOO_BIG;
    break;
  case LIBRAW_EXCEPTION_DECODE_RAW:
  case LIBRAW_EXCEPTION_DECODE_JPEG:
  case LIBRAW_EXCEPTION_DECODE_JPEG2000:
    ret = LIBRAW_DATA_ERROR;
    break;
  case LIBRAW_EXCEPTION_IO_EOF:
  case LIBRAW_EXCEPTION_IO_CORRUPT:
    ret = LIBRAW_IO_ERROR;
    break;
  case LIBRAW_EXCEPTION_CANCELLED_BY_CALLBACK:
    ret = LIBRAW_CANCELLED_BY_CALLBACK;
    break;
  case LIBRAW_EXCEPTION_BAD_CROP:
    ret = LIBRAW_BAD_CROP;
    break;
  case LIBRAW_EXCEPTION_UNSUPPORTED_FORMAT:
    ret = LIBRAW_FILE_UNSUPPORTED;
    break;
  default:
    return LIBRAW_UNSPECIFIED_ERROR;
  }
  try {
    ip->recycle();
  } catch (...) {
  }
  return ret;
}

// Run `f` and turn any exception into a LibRaw error code.
template <typename F> int guard_status(libraw_data_t *lr, F f) {
  if (!lr)
    return EINVAL;
  LibRaw *ip = self(lr);
  try {
    return f(ip);
  } catch (LibRaw_exceptions e) {
    return map_exception(ip, e);
  } catch (const std::bad_alloc &) {
    return map_exception(ip, LIBRAW_EXCEPTION_ALLOC);
  } catch (...) {
    return LIBRAW_UNSPECIFIED_ERROR;
  }
}

// Run `f` and return `fallback` on a null handle or any exception.
template <typename T, typename F> T guard_value(libraw_data_t *lr, T fallback, F f) {
  if (!lr)
    return fallback;
  try {
    return f(self(lr));
  } catch (...) {
    return fallback;
  }
}

// LibRaw's memory manager over-allocates every block by this many bytes
// (`LibRaw::LibRaw() : memmgr(1024)` in src/utils/init_close_utils.cpp).
const size_t kMemmgrExtraBytes = 1024;

// A failed open can leave `internal_data.input` pointing at a stream that the
// open already deleted (open_buffer/open_file delete it but keep the pointer),
// and later thumbnail calls would read through it. Free what LibRaw still owns
// and forget the stream, so a failed open always leaves a clean, empty handle.
void forget_input(LibRaw *ip) {
  try {
    ip->recycle();
  } catch (...) {
  }
  libraw_internal_data_t *id = ip->get_internal_data_pointer();
  id->internal_data.input = nullptr;
  id->internal_data.input_internal = 0;
}

template <typename F> int guard_open(libraw_data_t *lr, F f) {
  int rc = guard_status(lr, f);
  if (rc != LIBRAW_SUCCESS && lr)
    forget_input(self(lr));
  return rc;
}

// A failed unpack_thumb/unpack_thumb_ex can leave `tlength`, `twidth`,
// `theight` and `tformat` describing a different thumbnail than the buffer in
// `thumb` (unpack_thumb_ex sets them from the list before decoding; some
// decoders replace the buffer and then fail). Mark the thumbnail empty: the
// buffer stays owned by LibRaw and is freed by the next unpack or recycle.
int reset_thumb_on_error(LibRaw *ip, int rc) {
  if (rc != LIBRAW_SUCCESS) {
    libraw_thumbnail_t &t = ip->imgdata.thumbnail;
    t.tformat = LIBRAW_THUMBNAIL_UNKNOWN;
    t.twidth = 0;
    t.theight = 0;
    t.tlength = 0;
    t.tcolors = 0;
  }
  return rc;
}

} // namespace

extern "C" {

unsigned libraw_shim_abi_version(void) { return LibRaw::abi_version(); }

const char *libraw_shim_cameramakeridx2maker(unsigned maker) {
  try {
    return LibRaw::cameramakeridx2maker(maker);
  } catch (...) {
    return nullptr;
  }
}

int libraw_shim_error_count(libraw_data_t *lr) {
  return guard_value(lr, 0, [](LibRaw *ip) { return ip->error_count(); });
}

int libraw_shim_thumb_ok(libraw_data_t *lr, INT64 maxsz) {
  return guard_status(lr, [=](LibRaw *ip) { return ip->thumbOK(maxsz); });
}

int libraw_shim_raw2image_ex(libraw_data_t *lr, int do_subtract_black) {
  return guard_status(
      lr, [=](LibRaw *ip) { return ip->raw2image_ex(do_subtract_black); });
}

int libraw_shim_adjust_maximum(libraw_data_t *lr) {
  return guard_status(lr, [](LibRaw *ip) { return ip->adjust_maximum(); });
}

int libraw_shim_convert_float_to_int(libraw_data_t *lr, float dmin, float dmax,
                                     float dtarget) {
  return guard_status(lr, [=](LibRaw *ip) {
    ip->convertFloatToInt(dmin, dmax, dtarget);
    return 0;
  });
}

int libraw_shim_is_fuji_rotated(libraw_data_t *lr) {
  return guard_value(lr, 0, [](LibRaw *ip) { return ip->is_fuji_rotated(); });
}

int libraw_shim_is_sraw(libraw_data_t *lr) {
  return guard_value(lr, 0, [](LibRaw *ip) { return ip->is_sraw(); });
}

int libraw_shim_sraw_midpoint(libraw_data_t *lr) {
  return guard_value(lr, 0, [](LibRaw *ip) { return ip->sraw_midpoint(); });
}

int libraw_shim_is_nikon_sraw(libraw_data_t *lr) {
  return guard_value(lr, 0, [](LibRaw *ip) { return ip->is_nikon_sraw(); });
}

int libraw_shim_is_coolscan_nef(libraw_data_t *lr) {
  return guard_value(lr, 0, [](LibRaw *ip) { return ip->is_coolscan_nef(); });
}

int libraw_shim_is_jpeg_thumb(libraw_data_t *lr) {
  return guard_value(lr, 0, [](LibRaw *ip) { return ip->is_jpeg_thumb(); });
}

int libraw_shim_is_floating_point(libraw_data_t *lr) {
  return guard_value(lr, 0, [](LibRaw *ip) { return ip->is_floating_point(); });
}

int libraw_shim_have_fpdata(libraw_data_t *lr) {
  return guard_value(lr, 0, [](LibRaw *ip) { return ip->have_fpdata(); });
}

void libraw_shim_get_mem_image_format(libraw_data_t *lr, int *width,
                                      int *height, int *colors, int *bps) {
  int w = 0, h = 0, c = 0, b = 0;
  guard_value(lr, 0, [&](LibRaw *ip) {
    ip->get_mem_image_format(&w, &h, &c, &b);
    return 0;
  });
  if (width)
    *width = w;
  if (height)
    *height = h;
  if (colors)
    *colors = c;
  if (bps)
    *bps = b;
}

int libraw_shim_copy_mem_image(libraw_data_t *lr, void *scan0, int stride,
                               int bgr) {
  return guard_status(
      lr, [=](LibRaw *ip) { return ip->copy_mem_image(scan0, stride, bgr); });
}

int libraw_shim_open_file(libraw_data_t *lr, const char *file) {
  return guard_open(lr, [=](LibRaw *ip) { return ip->open_file(file); });
}

#ifdef LIBRAW_WIN32_UNICODEPATHS
int libraw_shim_open_wfile(libraw_data_t *lr, const wchar_t *file) {
  return guard_open(lr, [=](LibRaw *ip) { return ip->open_file(file); });
}
#endif

int libraw_shim_open_buffer(libraw_data_t *lr, const void *buffer,
                            size_t size) {
  return guard_open(lr,
                    [=](LibRaw *ip) { return ip->open_buffer(buffer, size); });
}

int libraw_shim_open_bayer(libraw_data_t *lr, const unsigned char *data,
                           unsigned datalen, ushort raw_width,
                           ushort raw_height, ushort left_margin,
                           ushort top_margin, ushort right_margin,
                           ushort bottom_margin, unsigned char procflags,
                           unsigned char bayer_pattern, unsigned unused_bits,
                           unsigned otherflags, unsigned black_level) {
  return guard_open(lr, [=](LibRaw *ip) {
    // Unlike the other opens, LibRaw::open_bayer does not recycle first, so
    // buffers decoded from a previous file would survive with the new sizes.
    forget_input(ip);
    int rc = ip->open_bayer(data, datalen, raw_width, raw_height, left_margin,
                            top_margin, right_margin, bottom_margin, procflags,
                            bayer_pattern, unused_bits, otherflags,
                            black_level);
    libraw_internal_data_t *id = ip->get_internal_data_pointer();
    if (rc != LIBRAW_SUCCESS && id->internal_data.input &&
        !id->internal_data.input_internal) {
      // open_bayer can fail after installing its stream without marking it
      // as owned; the input was null on entry, so this stream is that one.
      delete id->internal_data.input;
      id->internal_data.input = nullptr;
    }
    return rc;
  });
}

int libraw_shim_unpack_thumb(libraw_data_t *lr) {
  return guard_status(lr, [](LibRaw *ip) {
    return reset_thumb_on_error(ip, ip->unpack_thumb());
  });
}

int libraw_shim_unpack_thumb_ex(libraw_data_t *lr, int index) {
  return guard_status(lr, [=](LibRaw *ip) {
    return reset_thumb_on_error(ip, ip->unpack_thumb_ex(index));
  });
}

int libraw_shim_dcraw_ppm_tiff_writer(libraw_data_t *lr, const char *filename) {
  return guard_status(lr, [=](LibRaw *ip) {
    // write_ppm_tiff sets iwidth/iheight to the output size and never restores
    // them (copy_mem_image does), which would misdescribe the image buffer.
    libraw_image_sizes_t &s = ip->imgdata.sizes;
    ushort iwidth = s.iwidth, iheight = s.iheight;
    int rc = ip->dcraw_ppm_tiff_writer(filename);
    s.iwidth = iwidth;
    s.iheight = iheight;
    return rc;
  });
}

int libraw_shim_alloc_size(const void *ptr, size_t *size) {
  if (!ptr || !size)
    return 0;
#ifdef RSRAW_HEAP_USABLE_SIZE
  size_t usable = RSRAW_HEAP_USABLE_SIZE(const_cast<void *>(ptr));
  *size = usable > kMemmgrExtraBytes ? usable - kMemmgrExtraBytes : 0;
  return 1;
#else
  return 0;
#endif
}

void libraw_shim_set_cancel_flag(libraw_data_t *lr) {
  guard_value(lr, 0, [](LibRaw *ip) {
    ip->setCancelFlag();
    return 0;
  });
}

void libraw_shim_clear_cancel_flag(libraw_data_t *lr) {
  guard_value(lr, 0, [](LibRaw *ip) {
    ip->clearCancelFlag();
    return 0;
  });
}

} // extern "C"
