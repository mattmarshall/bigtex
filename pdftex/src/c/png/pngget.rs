//! From `pngget`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn png_get_valid(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, flag: u32) -> u32 {
        if !png_ptr.is_null() && !info_ptr.is_null() {
            return self.external.c.memory.get(info_ptr.valid()) & flag;
        }
        0
    }

    pub(crate) fn png_get_rowbytes(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>) -> u64 {
        if !png_ptr.is_null() && !info_ptr.is_null() {
            return self.external.c.memory.get(info_ptr.rowbytes());
        }
        0
    }

    pub(crate) fn png_get_image_width(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>) -> u32 {
        if !png_ptr.is_null() && !info_ptr.is_null() {
            return self.external.c.memory.get(info_ptr.width());
        }
        0
    }

    pub(crate) fn png_get_image_height(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>) -> u32 {
        if !png_ptr.is_null() && !info_ptr.is_null() {
            return self.external.c.memory.get(info_ptr.height());
        }
        0
    }

    pub(crate) fn png_get_bit_depth(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>) -> u8 {
        if !png_ptr.is_null() && !info_ptr.is_null() {
            return self.external.c.memory.get(info_ptr.bit_depth());
        }
        0
    }

    pub(crate) fn png_get_color_type(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>) -> u8 {
        if !png_ptr.is_null() && !info_ptr.is_null() {
            return self.external.c.memory.get(info_ptr.color_type());
        }
        0
    }

    pub(crate) fn png_get_interlace_type(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>) -> u8 {
        if !png_ptr.is_null() && !info_ptr.is_null() {
            return self.external.c.memory.get(info_ptr.interlace_type());
        }
        0
    }

    pub(crate) fn png_get_x_pixels_per_meter(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>) -> u32 {
        if !png_ptr.is_null() && !info_ptr.is_null() && self.external.c.memory.get(info_ptr.valid()) & 128 != 0 {
            if self.external.c.memory.get(info_ptr.phys_unit_type()) as i32 == 1 {
                return self.external.c.memory.get(info_ptr.x_pixels_per_unit());
            }
        }
        0
    }

    pub(crate) fn png_get_y_pixels_per_meter(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>) -> u32 {
        if !png_ptr.is_null() && !info_ptr.is_null() && self.external.c.memory.get(info_ptr.valid()) & 128 != 0 {
            if self.external.c.memory.get(info_ptr.phys_unit_type()) as i32 == 1 {
                return self.external.c.memory.get(info_ptr.y_pixels_per_unit());
            }
        }
        0
    }

    pub(crate) fn png_get_gAMA_fixed(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, file_gamma: Ptr<i32>) -> u32 {
        if !png_ptr.is_null() && !info_ptr.is_null() && self.external.c.memory.get(info_ptr.colorspace().flags()) as i32 & 1 != 0 && !file_gamma.is_null() {
            self.external.c.memory.set(file_gamma, self.external.c.memory.get(info_ptr.colorspace().gamma()));
            return 1;
        }
        0
    }

    pub(crate) fn png_get_gAMA(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, file_gamma: Ptr<f64>) -> u32 {
        if !png_ptr.is_null() && !info_ptr.is_null() && self.external.c.memory.get(info_ptr.colorspace().flags()) as i32 & 1 != 0 && !file_gamma.is_null() {
            self.external.c.memory.set(file_gamma, 1.0000000000000001E-5 * self.external.c.memory.get(info_ptr.colorspace().gamma()) as f64);
            return 1;
        }
        0
    }

    pub(crate) fn png_get_PLTE(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, palette: Ptr<Ptr<PngColorStruct>>, num_palette: Ptr<i32>) -> u32 {
        if !png_ptr.is_null() && !info_ptr.is_null() && self.external.c.memory.get(info_ptr.valid()) & 8 != 0 && !palette.is_null() {
            self.external.c.memory.set(palette, self.external.c.memory.get(info_ptr.palette()));
            self.external.c.memory.set(num_palette, self.external.c.memory.get(info_ptr.num_palette()) as i32);
            return 8;
        }
        0
    }
}
