//! From `png`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn png_sig_cmp(&mut self, sig: Ptr<u8>, start: u64, mut num_to_check: u64) -> i32 {
        let frame = self.external.c.memory.enter();
        let png_signature = self.external.c.memory.local::<u8>(8);
        self.external.c.memory.set(png_signature.at(0), 137);
        self.external.c.memory.set(png_signature.at(1), 80);
        self.external.c.memory.set(png_signature.at(2), 78);
        self.external.c.memory.set(png_signature.at(3), 71);
        self.external.c.memory.set(png_signature.at(4), 13);
        self.external.c.memory.set(png_signature.at(5), 10);
        self.external.c.memory.set(png_signature.at(6), 26);
        self.external.c.memory.set(png_signature.at(7), 10);
        if num_to_check > 8 {
            num_to_check = 8;
        } else if num_to_check < 1 {
            self.external.c.memory.leave(frame);
            return -1;
        }
        if start > 7 {
            self.external.c.memory.leave(frame);
            return -1;
        }
        if start.wrapping_add(num_to_check) > 8 {
            num_to_check = 8_u64.wrapping_sub(start);
        }
        let result = self.external.c.memory.memcmp(sig.at(start).cast::<Void>(), png_signature.at(start).cast::<Void>(), num_to_check);
        self.external.c.memory.leave(frame);
        result
    }

    pub(crate) fn png_zalloc(&mut self, png_ptr: Ptr<Void>, items: u32, size: u32) -> Ptr<Void> {
        let mut num_bytes: u64 = size as u64;
        if png_ptr.is_null() {
            return Ptr::null();
        }
        if items as u64 >= 18446744073709551615 / size as u64 {
            self.png_warning(png_ptr.cast::<PngStructDef>(), c!(b"Potential overflow in png_zalloc()"));
            return Ptr::null();
        }
        num_bytes = num_bytes.wrapping_mul(items as u64);
        self.png_malloc_warn(png_ptr.cast::<PngStructDef>(), num_bytes)
    }

    pub(crate) fn png_zfree(&mut self, png_ptr: Ptr<Void>, ptr: Ptr<Void>) {
        self.png_free(png_ptr.cast::<PngStructDef>(), ptr);
    }

    pub(crate) fn png_reset_crc(&mut self, png_ptr: Ptr<PngStructDef>) {
        let value = self.crc32(0, Ptr::null(), 0) as u32;
        self.external.c.memory.set(png_ptr.crc(), value);
    }

    pub(crate) fn png_calculate_crc(&mut self, png_ptr: Ptr<PngStructDef>, mut ptr: Ptr<u8>, mut length: u64) {
        let mut need_crc: i32 = 1;
        if 1 & self.external.c.memory.get(png_ptr.chunk_name()) >> 29 != 0 {
            if self.external.c.memory.get(png_ptr.flags()) & 768 == 768 {
                need_crc = 0;
            }
        } else if self.external.c.memory.get(png_ptr.flags()) & 2048 != 0 {
            need_crc = 0;
        }
        if need_crc != 0 && length > 0 {
            let mut crc: u64 = self.external.c.memory.get(png_ptr.crc()) as u64;
            loop {
                let mut safe_length: u32 = length as u32;
                if safe_length == 0 {
                    safe_length = 4294967295;
                }
                crc = self.crc32(crc, ptr, safe_length);
                ptr = ptr.at(safe_length);
                length = length.wrapping_sub(safe_length as u64);
                if !(length > 0) {
                    break;
                }
            }
            self.external.c.memory.set(png_ptr.crc(), crc as u32);
        }
    }

    fn png_user_version_check(&mut self, png_ptr: Ptr<PngStructDef>, user_png_ver: Ptr<i8>) -> i32 {
        let frame = self.external.c.memory.enter();
        let m = self.external.c.memory.local::<i8>(128);
        if !user_png_ver.is_null() {
            let mut i: i32 = -1;
            let mut found_dots: i32 = 0;
            loop {
                i += 1;
                if self.external.c.memory.get(user_png_ver.at(i)) as i32 != self.external.c.memory.get(c!(b"1.6.39").at(i)) as i32 {
                    self.external.c.memory.set(png_ptr.flags(), self.external.c.memory.get(png_ptr.flags()) | 131072);
                }
                if self.external.c.memory.get(user_png_ver.at(i)) as i32 == b'.' as i32 {
                    found_dots += 1;
                }
                if !(found_dots < 2 && self.external.c.memory.get(user_png_ver.at(i)) as i32 != 0 && self.external.c.memory.get(c!(b"1.6.39").at(i)) as i32 != 0) {
                    break;
                }
            }
        } else {
            self.external.c.memory.set(png_ptr.flags(), self.external.c.memory.get(png_ptr.flags()) | 131072);
        }
        if self.external.c.memory.get(png_ptr.flags()) & 131072 != 0 {
            let mut pos: u64 = 0;
            pos = self.png_safecat(m, 128, pos, c!(b"Application built with libpng-"));
            pos = self.png_safecat(m, 128, pos, user_png_ver);
            pos = self.png_safecat(m, 128, pos, c!(b" but running with "));
            pos = self.png_safecat(m, 128, pos, c!(b"1.6.39"));
            self.png_warning(png_ptr, m);
            self.external.c.memory.leave(frame);
            return 0;
        }
        self.external.c.memory.leave(frame);
        1
    }

    pub(crate) fn png_create_png_struct(&mut self, user_png_ver: Ptr<i8>, error_ptr: Ptr<Void>, error_fn: Function, warn_fn: Function, mem_ptr: Ptr<Void>, malloc_fn: Function, free_fn: Function) -> Ptr<PngStructDef> {
        let frame = self.external.c.memory.enter();
        let create_struct = self.external.c.memory.local::<PngStructDef>(1);
        let create_jmp_buf = self.external.c.memory.local::<JmpBufTag>(1);
        self.external.c.memory.memset(create_struct.cast::<Void>(), 0, 1264);
        self.external.c.memory.set(create_struct.user_width_max(), 1000000);
        self.external.c.memory.set(create_struct.user_height_max(), 1000000);
        self.external.c.memory.set(create_struct.user_chunk_cache_max(), 1000);
        self.external.c.memory.set(create_struct.user_chunk_malloc_max(), 8000000);
        self.png_set_mem_fn(create_struct, mem_ptr, malloc_fn, free_fn);
        self.png_set_error_fn(create_struct, error_ptr, error_fn, warn_fn);
        if self.external.c.memory._setjmp(create_jmp_buf) == 0 {
            self.external.c.memory.set(create_struct.jmp_buf_ptr(), create_jmp_buf.cast::<[JmpBufTag; 1]>());
            self.external.c.memory.set(create_struct.jmp_buf_size(), 0);
            self.external.c.memory.set(create_struct.longjmp_fn(), LONGJMP);
            if self.png_user_version_check(create_struct, user_png_ver) != 0 {
                let png_ptr: Ptr<PngStructDef> = self.png_malloc_warn(create_struct, 1264).cast::<PngStructDef>();
                if !png_ptr.is_null() {
                    self.external.c.memory.set(create_struct.zstream().zalloc(), PNG_ZALLOC);
                    self.external.c.memory.set(create_struct.zstream().zfree(), PNG_ZFREE);
                    self.external.c.memory.set(create_struct.zstream().opaque(), png_ptr.cast::<Void>());
                    self.external.c.memory.set(create_struct.jmp_buf_ptr(), Ptr::null());
                    self.external.c.memory.set(create_struct.jmp_buf_size(), 0);
                    self.external.c.memory.set(create_struct.longjmp_fn(), Function::NULL);
                    self.external.c.memory.copy(png_ptr, create_struct);
                    let result = png_ptr;
                    self.external.c.memory.leave(frame);
                    return result;
                }
            }
        }
        let result_2 = Ptr::null();
        self.external.c.memory.leave(frame);
        result_2
    }

    pub(crate) fn png_create_info_struct(&mut self, png_ptr: Ptr<PngStructDef>) -> Ptr<PngInfoDef> {
        let mut info_ptr: Ptr<PngInfoDef> = Ptr::null();
        if png_ptr.is_null() {
            return Ptr::null();
        }
        info_ptr = self.png_malloc_base(png_ptr, 360).cast::<PngInfoDef>();
        if !info_ptr.is_null() {
            self.external.c.memory.memset(info_ptr.cast::<Void>(), 0, 360);
        }
        info_ptr
    }

    pub(crate) fn png_destroy_info_struct(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr_ptr: Ptr<Ptr<PngInfoDef>>) {
        let mut info_ptr: Ptr<PngInfoDef> = Ptr::null();
        if png_ptr.is_null() {
            return;
        }
        if !info_ptr_ptr.is_null() {
            info_ptr = self.external.c.memory.get(info_ptr_ptr);
        }
        if !info_ptr.is_null() {
            self.external.c.memory.set(info_ptr_ptr, Ptr::null());
            self.png_free_data(png_ptr, info_ptr, 65535, -1);
            self.external.c.memory.memset(info_ptr.cast::<Void>(), 0, 360);
            self.png_free(png_ptr, info_ptr.cast::<Void>());
        }
    }

    pub(crate) fn png_free_data(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, mut mask: u32, num: i32) {
        if png_ptr.is_null() || info_ptr.is_null() {
            return;
        }
        if !self.external.c.memory.get(info_ptr.text()).is_null() && mask & 16384 & self.external.c.memory.get(info_ptr.free_me()) != 0 {
            if num != -1 {
                self.png_free(png_ptr, self.external.c.memory.get(self.external.c.memory.get(info_ptr.text()).at(num).key()).cast::<Void>());
                self.external.c.memory.set(self.external.c.memory.get(info_ptr.text()).at(num).key(), Ptr::null());
            } else {
                let mut i: i32 = 0;
                i = 0;
                while i < self.external.c.memory.get(info_ptr.num_text()) {
                    self.png_free(png_ptr, self.external.c.memory.get(self.external.c.memory.get(info_ptr.text()).at(i).key()).cast::<Void>());
                    i += 1;
                }
                self.png_free(png_ptr, self.external.c.memory.get(info_ptr.text()).cast::<Void>());
                self.external.c.memory.set(info_ptr.text(), Ptr::null());
                self.external.c.memory.set(info_ptr.num_text(), 0);
                self.external.c.memory.set(info_ptr.max_text(), 0);
            }
        }
        if mask & 8192 & self.external.c.memory.get(info_ptr.free_me()) != 0 {
            self.external.c.memory.set(info_ptr.valid(), self.external.c.memory.get(info_ptr.valid()) & 4294967279);
            self.png_free(png_ptr, self.external.c.memory.get(info_ptr.trans_alpha()).cast::<Void>());
            self.external.c.memory.set(info_ptr.trans_alpha(), Ptr::null());
            self.external.c.memory.set(info_ptr.num_trans(), 0);
        }
        if mask & 256 & self.external.c.memory.get(info_ptr.free_me()) != 0 {
            self.png_free(png_ptr, self.external.c.memory.get(info_ptr.scal_s_width()).cast::<Void>());
            self.png_free(png_ptr, self.external.c.memory.get(info_ptr.scal_s_height()).cast::<Void>());
            self.external.c.memory.set(info_ptr.scal_s_width(), Ptr::null());
            self.external.c.memory.set(info_ptr.scal_s_height(), Ptr::null());
            self.external.c.memory.set(info_ptr.valid(), self.external.c.memory.get(info_ptr.valid()) & 4294950911);
        }
        if mask & 128 & self.external.c.memory.get(info_ptr.free_me()) != 0 {
            self.png_free(png_ptr, self.external.c.memory.get(info_ptr.pcal_purpose()).cast::<Void>());
            self.png_free(png_ptr, self.external.c.memory.get(info_ptr.pcal_units()).cast::<Void>());
            self.external.c.memory.set(info_ptr.pcal_purpose(), Ptr::null());
            self.external.c.memory.set(info_ptr.pcal_units(), Ptr::null());
            if !self.external.c.memory.get(info_ptr.pcal_params()).is_null() {
                let mut i: i32 = 0;
                i = 0;
                while i < self.external.c.memory.get(info_ptr.pcal_nparams()) as i32 {
                    self.png_free(png_ptr, self.external.c.memory.get(self.external.c.memory.get(info_ptr.pcal_params()).at(i)).cast::<Void>());
                    i += 1;
                }
                self.png_free(png_ptr, self.external.c.memory.get(info_ptr.pcal_params()).cast::<Void>());
                self.external.c.memory.set(info_ptr.pcal_params(), Ptr::null());
            }
            self.external.c.memory.set(info_ptr.valid(), self.external.c.memory.get(info_ptr.valid()) & 4294966271);
        }
        if mask & 16 & self.external.c.memory.get(info_ptr.free_me()) != 0 {
            self.png_free(png_ptr, self.external.c.memory.get(info_ptr.iccp_name()).cast::<Void>());
            self.png_free(png_ptr, self.external.c.memory.get(info_ptr.iccp_profile()).cast::<Void>());
            self.external.c.memory.set(info_ptr.iccp_name(), Ptr::null());
            self.external.c.memory.set(info_ptr.iccp_profile(), Ptr::null());
            self.external.c.memory.set(info_ptr.valid(), self.external.c.memory.get(info_ptr.valid()) & 4294963199);
        }
        if !self.external.c.memory.get(info_ptr.splt_palettes()).is_null() && mask & 32 & self.external.c.memory.get(info_ptr.free_me()) != 0 {
            if num != -1 {
                self.png_free(png_ptr, self.external.c.memory.get(self.external.c.memory.get(info_ptr.splt_palettes()).at(num).name()).cast::<Void>());
                self.png_free(png_ptr, self.external.c.memory.get(self.external.c.memory.get(info_ptr.splt_palettes()).at(num).entries()).cast::<Void>());
                self.external.c.memory.set(self.external.c.memory.get(info_ptr.splt_palettes()).at(num).name(), Ptr::null());
                self.external.c.memory.set(self.external.c.memory.get(info_ptr.splt_palettes()).at(num).entries(), Ptr::null());
            } else {
                let mut i: i32 = 0;
                i = 0;
                while i < self.external.c.memory.get(info_ptr.splt_palettes_num()) {
                    self.png_free(png_ptr, self.external.c.memory.get(self.external.c.memory.get(info_ptr.splt_palettes()).at(i).name()).cast::<Void>());
                    self.png_free(png_ptr, self.external.c.memory.get(self.external.c.memory.get(info_ptr.splt_palettes()).at(i).entries()).cast::<Void>());
                    i += 1;
                }
                self.png_free(png_ptr, self.external.c.memory.get(info_ptr.splt_palettes()).cast::<Void>());
                self.external.c.memory.set(info_ptr.splt_palettes(), Ptr::null());
                self.external.c.memory.set(info_ptr.splt_palettes_num(), 0);
                self.external.c.memory.set(info_ptr.valid(), self.external.c.memory.get(info_ptr.valid()) & 4294959103);
            }
        }
        if !self.external.c.memory.get(info_ptr.unknown_chunks()).is_null() && mask & 512 & self.external.c.memory.get(info_ptr.free_me()) != 0 {
            if num != -1 {
                self.png_free(png_ptr, self.external.c.memory.get(self.external.c.memory.get(info_ptr.unknown_chunks()).at(num).data()).cast::<Void>());
                self.external.c.memory.set(self.external.c.memory.get(info_ptr.unknown_chunks()).at(num).data(), Ptr::null());
            } else {
                let mut i: i32 = 0;
                i = 0;
                while i < self.external.c.memory.get(info_ptr.unknown_chunks_num()) {
                    self.png_free(png_ptr, self.external.c.memory.get(self.external.c.memory.get(info_ptr.unknown_chunks()).at(i).data()).cast::<Void>());
                    i += 1;
                }
                self.png_free(png_ptr, self.external.c.memory.get(info_ptr.unknown_chunks()).cast::<Void>());
                self.external.c.memory.set(info_ptr.unknown_chunks(), Ptr::null());
                self.external.c.memory.set(info_ptr.unknown_chunks_num(), 0);
            }
        }
        if mask & 32768 & self.external.c.memory.get(info_ptr.free_me()) != 0 {
            if !self.external.c.memory.get(info_ptr.eXIf_buf()).is_null() {
                self.png_free(png_ptr, self.external.c.memory.get(info_ptr.eXIf_buf()).cast::<Void>());
                self.external.c.memory.set(info_ptr.eXIf_buf(), Ptr::null());
            }
            if !self.external.c.memory.get(info_ptr.exif()).is_null() {
                self.png_free(png_ptr, self.external.c.memory.get(info_ptr.exif()).cast::<Void>());
                self.external.c.memory.set(info_ptr.exif(), Ptr::null());
            }
            self.external.c.memory.set(info_ptr.valid(), self.external.c.memory.get(info_ptr.valid()) & 4294901759);
        }
        if mask & 8 & self.external.c.memory.get(info_ptr.free_me()) != 0 {
            self.png_free(png_ptr, self.external.c.memory.get(info_ptr.hist()).cast::<Void>());
            self.external.c.memory.set(info_ptr.hist(), Ptr::null());
            self.external.c.memory.set(info_ptr.valid(), self.external.c.memory.get(info_ptr.valid()) & 4294967231);
        }
        if mask & 4096 & self.external.c.memory.get(info_ptr.free_me()) != 0 {
            self.png_free(png_ptr, self.external.c.memory.get(info_ptr.palette()).cast::<Void>());
            self.external.c.memory.set(info_ptr.palette(), Ptr::null());
            self.external.c.memory.set(info_ptr.valid(), self.external.c.memory.get(info_ptr.valid()) & 4294967287);
            self.external.c.memory.set(info_ptr.num_palette(), 0);
        }
        if mask & 64 & self.external.c.memory.get(info_ptr.free_me()) != 0 {
            if !self.external.c.memory.get(info_ptr.row_pointers()).is_null() {
                let mut row: u32 = 0;
                row = 0;
                while row < self.external.c.memory.get(info_ptr.height()) {
                    self.png_free(png_ptr, self.external.c.memory.get(self.external.c.memory.get(info_ptr.row_pointers()).at(row)).cast::<Void>());
                    row = row.wrapping_add(1);
                }
                self.png_free(png_ptr, self.external.c.memory.get(info_ptr.row_pointers()).cast::<Void>());
                self.external.c.memory.set(info_ptr.row_pointers(), Ptr::null());
            }
            self.external.c.memory.set(info_ptr.valid(), self.external.c.memory.get(info_ptr.valid()) & 4294934527);
        }
        if num != -1 {
            mask &= 4294950367;
        }
        self.external.c.memory.set(info_ptr.free_me(), self.external.c.memory.get(info_ptr.free_me()) & !mask);
    }

    pub(crate) fn png_get_io_ptr(&mut self, png_ptr: Ptr<PngStructDef>) -> Ptr<Void> {
        if png_ptr.is_null() {
            return Ptr::null();
        }
        self.external.c.memory.get(png_ptr.io_ptr())
    }

    pub(crate) fn png_init_io(&mut self, png_ptr: Ptr<PngStructDef>, fp: Ptr<IoFile>) {
        if png_ptr.is_null() {
            return;
        }
        self.external.c.memory.set(png_ptr.io_ptr(), fp.cast::<Void>());
    }

    pub(crate) fn png_get_header_ver(&mut self, png_ptr: Ptr<PngStructDef>) -> Ptr<i8> {
        c!(b"1.6.39")
    }

    fn png_handle_as_unknown(&mut self, png_ptr: Ptr<PngStructDef>, chunk_name: Ptr<u8>) -> i32 {
        let mut p: Ptr<u8> = Ptr::null();
        let mut p_end: Ptr<u8> = Ptr::null();
        if png_ptr.is_null() || chunk_name.is_null() || self.external.c.memory.get(png_ptr.num_chunk_list()) == 0 {
            return 0;
        }
        p_end = self.external.c.memory.get(png_ptr.chunk_list());
        p = p_end.at(self.external.c.memory.get(png_ptr.num_chunk_list()).wrapping_mul(5));
        loop {
            p = p.at(-5);
            if self.external.c.memory.memcmp(chunk_name.cast::<Void>(), p.cast::<Void>(), 4) == 0 {
                return self.external.c.memory.get(p.at(4)) as i32;
            }
            if !(p > p_end) {
                break;
            }
        }
        0
    }

    pub(crate) fn png_chunk_unknown_handling(&mut self, png_ptr: Ptr<PngStructDef>, chunk_name: u32) -> i32 {
        let frame = self.external.c.memory.enter();
        let chunk_string = self.external.c.memory.local::<u8>(5);
        self.external.c.memory.set(chunk_string.cast::<i8>(), (chunk_name >> 24 & 255) as i8);
        self.external.c.memory.set(chunk_string.cast::<i8>().at(1), (chunk_name >> 16 & 255) as i8);
        self.external.c.memory.set(chunk_string.cast::<i8>().at(2), (chunk_name >> 8 & 255) as i8);
        self.external.c.memory.set(chunk_string.cast::<i8>().at(3), (chunk_name & 255) as i8);
        self.external.c.memory.set(chunk_string.cast::<i8>().at(4), 0);
        let result = self.png_handle_as_unknown(png_ptr, chunk_string);
        self.external.c.memory.leave(frame);
        result
    }

    pub(crate) fn png_zstream_error(&mut self, png_ptr: Ptr<PngStructDef>, ret: i32) {
        if self.external.c.memory.get(png_ptr.zstream().msg()).is_null() {
            match ret {
                1 => {
                    self.external.c.memory.set(png_ptr.zstream().msg(), c!(b"unexpected end of LZ stream"));
                }
                2 => {
                    self.external.c.memory.set(png_ptr.zstream().msg(), c!(b"missing LZ dictionary"));
                }
                -1 => {
                    self.external.c.memory.set(png_ptr.zstream().msg(), c!(b"zlib IO error"));
                }
                -2 => {
                    self.external.c.memory.set(png_ptr.zstream().msg(), c!(b"bad parameters to zlib"));
                }
                -3 => {
                    self.external.c.memory.set(png_ptr.zstream().msg(), c!(b"damaged LZ stream"));
                }
                -4 => {
                    self.external.c.memory.set(png_ptr.zstream().msg(), c!(b"insufficient memory"));
                }
                -5 => {
                    self.external.c.memory.set(png_ptr.zstream().msg(), c!(b"truncated"));
                }
                -6 => {
                    self.external.c.memory.set(png_ptr.zstream().msg(), c!(b"unsupported zlib version"));
                }
                -7 => {
                    self.external.c.memory.set(png_ptr.zstream().msg(), c!(b"unexpected zlib return"));
                }
                _ => {
                    self.external.c.memory.set(png_ptr.zstream().msg(), c!(b"unexpected zlib return code"));
                }
            }
        }
    }

    fn png_colorspace_check_gamma(&mut self, png_ptr: Ptr<PngStructDef>, colorspace: Ptr<PngColorspace>, gAMA: i32, from: i32) -> i32 {
        let frame = self.external.c.memory.enter();
        let gtest = self.external.c.memory.local::<i32>(1);
        if self.external.c.memory.get(colorspace.flags()) as i32 & 1 != 0 && (self.png_muldiv(gtest, self.external.c.memory.get(colorspace.gamma()), 100000, gAMA) == 0 || self.png_gamma_significant(self.external.c.memory.get(gtest)) != 0) {
            if self.external.c.memory.get(colorspace.flags()) as i32 & 32 != 0 || from == 2 {
                self.png_chunk_report(png_ptr, c!(b"gamma value does not match sRGB"), 2);
                let result = i32::from(from == 2);
                self.external.c.memory.leave(frame);
                return result;
            } else {
                self.png_chunk_report(png_ptr, c!(b"gamma value does not match libpng estimate"), 0);
                let result_2 = i32::from(from == 1);
                self.external.c.memory.leave(frame);
                return result_2;
            }
        }
        self.external.c.memory.leave(frame);
        1
    }

    pub(crate) fn png_colorspace_set_gamma(&mut self, png_ptr: Ptr<PngStructDef>, colorspace: Ptr<PngColorspace>, gAMA: i32) {
        let mut errmsg: Ptr<i8> = Ptr::null();
        if gAMA < 16 || gAMA > 625000000 {
            errmsg = c!(b"gamma value out of range");
        } else if self.external.c.memory.get(png_ptr.mode()) & 32768 != 0 && self.external.c.memory.get(colorspace.flags()) as i32 & 8 != 0 {
            errmsg = c!(b"duplicate");
        } else if self.external.c.memory.get(colorspace.flags()) as i32 & 32768 != 0 {
            return;
        } else {
            if self.png_colorspace_check_gamma(png_ptr, colorspace, gAMA, 1) != 0 {
                self.external.c.memory.set(colorspace.gamma(), gAMA);
                self.external.c.memory.set(colorspace.flags(), (self.external.c.memory.get(colorspace.flags()) as i32 | 9) as u16);
            }
            return;
        }
        self.external.c.memory.set(colorspace.flags(), (self.external.c.memory.get(colorspace.flags()) as i32 | 32768) as u16);
        self.png_chunk_report(png_ptr, errmsg, 1);
    }

    fn png_colorspace_sync_info(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>) {
        if self.external.c.memory.get(info_ptr.colorspace().flags()) as i32 & 32768 != 0 {
            self.external.c.memory.set(info_ptr.valid(), self.external.c.memory.get(info_ptr.valid()) & 4294961146);
            self.png_free_data(png_ptr, info_ptr, 16, -1);
        } else {
            if self.external.c.memory.get(info_ptr.colorspace().flags()) as i32 & 128 != 0 {
                self.external.c.memory.set(info_ptr.valid(), self.external.c.memory.get(info_ptr.valid()) | 2048);
            } else {
                self.external.c.memory.set(info_ptr.valid(), self.external.c.memory.get(info_ptr.valid()) & 4294965247);
            }
            if self.external.c.memory.get(info_ptr.colorspace().flags()) as i32 & 2 != 0 {
                self.external.c.memory.set(info_ptr.valid(), self.external.c.memory.get(info_ptr.valid()) | 4);
            } else {
                self.external.c.memory.set(info_ptr.valid(), self.external.c.memory.get(info_ptr.valid()) & 4294967291);
            }
            if self.external.c.memory.get(info_ptr.colorspace().flags()) as i32 & 1 != 0 {
                self.external.c.memory.set(info_ptr.valid(), self.external.c.memory.get(info_ptr.valid()) | 1);
            } else {
                self.external.c.memory.set(info_ptr.valid(), self.external.c.memory.get(info_ptr.valid()) & 4294967294);
            }
        }
    }

    pub(crate) fn png_colorspace_sync(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>) {
        if info_ptr.is_null() {
            return;
        }
        self.external.c.memory.copy(info_ptr.colorspace(), png_ptr.colorspace());
        self.png_colorspace_sync_info(png_ptr, info_ptr);
    }

    fn png_xy_from_XYZ(&mut self, xy: Ptr<PngXy>, XYZ_: Ptr<PngXyz>) -> i32 {
        let mut d: i32 = 0;
        let mut dwhite: i32 = 0;
        let mut whiteX: i32 = 0;
        let mut whiteY: i32 = 0;
        d = self.external.c.memory.get(XYZ_.red_X()) + self.external.c.memory.get(XYZ_.red_Y()) + self.external.c.memory.get(XYZ_.red_Z());
        if self.png_muldiv(xy.redx(), self.external.c.memory.get(XYZ_.red_X()), 100000, d) == 0 {
            return 1;
        }
        if self.png_muldiv(xy.redy(), self.external.c.memory.get(XYZ_.red_Y()), 100000, d) == 0 {
            return 1;
        }
        dwhite = d;
        whiteX = self.external.c.memory.get(XYZ_.red_X());
        whiteY = self.external.c.memory.get(XYZ_.red_Y());
        d = self.external.c.memory.get(XYZ_.green_X()) + self.external.c.memory.get(XYZ_.green_Y()) + self.external.c.memory.get(XYZ_.green_Z());
        if self.png_muldiv(xy.greenx(), self.external.c.memory.get(XYZ_.green_X()), 100000, d) == 0 {
            return 1;
        }
        if self.png_muldiv(xy.greeny(), self.external.c.memory.get(XYZ_.green_Y()), 100000, d) == 0 {
            return 1;
        }
        dwhite += d;
        whiteX += self.external.c.memory.get(XYZ_.green_X());
        whiteY += self.external.c.memory.get(XYZ_.green_Y());
        d = self.external.c.memory.get(XYZ_.blue_X()) + self.external.c.memory.get(XYZ_.blue_Y()) + self.external.c.memory.get(XYZ_.blue_Z());
        if self.png_muldiv(xy.bluex(), self.external.c.memory.get(XYZ_.blue_X()), 100000, d) == 0 {
            return 1;
        }
        if self.png_muldiv(xy.bluey(), self.external.c.memory.get(XYZ_.blue_Y()), 100000, d) == 0 {
            return 1;
        }
        dwhite += d;
        whiteX += self.external.c.memory.get(XYZ_.blue_X());
        whiteY += self.external.c.memory.get(XYZ_.blue_Y());
        if self.png_muldiv(xy.whitex(), whiteX, 100000, dwhite) == 0 {
            return 1;
        }
        if self.png_muldiv(xy.whitey(), whiteY, 100000, dwhite) == 0 {
            return 1;
        }
        0
    }

    fn png_XYZ_from_xy(&mut self, XYZ_: Ptr<PngXyz>, xy: Ptr<PngXy>) -> i32 {
        let frame = self.external.c.memory.enter();
        let red_inverse = self.external.c.memory.local::<i32>(1);
        let green_inverse = self.external.c.memory.local::<i32>(1);
        let left = self.external.c.memory.local::<i32>(1);
        let right = self.external.c.memory.local::<i32>(1);
        let mut blue_scale: i32 = 0;
        let mut denominator: i32 = 0;
        if self.external.c.memory.get(xy.redx()) < 0 || self.external.c.memory.get(xy.redx()) > 100000 {
            self.external.c.memory.leave(frame);
            return 1;
        }
        if self.external.c.memory.get(xy.redy()) < 0 || self.external.c.memory.get(xy.redy()) > 100000 - self.external.c.memory.get(xy.redx()) {
            self.external.c.memory.leave(frame);
            return 1;
        }
        if self.external.c.memory.get(xy.greenx()) < 0 || self.external.c.memory.get(xy.greenx()) > 100000 {
            self.external.c.memory.leave(frame);
            return 1;
        }
        if self.external.c.memory.get(xy.greeny()) < 0 || self.external.c.memory.get(xy.greeny()) > 100000 - self.external.c.memory.get(xy.greenx()) {
            self.external.c.memory.leave(frame);
            return 1;
        }
        if self.external.c.memory.get(xy.bluex()) < 0 || self.external.c.memory.get(xy.bluex()) > 100000 {
            self.external.c.memory.leave(frame);
            return 1;
        }
        if self.external.c.memory.get(xy.bluey()) < 0 || self.external.c.memory.get(xy.bluey()) > 100000 - self.external.c.memory.get(xy.bluex()) {
            self.external.c.memory.leave(frame);
            return 1;
        }
        if self.external.c.memory.get(xy.whitex()) < 0 || self.external.c.memory.get(xy.whitex()) > 100000 {
            self.external.c.memory.leave(frame);
            return 1;
        }
        if self.external.c.memory.get(xy.whitey()) < 5 || self.external.c.memory.get(xy.whitey()) > 100000 - self.external.c.memory.get(xy.whitex()) {
            self.external.c.memory.leave(frame);
            return 1;
        }
        if self.png_muldiv(left, self.external.c.memory.get(xy.greenx()) - self.external.c.memory.get(xy.bluex()), self.external.c.memory.get(xy.redy()) - self.external.c.memory.get(xy.bluey()), 7) == 0 {
            self.external.c.memory.leave(frame);
            return 2;
        }
        if self.png_muldiv(right, self.external.c.memory.get(xy.greeny()) - self.external.c.memory.get(xy.bluey()), self.external.c.memory.get(xy.redx()) - self.external.c.memory.get(xy.bluex()), 7) == 0 {
            self.external.c.memory.leave(frame);
            return 2;
        }
        denominator = self.external.c.memory.get(left) - self.external.c.memory.get(right);
        if self.png_muldiv(left, self.external.c.memory.get(xy.greenx()) - self.external.c.memory.get(xy.bluex()), self.external.c.memory.get(xy.whitey()) - self.external.c.memory.get(xy.bluey()), 7) == 0 {
            self.external.c.memory.leave(frame);
            return 2;
        }
        if self.png_muldiv(right, self.external.c.memory.get(xy.greeny()) - self.external.c.memory.get(xy.bluey()), self.external.c.memory.get(xy.whitex()) - self.external.c.memory.get(xy.bluex()), 7) == 0 {
            self.external.c.memory.leave(frame);
            return 2;
        }
        if self.png_muldiv(red_inverse, self.external.c.memory.get(xy.whitey()), denominator, self.external.c.memory.get(left) - self.external.c.memory.get(right)) == 0 || self.external.c.memory.get(red_inverse) <= self.external.c.memory.get(xy.whitey()) {
            self.external.c.memory.leave(frame);
            return 1;
        }
        if self.png_muldiv(left, self.external.c.memory.get(xy.redy()) - self.external.c.memory.get(xy.bluey()), self.external.c.memory.get(xy.whitex()) - self.external.c.memory.get(xy.bluex()), 7) == 0 {
            self.external.c.memory.leave(frame);
            return 2;
        }
        if self.png_muldiv(right, self.external.c.memory.get(xy.redx()) - self.external.c.memory.get(xy.bluex()), self.external.c.memory.get(xy.whitey()) - self.external.c.memory.get(xy.bluey()), 7) == 0 {
            self.external.c.memory.leave(frame);
            return 2;
        }
        if self.png_muldiv(green_inverse, self.external.c.memory.get(xy.whitey()), denominator, self.external.c.memory.get(left) - self.external.c.memory.get(right)) == 0 || self.external.c.memory.get(green_inverse) <= self.external.c.memory.get(xy.whitey()) {
            self.external.c.memory.leave(frame);
            return 1;
        }
        blue_scale = self.png_reciprocal(self.external.c.memory.get(xy.whitey())) - self.png_reciprocal(self.external.c.memory.get(red_inverse)) - self.png_reciprocal(self.external.c.memory.get(green_inverse));
        if blue_scale <= 0 {
            self.external.c.memory.leave(frame);
            return 1;
        }
        if self.png_muldiv(XYZ_.red_X(), self.external.c.memory.get(xy.redx()), 100000, self.external.c.memory.get(red_inverse)) == 0 {
            self.external.c.memory.leave(frame);
            return 1;
        }
        if self.png_muldiv(XYZ_.red_Y(), self.external.c.memory.get(xy.redy()), 100000, self.external.c.memory.get(red_inverse)) == 0 {
            self.external.c.memory.leave(frame);
            return 1;
        }
        if self.png_muldiv(XYZ_.red_Z(), 100000 - self.external.c.memory.get(xy.redx()) - self.external.c.memory.get(xy.redy()), 100000, self.external.c.memory.get(red_inverse)) == 0 {
            self.external.c.memory.leave(frame);
            return 1;
        }
        if self.png_muldiv(XYZ_.green_X(), self.external.c.memory.get(xy.greenx()), 100000, self.external.c.memory.get(green_inverse)) == 0 {
            self.external.c.memory.leave(frame);
            return 1;
        }
        if self.png_muldiv(XYZ_.green_Y(), self.external.c.memory.get(xy.greeny()), 100000, self.external.c.memory.get(green_inverse)) == 0 {
            self.external.c.memory.leave(frame);
            return 1;
        }
        if self.png_muldiv(XYZ_.green_Z(), 100000 - self.external.c.memory.get(xy.greenx()) - self.external.c.memory.get(xy.greeny()), 100000, self.external.c.memory.get(green_inverse)) == 0 {
            self.external.c.memory.leave(frame);
            return 1;
        }
        if self.png_muldiv(XYZ_.blue_X(), self.external.c.memory.get(xy.bluex()), blue_scale, 100000) == 0 {
            self.external.c.memory.leave(frame);
            return 1;
        }
        if self.png_muldiv(XYZ_.blue_Y(), self.external.c.memory.get(xy.bluey()), blue_scale, 100000) == 0 {
            self.external.c.memory.leave(frame);
            return 1;
        }
        if self.png_muldiv(XYZ_.blue_Z(), 100000 - self.external.c.memory.get(xy.bluex()) - self.external.c.memory.get(xy.bluey()), blue_scale, 100000) == 0 {
            self.external.c.memory.leave(frame);
            return 1;
        }
        self.external.c.memory.leave(frame);
        0
    }

    fn png_colorspace_endpoints_match(&mut self, xy1: Ptr<PngXy>, xy2: Ptr<PngXy>, delta: i32) -> i32 {
        if self.external.c.memory.get(xy1.whitex()) < self.external.c.memory.get(xy2.whitex()) - delta || self.external.c.memory.get(xy1.whitex()) > self.external.c.memory.get(xy2.whitex()) + delta || (self.external.c.memory.get(xy1.whitey()) < self.external.c.memory.get(xy2.whitey()) - delta || self.external.c.memory.get(xy1.whitey()) > self.external.c.memory.get(xy2.whitey()) + delta) || (self.external.c.memory.get(xy1.redx()) < self.external.c.memory.get(xy2.redx()) - delta || self.external.c.memory.get(xy1.redx()) > self.external.c.memory.get(xy2.redx()) + delta) || (self.external.c.memory.get(xy1.redy()) < self.external.c.memory.get(xy2.redy()) - delta || self.external.c.memory.get(xy1.redy()) > self.external.c.memory.get(xy2.redy()) + delta) || (self.external.c.memory.get(xy1.greenx()) < self.external.c.memory.get(xy2.greenx()) - delta || self.external.c.memory.get(xy1.greenx()) > self.external.c.memory.get(xy2.greenx()) + delta) || (self.external.c.memory.get(xy1.greeny()) < self.external.c.memory.get(xy2.greeny()) - delta || self.external.c.memory.get(xy1.greeny()) > self.external.c.memory.get(xy2.greeny()) + delta) || (self.external.c.memory.get(xy1.bluex()) < self.external.c.memory.get(xy2.bluex()) - delta || self.external.c.memory.get(xy1.bluex()) > self.external.c.memory.get(xy2.bluex()) + delta) || (self.external.c.memory.get(xy1.bluey()) < self.external.c.memory.get(xy2.bluey()) - delta || self.external.c.memory.get(xy1.bluey()) > self.external.c.memory.get(xy2.bluey()) + delta) {
            return 0;
        }
        1
    }

    fn png_colorspace_check_xy(&mut self, XYZ_: Ptr<PngXyz>, xy: Ptr<PngXy>) -> i32 {
        let frame = self.external.c.memory.enter();
        let xy_test = self.external.c.memory.local::<PngXy>(1);
        let mut result: i32 = 0;
        result = self.png_XYZ_from_xy(XYZ_, xy);
        if result != 0 {
            let result_2 = result;
            self.external.c.memory.leave(frame);
            return result_2;
        }
        result = self.png_xy_from_XYZ(xy_test, XYZ_);
        if result != 0 {
            let result_3 = result;
            self.external.c.memory.leave(frame);
            return result_3;
        }
        if self.png_colorspace_endpoints_match(xy, xy_test, 5) != 0 {
            self.external.c.memory.leave(frame);
            return 0;
        }
        self.external.c.memory.leave(frame);
        1
    }

    fn png_colorspace_set_xy_and_XYZ(&mut self, png_ptr: Ptr<PngStructDef>, colorspace: Ptr<PngColorspace>, xy: Ptr<PngXy>, XYZ_: Ptr<PngXyz>, preferred: i32) -> i32 {
        if self.external.c.memory.get(colorspace.flags()) as i32 & 32768 != 0 {
            return 0;
        }
        if preferred < 2 && self.external.c.memory.get(colorspace.flags()) as i32 & 2 != 0 {
            if self.png_colorspace_endpoints_match(xy, colorspace.end_points_xy(), 100) == 0 {
                self.external.c.memory.set(colorspace.flags(), (self.external.c.memory.get(colorspace.flags()) as i32 | 32768) as u16);
                self.png_benign_error(png_ptr, c!(b"inconsistent chromaticities"));
                return 0;
            }
            if preferred == 0 {
                return 1;
            }
        }
        self.external.c.memory.copy(colorspace.end_points_xy(), xy);
        self.external.c.memory.copy(colorspace.end_points_XYZ(), XYZ_);
        self.external.c.memory.set(colorspace.flags(), (self.external.c.memory.get(colorspace.flags()) as i32 | 2) as u16);
        if self.png_colorspace_endpoints_match(xy, self.external.c.sRGB_xy, 1000) != 0 {
            self.external.c.memory.set(colorspace.flags(), (self.external.c.memory.get(colorspace.flags()) as i32 | 64) as u16);
        } else {
            self.external.c.memory.set(colorspace.flags(), (self.external.c.memory.get(colorspace.flags()) as i32 & 65471) as u16);
        }
        2
    }

    pub(crate) fn png_colorspace_set_chromaticities(&mut self, png_ptr: Ptr<PngStructDef>, colorspace: Ptr<PngColorspace>, xy: Ptr<PngXy>, preferred: i32) -> i32 {
        let frame = self.external.c.memory.enter();
        let XYZ_ = self.external.c.memory.local::<PngXyz>(1);
        match self.png_colorspace_check_xy(XYZ_, xy) {
            0 => {
                let result = self.png_colorspace_set_xy_and_XYZ(png_ptr, colorspace, xy, XYZ_, preferred);
                self.external.c.memory.leave(frame);
                return result;
            }
            1 => {
                self.external.c.memory.set(colorspace.flags(), (self.external.c.memory.get(colorspace.flags()) as i32 | 32768) as u16);
                self.png_benign_error(png_ptr, c!(b"invalid chromaticities"));
            }
            _ => {
                self.external.c.memory.set(colorspace.flags(), (self.external.c.memory.get(colorspace.flags()) as i32 | 32768) as u16);
                self.png_error(png_ptr, c!(b"internal error checking chromaticities"));
            }
        }
        self.external.c.memory.leave(frame);
        0
    }

    fn png_icc_tag_char(&mut self, mut byte: u32) -> i8 {
        byte &= 255;
        if byte >= 32 && byte <= 126 {
            return byte as i8;
        } else {
            return b'?' as i8;
        }
    }

    fn png_icc_tag_name(&mut self, name: Ptr<i8>, tag: u32) {
        self.external.c.memory.set(name, b'\'' as i8);
        let value = self.png_icc_tag_char(tag >> 24);
        self.external.c.memory.set(name.at(1), value);
        let value_2 = self.png_icc_tag_char(tag >> 16);
        self.external.c.memory.set(name.at(2), value_2);
        let value_3 = self.png_icc_tag_char(tag >> 8);
        self.external.c.memory.set(name.at(3), value_3);
        let value_4 = self.png_icc_tag_char(tag);
        self.external.c.memory.set(name.at(4), value_4);
        self.external.c.memory.set(name.at(5), b'\'' as i8);
    }

    fn is_ICC_signature_char(&mut self, it: u64) -> i32 {
        i32::from(it == 32 || it >= 48 && it <= 57 || it >= 65 && it <= 90 || it >= 97 && it <= 122)
    }

    fn is_ICC_signature(&mut self, it: u64) -> i32 {
        i32::from(self.is_ICC_signature_char(it >> 24) != 0 && self.is_ICC_signature_char(it >> 16 & 255) != 0 && self.is_ICC_signature_char(it >> 8 & 255) != 0 && self.is_ICC_signature_char(it & 255) != 0)
    }

    fn png_icc_profile_error(&mut self, png_ptr: Ptr<PngStructDef>, colorspace: Ptr<PngColorspace>, name: Ptr<i8>, value: u64, reason: Ptr<i8>) -> i32 {
        let frame = self.external.c.memory.enter();
        let message = self.external.c.memory.local::<i8>(196);
        let number = self.external.c.memory.local::<i8>(24);
        let mut pos: u64 = 0;
        if !colorspace.is_null() {
            self.external.c.memory.set(colorspace.flags(), (self.external.c.memory.get(colorspace.flags()) as i32 | 32768) as u16);
        }
        pos = self.png_safecat(message, 196, 0, c!(b"profile '"));
        pos = self.png_safecat(message, pos.wrapping_add(79), pos, name);
        pos = self.png_safecat(message, 196, pos, c!(b"': "));
        if self.is_ICC_signature(value) != 0 {
            self.png_icc_tag_name(message.at(pos), value as u32);
            pos = pos.wrapping_add(6);
            let old = pos;
            pos = old.wrapping_add(1);
            self.external.c.memory.set(message.at(old), b':' as i8);
            let old_2 = pos;
            pos = old_2.wrapping_add(1);
            self.external.c.memory.set(message.at(old_2), b' ' as i8);
        } else {
            let value_2 = self.png_format_number(number, number.at(24), 3, value);
            pos = self.png_safecat(message, 196, pos, value_2);
            pos = self.png_safecat(message, 196, pos, c!(b"h: "));
        }
        pos = self.png_safecat(message, 196, pos, reason);
        self.png_chunk_report(png_ptr, message, if !colorspace.is_null() { 2 } else { 1 });
        self.external.c.memory.leave(frame);
        0
    }

    pub(crate) fn png_colorspace_set_sRGB(&mut self, png_ptr: Ptr<PngStructDef>, colorspace: Ptr<PngColorspace>, intent: i32) -> i32 {
        if self.external.c.memory.get(colorspace.flags()) as i32 & 32768 != 0 {
            return 0;
        }
        if intent < 0 || intent >= 4 {
            return self.png_icc_profile_error(png_ptr, colorspace, c!(b"sRGB"), intent as u64, c!(b"invalid sRGB rendering intent"));
        }
        if self.external.c.memory.get(colorspace.flags()) as i32 & 4 != 0 && self.external.c.memory.get(colorspace.rendering_intent()) as i32 != intent {
            return self.png_icc_profile_error(png_ptr, colorspace, c!(b"sRGB"), intent as u64, c!(b"inconsistent rendering intents"));
        }
        if self.external.c.memory.get(colorspace.flags()) as i32 & 32 != 0 {
            self.png_benign_error(png_ptr, c!(b"duplicate sRGB information ignored"));
            return 0;
        }
        if self.external.c.memory.get(colorspace.flags()) as i32 & 2 != 0 && self.png_colorspace_endpoints_match(self.external.c.sRGB_xy, colorspace.end_points_xy(), 100) == 0 {
            self.png_chunk_report(png_ptr, c!(b"cHRM chunk does not match sRGB"), 2);
        }
        self.png_colorspace_check_gamma(png_ptr, colorspace, 45455, 2);
        self.external.c.memory.set(colorspace.rendering_intent(), intent as u16);
        self.external.c.memory.set(colorspace.flags(), (self.external.c.memory.get(colorspace.flags()) as i32 | 4) as u16);
        self.external.c.memory.copy(colorspace.end_points_xy(), self.external.c.sRGB_xy);
        self.external.c.memory.copy(colorspace.end_points_XYZ(), self.external.c.png_colorspace_set_sRGB_sRGB_XYZ);
        self.external.c.memory.set(colorspace.flags(), (self.external.c.memory.get(colorspace.flags()) as i32 | 66) as u16);
        self.external.c.memory.set(colorspace.gamma(), 45455);
        self.external.c.memory.set(colorspace.flags(), (self.external.c.memory.get(colorspace.flags()) as i32 | 1) as u16);
        self.external.c.memory.set(colorspace.flags(), (self.external.c.memory.get(colorspace.flags()) as i32 | 160) as u16);
        1
    }

    fn icc_check_length(&mut self, png_ptr: Ptr<PngStructDef>, colorspace: Ptr<PngColorspace>, name: Ptr<i8>, profile_length: u32) -> i32 {
        if profile_length < 132 {
            return self.png_icc_profile_error(png_ptr, colorspace, name, profile_length as u64, c!(b"too short"));
        }
        1
    }

    pub(crate) fn png_icc_check_length(&mut self, png_ptr: Ptr<PngStructDef>, colorspace: Ptr<PngColorspace>, name: Ptr<i8>, profile_length: u32) -> i32 {
        if self.icc_check_length(png_ptr, colorspace, name, profile_length) == 0 {
            return 0;
        } else if self.external.c.memory.get(png_ptr.user_chunk_malloc_max()) > 0 && self.external.c.memory.get(png_ptr.user_chunk_malloc_max()) < profile_length as u64 {
            return self.png_icc_profile_error(png_ptr, colorspace, name, profile_length as u64, c!(b"exceeds application limits"));
        }
        1
    }

    pub(crate) fn png_icc_check_header(&mut self, png_ptr: Ptr<PngStructDef>, colorspace: Ptr<PngColorspace>, name: Ptr<i8>, profile_length: u32, profile: Ptr<u8>, color_type: i32) -> i32 {
        let mut temp: u32 = 0;
        temp = ((self.external.c.memory.get(profile) as u32) << 24).wrapping_add((self.external.c.memory.get(profile.at(1)) as u32) << 16).wrapping_add((self.external.c.memory.get(profile.at(2)) as u32) << 8).wrapping_add(self.external.c.memory.get(profile.at(3)) as u32);
        if temp != profile_length {
            return self.png_icc_profile_error(png_ptr, colorspace, name, temp as u64, c!(b"length does not match profile"));
        }
        temp = self.external.c.memory.get(profile.at(8)) as u32;
        if temp > 3 && profile_length & 3 != 0 {
            return self.png_icc_profile_error(png_ptr, colorspace, name, profile_length as u64, c!(b"invalid length"));
        }
        temp = ((self.external.c.memory.get(profile.at(128)) as u32) << 24).wrapping_add((self.external.c.memory.get(profile.at(128).at(1)) as u32) << 16).wrapping_add((self.external.c.memory.get(profile.at(128).at(2)) as u32) << 8).wrapping_add(self.external.c.memory.get(profile.at(128).at(3)) as u32);
        if temp > 357913930 || profile_length < 132_u32.wrapping_add(12_u32.wrapping_mul(temp)) {
            return self.png_icc_profile_error(png_ptr, colorspace, name, temp as u64, c!(b"tag count too large"));
        }
        temp = ((self.external.c.memory.get(profile.at(64)) as u32) << 24).wrapping_add((self.external.c.memory.get(profile.at(64).at(1)) as u32) << 16).wrapping_add((self.external.c.memory.get(profile.at(64).at(2)) as u32) << 8).wrapping_add(self.external.c.memory.get(profile.at(64).at(3)) as u32);
        if temp >= 65535 {
            return self.png_icc_profile_error(png_ptr, colorspace, name, temp as u64, c!(b"invalid rendering intent"));
        }
        if temp >= 4 {
            self.png_icc_profile_error(png_ptr, Ptr::null(), name, temp as u64, c!(b"intent outside defined range"));
        }
        temp = ((self.external.c.memory.get(profile.at(36)) as u32) << 24).wrapping_add((self.external.c.memory.get(profile.at(36).at(1)) as u32) << 16).wrapping_add((self.external.c.memory.get(profile.at(36).at(2)) as u32) << 8).wrapping_add(self.external.c.memory.get(profile.at(36).at(3)) as u32);
        if temp != 1633907568 {
            return self.png_icc_profile_error(png_ptr, colorspace, name, temp as u64, c!(b"invalid signature"));
        }
        if self.external.c.memory.memcmp(profile.at(68).cast::<Void>(), self.external.c.D50_nCIEXYZ.cast::<Void>(), 12) != 0 {
            self.png_icc_profile_error(png_ptr, Ptr::null(), name, 0, c!(b"PCS illuminant is not D50"));
        }
        temp = ((self.external.c.memory.get(profile.at(16)) as u32) << 24).wrapping_add((self.external.c.memory.get(profile.at(16).at(1)) as u32) << 16).wrapping_add((self.external.c.memory.get(profile.at(16).at(2)) as u32) << 8).wrapping_add(self.external.c.memory.get(profile.at(16).at(3)) as u32);
        match temp {
            1380401696 => {
                if color_type & 2 == 0 {
                    return self.png_icc_profile_error(png_ptr, colorspace, name, temp as u64, c!(b"RGB color space not permitted on grayscale PNG"));
                }
            }
            1196573017 => {
                if color_type & 2 != 0 {
                    return self.png_icc_profile_error(png_ptr, colorspace, name, temp as u64, c!(b"Gray color space not permitted on RGB PNG"));
                }
            }
            _ => {
                return self.png_icc_profile_error(png_ptr, colorspace, name, temp as u64, c!(b"invalid ICC profile color space"));
            }
        }
        temp = ((self.external.c.memory.get(profile.at(12)) as u32) << 24).wrapping_add((self.external.c.memory.get(profile.at(12).at(1)) as u32) << 16).wrapping_add((self.external.c.memory.get(profile.at(12).at(2)) as u32) << 8).wrapping_add(self.external.c.memory.get(profile.at(12).at(3)) as u32);
        match temp {
            1935896178 | 1835955314 | 1886549106 | 1936744803 => {

            }
            1633842036 => {
                return self.png_icc_profile_error(png_ptr, colorspace, name, temp as u64, c!(b"invalid embedded Abstract ICC profile"));
            }
            1818848875 => {
                return self.png_icc_profile_error(png_ptr, colorspace, name, temp as u64, c!(b"unexpected DeviceLink ICC profile class"));
            }
            1852662636 => {
                self.png_icc_profile_error(png_ptr, Ptr::null(), name, temp as u64, c!(b"unexpected NamedColor ICC profile class"));
            }
            _ => {
                self.png_icc_profile_error(png_ptr, Ptr::null(), name, temp as u64, c!(b"unrecognized ICC profile class"));
            }
        }
        temp = ((self.external.c.memory.get(profile.at(20)) as u32) << 24).wrapping_add((self.external.c.memory.get(profile.at(20).at(1)) as u32) << 16).wrapping_add((self.external.c.memory.get(profile.at(20).at(2)) as u32) << 8).wrapping_add(self.external.c.memory.get(profile.at(20).at(3)) as u32);
        match temp {
            1482250784 | 1281450528 => {

            }
            _ => {
                return self.png_icc_profile_error(png_ptr, colorspace, name, temp as u64, c!(b"unexpected ICC PCS encoding"));
            }
        }
        1
    }

    pub(crate) fn png_icc_check_tag_table(&mut self, png_ptr: Ptr<PngStructDef>, colorspace: Ptr<PngColorspace>, name: Ptr<i8>, profile_length: u32, profile: Ptr<u8>) -> i32 {
        let tag_count: u32 = ((self.external.c.memory.get(profile.at(128)) as u32) << 24).wrapping_add((self.external.c.memory.get(profile.at(128).at(1)) as u32) << 16).wrapping_add((self.external.c.memory.get(profile.at(128).at(2)) as u32) << 8).wrapping_add(self.external.c.memory.get(profile.at(128).at(3)) as u32);
        let mut itag: u32 = 0;
        let mut tag: Ptr<u8> = profile.at(132);
        itag = 0;
        while itag < tag_count {
            let tag_id: u32 = ((self.external.c.memory.get(tag.at(0)) as u32) << 24).wrapping_add((self.external.c.memory.get(tag.at(0).at(1)) as u32) << 16).wrapping_add((self.external.c.memory.get(tag.at(0).at(2)) as u32) << 8).wrapping_add(self.external.c.memory.get(tag.at(0).at(3)) as u32);
            let tag_start: u32 = ((self.external.c.memory.get(tag.at(4)) as u32) << 24).wrapping_add((self.external.c.memory.get(tag.at(4).at(1)) as u32) << 16).wrapping_add((self.external.c.memory.get(tag.at(4).at(2)) as u32) << 8).wrapping_add(self.external.c.memory.get(tag.at(4).at(3)) as u32);
            let tag_length: u32 = ((self.external.c.memory.get(tag.at(8)) as u32) << 24).wrapping_add((self.external.c.memory.get(tag.at(8).at(1)) as u32) << 16).wrapping_add((self.external.c.memory.get(tag.at(8).at(2)) as u32) << 8).wrapping_add(self.external.c.memory.get(tag.at(8).at(3)) as u32);
            if tag_start > profile_length || tag_length > profile_length.wrapping_sub(tag_start) {
                return self.png_icc_profile_error(png_ptr, colorspace, name, tag_id as u64, c!(b"ICC profile tag outside profile"));
            }
            if tag_start & 3 != 0 {
                self.png_icc_profile_error(png_ptr, Ptr::null(), name, tag_id as u64, c!(b"ICC profile tag start not a multiple of 4"));
            }
            itag = itag.wrapping_add(1);
            tag = tag.at(12);
        }
        1
    }

    fn png_compare_ICC_profile_with_sRGB(&mut self, png_ptr: Ptr<PngStructDef>, profile: Ptr<u8>, mut adler: u64) -> i32 {
        let mut length: u32 = 0;
        let mut intent: u32 = 65536;
        let mut crc: u64 = 0;
        let mut i: u32 = 0;
        if self.external.c.memory.get(png_ptr.options()) >> 4 & 3 == 3 {
            return 0;
        }
        i = 0;
        'repeat: while (i as u64) < 7 {
            if ((self.external.c.memory.get(profile.at(84)) as u32) << 24).wrapping_add((self.external.c.memory.get(profile.at(84).at(1)) as u32) << 16).wrapping_add((self.external.c.memory.get(profile.at(84).at(2)) as u32) << 8).wrapping_add(self.external.c.memory.get(profile.at(84).at(3)) as u32) == self.external.c.memory.get(self.external.c.png_sRGB_checks.at(i).md5()) && ((self.external.c.memory.get(profile.at(88)) as u32) << 24).wrapping_add((self.external.c.memory.get(profile.at(88).at(1)) as u32) << 16).wrapping_add((self.external.c.memory.get(profile.at(88).at(2)) as u32) << 8).wrapping_add(self.external.c.memory.get(profile.at(88).at(3)) as u32) == self.external.c.memory.get(self.external.c.png_sRGB_checks.at(i).md5().at(1)) && ((self.external.c.memory.get(profile.at(92)) as u32) << 24).wrapping_add((self.external.c.memory.get(profile.at(92).at(1)) as u32) << 16).wrapping_add((self.external.c.memory.get(profile.at(92).at(2)) as u32) << 8).wrapping_add(self.external.c.memory.get(profile.at(92).at(3)) as u32) == self.external.c.memory.get(self.external.c.png_sRGB_checks.at(i).md5().at(2)) && ((self.external.c.memory.get(profile.at(96)) as u32) << 24).wrapping_add((self.external.c.memory.get(profile.at(96).at(1)) as u32) << 16).wrapping_add((self.external.c.memory.get(profile.at(96).at(2)) as u32) << 8).wrapping_add(self.external.c.memory.get(profile.at(96).at(3)) as u32) == self.external.c.memory.get(self.external.c.png_sRGB_checks.at(i).md5().at(3)) {
                if length == 0 {
                    length = ((self.external.c.memory.get(profile) as u32) << 24).wrapping_add((self.external.c.memory.get(profile.at(1)) as u32) << 16).wrapping_add((self.external.c.memory.get(profile.at(2)) as u32) << 8).wrapping_add(self.external.c.memory.get(profile.at(3)) as u32);
                    intent = ((self.external.c.memory.get(profile.at(64)) as u32) << 24).wrapping_add((self.external.c.memory.get(profile.at(64).at(1)) as u32) << 16).wrapping_add((self.external.c.memory.get(profile.at(64).at(2)) as u32) << 8).wrapping_add(self.external.c.memory.get(profile.at(64).at(3)) as u32);
                }
                if length == self.external.c.memory.get(self.external.c.png_sRGB_checks.at(i).length()) && intent == self.external.c.memory.get(self.external.c.png_sRGB_checks.at(i).intent()) as u32 {
                    if adler == 0 {
                        adler = self.adler32(0, Ptr::null(), 0);
                        adler = self.adler32(adler, profile, length);
                    }
                    if adler == self.external.c.memory.get(self.external.c.png_sRGB_checks.at(i).adler()) as u64 {
                        if crc == 0 {
                            crc = self.crc32(0, Ptr::null(), 0);
                            crc = self.crc32(crc, profile, length);
                        }
                        if crc == self.external.c.memory.get(self.external.c.png_sRGB_checks.at(i).crc()) as u64 {
                            if self.external.c.memory.get(self.external.c.png_sRGB_checks.at(i).is_broken()) as i32 != 0 {
                                self.png_chunk_report(png_ptr, c!(b"known incorrect sRGB profile"), 2);
                            } else if self.external.c.memory.get(self.external.c.png_sRGB_checks.at(i).have_md5()) as i32 == 0 {
                                self.png_chunk_report(png_ptr, c!(b"out-of-date sRGB profile with no signature"), 0);
                            }
                            return 1 + self.external.c.memory.get(self.external.c.png_sRGB_checks.at(i).is_broken()) as i32;
                        }
                    }
                    self.png_chunk_report(png_ptr, c!(b"Not recognizing known sRGB profile that has been edited"), 0);
                    break 'repeat;
                }
            }
            i = i.wrapping_add(1);
        }
        0
    }

    pub(crate) fn png_icc_set_sRGB(&mut self, png_ptr: Ptr<PngStructDef>, colorspace: Ptr<PngColorspace>, profile: Ptr<u8>, adler: u64) {
        if self.png_compare_ICC_profile_with_sRGB(png_ptr, profile, adler) != 0 {
            self.png_colorspace_set_sRGB(png_ptr, colorspace, ((self.external.c.memory.get(profile.at(64)) as u32) << 24).wrapping_add((self.external.c.memory.get(profile.at(64).at(1)) as u32) << 16).wrapping_add((self.external.c.memory.get(profile.at(64).at(2)) as u32) << 8).wrapping_add(self.external.c.memory.get(profile.at(64).at(3)) as u32) as i32);
        }
    }

    pub(crate) fn png_colorspace_set_rgb_coefficients(&mut self, png_ptr: Ptr<PngStructDef>) {
        let frame = self.external.c.memory.enter();
        let r = self.external.c.memory.local::<i32>(1);
        let g = self.external.c.memory.local::<i32>(1);
        let b = self.external.c.memory.local::<i32>(1);
        if self.external.c.memory.get(png_ptr.rgb_to_gray_coefficients_set()) as i32 == 0 && self.external.c.memory.get(png_ptr.colorspace().flags()) as i32 & 2 != 0 {
            self.external.c.memory.set(r, self.external.c.memory.get(png_ptr.colorspace().end_points_XYZ().red_Y()));
            self.external.c.memory.set(g, self.external.c.memory.get(png_ptr.colorspace().end_points_XYZ().green_Y()));
            self.external.c.memory.set(b, self.external.c.memory.get(png_ptr.colorspace().end_points_XYZ().blue_Y()));
            let total: i32 = self.external.c.memory.get(r) + self.external.c.memory.get(g) + self.external.c.memory.get(b);
            if total > 0 && self.external.c.memory.get(r) >= 0 && self.png_muldiv(r, self.external.c.memory.get(r), 32768, total) != 0 && self.external.c.memory.get(r) >= 0 && self.external.c.memory.get(r) <= 32768 && self.external.c.memory.get(g) >= 0 && self.png_muldiv(g, self.external.c.memory.get(g), 32768, total) != 0 && self.external.c.memory.get(g) >= 0 && self.external.c.memory.get(g) <= 32768 && self.external.c.memory.get(b) >= 0 && self.png_muldiv(b, self.external.c.memory.get(b), 32768, total) != 0 && self.external.c.memory.get(b) >= 0 && self.external.c.memory.get(b) <= 32768 && self.external.c.memory.get(r) + self.external.c.memory.get(g) + self.external.c.memory.get(b) <= 32769 {
                let mut add: i32 = 0;
                if self.external.c.memory.get(r) + self.external.c.memory.get(g) + self.external.c.memory.get(b) > 32768 {
                    add = -1;
                } else if self.external.c.memory.get(r) + self.external.c.memory.get(g) + self.external.c.memory.get(b) < 32768 {
                    add = 1;
                }
                if add != 0 {
                    if self.external.c.memory.get(g) >= self.external.c.memory.get(r) && self.external.c.memory.get(g) >= self.external.c.memory.get(b) {
                        self.external.c.memory.set(g, self.external.c.memory.get(g) + add);
                    } else if self.external.c.memory.get(r) >= self.external.c.memory.get(g) && self.external.c.memory.get(r) >= self.external.c.memory.get(b) {
                        self.external.c.memory.set(r, self.external.c.memory.get(r) + add);
                    } else {
                        self.external.c.memory.set(b, self.external.c.memory.get(b) + add);
                    }
                }
                if self.external.c.memory.get(r) + self.external.c.memory.get(g) + self.external.c.memory.get(b) != 32768 {
                    self.png_error(png_ptr, c!(b"internal error handling cHRM coefficients"));
                } else {
                    self.external.c.memory.set(png_ptr.rgb_to_gray_red_coeff(), self.external.c.memory.get(r) as u16);
                    self.external.c.memory.set(png_ptr.rgb_to_gray_green_coeff(), self.external.c.memory.get(g) as u16);
                }
            } else {
                self.png_error(png_ptr, c!(b"internal error handling cHRM->XYZ"));
            }
        }
        self.external.c.memory.leave(frame);
    }

    fn png_gt(&mut self, a: u64, b: u64) -> i32 {
        i32::from(a > b)
    }

    pub(crate) fn png_check_IHDR(&mut self, png_ptr: Ptr<PngStructDef>, width: u32, height: u32, bit_depth: i32, color_type: i32, interlace_type: i32, compression_type: i32, filter_type: i32) {
        let mut error: i32 = 0;
        if width == 0 {
            self.png_warning(png_ptr, c!(b"Image width is zero in IHDR"));
            error = 1;
        }
        if width > 2147483647 {
            self.png_warning(png_ptr, c!(b"Invalid image width in IHDR"));
            error = 1;
        }
        if self.png_gt((width.wrapping_add(7) & 4294967288) as u64, 2305843009213693944) != 0 {
            self.png_warning(png_ptr, c!(b"Image width is too large for this architecture"));
            error = 1;
        }
        if width > self.external.c.memory.get(png_ptr.user_width_max()) {
            self.png_warning(png_ptr, c!(b"Image width exceeds user limit in IHDR"));
            error = 1;
        }
        if height == 0 {
            self.png_warning(png_ptr, c!(b"Image height is zero in IHDR"));
            error = 1;
        }
        if height > 2147483647 {
            self.png_warning(png_ptr, c!(b"Invalid image height in IHDR"));
            error = 1;
        }
        if height > self.external.c.memory.get(png_ptr.user_height_max()) {
            self.png_warning(png_ptr, c!(b"Image height exceeds user limit in IHDR"));
            error = 1;
        }
        if bit_depth != 1 && bit_depth != 2 && bit_depth != 4 && bit_depth != 8 && bit_depth != 16 {
            self.png_warning(png_ptr, c!(b"Invalid bit depth in IHDR"));
            error = 1;
        }
        if color_type < 0 || color_type == 1 || color_type == 5 || color_type > 6 {
            self.png_warning(png_ptr, c!(b"Invalid color type in IHDR"));
            error = 1;
        }
        if color_type == 3 && bit_depth > 8 || (color_type == 2 || color_type == 4 || color_type == 6) && bit_depth < 8 {
            self.png_warning(png_ptr, c!(b"Invalid color type/bit depth combination in IHDR"));
            error = 1;
        }
        if interlace_type >= 2 {
            self.png_warning(png_ptr, c!(b"Unknown interlace method in IHDR"));
            error = 1;
        }
        if compression_type != 0 {
            self.png_warning(png_ptr, c!(b"Unknown compression method in IHDR"));
            error = 1;
        }
        if self.external.c.memory.get(png_ptr.mode()) & 4096 != 0 && self.external.c.memory.get(png_ptr.mng_features_permitted()) != 0 {
            self.png_warning(png_ptr, c!(b"MNG features are not allowed in a PNG datastream"));
        }
        if filter_type != 0 {
            if !(self.external.c.memory.get(png_ptr.mng_features_permitted()) & 4 != 0 && filter_type == 64 && self.external.c.memory.get(png_ptr.mode()) & 4096 == 0 && (color_type == 2 || color_type == 6)) {
                self.png_warning(png_ptr, c!(b"Unknown filter method in IHDR"));
                error = 1;
            }
            if self.external.c.memory.get(png_ptr.mode()) & 4096 != 0 {
                self.png_warning(png_ptr, c!(b"Invalid filter method in IHDR"));
                error = 1;
            }
        }
        if error == 1 {
            self.png_error(png_ptr, c!(b"Invalid IHDR data"));
        }
    }

    pub(crate) fn png_check_fp_number(&mut self, string: Ptr<i8>, size: u64, statep: Ptr<i32>, whereami: Ptr<u64>) -> i32 {
        let mut state: i32 = 0;
        let mut i: u64 = 0;
        let mut type_: i32 = 0;
        state = self.external.c.memory.get(statep);
        i = self.external.c.memory.get(whereami);
        'png_fp_end: {
            while i < size {
                match self.external.c.memory.get(string.at(i)) as u8 {
                    b'+' => {
                        type_ = 4;
                    }
                    b'-' => {
                        type_ = 132;
                    }
                    b'.' => {
                        type_ = 16;
                    }
                    b'0' => {
                        type_ = 8;
                    }
                    b'1' | b'2' | b'3' | b'4' | b'5' | b'6' | b'7' | b'8' | b'9' => {
                        type_ = 264;
                    }
                    b'E' | b'e' => {
                        type_ = 32;
                    }
                    _ => {
                        break 'png_fp_end;
                    }
                }
                match (state & 3) + (type_ & 60) {
                    4 => {
                        if state & 60 != 0 {
                            break 'png_fp_end;
                        }
                        state |= type_;
                    }
                    16 => {
                        if state & 16 != 0 {
                            break 'png_fp_end;
                        } else if state & 8 != 0 {
                            state |= type_;
                        } else {
                            state = 1 | type_ | state & 448;
                        }
                    }
                    8 => {
                        if state & 16 != 0 {
                            state = 17 | state & 448;
                        }
                        state |= type_ | 64;
                    }
                    32 => {
                        if state & 8 == 0 {
                            break 'png_fp_end;
                        }
                        state = 2 | state & 448;
                    }
                    9 => {
                        state |= type_ | 64;
                    }
                    33 => {
                        if state & 8 == 0 {
                            break 'png_fp_end;
                        }
                        state = 2 | state & 448;
                    }
                    6 => {
                        if state & 60 != 0 {
                            break 'png_fp_end;
                        }
                        state |= 4;
                    }
                    10 => {
                        state |= 72;
                    }
                    _ => {
                        break 'png_fp_end;
                    }
                }
                i = i.wrapping_add(1);
            }
        }
        self.external.c.memory.set(statep, state);
        self.external.c.memory.set(whereami, i);
        i32::from(state & 8 != 0)
    }

    pub(crate) fn png_check_fp_string(&mut self, string: Ptr<i8>, size: u64) -> i32 {
        let frame = self.external.c.memory.enter();
        let state = self.external.c.memory.local::<i32>(1);
        let char_index = self.external.c.memory.local::<u64>(1);
        self.external.c.memory.set(state, 0);
        self.external.c.memory.set(char_index, 0);
        if self.png_check_fp_number(string, size, state, char_index) != 0 && (self.external.c.memory.get(char_index) == size || self.external.c.memory.get(string.at(self.external.c.memory.get(char_index))) as i32 == 0) {
            let result = self.external.c.memory.get(state);
            self.external.c.memory.leave(frame);
            return result;
        }
        self.external.c.memory.leave(frame);
        0
    }

    pub(crate) fn png_muldiv(&mut self, res: Ptr<i32>, a: i32, times: i32, divisor: i32) -> i32 {
        if divisor != 0 {
            if a == 0 || times == 0 {
                self.external.c.memory.set(res, 0);
                return 1;
            } else {
                let mut r: f64 = a as f64;
                r *= times as f64;
                r /= divisor as f64;
                r = (r + 0.5).floor();
                if r <= 2147483647.0 && r >= -2147483648.0 {
                    self.external.c.memory.set(res, r as i32);
                    return 1;
                }
            }
        }
        0
    }

    pub(crate) fn png_reciprocal(&mut self, a: i32) -> i32 {
        let r: f64 = (1.0E+10 / a as f64 + 0.5).floor();
        if r <= 2147483647.0 && r >= -2147483648.0 {
            return r as i32;
        }
        0
    }

    pub(crate) fn png_gamma_significant(&mut self, gamma_val: i32) -> i32 {
        i32::from(gamma_val < 95000 || gamma_val > 105000)
    }

    fn png_product2(&mut self, a: i32, b: i32) -> i32 {
        let mut r: f64 = a as f64 * 1.0000000000000001E-5;
        r *= b as f64;
        r = (r + 0.5).floor();
        if r <= 2147483647.0 && r >= -2147483648.0 {
            return r as i32;
        }
        0
    }

    pub(crate) fn png_reciprocal2(&mut self, a: i32, b: i32) -> i32 {
        if a != 0 && b != 0 {
            let mut r: f64 = 1.0E+15 / a as f64;
            r /= b as f64;
            r = (r + 0.5).floor();
            if r <= 2147483647.0 && r >= -2147483648.0 {
                return r as i32;
            }
        }
        0
    }

    pub(crate) fn png_gamma_8bit_correct(&mut self, value: u32, gamma_val: i32) -> u8 {
        if value > 0 && value < 255 {
            let r: f64 = (255.0 * (value as i32 as f64 / 255.0).powf(gamma_val as f64 * 1.0000000000000001E-5) + 0.5).floor();
            return r as u8;
        }
        (value & 255) as u8
    }

    fn png_gamma_16bit_correct(&mut self, value: u32, gamma_val: i32) -> u16 {
        if value > 0 && value < 65535 {
            let r: f64 = (65535.0 * (value as i32 as f64 / 65535.0).powf(gamma_val as f64 * 1.0000000000000001E-5) + 0.5).floor();
            return r as u16;
        }
        value as u16
    }

    pub(crate) fn png_gamma_correct(&mut self, png_ptr: Ptr<PngStructDef>, value: u32, gamma_val: i32) -> u16 {
        if self.external.c.memory.get(png_ptr.bit_depth()) as i32 == 8 {
            return self.png_gamma_8bit_correct(value, gamma_val) as u16;
        } else {
            return self.png_gamma_16bit_correct(value, gamma_val);
        }
    }

    fn png_build_16bit_table(&mut self, png_ptr: Ptr<PngStructDef>, ptable: Ptr<Ptr<Ptr<u16>>>, shift: u32, gamma_val: i32) {
        let num: u32 = 1_u32 << 8_u32.wrapping_sub(shift);
        let fmax: f64 = 1.0 / ((1_i32 << 16_u32.wrapping_sub(shift)) - 1) as f64;
        let max: u32 = (1_u32 << 16_u32.wrapping_sub(shift)).wrapping_sub(1);
        let max_by_2: u32 = 1_u32 << 15_u32.wrapping_sub(shift);
        let mut i: u32 = 0;
        let value = self.png_calloc(png_ptr, (num as u64).wrapping_mul(8)).cast::<Ptr<u16>>();
        self.external.c.memory.set(ptable, value);
        let table: Ptr<Ptr<u16>> = value;
        i = 0;
        while i < num {
            let value_2 = self.png_malloc(png_ptr, 512).cast::<u16>();
            self.external.c.memory.set(table.at(i), value_2);
            let sub_table: Ptr<u16> = value_2;
            if self.png_gamma_significant(gamma_val) != 0 {
                let mut j: u32 = 0;
                j = 0;
                while j < 256 {
                    let ig: u32 = (j << 8_u32.wrapping_sub(shift)).wrapping_add(i);
                    let d: f64 = (65535.0 * (ig as f64 * fmax).powf(gamma_val as f64 * 1.0000000000000001E-5) + 0.5).floor();
                    self.external.c.memory.set(sub_table.at(j), d as u16);
                    j = j.wrapping_add(1);
                }
            } else {
                let mut j: u32 = 0;
                j = 0;
                while j < 256 {
                    let mut ig: u32 = (j << 8_u32.wrapping_sub(shift)).wrapping_add(i);
                    if shift != 0 {
                        ig = ig.wrapping_mul(65535).wrapping_add(max_by_2) / max;
                    }
                    self.external.c.memory.set(sub_table.at(j), ig as u16);
                    j = j.wrapping_add(1);
                }
            }
            i = i.wrapping_add(1);
        }
    }

    fn png_build_16to8_table(&mut self, png_ptr: Ptr<PngStructDef>, ptable: Ptr<Ptr<Ptr<u16>>>, shift: u32, gamma_val: i32) {
        let num: u32 = 1_u32 << 8_u32.wrapping_sub(shift);
        let max: u32 = (1_u32 << 16_u32.wrapping_sub(shift)).wrapping_sub(1);
        let mut i: u32 = 0;
        let mut last: u32 = 0;
        let value = self.png_calloc(png_ptr, (num as u64).wrapping_mul(8)).cast::<Ptr<u16>>();
        self.external.c.memory.set(ptable, value);
        let table: Ptr<Ptr<u16>> = value;
        i = 0;
        while i < num {
            let value_2 = self.png_malloc(png_ptr, 512).cast::<u16>();
            self.external.c.memory.set(table.at(i), value_2);
            i = i.wrapping_add(1);
        }
        last = 0;
        i = 0;
        while i < 255 {
            let out: u16 = i.wrapping_mul(257) as u16;
            let mut bound: u32 = self.png_gamma_16bit_correct((out as u32).wrapping_add(128), gamma_val) as u32;
            bound = (bound.wrapping_mul(max).wrapping_add(32768) / 65535).wrapping_add(1);
            while last < bound {
                self.external.c.memory.set(self.external.c.memory.get(table.at(last & 255_u32 >> shift)).at(last >> 8_u32.wrapping_sub(shift)), out);
                last = last.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        while last < num << 8 {
            self.external.c.memory.set(self.external.c.memory.get(table.at(last & (255_i32 >> shift) as u32)).at(last >> 8_u32.wrapping_sub(shift)), 65535);
            last = last.wrapping_add(1);
        }
    }

    fn png_build_8bit_table(&mut self, png_ptr: Ptr<PngStructDef>, ptable: Ptr<Ptr<u8>>, gamma_val: i32) {
        let mut i: u32 = 0;
        let value = self.png_malloc(png_ptr, 256).cast::<u8>();
        self.external.c.memory.set(ptable, value);
        let table: Ptr<u8> = value;
        if self.png_gamma_significant(gamma_val) != 0 {
            i = 0;
            while i < 256 {
                let value_2 = self.png_gamma_8bit_correct(i, gamma_val);
                self.external.c.memory.set(table.at(i), value_2);
                i = i.wrapping_add(1);
            }
        } else {
            i = 0;
            while i < 256 {
                self.external.c.memory.set(table.at(i), (i & 255) as u8);
                i = i.wrapping_add(1);
            }
        }
    }

    pub(crate) fn png_destroy_gamma_table(&mut self, png_ptr: Ptr<PngStructDef>) {
        self.png_free(png_ptr, self.external.c.memory.get(png_ptr.gamma_table()).cast::<Void>());
        self.external.c.memory.set(png_ptr.gamma_table(), Ptr::null());
        if !self.external.c.memory.get(png_ptr.gamma_16_table()).is_null() {
            let mut i: i32 = 0;
            let istop: i32 = 1_i32 << 8 - self.external.c.memory.get(png_ptr.gamma_shift());
            i = 0;
            while i < istop {
                self.png_free(png_ptr, self.external.c.memory.get(self.external.c.memory.get(png_ptr.gamma_16_table()).at(i)).cast::<Void>());
                i += 1;
            }
            self.png_free(png_ptr, self.external.c.memory.get(png_ptr.gamma_16_table()).cast::<Void>());
            self.external.c.memory.set(png_ptr.gamma_16_table(), Ptr::null());
        }
        self.png_free(png_ptr, self.external.c.memory.get(png_ptr.gamma_from_1()).cast::<Void>());
        self.external.c.memory.set(png_ptr.gamma_from_1(), Ptr::null());
        self.png_free(png_ptr, self.external.c.memory.get(png_ptr.gamma_to_1()).cast::<Void>());
        self.external.c.memory.set(png_ptr.gamma_to_1(), Ptr::null());
        if !self.external.c.memory.get(png_ptr.gamma_16_from_1()).is_null() {
            let mut i: i32 = 0;
            let istop: i32 = 1_i32 << 8 - self.external.c.memory.get(png_ptr.gamma_shift());
            i = 0;
            while i < istop {
                self.png_free(png_ptr, self.external.c.memory.get(self.external.c.memory.get(png_ptr.gamma_16_from_1()).at(i)).cast::<Void>());
                i += 1;
            }
            self.png_free(png_ptr, self.external.c.memory.get(png_ptr.gamma_16_from_1()).cast::<Void>());
            self.external.c.memory.set(png_ptr.gamma_16_from_1(), Ptr::null());
        }
        if !self.external.c.memory.get(png_ptr.gamma_16_to_1()).is_null() {
            let mut i: i32 = 0;
            let istop: i32 = 1_i32 << 8 - self.external.c.memory.get(png_ptr.gamma_shift());
            i = 0;
            while i < istop {
                self.png_free(png_ptr, self.external.c.memory.get(self.external.c.memory.get(png_ptr.gamma_16_to_1()).at(i)).cast::<Void>());
                i += 1;
            }
            self.png_free(png_ptr, self.external.c.memory.get(png_ptr.gamma_16_to_1()).cast::<Void>());
            self.external.c.memory.set(png_ptr.gamma_16_to_1(), Ptr::null());
        }
    }

    pub(crate) fn png_build_gamma_table(&mut self, png_ptr: Ptr<PngStructDef>, bit_depth: i32) {
        if !self.external.c.memory.get(png_ptr.gamma_table()).is_null() || !self.external.c.memory.get(png_ptr.gamma_16_table()).is_null() {
            self.png_warning(png_ptr, c!(b"gamma table being rebuilt"));
            self.png_destroy_gamma_table(png_ptr);
        }
        if bit_depth <= 8 {
            let value = if self.external.c.memory.get(png_ptr.screen_gamma()) > 0 { self.png_reciprocal2(self.external.c.memory.get(png_ptr.colorspace().gamma()), self.external.c.memory.get(png_ptr.screen_gamma())) } else { 100000 };
            self.png_build_8bit_table(png_ptr, png_ptr.gamma_table(), value);
            if self.external.c.memory.get(png_ptr.transformations()) & 6291584 != 0 {
                let value_2 = self.png_reciprocal(self.external.c.memory.get(png_ptr.colorspace().gamma()));
                self.png_build_8bit_table(png_ptr, png_ptr.gamma_to_1(), value_2);
                let value_3 = if self.external.c.memory.get(png_ptr.screen_gamma()) > 0 { self.png_reciprocal(self.external.c.memory.get(png_ptr.screen_gamma())) } else { self.external.c.memory.get(png_ptr.colorspace().gamma()) };
                self.png_build_8bit_table(png_ptr, png_ptr.gamma_from_1(), value_3);
            }
        } else {
            let mut shift: u8 = 0;
            let mut sig_bit: u8 = 0;
            if self.external.c.memory.get(png_ptr.color_type()) as i32 & 2 != 0 {
                sig_bit = self.external.c.memory.get(png_ptr.sig_bit().red());
                if self.external.c.memory.get(png_ptr.sig_bit().green()) as i32 > sig_bit as i32 {
                    sig_bit = self.external.c.memory.get(png_ptr.sig_bit().green());
                }
                if self.external.c.memory.get(png_ptr.sig_bit().blue()) as i32 > sig_bit as i32 {
                    sig_bit = self.external.c.memory.get(png_ptr.sig_bit().blue());
                }
            } else {
                sig_bit = self.external.c.memory.get(png_ptr.sig_bit().gray());
            }
            if sig_bit as i32 > 0 && (sig_bit as u32) < 16 {
                shift = (16_u32.wrapping_sub(sig_bit as u32) & 255) as u8;
            } else {
                shift = 0;
            }
            if self.external.c.memory.get(png_ptr.transformations()) & 67109888 != 0 {
                if (shift as u32) < 5 {
                    shift = 5;
                }
            }
            if shift as u32 > 8 {
                shift = 8;
            }
            self.external.c.memory.set(png_ptr.gamma_shift(), shift as i32);
            if self.external.c.memory.get(png_ptr.transformations()) & 67109888 != 0 {
                let value_4 = if self.external.c.memory.get(png_ptr.screen_gamma()) > 0 { self.png_product2(self.external.c.memory.get(png_ptr.colorspace().gamma()), self.external.c.memory.get(png_ptr.screen_gamma())) } else { 100000 };
                self.png_build_16to8_table(png_ptr, png_ptr.gamma_16_table(), shift as u32, value_4);
            } else {
                let value_5 = if self.external.c.memory.get(png_ptr.screen_gamma()) > 0 { self.png_reciprocal2(self.external.c.memory.get(png_ptr.colorspace().gamma()), self.external.c.memory.get(png_ptr.screen_gamma())) } else { 100000 };
                self.png_build_16bit_table(png_ptr, png_ptr.gamma_16_table(), shift as u32, value_5);
            }
            if self.external.c.memory.get(png_ptr.transformations()) & 6291584 != 0 {
                let value_6 = self.png_reciprocal(self.external.c.memory.get(png_ptr.colorspace().gamma()));
                self.png_build_16bit_table(png_ptr, png_ptr.gamma_16_to_1(), shift as u32, value_6);
                let value_7 = if self.external.c.memory.get(png_ptr.screen_gamma()) > 0 { self.png_reciprocal(self.external.c.memory.get(png_ptr.screen_gamma())) } else { self.external.c.memory.get(png_ptr.colorspace().gamma()) };
                self.png_build_16bit_table(png_ptr, png_ptr.gamma_16_from_1(), shift as u32, value_7);
            }
        }
    }

    pub(crate) fn png_set_option(&mut self, png_ptr: Ptr<PngStructDef>, option: i32, onoff: i32) -> i32 {
        if !png_ptr.is_null() && option >= 0 && option < 12 && option & 1 == 0 {
            let mask: u32 = 3_u32 << option;
            let setting: u32 = 2_u32.wrapping_add(i32::from(onoff != 0) as u32) << option;
            let current: u32 = self.external.c.memory.get(png_ptr.options());
            self.external.c.memory.set(png_ptr.options(), current & !mask | setting);
            return (current & mask) as i32 >> option;
        }
        1
    }
}
