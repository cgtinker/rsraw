#ifndef _RSRAW_LIBRAW_SHIM_H
#define _RSRAW_LIBRAW_SHIM_H

#include "libraw/libraw.h"

#ifdef __cplusplus
extern "C" {
#endif

DllDef unsigned libraw_shim_abi_version(void);
DllDef const char *libraw_shim_cameramakeridx2maker(unsigned maker);
DllDef int libraw_shim_error_count(libraw_data_t *lr);
DllDef int libraw_shim_thumb_ok(libraw_data_t *lr, INT64 maxsz);
DllDef int libraw_shim_raw2image_ex(libraw_data_t *lr, int do_subtract_black);
DllDef int libraw_shim_adjust_maximum(libraw_data_t *lr);
DllDef void libraw_shim_convert_float_to_int(libraw_data_t *lr, float dmin,
                                             float dmax, float dtarget);
DllDef int libraw_shim_is_fuji_rotated(libraw_data_t *lr);
DllDef int libraw_shim_is_sraw(libraw_data_t *lr);
DllDef int libraw_shim_sraw_midpoint(libraw_data_t *lr);
DllDef int libraw_shim_is_nikon_sraw(libraw_data_t *lr);
DllDef int libraw_shim_is_coolscan_nef(libraw_data_t *lr);
DllDef int libraw_shim_is_jpeg_thumb(libraw_data_t *lr);
DllDef int libraw_shim_is_floating_point(libraw_data_t *lr);
DllDef int libraw_shim_have_fpdata(libraw_data_t *lr);
DllDef void libraw_shim_get_mem_image_format(libraw_data_t *lr, int *width,
                                             int *height, int *colors,
                                             int *bps);
DllDef int libraw_shim_copy_mem_image(libraw_data_t *lr, void *scan0,
                                      int stride, int bgr);
DllDef void libraw_shim_set_cancel_flag(libraw_data_t *lr);
DllDef void libraw_shim_clear_cancel_flag(libraw_data_t *lr);

#ifdef __cplusplus
}
#endif

#endif /* _RSRAW_LIBRAW_SHIM_H */
