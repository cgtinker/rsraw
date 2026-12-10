use std::borrow::Cow;
use std::ffi::c_char;

use rsraw_sys as sys;

use crate::{
    error::{Error, Result},
    util::{c_array_to_str, c_ptr_to_str, transparent_view},
};

transparent_view! {
    /// Postprocessing parameters (`libraw_output_params_t`, `imgdata.params`).
    ///
    /// String path pointers (`output_profile`, `camera_profile`, `bad_pixels`,
    /// `dark_frame`) are read-only here and mutated via owned setters on [`LibRaw`](crate::LibRaw)
    /// to guarantee memory safety.
    pub struct OutputParams(sys::libraw_output_params_t);
}

impl OutputParams {
    pub fn greybox(&self) -> &[u32; 4] {
        &self.0.greybox
    }
    pub fn set_greybox(&mut self, v: [u32; 4]) {
        self.0.greybox = v;
    }

    pub fn cropbox(&self) -> &[u32; 4] {
        &self.0.cropbox
    }
    pub fn set_cropbox(&mut self, v: [u32; 4]) {
        self.0.cropbox = v;
    }

    pub fn aber(&self) -> &[f64; 4] {
        &self.0.aber
    }
    pub fn set_aber(&mut self, v: [f64; 4]) {
        self.0.aber = v;
    }

    pub fn gamm(&self) -> &[f64; 6] {
        &self.0.gamm
    }
    pub fn set_gamm(&mut self, v: [f64; 6]) {
        self.0.gamm = v;
    }

    pub fn user_mul(&self) -> &[f32; 4] {
        &self.0.user_mul
    }
    pub fn set_user_mul(&mut self, v: [f32; 4]) {
        self.0.user_mul = v;
    }

    pub fn bright(&self) -> f32 {
        self.0.bright
    }
    pub fn set_bright(&mut self, v: f32) {
        self.0.bright = v;
    }

    pub fn threshold(&self) -> f32 {
        self.0.threshold
    }
    pub fn set_threshold(&mut self, v: f32) {
        self.0.threshold = v;
    }

    pub fn half_size(&self) -> bool {
        self.0.half_size != 0
    }
    pub fn set_half_size(&mut self, v: bool) {
        self.0.half_size = v as i32;
    }

    pub fn four_color_rgb(&self) -> bool {
        self.0.four_color_rgb != 0
    }
    pub fn set_four_color_rgb(&mut self, v: bool) {
        self.0.four_color_rgb = v as i32;
    }

    pub fn highlight(&self) -> i32 {
        self.0.highlight
    }
    pub fn set_highlight(&mut self, v: i32) {
        self.0.highlight = v;
    }

    pub fn use_auto_wb(&self) -> bool {
        self.0.use_auto_wb != 0
    }
    pub fn set_use_auto_wb(&mut self, v: bool) {
        self.0.use_auto_wb = v as i32;
    }

    pub fn use_camera_wb(&self) -> bool {
        self.0.use_camera_wb != 0
    }
    pub fn set_use_camera_wb(&mut self, v: bool) {
        self.0.use_camera_wb = v as i32;
    }

    pub fn use_camera_matrix(&self) -> i32 {
        self.0.use_camera_matrix
    }
    pub fn set_use_camera_matrix(&mut self, v: i32) {
        self.0.use_camera_matrix = v;
    }

    pub fn output_color(&self) -> i32 {
        self.0.output_color
    }
    pub fn set_output_color(&mut self, v: i32) {
        self.0.output_color = v;
    }

