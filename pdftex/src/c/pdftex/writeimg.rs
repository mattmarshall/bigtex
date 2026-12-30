//! From `writeimg`.

use crate::Tex;
use crate::c::pdftex_externals::{FMT_FILE, INI_VERSION};
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    fn new_image_entry(&mut self) -> i32 {
        if self.external.c.image_array.is_null() {
            self.external.c.memory.set(self.external.c.image_limit, 256);
            if 1 > self.external.c.memory.get(self.external.c.image_limit) as u32 {
                self.external.c.memory.set(self.external.c.image_limit, 1);
            }
            self.external.c.image_array = self.external.c.memory.xmalloc((self.external.c.memory.get(self.external.c.image_limit) as u64).wrapping_mul(64)).cast::<ImageEntry>();
            self.external.c.image_ptr = self.external.c.image_array;
        } else if (self.external.c.image_ptr.since(self.external.c.image_array) + 1) as u32 > self.external.c.memory.get(self.external.c.image_limit) as u32 {
            self.external.c.last_ptr_index = self.external.c.image_ptr.since(self.external.c.image_array) as u64;
            self.external.c.memory.set(self.external.c.image_limit, self.external.c.memory.get(self.external.c.image_limit) * 2);
            if (self.external.c.image_ptr.since(self.external.c.image_array) + 1) as u32 > self.external.c.memory.get(self.external.c.image_limit) as u32 {
                self.external.c.memory.set(self.external.c.image_limit, (self.external.c.image_ptr.since(self.external.c.image_array) + 1) as i32);
            }
            if self.external.c.memory.get(self.external.c.image_limit) as u32 > 2147483647 {
                self.pdftex_fail(c!(b"image_array exceeds size limit"), &[]);
            }
            self.external.c.image_array = self.external.c.memory.xrealloc(self.external.c.image_array.cast::<Void>(), (self.external.c.memory.get(self.external.c.image_limit) as u64).wrapping_mul(64)).cast::<ImageEntry>();
            self.external.c.image_ptr = self.external.c.image_array.at(self.external.c.last_ptr_index);
        }
        self.external.c.memory.set(self.external.c.image_ptr.image_type(), 0);
        self.external.c.memory.set(self.external.c.image_ptr.color_type(), 0);
        self.external.c.memory.set(self.external.c.image_ptr.num_pages(), 0);
        self.external.c.memory.set(self.external.c.image_ptr.x_res(), 0);
        self.external.c.memory.set(self.external.c.image_ptr.y_res(), 0);
        self.external.c.memory.set(self.external.c.image_ptr.width(), 0);
        self.external.c.memory.set(self.external.c.image_ptr.height(), 0);
        self.external.c.memory.set(self.external.c.image_ptr.rotate(), 0);
        self.external.c.memory.set(self.external.c.image_ptr.colorspace_ref(), 0);
        self.external.c.memory.set(self.external.c.image_ptr.group_ref(), 0);
        let old = self.external.c.image_ptr;
        self.external.c.image_ptr = old.at(1);
        old.since(self.external.c.image_array) as i32
    }

    fn imagecolor(&mut self, img: i32) -> i32 {
        self.external.c.memory.get(self.external.c.image_array.at(img).color_type())
    }

    pub(crate) fn imagewidth(&mut self, img: i32) -> i32 {
        self.external.c.memory.get(self.external.c.image_array.at(img).width())
    }

    pub(crate) fn imageheight(&mut self, img: i32) -> i32 {
        self.external.c.memory.get(self.external.c.image_array.at(img).height())
    }

    pub(crate) fn imagerotate(&mut self, img: i32) -> i32 {
        self.external.c.memory.get(self.external.c.image_array.at(img).rotate())
    }

    pub(crate) fn imagexres(&mut self, img: i32) -> i32 {
        self.external.c.memory.get(self.external.c.image_array.at(img).x_res())
    }

    pub(crate) fn imageyres(&mut self, img: i32) -> i32 {
        self.external.c.memory.get(self.external.c.image_array.at(img).y_res())
    }

    pub(crate) fn ispdfimage(&mut self, img: i32) -> i32 {
        i32::from(self.external.c.memory.get(self.external.c.image_array.at(img).image_type()) == 1)
    }

    pub(crate) fn ispngimage(&mut self, img: i32) -> i32 {
        i32::from(self.external.c.memory.get(self.external.c.image_array.at(img).image_type()) == 2)
    }

    pub(crate) fn checkimageb(&mut self, procset: i32) -> i32 {
        procset & 1
    }

    pub(crate) fn checkimagec(&mut self, procset: i32) -> i32 {
        procset & 2
    }

    pub(crate) fn checkimagei(&mut self, procset: i32) -> i32 {
        procset & 4
    }

    pub(crate) fn updateimageprocset(&mut self, img: i32) {
        self.pdf_objects.pdf_image_procset = self.pdf_objects.pdf_image_procset | self.external.c.memory.get(self.external.c.image_array.at(img).color_type());
    }

    pub(crate) fn epdforigx(&mut self, img: i32) -> i32 {
        self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().pdf()).orig_x())
    }

    pub(crate) fn epdforigy(&mut self, img: i32) -> i32 {
        self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().pdf()).orig_y())
    }

    pub(crate) fn imagepages(&mut self, img: i32) -> i32 {
        self.external.c.memory.get(self.external.c.image_array.at(img).num_pages())
    }

    pub(crate) fn imagecolordepth(&mut self, img: i32) -> i32 {
        match self.external.c.memory.get(self.external.c.image_array.at(img).image_type()) {
            2 => {
                return self.png_get_bit_depth(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr()), self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().info_ptr())) as i32;
            }
            3 => {
                return self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).bits_per_component()) as i32;
            }
            5 => {
                return 0;
            }
            1 => {
                return 0;
            }
            _ => {
                self.pdftex_fail(c!(b"unknown type of image"), &[]);
                return -1;
            }
        }
        unreachable!("C gives this no value")
    }

    pub(crate) fn getimagegroupref(&mut self, img: i32) -> i32 {
        self.external.c.memory.get(self.external.c.image_array.at(img).group_ref())
    }

    pub(crate) fn setimagegroupref(&mut self, img: i32, value: i32) {
        self.external.c.memory.set(self.external.c.image_array.at(img).group_ref(), value);
    }

    fn checktypebyheader(&mut self, img: i32) {
        let frame = self.external.c.memory.enter();
        let header = self.external.c.memory.local::<i8>(8);
        let mut i: i32 = 0;
        let mut file: Ptr<IoFile> = Ptr::null();
        if self.external.c.memory.get(self.external.c.image_array.at(img).image_type()) != 0 {
            self.external.c.memory.leave(frame);
            return;
        }
        file = self.external.c.memory.xfopen(self.external.c.memory.get(self.external.c.image_array.at(img).image_name()), c!(b"rb"));
        i = 0;
        while (i as u32 as u64) < 8 {
            let value = self.xgetc(file) as i8;
            self.external.c.memory.set(header.at(i), value);
            if self.external.c.memory.feof(file) != 0 {
                self.pdftex_fail(c!(b"reading image file failed"), &[]);
            }
            i += 1;
        }
        self.external.c.memory.xfclose(file, self.external.c.memory.get(self.external.c.image_array.at(img).image_name()));
        if self.external.c.memory.strncmp(header, c!(b"\xff\xd8"), 2) == 0 {
            self.external.c.memory.set(self.external.c.image_array.at(img).image_type(), 3);
        } else if self.external.c.memory.strncmp(header, c!(b"\x89PNG\r\n\x1a\n"), 8) == 0 {
            self.external.c.memory.set(self.external.c.image_array.at(img).image_type(), 2);
        } else if self.external.c.memory.strncmp(header, c!(b"\x97JB2\r\n\x1a\n"), 8) == 0 {
            self.external.c.memory.set(self.external.c.image_array.at(img).image_type(), 5);
        } else if self.external.c.memory.strncmp(header, c!(b"%PDF-1."), 7) == 0 {
            self.external.c.memory.set(self.external.c.image_array.at(img).image_type(), 1);
        }
        self.external.c.memory.leave(frame);
    }

    fn checktypebyextension(&mut self, img: i32) {
        let mut image_suffix: Ptr<i8> = Ptr::null();
        if self.external.c.memory.get(self.external.c.image_array.at(img).image_type()) != 0 {
            return;
        }
        image_suffix = self.external.c.memory.rindex(self.external.c.cur_file_name, b'.' as i32);
        if image_suffix.is_null() {
            self.external.c.memory.set(self.external.c.image_array.at(img).image_type(), 0);
        } else if self.external.c.memory.strcasecmp(image_suffix, c!(b".png")) == 0 {
            self.external.c.memory.set(self.external.c.image_array.at(img).image_type(), 2);
        } else if self.external.c.memory.strcasecmp(image_suffix, c!(b".jpg")) == 0 || self.external.c.memory.strcasecmp(image_suffix, c!(b".jpeg")) == 0 {
            self.external.c.memory.set(self.external.c.image_array.at(img).image_type(), 3);
        } else if self.external.c.memory.strcasecmp(image_suffix, c!(b".jbig2")) == 0 || self.external.c.memory.strcasecmp(image_suffix, c!(b".jb2")) == 0 {
            self.external.c.memory.set(self.external.c.image_array.at(img).image_type(), 5);
        } else if self.external.c.memory.strcasecmp(image_suffix, c!(b".pdf")) == 0 {
            self.external.c.memory.set(self.external.c.image_array.at(img).image_type(), 1);
        }
    }

    pub(crate) fn readimage(&mut self, s: i32, mut page_num: i32, page_name: i32, colorspace: i32, pagebox: i32, pdfmajorversion: i32, pdfminorversion: i32, pdfinclusionerrorlevel: i32) -> i32 {
        let mut dest: Ptr<i8> = Ptr::null();
        let img: i32 = self.new_image_entry();
        self.external.c.memory.set(self.external.c.image_array.at(img).colorspace_ref(), colorspace);
        if page_name != 0 {
            let value = self.makecstring(page_name);
            dest = self.external.c.memory.xstrdup(value);
        }
        self.external.c.cur_file_name = self.find_input_file(s);
        self.external.c.memory.set(self.external.c.image_array.at(img).image_name(), self.external.c.cur_file_name);
        if self.external.c.memory.get(self.external.c.image_array.at(img).image_name()).is_null() {
            let value_2 = self.makecstring(s);
            self.pdftex_fail(c!(b"cannot find image file %s"), &[value_2.into()]);
        }
        self.recorder_record_input(self.external.c.cur_file_name);
        self.checktypebyheader(img);
        self.checktypebyextension(img);
        match self.external.c.memory.get(self.external.c.image_array.at(img).image_type()) {
            1 => {
                let value_3 = self.external.c.memory.xmalloc(24).cast::<PdfImageStruct>();
                self.external.c.memory.set(self.external.c.image_array.at(img).image_struct().pdf(), value_3);
                self.external.c.memory.set(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().pdf()).page_box(), pagebox);
                page_num = self.read_pdf_info(self.external.c.memory.get(self.external.c.image_array.at(img).image_name()), dest, page_num, pagebox, pdfmajorversion, pdfminorversion, pdfinclusionerrorlevel);
                let value_4 = self.round(self.external.c.epdf_width as f64 * (self.pdf_output.one_hundred_bp.0 as f64 / 100.0));
                self.external.c.memory.set(self.external.c.image_array.at(img).width(), value_4);
                let value_5 = self.round(self.external.c.epdf_height as f64 * (self.pdf_output.one_hundred_bp.0 as f64 / 100.0));
                self.external.c.memory.set(self.external.c.image_array.at(img).height(), value_5);
                self.external.c.memory.set(self.external.c.image_array.at(img).rotate(), self.external.c.epdf_rotate as i32);
                self.external.c.memory.set(self.external.c.image_array.at(img).num_pages(), self.external.c.epdf_num_pages);
                let value_6 = self.round(self.external.c.epdf_orig_x as f64 * (self.pdf_output.one_hundred_bp.0 as f64 / 100.0));
                self.external.c.memory.set(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().pdf()).orig_x(), value_6);
                let value_7 = self.round(self.external.c.epdf_orig_y as f64 * (self.pdf_output.one_hundred_bp.0 as f64 / 100.0));
                self.external.c.memory.set(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().pdf()).orig_y(), value_7);
                self.external.c.memory.set(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().pdf()).selected_page(), page_num);
                self.external.c.memory.set(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().pdf()).doc(), self.external.c.epdf_doc);
                if self.external.c.epdf_has_page_group == 1 {
                    self.external.c.memory.set(self.external.c.image_array.at(img).group_ref(), -1);
                } else {
                    self.external.c.memory.set(self.external.c.image_array.at(img).group_ref(), 0);
                }
            }
            2 => {
                self.external.c.memory.set(self.external.c.image_array.at(img).num_pages(), 1);
                self.read_png_info(img);
            }
            3 => {
                let value_8 = self.external.c.memory.xmalloc(24).cast::<JpgImageInfo>();
                self.external.c.memory.set(self.external.c.image_array.at(img).image_struct().jpg(), value_8);
                self.external.c.memory.set(self.external.c.image_array.at(img).num_pages(), 1);
                self.read_jpg_info(img);
            }
            5 => {
                if pdfmajorversion == 1 && pdfminorversion < 4 {
                    self.pdftex_fail(c!(b"JBIG2 images only possible with at least PDF 1.4; you are generating PDF 1.%i"), &[pdfminorversion.into()]);
                }
                let value_9 = self.external.c.memory.xmalloc(16).cast::<Jbig2ImageInfo>();
                self.external.c.memory.set(self.external.c.image_array.at(img).image_struct().jbig2(), value_9);
                self.external.c.memory.set(self.external.c.image_array.at(img).image_type(), 5);
                self.external.c.memory.set(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jbig2()).selected_page(), page_num);
                self.read_jbig2_info(img);
            }
            _ => {
                self.pdftex_fail(c!(b"unknown type of image"), &[]);
            }
        }
        if !dest.is_null() {
            self.external.c.memory.free(dest.cast::<Void>());
        }
        dest = Ptr::null();
        self.external.c.cur_file_name = Ptr::null();
        img
    }

    pub(crate) fn writeimage(&mut self, img: i32) {
        self.external.c.cur_file_name = self.external.c.memory.get(self.external.c.image_array.at(img).image_name());
        self.tex_printf(c!(b" <%s"), &[self.external.c.memory.get(self.external.c.image_array.at(img).image_name()).into()]);
        match self.external.c.memory.get(self.external.c.image_array.at(img).image_type()) {
            2 => {
                self.write_png(img);
            }
            3 => {
                self.write_jpg(img);
            }
            5 => {
                self.write_jbig2(img);
            }
            1 => {
                self.external.c.epdf_doc = self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().pdf()).doc());
                self.external.c.epdf_selected_page = self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().pdf()).selected_page());
                self.external.c.epdf_page_box = self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().pdf()).page_box());
                self.write_epdf();
            }
            _ => {
                self.pdftex_fail(c!(b"unknown type of image"), &[]);
            }
        }
        self.tex_printf(c!(b">"), &[]);
        self.external.c.cur_file_name = Ptr::null();
    }

    pub(crate) fn deleteimage(&mut self, img: i32) {
        if i32::from(INI_VERSION) != 0 {
            return;
        }
        match self.external.c.memory.get(self.external.c.image_array.at(img).image_type()) {
            1 => {
                self.external.c.epdf_doc = self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().pdf()).doc());
                self.epdf_delete();
            }
            2 => {
                let value = self.png_get_io_ptr(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().png().png_ptr())).cast::<IoFile>();
                self.external.c.memory.xfclose(value, self.external.c.cur_file_name);
                self.png_destroy_read_struct(self.external.c.image_array.at(img).image_struct().png().png_ptr(), self.external.c.image_array.at(img).image_struct().png().info_ptr(), Ptr::null());
            }
            3 => {
                self.external.c.memory.xfclose(self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jpg()).file()), self.external.c.cur_file_name);
            }
            5 => {

            }
            _ => {
                self.pdftex_fail(c!(b"unknown type of image"), &[]);
            }
        }
        if !self.external.c.memory.get(self.external.c.image_array.at(img).image_name()).is_null() {
            self.external.c.memory.free(self.external.c.memory.get(self.external.c.image_array.at(img).image_name()).cast::<Void>());
        }
        self.external.c.memory.set(self.external.c.image_array.at(img).image_name(), Ptr::null());
    }

    pub(crate) fn img_free(&mut self) {
        if !self.external.c.image_array.is_null() {
            self.external.c.memory.free(self.external.c.image_array.cast::<Void>());
        }
        self.external.c.image_array = Ptr::null();
    }

    pub(crate) fn c_dumpimagemeta(&mut self) {
        let frame = self.external.c.memory.enter();
        let cur_image = self.external.c.memory.local::<i32>(1);
        let x = self.external.c.memory.local::<i32>(1);
        let mut img: i32 = 0;
        self.do_dump(self.external.c.image_limit.cast::<i8>(), 4, 1, FMT_FILE);
        self.external.c.memory.set(cur_image, self.external.c.image_ptr.since(self.external.c.image_array) as i32);
        self.do_dump(cur_image.cast::<i8>(), 4, 1, FMT_FILE);
        img = 0;
        while img < self.external.c.memory.get(cur_image) {
            if !self.external.c.memory.get(self.external.c.image_array.at(img).image_name()).is_null() {
                let value = self.external.c.memory.strlen(self.external.c.memory.get(self.external.c.image_array.at(img).image_name())).wrapping_add(1) as i32;
                self.external.c.memory.set(x, value);
                self.do_dump(x.cast::<i8>(), 4, 1, FMT_FILE);
                self.do_dump(self.external.c.memory.get(self.external.c.image_array.at(img).image_name()), 1, self.external.c.memory.get(x), FMT_FILE);
            } else {
                self.external.c.memory.set(x, 0);
                self.do_dump(x.cast::<i8>(), 4, 1, FMT_FILE);
            }
            self.do_dump(self.external.c.image_array.at(img).image_type().cast::<i8>(), 4, 1, FMT_FILE);
            self.do_dump(self.external.c.image_array.at(img).color_type().cast::<i8>(), 4, 1, FMT_FILE);
            self.do_dump(self.external.c.image_array.at(img).width().cast::<i8>(), 4, 1, FMT_FILE);
            self.do_dump(self.external.c.image_array.at(img).height().cast::<i8>(), 4, 1, FMT_FILE);
            self.do_dump(self.external.c.image_array.at(img).x_res().cast::<i8>(), 4, 1, FMT_FILE);
            self.do_dump(self.external.c.image_array.at(img).y_res().cast::<i8>(), 4, 1, FMT_FILE);
            self.do_dump(self.external.c.image_array.at(img).num_pages().cast::<i8>(), 4, 1, FMT_FILE);
            self.do_dump(self.external.c.image_array.at(img).colorspace_ref().cast::<i8>(), 4, 1, FMT_FILE);
            self.do_dump(self.external.c.image_array.at(img).group_ref().cast::<i8>(), 4, 1, FMT_FILE);
            if self.external.c.memory.get(self.external.c.image_array.at(img).image_type()) == 1 {
                self.do_dump(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().pdf()).page_box().cast::<i8>(), 4, 1, FMT_FILE);
                self.do_dump(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().pdf()).selected_page().cast::<i8>(), 4, 1, FMT_FILE);
            } else if self.external.c.memory.get(self.external.c.image_array.at(img).image_type()) == 5 {
                self.do_dump(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jbig2()).selected_page().cast::<i8>(), 4, 1, FMT_FILE);
            }
            img += 1;
        }
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn c_undumpimagemeta(&mut self, pdfmajorversion: i32, pdfminorversion: i32, pdfinclusionerrorlevel: i32) {
        let frame = self.external.c.memory.enter();
        let cur_image = self.external.c.memory.local::<i32>(1);
        let x = self.external.c.memory.local::<i32>(1);
        let mut img: i32 = 0;
        self.do_undump(self.external.c.image_limit.cast::<i8>(), 4, 1, FMT_FILE);
        self.external.c.image_array = self.external.c.memory.xmalloc((self.external.c.memory.get(self.external.c.image_limit) as u64).wrapping_mul(64)).cast::<ImageEntry>();
        self.do_undump(cur_image.cast::<i8>(), 4, 1, FMT_FILE);
        self.external.c.image_ptr = self.external.c.image_array.at(self.external.c.memory.get(cur_image));
        img = 0;
        while img < self.external.c.memory.get(cur_image) {
            {
                let mut a: Ptr<i8> = Ptr::null();
                self.do_undump(x.cast::<i8>(), 4, 1, FMT_FILE);
                if self.external.c.memory.get(x) > 0 {
                    a = self.external.c.memory.xmalloc(self.external.c.memory.get(x) as u64).cast::<i8>();
                    self.do_undump(a, 1, self.external.c.memory.get(x), FMT_FILE);
                    self.external.c.memory.set(self.external.c.image_array.at(img).image_name(), a);
                } else {
                    self.external.c.memory.set(self.external.c.image_array.at(img).image_name(), Ptr::null());
                }
            }
            self.do_undump(self.external.c.image_array.at(img).image_type().cast::<i8>(), 4, 1, FMT_FILE);
            self.do_undump(self.external.c.image_array.at(img).color_type().cast::<i8>(), 4, 1, FMT_FILE);
            self.do_undump(self.external.c.image_array.at(img).width().cast::<i8>(), 4, 1, FMT_FILE);
            self.do_undump(self.external.c.image_array.at(img).height().cast::<i8>(), 4, 1, FMT_FILE);
            self.do_undump(self.external.c.image_array.at(img).x_res().cast::<i8>(), 4, 1, FMT_FILE);
            self.do_undump(self.external.c.image_array.at(img).y_res().cast::<i8>(), 4, 1, FMT_FILE);
            self.do_undump(self.external.c.image_array.at(img).num_pages().cast::<i8>(), 4, 1, FMT_FILE);
            self.do_undump(self.external.c.image_array.at(img).colorspace_ref().cast::<i8>(), 4, 1, FMT_FILE);
            self.do_undump(self.external.c.image_array.at(img).group_ref().cast::<i8>(), 4, 1, FMT_FILE);
            if self.kpse_find_file(self.external.c.memory.get(self.external.c.image_array.at(img).image_name()), 26, 1).is_null() {
                self.pdftex_fail(c!(b"cannot find image file %s"), &[self.external.c.memory.get(self.external.c.image_array.at(img).image_name()).into()]);
            }
            match self.external.c.memory.get(self.external.c.image_array.at(img).image_type()) {
                1 => {
                    let value = self.external.c.memory.xmalloc(24).cast::<PdfImageStruct>();
                    self.external.c.memory.set(self.external.c.image_array.at(img).image_struct().pdf(), value);
                    self.do_undump(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().pdf()).page_box().cast::<i8>(), 4, 1, FMT_FILE);
                    self.do_undump(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().pdf()).selected_page().cast::<i8>(), 4, 1, FMT_FILE);
                    self.read_pdf_info(self.external.c.memory.get(self.external.c.image_array.at(img).image_name()), Ptr::null(), self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().pdf()).selected_page()), self.external.c.memory.get(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().pdf()).page_box()), pdfmajorversion, pdfminorversion, pdfinclusionerrorlevel);
                    let value_2 = self.round(self.external.c.epdf_width as f64 * (self.pdf_output.one_hundred_bp.0 as f64 / 100.0));
                    self.external.c.memory.set(self.external.c.image_array.at(img).width(), value_2);
                    let value_3 = self.round(self.external.c.epdf_height as f64 * (self.pdf_output.one_hundred_bp.0 as f64 / 100.0));
                    self.external.c.memory.set(self.external.c.image_array.at(img).height(), value_3);
                    self.external.c.memory.set(self.external.c.image_array.at(img).num_pages(), self.external.c.epdf_num_pages);
                    let value_4 = self.round(self.external.c.epdf_orig_x as f64 * (self.pdf_output.one_hundred_bp.0 as f64 / 100.0));
                    self.external.c.memory.set(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().pdf()).orig_x(), value_4);
                    let value_5 = self.round(self.external.c.epdf_orig_y as f64 * (self.pdf_output.one_hundred_bp.0 as f64 / 100.0));
                    self.external.c.memory.set(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().pdf()).orig_y(), value_5);
                    self.external.c.memory.set(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().pdf()).doc(), self.external.c.epdf_doc);
                }
                2 => {
                    self.external.c.memory.set(self.external.c.image_array.at(img).num_pages(), 1);
                    self.read_png_info(img);
                }
                3 => {
                    let value_6 = self.external.c.memory.xmalloc(24).cast::<JpgImageInfo>();
                    self.external.c.memory.set(self.external.c.image_array.at(img).image_struct().jpg(), value_6);
                    self.external.c.memory.set(self.external.c.image_array.at(img).num_pages(), 1);
                    self.read_jpg_info(img);
                }
                5 => {
                    if pdfmajorversion == 1 && pdfminorversion < 4 {
                        self.pdftex_fail(c!(b"JBIG2 images only possible with at least PDF 1.4; you are generating PDF 1.%i"), &[pdfminorversion.into()]);
                    }
                    let value_7 = self.external.c.memory.xmalloc(16).cast::<Jbig2ImageInfo>();
                    self.external.c.memory.set(self.external.c.image_array.at(img).image_struct().jbig2(), value_7);
                    self.external.c.memory.set(self.external.c.image_array.at(img).image_type(), 5);
                    self.do_undump(self.external.c.memory.get(self.external.c.image_array.at(img).image_struct().jbig2()).selected_page().cast::<i8>(), 4, 1, FMT_FILE);
                    self.read_jbig2_info(img);
                }
                _ => {
                    self.pdftex_fail(c!(b"unknown type of image"), &[]);
                }
            }
            img += 1;
        }
        self.external.c.memory.leave(frame);
    }
}
