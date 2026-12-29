//! What TeX asks of the system: files, search paths and the clock.

pub mod search;
pub mod regex;
pub mod clock;

pub trait External {
    fn missing(&mut self, routine: &str) -> !;
    fn escapestring(&mut self, s: i32) {
        self.missing("escapestring")
    }

    fn escapename(&mut self, s: i32) {
        self.missing("escapename")
    }

    fn escapehex(&mut self, s: i32) {
        self.missing("escapehex")
    }

    fn unescapehex(&mut self, s: i32) {
        self.missing("unescapehex")
    }

    fn getcreationdate(&mut self) {
        self.missing("getcreationdate")
    }

    fn getfilemoddate(&mut self, s: i32) {
        self.missing("getfilemoddate")
    }

    fn getfilesize(&mut self, s: i32) {
        self.missing("getfilesize")
    }

    fn getfiledump(&mut self, s: i32, pos: i32, len: i32) {
        self.missing("getfiledump")
    }

    fn getmd5sum(&mut self, s: i32, is_file: bool) {
        self.missing("getmd5sum")
    }

    fn matchstrings(&mut self, s: i32, t: i32, subcount: i32, icase: bool) {
        self.missing("matchstrings")
    }

    fn getmatch(&mut self, i: i32) {
        self.missing("getmatch")
    }

    fn init_start_time(&mut self) {
        self.missing("init_start_time")
    }

    fn seconds_and_micros(&mut self, s: &mut i32, m: &mut i32) {
        self.missing("seconds_and_micros")
    }

    fn ext_xn_over_d(&mut self, x: i32, n: i32, d: i32) -> i32 {
        self.missing("ext_xn_over_d")
    }

    fn pdfassert(&mut self, b: bool) {
        self.missing("pdfassert")
    }

    fn write_pdf(&mut self, a: i32, b: i32) {
        self.missing("write_pdf")
    }

    fn write_zip(&mut self, finish: bool) {
        self.missing("write_zip")
    }

    fn write_stream_length(&mut self, len: i32, at: i32) {
        self.missing("write_stream_length")
    }

    fn remove_pdffile(&mut self) {
        self.missing("remove_pdffile")
    }

    fn garbage_warning(&mut self) {
        self.missing("garbage_warning")
    }

    fn libpdffinish(&mut self) {
        self.missing("libpdffinish")
    }

    fn set_job_id(&mut self, y: i32, m: i32, d: i32, t: i32) {
        self.missing("set_job_id")
    }

    fn get_resname_prefix(&mut self) -> i32 {
        self.missing("get_resname_prefix")
    }

    fn print_creation_date(&mut self) {
        self.missing("print_creation_date")
    }

    fn print_mod_date(&mut self) {
        self.missing("print_mod_date")
    }

    fn print_id(&mut self, s: i32) {
        self.missing("print_ID")
    }

    fn print_id_alt(&mut self, t: i32) {
        self.missing("print_ID_alt")
    }

    fn avl_put_obj(&mut self, objnum: i32, t: i32) {
        self.missing("avl_put_obj")
    }

    fn avl_find_obj(&mut self, t: i32, i: i32, byname: bool) -> i32 {
        self.missing("avl_find_obj")
    }

    fn pdf_init_map_file(&mut self) {
        self.missing("pdf_init_map_file")
    }

    fn pdfmapfile(&mut self, t: i32) {
        self.missing("pdfmapfile")
    }

    fn pdfmapline(&mut self, t: i32) {
        self.missing("pdfmapline")
    }

    fn pdfmaplinesp(&mut self) {
        self.missing("pdfmaplinesp")
    }

    fn hasfmentry(&mut self, f: i32) -> bool {
        self.missing("hasfmentry")
    }

    fn isscalable(&mut self, f: i32) -> bool {
        self.missing("isscalable")
    }

    fn hasspacechar(&mut self, f: i32) -> bool {
        self.missing("hasspacechar")
    }

    fn do_pdf_font(&mut self, k: i32, f: i32) {
        self.missing("do_pdf_font")
    }

    fn write_fontstuff(&mut self) {
        self.missing("write_fontstuff")
    }

    fn get_pk_char_width(&mut self, f: i32, w: i32) -> i32 {
        self.missing("get_pk_char_width")
    }

    fn def_tounicode(&mut self, glyph: i32, unistr: i32) {
        self.missing("def_tounicode")
    }

    fn dumptounicode(&mut self) {
        self.missing("dumptounicode")
    }

    fn undumptounicode(&mut self) {
        self.missing("undumptounicode")
    }

    fn allocvffnts(&mut self) {
        self.missing("allocvffnts")
    }

    fn new_vf_packet(&mut self, f: i32) -> i32 {
        self.missing("new_vf_packet")
    }

    fn storepacket(&mut self, f: i32, c: i32, s: i32) {
        self.missing("storepacket")
    }

    fn start_packet(&mut self, f: i32, c: i32) {
        self.missing("start_packet")
    }

    fn packet_byte(&mut self) -> i32 {
        self.missing("packet_byte")
    }

    fn push_packet_state(&mut self) {
        self.missing("push_packet_state")
    }

    fn pop_packet_state(&mut self) {
        self.missing("pop_packet_state")
    }