    pub fn output_profile(&self) -> Option<Cow<'_, str>> {
        unsafe { c_ptr_to_str(self.0.output_profile) }
    }

    pub fn camera_profile(&self) -> Option<Cow<'_, str>> {
        unsafe { c_ptr_to_str(self.0.camera_profile) }
    }

    pub fn bad_pixels(&self) -> Option<Cow<'_, str>> {
        unsafe { c_ptr_to_str(self.0.bad_pixels) }
    }

    pub fn dark_frame(&self) -> Option<Cow<'_, str>> {
        unsafe { c_ptr_to_str(self.0.dark_frame) }
    }

    pub fn output_bps(&self) -> i32 {
        self.0.output_bps
    }
    /// Output bits per sample. LibRaw only supports 8 and 16; any other value makes
    /// [`LibRaw::dcraw_make_mem_image`](crate::LibRaw::dcraw_make_mem_image),
    /// [`LibRaw::copy_mem_image`](crate::LibRaw::copy_mem_image) and
    /// [`LibRaw::dcraw_ppm_tiff_writer`](crate::LibRaw::dcraw_ppm_tiff_writer) return
    /// [`Error::InvalidParameter`](crate::Error::InvalidParameter).
    pub fn set_output_bps(&mut self, v: i32) {
        self.0.output_bps = v;
    }

    pub fn output_tiff(&self) -> bool {
        self.0.output_tiff != 0
    }
    pub fn set_output_tiff(&mut self, v: bool) {
        self.0.output_tiff = v as i32;
    }

    pub fn output_flags(&self) -> i32 {
        self.0.output_flags
    }
    pub fn set_output_flags(&mut self, v: i32) {
        self.0.output_flags = v;
    }

    pub fn user_flip(&self) -> i32 {
        self.0.user_flip
    }
    pub fn set_user_flip(&mut self, v: i32) {
        self.0.user_flip = v;
    }

    pub fn user_qual(&self) -> i32 {
        self.0.user_qual
    }
    pub fn set_user_qual(&mut self, v: i32) {
        self.0.user_qual = v;
    }

    pub fn user_black(&self) -> i32 {
        self.0.user_black
    }
    pub fn set_user_black(&mut self, v: i32) {
        self.0.user_black = v;
    }

    pub fn user_cblack(&self) -> &[i32; 4] {
        &self.0.user_cblack
    }
    pub fn set_user_cblack(&mut self, v: [i32; 4]) {
        self.0.user_cblack = v;
    }

    pub fn user_sat(&self) -> i32 {
        self.0.user_sat
    }
    pub fn set_user_sat(&mut self, v: i32) {
        self.0.user_sat = v;
    }

    pub fn med_passes(&self) -> i32 {
        self.0.med_passes
    }
    pub fn set_med_passes(&mut self, v: i32) {
        self.0.med_passes = v;
    }

    pub fn auto_bright_thr(&self) -> f32 {
        self.0.auto_bright_thr
    }
    pub fn set_auto_bright_thr(&mut self, v: f32) {
        self.0.auto_bright_thr = v;
    }

    pub fn adjust_maximum_thr(&self) -> f32 {
        self.0.adjust_maximum_thr
    }
    pub fn set_adjust_maximum_thr(&mut self, v: f32) {
        self.0.adjust_maximum_thr = v;
    }

    pub fn no_auto_bright(&self) -> bool {
        self.0.no_auto_bright != 0
    }
    pub fn set_no_auto_bright(&mut self, v: bool) {
        self.0.no_auto_bright = v as i32;
    }

    pub fn use_fuji_rotate(&self) -> i32 {
        self.0.use_fuji_rotate
    }
    pub fn set_use_fuji_rotate(&mut self, v: i32) {
        self.0.use_fuji_rotate = v;
    }

    pub fn use_p1_correction(&self) -> bool {
        self.0.use_p1_correction != 0
    }
    pub fn set_use_p1_correction(&mut self, v: bool) {
        self.0.use_p1_correction = v as i32;
    }

    pub fn green_matching(&self) -> bool {
        self.0.green_matching != 0
    }
    pub fn set_green_matching(&mut self, v: bool) {
        self.0.green_matching = v as i32;
    }

    pub fn dcb_iterations(&self) -> i32 {
        self.0.dcb_iterations
    }
    pub fn set_dcb_iterations(&mut self, v: i32) {
        self.0.dcb_iterations = v;
    }

    pub fn dcb_enhance_fl(&self) -> bool {
        self.0.dcb_enhance_fl != 0
    }
    pub fn set_dcb_enhance_fl(&mut self, v: bool) {
        self.0.dcb_enhance_fl = v as i32;
    }

    pub fn fbdd_noiserd(&self) -> i32 {
        self.0.fbdd_noiserd
    }
    pub fn set_fbdd_noiserd(&mut self, v: i32) {
        self.0.fbdd_noiserd = v;
    }

    pub fn exp_correc(&self) -> bool {
        self.0.exp_correc != 0
    }
    pub fn set_exp_correc(&mut self, v: bool) {
        self.0.exp_correc = v as i32;
    }

    pub fn exp_shift(&self) -> f32 {
        self.0.exp_shift
    }
    pub fn set_exp_shift(&mut self, v: f32) {
        self.0.exp_shift = v;
    }

    pub fn exp_preser(&self) -> f32 {
        self.0.exp_preser
    }
    pub fn set_exp_preser(&mut self, v: f32) {
        self.0.exp_preser = v;
    }

    pub fn no_auto_scale(&self) -> bool {
        self.0.no_auto_scale != 0
    }
    pub fn set_no_auto_scale(&mut self, v: bool) {
        self.0.no_auto_scale = v as i32;
    }

    pub fn no_interpolation(&self) -> bool {
        self.0.no_interpolation != 0
    }
    pub fn set_no_interpolation(&mut self, v: bool) {
        self.0.no_interpolation = v as i32;
    }
}

