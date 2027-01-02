//! From `writepng`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;
use pascal_rt::across;

impl Tex {
    pub(crate) fn warn(&mut self, png_ptr: Ptr<PngStructDef>, msg: Ptr<i8>) {

    }

    pub(crate) fn read_png_info(&mut self, img: i32) {
        let png_file: Ptr<IoFile> = self.external.c.memory.xfopen(self.external.c.memory.get(self.external.c.image_array.at(img).image_name()), c!(b"rb"));
        let value = self.png_create_read_struct(c!(b"1.6.39"), Ptr::null(), Function::NULL, WARN);
        self.external.c.memory.set(self.external.c.image_array.at(img).image_struct().png().png_ptr(), value);
        if value.is_null() {
            self.pdftex_fail(c!(b"libpng: png_create_read_struct() failed"), &[]);
        }
        let value_2 = self.png_create_info_struct(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()));
        self.external.c.memory.set(self.external.c.image_array.at(img).image_struct().png().info_ptr(), value_2);
        if value_2.is_null() {
            self.pdftex_fail(c!(b"libpng: png_create_info_struct() failed"), &[]);
        }
        let value_3 = self.png_set_longjmp_fn(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), LONGJMP, 200);
        if self.external.c.memory._setjmp(value_3.elements()) != 0 {
            self.pdftex_fail(c!(b"libpng: internal error"), &[]);
        }
        self.png_set_option(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), 2, 3);
        self.png_init_io(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), png_file);
        self.png_read_info(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr()));
        let value_4 = self.png_get_image_width(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32;
        self.external.c.memory.set(self.external.c.image_array.at(img).width(), value_4);
        let value_5 = self.png_get_image_height(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32;
        self.external.c.memory.set(self.external.c.image_array.at(img).height(), value_5);
        if self.png_get_valid(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr()), 128) != 0 {
            let value_6 = 0.025399999999999999 * self.png_get_x_pixels_per_meter(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as f64;
            let value_7 = self.round(value_6);
            self.external.c.memory.set(self.external.c.image_array.at(img).x_res(), value_7);
            let value_8 = 0.025399999999999999 * self.png_get_y_pixels_per_meter(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as f64;
            let value_9 = self.round(value_8);
            self.external.c.memory.set(self.external.c.image_array.at(img).y_res(), value_9);
        }
        match self.png_get_color_type(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32 {
            3 => {
                self.external.c.memory.set(self.external.c.image_array.at(img).color_type(), 6);
            }
            0 | 4 => {
                self.external.c.memory.set(self.external.c.image_array.at(img).color_type(), 1);
            }
            2 | 6 => {
                self.external.c.memory.set(self.external.c.image_array.at(img).color_type(), 2);
            }
            _ => {
                let value_10 = self.png_get_color_type(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32;
                self.pdftex_fail(c!(b"unsupported type of color_type <%i>"), &[value_10.into()]);
            }
        }
        if (self.pdf_output.fixed_pdf_major_version > 1 || self.pdf_output.fixed_pdf_minor_version >= 4) && (self.png_get_color_type(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32 == 4 || self.png_get_color_type(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32 == 6) {
            if self.external.c.transparent_page_group == 0 {
                self.external.c.transparent_page_group = across(self.pdf_new_objnum());
            }
            if self.pdf_output.pdf_page_group_val == 0 {
                self.pdf_output.pdf_page_group_val = self.external.c.transparent_page_group;
            }
            self.external.c.memory.set(self.external.c.image_array.at(img).group_ref(), self.pdf_output.pdf_page_group_val);
        }
    }

    fn write_png_palette(&mut self, img: i32) {
        let frame = self.external.c.memory.enter();
        let palette = self.external.c.memory.local::<Ptr<PngColorStruct>>(1);
        let num_palette = self.external.c.memory.local::<i32>(1);
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut l: i32 = 0;
        let mut row: Ptr<u8> = Ptr::null();
        let mut r: Ptr<u8> = Ptr::null();
        let mut rows: Ptr<Ptr<u8>> = Ptr::null();
        let mut palette_objnum: i32 = 0;
        self.png_get_PLTE(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr()), palette, num_palette);
        across(self.pdf_create_obj(0, 0));
        palette_objnum = self.pdf_objects.obj_ptr;
        if self.external.c.memory.get(self.external.c.image_array.at(img).colorspace_ref()) != 0 {
            self.pdf_printf(c!(b"%i 0 R\n"), &[self.external.c.memory.get(self.external.c.image_array.at(img).colorspace_ref()).into()]);
        } else {
            self.pdf_printf(c!(b"[/Indexed /DeviceRGB %i %i 0 R]\n"), &[(self.external.c.memory.get(num_palette) - 1).into(), palette_objnum.into()]);
        }
        across(self.pdf_begin_stream());
        if self.png_get_interlace_type(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32 == 0 {
            let value = self.png_get_rowbytes(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())).wrapping_mul(1);
            row = self.external.c.memory.xmalloc(value).cast::<u8>();
            i = 0;
            while i < self.png_get_image_height(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32 {
                self.png_read_row(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), row, Ptr::null());
                r = row;
                k = self.png_get_rowbytes(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32;
                while k > 0 {
                    l = if k > self.pdf_output.pdf_buf_size { self.pdf_output.pdf_buf_size } else { k };
                    if (l + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                        if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                            across(self.pdf_output.pdf_os_get_os_buf(l));
                        } else if l as u32 > self.pdf_output.pdf_buf_size as u32 {
                            self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                        } else {
                            across(self.pdf_flush());
                        }
                    }
                    j = 0;
                    while j < l {
                        let old = r;
                        r = old.at(1);
                        let old_2 = self.pdf_output.pdf_ptr;
                        self.pdf_output.pdf_ptr = old_2 + 1;
                        let index = old_2;
                        self.pdf_buffer()[index as usize] = self.external.c.memory.get(old);
                        j += 1;
                    }
                    k -= l;
                }
                i += 1;
            }
            if !row.is_null() {
                self.external.c.memory.free(row.cast::<Void>());
            }
            row = Ptr::null();
        } else {
            if (self.png_get_image_height(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as u64).wrapping_mul(self.png_get_rowbytes(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr()))) >= 10240000 {
                self.pdftex_warn(c!(b"large interlaced PNG might cause out of memory (use non-interlaced PNG to fix this)"), &[]);
            }
            let value_2 = (self.png_get_image_height(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as u64).wrapping_mul(8);
            rows = self.external.c.memory.xmalloc(value_2).cast::<Ptr<u8>>();
            i = 0;
            while (i as u32) < self.png_get_image_height(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) {
                let value_3 = self.png_get_rowbytes(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())).wrapping_mul(1);
                let value_4 = self.external.c.memory.xmalloc(value_3).cast::<u8>();
                self.external.c.memory.set(rows.at(i), value_4);
                i += 1;
            }
            self.png_read_image(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), rows);
            i = 0;
            while i < self.png_get_image_height(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32 {
                row = self.external.c.memory.get(rows.at(i));
                k = self.png_get_rowbytes(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32;
                while k > 0 {
                    l = if k > self.pdf_output.pdf_buf_size { self.pdf_output.pdf_buf_size } else { k };
                    if (l + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                        if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                            across(self.pdf_output.pdf_os_get_os_buf(l));
                        } else if l as u32 > self.pdf_output.pdf_buf_size as u32 {
                            self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                        } else {
                            across(self.pdf_flush());
                        }
                    }
                    j = 0;
                    while j < l {
                        let old_3 = row;
                        row = old_3.at(1);
                        let old_4 = self.pdf_output.pdf_ptr;
                        self.pdf_output.pdf_ptr = old_4 + 1;
                        let index_2 = old_4;
                        self.pdf_buffer()[index_2 as usize] = self.external.c.memory.get(old_3);
                        j += 1;
                    }
                    k -= l;
                }
                if !self.external.c.memory.get(rows.at(i)).is_null() {
                    self.external.c.memory.free(self.external.c.memory.get(rows.at(i)).cast::<Void>());
                }
                self.external.c.memory.set(rows.at(i), Ptr::null());
                i += 1;
            }
            if !rows.is_null() {
                self.external.c.memory.free(rows.cast::<Void>());
            }
            rows = Ptr::null();
        }
        across(self.pdf_end_stream());
        if palette_objnum > 0 {
            across(self.pdf_begin_dict(palette_objnum, 0));
            across(self.pdf_begin_stream());
            i = 0;
            while (i as u32) < self.external.c.memory.get(num_palette) as u32 {
                if (3 + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                    if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                        across(self.pdf_output.pdf_os_get_os_buf(3));
                    } else if 3 > self.pdf_output.pdf_buf_size as u32 {
                        self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                    } else {
                        across(self.pdf_flush());
                    }
                }
                let old_5 = self.pdf_output.pdf_ptr;
                self.pdf_output.pdf_ptr = old_5 + 1;
                let index_3 = old_5;
                self.pdf_buffer()[index_3 as usize] = self.external.c.memory.get(self.external.c.memory.get(palette).at(i).red());
                let old_6 = self.pdf_output.pdf_ptr;
                self.pdf_output.pdf_ptr = old_6 + 1;
                let index_4 = old_6;
                self.pdf_buffer()[index_4 as usize] = self.external.c.memory.get(self.external.c.memory.get(palette).at(i).green());
                let old_7 = self.pdf_output.pdf_ptr;
                self.pdf_output.pdf_ptr = old_7 + 1;
                let index_5 = old_7;
                self.pdf_buffer()[index_5 as usize] = self.external.c.memory.get(self.external.c.memory.get(palette).at(i).blue());
                i += 1;
            }
            across(self.pdf_end_stream());
        }
        self.external.c.memory.leave(frame);
    }

    fn write_png_gray(&mut self, img: i32) {
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut l: i32 = 0;
        let mut row: Ptr<u8> = Ptr::null();
        let mut r: Ptr<u8> = Ptr::null();
        let mut rows: Ptr<Ptr<u8>> = Ptr::null();
        if self.external.c.memory.get(self.external.c.image_array.at(img).colorspace_ref()) != 0 {
            self.pdf_printf(c!(b"%i 0 R\n"), &[self.external.c.memory.get(self.external.c.image_array.at(img).colorspace_ref()).into()]);
        } else {
            self.pdf_puts(c!(b"/DeviceGray\n"));
        }
        across(self.pdf_begin_stream());
        if self.png_get_interlace_type(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32 == 0 {
            let value = self.png_get_rowbytes(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())).wrapping_mul(1);
            row = self.external.c.memory.xmalloc(value).cast::<u8>();
            i = 0;
            while i < self.png_get_image_height(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32 {
                self.png_read_row(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), row, Ptr::null());
                r = row;
                k = self.png_get_rowbytes(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32;
                while k > 0 {
                    l = if k > self.pdf_output.pdf_buf_size { self.pdf_output.pdf_buf_size } else { k };
                    if (l + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                        if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                            across(self.pdf_output.pdf_os_get_os_buf(l));
                        } else if l as u32 > self.pdf_output.pdf_buf_size as u32 {
                            self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                        } else {
                            across(self.pdf_flush());
                        }
                    }
                    j = 0;
                    while j < l {
                        let old = r;
                        r = old.at(1);
                        let old_2 = self.pdf_output.pdf_ptr;
                        self.pdf_output.pdf_ptr = old_2 + 1;
                        let index = old_2;
                        self.pdf_buffer()[index as usize] = self.external.c.memory.get(old);
                        j += 1;
                    }
                    k -= l;
                }
                i += 1;
            }
            if !row.is_null() {
                self.external.c.memory.free(row.cast::<Void>());
            }
            row = Ptr::null();
        } else {
            if (self.png_get_image_height(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as u64).wrapping_mul(self.png_get_rowbytes(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr()))) >= 10240000 {
                self.pdftex_warn(c!(b"large interlaced PNG might cause out of memory (use non-interlaced PNG to fix this)"), &[]);
            }
            let value_2 = (self.png_get_image_height(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as u64).wrapping_mul(8);
            rows = self.external.c.memory.xmalloc(value_2).cast::<Ptr<u8>>();
            i = 0;
            while (i as u32) < self.png_get_image_height(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) {
                let value_3 = self.png_get_rowbytes(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())).wrapping_mul(1);
                let value_4 = self.external.c.memory.xmalloc(value_3).cast::<u8>();
                self.external.c.memory.set(rows.at(i), value_4);
                i += 1;
            }
            self.png_read_image(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), rows);
            i = 0;
            while i < self.png_get_image_height(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32 {
                row = self.external.c.memory.get(rows.at(i));
                k = self.png_get_rowbytes(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32;
                while k > 0 {
                    l = if k > self.pdf_output.pdf_buf_size { self.pdf_output.pdf_buf_size } else { k };
                    if (l + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                        if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                            across(self.pdf_output.pdf_os_get_os_buf(l));
                        } else if l as u32 > self.pdf_output.pdf_buf_size as u32 {
                            self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                        } else {
                            across(self.pdf_flush());
                        }
                    }
                    j = 0;
                    while j < l {
                        let old_3 = row;
                        row = old_3.at(1);
                        let old_4 = self.pdf_output.pdf_ptr;
                        self.pdf_output.pdf_ptr = old_4 + 1;
                        let index_2 = old_4;
                        self.pdf_buffer()[index_2 as usize] = self.external.c.memory.get(old_3);
                        j += 1;
                    }
                    k -= l;
                }
                if !self.external.c.memory.get(rows.at(i)).is_null() {
                    self.external.c.memory.free(self.external.c.memory.get(rows.at(i)).cast::<Void>());
                }
                self.external.c.memory.set(rows.at(i), Ptr::null());
                i += 1;
            }
            if !rows.is_null() {
                self.external.c.memory.free(rows.cast::<Void>());
            }
            rows = Ptr::null();
        }
        across(self.pdf_end_stream());
    }

    fn write_png_gray_alpha(&mut self, img: i32) {
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut l: i32 = 0;
        let mut row: Ptr<u8> = Ptr::null();
        let mut r: Ptr<u8> = Ptr::null();
        let mut rows: Ptr<Ptr<u8>> = Ptr::null();
        let mut smask_objnum: i32 = 0;
        let mut smask: Ptr<u8> = Ptr::null();
        let mut smask_ptr: i32 = 0;
        let mut smask_size: i32 = 0;
        let mut bitdepth: i32 = 0;
        if self.external.c.memory.get(self.external.c.image_array.at(img).colorspace_ref()) != 0 {
            self.pdf_printf(c!(b"%i 0 R\n"), &[self.external.c.memory.get(self.external.c.image_array.at(img).colorspace_ref()).into()]);
        } else {
            self.pdf_puts(c!(b"/DeviceGray\n"));
        }
        across(self.pdf_create_obj(0, 0));
        smask_objnum = self.pdf_objects.obj_ptr;
        self.pdf_printf(c!(b"/SMask %i 0 R\n"), &[smask_objnum.into()]);
        smask_size = (self.png_get_rowbytes(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) / 2).wrapping_mul(self.png_get_image_height(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as u64) as i32;
        smask = self.external.c.memory.xmalloc((smask_size as u64).wrapping_mul(1)).cast::<u8>();
        across(self.pdf_begin_stream());
        if self.png_get_interlace_type(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32 == 0 {
            let value = self.png_get_rowbytes(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())).wrapping_mul(1);
            row = self.external.c.memory.xmalloc(value).cast::<u8>();
            if self.png_get_bit_depth(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32 == 16 && i32::from(self.pdf_output.fixed_image_hicolor) != 0 {
                i = 0;
                while i < self.png_get_image_height(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32 {
                    self.png_read_row(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), row, Ptr::null());
                    r = row;
                    k = self.png_get_rowbytes(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32;
                    while k > 0 {
                        l = if k > self.pdf_output.pdf_buf_size { self.pdf_output.pdf_buf_size } else { k };
                        if (l + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                            if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                                across(self.pdf_output.pdf_os_get_os_buf(l));
                            } else if l as u32 > self.pdf_output.pdf_buf_size as u32 {
                                self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                            } else {
                                across(self.pdf_flush());
                            }
                        }
                        j = 0;
                        while j < l {
                            if j % 4 == 0 || j % 4 == 1 {
                                let old = r;
                                r = old.at(1);
                                let old_2 = self.pdf_output.pdf_ptr;
                                self.pdf_output.pdf_ptr = old_2 + 1;
                                let index = old_2;
                                self.pdf_buffer()[index as usize] = self.external.c.memory.get(old);
                            } else {
                                let old_3 = r;
                                r = old_3.at(1);
                                let old_4 = smask_ptr;
                                smask_ptr += 1;
                                self.external.c.memory.set(smask.at(old_4), self.external.c.memory.get(old_3));
                            }
                            j += 1;
                        }
                        k -= l;
                    }
                    i += 1;
                }
            } else {
                i = 0;
                while i < self.png_get_image_height(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32 {
                    self.png_read_row(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), row, Ptr::null());
                    r = row;
                    k = self.png_get_rowbytes(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32;
                    while k > 0 {
                        l = if k > self.pdf_output.pdf_buf_size { self.pdf_output.pdf_buf_size } else { k };
                        if (l + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                            if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                                across(self.pdf_output.pdf_os_get_os_buf(l));
                            } else if l as u32 > self.pdf_output.pdf_buf_size as u32 {
                                self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                            } else {
                                across(self.pdf_flush());
                            }
                        }
                        j = 0;
                        while j < l {
                            if j % 2 == 0 {
                                let old_5 = r;
                                r = old_5.at(1);
                                let old_6 = self.pdf_output.pdf_ptr;
                                self.pdf_output.pdf_ptr = old_6 + 1;
                                let index_2 = old_6;
                                self.pdf_buffer()[index_2 as usize] = self.external.c.memory.get(old_5);
                            } else {
                                let old_7 = r;
                                r = old_7.at(1);
                                let old_8 = smask_ptr;
                                smask_ptr += 1;
                                self.external.c.memory.set(smask.at(old_8), self.external.c.memory.get(old_7));
                            }
                            j += 1;
                        }
                        k -= l;
                    }
                    i += 1;
                }
            }
            if !row.is_null() {
                self.external.c.memory.free(row.cast::<Void>());
            }
            row = Ptr::null();
        } else {
            if (self.png_get_image_height(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as u64).wrapping_mul(self.png_get_rowbytes(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr()))) >= 10240000 {
                self.pdftex_warn(c!(b"large interlaced PNG might cause out of memory (use non-interlaced PNG to fix this)"), &[]);
            }
            let value_2 = (self.png_get_image_height(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as u64).wrapping_mul(8);
            rows = self.external.c.memory.xmalloc(value_2).cast::<Ptr<u8>>();
            i = 0;
            while (i as u32) < self.png_get_image_height(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) {
                let value_3 = self.png_get_rowbytes(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())).wrapping_mul(1);
                let value_4 = self.external.c.memory.xmalloc(value_3).cast::<u8>();
                self.external.c.memory.set(rows.at(i), value_4);
                i += 1;
            }
            self.png_read_image(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), rows);
            if self.png_get_bit_depth(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32 == 16 && i32::from(self.pdf_output.fixed_image_hicolor) != 0 {
                i = 0;
                while i < self.png_get_image_height(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32 {
                    row = self.external.c.memory.get(rows.at(i));
                    k = self.png_get_rowbytes(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32;
                    while k > 0 {
                        l = if k > self.pdf_output.pdf_buf_size { self.pdf_output.pdf_buf_size } else { k };
                        if (l + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                            if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                                across(self.pdf_output.pdf_os_get_os_buf(l));
                            } else if l as u32 > self.pdf_output.pdf_buf_size as u32 {
                                self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                            } else {
                                across(self.pdf_flush());
                            }
                        }
                        j = 0;
                        while j < l {
                            if j % 4 == 0 || j % 4 == 1 {
                                let old_9 = row;
                                row = old_9.at(1);
                                let old_10 = self.pdf_output.pdf_ptr;
                                self.pdf_output.pdf_ptr = old_10 + 1;
                                let index_3 = old_10;
                                self.pdf_buffer()[index_3 as usize] = self.external.c.memory.get(old_9);
                            } else {
                                let old_11 = row;
                                row = old_11.at(1);
                                let old_12 = smask_ptr;
                                smask_ptr += 1;
                                self.external.c.memory.set(smask.at(old_12), self.external.c.memory.get(old_11));
                            }
                            j += 1;
                        }
                        k -= l;
                    }
                    if !self.external.c.memory.get(rows.at(i)).is_null() {
                        self.external.c.memory.free(self.external.c.memory.get(rows.at(i)).cast::<Void>());
                    }
                    self.external.c.memory.set(rows.at(i), Ptr::null());
                    i += 1;
                }
            } else {
                i = 0;
                while i < self.png_get_image_height(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32 {
                    row = self.external.c.memory.get(rows.at(i));
                    k = self.png_get_rowbytes(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32;
                    while k > 0 {
                        l = if k > self.pdf_output.pdf_buf_size { self.pdf_output.pdf_buf_size } else { k };
                        if (l + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                            if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                                across(self.pdf_output.pdf_os_get_os_buf(l));
                            } else if l as u32 > self.pdf_output.pdf_buf_size as u32 {
                                self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                            } else {
                                across(self.pdf_flush());
                            }
                        }
                        j = 0;
                        while j < l {
                            if j % 2 == 0 {
                                let old_13 = row;
                                row = old_13.at(1);
                                let old_14 = self.pdf_output.pdf_ptr;
                                self.pdf_output.pdf_ptr = old_14 + 1;
                                let index_4 = old_14;
                                self.pdf_buffer()[index_4 as usize] = self.external.c.memory.get(old_13);
                            } else {
                                let old_15 = row;
                                row = old_15.at(1);
                                let old_16 = smask_ptr;
                                smask_ptr += 1;
                                self.external.c.memory.set(smask.at(old_16), self.external.c.memory.get(old_15));
                            }
                            j += 1;
                        }
                        k -= l;
                    }
                    if !self.external.c.memory.get(rows.at(i)).is_null() {
                        self.external.c.memory.free(self.external.c.memory.get(rows.at(i)).cast::<Void>());
                    }
                    self.external.c.memory.set(rows.at(i), Ptr::null());
                    i += 1;
                }
            }
            if !rows.is_null() {
                self.external.c.memory.free(rows.cast::<Void>());
            }
            rows = Ptr::null();
        }
        across(self.pdf_end_stream());
        across(self.pdf_flush());
        if smask_objnum > 0 {
            bitdepth = self.png_get_bit_depth(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32;
            across(self.pdf_begin_dict(smask_objnum, 0));
            self.pdf_puts(c!(b"/Type /XObject\n/Subtype /Image\n"));
            let value_5 = self.png_get_image_width(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32;
            let value_6 = self.png_get_image_height(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32;
            self.pdf_printf(c!(b"/Width %i\n/Height %i\n/BitsPerComponent %i\n"), &[value_5.into(), value_6.into(), (if bitdepth == 16 { 8 } else { bitdepth }).into()]);
            self.pdf_puts(c!(b"/ColorSpace /DeviceGray\n"));
            across(self.pdf_begin_stream());
            i = 0;
            while i < smask_size {
                if i % 8 == 0 {
                    if (8 + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                        if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                            across(self.pdf_output.pdf_os_get_os_buf(8));
                        } else if 8 > self.pdf_output.pdf_buf_size as u32 {
                            self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                        } else {
                            across(self.pdf_flush());
                        }
                    }
                }
                let old_17 = self.pdf_output.pdf_ptr;
                self.pdf_output.pdf_ptr = old_17 + 1;
                let index_5 = old_17;
                self.pdf_buffer()[index_5 as usize] = self.external.c.memory.get(smask.at(i));
                if bitdepth == 16 {
                    i += 1;
                }
                i += 1;
            }
            if !smask.is_null() {
                self.external.c.memory.free(smask.cast::<Void>());
            }
            smask = Ptr::null();
            across(self.pdf_end_stream());
        }
    }

    fn write_png_rgb(&mut self, img: i32) {
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut l: i32 = 0;
        let mut row: Ptr<u8> = Ptr::null();
        let mut r: Ptr<u8> = Ptr::null();
        let mut rows: Ptr<Ptr<u8>> = Ptr::null();
        if self.external.c.memory.get(self.external.c.image_array.at(img).colorspace_ref()) != 0 {
            self.pdf_printf(c!(b"%i 0 R\n"), &[self.external.c.memory.get(self.external.c.image_array.at(img).colorspace_ref()).into()]);
        } else {
            self.pdf_puts(c!(b"/DeviceRGB\n"));
        }
        across(self.pdf_begin_stream());
        if self.png_get_interlace_type(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32 == 0 {
            let value = self.png_get_rowbytes(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())).wrapping_mul(1);
            row = self.external.c.memory.xmalloc(value).cast::<u8>();
            i = 0;
            while i < self.png_get_image_height(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32 {
                self.png_read_row(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), row, Ptr::null());
                r = row;
                k = self.png_get_rowbytes(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32;
                while k > 0 {
                    l = if k > self.pdf_output.pdf_buf_size { self.pdf_output.pdf_buf_size } else { k };
                    if (l + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                        if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                            across(self.pdf_output.pdf_os_get_os_buf(l));
                        } else if l as u32 > self.pdf_output.pdf_buf_size as u32 {
                            self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                        } else {
                            across(self.pdf_flush());
                        }
                    }
                    j = 0;
                    while j < l {
                        let old = r;
                        r = old.at(1);
                        let old_2 = self.pdf_output.pdf_ptr;
                        self.pdf_output.pdf_ptr = old_2 + 1;
                        let index = old_2;
                        self.pdf_buffer()[index as usize] = self.external.c.memory.get(old);
                        j += 1;
                    }
                    k -= l;
                }
                i += 1;
            }
            if !row.is_null() {
                self.external.c.memory.free(row.cast::<Void>());
            }
            row = Ptr::null();
        } else {
            if (self.png_get_image_height(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as u64).wrapping_mul(self.png_get_rowbytes(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr()))) >= 10240000 {
                self.pdftex_warn(c!(b"large interlaced PNG might cause out of memory (use non-interlaced PNG to fix this)"), &[]);
            }
            let value_2 = (self.png_get_image_height(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as u64).wrapping_mul(8);
            rows = self.external.c.memory.xmalloc(value_2).cast::<Ptr<u8>>();
            i = 0;
            while (i as u32) < self.png_get_image_height(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) {
                let value_3 = self.png_get_rowbytes(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())).wrapping_mul(1);
                let value_4 = self.external.c.memory.xmalloc(value_3).cast::<u8>();
                self.external.c.memory.set(rows.at(i), value_4);
                i += 1;
            }
            self.png_read_image(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), rows);
            i = 0;
            while i < self.png_get_image_height(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32 {
                row = self.external.c.memory.get(rows.at(i));
                k = self.png_get_rowbytes(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32;
                while k > 0 {
                    l = if k > self.pdf_output.pdf_buf_size { self.pdf_output.pdf_buf_size } else { k };
                    if (l + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                        if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                            across(self.pdf_output.pdf_os_get_os_buf(l));
                        } else if l as u32 > self.pdf_output.pdf_buf_size as u32 {
                            self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                        } else {
                            across(self.pdf_flush());
                        }
                    }
                    j = 0;
                    while j < l {
                        let old_3 = row;
                        row = old_3.at(1);
                        let old_4 = self.pdf_output.pdf_ptr;
                        self.pdf_output.pdf_ptr = old_4 + 1;
                        let index_2 = old_4;
                        self.pdf_buffer()[index_2 as usize] = self.external.c.memory.get(old_3);
                        j += 1;
                    }
                    k -= l;
                }
                if !self.external.c.memory.get(rows.at(i)).is_null() {
                    self.external.c.memory.free(self.external.c.memory.get(rows.at(i)).cast::<Void>());
                }
                self.external.c.memory.set(rows.at(i), Ptr::null());
                i += 1;
            }
            if !rows.is_null() {
                self.external.c.memory.free(rows.cast::<Void>());
            }
            rows = Ptr::null();
        }
        across(self.pdf_end_stream());
    }

    fn write_png_rgb_alpha(&mut self, img: i32) {
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut l: i32 = 0;
        let mut row: Ptr<u8> = Ptr::null();
        let mut r: Ptr<u8> = Ptr::null();
        let mut rows: Ptr<Ptr<u8>> = Ptr::null();
        let mut smask_objnum: i32 = 0;
        let mut smask: Ptr<u8> = Ptr::null();
        let mut smask_ptr: i32 = 0;
        let mut smask_size: i32 = 0;
        let mut bitdepth: i32 = 0;
        if self.external.c.memory.get(self.external.c.image_array.at(img).colorspace_ref()) != 0 {
            self.pdf_printf(c!(b"%i 0 R\n"), &[self.external.c.memory.get(self.external.c.image_array.at(img).colorspace_ref()).into()]);
        } else {
            self.pdf_puts(c!(b"/DeviceRGB\n"));
        }
        across(self.pdf_create_obj(0, 0));
        smask_objnum = self.pdf_objects.obj_ptr;
        self.pdf_printf(c!(b"/SMask %i 0 R\n"), &[smask_objnum.into()]);
        smask_size = (self.png_get_rowbytes(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) / 4).wrapping_mul(self.png_get_image_height(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as u64) as i32;
        smask = self.external.c.memory.xmalloc((smask_size as u64).wrapping_mul(1)).cast::<u8>();
        across(self.pdf_begin_stream());
        if self.png_get_interlace_type(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32 == 0 {
            let value = self.png_get_rowbytes(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())).wrapping_mul(1);
            row = self.external.c.memory.xmalloc(value).cast::<u8>();
            if self.png_get_bit_depth(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32 == 16 && i32::from(self.pdf_output.fixed_image_hicolor) != 0 {
                i = 0;
                while i < self.png_get_image_height(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32 {
                    self.png_read_row(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), row, Ptr::null());
                    r = row;
                    k = self.png_get_rowbytes(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32;
                    while k > 0 {
                        l = if k > self.pdf_output.pdf_buf_size { self.pdf_output.pdf_buf_size } else { k };
                        if (l + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                            if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                                across(self.pdf_output.pdf_os_get_os_buf(l));
                            } else if l as u32 > self.pdf_output.pdf_buf_size as u32 {
                                self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                            } else {
                                across(self.pdf_flush());
                            }
                        }
                        j = 0;
                        while j < l {
                            if !(j % 8 == 6 || j % 8 == 7) {
                                let old = r;
                                r = old.at(1);
                                let old_2 = self.pdf_output.pdf_ptr;
                                self.pdf_output.pdf_ptr = old_2 + 1;
                                let index = old_2;
                                self.pdf_buffer()[index as usize] = self.external.c.memory.get(old);
                            } else {
                                let old_3 = r;
                                r = old_3.at(1);
                                let old_4 = smask_ptr;
                                smask_ptr += 1;
                                self.external.c.memory.set(smask.at(old_4), self.external.c.memory.get(old_3));
                            }
                            j += 1;
                        }
                        k -= l;
                    }
                    i += 1;
                }
            } else {
                i = 0;
                while i < self.png_get_image_height(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32 {
                    self.png_read_row(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), row, Ptr::null());
                    r = row;
                    k = self.png_get_rowbytes(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32;
                    while k > 0 {
                        l = if k > self.pdf_output.pdf_buf_size { self.pdf_output.pdf_buf_size } else { k };
                        if (l + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                            if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                                across(self.pdf_output.pdf_os_get_os_buf(l));
                            } else if l as u32 > self.pdf_output.pdf_buf_size as u32 {
                                self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                            } else {
                                across(self.pdf_flush());
                            }
                        }
                        j = 0;
                        while j < l {
                            if j % 4 != 3 {
                                let old_5 = r;
                                r = old_5.at(1);
                                let old_6 = self.pdf_output.pdf_ptr;
                                self.pdf_output.pdf_ptr = old_6 + 1;
                                let index_2 = old_6;
                                self.pdf_buffer()[index_2 as usize] = self.external.c.memory.get(old_5);
                            } else {
                                let old_7 = r;
                                r = old_7.at(1);
                                let old_8 = smask_ptr;
                                smask_ptr += 1;
                                self.external.c.memory.set(smask.at(old_8), self.external.c.memory.get(old_7));
                            }
                            j += 1;
                        }
                        k -= l;
                    }
                    i += 1;
                }
            }
            if !row.is_null() {
                self.external.c.memory.free(row.cast::<Void>());
            }
            row = Ptr::null();
        } else {
            if (self.png_get_image_height(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as u64).wrapping_mul(self.png_get_rowbytes(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr()))) >= 10240000 {
                self.pdftex_warn(c!(b"large interlaced PNG might cause out of memory (use non-interlaced PNG to fix this)"), &[]);
            }
            let value_2 = (self.png_get_image_height(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as u64).wrapping_mul(8);
            rows = self.external.c.memory.xmalloc(value_2).cast::<Ptr<u8>>();
            i = 0;
            while (i as u32) < self.png_get_image_height(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) {
                let value_3 = self.png_get_rowbytes(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())).wrapping_mul(1);
                let value_4 = self.external.c.memory.xmalloc(value_3).cast::<u8>();
                self.external.c.memory.set(rows.at(i), value_4);
                i += 1;
            }
            self.png_read_image(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), rows);
            if self.png_get_bit_depth(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32 == 16 && i32::from(self.pdf_output.fixed_image_hicolor) != 0 {
                i = 0;
                while i < self.png_get_image_height(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32 {
                    row = self.external.c.memory.get(rows.at(i));
                    k = self.png_get_rowbytes(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32;
                    while k > 0 {
                        l = if k > self.pdf_output.pdf_buf_size { self.pdf_output.pdf_buf_size } else { k };
                        if (l + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                            if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                                across(self.pdf_output.pdf_os_get_os_buf(l));
                            } else if l as u32 > self.pdf_output.pdf_buf_size as u32 {
                                self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                            } else {
                                across(self.pdf_flush());
                            }
                        }
                        j = 0;
                        while j < l {
                            if !(j % 8 == 6 || j % 8 == 7) {
                                let old_9 = row;
                                row = old_9.at(1);
                                let old_10 = self.pdf_output.pdf_ptr;
                                self.pdf_output.pdf_ptr = old_10 + 1;
                                let index_3 = old_10;
                                self.pdf_buffer()[index_3 as usize] = self.external.c.memory.get(old_9);
                            } else {
                                let old_11 = row;
                                row = old_11.at(1);
                                let old_12 = smask_ptr;
                                smask_ptr += 1;
                                self.external.c.memory.set(smask.at(old_12), self.external.c.memory.get(old_11));
                            }
                            j += 1;
                        }
                        k -= l;
                    }
                    if !self.external.c.memory.get(rows.at(i)).is_null() {
                        self.external.c.memory.free(self.external.c.memory.get(rows.at(i)).cast::<Void>());
                    }
                    self.external.c.memory.set(rows.at(i), Ptr::null());
                    i += 1;
                }
            } else {
                i = 0;
                while i < self.png_get_image_height(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32 {
                    row = self.external.c.memory.get(rows.at(i));
                    k = self.png_get_rowbytes(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32;
                    while k > 0 {
                        l = if k > self.pdf_output.pdf_buf_size { self.pdf_output.pdf_buf_size } else { k };
                        if (l + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                            if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                                across(self.pdf_output.pdf_os_get_os_buf(l));
                            } else if l as u32 > self.pdf_output.pdf_buf_size as u32 {
                                self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                            } else {
                                across(self.pdf_flush());
                            }
                        }
                        j = 0;
                        while j < l {
                            if j % 4 != 3 {
                                let old_13 = row;
                                row = old_13.at(1);
                                let old_14 = self.pdf_output.pdf_ptr;
                                self.pdf_output.pdf_ptr = old_14 + 1;
                                let index_4 = old_14;
                                self.pdf_buffer()[index_4 as usize] = self.external.c.memory.get(old_13);
                            } else {
                                let old_15 = row;
                                row = old_15.at(1);
                                let old_16 = smask_ptr;
                                smask_ptr += 1;
                                self.external.c.memory.set(smask.at(old_16), self.external.c.memory.get(old_15));
                            }
                            j += 1;
                        }
                        k -= l;
                    }
                    if !self.external.c.memory.get(rows.at(i)).is_null() {
                        self.external.c.memory.free(self.external.c.memory.get(rows.at(i)).cast::<Void>());
                    }
                    self.external.c.memory.set(rows.at(i), Ptr::null());
                    i += 1;
                }
            }
            if !rows.is_null() {
                self.external.c.memory.free(rows.cast::<Void>());
            }
            rows = Ptr::null();
        }
        across(self.pdf_end_stream());
        across(self.pdf_flush());
        if smask_objnum > 0 {
            bitdepth = self.png_get_bit_depth(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32;
            across(self.pdf_begin_dict(smask_objnum, 0));
            self.pdf_puts(c!(b"/Type /XObject\n/Subtype /Image\n"));
            let value_5 = self.png_get_image_width(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32;
            let value_6 = self.png_get_image_height(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32;
            self.pdf_printf(c!(b"/Width %i\n/Height %i\n/BitsPerComponent %i\n"), &[value_5.into(), value_6.into(), (if bitdepth == 16 { 8 } else { bitdepth }).into()]);
            self.pdf_puts(c!(b"/ColorSpace /DeviceGray\n"));
            across(self.pdf_begin_stream());
            i = 0;
            while i < smask_size {
                if i % 8 == 0 {
                    if (8 + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                        if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                            across(self.pdf_output.pdf_os_get_os_buf(8));
                        } else if 8 > self.pdf_output.pdf_buf_size as u32 {
                            self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                        } else {
                            across(self.pdf_flush());
                        }
                    }
                }
                let old_17 = self.pdf_output.pdf_ptr;
                self.pdf_output.pdf_ptr = old_17 + 1;
                let index_5 = old_17;
                self.pdf_buffer()[index_5 as usize] = self.external.c.memory.get(smask.at(i));
                if bitdepth == 16 {
                    i += 1;
                }
                i += 1;
            }
            if !smask.is_null() {
                self.external.c.memory.free(smask.cast::<Void>());
            }
            smask = Ptr::null();
            across(self.pdf_end_stream());
        }
    }

    fn spng_getint(&mut self, fp: Ptr<IoFile>) -> i32 {
        let frame = self.external.c.memory.enter();
        let buf = self.external.c.memory.local::<u8>(4);
        if self.external.c.memory.fread(buf.cast::<Void>(), 1, 4, fp) != 4 {
            self.pdftex_fail(c!(b"writepng: reading chunk type failed"), &[]);
        }
        let result = ((((((self.external.c.memory.get(buf) as i32) << 8) + self.external.c.memory.get(buf.at(1)) as i32) << 8) + self.external.c.memory.get(buf.at(2)) as i32) << 8) + self.external.c.memory.get(buf.at(3)) as i32;
        self.external.c.memory.leave(frame);
        result
    }

    fn copy_png(&mut self, img: i32) {
        let fp: Ptr<IoFile> = self.png_get_io_ptr(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr())).cast::<IoFile>();
        let mut i: i32 = 0;
        let mut len: i32 = 0;
        let mut type_: i32 = 0;
        let mut streamlength: i32 = 0;
        let mut endflag: i32 = 0;
        let mut idat: i32 = 0;
        if self.external.c.memory.fseek(fp, 8, 0) != 0 {
            self.pdftex_fail(c!(b"writepng: fseek in PNG file failed"), &[]);
        }
        loop {
            len = self.spng_getint(fp);
            type_ = self.spng_getint(fp);
            'select: {
                let entry = match type_ {
                    1229278788 => 0,
                    1229209940 => 1,
                    _ => 2,
                };
                if entry <= 0 {
                    endflag = 1;
                    break 'select;
                }
                if entry <= 1 {
                    streamlength += len;
                }
                if entry <= 2 {
                    if self.external.c.memory.fseek(fp, (len + 4) as i64, 1) != 0 {
                        self.pdftex_fail(c!(b"writepng: fseek in PNG file failed"), &[]);
                    }
                }
            }
            if endflag != 0 {
                break;
            }
        }
        let value = if self.png_get_color_type(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32 == 2 { 3 } else { 1 };
        let value_2 = self.png_get_image_width(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32;
        let value_3 = self.png_get_bit_depth(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32;
        self.pdf_printf(c!(b"/Length %d\n/Filter/FlateDecode\n/DecodeParms<</Colors %d/Columns %d/BitsPerComponent %i/Predictor 10>>\n>>\nstream\n"), &[streamlength.into(), value.into(), value_2.into(), value_3.into()]);
        endflag = 0;
        if self.external.c.memory.fseek(fp, 8, 0) != 0 {
            self.pdftex_fail(c!(b"writepng: fseek in PNG file failed"), &[]);
        }
        loop {
            len = self.spng_getint(fp);
            type_ = self.spng_getint(fp);
            match type_ {
                1229209940 => {
                    if idat == 2 {
                        self.pdftex_fail(c!(b"writepng: IDAT chunk sequence broken"), &[]);
                    }
                    idat = 1;
                    while len > 0 {
                        i = if len > self.pdf_output.pdf_buf_size { self.pdf_output.pdf_buf_size } else { len };
                        if (i + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                            if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                                across(self.pdf_output.pdf_os_get_os_buf(i));
                            } else if i as u32 > self.pdf_output.pdf_buf_size as u32 {
                                self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                            } else {
                                across(self.pdf_flush());
                            }
                        }
                        let array = std::mem::take(self.pdf_buffer());
                        let lent: Ptr<u8> = self.external.c.memory.borrow(array);
                        let value_4 = self.external.c.memory.fread(lent.at(self.pdf_output.pdf_ptr).cast::<Void>(), 1, i as u64, fp);
                        *self.pdf_buffer() = self.external.c.memory.give_back(lent);
                        self.pdf_output.pdf_ptr = self.pdf_output.pdf_ptr + i;
                        len -= i;
                    }
                    if self.external.c.memory.fseek(fp, 4, 1) != 0 {
                        self.pdftex_fail(c!(b"writepng: fseek in PNG file failed"), &[]);
                    }
                }
                1229278788 => {
                    across(self.pdf_end_stream());
                    endflag = 1;
                }
                _ => {
                    if idat == 1 {
                        idat = 2;
                    }
                    if self.external.c.memory.fseek(fp, (len + 4) as i64, 1) != 0 {
                        self.pdftex_fail(c!(b"writepng: fseek in PNG file failed"), &[]);
                    }
                }
            }
            if endflag != 0 {
                break;
            }
        }
    }

    fn write_additional_png_objects(&mut self) {
        if self.external.c.last_png_needs_page_group != 0 {
            if self.external.c.transparent_page_group_was_written == 0 && self.external.c.transparent_page_group > 0 {
                self.external.c.transparent_page_group_was_written = 1;
                across(self.pdf_begin_obj(self.external.c.transparent_page_group, 2));
                if self.equivalents.get_pdf_compress_level() == 0 {
                    self.pdf_puts(c!(b"%PTEX Group needed for transparent pngs\n"));
                }
                self.pdf_puts(c!(b"<</Type/Group /S/Transparency /CS/DeviceRGB /I true>>\n"));
                across(self.pdf_end_obj());
            }
        }
    }

    pub(crate) fn write_png(&mut self, img: i32) {
        let frame = self.external.c.memory.enter();
        let gamma = self.external.c.memory.local::<f64>(1);
        let int_file_gamma = self.external.c.memory.local::<i32>(1);
        let palette = self.external.c.memory.local::<Ptr<PngColorStruct>>(1);
        let num_palette = self.external.c.memory.local::<i32>(1);
        let mut png_copy: i32 = 1;
        self.external.c.memory.set(gamma, 0.0);
        self.external.c.memory.set(int_file_gamma, 0);
        let mut i: i32 = 0;
        let mut palette_objnum: i32 = 0;
        self.external.c.last_png_needs_page_group = 0;
        self.png_get_PLTE(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr()), palette, num_palette);
        if self.pdf_output.fixed_pdf_major_version == 1 && self.pdf_output.fixed_pdf_minor_version < 5 {
            self.pdf_output.fixed_image_hicolor = false;
        }
        self.pdf_puts(c!(b"/Type /XObject\n/Subtype /Image\n"));
        if self.png_get_valid(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr()), 16) != 0 {
            self.png_set_tRNS_to_alpha(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()));
            png_copy = 0;
        }
        if self.pdf_output.fixed_pdf_major_version == 1 && self.pdf_output.fixed_pdf_minor_version < 4 && self.png_get_color_type(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32 | 4 != 0 {
            self.png_set_strip_alpha(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()));
            png_copy = 0;
        }
        if self.pdf_output.fixed_pdf_major_version == 1 && self.pdf_output.fixed_pdf_minor_version < 5 {
            self.pdf_output.fixed_image_hicolor = false;
        }
        if self.png_get_bit_depth(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32 == 16 && i32::from(self.pdf_output.fixed_image_hicolor) == 0 {
            self.png_set_strip_16(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()));
            png_copy = 0;
        }
        if self.png_get_valid(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr()), 1) != 0 {
            self.png_get_gAMA(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr()), gamma);
            self.png_get_gAMA_fixed(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr()), int_file_gamma);
        }
        if self.pdf_output.fixed_image_apply_gamma != 0 {
            if self.png_get_valid(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr()), 1) != 0 {
                self.png_set_gamma(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.pdf_output.fixed_gamma as f64 / 1000.0, self.external.c.memory.get(gamma));
            } else {
                self.png_set_gamma(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.pdf_output.fixed_gamma as f64 / 1000.0, 1000.0 / self.pdf_output.fixed_image_gamma as f64);
            }
            png_copy = 0;
        }
        self.png_set_interlace_handling(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()));
        self.png_read_update_info(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr()));
        let value = self.png_get_image_width(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32;
        let value_2 = self.png_get_image_height(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32;
        let value_3 = self.png_get_bit_depth(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32;
        self.pdf_printf(c!(b"/Width %i\n/Height %i\n/BitsPerComponent %i\n"), &[value.into(), value_2.into(), value_3.into()]);
        self.pdf_puts(c!(b"/ColorSpace "));
        if png_copy != 0 && (self.pdf_output.fixed_pdf_major_version > 1 || self.pdf_output.fixed_pdf_minor_version > 1) && self.png_get_interlace_type(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32 == 0 && (self.png_get_color_type(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32 == 0 || self.png_get_color_type(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32 == 2) && self.pdf_output.fixed_image_apply_gamma == 0 && (self.png_get_valid(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr()), 1) == 0 || self.external.c.memory.get(int_file_gamma) == 100000) && self.png_get_valid(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr()), 14454) == 0 {
            if self.external.c.memory.get(self.external.c.image_array.at(img).colorspace_ref()) != 0 {
                self.pdf_printf(c!(b"%i 0 R\n"), &[self.external.c.memory.get(self.external.c.image_array.at(img).colorspace_ref()).into()]);
            } else {
                match self.png_get_color_type(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32 {
                    3 => {
                        across(self.pdf_create_obj(0, 0));
                        palette_objnum = self.pdf_objects.obj_ptr;
                        self.pdf_printf(c!(b"[/Indexed /DeviceRGB %i %i 0 R]\n"), &[(self.external.c.memory.get(num_palette) - 1).into(), palette_objnum.into()]);
                    }
                    0 => {
                        self.pdf_puts(c!(b"/DeviceGray\n"));
                    }
                    _ => {
                        self.pdf_puts(c!(b"/DeviceRGB\n"));
                    }
                }
            }
            self.tex_printf(c!(b" (PNG copy)"), &[]);
            self.copy_png(img);
            if palette_objnum > 0 {
                across(self.pdf_begin_dict(palette_objnum, 0));
                across(self.pdf_begin_stream());
                i = 0;
                while i < self.external.c.memory.get(num_palette) {
                    if (3 + self.pdf_output.pdf_ptr) as u32 > self.pdf_output.pdf_buf_size as u32 {
                        if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                            across(self.pdf_output.pdf_os_get_os_buf(3));
                        } else if 3 > self.pdf_output.pdf_buf_size as u32 {
                            self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
                        } else {
                            across(self.pdf_flush());
                        }
                    }
                    let old = self.pdf_output.pdf_ptr;
                    self.pdf_output.pdf_ptr = old + 1;
                    let index = old;
                    self.pdf_buffer()[index as usize] = self.external.c.memory.get(self.external.c.memory.get(palette).at(i).red());
                    let old_2 = self.pdf_output.pdf_ptr;
                    self.pdf_output.pdf_ptr = old_2 + 1;
                    let index_2 = old_2;
                    self.pdf_buffer()[index_2 as usize] = self.external.c.memory.get(self.external.c.memory.get(palette).at(i).green());
                    let old_3 = self.pdf_output.pdf_ptr;
                    self.pdf_output.pdf_ptr = old_3 + 1;
                    let index_3 = old_3;
                    self.pdf_buffer()[index_3 as usize] = self.external.c.memory.get(self.external.c.memory.get(palette).at(i).blue());
                    i += 1;
                }
                across(self.pdf_end_stream());
            }
        } else {
            match self.png_get_color_type(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32 {
                3 => {
                    self.write_png_palette(img);
                }
                0 => {
                    self.write_png_gray(img);
                }
                4 => {
                    if self.pdf_output.fixed_pdf_minor_version >= 4 || self.pdf_output.fixed_pdf_major_version > 1 {
                        self.write_png_gray_alpha(img);
                        self.external.c.last_png_needs_page_group = 1;
                    } else {
                        self.write_png_gray(img);
                    }
                }
                2 => {
                    self.write_png_rgb(img);
                }
                6 => {
                    if self.pdf_output.fixed_pdf_minor_version >= 4 || self.pdf_output.fixed_pdf_major_version > 1 {
                        self.write_png_rgb_alpha(img);
                        self.external.c.last_png_needs_page_group = 1;
                    } else {
                        self.write_png_rgb(img);
                    }
                }
                _ => {
                    let value_4 = self.png_get_color_type(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32;
                    self.pdftex_fail(c!(b"unsupported type of color_type <%i>"), &[value_4.into()]);
                }
            }
        }
        across(self.pdf_flush());
        self.write_additional_png_objects();
        self.external.c.memory.leave(frame);
    }
}
