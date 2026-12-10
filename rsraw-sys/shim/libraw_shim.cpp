#include <errno.h>
#include <new>
#include "libraw_shim.h"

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
