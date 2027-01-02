//! From `writejpg`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;
use pascal_rt::across;

impl Tex {
    fn writejpg_read2bytes(&mut self, f: Ptr<IoFile>) -> u32 {
        let c: i32 = self.xgetc(f);
        ((c << 8) + self.xgetc(f)) as u32
    }

    fn get_unsigned_byte(&mut self, file: Ptr<IoFile>) -> u8 {
        let mut ch: i32 = 0;
        ch = self.external.c.memory.fgetc(file);
        ch as u8
    }

    fn get_unsigned_pair(&mut self, file: Ptr<IoFile>) -> u16 {
        let mut pair: u16 = self.get_unsigned_byte(file) as u16;
        pair = ((pair as i32) << 8 | self.get_unsigned_byte(file) as i32) as u16;
        pair
    }

    fn read_exif_bytes(&mut self, p: Ptr<Ptr<u8>>, n: i32, b: i32) -> u32 {
        let mut rval: u32 = 0;
        let mut pp: Ptr<u8> = self.external.c.memory.get(p);
        if b != 0 {
            'select: {
                let entry = match n {
                    4 => 0,
                    2 => 1,
                    _ => 2,
                };
                if entry <= 0 {
                    let old = pp;
                    pp = old.at(1);
                    rval = rval.wrapping_add(self.external.c.memory.get(old) as u32);
                    rval <<= 8;
                    let old_2 = pp;
                    pp = old_2.at(1);
                    rval = rval.wrapping_add(self.external.c.memory.get(old_2) as u32);
                    rval <<= 8;
                }
                if entry <= 1 {
                    let old_3 = pp;
                    pp = old_3.at(1);
                    rval = rval.wrapping_add(self.external.c.memory.get(old_3) as u32);
                    rval <<= 8;
                    rval = rval.wrapping_add(self.external.c.memory.get(pp) as u32);
                    break 'select;
                }
            }
        } else {
            pp = pp.at(n);
            'select_2: {
                let entry_2 = match n {
                    4 => 0,
                    2 => 1,
                    _ => 2,
                };
                if entry_2 <= 0 {
                    pp = pp.at(-1);
                    rval = rval.wrapping_add(self.external.c.memory.get(pp) as u32);
                    rval <<= 8;
                    pp = pp.at(-1);
                    rval = rval.wrapping_add(self.external.c.memory.get(pp) as u32);
                    rval <<= 8;
                }
                if entry_2 <= 1 {
                    pp = pp.at(-1);
                    rval = rval.wrapping_add(self.external.c.memory.get(pp) as u32);
                    rval <<= 8;
                    pp = pp.at(-1);
                    rval = rval.wrapping_add(self.external.c.memory.get(pp) as u32);
                    break 'select_2;
                }
            }
        }
        self.external.c.memory.set(p, self.external.c.memory.get(p).at(n));
        rval
    }

    fn read_APP1_Exif(&mut self, fp: Ptr<IoFile>, length: u16, xx: Ptr<i32>, yy: Ptr<i32>) {
        let frame = self.external.c.memory.enter();
        let p = self.external.c.memory.local::<Ptr<u8>>(1);
        let rp = self.external.c.memory.local::<Ptr<u8>>(1);
        let mut buffer: Ptr<u8> = Ptr::null();
        let mut tiff_header: Ptr<u8> = Ptr::null();
        let mut bigendian: i8 = 0;
        let mut i: i32 = 0;
        let mut num_fields: i32 = 0;
        let mut tag: i32 = 0;
        let mut type_: i32 = 0;
        let mut value: i32 = 0;
        let mut num: i32 = 0;
        let mut den: i32 = 0;
        let mut xres: f64 = 0.0;
        let mut yres: f64 = 0.0;
        let mut res_unit: f64 = 0.0;
        buffer = self.external.c.memory.xmalloc((length as u64).wrapping_mul(1)).cast::<u8>();
        value = 0;
        num = 0;
        den = 0;
        xres = 72.0;
        yres = 72.0;
        res_unit = 1.0;
        self.external.c.memory.fread(buffer.cast::<Void>(), length as u64, 1, fp);
        self.external.c.memory.set(p, buffer);
        while self.external.c.memory.get(p) < buffer.at(length as i32) && self.external.c.memory.get(self.external.c.memory.get(p)) as i32 == 0 {
            self.external.c.memory.set(p, self.external.c.memory.get(p).at(1));
        }
        tiff_header = self.external.c.memory.get(p);
        'err: {
            if self.external.c.memory.get(self.external.c.memory.get(p)) as i32 == b'M' as i32 && self.external.c.memory.get(self.external.c.memory.get(p).at(1)) as i32 == b'M' as i32 {
                bigendian = 1;
            } else if self.external.c.memory.get(self.external.c.memory.get(p)) as i32 == b'I' as i32 && self.external.c.memory.get(self.external.c.memory.get(p).at(1)) as i32 == b'I' as i32 {
                bigendian = 0;
            } else {
                break 'err;
            }
            self.external.c.memory.set(p, self.external.c.memory.get(p).at(2));
            i = self.read_exif_bytes(p, 2, bigendian as i32) as i32;
            if i != 42 {
                break 'err;
            }
            i = self.read_exif_bytes(p, 4, bigendian as i32) as i32;
            self.external.c.memory.set(p, tiff_header.at(i));
            num_fields = self.read_exif_bytes(p, 2, bigendian as i32) as i32;
            while {
                let old = num_fields;
                num_fields -= 1;
                old > 0
            } {
                tag = self.read_exif_bytes(p, 2, bigendian as i32) as i32;
                type_ = self.read_exif_bytes(p, 2, bigendian as i32) as i32;
                self.read_exif_bytes(p, 4, bigendian as i32);
                match type_ {
                    1 => {
                        let old_2 = self.external.c.memory.get(p);
                        self.external.c.memory.set(p, old_2.at(1));
                        value = self.external.c.memory.get(old_2) as i32;
                        self.external.c.memory.set(p, self.external.c.memory.get(p).at(3));
                    }
                    3 => {
                        value = self.read_exif_bytes(p, 2, bigendian as i32) as i32;
                        self.external.c.memory.set(p, self.external.c.memory.get(p).at(2));
                    }
                    4 | 9 => {
                        value = self.read_exif_bytes(p, 4, bigendian as i32) as i32;
                    }
                    5 | 10 => {
                        value = self.read_exif_bytes(p, 4, bigendian as i32) as i32;
                        self.external.c.memory.set(rp, tiff_header.at(value));
                        num = self.read_exif_bytes(rp, 4, bigendian as i32) as i32;
                        den = self.read_exif_bytes(rp, 4, bigendian as i32) as i32;
                    }
                    7 => {
                        let old_3 = self.external.c.memory.get(p);
                        self.external.c.memory.set(p, old_3.at(1));
                        value = self.external.c.memory.get(old_3) as i32;
                        self.external.c.memory.set(p, self.external.c.memory.get(p).at(3));
                    }
                    _ => {
                        self.external.c.memory.set(p, self.external.c.memory.get(p).at(4));
                    }
                }
                match tag {
                    282 => {
                        if den != 0 {
                            xres = (num / den) as f64;
                        }
                    }
                    283 => {
                        if den != 0 {
                            yres = (num / den) as f64;
                        }
                    }
                    296 => {
                        match value {
                            2 => {
                                res_unit = 1.0;
                            }
                            3 => {
                                res_unit = 2.54;
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
            self.external.c.memory.set(xx, (xres * res_unit) as i32);
            self.external.c.memory.set(yy, (yres * res_unit) as i32);
        }
        self.external.c.memory.free(buffer.cast::<Void>());
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn read_jpg_info(&mut self, img: i32) {
        let frame = self.external.c.memory.enter();
        let jpg_id = self.external.c.memory.local::<u8>(5);
        let xxres = self.external.c.memory.local::<i32>(1);
        let yyres = self.external.c.memory.local::<i32>(1);
        let app_sig = self.external.c.memory.local::<i8>(32);
        let mut i: i32 = 0;
        let mut units: i32 = 0;
        let mut appmk: u16 = 0;
        let mut length: u16 = 0;
        self.external.c.memory.strncpy(jpg_id.cast(), c!(b"JFIF"), 5);
        self.external.c.memory.set(self.external.c.image_array.at(img).y_res(), 0);
        self.external.c.memory.set(self.external.c.image_array.at(img).x_res(), 0);
        let value = self.external.c.memory.xfopen(self.external.c.memory.get(self.external.c.image_array.at(img).image_name()), c!(b"rb"));
        self.external.c.memory.set(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).file(), value);
        self.external.c.memory.xfseek(self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).file()), 0, 2, self.external.c.cur_file_name);
        let value_2 = self.external.c.memory.xftell(self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).file()), self.external.c.cur_file_name) as u64;
        self.external.c.memory.set(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).length(), value_2);
        self.external.c.memory.xfseek(self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).file()), 0, 0, self.external.c.cur_file_name);
        if self.writejpg_read2bytes(self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).file())) != 65496 {
            self.pdftex_fail(c!(b"reading JPEG image failed (no JPEG header found)"), &[]);
        }
        appmk = self.writejpg_read2bytes(self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).file())) as u16;
        if appmk as i32 == 65504 {
            self.writejpg_read2bytes(self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).file()));
            i = 0;
            'repeat: while i < 5 {
                if self.xgetc(self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).file())) != self.external.c.memory.get(jpg_id.at(i)) as i32 {
                    break 'repeat;
                }
                i += 1;
            }
            if i == 5 {
                self.writejpg_read2bytes(self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).file()));
                units = self.xgetc(self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).file()));
                let value_3 = self.writejpg_read2bytes(self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).file())) as i32;
                self.external.c.memory.set(self.external.c.image_array.at(img).x_res(), value_3);
                let value_4 = self.writejpg_read2bytes(self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).file())) as i32;
                self.external.c.memory.set(self.external.c.image_array.at(img).y_res(), value_4);
                match units {
                    1 => {

                    }
                    2 => {
                        let place = self.external.c.image_array.at(img).x_res();
                        self.external.c.memory.set(place, (self.external.c.memory.get(place) as f64 * 2.54) as i32);
                        let place_2 = self.external.c.image_array.at(img).y_res();
                        self.external.c.memory.set(place_2, (self.external.c.memory.get(place_2) as f64 * 2.54) as i32);
                    }
                    _ => {
                        self.external.c.memory.set(self.external.c.image_array.at(img).y_res(), 0);
                        self.external.c.memory.set(self.external.c.image_array.at(img).x_res(), 0);
                    }
                }
            }
            if self.external.c.memory.get(self.external.c.image_array.at(img).x_res()) == 0 && self.external.c.memory.get(self.external.c.image_array.at(img).y_res()) != 0 {
                self.external.c.memory.set(self.external.c.image_array.at(img).x_res(), self.external.c.memory.get(self.external.c.image_array.at(img).y_res()));
            }
            if self.external.c.memory.get(self.external.c.image_array.at(img).y_res()) == 0 && self.external.c.memory.get(self.external.c.image_array.at(img).x_res()) != 0 {
                self.external.c.memory.set(self.external.c.image_array.at(img).y_res(), self.external.c.memory.get(self.external.c.image_array.at(img).x_res()));
            }
        } else if appmk as i32 == 65505 {
            let fp: Ptr<IoFile> = self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).file());
            self.external.c.memory.set(xxres, 0);
            self.external.c.memory.set(yyres, 0);
            length = (self.get_unsigned_pair(fp) as i32 - 2) as u16;
            if length as i32 > 5 {
                if self.external.c.memory.fread(app_sig.cast::<Void>(), 1, 5, fp) != 5 {
                    self.external.c.memory.leave(frame);
                    return;
                }
                length = (length as i32 - 5) as u16;
                if self.external.c.memory.bcmp(app_sig.cast::<Void>(), c!(b"Exif\0").cast::<Void>(), 5) == 0 {
                    self.read_APP1_Exif(fp, length, xxres, yyres);
                }
            }
            self.external.c.memory.set(self.external.c.image_array.at(img).x_res(), self.external.c.memory.get(xxres));
            self.external.c.memory.set(self.external.c.image_array.at(img).y_res(), self.external.c.memory.get(yyres));
        }
        self.external.c.memory.xfseek(self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).file()), 0, 0, self.external.c.cur_file_name);
        loop {
            if self.external.c.memory.feof(self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).file())) != 0 {
                self.pdftex_fail(c!(b"reading JPEG image failed (premature file end)"), &[]);
            }
            if self.external.c.memory.fgetc(self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).file())) != 255 {
                self.pdftex_fail(c!(b"reading JPEG image failed (no marker found)"), &[]);
            }
            'select: {
                let entry = match self.xgetc(self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).file())) {
                    197 | 198 | 199 | 201 | 202 | 203 | 205 | 206 | 207 => 0,
                    194 => 1,
                    192 | 193 | 195 => 2,
                    216 | 217 | 1 | 208 | 209 | 210 | 211 | 212 | 213 | 214 | 215 => 3,
                    _ => 4,
                };
                if entry <= 0 {
                    self.pdftex_fail(c!(b"unsupported type of compression"), &[]);
                }
                if entry <= 1 {
                    if self.pdf_output.fixed_pdf_minor_version <= 2 {
                        self.pdftex_fail(c!(b"cannot use progressive DCT with PDF-1.2"), &[]);
                    }
                }
                if entry <= 2 {
                    self.writejpg_read2bytes(self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).file()));
                    let value_5 = self.xgetc(self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).file())) as u8;
                    self.external.c.memory.set(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).bits_per_component(), value_5);
                    let value_6 = self.writejpg_read2bytes(self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).file())) as i32;
                    self.external.c.memory.set(self.external.c.image_array.at(img).height(), value_6);
                    let value_7 = self.writejpg_read2bytes(self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).file())) as i32;
                    self.external.c.memory.set(self.external.c.image_array.at(img).width(), value_7);
                    let value_8 = self.xgetc(self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).file()));
                    self.external.c.memory.set(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).color_space(), value_8);
                    self.external.c.memory.xfseek(self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).file()), 0, 0, self.external.c.cur_file_name);
                    match self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).color_space()) {
                        1 => {
                            self.external.c.memory.set(self.external.c.image_array.at(img).color_type(), 1);
                        }
                        3 => {
                            self.external.c.memory.set(self.external.c.image_array.at(img).color_type(), 2);
                        }
                        4 => {
                            self.external.c.memory.set(self.external.c.image_array.at(img).color_type(), 2);
                        }
                        _ => {
                            self.pdftex_fail(c!(b"Unsupported color space %i"), &[self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).color_space()).into()]);
                        }
                    }
                    self.external.c.memory.leave(frame);
                    return;
                }
                if entry <= 3 {
                    break 'select;
                }
                if entry <= 4 {
                    let value_9 = self.writejpg_read2bytes(self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).file())).wrapping_sub(2) as i64;
                    self.external.c.memory.xfseek(self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).file()), value_9, 1, self.external.c.cur_file_name);
                    break 'select;
                }
            }
        }
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn write_jpg(&mut self, img: i32) {
        let mut l: u64 = 0;
        let mut f: Ptr<IoFile> = Ptr::null();
        self.pdf_puts(c!(b"/Type /XObject\n/Subtype /Image\n"));
        self.pdf_printf(c!(b"/Width %i\n/Height %i\n/BitsPerComponent %i\n/Length %i\n"), &[self.external.c.memory.get(self.external.c.image_array.at(img).width()).into(), self.external.c.memory.get(self.external.c.image_array.at(img).height()).into(), (self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).bits_per_component()) as i32).into(), (self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).length()) as i32).into()]);
        self.pdf_puts(c!(b"/ColorSpace "));
        if self.external.c.memory.get(self.external.c.image_array.at(img).colorspace_ref()) != 0 {
            self.pdf_printf(c!(b"%i 0 R\n"), &[self.external.c.memory.get(self.external.c.image_array.at(img).colorspace_ref()).into()]);
        } else {
            match self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).color_space()) {
                1 => {
                    self.pdf_puts(c!(b"/DeviceGray\n"));
                }
                3 => {
                    self.pdf_puts(c!(b"/DeviceRGB\n"));
                }
                4 => {
                    self.pdf_puts(c!(b"/DeviceCMYK\n/Decode [1 0 1 0 1 0 1 0]\n"));
                }
                _ => {
                    self.pdftex_fail(c!(b"Unsupported color space %i"), &[self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).color_space()).into()]);
                }
            }
        }
        self.pdf_puts(c!(b"/Filter /DCTDecode\n>>\nstream\n"));
        l = self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).length());
        f = self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).file());
        while l > 0 {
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
                self.pdf_buffer()[index as usize] = self.xgetc(f) as u8;
            }
            l = l.wrapping_sub(1);
        }
        across(self.pdf_end_stream());
    }
}