    fn read_image(
        &mut self,
        s: i32,
        page_num: i32,
        page_name: i32,
        colorspace: i32,
        pagebox: i32,
        major: i32,
        minor: i32,
        inclusion_errorlevel: i32,
    ) -> i32 {
        self.missing("read_image")
    }

    fn write_image(&mut self, img: i32) {
        self.missing("write_image")
    }

    fn delete_image(&mut self, img: i32) {
        self.missing("delete_image")
    }

    fn update_image_procset(&mut self, img: i32) {
        self.missing("update_image_procset")
    }

    fn check_image_b(&mut self, procset: i32) -> bool {
        self.missing("check_image_b")
    }

    fn check_image_c(&mut self, procset: i32) -> bool {
        self.missing("check_image_c")
    }

    fn check_image_i(&mut self, procset: i32) -> bool {
        self.missing("check_image_i")
    }

    fn image_width(&mut self, img: i32) -> i32 {
        self.missing("image_width")
    }

    fn image_height(&mut self, img: i32) -> i32 {
        self.missing("image_height")
    }

    fn image_x_res(&mut self, img: i32) -> i32 {
        self.missing("image_x_res")
    }

    fn image_y_res(&mut self, img: i32) -> i32 {
        self.missing("image_y_res")
    }

    fn image_pages(&mut self, img: i32) -> i32 {
        self.missing("image_pages")
    }

    fn image_rotate(&mut self, img: i32) -> i32 {
        self.missing("image_rotate")
    }

    fn image_colordepth(&mut self, img: i32) -> i32 {
        self.missing("image_colordepth")
    }

    fn epdf_orig_x(&mut self, img: i32) -> i32 {
        self.missing("epdf_orig_x")
    }

    fn epdf_orig_y(&mut self, img: i32) -> i32 {
        self.missing("epdf_orig_y")
    }

    fn is_pdf_image(&mut self, img: i32) -> bool {
        self.missing("is_pdf_image")
    }

    fn is_png_image(&mut self, img: i32) -> bool {
        self.missing("is_png_image")
    }

    fn get_image_group_ref(&mut self, img: i32) -> i32 {
        self.missing("get_image_group_ref")
    }

    fn set_image_group_ref(&mut self, img: i32, value: i32) {
        self.missing("set_image_group_ref")
    }

    fn dumpimagemeta(&mut self) {
        self.missing("dumpimagemeta")
    }

    fn undumpimagemeta(&mut self, major: i32, minor: i32, inclusion_errorlevel: i32) {
        self.missing("undumpimagemeta")
    }

    fn flush_jbig2_page0_objects(&mut self) {
        self.missing("flush_jbig2_page0_objects")
    }

    fn newcolorstack(&mut self, s: i32, literal_mode: i32, page_start: bool) -> i32 {
        self.missing("newcolorstack")
    }

    fn colorstackused(&mut self) -> i32 {
        self.missing("colorstackused")
    }

    fn colorstackset(&mut self, colstack_no: i32, s: i32) -> i32 {
        self.missing("colorstackset")
    }

    fn colorstackpush(&mut self, colstack_no: i32, s: i32) -> i32 {
        self.missing("colorstackpush")
    }

    fn colorstackpop(&mut self, colstack_no: i32) -> i32 {
        self.missing("colorstackpop")
    }

    fn colorstackcurrent(&mut self, colstack_no: i32) -> i32 {
        self.missing("colorstackcurrent")
    }

    fn colorstackskippagestart(&mut self, colstack_no: i32) -> i32 {
        self.missing("colorstackskippagestart")
    }

    fn checkpdfsave(&mut self, h: i32, v: i32) {
        self.missing("checkpdfsave")
    }

    fn checkpdfrestore(&mut self, h: i32, v: i32) {
        self.missing("checkpdfrestore")
    }

    fn pdfshipoutbegin(&mut self, shipping_page: bool) {
        self.missing("pdfshipoutbegin")
    }

    fn pdfshipoutend(&mut self, shipping_page: bool) {
        self.missing("pdfshipoutend")
    }

    fn pdfsetmatrix(&mut self, s: i32, h: i32, v: i32) -> i32 {
        self.missing("pdfsetmatrix")
    }

    fn matrixused(&mut self) -> bool {
        self.missing("matrixused")
    }

    fn matrixtransformrect(&mut self, llx: i32, lly: i32, urx: i32, ury: i32) {
        self.missing("matrixtransformrect")
    }

    fn matrixrecalculate(&mut self, urx: i32) {
        self.missing("matrixrecalculate")
    }

    fn getllx(&mut self) -> i32 {
        self.missing("getllx")
    }

    fn getlly(&mut self) -> i32 {
        self.missing("getlly")
    }

    fn geturx(&mut self) -> i32 {
        self.missing("geturx")
    }

    fn getury(&mut self) -> i32 {
        self.missing("getury")
    }

    fn find_input(&mut self) -> bool {
        self.missing("find_input")
    }

    fn find_font(&mut self) -> bool {
        self.missing("find_font")
    }

    fn find_format(&mut self) -> bool {
        self.missing("find_format")
    }

    fn date_and_time(&mut self, t: &mut i32, d: &mut i32, m: &mut i32, y: &mut i32) {
        self.missing("date_and_time")
    }
}
