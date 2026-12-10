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
DllDef int libraw_shim_convert_float_to_int(libraw_data_t *lr, float dmin,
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
DllDef int libraw_shim_open_file(libraw_data_t *lr, const char *file);
#ifdef LIBRAW_WIN32_UNICODEPATHS
DllDef int libraw_shim_open_wfile(libraw_data_t *lr, const wchar_t *file);
#endif
DllDef int libraw_shim_open_buffer(libraw_data_t *lr, const void *buffer,
                                   size_t size);
DllDef int libraw_shim_open_bayer(libraw_data_t *lr, const unsigned char *data,
                                  unsigned datalen, ushort raw_width,
                                  ushort raw_height, ushort left_margin,
                                  ushort top_margin, ushort right_margin,
                                  ushort bottom_margin, unsigned char procflags,
                                  unsigned char bayer_pattern,
                                  unsigned unused_bits, unsigned otherflags,
                                  unsigned black_level);
DllDef int libraw_shim_unpack_thumb(libraw_data_t *lr);
DllDef int libraw_shim_unpack_thumb_ex(libraw_data_t *lr, int index);
DllDef int libraw_shim_dcraw_ppm_tiff_writer(libraw_data_t *lr,
                                             const char *filename);
/* Bytes LibRaw requested for a block its memory manager allocated (`image`,
   `thumbnail.thumb`, `rawdata.raw_alloc`), as far as the C runtime reports it:
   the usable size minus the manager's padding, so never less than requested.
   Returns 0 when the platform has no way to ask. `ptr` must be such a block. */
DllDef int libraw_shim_alloc_size(const void *ptr, size_t *size);
DllDef void libraw_shim_set_cancel_flag(libraw_data_t *lr);
DllDef void libraw_shim_clear_cancel_flag(libraw_data_t *lr);

#ifdef __cplusplus
}
#endif

#endif /* _RSRAW_LIBRAW_SHIM_H */
