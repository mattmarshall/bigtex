//! From `writet3`.

use crate::Tex;
use crate::strings::StrNumber;
use crate::arith::Scaled;
use crate::fonts::InternalFontNumber;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;
use pascal_rt::across;

impl Tex {
    fn t3_getline(&mut self) {
        let mut c: i32 = 0;
        'restart: loop {
            self.external.c.t3_line_ptr = self.external.c.t3_line_array;
            c = self.xgetc(self.external.c.memory.get(self.external.c.t3_file));
            while self.external.c.memory.feof(self.external.c.memory.get(self.external.c.t3_file)) == 0 {
                if self.external.c.t3_line_array.is_null() {
                    self.external.c.t3_line_limit = 1024;
                    if 1 > self.external.c.t3_line_limit as u32 {
                        self.external.c.t3_line_limit = 1;
                    }
                    self.external.c.t3_line_array = self.external.c.memory.xmalloc(self.external.c.t3_line_limit.wrapping_mul(1)).cast::<i8>();
                    self.external.c.t3_line_ptr = self.external.c.t3_line_array;
                } else if (self.external.c.t3_line_ptr.since(self.external.c.t3_line_array) + 1) as u32 > self.external.c.t3_line_limit as u32 {
                    self.external.c.last_ptr_index = self.external.c.t3_line_ptr.since(self.external.c.t3_line_array) as u64;
                    self.external.c.t3_line_limit = self.external.c.t3_line_limit.wrapping_mul(2);
                    if (self.external.c.t3_line_ptr.since(self.external.c.t3_line_array) + 1) as u32 > self.external.c.t3_line_limit as u32 {
                        self.external.c.t3_line_limit = (self.external.c.t3_line_ptr.since(self.external.c.t3_line_array) + 1) as u64;
                    }
                    if self.external.c.t3_line_limit as u32 > 2147483647 {
                        self.pdftex_fail(c!(b"t3_line_array exceeds size limit"), &[]);
                    }
                    self.external.c.t3_line_array = self.external.c.memory.xrealloc(self.external.c.t3_line_array.cast::<Void>(), self.external.c.t3_line_limit.wrapping_mul(1)).cast::<i8>();
                    self.external.c.t3_line_ptr = self.external.c.t3_line_array.at(self.external.c.last_ptr_index);
                }
                if c == 9 {
                    c = 32;
                }
                if c == 13 || c == -1 {
                    c = 10;
                }
                if c != b' ' as i32 || self.external.c.t3_line_ptr > self.external.c.t3_line_array && self.external.c.memory.get(self.external.c.t3_line_ptr.at(-1)) as i32 != 32 {
                    if (self.external.c.t3_line_ptr.since(self.external.c.t3_line_array) + 1) as u32 > self.external.c.t3_line_limit as u32 {
                        self.pdftex_fail(c!(b"buffer overflow at file %s, line %d"), &[c!(b"external/_main~engine~engine_pdftex_c/texk/web2c/pdftexdir/writet3.c").into(), (60_i32).into()]);
                    }
                    let old = self.external.c.t3_line_ptr;
                    self.external.c.t3_line_ptr = old.at(1);
                    self.external.c.memory.set(old, c as i8);
                }
                if c == 10 {
                    break;
                }
                c = self.xgetc(self.external.c.memory.get(self.external.c.t3_file));
            }
            if self.external.c.t3_line_array.is_null() {
                self.external.c.t3_line_limit = 1024;
                if 2 > self.external.c.t3_line_limit as u32 {
                    self.external.c.t3_line_limit = 2;
                }
                self.external.c.t3_line_array = self.external.c.memory.xmalloc(self.external.c.t3_line_limit.wrapping_mul(1)).cast::<i8>();
                self.external.c.t3_line_ptr = self.external.c.t3_line_array;
            } else if (self.external.c.t3_line_ptr.since(self.external.c.t3_line_array) + 2) as u32 > self.external.c.t3_line_limit as u32 {
                self.external.c.last_ptr_index = self.external.c.t3_line_ptr.since(self.external.c.t3_line_array) as u64;
                self.external.c.t3_line_limit = self.external.c.t3_line_limit.wrapping_mul(2);
                if (self.external.c.t3_line_ptr.since(self.external.c.t3_line_array) + 2) as u32 > self.external.c.t3_line_limit as u32 {
                    self.external.c.t3_line_limit = (self.external.c.t3_line_ptr.since(self.external.c.t3_line_array) + 2) as u64;
                }
                if self.external.c.t3_line_limit as u32 > 2147483647 {
                    self.pdftex_fail(c!(b"t3_line_array exceeds size limit"), &[]);
                }
                self.external.c.t3_line_array = self.external.c.memory.xrealloc(self.external.c.t3_line_array.cast::<Void>(), self.external.c.t3_line_limit.wrapping_mul(1)).cast::<i8>();
                self.external.c.t3_line_ptr = self.external.c.t3_line_array.at(self.external.c.last_ptr_index);
            }
            if (self.external.c.t3_line_ptr.since(self.external.c.t3_line_array) + 2) as u32 > 1024 {
                self.pdftex_fail(c!(b"buffer overflow at file %s, line %d"), &[c!(b"external/_main~engine~engine_pdftex_c/texk/web2c/pdftexdir/writet3.c").into(), (66_i32).into()]);
            }
            if self.external.c.t3_line_ptr.since(self.external.c.t3_line_array) > 1 && self.external.c.memory.get(self.external.c.t3_line_ptr.at(-1)) as i32 != 10 {
                let old_2 = self.external.c.t3_line_ptr;
                self.external.c.t3_line_ptr = old_2.at(1);
                self.external.c.memory.set(old_2, 10);
            }
            if self.external.c.t3_line_ptr.since(self.external.c.t3_line_array) > 2 && self.external.c.memory.get(self.external.c.t3_line_ptr.at(-2)) as i32 == 32 {
                self.external.c.memory.set(self.external.c.t3_line_ptr.at(-2), 10);
                self.external.c.t3_line_ptr = self.external.c.t3_line_ptr.at(-1);
            }
            self.external.c.memory.set(self.external.c.t3_line_ptr, 0);
            if self.external.c.t3_line_ptr.since(self.external.c.t3_line_array) < 2 || self.external.c.memory.get(self.external.c.t3_line_array) as i32 == b'%' as i32 {
                if self.external.c.memory.feof(self.external.c.memory.get(self.external.c.t3_file)) == 0 {
                    continue 'restart;
                }
            }
            break 'restart;
        }
    }

    fn t3_putline(&mut self) {
        let mut p: Ptr<i8> = self.external.c.t3_line_array;
        while p < self.external.c.t3_line_ptr {
            {
                if (1 + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                    if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                        across(self.pdf_output.pdf_os_get_os_buf(1));
                    } else if 1 > self.pdf_output.pdf_buf_size as u32 {
                        self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                    } else {
                        across(self.pdf_flush());
                    }
                }
                let old = p;
                p = old.at(1);
                let old_2 = self.pdf_output.pdf_ptr;
                self.pdf_output.pdf_ptr = old_2 + 1;
                let index = old_2;
                self.pdf_buffer()[index as usize] = self.external.c.memory.get(old) as u8;
            }
        }
    }

    fn update_bbox(&mut self, llx: i32, lly: i32, urx: i32, ury: i32, is_first_glyph: i32) {
        if is_first_glyph != 0 {
            self.external.c.t3_b0 = llx;
            self.external.c.t3_b1 = lly;
            self.external.c.t3_b2 = urx;
            self.external.c.t3_b3 = ury;
        } else {
            if llx < self.external.c.t3_b0 {
                self.external.c.t3_b0 = llx;
            }
            if lly < self.external.c.t3_b1 {
                self.external.c.t3_b1 = lly;
            }
            if urx > self.external.c.t3_b2 {
                self.external.c.t3_b2 = urx;
            }
            if ury > self.external.c.t3_b3 {
                self.external.c.t3_b3 = ury;
            }
        }
    }

    fn t3_write_glyph(&mut self, f: i32) {
        let frame = self.external.c.memory.enter();
        let glyph_index = self.external.c.memory.local::<i32>(1);
        let width = self.external.c.memory.local::<i32>(1);
        let height = self.external.c.memory.local::<i32>(1);
        let depth = self.external.c.memory.local::<i32>(1);
        let llx = self.external.c.memory.local::<i32>(1);
        let lly = self.external.c.memory.local::<i32>(1);
        let urx = self.external.c.memory.local::<i32>(1);
        let ury = self.external.c.memory.local::<i32>(1);
        let mut p: Ptr<i8> = Ptr::null();
        self.t3_getline();
        let value = self.external.c.memory.strlen(self.external.c.t3_write_glyph_t3_begin_glyph_str);
        if self.external.c.memory.strncmp(self.external.c.t3_line_array, self.external.c.t3_write_glyph_t3_begin_glyph_str, value) == 0 {
            let value_2 = self.external.c.memory.strlen(self.external.c.t3_write_glyph_t3_begin_glyph_str);
            if self.external.c.memory.sscanf(self.external.c.t3_line_array.at(value_2).at(1), c!(b"%i %i %i %i %i %i %i %i ="), &[glyph_index.into(), width.into(), height.into(), depth.into(), llx.into(), lly.into(), urx.into(), ury.into()]) != 8 {
                {
                    let value_3 = self.external.c.memory.index(self.external.c.t3_line_array, 0);
                    p = value_3.at(-1);
                    if self.external.c.memory.get(p) as i32 == 10 {
                        self.external.c.memory.set(p, 0);
                    }
                }
                self.pdftex_fail(c!(b"invalid glyph preamble: `%s'"), &[self.external.c.t3_line_array.into()]);
            }
            if self.external.c.memory.get(glyph_index) < self.fonts.font_bc[f as usize] as i32 || self.external.c.memory.get(glyph_index) > self.fonts.font_ec[f as usize] as i32 {
                self.external.c.memory.leave(frame);
                return;
            }
        } else {
            self.external.c.memory.leave(frame);
            return;
        }
        if self.pdf_fonts.pdf_char_used[f as usize][(self.external.c.memory.get(glyph_index) / 8) as usize] as i32 & 1_i32 << self.external.c.memory.get(glyph_index) % 8 == 0 {
            while {
                let value_4 = self.external.c.memory.strlen(self.external.c.t3_write_glyph_t3_end_glyph_str);
                self.external.c.memory.strncmp(self.external.c.t3_line_array, self.external.c.t3_write_glyph_t3_end_glyph_str, value_4) != 0
            } {
                if self.external.c.memory.feof(self.external.c.memory.get(self.external.c.t3_file)) != 0 {
                    self.pdftex_fail(c!(b"unexpected end of file"), &[]);
                }
                self.t3_getline();
            }
            self.external.c.memory.leave(frame);
            return;
        }
        self.update_bbox(self.external.c.memory.get(llx), self.external.c.memory.get(lly), self.external.c.memory.get(urx), self.external.c.memory.get(ury), i32::from(self.external.c.t3_glyph_num == 0));
        self.external.c.t3_glyph_num += 1;
        across(self.pdf_new_dict(0, 0, 0));
        self.external.c.memory.set(self.external.c.t3_char_procs.at(self.external.c.memory.get(glyph_index)), self.pdf_objects.obj_ptr);
        if self.external.c.memory.get(width) == 0 {
            let value_5 = self.fonts.get_charwidth(InternalFontNumber(f), self.external.c.memory.get(glyph_index) as u8 as i32).0 as f32 / self.external.c.memory.get(self.external.c.t3_font_scale) / self.pdf_fonts.pdf_font_size[f as usize].0 as f32;
            self.external.c.memory.set(self.external.c.t3_char_widths.at(self.external.c.memory.get(glyph_index)), value_5);
        } else {
            self.external.c.memory.set(self.external.c.t3_char_widths.at(self.external.c.memory.get(glyph_index)), self.external.c.memory.get(width) as f32);
        }
        across(self.pdf_begin_stream());
        self.t3_getline();
        self.pdf_printf(c!(b"%i 0 %i %i %i %i d1\nq\n"), &[(self.external.c.memory.get(self.external.c.t3_char_widths.at(self.external.c.memory.get(glyph_index))) as i32).into(), self.external.c.memory.get(llx).into(), self.external.c.memory.get(lly).into(), self.external.c.memory.get(urx).into(), self.external.c.memory.get(ury).into()]);
        while {
            let value_6 = self.external.c.memory.strlen(self.external.c.t3_write_glyph_t3_end_glyph_str);
            self.external.c.memory.strncmp(self.external.c.t3_line_array, self.external.c.t3_write_glyph_t3_end_glyph_str, value_6) != 0
        } {
            if self.external.c.memory.feof(self.external.c.memory.get(self.external.c.t3_file)) != 0 {
                self.pdftex_fail(c!(b"unexpected end of file"), &[]);
            }
            let value_7 = self.external.c.memory.strlen(c!(b"BI"));
            if self.external.c.memory.strncmp(self.external.c.t3_line_array, c!(b"BI"), value_7) == 0 {
                self.external.c.t3_image_used = 1;
            }
            self.t3_putline();
            self.t3_getline();
        }
        self.pdf_puts(c!(b"Q\n"));
        across(self.pdf_end_stream());
        self.external.c.memory.leave(frame);
    }

    fn get_pk_font_scale(&mut self, f: i32) -> i32 {
        let value = across(self.pdf_output.divide_scaled(Scaled(self.pdf_fonts.pdf_font_size[f as usize].0), Scaled(self.pdf_output.one_hundred_bp.0), self.pdf_page.fixed_decimal_digits + 2)).0;
        across(self.pdf_output.divide_scaled(Scaled(self.pdf_page.pk_scale_factor), Scaled(value), 0)).0
    }

    fn pk_char_width(&mut self, f: i32, w: i32) -> i32 {
        let value = across(self.pdf_output.divide_scaled(Scaled(w), Scaled(self.pdf_fonts.pdf_font_size[f as usize].0), 7)).0;
        let value_2 = self.get_pk_font_scale(f);
        across(self.pdf_output.divide_scaled(Scaled(value), Scaled(value_2), 0)).0
    }

    pub(crate) fn getpkcharwidth(&mut self, f: i32, w: i32) -> i32 {
        (self.get_pk_font_scale(f) as f64 / 1.0E+5 * (self.pk_char_width(f, w) as f64 / 100.0) * self.pdf_fonts.pdf_font_size[f as usize].0 as f64) as i32
    }

    fn writepk(&mut self, f: i32) -> i32 {
        let frame = self.external.c.memory.enter();
        let font_ret = self.external.c.memory.local::<KpseGlyphFileType>(1);
        let cd = self.external.c.memory.local::<Chardesc>(1);
        let mut llx: i32 = 0;
        let mut lly: i32 = 0;
        let mut urx: i32 = 0;
        let mut ury: i32 = 0;
        let mut cw: i32 = 0;
        let mut rw: i32 = 0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut row: Ptr<i32> = Ptr::null();
        let mut name: Ptr<i8> = Ptr::null();
        let mut is_null_glyph: i32 = 0;
        let mut check_preamble: i32 = 0;
        let mut dpi: i32 = 0;
        let value = self.round((self.pdf_page.fixed_pk_resolution as f32 * (self.pdf_fonts.pdf_font_size[f as usize].0 as f32 / self.fonts.font_dsize[f as usize].0 as f32)) as f64) as u32;
        dpi = self.kpse_magstep_fix(value, self.pdf_page.fixed_pk_resolution as u32, Ptr::null()) as i32;
        self.external.c.cur_file_name = self.makecstring(i32::from(self.fonts.font_name[f as usize]));
        name = self.kpse_find_glyph(self.external.c.cur_file_name, dpi as u32, 1, font_ret);
        if name.is_null() || !(!self.external.c.cur_file_name.is_null() && !self.external.c.memory.get(font_ret.name()).is_null() && self.external.c.memory.strcmp(self.external.c.cur_file_name, self.external.c.memory.get(font_ret.name())) == 0) || self.kpse_bitmap_tolerance(self.external.c.memory.get(font_ret.dpi()) as f32 as f64, dpi as f32 as f64) == 0 {
            self.pdftex_fail(c!(b"Font %s at %i not found"), &[self.external.c.cur_file_name.into(), dpi.into()]);
        }
        let value_2 = self.external.c.memory.xfopen(name, c!(b"rb"));
        self.external.c.memory.set(self.external.c.t3_file, value_2);
        self.recorder_record_input(name);
        self.external.c.t3_image_used = 1;
        self.external.c.is_pk_font = 1;
        self.tex_printf(c!(b" <%s"), &[name.into()]);
        self.external.c.memory.set(cd.rastersize(), 256);
        let value_3 = self.external.c.memory.xmalloc((self.external.c.memory.get(cd.rastersize()) as u64).wrapping_mul(4)).cast::<i32>();
        self.external.c.memory.set(cd.raster(), value_3);
        check_preamble = 1;
        while self.readchar(check_preamble, cd) != 0 {
            check_preamble = 0;
            if self.pdf_fonts.pdf_char_used[f as usize][(self.external.c.memory.get(cd.charcode()) / 8) as usize] as i32 & 1_i32 << self.external.c.memory.get(cd.charcode()) % 8 == 0 {
                continue;
            }
            let value_4 = self.fonts.get_charwidth(InternalFontNumber(f), self.external.c.memory.get(cd.charcode()) as u8 as i32).0;
            let value_5 = self.pk_char_width(f, value_4) as f32;
            self.external.c.memory.set(self.external.c.t3_char_widths.at(self.external.c.memory.get(cd.charcode())), value_5);
            if self.external.c.memory.get(cd.cwidth()) < 1 || self.external.c.memory.get(cd.cheight()) < 1 {
                let value_6 = self.round(self.external.c.memory.get(self.external.c.t3_char_widths.at(self.external.c.memory.get(cd.charcode()))) as f64 / 100.0);
                self.external.c.memory.set(cd.cwidth(), value_6);
                self.external.c.memory.set(cd.xescape(), value_6);
                self.external.c.memory.set(cd.cheight(), 1);
                self.external.c.memory.set(cd.xoff(), 0);
                self.external.c.memory.set(cd.yoff(), 0);
                is_null_glyph = 1;
            } else {
                is_null_glyph = 0;
            }
            llx = -self.external.c.memory.get(cd.xoff());
            lly = self.external.c.memory.get(cd.yoff()) - self.external.c.memory.get(cd.cheight()) + 1;
            urx = self.external.c.memory.get(cd.cwidth()) + llx + 1;
            ury = self.external.c.memory.get(cd.cheight()) + lly;
            self.update_bbox(llx, lly, urx, ury, i32::from(self.external.c.t3_glyph_num == 0));
            self.external.c.t3_glyph_num += 1;
            across(self.pdf_new_dict(0, 0, 0));
            self.external.c.memory.set(self.external.c.t3_char_procs.at(self.external.c.memory.get(cd.charcode())), self.pdf_objects.obj_ptr);
            across(self.pdf_begin_stream());
            across(self.pdf_print_real(self.external.c.memory.get(self.external.c.t3_char_widths.at(self.external.c.memory.get(cd.charcode()))) as i32, 2));
            self.pdf_printf(c!(b" 0 %i %i %i %i d1\n"), &[llx.into(), lly.into(), urx.into(), ury.into()]);
            'end_stream: {
                if is_null_glyph != 0 {
                    break 'end_stream;
                }
                self.pdf_printf(c!(b"q\n%i 0 0 %i %i %i cm\nBI\n"), &[self.external.c.memory.get(cd.cwidth()).into(), self.external.c.memory.get(cd.cheight()).into(), llx.into(), lly.into()]);
                self.pdf_printf(c!(b"/W %i\n/H %i\n"), &[self.external.c.memory.get(cd.cwidth()).into(), self.external.c.memory.get(cd.cheight()).into()]);
                self.pdf_puts(c!(b"/IM true\n/BPC 1\n/D [1 0]\nID "));
                cw = (self.external.c.memory.get(cd.cwidth()) + 7) / 8;
                rw = (self.external.c.memory.get(cd.cwidth()) + 15) / 16;
                row = self.external.c.memory.get(cd.raster());
                i = 0;
                while i < self.external.c.memory.get(cd.cheight()) {
                    j = 0;
                    while j < rw - 1 {
                        {
                            if (1 + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                                if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                                    across(self.pdf_output.pdf_os_get_os_buf(1));
                                } else if 1 > self.pdf_output.pdf_buf_size as u32 {
                                    self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                                } else {
                                    across(self.pdf_flush());
                                }
                            }
                            let old = self.pdf_output.pdf_ptr;
                            self.pdf_output.pdf_ptr = old + 1;
                            let index = old;
                            self.pdf_buffer()[index as usize] = (self.external.c.memory.get(row) / 256) as u8;
                        }
                        {
                            if (1 + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                                if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                                    across(self.pdf_output.pdf_os_get_os_buf(1));
                                } else if 1 > self.pdf_output.pdf_buf_size as u32 {
                                    self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                                } else {
                                    across(self.pdf_flush());
                                }
                            }
                            let old_2 = self.pdf_output.pdf_ptr;
                            self.pdf_output.pdf_ptr = old_2 + 1;
                            let index_2 = old_2;
                            self.pdf_buffer()[index_2 as usize] = (self.external.c.memory.get(row) % 256) as u8;
                        }
                        row = row.at(1);
                        j += 1;
                    }
                    {
                        if (1 + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                            if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                                across(self.pdf_output.pdf_os_get_os_buf(1));
                            } else if 1 > self.pdf_output.pdf_buf_size as u32 {
                                self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                            } else {
                                across(self.pdf_flush());
                            }
                        }
                        let old_3 = self.pdf_output.pdf_ptr;
                        self.pdf_output.pdf_ptr = old_3 + 1;
                        let index_3 = old_3;
                        self.pdf_buffer()[index_3 as usize] = (self.external.c.memory.get(row) / 256) as u8;
                    }
                    if 2 * rw == cw {
                        {
                            if (1 + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                                if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                                    across(self.pdf_output.pdf_os_get_os_buf(1));
                                } else if 1 > self.pdf_output.pdf_buf_size as u32 {
                                    self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                                } else {
                                    across(self.pdf_flush());
                                }
                            }
                            let old_4 = self.pdf_output.pdf_ptr;
                            self.pdf_output.pdf_ptr = old_4 + 1;
                            let index_4 = old_4;
                            self.pdf_buffer()[index_4 as usize] = (self.external.c.memory.get(row) % 256) as u8;
                        }
                    }
                    row = row.at(1);
                    i += 1;
                }
                self.pdf_puts(c!(b"\nEI\nQ\n"));
            }
            across(self.pdf_end_stream());
        }
        if !self.external.c.memory.get(cd.raster()).is_null() {
            self.external.c.memory.free(self.external.c.memory.get(cd.raster()).cast::<Void>());
        }
        self.external.c.memory.set(cd.raster(), Ptr::null());
        self.external.c.cur_file_name = Ptr::null();
        self.external.c.memory.leave(frame);
        1
    }

    fn remove_duplicate_glyph_names(&mut self, g: Ptr<Ptr<i8>>, encname: Ptr<i8>) {
        let mut gl_tree: Ptr<AvlTable> = Ptr::null();
        let mut aa: Ptr<i8> = Ptr::null();
        let mut i: i32 = 0;
        gl_tree = self.avl_create(COMP_STRING_ENTRY, Ptr::null(), self.external.c.avl_xallocator);
        assert!(!gl_tree.is_null());
        i = 0;
        while i < 256 {
            'step: {
                if self.external.c.memory.get(g.at(i)) == self.external.c.notdef {
                    break 'step;
                }
                aa = self.avl_find(gl_tree, self.external.c.memory.get(g.at(i)).cast::<Void>()).cast::<i8>();
                if aa.is_null() {
                    aa = self.avl_probe(gl_tree, self.external.c.memory.get(g.at(i)).cast::<Void>()).cast::<i8>();
                    assert!(!aa.is_null());
                } else {
                    self.pdftex_warn(c!(b"%s: duplicate glyph name at position %d: %s"), &[encname.into(), i.into(), self.external.c.memory.get(g.at(i)).into()]);
                    if !self.external.c.memory.get(g.at(i)).is_null() {
                        self.external.c.memory.free(self.external.c.memory.get(g.at(i)).cast::<Void>());
                    }
                    self.external.c.memory.set(g.at(i), Ptr::null());
                    self.external.c.memory.set(g.at(i), self.external.c.notdef);
                }
            }
            i += 1;
        }
        self.avl_destroy(gl_tree, Function::NULL);
    }

    pub(crate) fn writet3(&mut self, fm: Ptr<FmEntry>, objnum: i32, f: i32) {
        let mut i: i32 = 0;
        let mut wptr: i32 = 0;
        let mut eptr: i32 = 0;
        let mut cptr: i32 = 0;
        let mut first_char: i32 = 0;
        let mut last_char: i32 = 0;
        let mut pk_font_scale: i32 = 0;
        let mut is_notdef: i32 = 0;
        let mut fe: Ptr<FeEntry> = Ptr::null();
        let mut glyph_names: Ptr<Ptr<i8>> = Ptr::null();
        let mut tounicode_objnum: i32 = 0;
        self.external.c.t3_glyph_num = 0;
        self.external.c.t3_image_used = 0;
        i = 0;
        while i < 256 {
            self.external.c.memory.set(self.external.c.t3_char_procs.at(i), 0);
            self.external.c.memory.set(self.external.c.t3_char_widths.at(i), 0.0);
            i += 1;
        }
        fe = if !fm.is_null() && !self.external.c.memory.get(fm.encname()).is_null() { self.get_fe_entry(self.external.c.memory.get(fm.encname())) } else { Ptr::null() };
        glyph_names = if !fe.is_null() { self.external.c.memory.get(fe.glyph_names()) } else { Ptr::null() };
        if !glyph_names.is_null() {
            self.remove_duplicate_glyph_names(glyph_names, self.external.c.memory.get(fm.encname()));
        }
        let value = self.getnullstr();
        let value_2 = self.maketexstring(c!(b".pgc"));
        self.files.pack_file_name(StrNumber(i32::from(self.fonts.font_name[f as usize])), StrNumber(value), StrNumber(value_2), &mut self.strings);
        let value_3 = across(self.files.make_name_string(&mut self.strings)).0;
        self.external.c.cur_file_name = self.makecstring(value_3);
        self.external.c.is_pk_font = 0;
        'write_font_dict: {
            if self.open_input(self.external.c.t3_file, 41, c!(b"rb")) == 0 {
                if self.writepk(f) != 0 {
                    break 'write_font_dict;
                } else {
                    self.external.c.cur_file_name = Ptr::null();
                    return;
                }
            }
            let copy = self.name_of_file_copy();
            self.tex_printf(c!(b"<%s"), &[copy.at(1 - 1).into()]);
            self.t3_getline();
            let value_4 = self.external.c.memory.strlen(self.external.c.writet3_t3_font_scale_str);
            if self.external.c.memory.strncmp(self.external.c.t3_line_array, self.external.c.writet3_t3_font_scale_str, value_4) != 0 || {
                let value_5 = self.external.c.memory.strlen(self.external.c.writet3_t3_font_scale_str);
                self.external.c.memory.sscanf(self.external.c.t3_line_array.at(value_5).at(1), c!(b"%g"), &[self.external.c.t3_font_scale.into()]) < 1
            } || self.external.c.memory.get(self.external.c.t3_font_scale) <= 0.0 || self.external.c.memory.get(self.external.c.t3_font_scale) > 1000.0 {
                self.pdftex_fail(c!(b"missing or invalid font scale"), &[]);
            }
            while self.external.c.memory.feof(self.external.c.memory.get(self.external.c.t3_file)) == 0 {
                self.t3_write_glyph(f);
            }
        }
        i = self.fonts.font_bc[f as usize] as i32;
        'repeat: while i <= self.fonts.font_ec[f as usize] as i32 {
            if self.pdf_fonts.pdf_char_used[f as usize][(i / 8) as usize] as i32 & 1_i32 << i % 8 != 0 {
                break 'repeat;
            }
            i += 1;
        }
        first_char = i;
        i = self.fonts.font_ec[f as usize] as i32;
        'repeat_2: while i > first_char {
            if self.pdf_fonts.pdf_char_used[f as usize][(i / 8) as usize] as i32 & 1_i32 << i % 8 != 0 {
                break 'repeat_2;
            }
            i -= 1;
        }
        last_char = i;
        if self.pdf_page.fixed_gen_tounicode > 0 && i32::from(self.pdf_fonts.pdf_font_nobuiltin_tounicode[f as usize]) == 0 && !fe.is_null() {
            tounicode_objnum = self.write_tounicode(glyph_names, self.external.c.memory.get(fm.tfm_name()), self.external.c.memory.get(fe.name()));
        } else {
            tounicode_objnum = 0;
        }
        across(self.pdf_begin_dict(objnum, 1));
        self.pdf_puts(c!(b"/Type /Font\n/Subtype /Type3\n"));
        self.pdf_printf(c!(b"/Name /F%i\n"), &[f.into()]);
        if i32::from(self.pdf_fonts.pdf_font_attr[f as usize]) != self.getnullstr() {
            across(self.pdf_print(StrNumber(i32::from(self.pdf_fonts.pdf_font_attr[f as usize]))));
            self.pdf_puts(c!(b"\n"));
        }
        if self.external.c.is_pk_font != 0 {
            pk_font_scale = self.get_pk_font_scale(f);
            self.pdf_puts(c!(b"/FontMatrix ["));
            across(self.pdf_print_real(pk_font_scale, 5));
            self.pdf_puts(c!(b" 0 0 "));
            across(self.pdf_print_real(pk_font_scale, 5));
            self.pdf_puts(c!(b" 0 0]\n"));
        } else {
            self.pdf_printf(c!(b"/FontMatrix [%g 0 0 %g 0 0]\n"), &[(self.external.c.memory.get(self.external.c.t3_font_scale) as f64).into(), (self.external.c.memory.get(self.external.c.t3_font_scale) as f64).into()]);
        }
        self.pdf_printf(c!(b"/%s [ %i %i %i %i ]\n"), &[self.external.c.memory.get(self.external.c.writet3_font_key.at(6).pdfname()).into(), self.external.c.t3_b0.into(), self.external.c.t3_b1.into(), self.external.c.t3_b2.into(), self.external.c.t3_b3.into()]);
        self.pdf_printf(c!(b"/Resources << /ProcSet [ /PDF %s] >>\n"), &[(if self.external.c.t3_image_used != 0 { c!(b"/ImageB ") } else { c!(b"") }).into()]);
        self.pdf_printf(c!(b"/FirstChar %i\n/LastChar %i\n"), &[first_char.into(), last_char.into()]);
        wptr = across(self.pdf_new_objnum());
        eptr = across(self.pdf_new_objnum());
        cptr = across(self.pdf_new_objnum());
        self.pdf_printf(c!(b"/Widths %i 0 R\n/Encoding %i 0 R\n/CharProcs %i 0 R\n"), &[wptr.into(), eptr.into(), cptr.into()]);
        if tounicode_objnum != 0 {
            self.pdf_printf(c!(b"/ToUnicode %i 0 R\n"), &[tounicode_objnum.into()]);
        }
        across(self.pdf_end_dict());
        across(self.pdf_begin_obj(wptr, 1));
        self.pdf_puts(c!(b"["));
        if self.external.c.is_pk_font != 0 {
            i = first_char;
            while i <= last_char {
                across(self.pdf_print_real(self.external.c.memory.get(self.external.c.t3_char_widths.at(i)) as i32, 2));
                self.pdf_puts(c!(b" "));
                i += 1;
            }
        } else {
            i = first_char;
            while i <= last_char {
                self.pdf_printf(c!(b"%i "), &[(self.external.c.memory.get(self.external.c.t3_char_widths.at(i)) as i32).into()]);
                i += 1;
            }
        }
        self.pdf_puts(c!(b"]\n"));
        across(self.pdf_end_obj());
        across(self.pdf_begin_dict(eptr, 1));
        self.pdf_printf(c!(b"/Type /Encoding\n/Differences [%i"), &[first_char.into()]);
        if self.external.c.memory.get(self.external.c.t3_char_procs.at(first_char)) == 0 {
            self.pdf_printf(c!(b"/%s"), &[self.external.c.notdef.into()]);
            is_notdef = 1;
        } else {
            if !glyph_names.is_null() && !self.external.c.memory.get(glyph_names.at(first_char)).is_null() && self.external.c.memory.get(glyph_names.at(first_char)) != self.external.c.notdef {
                self.pdf_printf(c!(b"/%s"), &[self.external.c.memory.get(glyph_names.at(first_char)).into()]);
            } else {
                self.pdf_printf(c!(b"/a%i"), &[first_char.into()]);
            }
            is_notdef = 0;
        }
        i = first_char + 1;
        while i <= last_char {
            if self.external.c.memory.get(self.external.c.t3_char_procs.at(i)) == 0 {
                if is_notdef == 0 {
                    self.pdf_printf(c!(b" %i/%s"), &[i.into(), self.external.c.notdef.into()]);
                    is_notdef = 1;
                }
            } else {
                if is_notdef != 0 {
                    self.pdf_printf(c!(b" %i"), &[i.into()]);
                    is_notdef = 0;
                }
                if !glyph_names.is_null() && !self.external.c.memory.get(glyph_names.at(i)).is_null() && self.external.c.memory.get(glyph_names.at(i)) != self.external.c.notdef {
                    self.pdf_printf(c!(b"/%s"), &[self.external.c.memory.get(glyph_names.at(i)).into()]);
                } else {
                    self.pdf_printf(c!(b"/a%i"), &[i.into()]);
                }
            }
            i += 1;
        }
        self.pdf_puts(c!(b"]\n"));
        across(self.pdf_end_dict());
        across(self.pdf_begin_dict(cptr, 1));
        i = first_char;
        while i <= last_char {
            if self.external.c.memory.get(self.external.c.t3_char_procs.at(i)) != 0 {
                if !glyph_names.is_null() && !self.external.c.memory.get(glyph_names.at(i)).is_null() && self.external.c.memory.get(glyph_names.at(i)) != self.external.c.notdef {
                    self.pdf_printf(c!(b"/%s %i 0 R\n"), &[self.external.c.memory.get(glyph_names.at(i)).into(), self.external.c.memory.get(self.external.c.t3_char_procs.at(i)).into()]);
                } else {
                    self.pdf_printf(c!(b"/a%i %i 0 R\n"), &[i.into(), self.external.c.memory.get(self.external.c.t3_char_procs.at(i)).into()]);
                }
            }
            i += 1;
        }
        across(self.pdf_end_dict());
        self.external.c.memory.xfclose(self.external.c.memory.get(self.external.c.t3_file), self.external.c.cur_file_name);
        self.tex_printf(c!(b">"), &[]);
        self.external.c.cur_file_name = Ptr::null();
    }
}