transparent_view! {
    /// Raw unpacking parameters (`libraw_raw_unpack_params_t`, `imgdata.rawparams`).
    pub struct RawUnpackParams(sys::libraw_raw_unpack_params_t);
}

impl RawUnpackParams {
    pub fn use_rawspeed(&self) -> i32 {
        self.0.use_rawspeed
    }
    pub fn set_use_rawspeed(&mut self, v: i32) {
        self.0.use_rawspeed = v;
    }

    pub fn use_dngsdk(&self) -> i32 {
        self.0.use_dngsdk
    }
    pub fn set_use_dngsdk(&mut self, v: i32) {
        self.0.use_dngsdk = v;
    }

    pub fn options(&self) -> u32 {
        self.0.options
    }
    pub fn set_options(&mut self, v: u32) {
        self.0.options = v;
    }

    pub fn shot_select(&self) -> u32 {
        self.0.shot_select
    }
    pub fn set_shot_select(&mut self, v: u32) {
        self.0.shot_select = v;
    }

    pub fn specials(&self) -> u32 {
        self.0.specials
    }
    pub fn set_specials(&mut self, v: u32) {
        self.0.specials = v;
    }

    pub fn max_raw_memory_mb(&self) -> u32 {
        self.0.max_raw_memory_mb
    }
    pub fn set_max_raw_memory_mb(&mut self, v: u32) {
        self.0.max_raw_memory_mb = v;
    }

    pub fn sony_arw2_posterization_thr(&self) -> i32 {
        self.0.sony_arw2_posterization_thr
    }
    pub fn set_sony_arw2_posterization_thr(&mut self, v: i32) {
        self.0.sony_arw2_posterization_thr = v;
    }

    pub fn coolscan_nef_gamma(&self) -> f32 {
        self.0.coolscan_nef_gamma
    }
    pub fn set_coolscan_nef_gamma(&mut self, v: f32) {
        self.0.coolscan_nef_gamma = v;
    }

    pub fn p4shot_order(&self) -> Cow<'_, str> {
        c_array_to_str(&self.0.p4shot_order)
    }

    /// Set the 4-shot order string (at most 4 ASCII bytes, e.g. `"3102"`).
    /// Returns [`Error::InvalidPath`] if `order` exceeds 4 bytes or contains an interior NUL.
    pub fn set_p4shot_order(&mut self, order: &str) -> Result<()> {
        let bytes = order.as_bytes();
        if bytes.len() > 4 || bytes.contains(&0) {
            return Err(Error::InvalidPath);
        }
        self.0.p4shot_order = [0; 5];
        for (dst, &b) in self.0.p4shot_order.iter_mut().zip(bytes.iter()) {
            *dst = b as c_char;
        }
        Ok(())
    }

    pub fn cr3_maxframes(&self) -> i32 {
        self.0.cr3_maxframes
    }
    pub fn set_cr3_maxframes(&mut self, v: i32) {
        self.0.cr3_maxframes = v;
    }
}
