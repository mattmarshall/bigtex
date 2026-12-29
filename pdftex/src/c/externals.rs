//! From `externals`.

use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

/// The routines of the trait `External` that are in C.
macro_rules! c_externals {
    () => {
        fn escapestring(&mut self, s: i32) {
            self.c_escapestring(s)
        }

        fn escapename(&mut self, s: i32) {
            self.c_escapename(s)
        }

        fn escapehex(&mut self, s: i32) {
            self.c_escapehex(s)
        }

        fn unescapehex(&mut self, s: i32) {
            self.c_unescapehex(s)
        }

        fn matchstrings(&mut self, s: i32, t: i32, subcount: i32, icase: bool) {
            self.c_matchstrings(s, t, subcount, icase.into())
        }

        fn getmatch(&mut self, i: i32) {
            self.c_getmatch(i)
        }

        fn ext_xn_over_d(&mut self, x: i32, n: i32, d: i32) -> i32 {
            self.extxnoverd(x, n, d)
        }

        fn write_zip(&mut self, finish: bool) {
            self.writezip(finish.into())
        }

        fn garbage_warning(&mut self) {
            self.garbagewarning()
        }

        fn libpdffinish(&mut self) {
            self.c_libpdffinish()
        }

        fn set_job_id(&mut self, y: i32, m: i32, d: i32, t: i32) {
            self.setjobid(y, m, d, t)
        }

        fn get_resname_prefix(&mut self) -> i32 {
            self.getresnameprefix()
        }

        fn print_creation_date(&mut self) {
            self.printcreationdate()
        }

        fn print_mod_date(&mut self) {
            self.printmoddate()
        }

        fn print_id(&mut self, s: i32) {
            self.printID(s)
        }

        fn print_id_alt(&mut self, t: i32) {
            self.printIDalt(t)
        }

        fn avl_put_obj(&mut self, objnum: i32, t: i32) {
            self.avlputobj(objnum, t)
        }

        fn avl_find_obj(&mut self, t: i32, i: i32, byname: bool) -> i32 {
            self.avlfindobj(t, i, byname.into())
        }

        fn pdfmapfile(&mut self, t: i32) {
            self.c_pdfmapfile(t)
        }

        fn pdfmapline(&mut self, t: i32) {
            self.c_pdfmapline(t)
        }

        fn pdfmaplinesp(&mut self) {
            self.c_pdfmaplinesp()
        }

        fn hasfmentry(&mut self, f: i32) -> bool {
            self.c_hasfmentry(f) != 0
        }

        fn isscalable(&mut self, f: i32) -> bool {
            self.c_isscalable(f) != 0
        }

        fn hasspacechar(&mut self, f: i32) -> bool {
            self.c_hasspacechar(f) != 0
        }

        fn do_pdf_font(&mut self, k: i32, f: i32) {
            self.dopdffont(k, f)
        }

        fn write_fontstuff(&mut self) {
            self.writefontstuff()
        }

        fn get_pk_char_width(&mut self, f: i32, w: i32) -> i32 {
            self.getpkcharwidth(f, w)
        }

        fn def_tounicode(&mut self, glyph: i32, unistr: i32) {
            self.deftounicode(glyph, unistr)
        }

        fn dumptounicode(&mut self) {
            self.c_dumptounicode()
        }

        fn undumptounicode(&mut self) {
            self.c_undumptounicode()
        }

        fn new_vf_packet(&mut self, f: i32) -> i32 {
            self.newvfpacket(f)
        }

        fn storepacket(&mut self, f: i32, c: i32, s: i32) {
            self.c_storepacket(f, c, s)
        }

        fn start_packet(&mut self, f: i32, c: i32) {
            self.startpacket(f, c as u8)
        }

        fn packet_byte(&mut self) -> i32 {
            self.packetbyte() as i32
        }

        fn push_packet_state(&mut self) {
            self.pushpacketstate()
        }

        fn pop_packet_state(&mut self) {
            self.poppacketstate()
        }

        fn read_image(&mut self, s: i32, page_num: i32, page_name: i32, colorspace: i32, pagebox: i32, major: i32, minor: i32, inclusion_errorlevel: i32) -> i32 {
            self.readimage(s, page_num, page_name, colorspace, pagebox, major, minor, inclusion_errorlevel)
        }

        fn write_image(&mut self, img: i32) {
            self.writeimage(img)
        }

        fn delete_image(&mut self, img: i32) {
            self.deleteimage(img)
        }

        fn update_image_procset(&mut self, img: i32) {
            self.updateimageprocset(img)
        }

        fn check_image_b(&mut self, procset: i32) -> bool {
            self.checkimageb(procset) != 0
        }

        fn check_image_c(&mut self, procset: i32) -> bool {
            self.checkimagec(procset) != 0
        }

        fn check_image_i(&mut self, procset: i32) -> bool {
            self.checkimagei(procset) != 0
        }

        fn image_width(&mut self, img: i32) -> i32 {
            self.imagewidth(img)
        }

        fn image_height(&mut self, img: i32) -> i32 {
            self.imageheight(img)
        }

        fn image_x_res(&mut self, img: i32) -> i32 {
            self.imagexres(img)
        }

        fn image_y_res(&mut self, img: i32) -> i32 {
            self.imageyres(img)
        }

        fn image_pages(&mut self, img: i32) -> i32 {
            self.imagepages(img)
        }

        fn image_rotate(&mut self, img: i32) -> i32 {
            self.imagerotate(img)
        }

        fn image_colordepth(&mut self, img: i32) -> i32 {
            self.imagecolordepth(img)
        }

        fn epdf_orig_x(&mut self, img: i32) -> i32 {
            self.epdforigx(img)
        }

        fn epdf_orig_y(&mut self, img: i32) -> i32 {
            self.epdforigy(img)
        }

        fn is_pdf_image(&mut self, img: i32) -> bool {
            self.ispdfimage(img) != 0
        }

        fn is_png_image(&mut self, img: i32) -> bool {
            self.ispngimage(img) != 0
        }

        fn get_image_group_ref(&mut self, img: i32) -> i32 {
            self.getimagegroupref(img)
        }

        fn set_image_group_ref(&mut self, img: i32, value: i32) {
            self.setimagegroupref(img, value)
        }

        fn dumpimagemeta(&mut self) {
            self.c_dumpimagemeta()
        }

        fn undumpimagemeta(&mut self, major: i32, minor: i32, inclusion_errorlevel: i32) {
            self.c_undumpimagemeta(major, minor, inclusion_errorlevel)
        }

        fn flush_jbig2_page0_objects(&mut self) {
            self.flushjbig2page0objects()
        }

        fn newcolorstack(&mut self, s: i32, literal_mode: i32, page_start: bool) -> i32 {
            self.c_newcolorstack(s, literal_mode, page_start.into())
        }

        fn colorstackused(&mut self) -> i32 {
            self.c_colorstackused()
        }

        fn colorstackset(&mut self, colstack_no: i32, s: i32) -> i32 {
            self.c_colorstackset(colstack_no, s)
        }

        fn colorstackpush(&mut self, colstack_no: i32, s: i32) -> i32 {
            self.c_colorstackpush(colstack_no, s)
        }

        fn colorstackpop(&mut self, colstack_no: i32) -> i32 {
            self.c_colorstackpop(colstack_no)
        }

        fn colorstackcurrent(&mut self, colstack_no: i32) -> i32 {
            self.c_colorstackcurrent(colstack_no)
        }

        fn colorstackskippagestart(&mut self, colstack_no: i32) -> i32 {
            self.c_colorstackskippagestart(colstack_no)
        }

        fn checkpdfsave(&mut self, h: i32, v: i32) {
            self.c_checkpdfsave(h, v)
        }

        fn checkpdfrestore(&mut self, h: i32, v: i32) {
            self.c_checkpdfrestore(h, v)
        }

        fn pdfshipoutbegin(&mut self, shipping_page: bool) {
            self.c_pdfshipoutbegin(shipping_page.into())
        }

        fn pdfshipoutend(&mut self, shipping_page: bool) {
            self.c_pdfshipoutend(shipping_page.into())
        }

        fn pdfsetmatrix(&mut self, s: i32, h: i32, v: i32) -> i32 {
            self.c_pdfsetmatrix(s, h, v)
        }

        fn matrixused(&mut self) -> bool {
            self.c_matrixused() != 0
        }

        fn matrixtransformrect(&mut self, llx: i32, lly: i32, urx: i32, ury: i32) {
            self.c_matrixtransformrect(llx, lly, urx, ury)
        }

        fn matrixrecalculate(&mut self, urx: i32) {
            self.c_matrixrecalculate(urx)
        }

        fn getllx(&mut self) -> i32 {
            self.c_getllx()
        }

        fn getlly(&mut self) -> i32 {
            self.c_getlly()
        }

        fn geturx(&mut self) -> i32 {
            self.c_geturx()
        }

        fn getury(&mut self) -> i32 {
            self.c_getury()
        }
    };
}
