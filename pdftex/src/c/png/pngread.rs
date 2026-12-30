//! From `pngread`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn png_create_read_struct(&mut self, user_png_ver: Ptr<i8>, error_ptr: Ptr<Void>, error_fn: Function, warn_fn: Function) -> Ptr<PngStructDef> {
        self.png_create_read_struct_2(user_png_ver, error_ptr, error_fn, warn_fn, Ptr::null(), Function::NULL, Function::NULL)
    }

    fn png_create_read_struct_2(&mut self, user_png_ver: Ptr<i8>, error_ptr: Ptr<Void>, error_fn: Function, warn_fn: Function, mem_ptr: Ptr<Void>, malloc_fn: Function, free_fn: Function) -> Ptr<PngStructDef> {
        let png_ptr: Ptr<PngStructDef> = self.png_create_png_struct(user_png_ver, error_ptr, error_fn, warn_fn, mem_ptr, malloc_fn, free_fn);
        if !png_ptr.is_null() {
            self.external.c.memory.set(png_ptr.mode(), 32768);
            self.external.c.memory.set(png_ptr.IDAT_read_size(), 8192);
            self.external.c.memory.set(png_ptr.flags(), self.external.c.memory.get(png_ptr.flags()) | 1048576);
            self.external.c.memory.set(png_ptr.flags(), self.external.c.memory.get(png_ptr.flags()) | 2097152);
            self.png_set_read_fn(png_ptr, Ptr::null(), Function::NULL);
        }
        png_ptr
    }

    pub(crate) fn png_read_info(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>) {
        let mut keep: i32 = 0;
        if png_ptr.is_null() || info_ptr.is_null() {
            return;
        }
        self.png_read_sig(png_ptr, info_ptr);
        loop {
            let length: u32 = self.png_read_chunk_header(png_ptr);
            let chunk_name: u32 = self.external.c.memory.get(png_ptr.chunk_name());
            if chunk_name == 1229209940 {
                if self.external.c.memory.get(png_ptr.mode()) & 1 == 0 {
                    self.png_chunk_error(png_ptr, c!(b"Missing IHDR before IDAT"));
                } else if self.external.c.memory.get(png_ptr.color_type()) as i32 == 3 && self.external.c.memory.get(png_ptr.mode()) & 2 == 0 {
                    self.png_chunk_error(png_ptr, c!(b"Missing PLTE before IDAT"));
                } else if self.external.c.memory.get(png_ptr.mode()) & 8 != 0 {
                    self.png_chunk_benign_error(png_ptr, c!(b"Too many IDATs found"));
                }
                self.external.c.memory.set(png_ptr.mode(), self.external.c.memory.get(png_ptr.mode()) | 4);
            } else if self.external.c.memory.get(png_ptr.mode()) & 4 != 0 {
                self.external.c.memory.set(png_ptr.mode(), self.external.c.memory.get(png_ptr.mode()) | 8192);
                self.external.c.memory.set(png_ptr.mode(), self.external.c.memory.get(png_ptr.mode()) | 8);
            }
            if chunk_name == 1229472850 {
                self.png_handle_IHDR(png_ptr, info_ptr, length);
            } else if chunk_name == 1229278788 {
                self.png_handle_IEND(png_ptr, info_ptr, length);
            } else {
                keep = self.png_chunk_unknown_handling(png_ptr, chunk_name);
                if keep != 0 {
                    self.png_handle_unknown(png_ptr, info_ptr, length, keep);
                    if chunk_name == 1347179589 {
                        self.external.c.memory.set(png_ptr.mode(), self.external.c.memory.get(png_ptr.mode()) | 2);
                    } else if chunk_name == 1229209940 {
                        self.external.c.memory.set(png_ptr.idat_size(), 0);
                        break;
                    }
                } else if chunk_name == 1347179589 {
                    self.png_handle_PLTE(png_ptr, info_ptr, length);
                } else if chunk_name == 1229209940 {
                    self.external.c.memory.set(png_ptr.idat_size(), length);
                    break;
                } else if chunk_name == 1649100612 {
                    self.png_handle_bKGD(png_ptr, info_ptr, length);
                } else if chunk_name == 1665684045 {
                    self.png_handle_cHRM(png_ptr, info_ptr, length);
                } else if chunk_name == 1700284774 {
                    self.png_handle_eXIf(png_ptr, info_ptr, length);
                } else if chunk_name == 1732332865 {
                    self.png_handle_gAMA(png_ptr, info_ptr, length);
                } else if chunk_name == 1749635924 {
                    self.png_handle_hIST(png_ptr, info_ptr, length);
                } else if chunk_name == 1866876531 {
                    self.png_handle_oFFs(png_ptr, info_ptr, length);
                } else if chunk_name == 1883455820 {
                    self.png_handle_pCAL(png_ptr, info_ptr, length);
                } else if chunk_name == 1933787468 {
                    self.png_handle_sCAL(png_ptr, info_ptr, length);
                } else if chunk_name == 1883789683 {
                    self.png_handle_pHYs(png_ptr, info_ptr, length);
                } else if chunk_name == 1933723988 {
                    self.png_handle_sBIT(png_ptr, info_ptr, length);
                } else if chunk_name == 1934772034 {
                    self.png_handle_sRGB(png_ptr, info_ptr, length);
                } else if chunk_name == 1766015824 {
                    self.png_handle_iCCP(png_ptr, info_ptr, length);
                } else if chunk_name == 1934642260 {
                    self.png_handle_sPLT(png_ptr, info_ptr, length);
                } else if chunk_name == 1950701684 {
                    self.png_handle_tEXt(png_ptr, info_ptr, length);
                } else if chunk_name == 1950960965 {
                    self.png_handle_tIME(png_ptr, info_ptr, length);
                } else if chunk_name == 1951551059 {
                    self.png_handle_tRNS(png_ptr, info_ptr, length);
                } else if chunk_name == 2052348020 {
                    self.png_handle_zTXt(png_ptr, info_ptr, length);
                } else if chunk_name == 1767135348 {
                    self.png_handle_iTXt(png_ptr, info_ptr, length);
                } else {
                    self.png_handle_unknown(png_ptr, info_ptr, length, 0);
                }
            }
        }
    }

    pub(crate) fn png_read_update_info(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>) {
        if !png_ptr.is_null() {
            if self.external.c.memory.get(png_ptr.flags()) & 64 == 0 {
                self.png_read_start_row(png_ptr);
                self.png_read_transform_info(png_ptr, info_ptr);
            } else {
                self.png_app_error(png_ptr, c!(b"png_read_update_info/png_start_read_image: duplicate call"));
            }
        }
    }

    pub(crate) fn png_start_read_image(&mut self, png_ptr: Ptr<PngStructDef>) {
        if !png_ptr.is_null() {
            if self.external.c.memory.get(png_ptr.flags()) & 64 == 0 {
                self.png_read_start_row(png_ptr);
            } else {
                self.png_app_error(png_ptr, c!(b"png_start_read_image/png_read_update_info: duplicate call"));
            }
        }
    }

    fn png_do_read_intrapixel(&mut self, row_info: Ptr<PngRowInfoStruct>, row: Ptr<u8>) {
        if self.external.c.memory.get(row_info.color_type()) as i32 & 2 != 0 {
            let mut bytes_per_pixel: i32 = 0;
            let row_width: u32 = self.external.c.memory.get(row_info.width());
            if self.external.c.memory.get(row_info.bit_depth()) as i32 == 8 {
                let mut rp: Ptr<u8> = Ptr::null();
                let mut i: u32 = 0;
                if self.external.c.memory.get(row_info.color_type()) as i32 == 2 {
                    bytes_per_pixel = 3;
                } else if self.external.c.memory.get(row_info.color_type()) as i32 == 6 {
                    bytes_per_pixel = 4;
                } else {
                    return;
                }
                i = 0;
                rp = row;
                while i < row_width {
                    self.external.c.memory.set(rp, (256 + self.external.c.memory.get(rp) as i32 + self.external.c.memory.get(rp.at(1)) as i32 & 255) as u8);
                    self.external.c.memory.set(rp.at(2), (256 + self.external.c.memory.get(rp.at(2)) as i32 + self.external.c.memory.get(rp.at(1)) as i32 & 255) as u8);
                    i = i.wrapping_add(1);
                    rp = rp.at(bytes_per_pixel);
                }
            } else if self.external.c.memory.get(row_info.bit_depth()) as i32 == 16 {
                let mut rp: Ptr<u8> = Ptr::null();
                let mut i: u32 = 0;
                if self.external.c.memory.get(row_info.color_type()) as i32 == 2 {
                    bytes_per_pixel = 6;
                } else if self.external.c.memory.get(row_info.color_type()) as i32 == 6 {
                    bytes_per_pixel = 8;
                } else {
                    return;
                }
                i = 0;
                rp = row;
                while i < row_width {
                    let s0: u32 = ((self.external.c.memory.get(rp) as i32) << 8) as u32 | self.external.c.memory.get(rp.at(1)) as u32;
                    let s1: u32 = ((self.external.c.memory.get(rp.at(2)) as i32) << 8) as u32 | self.external.c.memory.get(rp.at(3)) as u32;
                    let s2: u32 = ((self.external.c.memory.get(rp.at(4)) as i32) << 8) as u32 | self.external.c.memory.get(rp.at(5)) as u32;
                    let red: u32 = s0.wrapping_add(s1).wrapping_add(65536) & 65535;
                    let blue: u32 = s2.wrapping_add(s1).wrapping_add(65536) & 65535;
                    self.external.c.memory.set(rp, (red >> 8 & 255) as u8);
                    self.external.c.memory.set(rp.at(1), (red & 255) as u8);
                    self.external.c.memory.set(rp.at(4), (blue >> 8 & 255) as u8);
                    self.external.c.memory.set(rp.at(5), (blue & 255) as u8);
                    i = i.wrapping_add(1);
                    rp = rp.at(bytes_per_pixel);
                }
            }
        }
    }

    pub(crate) fn png_read_row(&mut self, png_ptr: Ptr<PngStructDef>, row: Ptr<u8>, dsp_row: Ptr<u8>) {
        let frame = self.external.c.memory.enter();
        let row_info = self.external.c.memory.local::<PngRowInfoStruct>(1);
        if png_ptr.is_null() {
            self.external.c.memory.leave(frame);
            return;
        }
        if self.external.c.memory.get(png_ptr.flags()) & 64 == 0 {
            self.png_read_start_row(png_ptr);
        }
        self.external.c.memory.set(row_info.width(), self.external.c.memory.get(png_ptr.iwidth()));
        self.external.c.memory.set(row_info.color_type(), self.external.c.memory.get(png_ptr.color_type()));
        self.external.c.memory.set(row_info.bit_depth(), self.external.c.memory.get(png_ptr.bit_depth()));
        self.external.c.memory.set(row_info.channels(), self.external.c.memory.get(png_ptr.channels()));
        self.external.c.memory.set(row_info.pixel_depth(), self.external.c.memory.get(png_ptr.pixel_depth()));
        self.external.c.memory.set(row_info.rowbytes(), if self.external.c.memory.get(row_info.pixel_depth()) as i32 >= 8 { (self.external.c.memory.get(row_info.width()) as u64).wrapping_mul(self.external.c.memory.get(row_info.pixel_depth()) as u64 >> 3) } else { (self.external.c.memory.get(row_info.width()) as u64).wrapping_mul(self.external.c.memory.get(row_info.pixel_depth()) as u64).wrapping_add(7) >> 3 });
        if self.external.c.memory.get(png_ptr.row_number()) == 0 && self.external.c.memory.get(png_ptr.pass()) as i32 == 0 {

        }
        if self.external.c.memory.get(png_ptr.interlaced()) as i32 != 0 && self.external.c.memory.get(png_ptr.transformations()) & 2 != 0 {
            match self.external.c.memory.get(png_ptr.pass()) as i32 {
                0 => {
                    if self.external.c.memory.get(png_ptr.row_number()) & 7 != 0 {
                        if !dsp_row.is_null() {
                            self.png_combine_row(png_ptr, dsp_row, 1);
                        }
                        self.png_read_finish_row(png_ptr);
                        self.external.c.memory.leave(frame);
                        return;
                    }
                }
                1 => {
                    if self.external.c.memory.get(png_ptr.row_number()) & 7 != 0 || self.external.c.memory.get(png_ptr.width()) < 5 {
                        if !dsp_row.is_null() {
                            self.png_combine_row(png_ptr, dsp_row, 1);
                        }
                        self.png_read_finish_row(png_ptr);
                        self.external.c.memory.leave(frame);
                        return;
                    }
                }
                2 => {
                    if self.external.c.memory.get(png_ptr.row_number()) & 7 != 4 {
                        if !dsp_row.is_null() && self.external.c.memory.get(png_ptr.row_number()) & 4 != 0 {
                            self.png_combine_row(png_ptr, dsp_row, 1);
                        }
                        self.png_read_finish_row(png_ptr);
                        self.external.c.memory.leave(frame);
                        return;
                    }
                }
                3 => {
                    if self.external.c.memory.get(png_ptr.row_number()) & 3 != 0 || self.external.c.memory.get(png_ptr.width()) < 3 {
                        if !dsp_row.is_null() {
                            self.png_combine_row(png_ptr, dsp_row, 1);
                        }
                        self.png_read_finish_row(png_ptr);
                        self.external.c.memory.leave(frame);
                        return;
                    }
                }
                4 => {
                    if self.external.c.memory.get(png_ptr.row_number()) & 3 != 2 {
                        if !dsp_row.is_null() && self.external.c.memory.get(png_ptr.row_number()) & 2 != 0 {
                            self.png_combine_row(png_ptr, dsp_row, 1);
                        }
                        self.png_read_finish_row(png_ptr);
                        self.external.c.memory.leave(frame);
                        return;
                    }
                }
                5 => {
                    if self.external.c.memory.get(png_ptr.row_number()) & 1 != 0 || self.external.c.memory.get(png_ptr.width()) < 2 {
                        if !dsp_row.is_null() {
                            self.png_combine_row(png_ptr, dsp_row, 1);
                        }
                        self.png_read_finish_row(png_ptr);
                        self.external.c.memory.leave(frame);
                        return;
                    }
                }
                _ => {
                    if self.external.c.memory.get(png_ptr.row_number()) & 1 == 0 {
                        self.png_read_finish_row(png_ptr);
                        self.external.c.memory.leave(frame);
                        return;
                    }
                }
            }
        }
        if self.external.c.memory.get(png_ptr.mode()) & 4 == 0 {
            self.png_error(png_ptr, c!(b"Invalid attempt to read row data"));
        }
        self.external.c.memory.set(self.external.c.memory.get(png_ptr.row_buf()), 255);
        self.png_read_IDAT_data(png_ptr, self.external.c.memory.get(png_ptr.row_buf()), self.external.c.memory.get(row_info.rowbytes()).wrapping_add(1));
        if self.external.c.memory.get(self.external.c.memory.get(png_ptr.row_buf())) as i32 > 0 {
            if (self.external.c.memory.get(self.external.c.memory.get(png_ptr.row_buf())) as i32) < 5 {
                self.png_read_filter_row(png_ptr, row_info, self.external.c.memory.get(png_ptr.row_buf()).at(1), self.external.c.memory.get(png_ptr.prev_row()).at(1), self.external.c.memory.get(self.external.c.memory.get(png_ptr.row_buf())) as i32);
            } else {
                self.png_error(png_ptr, c!(b"bad adaptive filter value"));
            }
        }
        self.external.c.memory.memcpy(self.external.c.memory.get(png_ptr.prev_row()).cast::<Void>(), self.external.c.memory.get(png_ptr.row_buf()).cast::<Void>(), self.external.c.memory.get(row_info.rowbytes()).wrapping_add(1));
        if self.external.c.memory.get(png_ptr.mng_features_permitted()) & 4 != 0 && self.external.c.memory.get(png_ptr.filter_type()) as i32 == 64 {
            self.png_do_read_intrapixel(row_info, self.external.c.memory.get(png_ptr.row_buf()).at(1));
        }
        if self.external.c.memory.get(png_ptr.transformations()) != 0 {
            self.png_do_read_transformations(png_ptr, row_info);
        }
        if self.external.c.memory.get(png_ptr.transformed_pixel_depth()) as i32 == 0 {
            self.external.c.memory.set(png_ptr.transformed_pixel_depth(), self.external.c.memory.get(row_info.pixel_depth()));
            if self.external.c.memory.get(row_info.pixel_depth()) as i32 > self.external.c.memory.get(png_ptr.maximum_pixel_depth()) as i32 {
                self.png_error(png_ptr, c!(b"sequential row overflow"));
            }
        } else if self.external.c.memory.get(png_ptr.transformed_pixel_depth()) as i32 != self.external.c.memory.get(row_info.pixel_depth()) as i32 {
            self.png_error(png_ptr, c!(b"internal sequential row size calculation error"));
        }
        if self.external.c.memory.get(png_ptr.interlaced()) as i32 != 0 && self.external.c.memory.get(png_ptr.transformations()) & 2 != 0 {
            if (self.external.c.memory.get(png_ptr.pass()) as i32) < 6 {
                self.png_do_read_interlace(row_info, self.external.c.memory.get(png_ptr.row_buf()).at(1), self.external.c.memory.get(png_ptr.pass()) as i32, self.external.c.memory.get(png_ptr.transformations()));
            }
            if !dsp_row.is_null() {
                self.png_combine_row(png_ptr, dsp_row, 1);
            }
            if !row.is_null() {
                self.png_combine_row(png_ptr, row, 0);
            }
        } else {
            if !row.is_null() {
                self.png_combine_row(png_ptr, row, -1);
            }
            if !dsp_row.is_null() {
                self.png_combine_row(png_ptr, dsp_row, -1);
            }
        }
        self.png_read_finish_row(png_ptr);
        if !self.external.c.memory.get(png_ptr.read_row_fn()).is_null() {
            self.call_13(self.external.c.memory.get(png_ptr.read_row_fn()), png_ptr, self.external.c.memory.get(png_ptr.row_number()), self.external.c.memory.get(png_ptr.pass()) as i32);
        }
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn png_read_image(&mut self, png_ptr: Ptr<PngStructDef>, image: Ptr<Ptr<u8>>) {
        let mut i: u32 = 0;
        let mut image_height: u32 = 0;
        let mut pass: i32 = 0;
        let mut j: i32 = 0;
        let mut rp: Ptr<Ptr<u8>> = Ptr::null();
        if png_ptr.is_null() {
            return;
        }
        if self.external.c.memory.get(png_ptr.flags()) & 64 == 0 {
            pass = self.png_set_interlace_handling(png_ptr);
            self.png_start_read_image(png_ptr);
        } else {
            if self.external.c.memory.get(png_ptr.interlaced()) as i32 != 0 && self.external.c.memory.get(png_ptr.transformations()) & 2 == 0 {
                self.png_warning(png_ptr, c!(b"Interlace handling should be turned on when using png_read_image"));
                self.external.c.memory.set(png_ptr.num_rows(), self.external.c.memory.get(png_ptr.height()));
            }
            pass = self.png_set_interlace_handling(png_ptr);
        }
        image_height = self.external.c.memory.get(png_ptr.height());
        j = 0;
        while j < pass {
            rp = image;
            i = 0;
            while i < image_height {
                self.png_read_row(png_ptr, self.external.c.memory.get(rp), Ptr::null());
                rp = rp.at(1);
                i = i.wrapping_add(1);
            }
            j += 1;
        }
    }

    fn png_read_destroy(&mut self, png_ptr: Ptr<PngStructDef>) {
        self.png_destroy_gamma_table(png_ptr);
        self.png_free(png_ptr, self.external.c.memory.get(png_ptr.big_row_buf()).cast::<Void>());
        self.external.c.memory.set(png_ptr.big_row_buf(), Ptr::null());
        self.png_free(png_ptr, self.external.c.memory.get(png_ptr.big_prev_row()).cast::<Void>());
        self.external.c.memory.set(png_ptr.big_prev_row(), Ptr::null());
        self.png_free(png_ptr, self.external.c.memory.get(png_ptr.read_buffer()).cast::<Void>());
        self.external.c.memory.set(png_ptr.read_buffer(), Ptr::null());
        self.png_free(png_ptr, self.external.c.memory.get(png_ptr.palette_lookup()).cast::<Void>());
        self.external.c.memory.set(png_ptr.palette_lookup(), Ptr::null());
        self.png_free(png_ptr, self.external.c.memory.get(png_ptr.quantize_index()).cast::<Void>());
        self.external.c.memory.set(png_ptr.quantize_index(), Ptr::null());
        if self.external.c.memory.get(png_ptr.free_me()) & 4096 != 0 {
            self.png_zfree(png_ptr.cast::<Void>(), self.external.c.memory.get(png_ptr.palette()).cast::<Void>());
            self.external.c.memory.set(png_ptr.palette(), Ptr::null());
        }
        self.external.c.memory.set(png_ptr.free_me(), self.external.c.memory.get(png_ptr.free_me()) & 4294963199);
        if self.external.c.memory.get(png_ptr.free_me()) & 8192 != 0 {
            self.png_free(png_ptr, self.external.c.memory.get(png_ptr.trans_alpha()).cast::<Void>());
            self.external.c.memory.set(png_ptr.trans_alpha(), Ptr::null());
        }
        self.external.c.memory.set(png_ptr.free_me(), self.external.c.memory.get(png_ptr.free_me()) & 4294959103);
        self.inflateEnd(png_ptr.zstream());
        self.png_free(png_ptr, self.external.c.memory.get(png_ptr.save_buffer()).cast::<Void>());
        self.external.c.memory.set(png_ptr.save_buffer(), Ptr::null());
        self.png_free(png_ptr, self.external.c.memory.get(png_ptr.unknown_chunk().data()).cast::<Void>());
        self.external.c.memory.set(png_ptr.unknown_chunk().data(), Ptr::null());
        self.png_free(png_ptr, self.external.c.memory.get(png_ptr.chunk_list()).cast::<Void>());
        self.external.c.memory.set(png_ptr.chunk_list(), Ptr::null());
        self.png_free(png_ptr, self.external.c.memory.get(png_ptr.riffled_palette()).cast::<Void>());
        self.external.c.memory.set(png_ptr.riffled_palette(), Ptr::null());
    }

    pub(crate) fn png_destroy_read_struct(&mut self, png_ptr_ptr: Ptr<Ptr<PngStructDef>>, info_ptr_ptr: Ptr<Ptr<PngInfoDef>>, end_info_ptr_ptr: Ptr<Ptr<PngInfoDef>>) {
        let mut png_ptr: Ptr<PngStructDef> = Ptr::null();
        if !png_ptr_ptr.is_null() {
            png_ptr = self.external.c.memory.get(png_ptr_ptr);
        }
        if png_ptr.is_null() {
            return;
        }
        self.png_destroy_info_struct(png_ptr, end_info_ptr_ptr);
        self.png_destroy_info_struct(png_ptr, info_ptr_ptr);
        self.external.c.memory.set(png_ptr_ptr, Ptr::null());
        self.png_read_destroy(png_ptr);
        self.png_destroy_png_struct(png_ptr);
    }
}
