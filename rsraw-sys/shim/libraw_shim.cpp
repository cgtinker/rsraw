#include <errno.h>
#include "libraw_shim.h"

extern "C" {

unsigned libraw_shim_abi_version(void) { return LibRaw::abi_version(); }

const char *libraw_shim_cameramakeridx2maker(unsigned maker) {
  return LibRaw::cameramakeridx2maker(maker);
}

int libraw_shim_error_count(libraw_data_t *lr) {
  if (!lr)
    return 0;
  return static_cast<LibRaw *>(lr->parent_class)->error_count();
}

int libraw_shim_thumb_ok(libraw_data_t *lr, INT64 maxsz) {
  if (!lr)
    return EINVAL;
  return static_cast<LibRaw *>(lr->parent_class)->thumbOK(maxsz);
}

int libraw_shim_raw2image_ex(libraw_data_t *lr, int do_subtract_black) {
  if (!lr)
    return EINVAL;
  return static_cast<LibRaw *>(lr->parent_class)
      ->raw2image_ex(do_subtract_black);
}

int libraw_shim_adjust_maximum(libraw_data_t *lr) {
  if (!lr)
    return EINVAL;
  return static_cast<LibRaw *>(lr->parent_class)->adjust_maximum();
}

void libraw_shim_convert_float_to_int(libraw_data_t *lr, float dmin, float dmax,
                                      float dtarget) {
  if (!lr)
    return;
  static_cast<LibRaw *>(lr->parent_class)
      ->convertFloatToInt(dmin, dmax, dtarget);
}

int libraw_shim_is_fuji_rotated(libraw_data_t *lr) {
  if (!lr)
    return 0;
  return static_cast<LibRaw *>(lr->parent_class)->is_fuji_rotated();
}

int libraw_shim_is_sraw(libraw_data_t *lr) {
  if (!lr)
    return 0;
  return static_cast<LibRaw *>(lr->parent_class)->is_sraw();
}

int libraw_shim_sraw_midpoint(libraw_data_t *lr) {
  if (!lr)
    return 0;
  return static_cast<LibRaw *>(lr->parent_class)->sraw_midpoint();
}

int libraw_shim_is_nikon_sraw(libraw_data_t *lr) {
  if (!lr)
    return 0;
  return static_cast<LibRaw *>(lr->parent_class)->is_nikon_sraw();
}

int libraw_shim_is_coolscan_nef(libraw_data_t *lr) {
  if (!lr)
    return 0;
  return static_cast<LibRaw *>(lr->parent_class)->is_coolscan_nef();
}

int libraw_shim_is_jpeg_thumb(libraw_data_t *lr) {
  if (!lr)
    return 0;
  return static_cast<LibRaw *>(lr->parent_class)->is_jpeg_thumb();
}

int libraw_shim_is_floating_point(libraw_data_t *lr) {
  if (!lr)
    return 0;
  return static_cast<LibRaw *>(lr->parent_class)->is_floating_point();
}

int libraw_shim_have_fpdata(libraw_data_t *lr) {
  if (!lr)
    return 0;
  return static_cast<LibRaw *>(lr->parent_class)->have_fpdata();
}

void libraw_shim_get_mem_image_format(libraw_data_t *lr, int *width,
                                      int *height, int *colors, int *bps) {
  if (!lr) {
    if (width)
      *width = 0;
    if (height)
      *height = 0;
    if (colors)
      *colors = 0;
    if (bps)
      *bps = 0;
    return;
  }
  static_cast<LibRaw *>(lr->parent_class)
      ->get_mem_image_format(width, height, colors, bps);
}

int libraw_shim_copy_mem_image(libraw_data_t *lr, void *scan0, int stride,
                               int bgr) {
  if (!lr)
    return EINVAL;
  return static_cast<LibRaw *>(lr->parent_class)
      ->copy_mem_image(scan0, stride, bgr);
}

void libraw_shim_set_cancel_flag(libraw_data_t *lr) {
  if (!lr)
    return;
  static_cast<LibRaw *>(lr->parent_class)->setCancelFlag();
}

void libraw_shim_clear_cancel_flag(libraw_data_t *lr) {
  if (!lr)
    return;
  static_cast<LibRaw *>(lr->parent_class)->clearCancelFlag();
}

} // extern "C"
