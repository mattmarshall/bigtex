//! From `pngset`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn png_set_bKGD(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, background: Ptr<PngColor16Struct>) {
        if png_ptr.is_null() || info_ptr.is_null() || background.is_null() {
            return;
        }
        self.external.c.memory.copy(info_ptr.background(), background);
        self.external.c.memory.set(info_ptr.valid(), self.external.c.memory.get(info_ptr.valid()) | 32);
    }

    pub(crate) fn png_set_eXIf_1(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, num_exif: u32, eXIf_buf: Ptr<u8>) {
        let mut i: i32 = 0;
        if png_ptr.is_null() || info_ptr.is_null() {
            return;
        }
        if !self.external.c.memory.get(info_ptr.exif()).is_null() {
            self.png_free(png_ptr, self.external.c.memory.get(info_ptr.exif()).cast::<Void>());
            self.external.c.memory.set(info_ptr.exif(), Ptr::null());
        }
        self.external.c.memory.set(info_ptr.num_exif(), num_exif as i32);
        let value = self.png_malloc_warn(png_ptr, self.external.c.memory.get(info_ptr.num_exif()) as u64).cast::<u8>();
        self.external.c.memory.set(info_ptr.exif(), value);
        if self.external.c.memory.get(info_ptr.exif()).is_null() {
            self.png_warning(png_ptr, c!(b"Insufficient memory for eXIf chunk data"));
            return;
        }
        self.external.c.memory.set(info_ptr.free_me(), self.external.c.memory.get(info_ptr.free_me()) | 32768);
        i = 0;
        while i < self.external.c.memory.get(info_ptr.num_exif()) {
            self.external.c.memory.set(self.external.c.memory.get(info_ptr.exif()).at(i), self.external.c.memory.get(eXIf_buf.at(i)));
            i += 1;
        }
        self.external.c.memory.set(info_ptr.valid(), self.external.c.memory.get(info_ptr.valid()) | 65536);
    }

    pub(crate) fn png_set_hIST(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, hist: Ptr<u16>) {
        let mut i: i32 = 0;
        if png_ptr.is_null() || info_ptr.is_null() {
            return;
        }
        if self.external.c.memory.get(info_ptr.num_palette()) as i32 == 0 || self.external.c.memory.get(info_ptr.num_palette()) as i32 > 256 {
            self.png_warning(png_ptr, c!(b"Invalid palette size, hIST allocation skipped"));
            return;
        }
        self.png_free_data(png_ptr, info_ptr, 8, 0);
        let value = self.png_malloc_warn(png_ptr, 512).cast::<u16>();
        self.external.c.memory.set(info_ptr.hist(), value);
        if self.external.c.memory.get(info_ptr.hist()).is_null() {
            self.png_warning(png_ptr, c!(b"Insufficient memory for hIST chunk data"));
            return;
        }
        self.external.c.memory.set(info_ptr.free_me(), self.external.c.memory.get(info_ptr.free_me()) | 8);
        i = 0;
        while i < self.external.c.memory.get(info_ptr.num_palette()) as i32 {
            self.external.c.memory.set(self.external.c.memory.get(info_ptr.hist()).at(i), self.external.c.memory.get(hist.at(i)));
            i += 1;
        }
        self.external.c.memory.set(info_ptr.valid(), self.external.c.memory.get(info_ptr.valid()) | 64);
    }

    pub(crate) fn png_set_IHDR(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, width: u32, height: u32, bit_depth: i32, color_type: i32, interlace_type: i32, compression_type: i32, filter_type: i32) {
        if png_ptr.is_null() || info_ptr.is_null() {
            return;
        }
        self.external.c.memory.set(info_ptr.width(), width);
        self.external.c.memory.set(info_ptr.height(), height);
        self.external.c.memory.set(info_ptr.bit_depth(), bit_depth as u8);
        self.external.c.memory.set(info_ptr.color_type(), color_type as u8);
        self.external.c.memory.set(info_ptr.compression_type(), compression_type as u8);
        self.external.c.memory.set(info_ptr.filter_type(), filter_type as u8);
        self.external.c.memory.set(info_ptr.interlace_type(), interlace_type as u8);
        self.png_check_IHDR(png_ptr, self.external.c.memory.get(info_ptr.width()), self.external.c.memory.get(info_ptr.height()), self.external.c.memory.get(info_ptr.bit_depth()) as i32, self.external.c.memory.get(info_ptr.color_type()) as i32, self.external.c.memory.get(info_ptr.interlace_type()) as i32, self.external.c.memory.get(info_ptr.compression_type()) as i32, self.external.c.memory.get(info_ptr.filter_type()) as i32);
        if self.external.c.memory.get(info_ptr.color_type()) as i32 == 3 {
            self.external.c.memory.set(info_ptr.channels(), 1);
        } else if self.external.c.memory.get(info_ptr.color_type()) as i32 & 2 != 0 {
            self.external.c.memory.set(info_ptr.channels(), 3);
        } else {
            self.external.c.memory.set(info_ptr.channels(), 1);
        }
        if self.external.c.memory.get(info_ptr.color_type()) as i32 & 4 != 0 {
            self.external.c.memory.set(info_ptr.channels(), self.external.c.memory.get(info_ptr.channels()).wrapping_add(1));
        }
        self.external.c.memory.set(info_ptr.pixel_depth(), (self.external.c.memory.get(info_ptr.channels()) as i32).wrapping_mul(self.external.c.memory.get(info_ptr.bit_depth()) as i32) as u8);
        self.external.c.memory.set(info_ptr.rowbytes(), if self.external.c.memory.get(info_ptr.pixel_depth()) as i32 >= 8 { (width as u64).wrapping_mul(self.external.c.memory.get(info_ptr.pixel_depth()) as u64 >> 3) } else { (width as u64).wrapping_mul(self.external.c.memory.get(info_ptr.pixel_depth()) as u64).wrapping_add(7) >> 3 });
    }

    pub(crate) fn png_set_oFFs(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, offset_x: i32, offset_y: i32, unit_type: i32) {
        if png_ptr.is_null() || info_ptr.is_null() {
            return;
        }
        self.external.c.memory.set(info_ptr.x_offset(), offset_x);
        self.external.c.memory.set(info_ptr.y_offset(), offset_y);
        self.external.c.memory.set(info_ptr.offset_unit_type(), unit_type as u8);
        self.external.c.memory.set(info_ptr.valid(), self.external.c.memory.get(info_ptr.valid()) | 256);
    }

    pub(crate) fn png_set_pCAL(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, purpose: Ptr<i8>, X0_: i32, X1_: i32, type_: i32, nparams: i32, units: Ptr<i8>, params: Ptr<Ptr<i8>>) {
        let mut length: u64 = 0;
        let mut i: i32 = 0;
        if png_ptr.is_null() || info_ptr.is_null() || purpose.is_null() || units.is_null() || nparams > 0 && params.is_null() {
            return;
        }
        length = self.external.c.memory.strlen(purpose).wrapping_add(1);
        if type_ < 0 || type_ > 3 {
            self.png_chunk_report(png_ptr, c!(b"Invalid pCAL equation type"), 1);
            return;
        }
        if nparams < 0 || nparams > 255 {
            self.png_chunk_report(png_ptr, c!(b"Invalid pCAL parameter count"), 1);
            return;
        }
        i = 0;
        while i < nparams {
            if self.external.c.memory.get(params.at(i)).is_null() || {
                let value = self.external.c.memory.strlen(self.external.c.memory.get(params.at(i)));
                self.png_check_fp_string(self.external.c.memory.get(params.at(i)), value) == 0
            } {
                self.png_chunk_report(png_ptr, c!(b"Invalid format for pCAL parameter"), 1);
                return;
            }
            i += 1;
        }
        let value_2 = self.png_malloc_warn(png_ptr, length).cast::<i8>();
        self.external.c.memory.set(info_ptr.pcal_purpose(), value_2);
        if self.external.c.memory.get(info_ptr.pcal_purpose()).is_null() {
            self.png_chunk_report(png_ptr, c!(b"Insufficient memory for pCAL purpose"), 1);
            return;
        }
        self.external.c.memory.memcpy(self.external.c.memory.get(info_ptr.pcal_purpose()).cast::<Void>(), purpose.cast::<Void>(), length);
        self.external.c.memory.set(info_ptr.pcal_X0(), X0_);
        self.external.c.memory.set(info_ptr.pcal_X1(), X1_);
        self.external.c.memory.set(info_ptr.pcal_type(), type_ as u8);
        self.external.c.memory.set(info_ptr.pcal_nparams(), nparams as u8);
        length = self.external.c.memory.strlen(units).wrapping_add(1);
        let value_3 = self.png_malloc_warn(png_ptr, length).cast::<i8>();
        self.external.c.memory.set(info_ptr.pcal_units(), value_3);
        if self.external.c.memory.get(info_ptr.pcal_units()).is_null() {
            self.png_warning(png_ptr, c!(b"Insufficient memory for pCAL units"));
            return;
        }
        self.external.c.memory.memcpy(self.external.c.memory.get(info_ptr.pcal_units()).cast::<Void>(), units.cast::<Void>(), length);
        let value_4 = self.png_malloc_warn(png_ptr, ((nparams as u32).wrapping_add(1) as u64).wrapping_mul(8)).cast::<Ptr<i8>>();
        self.external.c.memory.set(info_ptr.pcal_params(), value_4);
        if self.external.c.memory.get(info_ptr.pcal_params()).is_null() {
            self.png_warning(png_ptr, c!(b"Insufficient memory for pCAL params"));
            return;
        }
        self.external.c.memory.memset(self.external.c.memory.get(info_ptr.pcal_params()).cast::<Void>(), 0, ((nparams as u32).wrapping_add(1) as u64).wrapping_mul(8));
        i = 0;
        while i < nparams {
            length = self.external.c.memory.strlen(self.external.c.memory.get(params.at(i))).wrapping_add(1);
            let value_5 = self.png_malloc_warn(png_ptr, length).cast::<i8>();
            self.external.c.memory.set(self.external.c.memory.get(info_ptr.pcal_params()).at(i), value_5);
            if self.external.c.memory.get(self.external.c.memory.get(info_ptr.pcal_params()).at(i)).is_null() {
                self.png_warning(png_ptr, c!(b"Insufficient memory for pCAL parameter"));
                return;
            }
            self.external.c.memory.memcpy(self.external.c.memory.get(self.external.c.memory.get(info_ptr.pcal_params()).at(i)).cast::<Void>(), self.external.c.memory.get(params.at(i)).cast::<Void>(), length);
            i += 1;
        }
        self.external.c.memory.set(info_ptr.valid(), self.external.c.memory.get(info_ptr.valid()) | 1024);
        self.external.c.memory.set(info_ptr.free_me(), self.external.c.memory.get(info_ptr.free_me()) | 128);
    }

    pub(crate) fn png_set_sCAL_s(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, unit: i32, swidth: Ptr<i8>, sheight: Ptr<i8>) {
        let mut lengthw: u64 = 0;
        let mut lengthh: u64 = 0;
        if png_ptr.is_null() || info_ptr.is_null() {
            return;
        }
        if unit != 1 && unit != 2 {
            self.png_error(png_ptr, c!(b"Invalid sCAL unit"));
        }
        if swidth.is_null() || {
            lengthw = self.external.c.memory.strlen(swidth);
            lengthw == 0
        } || self.external.c.memory.get(swidth) as i32 == 45 || self.png_check_fp_string(swidth, lengthw) == 0 {
            self.png_error(png_ptr, c!(b"Invalid sCAL width"));
        }
        if sheight.is_null() || {
            lengthh = self.external.c.memory.strlen(sheight);
            lengthh == 0
        } || self.external.c.memory.get(sheight) as i32 == 45 || self.png_check_fp_string(sheight, lengthh) == 0 {
            self.png_error(png_ptr, c!(b"Invalid sCAL height"));
        }
        self.external.c.memory.set(info_ptr.scal_unit(), unit as u8);
        lengthw = lengthw.wrapping_add(1);
        let value = self.png_malloc_warn(png_ptr, lengthw).cast::<i8>();
        self.external.c.memory.set(info_ptr.scal_s_width(), value);
        if self.external.c.memory.get(info_ptr.scal_s_width()).is_null() {
            self.png_warning(png_ptr, c!(b"Memory allocation failed while processing sCAL"));
            return;
        }
        self.external.c.memory.memcpy(self.external.c.memory.get(info_ptr.scal_s_width()).cast::<Void>(), swidth.cast::<Void>(), lengthw);
        lengthh = lengthh.wrapping_add(1);
        let value_2 = self.png_malloc_warn(png_ptr, lengthh).cast::<i8>();
        self.external.c.memory.set(info_ptr.scal_s_height(), value_2);
        if self.external.c.memory.get(info_ptr.scal_s_height()).is_null() {
            self.png_free(png_ptr, self.external.c.memory.get(info_ptr.scal_s_width()).cast::<Void>());
            self.external.c.memory.set(info_ptr.scal_s_width(), Ptr::null());
            self.png_warning(png_ptr, c!(b"Memory allocation failed while processing sCAL"));
            return;
        }
        self.external.c.memory.memcpy(self.external.c.memory.get(info_ptr.scal_s_height()).cast::<Void>(), sheight.cast::<Void>(), lengthh);
        self.external.c.memory.set(info_ptr.valid(), self.external.c.memory.get(info_ptr.valid()) | 16384);
        self.external.c.memory.set(info_ptr.free_me(), self.external.c.memory.get(info_ptr.free_me()) | 256);
    }

    pub(crate) fn png_set_pHYs(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, res_x: u32, res_y: u32, unit_type: i32) {
        if png_ptr.is_null() || info_ptr.is_null() {
            return;
        }
        self.external.c.memory.set(info_ptr.x_pixels_per_unit(), res_x);
        self.external.c.memory.set(info_ptr.y_pixels_per_unit(), res_y);
        self.external.c.memory.set(info_ptr.phys_unit_type(), unit_type as u8);
        self.external.c.memory.set(info_ptr.valid(), self.external.c.memory.get(info_ptr.valid()) | 128);
    }

    pub(crate) fn png_set_PLTE(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, palette: Ptr<PngColorStruct>, num_palette: i32) {
        let mut max_palette_length: u32 = 0;
        if png_ptr.is_null() || info_ptr.is_null() {
            return;
        }
        max_palette_length = (if self.external.c.memory.get(info_ptr.color_type()) as i32 == 3 { 1_i32 << self.external.c.memory.get(info_ptr.bit_depth()) as i32 } else { 256 }) as u32;
        if num_palette < 0 || num_palette > max_palette_length as i32 {
            if self.external.c.memory.get(info_ptr.color_type()) as i32 == 3 {
                self.png_error(png_ptr, c!(b"Invalid palette length"));
            } else {
                self.png_warning(png_ptr, c!(b"Invalid palette length"));
                return;
            }
        }
        if num_palette > 0 && palette.is_null() || num_palette == 0 && self.external.c.memory.get(png_ptr.mng_features_permitted()) & 1 == 0 {
            self.png_error(png_ptr, c!(b"Invalid palette"));
        }
        self.png_free_data(png_ptr, info_ptr, 4096, 0);
        let value = self.png_calloc(png_ptr, 768).cast::<PngColorStruct>();
        self.external.c.memory.set(png_ptr.palette(), value);
        if num_palette > 0 {
            self.external.c.memory.memcpy(self.external.c.memory.get(png_ptr.palette()).cast::<Void>(), palette.cast::<Void>(), (num_palette as u32 as u64).wrapping_mul(3));
        }
        self.external.c.memory.set(info_ptr.palette(), self.external.c.memory.get(png_ptr.palette()));
        let value_2 = num_palette as u16;
        self.external.c.memory.set(png_ptr.num_palette(), value_2);
        self.external.c.memory.set(info_ptr.num_palette(), value_2);
        self.external.c.memory.set(info_ptr.free_me(), self.external.c.memory.get(info_ptr.free_me()) | 4096);
        self.external.c.memory.set(info_ptr.valid(), self.external.c.memory.get(info_ptr.valid()) | 8);
    }

    pub(crate) fn png_set_sBIT(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, sig_bit: Ptr<PngColor8Struct>) {
        if png_ptr.is_null() || info_ptr.is_null() || sig_bit.is_null() {
            return;
        }
        self.external.c.memory.copy(info_ptr.sig_bit(), sig_bit);
        self.external.c.memory.set(info_ptr.valid(), self.external.c.memory.get(info_ptr.valid()) | 2);
    }

    pub(crate) fn png_set_text_2(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, text_ptr: Ptr<PngTextStruct>, num_text: i32) -> i32 {
        let mut i: i32 = 0;
        if png_ptr.is_null() || info_ptr.is_null() || num_text <= 0 || text_ptr.is_null() {
            return 0;
        }
        if num_text > self.external.c.memory.get(info_ptr.max_text()) - self.external.c.memory.get(info_ptr.num_text()) {
            let old_num_text: i32 = self.external.c.memory.get(info_ptr.num_text());
            let mut max_text: i32 = 0;
            let mut new_text: Ptr<PngTextStruct> = Ptr::null();
            max_text = old_num_text;
            if num_text <= 2147483647 - max_text {
                max_text += num_text;
                if max_text < 2147483639 {
                    max_text = max_text + 8 & -8;
                } else {
                    max_text = 2147483647;
                }
                new_text = self.png_realloc_array(png_ptr, self.external.c.memory.get(info_ptr.text()).cast::<Void>(), old_num_text, max_text - old_num_text, 56).cast::<PngTextStruct>();
            }
            if new_text.is_null() {
                self.png_chunk_report(png_ptr, c!(b"too many text chunks"), 1);
                return 1;
            }
            self.png_free(png_ptr, self.external.c.memory.get(info_ptr.text()).cast::<Void>());
            self.external.c.memory.set(info_ptr.text(), new_text);
            self.external.c.memory.set(info_ptr.free_me(), self.external.c.memory.get(info_ptr.free_me()) | 16384);
            self.external.c.memory.set(info_ptr.max_text(), max_text);
        }
        i = 0;
        while i < num_text {
            'step: {
                let mut text_length: u64 = 0;
                let mut key_len: u64 = 0;
                let mut lang_len: u64 = 0;
                let mut lang_key_len: u64 = 0;
                let textp: Ptr<PngTextStruct> = self.external.c.memory.get(info_ptr.text()).at(self.external.c.memory.get(info_ptr.num_text()));
                if self.external.c.memory.get(text_ptr.at(i).key()).is_null() {
                    break 'step;
                }
                if self.external.c.memory.get(text_ptr.at(i).compression()) < -1 || self.external.c.memory.get(text_ptr.at(i).compression()) >= 3 {
                    self.png_chunk_report(png_ptr, c!(b"text compression mode is out of range"), 1);
                    break 'step;
                }
                key_len = self.external.c.memory.strlen(self.external.c.memory.get(text_ptr.at(i).key()));
                if self.external.c.memory.get(text_ptr.at(i).compression()) <= 0 {
                    lang_len = 0;
                    lang_key_len = 0;
                } else {
                    if !self.external.c.memory.get(text_ptr.at(i).lang()).is_null() {
                        lang_len = self.external.c.memory.strlen(self.external.c.memory.get(text_ptr.at(i).lang()));
                    } else {
                        lang_len = 0;
                    }
                    if !self.external.c.memory.get(text_ptr.at(i).lang_key()).is_null() {
                        lang_key_len = self.external.c.memory.strlen(self.external.c.memory.get(text_ptr.at(i).lang_key()));
                    } else {
                        lang_key_len = 0;
                    }
                }
                if self.external.c.memory.get(text_ptr.at(i).text()).is_null() || self.external.c.memory.get(self.external.c.memory.get(text_ptr.at(i).text())) as i32 == b'\0' as i32 {
                    text_length = 0;
                    if self.external.c.memory.get(text_ptr.at(i).compression()) > 0 {
                        self.external.c.memory.set(textp.compression(), 1);
                    } else {
                        self.external.c.memory.set(textp.compression(), -1);
                    }
                } else {
                    text_length = self.external.c.memory.strlen(self.external.c.memory.get(text_ptr.at(i).text()));
                    self.external.c.memory.set(textp.compression(), self.external.c.memory.get(text_ptr.at(i).compression()));
                }
                let value = self.png_malloc_base(png_ptr, key_len.wrapping_add(text_length).wrapping_add(lang_len).wrapping_add(lang_key_len).wrapping_add(4)).cast::<i8>();
                self.external.c.memory.set(textp.key(), value);
                if self.external.c.memory.get(textp.key()).is_null() {
                    self.png_chunk_report(png_ptr, c!(b"text chunk: out of memory"), 1);
                    return 1;
                }
                self.external.c.memory.memcpy(self.external.c.memory.get(textp.key()).cast::<Void>(), self.external.c.memory.get(text_ptr.at(i).key()).cast::<Void>(), key_len);
                self.external.c.memory.set(self.external.c.memory.get(textp.key()).at(key_len), b'\0' as i8);
                if self.external.c.memory.get(text_ptr.at(i).compression()) > 0 {
                    self.external.c.memory.set(textp.lang(), self.external.c.memory.get(textp.key()).at(key_len).at(1));
                    self.external.c.memory.memcpy(self.external.c.memory.get(textp.lang()).cast::<Void>(), self.external.c.memory.get(text_ptr.at(i).lang()).cast::<Void>(), lang_len);
                    self.external.c.memory.set(self.external.c.memory.get(textp.lang()).at(lang_len), b'\0' as i8);
                    self.external.c.memory.set(textp.lang_key(), self.external.c.memory.get(textp.lang()).at(lang_len).at(1));
                    self.external.c.memory.memcpy(self.external.c.memory.get(textp.lang_key()).cast::<Void>(), self.external.c.memory.get(text_ptr.at(i).lang_key()).cast::<Void>(), lang_key_len);
                    self.external.c.memory.set(self.external.c.memory.get(textp.lang_key()).at(lang_key_len), b'\0' as i8);
                    self.external.c.memory.set(textp.text(), self.external.c.memory.get(textp.lang_key()).at(lang_key_len).at(1));
                } else {
                    self.external.c.memory.set(textp.lang(), Ptr::null());
                    self.external.c.memory.set(textp.lang_key(), Ptr::null());
                    self.external.c.memory.set(textp.text(), self.external.c.memory.get(textp.key()).at(key_len).at(1));
                }
                if text_length != 0 {
                    self.external.c.memory.memcpy(self.external.c.memory.get(textp.text()).cast::<Void>(), self.external.c.memory.get(text_ptr.at(i).text()).cast::<Void>(), text_length);
                }
                self.external.c.memory.set(self.external.c.memory.get(textp.text()).at(text_length), b'\0' as i8);
                if self.external.c.memory.get(textp.compression()) > 0 {
                    self.external.c.memory.set(textp.text_length(), 0);
                    self.external.c.memory.set(textp.itxt_length(), text_length);
                } else {
                    self.external.c.memory.set(textp.text_length(), text_length);
                    self.external.c.memory.set(textp.itxt_length(), 0);
                }
                self.external.c.memory.set(info_ptr.num_text(), self.external.c.memory.get(info_ptr.num_text()) + 1);
            }
            i += 1;
        }
        0
    }

    pub(crate) fn png_set_tIME(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, mod_time: Ptr<PngTimeStruct>) {
        if png_ptr.is_null() || info_ptr.is_null() || mod_time.is_null() || self.external.c.memory.get(png_ptr.mode()) & 512 != 0 {
            return;
        }
        if self.external.c.memory.get(mod_time.month()) as i32 == 0 || self.external.c.memory.get(mod_time.month()) as i32 > 12 || self.external.c.memory.get(mod_time.day()) as i32 == 0 || self.external.c.memory.get(mod_time.day()) as i32 > 31 || self.external.c.memory.get(mod_time.hour()) as i32 > 23 || self.external.c.memory.get(mod_time.minute()) as i32 > 59 || self.external.c.memory.get(mod_time.second()) as i32 > 60 {
            self.png_warning(png_ptr, c!(b"Ignoring invalid time value"));
            return;
        }
        self.external.c.memory.copy(info_ptr.mod_time(), mod_time);
        self.external.c.memory.set(info_ptr.valid(), self.external.c.memory.get(info_ptr.valid()) | 512);
    }

    pub(crate) fn png_set_tRNS(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, trans_alpha: Ptr<u8>, mut num_trans: i32, trans_color: Ptr<PngColor16Struct>) {
        if png_ptr.is_null() || info_ptr.is_null() {
            return;
        }
        if !trans_alpha.is_null() {
            self.png_free_data(png_ptr, info_ptr, 8192, 0);
            if num_trans > 0 && num_trans <= 256 {
                let value = self.png_malloc(png_ptr, 256).cast::<u8>();
                self.external.c.memory.set(info_ptr.trans_alpha(), value);
                self.external.c.memory.memcpy(self.external.c.memory.get(info_ptr.trans_alpha()).cast::<Void>(), trans_alpha.cast::<Void>(), num_trans as u64);
                self.external.c.memory.set(info_ptr.valid(), self.external.c.memory.get(info_ptr.valid()) | 16);
                self.external.c.memory.set(info_ptr.free_me(), self.external.c.memory.get(info_ptr.free_me()) | 8192);
            }
            self.external.c.memory.set(png_ptr.trans_alpha(), self.external.c.memory.get(info_ptr.trans_alpha()));
        }
        if !trans_color.is_null() {
            if (self.external.c.memory.get(info_ptr.bit_depth()) as i32) < 16 {
                let sample_max: i32 = (1_i32 << self.external.c.memory.get(info_ptr.bit_depth()) as i32) - 1;
                if self.external.c.memory.get(info_ptr.color_type()) as i32 == 0 && self.external.c.memory.get(trans_color.gray()) as i32 > sample_max || self.external.c.memory.get(info_ptr.color_type()) as i32 == 2 && (self.external.c.memory.get(trans_color.red()) as i32 > sample_max || self.external.c.memory.get(trans_color.green()) as i32 > sample_max || self.external.c.memory.get(trans_color.blue()) as i32 > sample_max) {
                    self.png_warning(png_ptr, c!(b"tRNS chunk has out-of-range samples for bit_depth"));
                }
            }
            self.external.c.memory.copy(info_ptr.trans_color(), trans_color);
            if num_trans == 0 {
                num_trans = 1;
            }
        }
        self.external.c.memory.set(info_ptr.num_trans(), num_trans as u16);
        if num_trans != 0 {
            self.external.c.memory.set(info_ptr.valid(), self.external.c.memory.get(info_ptr.valid()) | 16);
            self.external.c.memory.set(info_ptr.free_me(), self.external.c.memory.get(info_ptr.free_me()) | 8192);
        }
    }

    pub(crate) fn png_set_sPLT(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, mut entries: Ptr<PngSPLTStruct>, mut nentries: i32) {
        let mut np: Ptr<PngSPLTStruct> = Ptr::null();
        if png_ptr.is_null() || info_ptr.is_null() || nentries <= 0 || entries.is_null() {
            return;
        }
        np = self.png_realloc_array(png_ptr, self.external.c.memory.get(info_ptr.splt_palettes()).cast::<Void>(), self.external.c.memory.get(info_ptr.splt_palettes_num()), nentries, 32).cast::<PngSPLTStruct>();
        if np.is_null() {
            self.png_chunk_report(png_ptr, c!(b"too many sPLT chunks"), 1);
            return;
        }
        self.png_free(png_ptr, self.external.c.memory.get(info_ptr.splt_palettes()).cast::<Void>());
        self.external.c.memory.set(info_ptr.splt_palettes(), np);
        self.external.c.memory.set(info_ptr.free_me(), self.external.c.memory.get(info_ptr.free_me()) | 32);
        np = np.at(self.external.c.memory.get(info_ptr.splt_palettes_num()));
        'repeat: loop {
            'step: {
                let mut length: u64 = 0;
                if self.external.c.memory.get(entries.name()).is_null() || self.external.c.memory.get(entries.entries()).is_null() {
                    self.png_app_error(png_ptr, c!(b"png_set_sPLT: invalid sPLT"));
                    break 'step;
                }
                self.external.c.memory.set(np.depth(), self.external.c.memory.get(entries.depth()));
                length = self.external.c.memory.strlen(self.external.c.memory.get(entries.name())).wrapping_add(1);
                let value = self.png_malloc_base(png_ptr, length).cast::<i8>();
                self.external.c.memory.set(np.name(), value);
                if self.external.c.memory.get(np.name()).is_null() {
                    break 'repeat;
                }
                self.external.c.memory.memcpy(self.external.c.memory.get(np.name()).cast::<Void>(), self.external.c.memory.get(entries.name()).cast::<Void>(), length);
                let value_2 = self.png_malloc_array(png_ptr, self.external.c.memory.get(entries.nentries()), 10).cast::<PngSPLTEntryStruct>();
                self.external.c.memory.set(np.entries(), value_2);
                if self.external.c.memory.get(np.entries()).is_null() {
                    self.png_free(png_ptr, self.external.c.memory.get(np.name()).cast::<Void>());
                    self.external.c.memory.set(np.name(), Ptr::null());
                    break 'repeat;
                }
                self.external.c.memory.set(np.nentries(), self.external.c.memory.get(entries.nentries()));
                self.external.c.memory.memcpy(self.external.c.memory.get(np.entries()).cast::<Void>(), self.external.c.memory.get(entries.entries()).cast::<Void>(), (self.external.c.memory.get(entries.nentries()) as u32 as u64).wrapping_mul(10));
                self.external.c.memory.set(info_ptr.valid(), self.external.c.memory.get(info_ptr.valid()) | 8192);
                self.external.c.memory.set(info_ptr.splt_palettes_num(), self.external.c.memory.get(info_ptr.splt_palettes_num()) + 1);
                np = np.at(1);
                entries = entries.at(1);
            }
            nentries -= 1;
            if nentries == 0 {
                break;
            }
        }
        if nentries > 0 {
            self.png_chunk_report(png_ptr, c!(b"sPLT out of memory"), 1);
        }
    }

    fn check_location(&mut self, png_ptr: Ptr<PngStructDef>, mut location: i32) -> u8 {
        location &= 11;
        if location == 0 && self.external.c.memory.get(png_ptr.mode()) & 32768 == 0 {
            self.png_app_warning(png_ptr, c!(b"png_set_unknown_chunks now expects a valid location"));
            location = (self.external.c.memory.get(png_ptr.mode()) & 11) as u8 as i32;
        }
        if location == 0 {
            self.png_error(png_ptr, c!(b"invalid location in png_set_unknown_chunks"));
        }
        while location != location & -location {
            location &= !(location & -location);
        }
        location as u8
    }

    pub(crate) fn png_set_unknown_chunks(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, mut unknowns: Ptr<PngUnknownChunkT>, mut num_unknowns: i32) {
        let mut np: Ptr<PngUnknownChunkT> = Ptr::null();
        if png_ptr.is_null() || info_ptr.is_null() || num_unknowns <= 0 || unknowns.is_null() {
            return;
        }
        np = self.png_realloc_array(png_ptr, self.external.c.memory.get(info_ptr.unknown_chunks()).cast::<Void>(), self.external.c.memory.get(info_ptr.unknown_chunks_num()), num_unknowns, 32).cast::<PngUnknownChunkT>();
        if np.is_null() {
            self.png_chunk_report(png_ptr, c!(b"too many unknown chunks"), 1);
            return;
        }
        self.png_free(png_ptr, self.external.c.memory.get(info_ptr.unknown_chunks()).cast::<Void>());
        self.external.c.memory.set(info_ptr.unknown_chunks(), np);
        self.external.c.memory.set(info_ptr.free_me(), self.external.c.memory.get(info_ptr.free_me()) | 512);
        np = np.at(self.external.c.memory.get(info_ptr.unknown_chunks_num()));
        while num_unknowns > 0 {
            'step: {
                self.external.c.memory.memcpy(np.name().cast::<Void>(), unknowns.name().cast::<Void>(), 5);
                self.external.c.memory.set(np.name().at(4), b'\0');
                let value = self.check_location(png_ptr, self.external.c.memory.get(unknowns.location()) as i32);
                self.external.c.memory.set(np.location(), value);
                if self.external.c.memory.get(unknowns.size()) == 0 {
                    self.external.c.memory.set(np.data(), Ptr::null());
                    self.external.c.memory.set(np.size(), 0);
                } else {
                    let value_2 = self.png_malloc_base(png_ptr, self.external.c.memory.get(unknowns.size())).cast::<u8>();
                    self.external.c.memory.set(np.data(), value_2);
                    if self.external.c.memory.get(np.data()).is_null() {
                        self.png_chunk_report(png_ptr, c!(b"unknown chunk: out of memory"), 1);
                        break 'step;
                    }
                    self.external.c.memory.memcpy(self.external.c.memory.get(np.data()).cast::<Void>(), self.external.c.memory.get(unknowns.data()).cast::<Void>(), self.external.c.memory.get(unknowns.size()));
                    self.external.c.memory.set(np.size(), self.external.c.memory.get(unknowns.size()));
                }
                np = np.at(1);
                self.external.c.memory.set(info_ptr.unknown_chunks_num(), self.external.c.memory.get(info_ptr.unknown_chunks_num()) + 1);
            }
            num_unknowns -= 1;
            unknowns = unknowns.at(1);
        }
    }
}
