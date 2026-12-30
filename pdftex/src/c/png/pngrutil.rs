//! From `pngrutil`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    fn png_get_uint_31(&mut self, png_ptr: Ptr<PngStructDef>, buf: Ptr<u8>) -> u32 {
        let uval: u32 = ((self.external.c.memory.get(buf) as u32) << 24).wrapping_add((self.external.c.memory.get(buf.at(1)) as u32) << 16).wrapping_add((self.external.c.memory.get(buf.at(2)) as u32) << 8).wrapping_add(self.external.c.memory.get(buf.at(3)) as u32);
        if uval > 2147483647 {
            self.png_error(png_ptr, c!(b"PNG unsigned integer out of range"));
        }
        uval
    }

    fn png_get_fixed_point(&mut self, png_ptr: Ptr<PngStructDef>, buf: Ptr<u8>) -> i32 {
        let uval: u32 = ((self.external.c.memory.get(buf) as u32) << 24).wrapping_add((self.external.c.memory.get(buf.at(1)) as u32) << 16).wrapping_add((self.external.c.memory.get(buf.at(2)) as u32) << 8).wrapping_add(self.external.c.memory.get(buf.at(3)) as u32);
        if uval <= 2147483647 {
            return uval as i32;
        }
        if !png_ptr.is_null() {
            self.png_warning(png_ptr, c!(b"PNG fixed point integer out of range"));
        }
        -1
    }

    pub(crate) fn png_read_sig(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>) {
        let mut num_checked: u64 = 0;
        let mut num_to_check: u64 = 0;
        if self.external.c.memory.get(png_ptr.sig_bytes()) as i32 >= 8 {
            return;
        }
        num_checked = self.external.c.memory.get(png_ptr.sig_bytes()) as u64;
        num_to_check = 8_u64.wrapping_sub(num_checked);
        self.external.c.memory.set(png_ptr.io_state(), 17);
        self.png_read_data(png_ptr, info_ptr.signature().at(num_checked), num_to_check);
        self.external.c.memory.set(png_ptr.sig_bytes(), 8);
        if self.png_sig_cmp(info_ptr.signature(), num_checked, num_to_check) != 0 {
            if num_checked < 4 && self.png_sig_cmp(info_ptr.signature(), num_checked, num_to_check.wrapping_sub(4)) != 0 {
                self.png_error(png_ptr, c!(b"Not a PNG file"));
            } else {
                self.png_error(png_ptr, c!(b"PNG file corrupted by ASCII conversion"));
            }
        }
        if num_checked < 3 {
            self.external.c.memory.set(png_ptr.mode(), self.external.c.memory.get(png_ptr.mode()) | 4096);
        }
    }

    pub(crate) fn png_read_chunk_header(&mut self, png_ptr: Ptr<PngStructDef>) -> u32 {
        let frame = self.external.c.memory.enter();
        let buf = self.external.c.memory.local::<u8>(8);
        let mut length: u32 = 0;
        self.external.c.memory.set(png_ptr.io_state(), 33);
        self.png_read_data(png_ptr, buf, 8);
        length = self.png_get_uint_31(png_ptr, buf);
        self.external.c.memory.set(png_ptr.chunk_name(), ((255 & self.external.c.memory.get(buf.at(4)) as i32) as u32) << 24 | ((255 & self.external.c.memory.get(buf.at(4).at(1)) as i32) as u32) << 16 | ((255 & self.external.c.memory.get(buf.at(4).at(2)) as i32) as u32) << 8 | ((255 & self.external.c.memory.get(buf.at(4).at(3)) as i32) as u32) << 0);
        self.png_reset_crc(png_ptr);
        self.png_calculate_crc(png_ptr, buf.at(4), 4);
        self.png_check_chunk_name(png_ptr, self.external.c.memory.get(png_ptr.chunk_name()));
        self.png_check_chunk_length(png_ptr, length);
        self.external.c.memory.set(png_ptr.io_state(), 65);
        let result = length;
        self.external.c.memory.leave(frame);
        result
    }

    fn png_crc_read(&mut self, png_ptr: Ptr<PngStructDef>, buf: Ptr<u8>, length: u32) {
        if png_ptr.is_null() {
            return;
        }
        self.png_read_data(png_ptr, buf, length as u64);
        self.png_calculate_crc(png_ptr, buf, length as u64);
    }

    fn png_crc_finish(&mut self, png_ptr: Ptr<PngStructDef>, mut skip: u32) -> i32 {
        let frame = self.external.c.memory.enter();
        let tmpbuf = self.external.c.memory.local::<u8>(1024);
        while skip > 0 {
            let mut len: u32 = 0;
            len = 1024;
            if len > skip {
                len = skip;
            }
            skip = skip.wrapping_sub(len);
            self.png_crc_read(png_ptr, tmpbuf, len);
        }
        if self.png_crc_error(png_ptr) != 0 {
            if (if 1 & self.external.c.memory.get(png_ptr.chunk_name()) >> 29 != 0 { i32::from(self.external.c.memory.get(png_ptr.flags()) & 512 == 0) } else { i32::from(self.external.c.memory.get(png_ptr.flags()) & 1024 != 0) }) != 0 {
                self.png_chunk_warning(png_ptr, c!(b"CRC error"));
            } else {
                self.png_chunk_error(png_ptr, c!(b"CRC error"));
            }
            self.external.c.memory.leave(frame);
            return 1;
        }
        self.external.c.memory.leave(frame);
        0
    }

    fn png_crc_error(&mut self, png_ptr: Ptr<PngStructDef>) -> i32 {
        let frame = self.external.c.memory.enter();
        let crc_bytes = self.external.c.memory.local::<u8>(4);
        let mut crc: u32 = 0;
        let mut need_crc: i32 = 1;
        if 1 & self.external.c.memory.get(png_ptr.chunk_name()) >> 29 != 0 {
            if self.external.c.memory.get(png_ptr.flags()) & 768 == 768 {
                need_crc = 0;
            }
        } else if self.external.c.memory.get(png_ptr.flags()) & 2048 != 0 {
            need_crc = 0;
        }
        self.external.c.memory.set(png_ptr.io_state(), 129);
        self.png_read_data(png_ptr, crc_bytes, 4);
        if need_crc != 0 {
            crc = ((self.external.c.memory.get(crc_bytes) as u32) << 24).wrapping_add((self.external.c.memory.get(crc_bytes.at(1)) as u32) << 16).wrapping_add((self.external.c.memory.get(crc_bytes.at(2)) as u32) << 8).wrapping_add(self.external.c.memory.get(crc_bytes.at(3)) as u32);
            let result = i32::from(crc != self.external.c.memory.get(png_ptr.crc()));
            self.external.c.memory.leave(frame);
            return result;
        } else {
            self.external.c.memory.leave(frame);
            return 0;
        }
    }

    fn png_read_buffer(&mut self, png_ptr: Ptr<PngStructDef>, new_size: u64, warn: i32) -> Ptr<u8> {
        let mut buffer: Ptr<u8> = self.external.c.memory.get(png_ptr.read_buffer());
        if !buffer.is_null() && new_size > self.external.c.memory.get(png_ptr.read_buffer_size()) {
            self.external.c.memory.set(png_ptr.read_buffer(), Ptr::null());
            self.external.c.memory.set(png_ptr.read_buffer_size(), 0);
            self.png_free(png_ptr, buffer.cast::<Void>());
            buffer = Ptr::null();
        }
        if buffer.is_null() {
            buffer = self.png_malloc_base(png_ptr, new_size).cast::<u8>();
            if !buffer.is_null() {
                self.external.c.memory.memset(buffer.cast::<Void>(), 0, new_size);
                self.external.c.memory.set(png_ptr.read_buffer(), buffer);
                self.external.c.memory.set(png_ptr.read_buffer_size(), new_size);
            } else if warn < 2 {
                if warn != 0 {
                    self.png_chunk_warning(png_ptr, c!(b"insufficient memory to read chunk"));
                } else {
                    self.png_chunk_error(png_ptr, c!(b"insufficient memory to read chunk"));
                }
            }
        }
        buffer
    }

    fn png_inflate_claim(&mut self, png_ptr: Ptr<PngStructDef>, owner: u32) -> i32 {
        let frame = self.external.c.memory.enter();
        let msg = self.external.c.memory.local::<i8>(64);
        if self.external.c.memory.get(png_ptr.zowner()) != 0 {
            self.external.c.memory.set(msg, (self.external.c.memory.get(png_ptr.zowner()) >> 24 & 255) as i8);
            self.external.c.memory.set(msg.at(1), (self.external.c.memory.get(png_ptr.zowner()) >> 16 & 255) as i8);
            self.external.c.memory.set(msg.at(2), (self.external.c.memory.get(png_ptr.zowner()) >> 8 & 255) as i8);
            self.external.c.memory.set(msg.at(3), (self.external.c.memory.get(png_ptr.zowner()) & 255) as i8);
            self.png_safecat(msg, 64, 4, c!(b" using zstream"));
            self.png_chunk_warning(png_ptr, msg);
            self.external.c.memory.set(png_ptr.zowner(), 0);
        }
        {
            let mut ret: i32 = 0;
            let mut window_bits: i32 = 0;
            if self.external.c.memory.get(png_ptr.options()) >> 2 & 3 == 3 {
                window_bits = 15;
                self.external.c.memory.set(png_ptr.zstream_start(), 0);
            } else {
                self.external.c.memory.set(png_ptr.zstream_start(), 1);
            }
            self.external.c.memory.set(png_ptr.zstream().next_in(), Ptr::null());
            self.external.c.memory.set(png_ptr.zstream().avail_in(), 0);
            self.external.c.memory.set(png_ptr.zstream().next_out(), Ptr::null());
            self.external.c.memory.set(png_ptr.zstream().avail_out(), 0);
            if self.external.c.memory.get(png_ptr.flags()) & 2 != 0 {
                ret = self.inflateReset2(png_ptr.zstream(), window_bits);
            } else {
                ret = self.inflateInit2_(png_ptr.zstream(), window_bits, c!(b"1.2.13"), 112);
                if ret == 0 {
                    self.external.c.memory.set(png_ptr.flags(), self.external.c.memory.get(png_ptr.flags()) | 2);
                }
            }
            if self.external.c.memory.get(png_ptr.options()) >> 8 & 3 == 3 {
                ret = self.inflateValidate(png_ptr.zstream(), 0);
            }
            if ret == 0 {
                self.external.c.memory.set(png_ptr.zowner(), owner);
            } else {
                self.png_zstream_error(png_ptr, ret);
            }
            let result = ret;
            self.external.c.memory.leave(frame);
            return result;
        }
    }

    fn png_zlib_inflate(&mut self, png_ptr: Ptr<PngStructDef>, flush: i32) -> i32 {
        if self.external.c.memory.get(png_ptr.zstream_start()) as i32 != 0 && self.external.c.memory.get(png_ptr.zstream().avail_in()) > 0 {
            if self.external.c.memory.get(self.external.c.memory.get(png_ptr.zstream().next_in())) as i32 >> 4 > 7 {
                self.external.c.memory.set(png_ptr.zstream().msg(), c!(b"invalid window size (libpng)"));
                return -3;
            }
            self.external.c.memory.set(png_ptr.zstream_start(), 0);
        }
        self.inflate(png_ptr.zstream(), flush)
    }

    fn png_inflate(&mut self, png_ptr: Ptr<PngStructDef>, owner: u32, finish: i32, input: Ptr<u8>, input_size_ptr: Ptr<u32>, output: Ptr<u8>, output_size_ptr: Ptr<u64>) -> i32 {
        let frame = self.external.c.memory.enter();
        let local_buffer = self.external.c.memory.local::<u8>(1024);
        if self.external.c.memory.get(png_ptr.zowner()) == owner {
            let mut ret: i32 = 0;
            let mut avail_out: u64 = self.external.c.memory.get(output_size_ptr);
            let mut avail_in: u32 = self.external.c.memory.get(input_size_ptr);
            self.external.c.memory.set(png_ptr.zstream().next_in(), input);
            self.external.c.memory.set(png_ptr.zstream().avail_in(), 0);
            self.external.c.memory.set(png_ptr.zstream().avail_out(), 0);
            if !output.is_null() {
                self.external.c.memory.set(png_ptr.zstream().next_out(), output);
            }
            loop {
                let mut avail: u32 = 0;
                avail_in = avail_in.wrapping_add(self.external.c.memory.get(png_ptr.zstream().avail_in()));
                avail = 4294967295;
                if avail_in < avail {
                    avail = avail_in;
                }
                avail_in = avail_in.wrapping_sub(avail);
                self.external.c.memory.set(png_ptr.zstream().avail_in(), avail);
                avail_out = avail_out.wrapping_add(self.external.c.memory.get(png_ptr.zstream().avail_out()) as u64);
                avail = 4294967295;
                if output.is_null() {
                    self.external.c.memory.set(png_ptr.zstream().next_out(), local_buffer);
                    if 1024 < avail as u64 {
                        avail = 1024;
                    }
                }
                if avail_out < avail as u64 {
                    avail = avail_out as u32;
                }
                self.external.c.memory.set(png_ptr.zstream().avail_out(), avail);
                avail_out = avail_out.wrapping_sub(avail as u64);
                ret = self.png_zlib_inflate(png_ptr, if avail_out > 0 { 0 } else { if finish != 0 { 4 } else { 2 } });
                if ret != 0 {
                    break;
                }
            }
            if output.is_null() {
                self.external.c.memory.set(png_ptr.zstream().next_out(), Ptr::null());
            }
            avail_in = avail_in.wrapping_add(self.external.c.memory.get(png_ptr.zstream().avail_in()));
            avail_out = avail_out.wrapping_add(self.external.c.memory.get(png_ptr.zstream().avail_out()) as u64);
            if avail_out > 0 {
                self.external.c.memory.set(output_size_ptr, self.external.c.memory.get(output_size_ptr).wrapping_sub(avail_out));
            }
            if avail_in > 0 {
                self.external.c.memory.set(input_size_ptr, self.external.c.memory.get(input_size_ptr).wrapping_sub(avail_in));
            }
            self.png_zstream_error(png_ptr, ret);
            let result = ret;
            self.external.c.memory.leave(frame);
            return result;
        } else {
            self.external.c.memory.set(png_ptr.zstream().msg(), c!(b"zstream unclaimed"));
            self.external.c.memory.leave(frame);
            return -2;
        }
    }

    fn png_decompress_chunk(&mut self, png_ptr: Ptr<PngStructDef>, chunklength: u32, prefix_size: u32, newlength: Ptr<u64>, terminate: i32) -> i32 {
        let frame = self.external.c.memory.enter();
        let lzsize = self.external.c.memory.local::<u32>(1);
        let mut limit: u64 = 18446744073709551615;
        if self.external.c.memory.get(png_ptr.user_chunk_malloc_max()) > 0 && self.external.c.memory.get(png_ptr.user_chunk_malloc_max()) < limit {
            limit = self.external.c.memory.get(png_ptr.user_chunk_malloc_max());
        }
        if limit >= prefix_size.wrapping_add(i32::from(terminate != 0) as u32) as u64 {
            let mut ret: i32 = 0;
            limit = limit.wrapping_sub(prefix_size.wrapping_add(i32::from(terminate != 0) as u32) as u64);
            if limit < self.external.c.memory.get(newlength) {
                self.external.c.memory.set(newlength, limit);
            }
            ret = self.png_inflate_claim(png_ptr, self.external.c.memory.get(png_ptr.chunk_name()));
            if ret == 0 {
                self.external.c.memory.set(lzsize, chunklength.wrapping_sub(prefix_size));
                ret = self.png_inflate(png_ptr, self.external.c.memory.get(png_ptr.chunk_name()), 1, self.external.c.memory.get(png_ptr.read_buffer()).at(prefix_size), lzsize, Ptr::null(), newlength);
                if ret == 1 {
                    if self.inflateReset(png_ptr.zstream()) == 0 {
                        let new_size: u64 = self.external.c.memory.get(newlength);
                        let buffer_size: u64 = (prefix_size as u64).wrapping_add(new_size).wrapping_add(i32::from(terminate != 0) as u64);
                        let mut text: Ptr<u8> = self.png_malloc_base(png_ptr, buffer_size).cast::<u8>();
                        if !text.is_null() {
                            self.external.c.memory.memset(text.cast::<Void>(), 0, buffer_size);
                            ret = self.png_inflate(png_ptr, self.external.c.memory.get(png_ptr.chunk_name()), 1, self.external.c.memory.get(png_ptr.read_buffer()).at(prefix_size), lzsize, text.at(prefix_size), newlength);
                            if ret == 1 {
                                if new_size == self.external.c.memory.get(newlength) {
                                    if terminate != 0 {
                                        self.external.c.memory.set(text.at((prefix_size as u64).wrapping_add(self.external.c.memory.get(newlength))), 0);
                                    }
                                    if prefix_size > 0 {
                                        self.external.c.memory.memcpy(text.cast::<Void>(), self.external.c.memory.get(png_ptr.read_buffer()).cast::<Void>(), prefix_size as u64);
                                    }
                                    {
                                        let old_ptr: Ptr<u8> = self.external.c.memory.get(png_ptr.read_buffer());
                                        self.external.c.memory.set(png_ptr.read_buffer(), text);
                                        self.external.c.memory.set(png_ptr.read_buffer_size(), buffer_size);
                                        text = old_ptr;
                                    }
                                } else {
                                    ret = -7;
                                }
                            } else if ret == 0 {
                                ret = -7;
                            }
                            self.png_free(png_ptr, text.cast::<Void>());
                            if ret == 1 && chunklength.wrapping_sub(prefix_size) != self.external.c.memory.get(lzsize) {
                                self.png_chunk_benign_error(png_ptr, c!(b"extra compressed data"));
                            }
                        } else {
                            ret = -4;
                            self.png_zstream_error(png_ptr, -4);
                        }
                    } else {
                        self.png_zstream_error(png_ptr, ret);
                        ret = -7;
                    }
                } else if ret == 0 {
                    ret = -7;
                }
                self.external.c.memory.set(png_ptr.zowner(), 0);
            } else if ret == 1 {
                ret = -7;
            }
            let result = ret;
            self.external.c.memory.leave(frame);
            return result;
        } else {
            self.png_zstream_error(png_ptr, -4);
            self.external.c.memory.leave(frame);
            return -4;
        }
    }

    fn png_inflate_read(&mut self, png_ptr: Ptr<PngStructDef>, read_buffer: Ptr<u8>, mut read_size: u32, chunk_bytes: Ptr<u32>, next_out: Ptr<u8>, out_size: Ptr<u64>, finish: i32) -> i32 {
        if self.external.c.memory.get(png_ptr.zowner()) == self.external.c.memory.get(png_ptr.chunk_name()) {
            let mut ret: i32 = 0;
            self.external.c.memory.set(png_ptr.zstream().next_out(), next_out);
            self.external.c.memory.set(png_ptr.zstream().avail_out(), 0);
            loop {
                if self.external.c.memory.get(png_ptr.zstream().avail_in()) == 0 {
                    if read_size > self.external.c.memory.get(chunk_bytes) {
                        read_size = self.external.c.memory.get(chunk_bytes);
                    }
                    self.external.c.memory.set(chunk_bytes, self.external.c.memory.get(chunk_bytes).wrapping_sub(read_size));
                    if read_size > 0 {
                        self.png_crc_read(png_ptr, read_buffer, read_size);
                    }
                    self.external.c.memory.set(png_ptr.zstream().next_in(), read_buffer);
                    self.external.c.memory.set(png_ptr.zstream().avail_in(), read_size);
                }
                if self.external.c.memory.get(png_ptr.zstream().avail_out()) == 0 {
                    let mut avail: u32 = 4294967295;
                    if avail as u64 > self.external.c.memory.get(out_size) {
                        avail = self.external.c.memory.get(out_size) as u32;
                    }
                    self.external.c.memory.set(out_size, self.external.c.memory.get(out_size).wrapping_sub(avail as u64));
                    self.external.c.memory.set(png_ptr.zstream().avail_out(), avail);
                }
                ret = self.png_zlib_inflate(png_ptr, if self.external.c.memory.get(chunk_bytes) > 0 { 0 } else { if finish != 0 { 4 } else { 2 } });
                if !(ret == 0 && (self.external.c.memory.get(out_size) > 0 || self.external.c.memory.get(png_ptr.zstream().avail_out()) > 0)) {
                    break;
                }
            }
            self.external.c.memory.set(out_size, self.external.c.memory.get(out_size).wrapping_add(self.external.c.memory.get(png_ptr.zstream().avail_out()) as u64));
            self.external.c.memory.set(png_ptr.zstream().avail_out(), 0);
            self.png_zstream_error(png_ptr, ret);
            return ret;
        } else {
            self.external.c.memory.set(png_ptr.zstream().msg(), c!(b"zstream unclaimed"));
            return -2;
        }
    }

    pub(crate) fn png_handle_IHDR(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, length: u32) {
        let frame = self.external.c.memory.enter();
        let buf = self.external.c.memory.local::<u8>(13);
        let mut width: u32 = 0;
        let mut height: u32 = 0;
        let mut bit_depth: i32 = 0;
        let mut color_type: i32 = 0;
        let mut compression_type: i32 = 0;
        let mut filter_type: i32 = 0;
        let mut interlace_type: i32 = 0;
        if self.external.c.memory.get(png_ptr.mode()) & 1 != 0 {
            self.png_chunk_error(png_ptr, c!(b"out of place"));
        }
        if length != 13 {
            self.png_chunk_error(png_ptr, c!(b"invalid"));
        }
        self.external.c.memory.set(png_ptr.mode(), self.external.c.memory.get(png_ptr.mode()) | 1);
        self.png_crc_read(png_ptr, buf, 13);
        self.png_crc_finish(png_ptr, 0);
        width = self.png_get_uint_31(png_ptr, buf);
        height = self.png_get_uint_31(png_ptr, buf.at(4));
        bit_depth = self.external.c.memory.get(buf.at(8)) as i32;
        color_type = self.external.c.memory.get(buf.at(9)) as i32;
        compression_type = self.external.c.memory.get(buf.at(10)) as i32;
        filter_type = self.external.c.memory.get(buf.at(11)) as i32;
        interlace_type = self.external.c.memory.get(buf.at(12)) as i32;
        self.external.c.memory.set(png_ptr.width(), width);
        self.external.c.memory.set(png_ptr.height(), height);
        self.external.c.memory.set(png_ptr.bit_depth(), bit_depth as u8);
        self.external.c.memory.set(png_ptr.interlaced(), interlace_type as u8);
        self.external.c.memory.set(png_ptr.color_type(), color_type as u8);
        self.external.c.memory.set(png_ptr.filter_type(), filter_type as u8);
        self.external.c.memory.set(png_ptr.compression_type(), compression_type as u8);
        match self.external.c.memory.get(png_ptr.color_type()) as i32 {
            2 => {
                self.external.c.memory.set(png_ptr.channels(), 3);
            }
            4 => {
                self.external.c.memory.set(png_ptr.channels(), 2);
            }
            6 => {
                self.external.c.memory.set(png_ptr.channels(), 4);
            }
            _ => {
                self.external.c.memory.set(png_ptr.channels(), 1);
            }
        }
        self.external.c.memory.set(png_ptr.pixel_depth(), (self.external.c.memory.get(png_ptr.bit_depth()) as i32).wrapping_mul(self.external.c.memory.get(png_ptr.channels()) as i32) as u8);
        self.external.c.memory.set(png_ptr.rowbytes(), if self.external.c.memory.get(png_ptr.pixel_depth()) as i32 >= 8 { (self.external.c.memory.get(png_ptr.width()) as u64).wrapping_mul(self.external.c.memory.get(png_ptr.pixel_depth()) as u64 >> 3) } else { (self.external.c.memory.get(png_ptr.width()) as u64).wrapping_mul(self.external.c.memory.get(png_ptr.pixel_depth()) as u64).wrapping_add(7) >> 3 });
        self.png_set_IHDR(png_ptr, info_ptr, width, height, bit_depth, color_type, interlace_type, compression_type, filter_type);
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn png_handle_PLTE(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, length: u32) {
        let frame = self.external.c.memory.enter();
        let palette = self.external.c.memory.local::<PngColorStruct>(256);
        let buf = self.external.c.memory.local::<u8>(3);
        let mut max_palette_length: i32 = 0;
        let mut num: i32 = 0;
        let mut i: i32 = 0;
        let mut pal_ptr: Ptr<PngColorStruct> = Ptr::null();
        if self.external.c.memory.get(png_ptr.mode()) & 1 == 0 {
            self.png_chunk_error(png_ptr, c!(b"missing IHDR"));
        } else if self.external.c.memory.get(png_ptr.mode()) & 2 != 0 {
            self.png_chunk_error(png_ptr, c!(b"duplicate"));
        } else if self.external.c.memory.get(png_ptr.mode()) & 4 != 0 {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"out of place"));
            self.external.c.memory.leave(frame);
            return;
        }
        self.external.c.memory.set(png_ptr.mode(), self.external.c.memory.get(png_ptr.mode()) | 2);
        if self.external.c.memory.get(png_ptr.color_type()) as i32 & 2 == 0 {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"ignored in grayscale PNG"));
            self.external.c.memory.leave(frame);
            return;
        }
        if length > 768 || length % 3 != 0 {
            self.png_crc_finish(png_ptr, length);
            if self.external.c.memory.get(png_ptr.color_type()) as i32 != 3 {
                self.png_chunk_benign_error(png_ptr, c!(b"invalid"));
            } else {
                self.png_chunk_error(png_ptr, c!(b"invalid"));
            }
            self.external.c.memory.leave(frame);
            return;
        }
        num = length as i32 / 3;
        if self.external.c.memory.get(png_ptr.color_type()) as i32 == 3 {
            max_palette_length = 1_i32 << self.external.c.memory.get(png_ptr.bit_depth()) as i32;
        } else {
            max_palette_length = 256;
        }
        if num > max_palette_length {
            num = max_palette_length;
        }
        i = 0;
        pal_ptr = palette;
        while i < num {
            self.png_crc_read(png_ptr, buf, 3);
            self.external.c.memory.set(pal_ptr.red(), self.external.c.memory.get(buf));
            self.external.c.memory.set(pal_ptr.green(), self.external.c.memory.get(buf.at(1)));
            self.external.c.memory.set(pal_ptr.blue(), self.external.c.memory.get(buf.at(2)));
            i += 1;
            pal_ptr = pal_ptr.at(1);
        }
        {
            self.png_crc_finish(png_ptr, length.wrapping_sub((num as u32).wrapping_mul(3)));
        }
        self.png_set_PLTE(png_ptr, info_ptr, palette, num);
        if self.external.c.memory.get(png_ptr.num_trans()) as i32 > 0 || !info_ptr.is_null() && self.external.c.memory.get(info_ptr.valid()) & 16 != 0 {
            self.external.c.memory.set(png_ptr.num_trans(), 0);
            if !info_ptr.is_null() {
                self.external.c.memory.set(info_ptr.num_trans(), 0);
            }
            self.png_chunk_benign_error(png_ptr, c!(b"tRNS must be after"));
        }
        if !info_ptr.is_null() && self.external.c.memory.get(info_ptr.valid()) & 64 != 0 {
            self.png_chunk_benign_error(png_ptr, c!(b"hIST must be after"));
        }
        if !info_ptr.is_null() && self.external.c.memory.get(info_ptr.valid()) & 32 != 0 {
            self.png_chunk_benign_error(png_ptr, c!(b"bKGD must be after"));
        }
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn png_handle_IEND(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, length: u32) {
        if self.external.c.memory.get(png_ptr.mode()) & 1 == 0 || self.external.c.memory.get(png_ptr.mode()) & 4 == 0 {
            self.png_chunk_error(png_ptr, c!(b"out of place"));
        }
        self.external.c.memory.set(png_ptr.mode(), self.external.c.memory.get(png_ptr.mode()) | 24);
        self.png_crc_finish(png_ptr, length);
        if length != 0 {
            self.png_chunk_benign_error(png_ptr, c!(b"invalid"));
        }
    }

    pub(crate) fn png_handle_gAMA(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, length: u32) {
        let frame = self.external.c.memory.enter();
        let buf = self.external.c.memory.local::<u8>(4);
        let mut igamma: i32 = 0;
        if self.external.c.memory.get(png_ptr.mode()) & 1 == 0 {
            self.png_chunk_error(png_ptr, c!(b"missing IHDR"));
        } else if self.external.c.memory.get(png_ptr.mode()) & 6 != 0 {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"out of place"));
            self.external.c.memory.leave(frame);
            return;
        }
        if length != 4 {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"invalid"));
            self.external.c.memory.leave(frame);
            return;
        }
        self.png_crc_read(png_ptr, buf, 4);
        if self.png_crc_finish(png_ptr, 0) != 0 {
            self.external.c.memory.leave(frame);
            return;
        }
        igamma = self.png_get_fixed_point(Ptr::null(), buf);
        self.png_colorspace_set_gamma(png_ptr, png_ptr.colorspace(), igamma);
        self.png_colorspace_sync(png_ptr, info_ptr);
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn png_handle_sBIT(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, length: u32) {
        let frame = self.external.c.memory.enter();
        let buf = self.external.c.memory.local::<u8>(4);
        let mut truelen: u32 = 0;
        let mut i: u32 = 0;
        let mut sample_depth: u8 = 0;
        if self.external.c.memory.get(png_ptr.mode()) & 1 == 0 {
            self.png_chunk_error(png_ptr, c!(b"missing IHDR"));
        } else if self.external.c.memory.get(png_ptr.mode()) & 6 != 0 {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"out of place"));
            self.external.c.memory.leave(frame);
            return;
        }
        if !info_ptr.is_null() && self.external.c.memory.get(info_ptr.valid()) & 2 != 0 {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"duplicate"));
            self.external.c.memory.leave(frame);
            return;
        }
        if self.external.c.memory.get(png_ptr.color_type()) as i32 == 3 {
            truelen = 3;
            sample_depth = 8;
        } else {
            truelen = self.external.c.memory.get(png_ptr.channels()) as u32;
            sample_depth = self.external.c.memory.get(png_ptr.bit_depth());
        }
        if length != truelen || length > 4 {
            self.png_chunk_benign_error(png_ptr, c!(b"invalid"));
            self.png_crc_finish(png_ptr, length);
            self.external.c.memory.leave(frame);
            return;
        }
        let value = sample_depth;
        self.external.c.memory.set(buf.at(3), value);
        let value_2 = value;
        self.external.c.memory.set(buf.at(2), value_2);
        let value_3 = value_2;
        self.external.c.memory.set(buf.at(1), value_3);
        self.external.c.memory.set(buf, value_3);
        self.png_crc_read(png_ptr, buf, truelen);
        if self.png_crc_finish(png_ptr, 0) != 0 {
            self.external.c.memory.leave(frame);
            return;
        }
        i = 0;
        while i < truelen {
            if self.external.c.memory.get(buf.at(i)) as i32 == 0 || self.external.c.memory.get(buf.at(i)) as i32 > sample_depth as i32 {
                self.png_chunk_benign_error(png_ptr, c!(b"invalid"));
                self.external.c.memory.leave(frame);
                return;
            }
            i = i.wrapping_add(1);
        }
        if self.external.c.memory.get(png_ptr.color_type()) as i32 & 2 != 0 {
            self.external.c.memory.set(png_ptr.sig_bit().red(), self.external.c.memory.get(buf));
            self.external.c.memory.set(png_ptr.sig_bit().green(), self.external.c.memory.get(buf.at(1)));
            self.external.c.memory.set(png_ptr.sig_bit().blue(), self.external.c.memory.get(buf.at(2)));
            self.external.c.memory.set(png_ptr.sig_bit().alpha(), self.external.c.memory.get(buf.at(3)));
        } else {
            self.external.c.memory.set(png_ptr.sig_bit().gray(), self.external.c.memory.get(buf));
            self.external.c.memory.set(png_ptr.sig_bit().red(), self.external.c.memory.get(buf));
            self.external.c.memory.set(png_ptr.sig_bit().green(), self.external.c.memory.get(buf));
            self.external.c.memory.set(png_ptr.sig_bit().blue(), self.external.c.memory.get(buf));
            self.external.c.memory.set(png_ptr.sig_bit().alpha(), self.external.c.memory.get(buf.at(1)));
        }
        self.png_set_sBIT(png_ptr, info_ptr, png_ptr.sig_bit());
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn png_handle_cHRM(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, length: u32) {
        let frame = self.external.c.memory.enter();
        let buf = self.external.c.memory.local::<u8>(32);
        let xy = self.external.c.memory.local::<PngXy>(1);
        if self.external.c.memory.get(png_ptr.mode()) & 1 == 0 {
            self.png_chunk_error(png_ptr, c!(b"missing IHDR"));
        } else if self.external.c.memory.get(png_ptr.mode()) & 6 != 0 {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"out of place"));
            self.external.c.memory.leave(frame);
            return;
        }
        if length != 32 {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"invalid"));
            self.external.c.memory.leave(frame);
            return;
        }
        self.png_crc_read(png_ptr, buf, 32);
        if self.png_crc_finish(png_ptr, 0) != 0 {
            self.external.c.memory.leave(frame);
            return;
        }
        let value = self.png_get_fixed_point(Ptr::null(), buf);
        self.external.c.memory.set(xy.whitex(), value);
        let value_2 = self.png_get_fixed_point(Ptr::null(), buf.at(4));
        self.external.c.memory.set(xy.whitey(), value_2);
        let value_3 = self.png_get_fixed_point(Ptr::null(), buf.at(8));
        self.external.c.memory.set(xy.redx(), value_3);
        let value_4 = self.png_get_fixed_point(Ptr::null(), buf.at(12));
        self.external.c.memory.set(xy.redy(), value_4);
        let value_5 = self.png_get_fixed_point(Ptr::null(), buf.at(16));
        self.external.c.memory.set(xy.greenx(), value_5);
        let value_6 = self.png_get_fixed_point(Ptr::null(), buf.at(20));
        self.external.c.memory.set(xy.greeny(), value_6);
        let value_7 = self.png_get_fixed_point(Ptr::null(), buf.at(24));
        self.external.c.memory.set(xy.bluex(), value_7);
        let value_8 = self.png_get_fixed_point(Ptr::null(), buf.at(28));
        self.external.c.memory.set(xy.bluey(), value_8);
        if self.external.c.memory.get(xy.whitex()) == -1 || self.external.c.memory.get(xy.whitey()) == -1 || self.external.c.memory.get(xy.redx()) == -1 || self.external.c.memory.get(xy.redy()) == -1 || self.external.c.memory.get(xy.greenx()) == -1 || self.external.c.memory.get(xy.greeny()) == -1 || self.external.c.memory.get(xy.bluex()) == -1 || self.external.c.memory.get(xy.bluey()) == -1 {
            self.png_chunk_benign_error(png_ptr, c!(b"invalid values"));
            self.external.c.memory.leave(frame);
            return;
        }
        if self.external.c.memory.get(png_ptr.colorspace().flags()) as i32 & 32768 != 0 {
            self.external.c.memory.leave(frame);
            return;
        }
        if self.external.c.memory.get(png_ptr.colorspace().flags()) as i32 & 16 != 0 {
            self.external.c.memory.set(png_ptr.colorspace().flags(), (self.external.c.memory.get(png_ptr.colorspace().flags()) as i32 | 32768) as u16);
            self.png_colorspace_sync(png_ptr, info_ptr);
            self.png_chunk_benign_error(png_ptr, c!(b"duplicate"));
            self.external.c.memory.leave(frame);
            return;
        }
        self.external.c.memory.set(png_ptr.colorspace().flags(), (self.external.c.memory.get(png_ptr.colorspace().flags()) as i32 | 16) as u16);
        self.png_colorspace_set_chromaticities(png_ptr, png_ptr.colorspace(), xy, 1);
        self.png_colorspace_sync(png_ptr, info_ptr);
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn png_handle_sRGB(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, length: u32) {
        let frame = self.external.c.memory.enter();
        let intent = self.external.c.memory.local::<u8>(1);
        if self.external.c.memory.get(png_ptr.mode()) & 1 == 0 {
            self.png_chunk_error(png_ptr, c!(b"missing IHDR"));
        } else if self.external.c.memory.get(png_ptr.mode()) & 6 != 0 {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"out of place"));
            self.external.c.memory.leave(frame);
            return;
        }
        if length != 1 {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"invalid"));
            self.external.c.memory.leave(frame);
            return;
        }
        self.png_crc_read(png_ptr, intent, 1);
        if self.png_crc_finish(png_ptr, 0) != 0 {
            self.external.c.memory.leave(frame);
            return;
        }
        if self.external.c.memory.get(png_ptr.colorspace().flags()) as i32 & 32768 != 0 {
            self.external.c.memory.leave(frame);
            return;
        }
        if self.external.c.memory.get(png_ptr.colorspace().flags()) as i32 & 4 != 0 {
            self.external.c.memory.set(png_ptr.colorspace().flags(), (self.external.c.memory.get(png_ptr.colorspace().flags()) as i32 | 32768) as u16);
            self.png_colorspace_sync(png_ptr, info_ptr);
            self.png_chunk_benign_error(png_ptr, c!(b"too many profiles"));
            self.external.c.memory.leave(frame);
            return;
        }
        self.png_colorspace_set_sRGB(png_ptr, png_ptr.colorspace(), self.external.c.memory.get(intent) as i32);
        self.png_colorspace_sync(png_ptr, info_ptr);
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn png_handle_iCCP(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, length: u32) {
        let frame = self.external.c.memory.enter();
        let length_place = self.external.c.memory.local::<u32>(1);
        let keyword = self.external.c.memory.local::<i8>(81);
        let profile_header = self.external.c.memory.local::<u8>(132);
        let local_buffer = self.external.c.memory.local::<u8>(1024);
        let size = self.external.c.memory.local::<u64>(1);
        self.external.c.memory.set(length_place, length);
        let mut errmsg: Ptr<i8> = Ptr::null();
        let mut finished: i32 = 0;
        if self.external.c.memory.get(png_ptr.mode()) & 1 == 0 {
            self.png_chunk_error(png_ptr, c!(b"missing IHDR"));
        } else if self.external.c.memory.get(png_ptr.mode()) & 6 != 0 {
            self.png_crc_finish(png_ptr, self.external.c.memory.get(length_place));
            self.png_chunk_benign_error(png_ptr, c!(b"out of place"));
            self.external.c.memory.leave(frame);
            return;
        }
        if self.external.c.memory.get(length_place) < 14 {
            self.png_crc_finish(png_ptr, self.external.c.memory.get(length_place));
            self.png_chunk_benign_error(png_ptr, c!(b"too short"));
            self.external.c.memory.leave(frame);
            return;
        }
        if self.external.c.memory.get(png_ptr.colorspace().flags()) as i32 & 32768 != 0 {
            self.png_crc_finish(png_ptr, self.external.c.memory.get(length_place));
            self.external.c.memory.leave(frame);
            return;
        }
        if self.external.c.memory.get(png_ptr.colorspace().flags()) as i32 & 4 == 0 {
            let mut read_length: u32 = 0;
            let mut keyword_length: u32 = 0;
            read_length = 81;
            if read_length > self.external.c.memory.get(length_place) {
                read_length = self.external.c.memory.get(length_place);
            }
            self.png_crc_read(png_ptr, keyword.cast::<u8>(), read_length);
            self.external.c.memory.set(length_place, self.external.c.memory.get(length_place).wrapping_sub(read_length));
            if self.external.c.memory.get(length_place) < 11 {
                self.png_crc_finish(png_ptr, self.external.c.memory.get(length_place));
                self.png_chunk_benign_error(png_ptr, c!(b"too short"));
                self.external.c.memory.leave(frame);
                return;
            }
            keyword_length = 0;
            while keyword_length < 80 && keyword_length < read_length && self.external.c.memory.get(keyword.at(keyword_length)) as i32 != 0 {
                keyword_length = keyword_length.wrapping_add(1);
            }
            if keyword_length >= 1 && keyword_length <= 79 {
                if keyword_length.wrapping_add(1) < read_length && self.external.c.memory.get(keyword.at(keyword_length.wrapping_add(1))) as i32 == 0 {
                    read_length = read_length.wrapping_sub(keyword_length.wrapping_add(2));
                    if self.png_inflate_claim(png_ptr, 1766015824) == 0 {
                        self.external.c.memory.set(profile_header.at(0), 0);
                        self.external.c.memory.set(size, 132);
                        self.external.c.memory.set(png_ptr.zstream().next_in(), keyword.cast::<u8>().at(keyword_length.wrapping_add(2)));
                        self.external.c.memory.set(png_ptr.zstream().avail_in(), read_length);
                        self.png_inflate_read(png_ptr, local_buffer, 1024, length_place, profile_header, size, 0);
                        if self.external.c.memory.get(size) == 0 {
                            let profile_length: u32 = ((self.external.c.memory.get(profile_header) as u32) << 24).wrapping_add((self.external.c.memory.get(profile_header.at(1)) as u32) << 16).wrapping_add((self.external.c.memory.get(profile_header.at(2)) as u32) << 8).wrapping_add(self.external.c.memory.get(profile_header.at(3)) as u32);
                            if self.png_icc_check_length(png_ptr, png_ptr.colorspace(), keyword, profile_length) != 0 {
                                if self.png_icc_check_header(png_ptr, png_ptr.colorspace(), keyword, profile_length, profile_header, self.external.c.memory.get(png_ptr.color_type()) as i32) != 0 {
                                    let tag_count: u32 = ((self.external.c.memory.get(profile_header.at(128)) as u32) << 24).wrapping_add((self.external.c.memory.get(profile_header.at(128).at(1)) as u32) << 16).wrapping_add((self.external.c.memory.get(profile_header.at(128).at(2)) as u32) << 8).wrapping_add(self.external.c.memory.get(profile_header.at(128).at(3)) as u32);
                                    let profile: Ptr<u8> = self.png_read_buffer(png_ptr, profile_length as u64, 2);
                                    if !profile.is_null() {
                                        self.external.c.memory.memcpy(profile.cast::<Void>(), profile_header.cast::<Void>(), 132);
                                        self.external.c.memory.set(size, 12_u32.wrapping_mul(tag_count) as u64);
                                        self.png_inflate_read(png_ptr, local_buffer, 1024, length_place, profile.at(132), size, 0);
                                        if self.external.c.memory.get(size) == 0 {
                                            if self.png_icc_check_tag_table(png_ptr, png_ptr.colorspace(), keyword, profile_length, profile) != 0 {
                                                self.external.c.memory.set(size, (profile_length as u64).wrapping_sub(132).wrapping_sub(12_u32.wrapping_mul(tag_count) as u64));
                                                self.png_inflate_read(png_ptr, local_buffer, 1024, length_place, profile.at(132).at(12_u32.wrapping_mul(tag_count)), size, 1);
                                                if self.external.c.memory.get(length_place) > 0 && self.external.c.memory.get(png_ptr.flags()) & 1048576 == 0 {
                                                    errmsg = c!(b"extra compressed data");
                                                } else if self.external.c.memory.get(size) == 0 {
                                                    if self.external.c.memory.get(length_place) > 0 {
                                                        self.png_chunk_warning(png_ptr, c!(b"extra compressed data"));
                                                    }
                                                    self.png_crc_finish(png_ptr, self.external.c.memory.get(length_place));
                                                    finished = 1;
                                                    self.png_icc_set_sRGB(png_ptr, png_ptr.colorspace(), profile, self.external.c.memory.get(png_ptr.zstream().adler()));
                                                    if !info_ptr.is_null() {
                                                        self.png_free_data(png_ptr, info_ptr, 16, 0);
                                                        let value = self.png_malloc_base(png_ptr, keyword_length.wrapping_add(1) as u64).cast::<i8>();
                                                        self.external.c.memory.set(info_ptr.iccp_name(), value);
                                                        if !self.external.c.memory.get(info_ptr.iccp_name()).is_null() {
                                                            self.external.c.memory.memcpy(self.external.c.memory.get(info_ptr.iccp_name()).cast::<Void>(), keyword.cast::<Void>(), keyword_length.wrapping_add(1) as u64);
                                                            self.external.c.memory.set(info_ptr.iccp_proflen(), profile_length);
                                                            self.external.c.memory.set(info_ptr.iccp_profile(), profile);
                                                            self.external.c.memory.set(png_ptr.read_buffer(), Ptr::null());
                                                            self.external.c.memory.set(info_ptr.free_me(), self.external.c.memory.get(info_ptr.free_me()) | 16);
                                                            self.external.c.memory.set(info_ptr.valid(), self.external.c.memory.get(info_ptr.valid()) | 4096);
                                                        } else {
                                                            self.external.c.memory.set(png_ptr.colorspace().flags(), (self.external.c.memory.get(png_ptr.colorspace().flags()) as i32 | 32768) as u16);
                                                            errmsg = c!(b"out of memory");
                                                        }
                                                    }
                                                    if !info_ptr.is_null() {
                                                        self.png_colorspace_sync(png_ptr, info_ptr);
                                                    }
                                                    if errmsg.is_null() {
                                                        self.external.c.memory.set(png_ptr.zowner(), 0);
                                                        self.external.c.memory.leave(frame);
                                                        return;
                                                    }
                                                }
                                                if errmsg.is_null() {
                                                    errmsg = self.external.c.memory.get(png_ptr.zstream().msg());
                                                }
                                            }
                                        } else {
                                            errmsg = self.external.c.memory.get(png_ptr.zstream().msg());
                                        }
                                    } else {
                                        errmsg = c!(b"out of memory");
                                    }
                                }
                            }
                        } else {
                            errmsg = self.external.c.memory.get(png_ptr.zstream().msg());
                        }
                        self.external.c.memory.set(png_ptr.zowner(), 0);
                    } else {
                        errmsg = self.external.c.memory.get(png_ptr.zstream().msg());
                    }
                } else {
                    errmsg = c!(b"bad compression method");
                }
            } else {
                errmsg = c!(b"bad keyword");
            }
        } else {
            errmsg = c!(b"too many profiles");
        }
        if finished == 0 {
            self.png_crc_finish(png_ptr, self.external.c.memory.get(length_place));
        }
        self.external.c.memory.set(png_ptr.colorspace().flags(), (self.external.c.memory.get(png_ptr.colorspace().flags()) as i32 | 32768) as u16);
        self.png_colorspace_sync(png_ptr, info_ptr);
        if !errmsg.is_null() {
            self.png_chunk_benign_error(png_ptr, errmsg);
        }
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn png_handle_sPLT(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, length: u32) {
        let frame = self.external.c.memory.enter();
        let new_palette = self.external.c.memory.local::<PngSPLTStruct>(1);
        let mut entry_start: Ptr<u8> = Ptr::null();
        let mut buffer: Ptr<u8> = Ptr::null();
        let mut pp: Ptr<PngSPLTEntryStruct> = Ptr::null();
        let mut data_length: u32 = 0;
        let mut entry_size: i32 = 0;
        let mut i: i32 = 0;
        let skip: u32 = 0;
        let mut dl: u32 = 0;
        let mut max_dl: u64 = 0;
        if self.external.c.memory.get(png_ptr.user_chunk_cache_max()) != 0 {
            if self.external.c.memory.get(png_ptr.user_chunk_cache_max()) == 1 {
                self.png_crc_finish(png_ptr, length);
                self.external.c.memory.leave(frame);
                return;
            }
            self.external.c.memory.set(png_ptr.user_chunk_cache_max(), self.external.c.memory.get(png_ptr.user_chunk_cache_max()).wrapping_sub(1));
            if self.external.c.memory.get(png_ptr.user_chunk_cache_max()) == 1 {
                self.png_warning(png_ptr, c!(b"No space in chunk cache for sPLT"));
                self.png_crc_finish(png_ptr, length);
                self.external.c.memory.leave(frame);
                return;
            }
        }
        if self.external.c.memory.get(png_ptr.mode()) & 1 == 0 {
            self.png_chunk_error(png_ptr, c!(b"missing IHDR"));
        } else if self.external.c.memory.get(png_ptr.mode()) & 4 != 0 {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"out of place"));
            self.external.c.memory.leave(frame);
            return;
        }
        buffer = self.png_read_buffer(png_ptr, length.wrapping_add(1) as u64, 2);
        if buffer.is_null() {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"out of memory"));
            self.external.c.memory.leave(frame);
            return;
        }
        self.png_crc_read(png_ptr, buffer, length);
        if self.png_crc_finish(png_ptr, skip) != 0 {
            self.external.c.memory.leave(frame);
            return;
        }
        self.external.c.memory.set(buffer.at(length), 0);
        entry_start = buffer;
        while self.external.c.memory.get(entry_start) != 0 {
            entry_start = entry_start.at(1);
        }
        entry_start = entry_start.at(1);
        if length < 2 || entry_start > buffer.at(length.wrapping_sub(2)) {
            self.png_warning(png_ptr, c!(b"malformed sPLT chunk"));
            self.external.c.memory.leave(frame);
            return;
        }
        let old = entry_start;
        entry_start = old.at(1);
        self.external.c.memory.set(new_palette.depth(), self.external.c.memory.get(old));
        entry_size = if self.external.c.memory.get(new_palette.depth()) as i32 == 8 { 6 } else { 10 };
        data_length = length.wrapping_sub(entry_start.since(buffer) as u32);
        if data_length % entry_size as u32 != 0 {
            self.png_warning(png_ptr, c!(b"sPLT chunk has bad length"));
            self.external.c.memory.leave(frame);
            return;
        }
        dl = data_length / entry_size as u32;
        max_dl = 1844674407370955161;
        if dl as u64 > max_dl {
            self.png_warning(png_ptr, c!(b"sPLT chunk too long"));
            self.external.c.memory.leave(frame);
            return;
        }
        self.external.c.memory.set(new_palette.nentries(), (data_length / entry_size as u32) as i32);
        let value = self.png_malloc_warn(png_ptr, (self.external.c.memory.get(new_palette.nentries()) as u64).wrapping_mul(10)).cast::<PngSPLTEntryStruct>();
        self.external.c.memory.set(new_palette.entries(), value);
        if self.external.c.memory.get(new_palette.entries()).is_null() {
            self.png_warning(png_ptr, c!(b"sPLT chunk requires too much memory"));
            self.external.c.memory.leave(frame);
            return;
        }
        i = 0;
        while i < self.external.c.memory.get(new_palette.nentries()) {
            pp = self.external.c.memory.get(new_palette.entries()).at(i);
            if self.external.c.memory.get(new_palette.depth()) as i32 == 8 {
                let old_2 = entry_start;
                entry_start = old_2.at(1);
                self.external.c.memory.set(pp.red(), self.external.c.memory.get(old_2) as u16);
                let old_3 = entry_start;
                entry_start = old_3.at(1);
                self.external.c.memory.set(pp.green(), self.external.c.memory.get(old_3) as u16);
                let old_4 = entry_start;
                entry_start = old_4.at(1);
                self.external.c.memory.set(pp.blue(), self.external.c.memory.get(old_4) as u16);
                let old_5 = entry_start;
                entry_start = old_5.at(1);
                self.external.c.memory.set(pp.alpha(), self.external.c.memory.get(old_5) as u16);
            } else {
                self.external.c.memory.set(pp.red(), ((self.external.c.memory.get(entry_start) as u32) << 8).wrapping_add(self.external.c.memory.get(entry_start.at(1)) as u32) as u16);
                entry_start = entry_start.at(2);
                self.external.c.memory.set(pp.green(), ((self.external.c.memory.get(entry_start) as u32) << 8).wrapping_add(self.external.c.memory.get(entry_start.at(1)) as u32) as u16);
                entry_start = entry_start.at(2);
                self.external.c.memory.set(pp.blue(), ((self.external.c.memory.get(entry_start) as u32) << 8).wrapping_add(self.external.c.memory.get(entry_start.at(1)) as u32) as u16);
                entry_start = entry_start.at(2);
                self.external.c.memory.set(pp.alpha(), ((self.external.c.memory.get(entry_start) as u32) << 8).wrapping_add(self.external.c.memory.get(entry_start.at(1)) as u32) as u16);
                entry_start = entry_start.at(2);
            }
            self.external.c.memory.set(pp.frequency(), ((self.external.c.memory.get(entry_start) as u32) << 8).wrapping_add(self.external.c.memory.get(entry_start.at(1)) as u32) as u16);
            entry_start = entry_start.at(2);
            i += 1;
        }
        self.external.c.memory.set(new_palette.name(), buffer.cast::<i8>());
        self.png_set_sPLT(png_ptr, info_ptr, new_palette, 1);
        self.png_free(png_ptr, self.external.c.memory.get(new_palette.entries()).cast::<Void>());
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn png_handle_tRNS(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, length: u32) {
        let frame = self.external.c.memory.enter();
        let readbuf = self.external.c.memory.local::<u8>(256);
        let buf = self.external.c.memory.local::<u8>(2);
        let buf_2 = self.external.c.memory.local::<u8>(6);
        if self.external.c.memory.get(png_ptr.mode()) & 1 == 0 {
            self.png_chunk_error(png_ptr, c!(b"missing IHDR"));
        } else if self.external.c.memory.get(png_ptr.mode()) & 4 != 0 {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"out of place"));
            self.external.c.memory.leave(frame);
            return;
        } else if !info_ptr.is_null() && self.external.c.memory.get(info_ptr.valid()) & 16 != 0 {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"duplicate"));
            self.external.c.memory.leave(frame);
            return;
        }
        if self.external.c.memory.get(png_ptr.color_type()) as i32 == 0 {
            if length != 2 {
                self.png_crc_finish(png_ptr, length);
                self.png_chunk_benign_error(png_ptr, c!(b"invalid"));
                self.external.c.memory.leave(frame);
                return;
            }
            self.png_crc_read(png_ptr, buf, 2);
            self.external.c.memory.set(png_ptr.num_trans(), 1);
            self.external.c.memory.set(png_ptr.trans_color().gray(), ((self.external.c.memory.get(buf) as u32) << 8).wrapping_add(self.external.c.memory.get(buf.at(1)) as u32) as u16);
        } else if self.external.c.memory.get(png_ptr.color_type()) as i32 == 2 {
            if length != 6 {
                self.png_crc_finish(png_ptr, length);
                self.png_chunk_benign_error(png_ptr, c!(b"invalid"));
                self.external.c.memory.leave(frame);
                return;
            }
            self.png_crc_read(png_ptr, buf_2, length);
            self.external.c.memory.set(png_ptr.num_trans(), 1);
            self.external.c.memory.set(png_ptr.trans_color().red(), ((self.external.c.memory.get(buf_2) as u32) << 8).wrapping_add(self.external.c.memory.get(buf_2.at(1)) as u32) as u16);
            self.external.c.memory.set(png_ptr.trans_color().green(), ((self.external.c.memory.get(buf_2.at(2)) as u32) << 8).wrapping_add(self.external.c.memory.get(buf_2.at(2).at(1)) as u32) as u16);
            self.external.c.memory.set(png_ptr.trans_color().blue(), ((self.external.c.memory.get(buf_2.at(4)) as u32) << 8).wrapping_add(self.external.c.memory.get(buf_2.at(4).at(1)) as u32) as u16);
        } else if self.external.c.memory.get(png_ptr.color_type()) as i32 == 3 {
            if self.external.c.memory.get(png_ptr.mode()) & 2 == 0 {
                self.png_crc_finish(png_ptr, length);
                self.png_chunk_benign_error(png_ptr, c!(b"out of place"));
                self.external.c.memory.leave(frame);
                return;
            }
            if length > self.external.c.memory.get(png_ptr.num_palette()) as u32 || length > 256 || length == 0 {
                self.png_crc_finish(png_ptr, length);
                self.png_chunk_benign_error(png_ptr, c!(b"invalid"));
                self.external.c.memory.leave(frame);
                return;
            }
            self.png_crc_read(png_ptr, readbuf, length);
            self.external.c.memory.set(png_ptr.num_trans(), length as u16);
        } else {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"invalid with alpha channel"));
            self.external.c.memory.leave(frame);
            return;
        }
        if self.png_crc_finish(png_ptr, 0) != 0 {
            self.external.c.memory.set(png_ptr.num_trans(), 0);
            self.external.c.memory.leave(frame);
            return;
        }
        self.png_set_tRNS(png_ptr, info_ptr, readbuf, self.external.c.memory.get(png_ptr.num_trans()) as i32, png_ptr.trans_color());
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn png_handle_bKGD(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, length: u32) {
        let frame = self.external.c.memory.enter();
        let buf = self.external.c.memory.local::<u8>(6);
        let background = self.external.c.memory.local::<PngColor16Struct>(1);
        let mut truelen: u32 = 0;
        if self.external.c.memory.get(png_ptr.mode()) & 1 == 0 {
            self.png_chunk_error(png_ptr, c!(b"missing IHDR"));
        } else if self.external.c.memory.get(png_ptr.mode()) & 4 != 0 || self.external.c.memory.get(png_ptr.color_type()) as i32 == 3 && self.external.c.memory.get(png_ptr.mode()) & 2 == 0 {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"out of place"));
            self.external.c.memory.leave(frame);
            return;
        } else if !info_ptr.is_null() && self.external.c.memory.get(info_ptr.valid()) & 32 != 0 {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"duplicate"));
            self.external.c.memory.leave(frame);
            return;
        }
        if self.external.c.memory.get(png_ptr.color_type()) as i32 == 3 {
            truelen = 1;
        } else if self.external.c.memory.get(png_ptr.color_type()) as i32 & 2 != 0 {
            truelen = 6;
        } else {
            truelen = 2;
        }
        if length != truelen {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"invalid"));
            self.external.c.memory.leave(frame);
            return;
        }
        self.png_crc_read(png_ptr, buf, truelen);
        if self.png_crc_finish(png_ptr, 0) != 0 {
            self.external.c.memory.leave(frame);
            return;
        }
        if self.external.c.memory.get(png_ptr.color_type()) as i32 == 3 {
            self.external.c.memory.set(background.index(), self.external.c.memory.get(buf));
            if !info_ptr.is_null() && self.external.c.memory.get(info_ptr.num_palette()) as i32 != 0 {
                if self.external.c.memory.get(buf) as i32 >= self.external.c.memory.get(info_ptr.num_palette()) as i32 {
                    self.png_chunk_benign_error(png_ptr, c!(b"invalid index"));
                    self.external.c.memory.leave(frame);
                    return;
                }
                self.external.c.memory.set(background.red(), self.external.c.memory.get(self.external.c.memory.get(png_ptr.palette()).at(self.external.c.memory.get(buf)).red()) as u16);
                self.external.c.memory.set(background.green(), self.external.c.memory.get(self.external.c.memory.get(png_ptr.palette()).at(self.external.c.memory.get(buf)).green()) as u16);
                self.external.c.memory.set(background.blue(), self.external.c.memory.get(self.external.c.memory.get(png_ptr.palette()).at(self.external.c.memory.get(buf)).blue()) as u16);
            } else {
                self.external.c.memory.set(background.blue(), 0);
                self.external.c.memory.set(background.green(), 0);
                self.external.c.memory.set(background.red(), 0);
            }
            self.external.c.memory.set(background.gray(), 0);
        } else if self.external.c.memory.get(png_ptr.color_type()) as i32 & 2 == 0 {
            if (self.external.c.memory.get(png_ptr.bit_depth()) as i32) <= 8 {
                if self.external.c.memory.get(buf) as i32 != 0 || self.external.c.memory.get(buf.at(1)) as u32 >= (1_i32 << self.external.c.memory.get(png_ptr.bit_depth()) as i32) as u32 {
                    self.png_chunk_benign_error(png_ptr, c!(b"invalid gray level"));
                    self.external.c.memory.leave(frame);
                    return;
                }
            }
            self.external.c.memory.set(background.index(), 0);
            let value = ((self.external.c.memory.get(buf) as u32) << 8).wrapping_add(self.external.c.memory.get(buf.at(1)) as u32) as u16;
            self.external.c.memory.set(background.gray(), value);
            let value_2 = value;
            self.external.c.memory.set(background.blue(), value_2);
            let value_3 = value_2;
            self.external.c.memory.set(background.green(), value_3);
            self.external.c.memory.set(background.red(), value_3);
        } else {
            if (self.external.c.memory.get(png_ptr.bit_depth()) as i32) <= 8 {
                if self.external.c.memory.get(buf) as i32 != 0 || self.external.c.memory.get(buf.at(2)) as i32 != 0 || self.external.c.memory.get(buf.at(4)) as i32 != 0 {
                    self.png_chunk_benign_error(png_ptr, c!(b"invalid color"));
                    self.external.c.memory.leave(frame);
                    return;
                }
            }
            self.external.c.memory.set(background.index(), 0);
            self.external.c.memory.set(background.red(), ((self.external.c.memory.get(buf) as u32) << 8).wrapping_add(self.external.c.memory.get(buf.at(1)) as u32) as u16);
            self.external.c.memory.set(background.green(), ((self.external.c.memory.get(buf.at(2)) as u32) << 8).wrapping_add(self.external.c.memory.get(buf.at(2).at(1)) as u32) as u16);
            self.external.c.memory.set(background.blue(), ((self.external.c.memory.get(buf.at(4)) as u32) << 8).wrapping_add(self.external.c.memory.get(buf.at(4).at(1)) as u32) as u16);
            self.external.c.memory.set(background.gray(), 0);
        }
        self.png_set_bKGD(png_ptr, info_ptr, background);
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn png_handle_eXIf(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, length: u32) {
        let frame = self.external.c.memory.enter();
        let buf = self.external.c.memory.local::<u8>(1);
        let mut i: u32 = 0;
        if self.external.c.memory.get(png_ptr.mode()) & 1 == 0 {
            self.png_chunk_error(png_ptr, c!(b"missing IHDR"));
        }
        if length < 2 {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"too short"));
            self.external.c.memory.leave(frame);
            return;
        } else if info_ptr.is_null() || self.external.c.memory.get(info_ptr.valid()) & 65536 != 0 {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"duplicate"));
            self.external.c.memory.leave(frame);
            return;
        }
        self.external.c.memory.set(info_ptr.free_me(), self.external.c.memory.get(info_ptr.free_me()) | 32768);
        let value = self.png_malloc_warn(png_ptr, length as u64).cast::<u8>();
        self.external.c.memory.set(info_ptr.eXIf_buf(), value);
        if self.external.c.memory.get(info_ptr.eXIf_buf()).is_null() {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"out of memory"));
            self.external.c.memory.leave(frame);
            return;
        }
        i = 0;
        while i < length {
            self.png_crc_read(png_ptr, buf, 1);
            self.external.c.memory.set(self.external.c.memory.get(info_ptr.eXIf_buf()).at(i), self.external.c.memory.get(buf));
            if i == 1 {
                if self.external.c.memory.get(buf) as i32 != b'M' as i32 && self.external.c.memory.get(buf) as i32 != b'I' as i32 || self.external.c.memory.get(self.external.c.memory.get(info_ptr.eXIf_buf())) as i32 != self.external.c.memory.get(buf) as i32 {
                    self.png_crc_finish(png_ptr, length.wrapping_sub(2));
                    self.png_chunk_benign_error(png_ptr, c!(b"incorrect byte-order specifier"));
                    self.png_free(png_ptr, self.external.c.memory.get(info_ptr.eXIf_buf()).cast::<Void>());
                    self.external.c.memory.set(info_ptr.eXIf_buf(), Ptr::null());
                    self.external.c.memory.leave(frame);
                    return;
                }
            }
            i = i.wrapping_add(1);
        }
        if self.png_crc_finish(png_ptr, 0) == 0 {
            self.png_set_eXIf_1(png_ptr, info_ptr, length, self.external.c.memory.get(info_ptr.eXIf_buf()));
        }
        self.png_free(png_ptr, self.external.c.memory.get(info_ptr.eXIf_buf()).cast::<Void>());
        self.external.c.memory.set(info_ptr.eXIf_buf(), Ptr::null());
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn png_handle_hIST(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, length: u32) {
        let frame = self.external.c.memory.enter();
        let readbuf = self.external.c.memory.local::<u16>(256);
        let buf = self.external.c.memory.local::<u8>(2);
        let mut num: u32 = 0;
        let mut i: u32 = 0;
        if self.external.c.memory.get(png_ptr.mode()) & 1 == 0 {
            self.png_chunk_error(png_ptr, c!(b"missing IHDR"));
        } else if self.external.c.memory.get(png_ptr.mode()) & 4 != 0 || self.external.c.memory.get(png_ptr.mode()) & 2 == 0 {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"out of place"));
            self.external.c.memory.leave(frame);
            return;
        } else if !info_ptr.is_null() && self.external.c.memory.get(info_ptr.valid()) & 64 != 0 {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"duplicate"));
            self.external.c.memory.leave(frame);
            return;
        }
        num = length / 2;
        if length != num.wrapping_mul(2) || num != self.external.c.memory.get(png_ptr.num_palette()) as u32 || num > 256 {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"invalid"));
            self.external.c.memory.leave(frame);
            return;
        }
        i = 0;
        while i < num {
            self.png_crc_read(png_ptr, buf, 2);
            self.external.c.memory.set(readbuf.at(i), ((self.external.c.memory.get(buf) as u32) << 8).wrapping_add(self.external.c.memory.get(buf.at(1)) as u32) as u16);
            i = i.wrapping_add(1);
        }
        if self.png_crc_finish(png_ptr, 0) != 0 {
            self.external.c.memory.leave(frame);
            return;
        }
        self.png_set_hIST(png_ptr, info_ptr, readbuf);
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn png_handle_pHYs(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, length: u32) {
        let frame = self.external.c.memory.enter();
        let buf = self.external.c.memory.local::<u8>(9);
        let mut res_x: u32 = 0;
        let mut res_y: u32 = 0;
        let mut unit_type: i32 = 0;
        if self.external.c.memory.get(png_ptr.mode()) & 1 == 0 {
            self.png_chunk_error(png_ptr, c!(b"missing IHDR"));
        } else if self.external.c.memory.get(png_ptr.mode()) & 4 != 0 {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"out of place"));
            self.external.c.memory.leave(frame);
            return;
        } else if !info_ptr.is_null() && self.external.c.memory.get(info_ptr.valid()) & 128 != 0 {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"duplicate"));
            self.external.c.memory.leave(frame);
            return;
        }
        if length != 9 {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"invalid"));
            self.external.c.memory.leave(frame);
            return;
        }
        self.png_crc_read(png_ptr, buf, 9);
        if self.png_crc_finish(png_ptr, 0) != 0 {
            self.external.c.memory.leave(frame);
            return;
        }
        res_x = ((self.external.c.memory.get(buf) as u32) << 24).wrapping_add((self.external.c.memory.get(buf.at(1)) as u32) << 16).wrapping_add((self.external.c.memory.get(buf.at(2)) as u32) << 8).wrapping_add(self.external.c.memory.get(buf.at(3)) as u32);
        res_y = ((self.external.c.memory.get(buf.at(4)) as u32) << 24).wrapping_add((self.external.c.memory.get(buf.at(4).at(1)) as u32) << 16).wrapping_add((self.external.c.memory.get(buf.at(4).at(2)) as u32) << 8).wrapping_add(self.external.c.memory.get(buf.at(4).at(3)) as u32);
        unit_type = self.external.c.memory.get(buf.at(8)) as i32;
        self.png_set_pHYs(png_ptr, info_ptr, res_x, res_y, unit_type);
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn png_handle_oFFs(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, length: u32) {
        let frame = self.external.c.memory.enter();
        let buf = self.external.c.memory.local::<u8>(9);
        let mut offset_x: i32 = 0;
        let mut offset_y: i32 = 0;
        let mut unit_type: i32 = 0;
        if self.external.c.memory.get(png_ptr.mode()) & 1 == 0 {
            self.png_chunk_error(png_ptr, c!(b"missing IHDR"));
        } else if self.external.c.memory.get(png_ptr.mode()) & 4 != 0 {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"out of place"));
            self.external.c.memory.leave(frame);
            return;
        } else if !info_ptr.is_null() && self.external.c.memory.get(info_ptr.valid()) & 256 != 0 {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"duplicate"));
            self.external.c.memory.leave(frame);
            return;
        }
        if length != 9 {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"invalid"));
            self.external.c.memory.leave(frame);
            return;
        }
        self.png_crc_read(png_ptr, buf, 9);
        if self.png_crc_finish(png_ptr, 0) != 0 {
            self.external.c.memory.leave(frame);
            return;
        }
        offset_x = if self.external.c.memory.get(buf) as i32 & 128 != 0 { -(((((self.external.c.memory.get(buf) as u32) << 24).wrapping_add((self.external.c.memory.get(buf.at(1)) as u32) << 16).wrapping_add((self.external.c.memory.get(buf.at(2)) as u32) << 8).wrapping_add(self.external.c.memory.get(buf.at(3)) as u32) ^ 4294967295).wrapping_add(1) & 2147483647) as i32) } else { ((self.external.c.memory.get(buf) as u32) << 24).wrapping_add((self.external.c.memory.get(buf.at(1)) as u32) << 16).wrapping_add((self.external.c.memory.get(buf.at(2)) as u32) << 8).wrapping_add(self.external.c.memory.get(buf.at(3)) as u32) as i32 };
        offset_y = if self.external.c.memory.get(buf.at(4)) as i32 & 128 != 0 { -(((((self.external.c.memory.get(buf.at(4)) as u32) << 24).wrapping_add((self.external.c.memory.get(buf.at(4).at(1)) as u32) << 16).wrapping_add((self.external.c.memory.get(buf.at(4).at(2)) as u32) << 8).wrapping_add(self.external.c.memory.get(buf.at(4).at(3)) as u32) ^ 4294967295).wrapping_add(1) & 2147483647) as i32) } else { ((self.external.c.memory.get(buf.at(4)) as u32) << 24).wrapping_add((self.external.c.memory.get(buf.at(4).at(1)) as u32) << 16).wrapping_add((self.external.c.memory.get(buf.at(4).at(2)) as u32) << 8).wrapping_add(self.external.c.memory.get(buf.at(4).at(3)) as u32) as i32 };
        unit_type = self.external.c.memory.get(buf.at(8)) as i32;
        self.png_set_oFFs(png_ptr, info_ptr, offset_x, offset_y, unit_type);
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn png_handle_pCAL(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, length: u32) {
        let mut X0_: i32 = 0;
        let mut X1_: i32 = 0;
        let mut type_: u8 = 0;
        let mut nparams: u8 = 0;
        let mut buffer: Ptr<u8> = Ptr::null();
        let mut buf: Ptr<u8> = Ptr::null();
        let mut units: Ptr<u8> = Ptr::null();
        let mut endptr: Ptr<u8> = Ptr::null();
        let mut params: Ptr<Ptr<i8>> = Ptr::null();
        let mut i: i32 = 0;
        if self.external.c.memory.get(png_ptr.mode()) & 1 == 0 {
            self.png_chunk_error(png_ptr, c!(b"missing IHDR"));
        } else if self.external.c.memory.get(png_ptr.mode()) & 4 != 0 {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"out of place"));
            return;
        } else if !info_ptr.is_null() && self.external.c.memory.get(info_ptr.valid()) & 1024 != 0 {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"duplicate"));
            return;
        }
        buffer = self.png_read_buffer(png_ptr, length.wrapping_add(1) as u64, 2);
        if buffer.is_null() {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"out of memory"));
            return;
        }
        self.png_crc_read(png_ptr, buffer, length);
        if self.png_crc_finish(png_ptr, 0) != 0 {
            return;
        }
        self.external.c.memory.set(buffer.at(length), 0);
        buf = buffer;
        while self.external.c.memory.get(buf) != 0 {
            buf = buf.at(1);
        }
        endptr = buffer.at(length);
        if endptr.since(buf) <= 12 {
            self.png_chunk_benign_error(png_ptr, c!(b"invalid"));
            return;
        }
        X0_ = if self.external.c.memory.get(buf.at(1)) as i32 & 128 != 0 { -(((((self.external.c.memory.get(buf.at(1)) as u32) << 24).wrapping_add((self.external.c.memory.get(buf.at(1).at(1)) as u32) << 16).wrapping_add((self.external.c.memory.get(buf.at(1).at(2)) as u32) << 8).wrapping_add(self.external.c.memory.get(buf.at(1).at(3)) as u32) ^ 4294967295).wrapping_add(1) & 2147483647) as i32) } else { ((self.external.c.memory.get(buf.at(1)) as u32) << 24).wrapping_add((self.external.c.memory.get(buf.at(1).at(1)) as u32) << 16).wrapping_add((self.external.c.memory.get(buf.at(1).at(2)) as u32) << 8).wrapping_add(self.external.c.memory.get(buf.at(1).at(3)) as u32) as i32 };
        X1_ = if self.external.c.memory.get(buf.at(5)) as i32 & 128 != 0 { -(((((self.external.c.memory.get(buf.at(5)) as u32) << 24).wrapping_add((self.external.c.memory.get(buf.at(5).at(1)) as u32) << 16).wrapping_add((self.external.c.memory.get(buf.at(5).at(2)) as u32) << 8).wrapping_add(self.external.c.memory.get(buf.at(5).at(3)) as u32) ^ 4294967295).wrapping_add(1) & 2147483647) as i32) } else { ((self.external.c.memory.get(buf.at(5)) as u32) << 24).wrapping_add((self.external.c.memory.get(buf.at(5).at(1)) as u32) << 16).wrapping_add((self.external.c.memory.get(buf.at(5).at(2)) as u32) << 8).wrapping_add(self.external.c.memory.get(buf.at(5).at(3)) as u32) as i32 };
        type_ = self.external.c.memory.get(buf.at(9));
        nparams = self.external.c.memory.get(buf.at(10));
        units = buf.at(11);
        if type_ as i32 == 0 && nparams as i32 != 2 || type_ as i32 == 1 && nparams as i32 != 3 || type_ as i32 == 2 && nparams as i32 != 3 || type_ as i32 == 3 && nparams as i32 != 4 {
            self.png_chunk_benign_error(png_ptr, c!(b"invalid parameter count"));
            return;
        } else if type_ as i32 >= 4 {
            self.png_chunk_benign_error(png_ptr, c!(b"unrecognized equation type"));
        }
        buf = units;
        while self.external.c.memory.get(buf) != 0 {
            buf = buf.at(1);
        }
        params = self.png_malloc_warn(png_ptr, (nparams as u64).wrapping_mul(8)).cast::<Ptr<i8>>();
        if params.is_null() {
            self.png_chunk_benign_error(png_ptr, c!(b"out of memory"));
            return;
        }
        i = 0;
        while i < nparams as i32 {
            buf = buf.at(1);
            self.external.c.memory.set(params.at(i), buf.cast::<i8>());
            while buf <= endptr && self.external.c.memory.get(buf) as i32 != 0 {
                buf = buf.at(1);
            }
            if buf > endptr {
                self.png_free(png_ptr, params.cast::<Void>());
                self.png_chunk_benign_error(png_ptr, c!(b"invalid data"));
                return;
            }
            i += 1;
        }
        self.png_set_pCAL(png_ptr, info_ptr, buffer.cast::<i8>(), X0_, X1_, type_ as i32, nparams as i32, units.cast::<i8>(), params);
        self.png_free(png_ptr, params.cast::<Void>());
    }

    pub(crate) fn png_handle_sCAL(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, length: u32) {
        let frame = self.external.c.memory.enter();
        let i = self.external.c.memory.local::<u64>(1);
        let state = self.external.c.memory.local::<i32>(1);
        let mut buffer: Ptr<u8> = Ptr::null();
        if self.external.c.memory.get(png_ptr.mode()) & 1 == 0 {
            self.png_chunk_error(png_ptr, c!(b"missing IHDR"));
        } else if self.external.c.memory.get(png_ptr.mode()) & 4 != 0 {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"out of place"));
            self.external.c.memory.leave(frame);
            return;
        } else if !info_ptr.is_null() && self.external.c.memory.get(info_ptr.valid()) & 16384 != 0 {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"duplicate"));
            self.external.c.memory.leave(frame);
            return;
        } else if length < 4 {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"invalid"));
            self.external.c.memory.leave(frame);
            return;
        }
        buffer = self.png_read_buffer(png_ptr, length.wrapping_add(1) as u64, 2);
        if buffer.is_null() {
            self.png_chunk_benign_error(png_ptr, c!(b"out of memory"));
            self.png_crc_finish(png_ptr, length);
            self.external.c.memory.leave(frame);
            return;
        }
        self.png_crc_read(png_ptr, buffer, length);
        self.external.c.memory.set(buffer.at(length), 0);
        if self.png_crc_finish(png_ptr, 0) != 0 {
            self.external.c.memory.leave(frame);
            return;
        }
        if self.external.c.memory.get(buffer) as i32 != 1 && self.external.c.memory.get(buffer) as i32 != 2 {
            self.png_chunk_benign_error(png_ptr, c!(b"invalid unit"));
            self.external.c.memory.leave(frame);
            return;
        }
        self.external.c.memory.set(i, 1);
        self.external.c.memory.set(state, 0);
        if self.png_check_fp_number(buffer.cast::<i8>(), length as u64, state, i) == 0 || self.external.c.memory.get(i) >= length as u64 || {
            let old = self.external.c.memory.get(i);
            self.external.c.memory.set(i, old.wrapping_add(1));
            self.external.c.memory.get(buffer.at(old)) as i32 != 0
        } {
            self.png_chunk_benign_error(png_ptr, c!(b"bad width format"));
        } else if self.external.c.memory.get(state) & 392 != 264 {
            self.png_chunk_benign_error(png_ptr, c!(b"non-positive width"));
        } else {
            let heighti: u64 = self.external.c.memory.get(i);
            self.external.c.memory.set(state, 0);
            if self.png_check_fp_number(buffer.cast::<i8>(), length as u64, state, i) == 0 || self.external.c.memory.get(i) != length as u64 {
                self.png_chunk_benign_error(png_ptr, c!(b"bad height format"));
            } else if self.external.c.memory.get(state) & 392 != 264 {
                self.png_chunk_benign_error(png_ptr, c!(b"non-positive height"));
            } else {
                self.png_set_sCAL_s(png_ptr, info_ptr, self.external.c.memory.get(buffer) as i32, buffer.cast::<i8>().at(1), buffer.cast::<i8>().at(heighti));
            }
        }
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn png_handle_tIME(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, length: u32) {
        let frame = self.external.c.memory.enter();
        let buf = self.external.c.memory.local::<u8>(7);
        let mod_time = self.external.c.memory.local::<PngTimeStruct>(1);
        if self.external.c.memory.get(png_ptr.mode()) & 1 == 0 {
            self.png_chunk_error(png_ptr, c!(b"missing IHDR"));
        } else if !info_ptr.is_null() && self.external.c.memory.get(info_ptr.valid()) & 512 != 0 {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"duplicate"));
            self.external.c.memory.leave(frame);
            return;
        }
        if self.external.c.memory.get(png_ptr.mode()) & 4 != 0 {
            self.external.c.memory.set(png_ptr.mode(), self.external.c.memory.get(png_ptr.mode()) | 8);
        }
        if length != 7 {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"invalid"));
            self.external.c.memory.leave(frame);
            return;
        }
        self.png_crc_read(png_ptr, buf, 7);
        if self.png_crc_finish(png_ptr, 0) != 0 {
            self.external.c.memory.leave(frame);
            return;
        }
        self.external.c.memory.set(mod_time.second(), self.external.c.memory.get(buf.at(6)));
        self.external.c.memory.set(mod_time.minute(), self.external.c.memory.get(buf.at(5)));
        self.external.c.memory.set(mod_time.hour(), self.external.c.memory.get(buf.at(4)));
        self.external.c.memory.set(mod_time.day(), self.external.c.memory.get(buf.at(3)));
        self.external.c.memory.set(mod_time.month(), self.external.c.memory.get(buf.at(2)));
        self.external.c.memory.set(mod_time.year(), ((self.external.c.memory.get(buf) as u32) << 8).wrapping_add(self.external.c.memory.get(buf.at(1)) as u32) as u16);
        self.png_set_tIME(png_ptr, info_ptr, mod_time);
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn png_handle_tEXt(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, length: u32) {
        let frame = self.external.c.memory.enter();
        let text_info = self.external.c.memory.local::<PngTextStruct>(1);
        let mut buffer: Ptr<u8> = Ptr::null();
        let mut key: Ptr<i8> = Ptr::null();
        let mut text: Ptr<i8> = Ptr::null();
        let skip: u32 = 0;
        if self.external.c.memory.get(png_ptr.user_chunk_cache_max()) != 0 {
            if self.external.c.memory.get(png_ptr.user_chunk_cache_max()) == 1 {
                self.png_crc_finish(png_ptr, length);
                self.external.c.memory.leave(frame);
                return;
            }
            self.external.c.memory.set(png_ptr.user_chunk_cache_max(), self.external.c.memory.get(png_ptr.user_chunk_cache_max()).wrapping_sub(1));
            if self.external.c.memory.get(png_ptr.user_chunk_cache_max()) == 1 {
                self.png_crc_finish(png_ptr, length);
                self.png_chunk_benign_error(png_ptr, c!(b"no space in chunk cache"));
                self.external.c.memory.leave(frame);
                return;
            }
        }
        if self.external.c.memory.get(png_ptr.mode()) & 1 == 0 {
            self.png_chunk_error(png_ptr, c!(b"missing IHDR"));
        }
        if self.external.c.memory.get(png_ptr.mode()) & 4 != 0 {
            self.external.c.memory.set(png_ptr.mode(), self.external.c.memory.get(png_ptr.mode()) | 8);
        }
        buffer = self.png_read_buffer(png_ptr, length.wrapping_add(1) as u64, 1);
        if buffer.is_null() {
            self.png_chunk_benign_error(png_ptr, c!(b"out of memory"));
            self.external.c.memory.leave(frame);
            return;
        }
        self.png_crc_read(png_ptr, buffer, length);
        if self.png_crc_finish(png_ptr, skip) != 0 {
            self.external.c.memory.leave(frame);
            return;
        }
        key = buffer.cast::<i8>();
        self.external.c.memory.set(key.at(length), 0);
        text = key;
        while self.external.c.memory.get(text) != 0 {
            text = text.at(1);
        }
        if text != key.at(length) {
            text = text.at(1);
        }
        self.external.c.memory.set(text_info.compression(), -1);
        self.external.c.memory.set(text_info.key(), key);
        self.external.c.memory.set(text_info.lang(), Ptr::null());
        self.external.c.memory.set(text_info.lang_key(), Ptr::null());
        self.external.c.memory.set(text_info.itxt_length(), 0);
        self.external.c.memory.set(text_info.text(), text);
        let value = self.external.c.memory.strlen(text);
        self.external.c.memory.set(text_info.text_length(), value);
        if self.png_set_text_2(png_ptr, info_ptr, text_info, 1) != 0 {
            self.png_warning(png_ptr, c!(b"Insufficient memory to process text chunk"));
        }
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn png_handle_zTXt(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, length: u32) {
        let frame = self.external.c.memory.enter();
        let uncompressed_length = self.external.c.memory.local::<u64>(1);
        let text = self.external.c.memory.local::<PngTextStruct>(1);
        let mut errmsg: Ptr<i8> = Ptr::null();
        let mut buffer: Ptr<u8> = Ptr::null();
        let mut keyword_length: u32 = 0;
        if self.external.c.memory.get(png_ptr.user_chunk_cache_max()) != 0 {
            if self.external.c.memory.get(png_ptr.user_chunk_cache_max()) == 1 {
                self.png_crc_finish(png_ptr, length);
                self.external.c.memory.leave(frame);
                return;
            }
            self.external.c.memory.set(png_ptr.user_chunk_cache_max(), self.external.c.memory.get(png_ptr.user_chunk_cache_max()).wrapping_sub(1));
            if self.external.c.memory.get(png_ptr.user_chunk_cache_max()) == 1 {
                self.png_crc_finish(png_ptr, length);
                self.png_chunk_benign_error(png_ptr, c!(b"no space in chunk cache"));
                self.external.c.memory.leave(frame);
                return;
            }
        }
        if self.external.c.memory.get(png_ptr.mode()) & 1 == 0 {
            self.png_chunk_error(png_ptr, c!(b"missing IHDR"));
        }
        if self.external.c.memory.get(png_ptr.mode()) & 4 != 0 {
            self.external.c.memory.set(png_ptr.mode(), self.external.c.memory.get(png_ptr.mode()) | 8);
        }
        buffer = self.png_read_buffer(png_ptr, length as u64, 2);
        if buffer.is_null() {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"out of memory"));
            self.external.c.memory.leave(frame);
            return;
        }
        self.png_crc_read(png_ptr, buffer, length);
        if self.png_crc_finish(png_ptr, 0) != 0 {
            self.external.c.memory.leave(frame);
            return;
        }
        keyword_length = 0;
        while keyword_length < length && self.external.c.memory.get(buffer.at(keyword_length)) as i32 != 0 {
            keyword_length = keyword_length.wrapping_add(1);
        }
        if keyword_length > 79 || keyword_length < 1 {
            errmsg = c!(b"bad keyword");
        } else if keyword_length.wrapping_add(3) > length {
            errmsg = c!(b"truncated");
        } else if self.external.c.memory.get(buffer.at(keyword_length.wrapping_add(1))) as i32 != 0 {
            errmsg = c!(b"unknown compression type");
        } else {
            self.external.c.memory.set(uncompressed_length, 18446744073709551615);
            if self.png_decompress_chunk(png_ptr, length, keyword_length.wrapping_add(2), uncompressed_length, 1) == 1 {
                if self.external.c.memory.get(png_ptr.read_buffer()).is_null() {
                    errmsg = c!(b"Read failure in png_handle_zTXt");
                } else {
                    buffer = self.external.c.memory.get(png_ptr.read_buffer());
                    self.external.c.memory.set(buffer.at(self.external.c.memory.get(uncompressed_length).wrapping_add(keyword_length.wrapping_add(2) as u64)), 0);
                    self.external.c.memory.set(text.compression(), 0);
                    self.external.c.memory.set(text.key(), buffer.cast::<i8>());
                    self.external.c.memory.set(text.text(), buffer.at(keyword_length).at(2).cast::<i8>());
                    self.external.c.memory.set(text.text_length(), self.external.c.memory.get(uncompressed_length));
                    self.external.c.memory.set(text.itxt_length(), 0);
                    self.external.c.memory.set(text.lang(), Ptr::null());
                    self.external.c.memory.set(text.lang_key(), Ptr::null());
                    if self.png_set_text_2(png_ptr, info_ptr, text, 1) != 0 {
                        errmsg = c!(b"insufficient memory");
                    }
                }
            } else {
                errmsg = self.external.c.memory.get(png_ptr.zstream().msg());
            }
        }
        if !errmsg.is_null() {
            self.png_chunk_benign_error(png_ptr, errmsg);
        }
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn png_handle_iTXt(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, length: u32) {
        let frame = self.external.c.memory.enter();
        let uncompressed_length = self.external.c.memory.local::<u64>(1);
        let text = self.external.c.memory.local::<PngTextStruct>(1);
        let mut errmsg: Ptr<i8> = Ptr::null();
        let mut buffer: Ptr<u8> = Ptr::null();
        let mut prefix_length: u32 = 0;
        if self.external.c.memory.get(png_ptr.user_chunk_cache_max()) != 0 {
            if self.external.c.memory.get(png_ptr.user_chunk_cache_max()) == 1 {
                self.png_crc_finish(png_ptr, length);
                self.external.c.memory.leave(frame);
                return;
            }
            self.external.c.memory.set(png_ptr.user_chunk_cache_max(), self.external.c.memory.get(png_ptr.user_chunk_cache_max()).wrapping_sub(1));
            if self.external.c.memory.get(png_ptr.user_chunk_cache_max()) == 1 {
                self.png_crc_finish(png_ptr, length);
                self.png_chunk_benign_error(png_ptr, c!(b"no space in chunk cache"));
                self.external.c.memory.leave(frame);
                return;
            }
        }
        if self.external.c.memory.get(png_ptr.mode()) & 1 == 0 {
            self.png_chunk_error(png_ptr, c!(b"missing IHDR"));
        }
        if self.external.c.memory.get(png_ptr.mode()) & 4 != 0 {
            self.external.c.memory.set(png_ptr.mode(), self.external.c.memory.get(png_ptr.mode()) | 8);
        }
        buffer = self.png_read_buffer(png_ptr, length.wrapping_add(1) as u64, 1);
        if buffer.is_null() {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"out of memory"));
            self.external.c.memory.leave(frame);
            return;
        }
        self.png_crc_read(png_ptr, buffer, length);
        if self.png_crc_finish(png_ptr, 0) != 0 {
            self.external.c.memory.leave(frame);
            return;
        }
        prefix_length = 0;
        while prefix_length < length && self.external.c.memory.get(buffer.at(prefix_length)) as i32 != 0 {
            prefix_length = prefix_length.wrapping_add(1);
        }
        if prefix_length > 79 || prefix_length < 1 {
            errmsg = c!(b"bad keyword");
        } else if prefix_length.wrapping_add(5) > length {
            errmsg = c!(b"truncated");
        } else if self.external.c.memory.get(buffer.at(prefix_length.wrapping_add(1))) as i32 == 0 || self.external.c.memory.get(buffer.at(prefix_length.wrapping_add(1))) as i32 == 1 && self.external.c.memory.get(buffer.at(prefix_length.wrapping_add(2))) as i32 == 0 {
            let compressed: i32 = i32::from(self.external.c.memory.get(buffer.at(prefix_length.wrapping_add(1))) as i32 != 0);
            let mut language_offset: u32 = 0;
            let mut translated_keyword_offset: u32 = 0;
            self.external.c.memory.set(uncompressed_length, 0);
            prefix_length = prefix_length.wrapping_add(3);
            language_offset = prefix_length;
            while prefix_length < length && self.external.c.memory.get(buffer.at(prefix_length)) as i32 != 0 {
                prefix_length = prefix_length.wrapping_add(1);
            }
            prefix_length = prefix_length.wrapping_add(1);
            translated_keyword_offset = prefix_length;
            while prefix_length < length && self.external.c.memory.get(buffer.at(prefix_length)) as i32 != 0 {
                prefix_length = prefix_length.wrapping_add(1);
            }
            prefix_length = prefix_length.wrapping_add(1);
            if compressed == 0 && prefix_length <= length {
                self.external.c.memory.set(uncompressed_length, length.wrapping_sub(prefix_length) as u64);
            } else if compressed != 0 && prefix_length < length {
                self.external.c.memory.set(uncompressed_length, 18446744073709551615);
                if self.png_decompress_chunk(png_ptr, length, prefix_length, uncompressed_length, 1) == 1 {
                    buffer = self.external.c.memory.get(png_ptr.read_buffer());
                } else {
                    errmsg = self.external.c.memory.get(png_ptr.zstream().msg());
                }
            } else {
                errmsg = c!(b"truncated");
            }
            if errmsg.is_null() {
                self.external.c.memory.set(buffer.at(self.external.c.memory.get(uncompressed_length).wrapping_add(prefix_length as u64)), 0);
                if compressed == 0 {
                    self.external.c.memory.set(text.compression(), 1);
                } else {
                    self.external.c.memory.set(text.compression(), 2);
                }
                self.external.c.memory.set(text.key(), buffer.cast::<i8>());
                self.external.c.memory.set(text.lang(), buffer.cast::<i8>().at(language_offset));
                self.external.c.memory.set(text.lang_key(), buffer.cast::<i8>().at(translated_keyword_offset));
                self.external.c.memory.set(text.text(), buffer.cast::<i8>().at(prefix_length));
                self.external.c.memory.set(text.text_length(), 0);
                self.external.c.memory.set(text.itxt_length(), self.external.c.memory.get(uncompressed_length));
                if self.png_set_text_2(png_ptr, info_ptr, text, 1) != 0 {
                    errmsg = c!(b"insufficient memory");
                }
            }
        } else {
            errmsg = c!(b"bad compression info");
        }
        if !errmsg.is_null() {
            self.png_chunk_benign_error(png_ptr, errmsg);
        }
        self.external.c.memory.leave(frame);
    }

    fn png_cache_unknown_chunk(&mut self, png_ptr: Ptr<PngStructDef>, length: u32) -> i32 {
        let mut limit: u64 = 18446744073709551615;
        if !self.external.c.memory.get(png_ptr.unknown_chunk().data()).is_null() {
            self.png_free(png_ptr, self.external.c.memory.get(png_ptr.unknown_chunk().data()).cast::<Void>());
            self.external.c.memory.set(png_ptr.unknown_chunk().data(), Ptr::null());
        }
        if self.external.c.memory.get(png_ptr.user_chunk_malloc_max()) > 0 && self.external.c.memory.get(png_ptr.user_chunk_malloc_max()) < limit {
            limit = self.external.c.memory.get(png_ptr.user_chunk_malloc_max());
        }
        if (length as u64) <= limit {
            self.external.c.memory.set(png_ptr.unknown_chunk().name().cast::<i8>(), (self.external.c.memory.get(png_ptr.chunk_name()) >> 24 & 255) as i8);
            self.external.c.memory.set(png_ptr.unknown_chunk().name().cast::<i8>().at(1), (self.external.c.memory.get(png_ptr.chunk_name()) >> 16 & 255) as i8);
            self.external.c.memory.set(png_ptr.unknown_chunk().name().cast::<i8>().at(2), (self.external.c.memory.get(png_ptr.chunk_name()) >> 8 & 255) as i8);
            self.external.c.memory.set(png_ptr.unknown_chunk().name().cast::<i8>().at(3), (self.external.c.memory.get(png_ptr.chunk_name()) & 255) as i8);
            self.external.c.memory.set(png_ptr.unknown_chunk().name().cast::<i8>().at(4), 0);
            self.external.c.memory.set(png_ptr.unknown_chunk().size(), length as u64);
            self.external.c.memory.set(png_ptr.unknown_chunk().location(), self.external.c.memory.get(png_ptr.mode()) as u8);
            if length == 0 {
                self.external.c.memory.set(png_ptr.unknown_chunk().data(), Ptr::null());
            } else {
                let value = self.png_malloc_warn(png_ptr, length as u64).cast::<u8>();
                self.external.c.memory.set(png_ptr.unknown_chunk().data(), value);
            }
        }
        if self.external.c.memory.get(png_ptr.unknown_chunk().data()).is_null() && length > 0 {
            self.png_crc_finish(png_ptr, length);
            self.png_chunk_benign_error(png_ptr, c!(b"unknown chunk exceeds memory limits"));
            return 0;
        } else {
            if length > 0 {
                self.png_crc_read(png_ptr, self.external.c.memory.get(png_ptr.unknown_chunk().data()), length);
            }
            self.png_crc_finish(png_ptr, 0);
            return 1;
        }
    }

    pub(crate) fn png_handle_unknown(&mut self, png_ptr: Ptr<PngStructDef>, info_ptr: Ptr<PngInfoDef>, length: u32, mut keep: i32) {
        let mut handled: i32 = 0;
        if !self.external.c.memory.get(png_ptr.read_user_chunk_fn()).is_null() {
            if self.png_cache_unknown_chunk(png_ptr, length) != 0 {
                let ret: i32 = self.call_16(self.external.c.memory.get(png_ptr.read_user_chunk_fn()), png_ptr, png_ptr.unknown_chunk());
                if ret < 0 {
                    self.png_chunk_error(png_ptr, c!(b"error in user chunk"));
                } else if ret == 0 {
                    if keep < 2 {
                        if self.external.c.memory.get(png_ptr.unknown_default()) < 2 {
                            self.png_chunk_warning(png_ptr, c!(b"Saving unknown chunk:"));
                            self.png_app_warning(png_ptr, c!(b"forcing save of an unhandled chunk; please call png_set_keep_unknown_chunks"));
                        }
                        keep = 2;
                    }
                } else {
                    handled = 1;
                    keep = 1;
                }
            } else {
                keep = 1;
            }
        } else {
            if keep == 0 {
                keep = self.external.c.memory.get(png_ptr.unknown_default());
            }
            if keep == 3 || keep == 2 && 1 & self.external.c.memory.get(png_ptr.chunk_name()) >> 29 != 0 {
                if self.png_cache_unknown_chunk(png_ptr, length) == 0 {
                    keep = 1;
                }
            } else {
                self.png_crc_finish(png_ptr, length);
            }
        }
        if keep == 3 || keep == 2 && 1 & self.external.c.memory.get(png_ptr.chunk_name()) >> 29 != 0 {
            'select: {
                let entry = match self.external.c.memory.get(png_ptr.user_chunk_cache_max()) {
                    2 => 0,
                    1 => 1,
                    0 => 3,
                    _ => 2,
                };
                if entry <= 0 {
                    self.external.c.memory.set(png_ptr.user_chunk_cache_max(), 1);
                    self.png_chunk_benign_error(png_ptr, c!(b"no space in chunk cache"));
                }
                if entry <= 1 {
                    break 'select;
                }
                if entry <= 2 {
                    self.external.c.memory.set(png_ptr.user_chunk_cache_max(), self.external.c.memory.get(png_ptr.user_chunk_cache_max()).wrapping_sub(1));
                }
                if entry <= 3 {
                    self.png_set_unknown_chunks(png_ptr, info_ptr, png_ptr.unknown_chunk(), 1);
                    handled = 1;
                    break 'select;
                }
            }
        }
        if !self.external.c.memory.get(png_ptr.unknown_chunk().data()).is_null() {
            self.png_free(png_ptr, self.external.c.memory.get(png_ptr.unknown_chunk().data()).cast::<Void>());
        }
        self.external.c.memory.set(png_ptr.unknown_chunk().data(), Ptr::null());
        if handled == 0 && 1 & self.external.c.memory.get(png_ptr.chunk_name()) >> 29 == 0 {
            self.png_chunk_error(png_ptr, c!(b"unhandled critical chunk"));
        }
    }

    fn png_check_chunk_name(&mut self, png_ptr: Ptr<PngStructDef>, chunk_name: u32) {
        let mut i: i32 = 0;
        let mut cn: u32 = chunk_name;
        i = 1;
        while i <= 4 {
            let c: i32 = (cn & 255) as i32;
            if c < 65 || c > 122 || c > 90 && c < 97 {
                self.png_chunk_error(png_ptr, c!(b"invalid chunk type"));
            }
            cn >>= 8;
            i += 1;
        }
    }

    fn png_check_chunk_length(&mut self, png_ptr: Ptr<PngStructDef>, length: u32) {
        let mut limit: u64 = 2147483647;
        if self.external.c.memory.get(png_ptr.user_chunk_malloc_max()) > 0 && self.external.c.memory.get(png_ptr.user_chunk_malloc_max()) < limit {
            limit = self.external.c.memory.get(png_ptr.user_chunk_malloc_max());
        }
        if self.external.c.memory.get(png_ptr.chunk_name()) == 1229209940 {
            let mut idat_limit: u64 = 2147483647;
            let mut row_factor: u64 = (self.external.c.memory.get(png_ptr.width()) as u64).wrapping_mul(self.external.c.memory.get(png_ptr.channels()) as u64).wrapping_mul((if self.external.c.memory.get(png_ptr.bit_depth()) as i32 > 8 { 2 } else { 1 }) as u64).wrapping_add(1).wrapping_add((if self.external.c.memory.get(png_ptr.interlaced()) as i32 != 0 { 6 } else { 0 }) as u64);
            if self.external.c.memory.get(png_ptr.height()) as u64 > 4294967295 / row_factor {
                idat_limit = 2147483647;
            } else {
                idat_limit = (self.external.c.memory.get(png_ptr.height()) as u64).wrapping_mul(row_factor);
            }
            row_factor = if row_factor > 32566 { 32566 } else { row_factor };
            idat_limit = idat_limit.wrapping_add(6_u64.wrapping_add(5_u64.wrapping_mul((idat_limit / row_factor).wrapping_add(1))));
            idat_limit = if idat_limit < 2147483647 { idat_limit } else { 2147483647 };
            limit = if limit < idat_limit { idat_limit } else { limit };
        }
        if length as u64 > limit {
            self.png_benign_error(png_ptr, c!(b"chunk data is too large"));
        }
    }

    pub(crate) fn png_combine_row(&mut self, png_ptr: Ptr<PngStructDef>, mut dp: Ptr<u8>, display: i32) {
        let mut pixel_depth: u32 = self.external.c.memory.get(png_ptr.transformed_pixel_depth()) as u32;
        let mut sp: Ptr<u8> = self.external.c.memory.get(png_ptr.row_buf()).at(1);
        let mut row_width: u64 = self.external.c.memory.get(png_ptr.width()) as u64;
        let pass: u32 = self.external.c.memory.get(png_ptr.pass()) as u32;
        let mut end_ptr: Ptr<u8> = Ptr::null();
        let mut end_byte: u8 = 0;
        let mut end_mask: u32 = 0;
        if pixel_depth == 0 {
            self.png_error(png_ptr, c!(b"internal row logic error"));
        }
        if self.external.c.memory.get(png_ptr.info_rowbytes()) != 0 && self.external.c.memory.get(png_ptr.info_rowbytes()) != (if pixel_depth >= 8 { row_width.wrapping_mul(pixel_depth as u64 >> 3) } else { row_width.wrapping_mul(pixel_depth as u64).wrapping_add(7) >> 3 }) {
            self.png_error(png_ptr, c!(b"internal row size calculation error"));
        }
        if row_width == 0 {
            self.png_error(png_ptr, c!(b"internal row width error"));
        }
        end_mask = ((pixel_depth as u64).wrapping_mul(row_width) & 7) as u32;
        if end_mask != 0 {
            end_ptr = dp.at(if pixel_depth >= 8 { row_width.wrapping_mul(pixel_depth as u64 >> 3) } else { row_width.wrapping_mul(pixel_depth as u64).wrapping_add(7) >> 3 }).at(-1);
            end_byte = self.external.c.memory.get(end_ptr);
            if self.external.c.memory.get(png_ptr.transformations()) & 65536 != 0 {
                end_mask = (255_i32 << end_mask) as u32;
            } else {
                end_mask = (255_i32 >> end_mask) as u32;
            }
        }
        if self.external.c.memory.get(png_ptr.interlaced()) as i32 != 0 && self.external.c.memory.get(png_ptr.transformations()) & 2 != 0 && pass < 6 && (display == 0 || display == 1 && pass & 1 != 0) {
            if row_width <= ((1 & pass) << 3_u32.wrapping_sub(pass.wrapping_add(1) >> 1) & 7) as u64 {
                return;
            }
            if pixel_depth < 8 {
                let pixels_per_byte: u32 = 8 / pixel_depth;
                let mut mask: u32 = 0;
                if self.external.c.memory.get(png_ptr.transformations()) & 65536 != 0 {
                    mask = if display != 0 { self.external.c.memory.get(self.external.c.png_combine_row_display_mask.elements().at(if pixel_depth == 1 { 0 } else { if pixel_depth == 2 { 1 } else { 2 } }).elements().at(pass >> 1)) } else { self.external.c.memory.get(self.external.c.png_combine_row_row_mask.elements().at(if pixel_depth == 1 { 0 } else { if pixel_depth == 2 { 1 } else { 2 } }).elements().at(pass)) };
                } else {
                    mask = if display != 0 { self.external.c.memory.get(self.external.c.png_combine_row_display_mask.at(1).elements().at(if pixel_depth == 1 { 0 } else { if pixel_depth == 2 { 1 } else { 2 } }).elements().at(pass >> 1)) } else { self.external.c.memory.get(self.external.c.png_combine_row_row_mask.at(1).elements().at(if pixel_depth == 1 { 0 } else { if pixel_depth == 2 { 1 } else { 2 } }).elements().at(pass)) };
                }
                loop {
                    let mut m: u32 = 0;
                    m = mask;
                    mask = m >> 8 | m << 24;
                    m &= 255;
                    if m != 0 {
                        if m != 255 {
                            self.external.c.memory.set(dp, (self.external.c.memory.get(dp) as u32 & !m | self.external.c.memory.get(sp) as u32 & m) as u8);
                        } else {
                            self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                        }
                    }
                    if row_width <= pixels_per_byte as u64 {
                        break;
                    }
                    row_width = row_width.wrapping_sub(pixels_per_byte as u64);
                    dp = dp.at(1);
                    sp = sp.at(1);
                }
            } else {
                let mut bytes_to_copy: u32 = 0;
                let mut bytes_to_jump: u32 = 0;
                if pixel_depth & 7 != 0 {
                    self.png_error(png_ptr, c!(b"invalid user transform pixel depth"));
                }
                pixel_depth >>= 3;
                row_width = row_width.wrapping_mul(pixel_depth as u64);
                {
                    let offset: u32 = ((1 & pass) << 3_u32.wrapping_sub(pass.wrapping_add(1) >> 1) & 7).wrapping_mul(pixel_depth);
                    row_width = row_width.wrapping_sub(offset as u64);
                    dp = dp.at(offset);
                    sp = sp.at(offset);
                }
                if display != 0 {
                    bytes_to_copy = ((1_i32 << (6_u32.wrapping_sub(pass) >> 1)) as u32).wrapping_mul(pixel_depth);
                    if bytes_to_copy as u64 > row_width {
                        bytes_to_copy = row_width as u32;
                    }
                } else {
                    bytes_to_copy = pixel_depth;
                }
                bytes_to_jump = ((1_i32 << (7_u32.wrapping_sub(pass) >> 1)) as u32).wrapping_mul(pixel_depth);
                match bytes_to_copy {
                    1 => {
                        loop {
                            self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                            if row_width <= bytes_to_jump as u64 {
                                return;
                            }
                            dp = dp.at(bytes_to_jump);
                            sp = sp.at(bytes_to_jump);
                            row_width = row_width.wrapping_sub(bytes_to_jump as u64);
                        }
                    }
                    2 => {
                        loop {
                            self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                            self.external.c.memory.set(dp.at(1), self.external.c.memory.get(sp.at(1)));
                            if row_width <= bytes_to_jump as u64 {
                                return;
                            }
                            sp = sp.at(bytes_to_jump);
                            dp = dp.at(bytes_to_jump);
                            row_width = row_width.wrapping_sub(bytes_to_jump as u64);
                            if !(row_width > 1) {
                                break;
                            }
                        }
                        self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                        return;
                    }
                    3 => {
                        loop {
                            self.external.c.memory.set(dp, self.external.c.memory.get(sp));
                            self.external.c.memory.set(dp.at(1), self.external.c.memory.get(sp.at(1)));
                            self.external.c.memory.set(dp.at(2), self.external.c.memory.get(sp.at(2)));
                            if row_width <= bytes_to_jump as u64 {
                                return;
                            }
                            sp = sp.at(bytes_to_jump);
                            dp = dp.at(bytes_to_jump);
                            row_width = row_width.wrapping_sub(bytes_to_jump as u64);
                        }
                    }
                    _ => {
                        if bytes_to_copy < 16 && dp.cast::<Void>().address() as u16 as i32 & 1 == 0 && sp.cast::<Void>().address() as u16 as i32 & 1 == 0 && bytes_to_copy as u64 % 2 == 0 && bytes_to_jump as u64 % 2 == 0 {
                            if dp.cast::<Void>().address() as u32 & 3 == 0 && sp.cast::<Void>().address() as u32 & 3 == 0 && bytes_to_copy as u64 % 4 == 0 && bytes_to_jump as u64 % 4 == 0 {
                                let mut dp32: Ptr<u32> = dp.cast::<Void>().cast::<u32>();
                                let mut sp32: Ptr<u32> = sp.cast::<Void>().cast::<u32>();
                                let skip: u64 = bytes_to_jump.wrapping_sub(bytes_to_copy) as u64 / 4;
                                loop {
                                    let mut c: u64 = bytes_to_copy as u64;
                                    loop {
                                        let old = sp32;
                                        sp32 = old.at(1);
                                        let old_2 = dp32;
                                        dp32 = old_2.at(1);
                                        self.external.c.memory.set(old_2, self.external.c.memory.get(old));
                                        c = c.wrapping_sub(4);
                                        if !(c > 0) {
                                            break;
                                        }
                                    }
                                    if row_width <= bytes_to_jump as u64 {
                                        return;
                                    }
                                    dp32 = dp32.at(skip);
                                    sp32 = sp32.at(skip);
                                    row_width = row_width.wrapping_sub(bytes_to_jump as u64);
                                    if !((bytes_to_copy as u64) <= row_width) {
                                        break;
                                    }
                                }
                                dp = dp32.cast::<u8>();
                                sp = sp32.cast::<u8>();
                                loop {
                                    let old_3 = sp;
                                    sp = old_3.at(1);
                                    let old_4 = dp;
                                    dp = old_4.at(1);
                                    self.external.c.memory.set(old_4, self.external.c.memory.get(old_3));
                                    row_width = row_width.wrapping_sub(1);
                                    if !(row_width > 0) {
                                        break;
                                    }
                                }
                                return;
                            } else {
                                let mut dp16: Ptr<u16> = dp.cast::<Void>().cast::<u16>();
                                let mut sp16: Ptr<u16> = sp.cast::<Void>().cast::<u16>();
                                let skip: u64 = bytes_to_jump.wrapping_sub(bytes_to_copy) as u64 / 2;
                                loop {
                                    let mut c: u64 = bytes_to_copy as u64;
                                    loop {
                                        let old_5 = sp16;
                                        sp16 = old_5.at(1);
                                        let old_6 = dp16;
                                        dp16 = old_6.at(1);
                                        self.external.c.memory.set(old_6, self.external.c.memory.get(old_5));
                                        c = c.wrapping_sub(2);
                                        if !(c > 0) {
                                            break;
                                        }
                                    }
                                    if row_width <= bytes_to_jump as u64 {
                                        return;
                                    }
                                    dp16 = dp16.at(skip);
                                    sp16 = sp16.at(skip);
                                    row_width = row_width.wrapping_sub(bytes_to_jump as u64);
                                    if !((bytes_to_copy as u64) <= row_width) {
                                        break;
                                    }
                                }
                                dp = dp16.cast::<u8>();
                                sp = sp16.cast::<u8>();
                                loop {
                                    let old_7 = sp;
                                    sp = old_7.at(1);
                                    let old_8 = dp;
                                    dp = old_8.at(1);
                                    self.external.c.memory.set(old_8, self.external.c.memory.get(old_7));
                                    row_width = row_width.wrapping_sub(1);
                                    if !(row_width > 0) {
                                        break;
                                    }
                                }
                                return;
                            }
                        }
                        loop {
                            self.external.c.memory.memcpy(dp.cast::<Void>(), sp.cast::<Void>(), bytes_to_copy as u64);
                            if row_width <= bytes_to_jump as u64 {
                                return;
                            }
                            sp = sp.at(bytes_to_jump);
                            dp = dp.at(bytes_to_jump);
                            row_width = row_width.wrapping_sub(bytes_to_jump as u64);
                            if bytes_to_copy as u64 > row_width {
                                bytes_to_copy = row_width as u32;
                            }
                        }
                    }
                }
            }
        } else {
            self.external.c.memory.memcpy(dp.cast::<Void>(), sp.cast::<Void>(), if pixel_depth >= 8 { row_width.wrapping_mul(pixel_depth as u64 >> 3) } else { row_width.wrapping_mul(pixel_depth as u64).wrapping_add(7) >> 3 });
        }
        if !end_ptr.is_null() {
            self.external.c.memory.set(end_ptr, (end_byte as u32 & end_mask | self.external.c.memory.get(end_ptr) as u32 & !end_mask) as u8);
        }
    }

    pub(crate) fn png_do_read_interlace(&mut self, row_info: Ptr<PngRowInfoStruct>, row: Ptr<u8>, pass: i32, transformations: u32) {
        let frame = self.external.c.memory.enter();
        let v_2 = self.external.c.memory.local::<u8>(8);
        if !row.is_null() && !row_info.is_null() {
            let mut final_width: u32 = 0;
            final_width = self.external.c.memory.get(row_info.width()).wrapping_mul(self.external.c.memory.get(self.external.c.png_do_read_interlace_png_pass_inc.at(pass)));
            'select: {
                match self.external.c.memory.get(row_info.pixel_depth()) as i32 {
                    1 => {
                        {
                            let mut sp: Ptr<u8> = row.at((self.external.c.memory.get(row_info.width()).wrapping_sub(1) >> 3) as u64);
                            let mut dp: Ptr<u8> = row.at((final_width.wrapping_sub(1) >> 3) as u64);
                            let mut sshift: u32 = 0;
                            let mut dshift: u32 = 0;
                            let mut s_start: u32 = 0;
                            let mut s_end: u32 = 0;
                            let mut s_inc: i32 = 0;
                            let jstop: i32 = self.external.c.memory.get(self.external.c.png_do_read_interlace_png_pass_inc.at(pass)) as i32;
                            let mut v: u8 = 0;
                            let mut i: u32 = 0;
                            let mut j: i32 = 0;
                            if transformations & 65536 != 0 {
                                sshift = self.external.c.memory.get(row_info.width()).wrapping_add(7) & 7;
                                dshift = final_width.wrapping_add(7) & 7;
                                s_start = 7;
                                s_end = 0;
                                s_inc = -1;
                            } else {
                                sshift = 7_u32.wrapping_sub(self.external.c.memory.get(row_info.width()).wrapping_add(7) & 7);
                                dshift = 7_u32.wrapping_sub(final_width.wrapping_add(7) & 7);
                                s_start = 0;
                                s_end = 7;
                                s_inc = 1;
                            }
                            i = 0;
                            while i < self.external.c.memory.get(row_info.width()) {
                                v = (self.external.c.memory.get(sp) as i32 >> sshift & 1) as u8;
                                j = 0;
                                while j < jstop {
                                    let mut tmp: u32 = (self.external.c.memory.get(dp) as i32 & 32639_i32 >> 7_u32.wrapping_sub(dshift)) as u32;
                                    tmp |= ((v as i32) << dshift) as u32;
                                    self.external.c.memory.set(dp, (tmp & 255) as u8);
                                    if dshift == s_end {
                                        dshift = s_start;
                                        dp = dp.at(-1);
                                    } else {
                                        dshift = (dshift as i32 + s_inc) as u32;
                                    }
                                    j += 1;
                                }
                                if sshift == s_end {
                                    sshift = s_start;
                                    sp = sp.at(-1);
                                } else {
                                    sshift = (sshift as i32 + s_inc) as u32;
                                }
                                i = i.wrapping_add(1);
                            }
                            break 'select;
                        }
                    }
                    2 => {
                        {
                            let mut sp: Ptr<u8> = row.at(self.external.c.memory.get(row_info.width()).wrapping_sub(1) >> 2);
                            let mut dp: Ptr<u8> = row.at(final_width.wrapping_sub(1) >> 2);
                            let mut sshift: u32 = 0;
                            let mut dshift: u32 = 0;
                            let mut s_start: u32 = 0;
                            let mut s_end: u32 = 0;
                            let mut s_inc: i32 = 0;
                            let jstop: i32 = self.external.c.memory.get(self.external.c.png_do_read_interlace_png_pass_inc.at(pass)) as i32;
                            let mut i: u32 = 0;
                            if transformations & 65536 != 0 {
                                sshift = (self.external.c.memory.get(row_info.width()).wrapping_add(3) & 3) << 1;
                                dshift = (final_width.wrapping_add(3) & 3) << 1;
                                s_start = 6;
                                s_end = 0;
                                s_inc = -2;
                            } else {
                                sshift = 3_u32.wrapping_sub(self.external.c.memory.get(row_info.width()).wrapping_add(3) & 3) << 1;
                                dshift = 3_u32.wrapping_sub(final_width.wrapping_add(3) & 3) << 1;
                                s_start = 0;
                                s_end = 6;
                                s_inc = 2;
                            }
                            i = 0;
                            while i < self.external.c.memory.get(row_info.width()) {
                                let mut v: u8 = 0;
                                let mut j: i32 = 0;
                                v = (self.external.c.memory.get(sp) as i32 >> sshift & 3) as u8;
                                j = 0;
                                while j < jstop {
                                    let mut tmp: u32 = (self.external.c.memory.get(dp) as i32 & 16191_i32 >> 6_u32.wrapping_sub(dshift)) as u32;
                                    tmp |= ((v as i32) << dshift) as u32;
                                    self.external.c.memory.set(dp, (tmp & 255) as u8);
                                    if dshift == s_end {
                                        dshift = s_start;
                                        dp = dp.at(-1);
                                    } else {
                                        dshift = (dshift as i32 + s_inc) as u32;
                                    }
                                    j += 1;
                                }
                                if sshift == s_end {
                                    sshift = s_start;
                                    sp = sp.at(-1);
                                } else {
                                    sshift = (sshift as i32 + s_inc) as u32;
                                }
                                i = i.wrapping_add(1);
                            }
                            break 'select;
                        }
                    }
                    4 => {
                        {
                            let mut sp: Ptr<u8> = row.at((self.external.c.memory.get(row_info.width()).wrapping_sub(1) >> 1) as u64);
                            let mut dp: Ptr<u8> = row.at((final_width.wrapping_sub(1) >> 1) as u64);
                            let mut sshift: u32 = 0;
                            let mut dshift: u32 = 0;
                            let mut s_start: u32 = 0;
                            let mut s_end: u32 = 0;
                            let mut s_inc: i32 = 0;
                            let mut i: u32 = 0;
                            let jstop: i32 = self.external.c.memory.get(self.external.c.png_do_read_interlace_png_pass_inc.at(pass)) as i32;
                            if transformations & 65536 != 0 {
                                sshift = (self.external.c.memory.get(row_info.width()).wrapping_add(1) & 1) << 2;
                                dshift = (final_width.wrapping_add(1) & 1) << 2;
                                s_start = 4;
                                s_end = 0;
                                s_inc = -4;
                            } else {
                                sshift = 1_u32.wrapping_sub(self.external.c.memory.get(row_info.width()).wrapping_add(1) & 1) << 2;
                                dshift = 1_u32.wrapping_sub(final_width.wrapping_add(1) & 1) << 2;
                                s_start = 0;
                                s_end = 4;
                                s_inc = 4;
                            }
                            i = 0;
                            while i < self.external.c.memory.get(row_info.width()) {
                                let v: u8 = (self.external.c.memory.get(sp) as i32 >> sshift & 15) as u8;
                                let mut j: i32 = 0;
                                j = 0;
                                while j < jstop {
                                    let mut tmp: u32 = (self.external.c.memory.get(dp) as i32 & 3855_i32 >> 4_u32.wrapping_sub(dshift)) as u32;
                                    tmp |= ((v as i32) << dshift) as u32;
                                    self.external.c.memory.set(dp, (tmp & 255) as u8);
                                    if dshift == s_end {
                                        dshift = s_start;
                                        dp = dp.at(-1);
                                    } else {
                                        dshift = (dshift as i32 + s_inc) as u32;
                                    }
                                    j += 1;
                                }
                                if sshift == s_end {
                                    sshift = s_start;
                                    sp = sp.at(-1);
                                } else {
                                    sshift = (sshift as i32 + s_inc) as u32;
                                }
                                i = i.wrapping_add(1);
                            }
                            break 'select;
                        }
                    }
                    _ => {
                        {
                            let pixel_bytes: u64 = (self.external.c.memory.get(row_info.pixel_depth()) as i32 >> 3) as u64;
                            let mut sp: Ptr<u8> = row.at((self.external.c.memory.get(row_info.width()).wrapping_sub(1) as u64).wrapping_mul(pixel_bytes));
                            let mut dp: Ptr<u8> = row.at((final_width.wrapping_sub(1) as u64).wrapping_mul(pixel_bytes));
                            let jstop: i32 = self.external.c.memory.get(self.external.c.png_do_read_interlace_png_pass_inc.at(pass)) as i32;
                            let mut i: u32 = 0;
                            i = 0;
                            while i < self.external.c.memory.get(row_info.width()) {
                                let mut j: i32 = 0;
                                self.external.c.memory.memcpy(v_2.cast::<Void>(), sp.cast::<Void>(), pixel_bytes);
                                j = 0;
                                while j < jstop {
                                    self.external.c.memory.memcpy(dp.cast::<Void>(), v_2.cast::<Void>(), pixel_bytes);
                                    dp = dp.at(-(pixel_bytes as i64));
                                    j += 1;
                                }
                                sp = sp.at(-(pixel_bytes as i64));
                                i = i.wrapping_add(1);
                            }
                            break 'select;
                        }
                    }
                }
            }
            self.external.c.memory.set(row_info.width(), final_width);
            self.external.c.memory.set(row_info.rowbytes(), if self.external.c.memory.get(row_info.pixel_depth()) as i32 >= 8 { (final_width as u64).wrapping_mul(self.external.c.memory.get(row_info.pixel_depth()) as u64 >> 3) } else { (final_width as u64).wrapping_mul(self.external.c.memory.get(row_info.pixel_depth()) as u64).wrapping_add(7) >> 3 });
        }
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn png_read_filter_row_sub(&mut self, row_info: Ptr<PngRowInfoStruct>, row: Ptr<u8>, prev_row: Ptr<u8>) {
        let mut i: u64 = 0;
        let istop: u64 = self.external.c.memory.get(row_info.rowbytes());
        let bpp: u32 = (self.external.c.memory.get(row_info.pixel_depth()) as i32 + 7 >> 3) as u32;
        let mut rp: Ptr<u8> = row.at(bpp);
        i = bpp as u64;
        while i < istop {
            self.external.c.memory.set(rp, (self.external.c.memory.get(rp) as i32 + self.external.c.memory.get(rp.at(-(bpp as i64))) as i32 & 255) as u8);
            rp = rp.at(1);
            i = i.wrapping_add(1);
        }
    }

    pub(crate) fn png_read_filter_row_up(&mut self, row_info: Ptr<PngRowInfoStruct>, row: Ptr<u8>, prev_row: Ptr<u8>) {
        let mut i: u64 = 0;
        let istop: u64 = self.external.c.memory.get(row_info.rowbytes());
        let mut rp: Ptr<u8> = row;
        let mut pp: Ptr<u8> = prev_row;
        i = 0;
        while i < istop {
            let old = pp;
            pp = old.at(1);
            self.external.c.memory.set(rp, (self.external.c.memory.get(rp) as i32 + self.external.c.memory.get(old) as i32 & 255) as u8);
            rp = rp.at(1);
            i = i.wrapping_add(1);
        }
    }

    pub(crate) fn png_read_filter_row_avg(&mut self, row_info: Ptr<PngRowInfoStruct>, row: Ptr<u8>, prev_row: Ptr<u8>) {
        let mut i: u64 = 0;
        let mut rp: Ptr<u8> = row;
        let mut pp: Ptr<u8> = prev_row;
        let bpp: u32 = (self.external.c.memory.get(row_info.pixel_depth()) as i32 + 7 >> 3) as u32;
        let istop: u64 = self.external.c.memory.get(row_info.rowbytes()).wrapping_sub(bpp as u64);
        i = 0;
        while i < bpp as u64 {
            let old = pp;
            pp = old.at(1);
            self.external.c.memory.set(rp, (self.external.c.memory.get(rp) as i32 + self.external.c.memory.get(old) as i32 / 2 & 255) as u8);
            rp = rp.at(1);
            i = i.wrapping_add(1);
        }
        i = 0;
        while i < istop {
            let old_2 = pp;
            pp = old_2.at(1);
            self.external.c.memory.set(rp, (self.external.c.memory.get(rp) as i32 + (self.external.c.memory.get(old_2) as i32 + self.external.c.memory.get(rp.at(-(bpp as i64))) as i32) / 2 & 255) as u8);
            rp = rp.at(1);
            i = i.wrapping_add(1);
        }
    }

    pub(crate) fn png_read_filter_row_paeth_1byte_pixel(&mut self, row_info: Ptr<PngRowInfoStruct>, mut row: Ptr<u8>, mut prev_row: Ptr<u8>) {
        let rp_end: Ptr<u8> = row.at(self.external.c.memory.get(row_info.rowbytes()));
        let mut a: i32 = 0;
        let mut c: i32 = 0;
        let old = prev_row;
        prev_row = old.at(1);
        c = self.external.c.memory.get(old) as i32;
        a = self.external.c.memory.get(row) as i32 + c;
        let old_2 = row;
        row = old_2.at(1);
        self.external.c.memory.set(old_2, a as u8);
        while row < rp_end {
            let mut b: i32 = 0;
            let mut pa: i32 = 0;
            let mut pb: i32 = 0;
            let mut pc: i32 = 0;
            let mut p: i32 = 0;
            a &= 255;
            let old_3 = prev_row;
            prev_row = old_3.at(1);
            b = self.external.c.memory.get(old_3) as i32;
            p = b - c;
            pc = a - c;
            pa = if p < 0 { -p } else { p };
            pb = if pc < 0 { -pc } else { pc };
            pc = if p + pc < 0 { -(p + pc) } else { p + pc };
            if pb < pa {
                pa = pb;
                a = b;
            }
            if pc < pa {
                a = c;
            }
            c = b;
            a += self.external.c.memory.get(row) as i32;
            let old_4 = row;
            row = old_4.at(1);
            self.external.c.memory.set(old_4, a as u8);
        }
    }

    pub(crate) fn png_read_filter_row_paeth_multibyte_pixel(&mut self, row_info: Ptr<PngRowInfoStruct>, mut row: Ptr<u8>, mut prev_row: Ptr<u8>) {
        let bpp: u32 = (self.external.c.memory.get(row_info.pixel_depth()) as i32 + 7 >> 3) as u32;
        let mut rp_end: Ptr<u8> = row.at(bpp);
        while row < rp_end {
            let old = prev_row;
            prev_row = old.at(1);
            let a: i32 = self.external.c.memory.get(row) as i32 + self.external.c.memory.get(old) as i32;
            let old_2 = row;
            row = old_2.at(1);
            self.external.c.memory.set(old_2, a as u8);
        }
        rp_end = rp_end.at(self.external.c.memory.get(row_info.rowbytes()).wrapping_sub(bpp as u64));
        while row < rp_end {
            let mut a: i32 = 0;
            let mut b: i32 = 0;
            let mut c: i32 = 0;
            let mut pa: i32 = 0;
            let mut pb: i32 = 0;
            let mut pc: i32 = 0;
            let mut p: i32 = 0;
            c = self.external.c.memory.get(prev_row.at(-(bpp as i64))) as i32;
            a = self.external.c.memory.get(row.at(-(bpp as i64))) as i32;
            let old_3 = prev_row;
            prev_row = old_3.at(1);
            b = self.external.c.memory.get(old_3) as i32;
            p = b - c;
            pc = a - c;
            pa = if p < 0 { -p } else { p };
            pb = if pc < 0 { -pc } else { pc };
            pc = if p + pc < 0 { -(p + pc) } else { p + pc };
            if pb < pa {
                pa = pb;
                a = b;
            }
            if pc < pa {
                a = c;
            }
            a += self.external.c.memory.get(row) as i32;
            let old_4 = row;
            row = old_4.at(1);
            self.external.c.memory.set(old_4, a as u8);
        }
    }

    fn png_init_filter_functions(&mut self, pp: Ptr<PngStructDef>) {
        let bpp: u32 = (self.external.c.memory.get(pp.pixel_depth()) as i32 + 7 >> 3) as u32;
        self.external.c.memory.set(pp.read_filter(), PNG_READ_FILTER_ROW_SUB);
        self.external.c.memory.set(pp.read_filter().at(1), PNG_READ_FILTER_ROW_UP);
        self.external.c.memory.set(pp.read_filter().at(2), PNG_READ_FILTER_ROW_AVG);
        if bpp == 1 {
            self.external.c.memory.set(pp.read_filter().at(3), PNG_READ_FILTER_ROW_PAETH_1BYTE_PIXEL);
        } else {
            self.external.c.memory.set(pp.read_filter().at(3), PNG_READ_FILTER_ROW_PAETH_MULTIBYTE_PIXEL);
        }
    }

    pub(crate) fn png_read_filter_row(&mut self, pp: Ptr<PngStructDef>, row_info: Ptr<PngRowInfoStruct>, row: Ptr<u8>, prev_row: Ptr<u8>, filter: i32) {
        if filter > 0 && filter < 5 {
            if self.external.c.memory.get(pp.read_filter()).is_null() {
                self.png_init_filter_functions(pp);
            }
            self.call_17(self.external.c.memory.get(pp.read_filter().at(filter - 1)), row_info, row, prev_row);
        }
    }

    pub(crate) fn png_read_IDAT_data(&mut self, png_ptr: Ptr<PngStructDef>, output: Ptr<u8>, mut avail_out: u64) {
        let frame = self.external.c.memory.enter();
        let tmpbuf = self.external.c.memory.local::<u8>(1024);
        self.external.c.memory.set(png_ptr.zstream().next_out(), output);
        self.external.c.memory.set(png_ptr.zstream().avail_out(), 0);
        if output.is_null() {
            avail_out = 0;
        }
        'repeat: loop {
            let mut ret: i32 = 0;
            if self.external.c.memory.get(png_ptr.zstream().avail_in()) == 0 {
                let mut avail_in: u32 = 0;
                let mut buffer: Ptr<u8> = Ptr::null();
                while self.external.c.memory.get(png_ptr.idat_size()) == 0 {
                    self.png_crc_finish(png_ptr, 0);
                    let value = self.png_read_chunk_header(png_ptr);
                    self.external.c.memory.set(png_ptr.idat_size(), value);
                    if self.external.c.memory.get(png_ptr.chunk_name()) != 1229209940 {
                        self.png_error(png_ptr, c!(b"Not enough image data"));
                    }
                }
                avail_in = self.external.c.memory.get(png_ptr.IDAT_read_size());
                if avail_in > self.external.c.memory.get(png_ptr.idat_size()) {
                    avail_in = self.external.c.memory.get(png_ptr.idat_size());
                }
                buffer = self.png_read_buffer(png_ptr, avail_in as u64, 0);
                self.png_crc_read(png_ptr, buffer, avail_in);
                self.external.c.memory.set(png_ptr.idat_size(), self.external.c.memory.get(png_ptr.idat_size()).wrapping_sub(avail_in));
                self.external.c.memory.set(png_ptr.zstream().next_in(), buffer);
                self.external.c.memory.set(png_ptr.zstream().avail_in(), avail_in);
            }
            if !output.is_null() {
                let mut out: u32 = 4294967295;
                if out as u64 > avail_out {
                    out = avail_out as u32;
                }
                avail_out = avail_out.wrapping_sub(out as u64);
                self.external.c.memory.set(png_ptr.zstream().avail_out(), out);
            } else {
                self.external.c.memory.set(png_ptr.zstream().next_out(), tmpbuf);
                self.external.c.memory.set(png_ptr.zstream().avail_out(), 1024);
            }
            ret = self.png_zlib_inflate(png_ptr, 0);
            if !output.is_null() {
                avail_out = avail_out.wrapping_add(self.external.c.memory.get(png_ptr.zstream().avail_out()) as u64);
            } else {
                avail_out = avail_out.wrapping_add(1024_u64.wrapping_sub(self.external.c.memory.get(png_ptr.zstream().avail_out()) as u64));
            }
            self.external.c.memory.set(png_ptr.zstream().avail_out(), 0);
            if ret == 1 {
                self.external.c.memory.set(png_ptr.zstream().next_out(), Ptr::null());
                self.external.c.memory.set(png_ptr.mode(), self.external.c.memory.get(png_ptr.mode()) | 8);
                self.external.c.memory.set(png_ptr.flags(), self.external.c.memory.get(png_ptr.flags()) | 8);
                if self.external.c.memory.get(png_ptr.zstream().avail_in()) > 0 || self.external.c.memory.get(png_ptr.idat_size()) > 0 {
                    self.png_chunk_benign_error(png_ptr, c!(b"Extra compressed data"));
                }
                break 'repeat;
            }
            if ret != 0 {
                self.png_zstream_error(png_ptr, ret);
                if !output.is_null() {
                    self.png_chunk_error(png_ptr, self.external.c.memory.get(png_ptr.zstream().msg()));
                } else {
                    self.png_chunk_benign_error(png_ptr, self.external.c.memory.get(png_ptr.zstream().msg()));
                    self.external.c.memory.leave(frame);
                    return;
                }
            }
            if !(avail_out > 0) {
                break;
            }
        }
        if avail_out > 0 {
            if !output.is_null() {
                self.png_error(png_ptr, c!(b"Not enough image data"));
            } else {
                self.png_chunk_benign_error(png_ptr, c!(b"Too much image data"));
            }
        }
        self.external.c.memory.leave(frame);
    }

    fn png_read_finish_IDAT(&mut self, png_ptr: Ptr<PngStructDef>) {
        if self.external.c.memory.get(png_ptr.flags()) & 8 == 0 {
            self.png_read_IDAT_data(png_ptr, Ptr::null(), 0);
            self.external.c.memory.set(png_ptr.zstream().next_out(), Ptr::null());
            if self.external.c.memory.get(png_ptr.flags()) & 8 == 0 {
                self.external.c.memory.set(png_ptr.mode(), self.external.c.memory.get(png_ptr.mode()) | 8);
                self.external.c.memory.set(png_ptr.flags(), self.external.c.memory.get(png_ptr.flags()) | 8);
            }
        }
        if self.external.c.memory.get(png_ptr.zowner()) == 1229209940 {
            self.external.c.memory.set(png_ptr.zstream().next_in(), Ptr::null());
            self.external.c.memory.set(png_ptr.zstream().avail_in(), 0);
            self.external.c.memory.set(png_ptr.zowner(), 0);
            self.png_crc_finish(png_ptr, self.external.c.memory.get(png_ptr.idat_size()));
        }
    }

    pub(crate) fn png_read_finish_row(&mut self, png_ptr: Ptr<PngStructDef>) {
        self.external.c.memory.set(png_ptr.row_number(), self.external.c.memory.get(png_ptr.row_number()).wrapping_add(1));
        if self.external.c.memory.get(png_ptr.row_number()) < self.external.c.memory.get(png_ptr.num_rows()) {
            return;
        }
        if self.external.c.memory.get(png_ptr.interlaced()) as i32 != 0 {
            self.external.c.memory.set(png_ptr.row_number(), 0);
            self.external.c.memory.memset(self.external.c.memory.get(png_ptr.prev_row()).cast::<Void>(), 0, self.external.c.memory.get(png_ptr.rowbytes()).wrapping_add(1));
            'repeat: loop {
                self.external.c.memory.set(png_ptr.pass(), self.external.c.memory.get(png_ptr.pass()).wrapping_add(1));
                if self.external.c.memory.get(png_ptr.pass()) as i32 >= 7 {
                    break 'repeat;
                }
                self.external.c.memory.set(png_ptr.iwidth(), self.external.c.memory.get(png_ptr.width()).wrapping_add(self.external.c.memory.get(self.external.c.png_read_finish_row_png_pass_inc.at(self.external.c.memory.get(png_ptr.pass()))) as u32).wrapping_sub(1).wrapping_sub(self.external.c.memory.get(self.external.c.png_read_finish_row_png_pass_start.at(self.external.c.memory.get(png_ptr.pass()))) as u32) / self.external.c.memory.get(self.external.c.png_read_finish_row_png_pass_inc.at(self.external.c.memory.get(png_ptr.pass()))) as u32);
                if self.external.c.memory.get(png_ptr.transformations()) & 2 == 0 {
                    self.external.c.memory.set(png_ptr.num_rows(), self.external.c.memory.get(png_ptr.height()).wrapping_add(self.external.c.memory.get(self.external.c.png_read_finish_row_png_pass_yinc.at(self.external.c.memory.get(png_ptr.pass()))) as u32).wrapping_sub(1).wrapping_sub(self.external.c.memory.get(self.external.c.png_read_finish_row_png_pass_ystart.at(self.external.c.memory.get(png_ptr.pass()))) as u32) / self.external.c.memory.get(self.external.c.png_read_finish_row_png_pass_yinc.at(self.external.c.memory.get(png_ptr.pass()))) as u32);
                } else {
                    break 'repeat;
                }
                if !(self.external.c.memory.get(png_ptr.num_rows()) == 0 || self.external.c.memory.get(png_ptr.iwidth()) == 0) {
                    break;
                }
            }
            if (self.external.c.memory.get(png_ptr.pass()) as i32) < 7 {
                return;
            }
        }
        self.png_read_finish_IDAT(png_ptr);
    }

    pub(crate) fn png_read_start_row(&mut self, png_ptr: Ptr<PngStructDef>) {
        let mut max_pixel_depth: u32 = 0;
        let mut row_bytes: u64 = 0;
        self.png_init_read_transformations(png_ptr);
        if self.external.c.memory.get(png_ptr.interlaced()) as i32 != 0 {
            if self.external.c.memory.get(png_ptr.transformations()) & 2 == 0 {
                self.external.c.memory.set(png_ptr.num_rows(), self.external.c.memory.get(png_ptr.height()).wrapping_add(self.external.c.memory.get(self.external.c.png_read_start_row_png_pass_yinc) as u32).wrapping_sub(1).wrapping_sub(self.external.c.memory.get(self.external.c.png_read_start_row_png_pass_ystart) as u32) / self.external.c.memory.get(self.external.c.png_read_start_row_png_pass_yinc) as u32);
            } else {
                self.external.c.memory.set(png_ptr.num_rows(), self.external.c.memory.get(png_ptr.height()));
            }
            self.external.c.memory.set(png_ptr.iwidth(), self.external.c.memory.get(png_ptr.width()).wrapping_add(self.external.c.memory.get(self.external.c.png_read_start_row_png_pass_inc.at(self.external.c.memory.get(png_ptr.pass()))) as u32).wrapping_sub(1).wrapping_sub(self.external.c.memory.get(self.external.c.png_read_start_row_png_pass_start.at(self.external.c.memory.get(png_ptr.pass()))) as u32) / self.external.c.memory.get(self.external.c.png_read_start_row_png_pass_inc.at(self.external.c.memory.get(png_ptr.pass()))) as u32);
        } else {
            self.external.c.memory.set(png_ptr.num_rows(), self.external.c.memory.get(png_ptr.height()));
            self.external.c.memory.set(png_ptr.iwidth(), self.external.c.memory.get(png_ptr.width()));
        }
        max_pixel_depth = self.external.c.memory.get(png_ptr.pixel_depth()) as u32;
        if self.external.c.memory.get(png_ptr.transformations()) & 4 != 0 && (self.external.c.memory.get(png_ptr.bit_depth()) as i32) < 8 {
            max_pixel_depth = 8;
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 4096 != 0 {
            if self.external.c.memory.get(png_ptr.color_type()) as i32 == 3 {
                if self.external.c.memory.get(png_ptr.num_trans()) as i32 != 0 {
                    max_pixel_depth = 32;
                } else {
                    max_pixel_depth = 24;
                }
            } else if self.external.c.memory.get(png_ptr.color_type()) as i32 == 0 {
                if max_pixel_depth < 8 {
                    max_pixel_depth = 8;
                }
                if self.external.c.memory.get(png_ptr.num_trans()) as i32 != 0 {
                    max_pixel_depth = max_pixel_depth.wrapping_mul(2);
                }
            } else if self.external.c.memory.get(png_ptr.color_type()) as i32 == 2 {
                if self.external.c.memory.get(png_ptr.num_trans()) as i32 != 0 {
                    max_pixel_depth = max_pixel_depth.wrapping_mul(4);
                    max_pixel_depth /= 3;
                }
            }
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 512 != 0 {
            if self.external.c.memory.get(png_ptr.transformations()) & 4096 != 0 {
                if (self.external.c.memory.get(png_ptr.bit_depth()) as i32) < 16 {
                    max_pixel_depth = max_pixel_depth.wrapping_mul(2);
                }
            } else {
                self.external.c.memory.set(png_ptr.transformations(), self.external.c.memory.get(png_ptr.transformations()) & 4294966783);
            }
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 32768 != 0 {
            if self.external.c.memory.get(png_ptr.color_type()) as i32 == 0 {
                if max_pixel_depth <= 8 {
                    max_pixel_depth = 16;
                } else {
                    max_pixel_depth = 32;
                }
            } else if self.external.c.memory.get(png_ptr.color_type()) as i32 == 2 || self.external.c.memory.get(png_ptr.color_type()) as i32 == 3 {
                if max_pixel_depth <= 32 {
                    max_pixel_depth = 32;
                } else {
                    max_pixel_depth = 64;
                }
            }
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 16384 != 0 {
            if self.external.c.memory.get(png_ptr.num_trans()) as i32 != 0 && self.external.c.memory.get(png_ptr.transformations()) & 4096 != 0 || self.external.c.memory.get(png_ptr.transformations()) & 32768 != 0 || self.external.c.memory.get(png_ptr.color_type()) as i32 == 4 {
                if max_pixel_depth <= 16 {
                    max_pixel_depth = 32;
                } else {
                    max_pixel_depth = 64;
                }
            } else if max_pixel_depth <= 8 {
                if self.external.c.memory.get(png_ptr.color_type()) as i32 == 6 {
                    max_pixel_depth = 32;
                } else {
                    max_pixel_depth = 24;
                }
            } else if self.external.c.memory.get(png_ptr.color_type()) as i32 == 6 {
                max_pixel_depth = 64;
            } else {
                max_pixel_depth = 48;
            }
        }
        if self.external.c.memory.get(png_ptr.transformations()) & 1048576 != 0 {
            let user_pixel_depth: u32 = (self.external.c.memory.get(png_ptr.user_transform_depth()) as i32 * self.external.c.memory.get(png_ptr.user_transform_channels()) as i32) as u32;
            if user_pixel_depth > max_pixel_depth {
                max_pixel_depth = user_pixel_depth;
            }
        }
        self.external.c.memory.set(png_ptr.maximum_pixel_depth(), max_pixel_depth as u8);
        self.external.c.memory.set(png_ptr.transformed_pixel_depth(), 0);
        row_bytes = (self.external.c.memory.get(png_ptr.width()).wrapping_add(7) & 4294967288) as u64;
        row_bytes = (if max_pixel_depth >= 8 { row_bytes.wrapping_mul(max_pixel_depth as u64 >> 3) } else { row_bytes.wrapping_mul(max_pixel_depth as u64).wrapping_add(7) >> 3 }).wrapping_add(1).wrapping_add((max_pixel_depth.wrapping_add(7) >> 3) as u64);
        if row_bytes.wrapping_add(48) > self.external.c.memory.get(png_ptr.old_big_row_buf_size()) {
            self.png_free(png_ptr, self.external.c.memory.get(png_ptr.big_row_buf()).cast::<Void>());
            self.png_free(png_ptr, self.external.c.memory.get(png_ptr.big_prev_row()).cast::<Void>());
            if self.external.c.memory.get(png_ptr.interlaced()) as i32 != 0 {
                let value = self.png_calloc(png_ptr, row_bytes.wrapping_add(48)).cast::<u8>();
                self.external.c.memory.set(png_ptr.big_row_buf(), value);
            } else {
                let value_2 = self.png_malloc(png_ptr, row_bytes.wrapping_add(48)).cast::<u8>();
                self.external.c.memory.set(png_ptr.big_row_buf(), value_2);
            }
            let value_3 = self.png_malloc(png_ptr, row_bytes.wrapping_add(48)).cast::<u8>();
            self.external.c.memory.set(png_ptr.big_prev_row(), value_3);
            {
                let mut temp: Ptr<u8> = self.external.c.memory.get(png_ptr.big_row_buf()).at(32);
                let mut extra: u64 = temp.address() & 15;
                self.external.c.memory.set(png_ptr.row_buf(), temp.at(-(extra as i64)).at(-1));
                temp = self.external.c.memory.get(png_ptr.big_prev_row()).at(32);
                extra = temp.address() & 15;
                self.external.c.memory.set(png_ptr.prev_row(), temp.at(-(extra as i64)).at(-1));
            }
            self.external.c.memory.set(png_ptr.old_big_row_buf_size(), row_bytes.wrapping_add(48));
        }
        if self.external.c.memory.get(png_ptr.rowbytes()) > 18446744073709551614 {
            self.png_error(png_ptr, c!(b"Row has too many bytes to allocate in memory"));
        }
        self.external.c.memory.memset(self.external.c.memory.get(png_ptr.prev_row()).cast::<Void>(), 0, self.external.c.memory.get(png_ptr.rowbytes()).wrapping_add(1));
        if !self.external.c.memory.get(png_ptr.read_buffer()).is_null() {
            let buffer: Ptr<u8> = self.external.c.memory.get(png_ptr.read_buffer());
            self.external.c.memory.set(png_ptr.read_buffer_size(), 0);
            self.external.c.memory.set(png_ptr.read_buffer(), Ptr::null());
            self.png_free(png_ptr, buffer.cast::<Void>());
        }
        if self.png_inflate_claim(png_ptr, 1229209940) != 0 {
            self.png_error(png_ptr, self.external.c.memory.get(png_ptr.zstream().msg()));
        }
        self.external.c.memory.set(png_ptr.flags(), self.external.c.memory.get(png_ptr.flags()) | 64);
    }
}
