//! Part 32f: PDF shipping out
//!
//! # §735
//!
//! Similar to `vlist_out`, `pdf_vlist_out` needs to be declared forward.
//!
//! # §763
//!
//! Here we write out the header for Form.
//!
//! # §768
//!
//! We need to write forms last, since the recursive call to `ship_out`
//! would reset global state such as `pdfpagegroupval`, which is needed
//! while writing images.
//!
//! # §771
//!
//! In the end of shipping out a page we reset all the lists holding objects
//! have been created during the page shipping.
//!
//! # §782
//!
//! When flushing pending forms we need to save and restore resource lists
//! (`pdf_font_list`, `pdf_obj_list`, `pdf_xform_list` and `pdf_ximage_list`),
//! which are also used by page shipping.
//!
//! # §794
//!
//! In the end we must flush PDF objects that cannot be written out
//! immediately after shipping out pages.
//!
//! # §801
//!
//! Now the finish of PDF output file. At this moment all Page objects
//! are already written completely to PDF output file.
//!
//! # §809
//!
//! We will generate in each single step the parents of all Pages/Page objects in
//! the previous level. These new generated Pages object will create a new level of
//! the Pages tree. We will repeat this until we have only one Pages object. This
//! one will be the Root object.
//!
//! # §811
//!
//! The name tree is very similar to Pages tree so its construction should be
//! certain from Pages tree construction. For intermediate node `obj_info` will be
//! the first name and `obj_link` will be the last name in `\Limits` array.
//! Note that `pdf_dest_names_ptr` will be less than `obj_ptr`, so we test if
//! `k < pdf_dest_names_ptr` then `k` is index of leaf in `dest_names`; else
//! `k` will be index in `obj_tab` of some intermediate node.
use super::*;
impl Tex {
    /// To ship out a TeX box to PDF page description we need to implement
    /// `pdf_hlist_out`, `pdf_vlist_out` and `pdf_ship_out`, which are equivalent to
    /// the TeX’ original `hlist_out`, `vlist_out` and `ship_out` resp. But first we
    /// need to declare some procedures needed in `pdf_hlist_out` and `pdf_vlist_out`.
    ///
    /// §734
    pub fn pdf_out_literal(&mut self, mut p: i32) {
        let mut old_setting: i32 = 0;
        let mut s: i32 = 0;
        let mut h: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        let mut old_mode: i32 = 0;
        old_setting = self.selector;
        if self.subtype(p) == 8 {
            q = self.get_avail();
            self.set_info(q, 637);
            r = self.get_avail();
            self.set_link(q, r);
            self.set_info(r, 619617);
            self.begin_token_list(q, INSERTED);
            self.begin_token_list(self.write_tokens(p), WRITE_TEXT);
            q = self.get_avail();
            self.set_info(q, 379);
            self.begin_token_list(q, INSERTED);
            old_mode = self.mode();
            self.set_mode(0);
            self.cur_cs = self.write_loc;
            q = self.scan_toks(false, true);
            self.get_token();
            if self.cur_tok != 619617 {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(264);
                self.print(1895);
                self.help_ptr = 2;
                self.help_line[1] = 1896;
                self.help_line[0] = 1416;
                self.error();
                loop {
                    self.get_token();
                    if self.cur_tok == 619617 {
                        break;
                    }
                };
            }
            self.set_mode(old_mode);
            self.end_token_list();
            h = self.def_ref;
        } else {
            h = self.pdf_literal_data(p);
        };
        self.selector = NEW_STRING;
        self.show_token_list(self.link(h), 0, POOL_SIZE - self.pool_ptr);
        self.selector = old_setting;
        s = self.make_string();
        self.literal(s, self.pdf_literal_mode(p), false);
        self.flush_str(s);
        if self.subtype(p) == 8 {
            self.flush_list(self.def_ref);
        }
    }
    /// §734
    pub fn pdf_out_colorstack(&mut self, mut p: i32) {
        let mut old_setting: i32 = 0;
        let mut s: i32 = 0;
        let mut cmd: i32 = 0;
        let mut stack_no: i32 = 0;
        let mut literal_mode: i32 = 0;
        cmd = self.pdf_colorstack_cmd(p);
        stack_no = self.pdf_colorstack_stack(p);
        if stack_no >= self.colorstackused() {
            self.print_nl(347);
            self.print(1119);
            self.print_int(stack_no);
            self.print(1120);
            self.print_nl(347);
            return;
        }
        match cmd {
            0 | 1 => {
                old_setting = self.selector;
                self.selector = NEW_STRING;
                self.show_token_list(
                    self.link(self.pdf_colorstack_data(p)),
                    0,
                    POOL_SIZE - self.pool_ptr,
                );
                self.selector = old_setting;
                s = self.make_string();
                if cmd == 0 {
                    literal_mode = self.colorstackset(stack_no, s);
                } else {
                    literal_mode = self.colorstackpush(stack_no, s);
                };
                if self.length(s) > 0 {
                    self.literal(s, literal_mode, false);
                }
                self.flush_str(s);
                return;
            }
            2 => {
                literal_mode = self.colorstackpop(stack_no);
            }
            3 => {
                literal_mode = self.colorstackcurrent(stack_no);
            }
            _ => {
                self.confusion(1121);
            }
        };
        if self.cur_length() > 0 {
            s = self.make_string();
            self.literal(s, literal_mode, false);
            self.flush_str(s);
        }
    }
    /// §734
    pub fn pdf_out_colorstack_startpage(&mut self) {
        let mut i: i32 = 0;
        let mut max: i32 = 0;
        let mut start_status: i32 = 0;
        let mut literal_mode: i32 = 0;
        let mut s: i32 = 0;
        i = 0;
        max = self.colorstackused();
        while i < max {
            start_status = self.colorstackskippagestart(i);
            if start_status == 0 {
                literal_mode = self.colorstackcurrent(i);
                if self.cur_length() > 0 {
                    s = self.make_string();
                    self.literal(s, literal_mode, false);
                    self.flush_str(s);
                }
            }
            i += 1;
        }
    }
    /// §734
    pub fn pdf_out_setmatrix(&mut self, mut p: i32) {
        let mut old_setting: i32 = 0;
        let mut s: i32 = 0;
        old_setting = self.selector;
        self.selector = NEW_STRING;
        self.show_token_list(
            self.link(self.pdf_setmatrix_data(p)),
            0,
            POOL_SIZE - self.pool_ptr,
        );
        self.selector = old_setting;
        if self.pool_ptr + 7 > POOL_SIZE {
            self.overflow(259, POOL_SIZE - self.init_pool_ptr);
        }
        self.str_pool[self.pool_ptr as usize] = 0;
        if self
            .pdfsetmatrix(
                self.str_start[self.str_ptr as usize],
                self.cur_h,
                self.cur_page_height - self.cur_v,
            ) == 1
        {
            if self.pool_ptr + 7 > POOL_SIZE {
                self.overflow(259, POOL_SIZE - self.init_pool_ptr);
            }
            self.str_pool[self.pool_ptr as usize] = 32;
            self.pool_ptr += 1;
            self.str_pool[self.pool_ptr as usize] = 48;
            self.pool_ptr += 1;
            self.str_pool[self.pool_ptr as usize] = 32;
            self.pool_ptr += 1;
            self.str_pool[self.pool_ptr as usize] = 48;
            self.pool_ptr += 1;
            self.str_pool[self.pool_ptr as usize] = 32;
            self.pool_ptr += 1;
            self.str_pool[self.pool_ptr as usize] = 99;
            self.pool_ptr += 1;
            self.str_pool[self.pool_ptr as usize] = 109;
            self.pool_ptr += 1;
            s = self.make_string();
            self.literal(s, 0, false);
        } else {
            self.pdf_error(1122, 1123);
        };
        self.flush_str(s);
    }
    /// §734
    pub fn pdf_out_save(&mut self, mut p: i32) {
        self.checkpdfsave(self.cur_h, self.cur_v);
        self.literal(113, 0, false);
    }
    /// §734
    pub fn pdf_out_restore(&mut self, mut p: i32) {
        self.checkpdfrestore(self.cur_h, self.cur_v);
        self.literal(81, 0, false);
    }
    /// §734
    pub fn pdf_special(&mut self, mut p: i32) {
        let mut old_setting: i32 = 0;
        let mut s: i32 = 0;
        let mut h: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        let mut old_mode: i32 = 0;
        old_setting = self.selector;
        self.selector = self.selector;
        if self.subtype(p) == 4 {
            q = self.get_avail();
            self.set_info(q, 637);
            r = self.get_avail();
            self.set_link(q, r);
            self.set_info(r, 619617);
            self.begin_token_list(q, INSERTED);
            self.begin_token_list(self.write_tokens(p), WRITE_TEXT);
            q = self.get_avail();
            self.set_info(q, 379);
            self.begin_token_list(q, INSERTED);
            old_mode = self.mode();
            self.set_mode(0);
            self.cur_cs = self.write_loc;
            q = self.scan_toks(false, true);
            self.get_token();
            if self.cur_tok != 619617 {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(264);
                self.print(1895);
                self.help_ptr = 2;
                self.help_line[1] = 1896;
                self.help_line[0] = 1416;
                self.error();
                loop {
                    self.get_token();
                    if self.cur_tok == 619617 {
                        break;
                    }
                };
            }
            self.set_mode(old_mode);
            self.end_token_list();
            h = self.def_ref;
        } else {
            h = self.write_tokens(p);
        };
        self.selector = NEW_STRING;
        self.show_token_list(self.link(h), 0, POOL_SIZE - self.pool_ptr);
        self.selector = old_setting;
        s = self.make_string();
        self.literal(s, 3, true);
        self.flush_str(s);
        if self.subtype(p) == 4 {
            self.flush_list(self.def_ref);
        }
    }
    /// Print tokens list `p`.
    ///
    /// §734
    pub fn pdf_print_toks(&mut self, mut p: i32) {
        let mut s: i32 = 0;
        s = self.tokens_to_string(p);
        if self.length(s) > 0 {
            self.pdf_print(s);
        }
        self.flush_str(s);
    }
    /// Print tokens list `p`.
    ///
    /// §734
    pub fn pdf_print_toks_ln(&mut self, mut p: i32) {
        let mut s: i32 = 0;
        s = self.tokens_to_string(p);
        if self.length(s) > 0 {
            self.pdf_print(s);
            if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_os_get_os_buf(1);
            } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                self.overflow(994, PDF_OP_BUF_SIZE);
            } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_flush();
            }
            ({
                if self.pdf_buf == 0 {
                    &mut self.pdf_op_buf
                } else {
                    &mut self.pdf_os_buf
                }
            })[self.pdf_ptr as usize] = 10;
            self.pdf_ptr += 1;
        }
        self.flush_str(s);
    }
    /// Write a raw PDF object.
    ///
    /// §779
    pub fn pdf_write_obj(&mut self, mut n: i32) {
        let mut s: i32 = 0;
        let mut f: PascalFile<u8> = zero();
        s = self.tokens_to_string(self.obj_obj_data(n));
        self.delete_token_ref(self.obj_obj_data(n));
        self.set_obj_obj_data(n, 0);
        if self.obj_obj_is_stream(n) > 0 {
            self.pdf_begin_dict(n, 0);
            if self.obj_obj_stream_attr(n) != 0 {
                self.pdf_print_toks_ln(self.obj_obj_stream_attr(n));
                self.delete_token_ref(self.obj_obj_stream_attr(n));
                self.set_obj_obj_stream_attr(n, 0);
            }
            self.pdf_begin_stream();
        } else {
            self.pdf_begin_obj(n, 1);
        };
        if self.obj_obj_is_file(n) > 0 {
            self.cur_name = s;
            self.cur_area = 347;
            self.cur_ext = 347;
            self.pack_file_name(self.cur_name, self.cur_area, self.cur_ext);
            if !(self.find_input() && self.b_open_in(&mut f)) {
                self.print_nl(264);
                self.print(s);
                self.print(1154);
                self.pdf_error(1155, 1156);
            }
            self.print(1059);
            self.print(s);
            if !f.eof() {
                while !f.eof() {
                    if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                        self.pdf_os_get_os_buf(1);
                    } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                        self.overflow(994, PDF_OP_BUF_SIZE);
                    } else if !self.pdf_os_mode
                        && 1 + self.pdf_ptr > self.pdf_buf_size
                    {
                        self.pdf_flush();
                    }
                    ({
                        if self.pdf_buf == 0 {
                            &mut self.pdf_op_buf
                        } else {
                            &mut self.pdf_os_buf
                        }
                    })[self.pdf_ptr as usize] = f.cur as i32 as u8;
                    self.pdf_ptr += 1;
                    f.get();
                }
                if !(self.obj_obj_is_stream(n) != 0) && self.pdf_ptr > 0
                    && ({
                        if self.pdf_buf == 0 {
                            &mut self.pdf_op_buf
                        } else {
                            &mut self.pdf_os_buf
                        }
                    })[(self.pdf_ptr - 1) as usize] as i32 != 10
                {
                    if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                        self.pdf_os_get_os_buf(1);
                    } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                        self.overflow(994, PDF_OP_BUF_SIZE);
                    } else if !self.pdf_os_mode
                        && 1 + self.pdf_ptr > self.pdf_buf_size
                    {
                        self.pdf_flush();
                    }
                    ({
                        if self.pdf_buf == 0 {
                            &mut self.pdf_op_buf
                        } else {
                            &mut self.pdf_os_buf
                        }
                    })[self.pdf_ptr as usize] = 10;
                    self.pdf_ptr += 1;
                }
            }
            self.print(1011);
            self.b_close(&mut f);
        } else if self.obj_obj_is_stream(n) > 0 {
            self.pdf_print(s);
        } else {
            self.pdf_print(s);
            if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_os_get_os_buf(1);
            } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                self.overflow(994, PDF_OP_BUF_SIZE);
            } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_flush();
            }
            ({
                if self.pdf_buf == 0 {
                    &mut self.pdf_op_buf
                } else {
                    &mut self.pdf_os_buf
                }
            })[self.pdf_ptr as usize] = 10;
            self.pdf_ptr += 1;
        };
        if self.obj_obj_is_stream(n) > 0 {
            self.pdf_end_stream();
        } else {
            self.pdf_end_obj();
        };
        self.flush_str(s);
    }
    /// §779
    pub fn flush_whatsit_node(&mut self, mut p: i32, mut s: i32) {
        self.set_type(p, WHATSIT_NODE);
        self.set_subtype(p, s);
        if self.link(p) != 0 {
            self.pdf_error(1157, 1158);
        }
        self.flush_node_list(p);
    }
    /// Write an image.
    ///
    /// §785
    pub fn pdf_write_image(&mut self, mut n: i32) {
        self.pdf_begin_dict(n, 0);
        if self.obj_ximage_attr(n) != 0 {
            self.pdf_print_toks_ln(self.obj_ximage_attr(n));
            self.delete_token_ref(self.obj_ximage_attr(n));
            self.set_obj_ximage_attr(n, 0);
        }
        if self.fixed_pdf_draftmode == 0 {
            self.write_image(self.obj_ximage_data(n));
        }
        self.delete_image(self.obj_ximage_data(n));
    }
    /// Prints a rect spec.
    ///
    /// §792
    pub fn pdf_print_rect_spec(&mut self, mut r: i32) {
        self.pdf_print_mag_bp(self.pdf_x(self.pdf_left(r)));
        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        ({
            if self.pdf_buf == 0 {
                &mut self.pdf_op_buf
            } else {
                &mut self.pdf_os_buf
            }
        })[self.pdf_ptr as usize] = 32;
        self.pdf_ptr += 1;
        self.pdf_print_mag_bp(self.pdf_origin_v - self.pdf_bottom(r));
        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        ({
            if self.pdf_buf == 0 {
                &mut self.pdf_op_buf
            } else {
                &mut self.pdf_os_buf
            }
        })[self.pdf_ptr as usize] = 32;
        self.pdf_ptr += 1;
        self.pdf_print_mag_bp(self.pdf_x(self.pdf_right(r)));
        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        ({
            if self.pdf_buf == 0 {
                &mut self.pdf_op_buf
            } else {
                &mut self.pdf_os_buf
            }
        })[self.pdf_ptr as usize] = 32;
        self.pdf_ptr += 1;
        self.pdf_print_mag_bp(self.pdf_origin_v - self.pdf_top(r));
    }
    /// Output an `hlist_node` box.
    ///
    /// The implementation of procedure `pdf_hlist_out` is similar to `hlist_out`.
    ///
    /// §736
    pub fn pdf_hlist_out(&mut self) {
        let mut base_line: i32 = 0;
        let mut left_edge: i32 = 0;
        let mut save_h: i32 = 0;
        let mut this_box: i32 = 0;
        let mut g_order: i32 = 0;
        let mut g_sign: i32 = 0;
        let mut p: i32 = 0;
        let mut leader_box: i32 = 0;
        let mut leader_wd: i32 = 0;
        let mut lx: i32 = 0;
        let mut outer_doing_leaders: bool = false;
        let mut edge: i32 = 0;
        let mut prev_p: i32 = 0;
        let mut glue_temp: f64 = 0.0;
        let mut cur_glue: f64 = 0.0;
        let mut cur_g: i32 = 0;
        let mut i: i32 = 0;
        cur_g = 0;
        cur_glue = 0.0;
        this_box = self.temp_ptr;
        g_order = self.glue_order(this_box);
        g_sign = self.glue_sign(this_box);
        p = self.list_ptr(this_box);
        self.cur_s += 1;
        base_line = self.cur_v;
        prev_p = this_box + LIST_OFFSET;
        if self.etex_ex() {
            self.temp_ptr = self.get_avail();
            self.set_info(self.temp_ptr, BEFORE);
            self.set_link(self.temp_ptr, self.lr_ptr);
            self.lr_ptr = self.temp_ptr;
            if self.box_lr(this_box) == DLIST {
                if self.cur_dir == RIGHT_TO_LEFT {
                    self.cur_dir = LEFT_TO_RIGHT;
                    self.cur_h -= self.width(this_box);
                } else {
                    self.set_subtype(this_box, 0);
                };
            }
            if self.cur_dir == RIGHT_TO_LEFT && self.box_lr(this_box) != REVERSED {
                save_h = self.cur_h;
                self.temp_ptr = p;
                p = self.new_kern(0);
                self.set_link(prev_p, p);
                self.cur_h = 0;
                let t0 = self.reverse(this_box, 0, &mut cur_g, &mut cur_glue);
                self.set_link(p, t0);
                self.set_width(p, -self.cur_h);
                self.cur_h = save_h;
                self.set_subtype(this_box, 1);
            }
        }
        left_edge = self.cur_h;
        for i1 in 1..=self.pdf_link_stack_ptr {
            i = i1;
            self.pdfassert(
                self.pdf_width(self.pdf_link_stack[(i - 1) as usize].link_node)
                    == -1073741824,
            );
            if self.pdf_link_stack[(i - 1) as usize].nesting_level == self.cur_s
                && self.gen_running_link
            {
                self.append_link(this_box, left_edge, base_line, i);
            }
        }
        while p != 0 {
            'l21_loop: loop {
                if self.is_char_node(p) {
                    loop {
                        self.f = self.type_(p);
                        self.c = self.subtype(p);
                        if self.is_valid_char(self.c) {
                            if self.pdf_font_type[self.f as usize] as i32
                                == NEW_FONT_TYPE
                            {
                                self.do_vf(self.f);
                            }
                            if self.pdf_font_type[self.f as usize] as i32
                                == VIRTUAL_FONT_TYPE
                            {
                                self.do_vf_packet(self.f, self.c);
                            } else {
                                self.pdf_begin_string(self.f);
                                self.pdf_print_char(self.f, self.c);
                                self.adv_char_width(self.f, self.c);
                            };
                        } else {
                            self.char_warning(self.f, self.c);
                        };
                        self.cur_h
                            += self
                                .font_info[(self.width_base[self.f as usize]
                                    + self
                                        .font_info[(self.char_base[self.f as usize] + self.c)
                                            as usize]
                                        .qqqq_b0()) as usize]
                                .int();
                        prev_p = self.link(prev_p);
                        p = self.link(p);
                        if !self.is_char_node(p) {
                            break;
                        }
                    };
                } else {
                    'l15: {
                        'l13: {
                            'l14: {
                                match self.type_(p) {
                                    HLIST_NODE | VLIST_NODE => {
                                        if self.list_ptr(p) == 0 {
                                            self.cur_h += self.width(p);
                                        } else {
                                            self.cur_v = base_line + self.shift_amount(p);
                                            self.temp_ptr = p;
                                            edge = self.cur_h + self.width(p);
                                            if self.cur_dir == RIGHT_TO_LEFT {
                                                self.cur_h = edge;
                                            }
                                            if self.type_(p) == VLIST_NODE {
                                                self.pdf_vlist_out();
                                            } else {
                                                self.pdf_hlist_out();
                                            };
                                            self.cur_h = edge;
                                            self.cur_v = base_line;
                                        };
                                    }
                                    RULE_NODE => {
                                        self.rule_ht = self.height(p);
                                        self.rule_dp = self.depth(p);
                                        self.rule_wd = self.width(p);
                                        break 'l14;
                                    }
                                    WHATSIT_NODE => {
                                        match self.subtype(p) {
                                            7 | 8 => {
                                                self.pdf_out_literal(p);
                                            }
                                            40 => {
                                                self.pdf_out_colorstack(p);
                                            }
                                            41 => {
                                                self.pdf_out_setmatrix(p);
                                            }
                                            42 => {
                                                self.pdf_out_save(p);
                                            }
                                            43 => {
                                                self.pdf_out_restore(p);
                                            }
                                            10 => {
                                                self.pdf_append_list_arg = self.pdf_obj_objnum(p);
                                                self.pdf_obj_list = self
                                                    .append_ptr(self.pdf_obj_list, self.pdf_append_list_arg);
                                            }
                                            12 => {
                                                self.cur_v = base_line;
                                                edge = self.cur_h;
                                                self.out_form(p);
                                                self.cur_h = edge + self.pdf_width(p);
                                                self.cur_v = base_line;
                                            }
                                            14 => {
                                                self.cur_v = base_line + self.pdf_depth(p);
                                                edge = self.cur_h;
                                                self.out_image(p);
                                                self.cur_h = edge + self.pdf_width(p);
                                                self.cur_v = base_line;
                                            }
                                            15 => {
                                                self.do_annot(p, this_box, left_edge, base_line);
                                            }
                                            16 => {
                                                self.do_link(p, this_box, left_edge, base_line);
                                            }
                                            17 => {
                                                self.end_link();
                                            }
                                            19 => {
                                                self.do_dest(p, this_box, left_edge, base_line);
                                            }
                                            20 => {
                                                self.do_thread(p, this_box, left_edge, base_line);
                                            }
                                            21 => {
                                                self.pdf_error(1836, 1945);
                                            }
                                            22 => {
                                                self.pdf_error(1836, 1946);
                                            }
                                            23 => {
                                                self.pdf_last_x_pos = self.cur_h;
                                                if self.is_shipping_page {
                                                    self.pdf_last_y_pos = self.cur_page_height - self.cur_v;
                                                } else {
                                                    self.pdf_last_y_pos = self.pdf_xform_height
                                                        + self.pdf_xform_depth - self.cur_v;
                                                };
                                            }
                                            SPECIAL_NODE | 4 => {
                                                self.pdf_special(p);
                                            }
                                            36 => {
                                                self.pdf_snapx_refpos = self.cur_h;
                                                self.pdf_snapy_refpos = self.cur_v;
                                            }
                                            38 | 37 => {}
                                            45 => {
                                                self.gen_faked_interword_space = true;
                                            }
                                            46 => {
                                                self.gen_faked_interword_space = false;
                                            }
                                            47 => {
                                                self.pdf_insert_fake_space();
                                            }
                                            48 => {
                                                self.gen_running_link = false;
                                            }
                                            49 => {
                                                self.gen_running_link = true;
                                            }
                                            _ => {
                                                self.out_what(p);
                                            }
                                        };
                                    }
                                    GLUE_NODE => {
                                        self.g = self.llink(p);
                                        self.rule_wd = self.width(self.g) - cur_g;
                                        if g_sign != NORMAL {
                                            if g_sign == STRETCHING {
                                                if self.type_(self.g) == g_order {
                                                    cur_glue = cur_glue + self.stretch(self.g) as f64;
                                                    glue_temp = self.glue_set(this_box) * cur_glue;
                                                    if glue_temp > 1000000000.0 {
                                                        glue_temp = 1000000000.0;
                                                    } else if glue_temp < -1000000000.0 {
                                                        glue_temp = -1000000000.0;
                                                    }
                                                    cur_g = round(glue_temp);
                                                }
                                            } else if self.subtype(self.g) == g_order {
                                                cur_glue = cur_glue - self.shrink(self.g) as f64;
                                                glue_temp = self.glue_set(this_box) * cur_glue;
                                                if glue_temp > 1000000000.0 {
                                                    glue_temp = 1000000000.0;
                                                } else if glue_temp < -1000000000.0 {
                                                    glue_temp = -1000000000.0;
                                                }
                                                cur_g = round(glue_temp);
                                            }
                                        }
                                        self.rule_wd += cur_g;
                                        if self.etex_ex() {
                                            if g_sign == STRETCHING && self.type_(self.g) == g_order
                                                || g_sign == SHRINKING && self.subtype(self.g) == g_order
                                            {
                                                if self.glue_ref_count(self.g) == 0 {
                                                    self.free_node(self.g, GLUE_SPEC_SIZE);
                                                } else {
                                                    self.set_glue_ref_count(
                                                        self.g,
                                                        self.glue_ref_count(self.g) - 1,
                                                    );
                                                };
                                                if self.subtype(p) < A_LEADERS {
                                                    self.set_type(p, KERN_NODE);
                                                    self.set_width(p, self.rule_wd);
                                                } else {
                                                    self.g = self.get_node(GLUE_SPEC_SIZE);
                                                    self.set_type(self.g, 4);
                                                    self.set_subtype(self.g, 4);
                                                    self.set_width(self.g, self.rule_wd);
                                                    self.set_stretch(self.g, 0);
                                                    self.set_shrink(self.g, 0);
                                                    self.set_llink(p, self.g);
                                                };
                                            }
                                        }
                                        if self.subtype(p) >= A_LEADERS {
                                            leader_box = self.rlink(p);
                                            if self.type_(leader_box) == RULE_NODE {
                                                self.rule_ht = self.height(leader_box);
                                                self.rule_dp = self.depth(leader_box);
                                                break 'l14;
                                            }
                                            leader_wd = self.width(leader_box);
                                            if leader_wd > 0 && self.rule_wd > 0 {
                                                self.rule_wd += 10;
                                                if self.cur_dir == RIGHT_TO_LEFT {
                                                    self.cur_h -= 10;
                                                }
                                                edge = self.cur_h + self.rule_wd;
                                                lx = 0;
                                                if self.subtype(p) == A_LEADERS {
                                                    save_h = self.cur_h;
                                                    self.cur_h = left_edge
                                                        + leader_wd * ((self.cur_h - left_edge) / leader_wd);
                                                    if self.cur_h < save_h {
                                                        self.cur_h += leader_wd;
                                                    }
                                                } else {
                                                    self.lq = self.rule_wd / leader_wd;
                                                    self.lr = self.rule_wd % leader_wd;
                                                    if self.subtype(p) == C_LEADERS {
                                                        self.cur_h += self.lr / 2;
                                                    } else {
                                                        lx = self.lr / (self.lq + 1);
                                                        self.cur_h += (self.lr - (self.lq - 1) * lx) / 2;
                                                    };
                                                };
                                                while self.cur_h + leader_wd <= edge {
                                                    self.cur_v = base_line + self.shift_amount(leader_box);
                                                    save_h = self.cur_h;
                                                    self.temp_ptr = leader_box;
                                                    if self.cur_dir == RIGHT_TO_LEFT {
                                                        self.cur_h += leader_wd;
                                                    }
                                                    outer_doing_leaders = self.doing_leaders;
                                                    self.doing_leaders = true;
                                                    if self.type_(leader_box) == VLIST_NODE {
                                                        self.pdf_vlist_out();
                                                    } else {
                                                        self.pdf_hlist_out();
                                                    };
                                                    self.doing_leaders = outer_doing_leaders;
                                                    self.cur_v = base_line;
                                                    self.cur_h = save_h + leader_wd + lx;
                                                }
                                                if self.cur_dir == RIGHT_TO_LEFT {
                                                    self.cur_h = edge;
                                                } else {
                                                    self.cur_h = edge - 10;
                                                };
                                                break 'l15;
                                            }
                                        }
                                        break 'l13;
                                    }
                                    MARGIN_KERN_NODE | KERN_NODE => {
                                        self.cur_h += self.width(p);
                                    }
                                    MATH_NODE => {
                                        if self.etex_ex() {
                                            if odd(self.subtype(p)) {
                                                if self.info(self.lr_ptr) == self.end_lr_type(p) {
                                                    self.temp_ptr = self.lr_ptr;
                                                    self.lr_ptr = self.link(self.temp_ptr);
                                                    self.set_link(self.temp_ptr, self.avail);
                                                    self.avail = self.temp_ptr;
                                                    self.dyn_used -= 1;
                                                } else if self.subtype(p) > L_CODE {
                                                    self.lr_problems += 1;
                                                }
                                            } else {
                                                self.temp_ptr = self.get_avail();
                                                self.set_info(self.temp_ptr, self.end_lr_type(p));
                                                self.set_link(self.temp_ptr, self.lr_ptr);
                                                self.lr_ptr = self.temp_ptr;
                                                if self.lr_dir(p) != self.cur_dir {
                                                    save_h = self.cur_h;
                                                    self.temp_ptr = self.link(p);
                                                    self.rule_wd = self.width(p);
                                                    self.free_node(p, SMALL_NODE_SIZE);
                                                    self.cur_dir = 1 - self.cur_dir;
                                                    p = self.new_edge(self.cur_dir, self.rule_wd);
                                                    self.set_link(prev_p, p);
                                                    self.cur_h = self.cur_h - left_edge + self.rule_wd;
                                                    let t4 = {
                                                        let t2 = self.new_edge(1 - self.cur_dir, 0);
                                                        let r3 = self
                                                            .reverse(this_box, t2, &mut cur_g, &mut cur_glue);
                                                        r3
                                                    };
                                                    self.set_link(p, t4);
                                                    self.set_edge_dist(p, self.cur_h);
                                                    self.cur_dir = 1 - self.cur_dir;
                                                    self.cur_h = save_h;
                                                    continue 'l21_loop;
                                                }
                                            };
                                            self.set_type(p, KERN_NODE);
                                        }
                                        self.cur_h += self.width(p);
                                    }
                                    LIGATURE_NODE => {
                                        self.mem[4999987] = self.mem[(p + 1) as usize];
                                        self.set_link(4999987, self.link(p));
                                        p = 4999987;
                                        continue 'l21_loop;
                                    }
                                    EDGE_NODE => {
                                        self.cur_h += self.width(p);
                                        left_edge = self.cur_h + self.edge_dist(p);
                                        self.cur_dir = self.subtype(p);
                                    }
                                    _ => {}
                                };
                                break 'l15;
                            };
                            if self.rule_ht == -1073741824 {
                                self.rule_ht = self.height(this_box);
                            }
                            if self.rule_dp == -1073741824 {
                                self.rule_dp = self.depth(this_box);
                            }
                            self.rule_ht += self.rule_dp;
                            if self.rule_ht > 0 && self.rule_wd > 0 {
                                self.cur_v = base_line + self.rule_dp;
                                self.pdf_set_rule(
                                    self.cur_h,
                                    self.cur_v,
                                    self.rule_wd,
                                    self.rule_ht,
                                );
                                self.cur_v = base_line;
                            }
                        };
                        self.cur_h += self.rule_wd;
                    };
                    prev_p = p;
                    p = self.link(p);
                };
                break 'l21_loop;
            };
        }
        if self.etex_ex() {
            while self.info(self.lr_ptr) != BEFORE {
                if self.info(self.lr_ptr) > L_CODE {
                    self.lr_problems += 10000;
                }
                self.temp_ptr = self.lr_ptr;
                self.lr_ptr = self.link(self.temp_ptr);
                self.set_link(self.temp_ptr, self.avail);
                self.avail = self.temp_ptr;
                self.dyn_used -= 1;
            }
            self.temp_ptr = self.lr_ptr;
            self.lr_ptr = self.link(self.temp_ptr);
            self.set_link(self.temp_ptr, self.avail);
            self.avail = self.temp_ptr;
            self.dyn_used -= 1;
            if self.box_lr(this_box) == DLIST {
                self.cur_dir = RIGHT_TO_LEFT;
            }
        }
        self.cur_s -= 1;
    }
    /// Output a `pdf_vlist_node` box.
    ///
    /// The `pdf_vlist_out` routine is similar to `pdf_hlist_out`, but a bit simpler.
    ///
    /// §745
    pub fn pdf_vlist_out(&mut self) {
        let mut left_edge: i32 = 0;
        let mut top_edge: i32 = 0;
        let mut save_v: i32 = 0;
        let mut this_box: i32 = 0;
        let mut g_order: i32 = 0;
        let mut g_sign: i32 = 0;
        let mut p: i32 = 0;
        let mut leader_box: i32 = 0;
        let mut leader_ht: i32 = 0;
        let mut lx: i32 = 0;
        let mut outer_doing_leaders: bool = false;
        let mut edge: i32 = 0;
        let mut glue_temp: f64 = 0.0;
        let mut cur_glue: f64 = 0.0;
        let mut cur_g: i32 = 0;
        cur_g = 0;
        cur_glue = 0.0;
        this_box = self.temp_ptr;
        g_order = self.glue_order(this_box);
        g_sign = self.glue_sign(this_box);
        p = self.list_ptr(this_box);
        self.cur_s += 1;
        left_edge = self.cur_h;
        self.cur_v -= self.height(this_box);
        top_edge = self.cur_v;
        if self.last_thread != 0 && self.pdf_thread_dp == -1073741824
            && self.pdf_thread_level == self.cur_s
        {
            self.append_thread(
                this_box,
                left_edge,
                top_edge + self.height(this_box),
            );
        }
        while p != 0 {
            'l15: {
                if self.is_char_node(p) {
                    self.confusion(1124);
                } else {
                    'l13: {
                        'l14: {
                            match self.type_(p) {
                                HLIST_NODE | VLIST_NODE => {
                                    if self.list_ptr(p) == 0 {
                                        self.cur_v = self.cur_v + self.height(p) + self.depth(p);
                                    } else {
                                        self.cur_v += self.height(p);
                                        save_v = self.cur_v;
                                        if self.cur_dir == RIGHT_TO_LEFT {
                                            self.cur_h = left_edge - self.shift_amount(p);
                                        } else {
                                            self.cur_h = left_edge + self.shift_amount(p);
                                        };
                                        self.temp_ptr = p;
                                        if self.type_(p) == VLIST_NODE {
                                            self.pdf_vlist_out();
                                        } else {
                                            self.pdf_hlist_out();
                                        };
                                        self.cur_v = save_v + self.depth(p);
                                        self.cur_h = left_edge;
                                    };
                                }
                                RULE_NODE => {
                                    self.rule_ht = self.height(p);
                                    self.rule_dp = self.depth(p);
                                    self.rule_wd = self.width(p);
                                    break 'l14;
                                }
                                WHATSIT_NODE => {
                                    match self.subtype(p) {
                                        7 | 8 => {
                                            self.pdf_out_literal(p);
                                        }
                                        40 => {
                                            self.pdf_out_colorstack(p);
                                        }
                                        41 => {
                                            self.pdf_out_setmatrix(p);
                                        }
                                        42 => {
                                            self.pdf_out_save(p);
                                        }
                                        43 => {
                                            self.pdf_out_restore(p);
                                        }
                                        10 => {
                                            self.pdf_append_list_arg = self.pdf_obj_objnum(p);
                                            self.pdf_obj_list = self
                                                .append_ptr(self.pdf_obj_list, self.pdf_append_list_arg);
                                        }
                                        12 => {
                                            self.cur_v += self.pdf_height(p);
                                            save_v = self.cur_v;
                                            self.cur_h = left_edge;
                                            self.out_form(p);
                                            self.cur_v = save_v + self.pdf_depth(p);
                                            self.cur_h = left_edge;
                                        }
                                        14 => {
                                            self.cur_v = self.cur_v + self.pdf_height(p)
                                                + self.pdf_depth(p);
                                            save_v = self.cur_v;
                                            self.cur_h = left_edge;
                                            self.out_image(p);
                                            self.cur_v = save_v;
                                            self.cur_h = left_edge;
                                        }
                                        15 => {
                                            self.do_annot(
                                                p,
                                                this_box,
                                                left_edge,
                                                top_edge + self.height(this_box),
                                            );
                                        }
                                        16 => {
                                            self.pdf_error(1836, 1943);
                                        }
                                        17 => {
                                            self.pdf_error(1836, 1944);
                                        }
                                        19 => {
                                            self.do_dest(
                                                p,
                                                this_box,
                                                left_edge,
                                                top_edge + self.height(this_box),
                                            );
                                        }
                                        20 | 21 => {
                                            self.do_thread(
                                                p,
                                                this_box,
                                                left_edge,
                                                top_edge + self.height(this_box),
                                            );
                                        }
                                        22 => {
                                            self.end_thread();
                                        }
                                        23 => {
                                            self.pdf_last_x_pos = self.cur_h;
                                            if self.is_shipping_page {
                                                self.pdf_last_y_pos = self.cur_page_height - self.cur_v;
                                            } else {
                                                self.pdf_last_y_pos = self.pdf_xform_height
                                                    + self.pdf_xform_depth - self.cur_v;
                                            };
                                        }
                                        SPECIAL_NODE | 4 => {
                                            self.pdf_special(p);
                                        }
                                        36 => {
                                            self.pdf_snapx_refpos = self.cur_h;
                                            self.pdf_snapy_refpos = self.cur_v;
                                        }
                                        38 => {
                                            self.do_snapy_comp(p, this_box);
                                        }
                                        37 => {
                                            self.do_snapy(p);
                                        }
                                        45 => {
                                            self.gen_faked_interword_space = true;
                                        }
                                        46 => {
                                            self.gen_faked_interword_space = false;
                                        }
                                        47 => {
                                            self.pdf_insert_fake_space();
                                        }
                                        48 => {
                                            self.gen_running_link = false;
                                        }
                                        49 => {
                                            self.gen_running_link = true;
                                        }
                                        _ => {
                                            self.out_what(p);
                                        }
                                    };
                                }
                                GLUE_NODE => {
                                    self.g = self.llink(p);
                                    self.rule_ht = self.width(self.g) - cur_g;
                                    if g_sign != NORMAL {
                                        if g_sign == STRETCHING {
                                            if self.type_(self.g) == g_order {
                                                cur_glue = cur_glue + self.stretch(self.g) as f64;
                                                glue_temp = self.glue_set(this_box) * cur_glue;
                                                if glue_temp > 1000000000.0 {
                                                    glue_temp = 1000000000.0;
                                                } else if glue_temp < -1000000000.0 {
                                                    glue_temp = -1000000000.0;
                                                }
                                                cur_g = round(glue_temp);
                                            }
                                        } else if self.subtype(self.g) == g_order {
                                            cur_glue = cur_glue - self.shrink(self.g) as f64;
                                            glue_temp = self.glue_set(this_box) * cur_glue;
                                            if glue_temp > 1000000000.0 {
                                                glue_temp = 1000000000.0;
                                            } else if glue_temp < -1000000000.0 {
                                                glue_temp = -1000000000.0;
                                            }
                                            cur_g = round(glue_temp);
                                        }
                                    }
                                    self.rule_ht += cur_g;
                                    if self.subtype(p) >= A_LEADERS {
                                        leader_box = self.rlink(p);
                                        if self.type_(leader_box) == RULE_NODE {
                                            self.rule_wd = self.width(leader_box);
                                            self.rule_dp = 0;
                                            break 'l14;
                                        }
                                        leader_ht = self.height(leader_box)
                                            + self.depth(leader_box);
                                        if leader_ht > 0 && self.rule_ht > 0 {
                                            self.rule_ht += 10;
                                            edge = self.cur_v + self.rule_ht;
                                            lx = 0;
                                            if self.subtype(p) == A_LEADERS {
                                                save_v = self.cur_v;
                                                self.cur_v = top_edge
                                                    + leader_ht * ((self.cur_v - top_edge) / leader_ht);
                                                if self.cur_v < save_v {
                                                    self.cur_v += leader_ht;
                                                }
                                            } else {
                                                self.lq = self.rule_ht / leader_ht;
                                                self.lr = self.rule_ht % leader_ht;
                                                if self.subtype(p) == C_LEADERS {
                                                    self.cur_v += self.lr / 2;
                                                } else {
                                                    lx = self.lr / (self.lq + 1);
                                                    self.cur_v += (self.lr - (self.lq - 1) * lx) / 2;
                                                };
                                            };
                                            while self.cur_v + leader_ht <= edge {
                                                if self.cur_dir == RIGHT_TO_LEFT {
                                                    self.cur_h = left_edge - self.shift_amount(leader_box);
                                                } else {
                                                    self.cur_h = left_edge + self.shift_amount(leader_box);
                                                };
                                                self.cur_v += self.height(leader_box);
                                                save_v = self.cur_v;
                                                self.temp_ptr = leader_box;
                                                outer_doing_leaders = self.doing_leaders;
                                                self.doing_leaders = true;
                                                if self.type_(leader_box) == VLIST_NODE {
                                                    self.pdf_vlist_out();
                                                } else {
                                                    self.pdf_hlist_out();
                                                };
                                                self.doing_leaders = outer_doing_leaders;
                                                self.cur_h = left_edge;
                                                self.cur_v = save_v - self.height(leader_box) + leader_ht
                                                    + lx;
                                            }
                                            self.cur_v = edge - 10;
                                            break 'l15;
                                        }
                                    }
                                    break 'l13;
                                }
                                KERN_NODE => {
                                    self.cur_v += self.width(p);
                                }
                                _ => {}
                            };
                            break 'l15;
                        };
                        if self.rule_wd == -1073741824 {
                            self.rule_wd = self.width(this_box);
                        }
                        self.rule_ht += self.rule_dp;
                        self.cur_v += self.rule_ht;
                        if self.rule_ht > 0 && self.rule_wd > 0 {
                            if self.cur_dir == RIGHT_TO_LEFT {
                                self.cur_h -= self.rule_wd;
                            }
                            self.pdf_set_rule(
                                self.cur_h,
                                self.cur_v,
                                self.rule_wd,
                                self.rule_ht,
                            );
                            self.cur_h = left_edge;
                        }
                        break 'l15;
                    };
                    self.cur_v += self.rule_ht;
                };
            };
            p = self.link(p);
        }
        self.cur_s -= 1;
    }
    /// `fix_pdfoutput` freezes `pdfoutput` when something has been written to
    /// the output.
    ///
    /// §754
    pub fn fix_pdfoutput(&mut self) {
        if !self.fixed_pdfoutput_set {
            self.fixed_pdfoutput = self.pdf_output();
            self.fixed_pdfoutput_set = true;
        } else if self.fixed_pdfoutput != self.pdf_output() {
            self.pdf_error(1004, 1125);
        }
        if self.fixed_pdfoutput_set {
            self.fix_pdf_draftmode();
        }
    }
    /// `fix_pdf_draftmode` freezes `pdfdraftmode` when something has been written to
    /// the output and also switches some things off when draftmode is on.
    ///
    /// §755
    pub fn fix_pdf_draftmode(&mut self) {
        if !self.fixed_pdf_draftmode_set {
            self.fixed_pdf_draftmode = self.pdf_draftmode();
            self.fixed_pdf_draftmode_set = true;
        } else if self.fixed_pdf_draftmode != self.pdf_draftmode() {
            self.pdf_error(1004, 1126);
        }
        if self.fixed_pdf_draftmode_set && self.fixed_pdf_draftmode > 0 {
            self.fixed_pdf_draftmode_set = true;
            self.set_pdf_compress_level(0);
            self.fixed_pdf_objcompresslevel = 0;
        }
    }
    /// `substr_of_str` is used in `pdf_ship_out` and `pdf_print_info`.
    ///
    /// §756
    pub fn substr_of_str(&mut self, mut s: i32, mut t: i32) -> bool {
        let mut ret: bool = false;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut kk: i32 = 0;
        k = self.str_start[t as usize];
        while k < self.str_start[(t + 1) as usize] - self.length(s) {
            'l22: {
                j = self.str_start[s as usize];
                kk = k;
                while j < self.str_start[(s + 1) as usize] {
                    if self.str_pool[j as usize] as i32
                        != self.str_pool[kk as usize] as i32
                    {
                        break 'l22;
                    }
                    j += 1;
                    kk += 1;
                }
                ret = true;
                return ret;
            };
            k += 1;
        }
        ret = false;
        ret
    }
    /// Output the box `p`.
    ///
    /// `pdf_ship_out` is used instead of `ship_out` to shipout a box to PDF
    /// output. If `shipping_page` is not set then the output will be a Form object,
    /// otherwise it will be a Page object.
    ///
    /// §757
    pub fn pdf_ship_out(&mut self, mut p: i32, mut shipping_page: bool) {
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut s: i32 = 0;
        let mut mediabox_given: bool = false;
        let mut save_font_list: i32 = 0;
        let mut save_obj_list: i32 = 0;
        let mut save_ximage_list: i32 = 0;
        let mut save_xform_list: i32 = 0;
        let mut save_image_procset: i32 = 0;
        let mut save_text_procset: i32 = 0;
        let mut pdf_last_resources: i32 = 0;
        'l30: {
            if self.tracing_output() > 0 {
                self.print_nl(347);
                self.print_ln();
                self.print(980);
            }
            if !self.init_pdf_output {
                self.check_pdfversion();
                self.prepare_mag();
                self.fixed_decimal_digits = self
                    .fix_int(self.pdf_decimal_digits(), 0, 4);
                self.min_bp_val = self
                    .divide_scaled(
                        self.one_hundred_bp,
                        self.ten_pow[(self.fixed_decimal_digits + 2) as usize],
                        0,
                    );
                if self.pdf_pk_resolution() == 0 {
                    self.set_pdf_pk_resolution(self.pk_dpi);
                }
                self.fixed_pk_resolution = self
                    .fix_int(self.pdf_pk_resolution(), 72, 8000);
                self.pk_scale_factor = self
                    .divide_scaled(
                        72,
                        self.fixed_pk_resolution,
                        5 + self.fixed_decimal_digits,
                    );
                self.set_job_id(self.year(), self.month(), self.day(), self.time());
                if self.pdf_unique_resname() > 0 && self.pdf_resname_prefix == 0 {
                    self.pdf_resname_prefix = self.get_resname_prefix();
                }
                self.init_pdf_output = true;
            }
            self.is_shipping_page = shipping_page;
            if shipping_page {
                if self.term_offset > MAX_PRINT_LINE - 9 {
                    self.print_ln();
                } else if self.term_offset > 0 || self.file_offset > 0 {
                    self.print_char(32);
                }
                self.print_char(91);
                j = 9;
                while self.count(j) == 0 && j > 0 {
                    j -= 1;
                }
                for i0 in 0..=j {
                    k = i0;
                    self.print_int(self.count(k));
                    if k < j {
                        self.print_char(46);
                    }
                }
                self.term_out.flush();
            }
            if self.tracing_output() > 0 {
                if shipping_page {
                    self.print_char(93);
                }
                self.begin_diagnostic();
                self.show_box(p);
                self.end_diagnostic(true);
            }
            if self.height(p) > 1073741823 || self.depth(p) > 1073741823
                || self.height(p) + self.depth(p) + self.v_offset() > 1073741823
                || self.width(p) + self.h_offset() > 1073741823
            {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(264);
                self.print(984);
                self.help_ptr = 2;
                self.help_line[1] = 985;
                self.help_line[0] = 986;
                self.error();
                if self.tracing_output() <= 0 {
                    self.begin_diagnostic();
                    self.print_nl(987);
                    self.show_box(p);
                    self.end_diagnostic(true);
                }
                break 'l30;
            }
            if self.height(p) + self.depth(p) + self.v_offset() > self.max_v {
                self.max_v = self.height(p) + self.depth(p) + self.v_offset();
            }
            if self.width(p) + self.h_offset() > self.max_h {
                self.max_h = self.width(p) + self.h_offset();
            }
            self.fix_pdfoutput();
            self.temp_ptr = p;
            self.prepare_mag();
            pdf_last_resources = self.pdf_new_objnum();
            self.pdf_page_group_val = 0;
            self.pdf_font_list = 0;
            self.pdf_obj_list = 0;
            self.pdf_xform_list = 0;
            self.pdf_ximage_list = 0;
            self.pdf_text_procset = false;
            self.pdf_image_procset = 0;
            if !shipping_page {
                self.pdf_xform_width = self.width(p);
                self.pdf_xform_height = self.height(p);
                self.pdf_xform_depth = self.depth(p);
                self.pdf_begin_dict(self.pdf_cur_form, 0);
                self.pdf_last_stream = self.pdf_cur_form;
                self.cur_v = self.height(p);
                self.cur_h = 0;
                self.pdf_origin_h = 0;
                self.pdf_origin_v = self.pdf_xform_height + self.pdf_xform_depth;
            } else {
                self.cur_h_offset = self.pdf_h_origin() + self.h_offset();
                self.cur_v_offset = self.pdf_v_origin() + self.v_offset();
                if self.pdf_page_width() != 0 {
                    self.cur_page_width = self.pdf_page_width();
                } else {
                    self.cur_page_width = self.width(p) + 2 * self.cur_h_offset;
                };
                if self.pdf_page_height() != 0 {
                    self.cur_page_height = self.pdf_page_height();
                } else {
                    self.cur_page_height = self.height(p) + self.depth(p)
                        + 2 * self.cur_v_offset;
                };
                self.pdf_last_page = self.get_obj(1, self.total_pages + 1, (0 != 0));
                self.set_obj_aux(self.pdf_last_page, 1);
                self.pdf_new_dict(0, 0, 0);
                self.pdf_last_stream = self.obj_ptr;
                self.cur_h = self.cur_h_offset;
                self.cur_v = self.height(p) + self.cur_v_offset;
                self.pdf_origin_h = 0;
                self.pdf_origin_v = self.cur_page_height;
                self.pdf_annot_list = 0;
                self.pdf_link_list = 0;
                self.pdf_dest_list = 0;
                self.pdf_bead_list = 0;
                self.last_thread = 0;
            };
            if !shipping_page {
                self.pdf_print(1127);
                if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                    self.pdf_os_get_os_buf(1);
                } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                    self.overflow(994, PDF_OP_BUF_SIZE);
                } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                    self.pdf_flush();
                }
                ({
                    if self.pdf_buf == 0 {
                        &mut self.pdf_op_buf
                    } else {
                        &mut self.pdf_os_buf
                    }
                })[self.pdf_ptr as usize] = 10;
                self.pdf_ptr += 1;
                self.pdf_print(1128);
                if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                    self.pdf_os_get_os_buf(1);
                } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                    self.overflow(994, PDF_OP_BUF_SIZE);
                } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                    self.pdf_flush();
                }
                ({
                    if self.pdf_buf == 0 {
                        &mut self.pdf_op_buf
                    } else {
                        &mut self.pdf_os_buf
                    }
                })[self.pdf_ptr as usize] = 10;
                self.pdf_ptr += 1;
                if self.obj_xform_attr(self.pdf_cur_form) != 0 {
                    self.pdf_print_toks_ln(self.obj_xform_attr(self.pdf_cur_form));
                    self.delete_token_ref(self.obj_xform_attr(self.pdf_cur_form));
                    self.set_obj_xform_attr(self.pdf_cur_form, 0);
                }
                self.pdf_print(1129);
                self.pdf_print(1042);
                self.pdf_print_bp(self.pdf_xform_width);
                if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                    self.pdf_os_get_os_buf(1);
                } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                    self.overflow(994, PDF_OP_BUF_SIZE);
                } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                    self.pdf_flush();
                }
                ({
                    if self.pdf_buf == 0 {
                        &mut self.pdf_op_buf
                    } else {
                        &mut self.pdf_os_buf
                    }
                })[self.pdf_ptr as usize] = 32;
                self.pdf_ptr += 1;
                self.pdf_print_bp(self.pdf_xform_height + self.pdf_xform_depth);
                self.pdf_print(93);
                if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                    self.pdf_os_get_os_buf(1);
                } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                    self.overflow(994, PDF_OP_BUF_SIZE);
                } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                    self.pdf_flush();
                }
                ({
                    if self.pdf_buf == 0 {
                        &mut self.pdf_op_buf
                    } else {
                        &mut self.pdf_os_buf
                    }
                })[self.pdf_ptr as usize] = 10;
                self.pdf_ptr += 1;
                self.pdf_print(1130);
                if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                    self.pdf_os_get_os_buf(1);
                } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                    self.overflow(994, PDF_OP_BUF_SIZE);
                } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                    self.pdf_flush();
                }
                ({
                    if self.pdf_buf == 0 {
                        &mut self.pdf_op_buf
                    } else {
                        &mut self.pdf_os_buf
                    }
                })[self.pdf_ptr as usize] = 10;
                self.pdf_ptr += 1;
                self.pdf_print(1131);
                if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                    self.pdf_os_get_os_buf(1);
                } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                    self.overflow(994, PDF_OP_BUF_SIZE);
                } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                    self.pdf_flush();
                }
                ({
                    if self.pdf_buf == 0 {
                        &mut self.pdf_op_buf
                    } else {
                        &mut self.pdf_os_buf
                    }
                })[self.pdf_ptr as usize] = 10;
                self.pdf_ptr += 1;
                self.pdf_indirect_ln(1132, pdf_last_resources);
            }
            self.pdf_begin_stream();
            if shipping_page {
                self.prepare_mag();
                if self.mag() != 1000 {
                    self.pdf_print_real(self.mag(), 3);
                    self.pdf_print(1133);
                    self.pdf_print_real(self.mag(), 3);
                    self.pdf_print(1134);
                    if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                        self.pdf_os_get_os_buf(1);
                    } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                        self.overflow(994, PDF_OP_BUF_SIZE);
                    } else if !self.pdf_os_mode
                        && 1 + self.pdf_ptr > self.pdf_buf_size
                    {
                        self.pdf_flush();
                    }
                    ({
                        if self.pdf_buf == 0 {
                            &mut self.pdf_op_buf
                        } else {
                            &mut self.pdf_os_buf
                        }
                    })[self.pdf_ptr as usize] = 10;
                    self.pdf_ptr += 1;
                }
            }
            self.pdfshipoutbegin(shipping_page);
            if shipping_page {
                self.pdf_out_colorstack_startpage();
            }
            if self.type_(p) == VLIST_NODE {
                self.pdf_vlist_out();
            } else {
                self.pdf_hlist_out();
            };
            if shipping_page {
                self.total_pages += 1;
            }
            self.cur_s = -1;
            self.pdf_end_text();
            self.pdfshipoutend(shipping_page);
            self.pdf_end_stream();
            if shipping_page {
                self.pdf_begin_dict(self.pdf_last_page, 1);
                self.pdf_print(1146);
                if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                    self.pdf_os_get_os_buf(1);
                } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                    self.overflow(994, PDF_OP_BUF_SIZE);
                } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                    self.pdf_flush();
                }
                ({
                    if self.pdf_buf == 0 {
                        &mut self.pdf_op_buf
                    } else {
                        &mut self.pdf_os_buf
                    }
                })[self.pdf_ptr as usize] = 10;
                self.pdf_ptr += 1;
                self.pdf_indirect_ln(1147, self.pdf_last_stream);
                self.pdf_indirect_ln(1132, pdf_last_resources);
                mediabox_given = false;
                if self.pdf_page_attr() != 0 {
                    s = self.tokens_to_string(self.pdf_page_attr());
                    mediabox_given = self.substr_of_str(1148, s);
                    self.flush_str(s);
                }
                if !mediabox_given {
                    self.pdf_print(1149);
                    self.pdf_print_mag_bp(self.cur_page_width);
                    if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                        self.pdf_os_get_os_buf(1);
                    } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                        self.overflow(994, PDF_OP_BUF_SIZE);
                    } else if !self.pdf_os_mode
                        && 1 + self.pdf_ptr > self.pdf_buf_size
                    {
                        self.pdf_flush();
                    }
                    ({
                        if self.pdf_buf == 0 {
                            &mut self.pdf_op_buf
                        } else {
                            &mut self.pdf_os_buf
                        }
                    })[self.pdf_ptr as usize] = 32;
                    self.pdf_ptr += 1;
                    self.pdf_print_mag_bp(self.cur_page_height);
                    self.pdf_print(93);
                    if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                        self.pdf_os_get_os_buf(1);
                    } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                        self.overflow(994, PDF_OP_BUF_SIZE);
                    } else if !self.pdf_os_mode
                        && 1 + self.pdf_ptr > self.pdf_buf_size
                    {
                        self.pdf_flush();
                    }
                    ({
                        if self.pdf_buf == 0 {
                            &mut self.pdf_op_buf
                        } else {
                            &mut self.pdf_os_buf
                        }
                    })[self.pdf_ptr as usize] = 10;
                    self.pdf_ptr += 1;
                }
                if self.pdf_page_attr() != 0 {
                    self.pdf_print_toks_ln(self.pdf_page_attr());
                }
                if self.total_pages % 6 == 1 {
                    self.pdf_create_obj(2, 6);
                    self.pdf_last_pages = self.obj_ptr;
                }
                self.pdf_indirect_ln(1151, self.pdf_last_pages);
                if self.pdf_page_group_val > 0 {
                    self.pdf_print(1150);
                    self.pdf_print_int(self.pdf_page_group_val);
                    self.pdf_print(1063);
                    if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                        self.pdf_os_get_os_buf(1);
                    } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                        self.overflow(994, PDF_OP_BUF_SIZE);
                    } else if !self.pdf_os_mode
                        && 1 + self.pdf_ptr > self.pdf_buf_size
                    {
                        self.pdf_flush();
                    }
                    ({
                        if self.pdf_buf == 0 {
                            &mut self.pdf_op_buf
                        } else {
                            &mut self.pdf_os_buf
                        }
                    })[self.pdf_ptr as usize] = 10;
                    self.pdf_ptr += 1;
                }
                if self.pdf_annot_list != 0 || self.pdf_link_list != 0 {
                    self.pdf_print(1152);
                    k = self.pdf_annot_list;
                    while k != 0 {
                        self.pdf_print_int(self.info(k));
                        self.pdf_print(1136);
                        k = self.link(k);
                    }
                    k = self.pdf_link_list;
                    while k != 0 {
                        self.pdf_print_int(self.info(k));
                        self.pdf_print(1136);
                        k = self.link(k);
                    }
                    self.pdf_print(93);
                    if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                        self.pdf_os_get_os_buf(1);
                    } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                        self.overflow(994, PDF_OP_BUF_SIZE);
                    } else if !self.pdf_os_mode
                        && 1 + self.pdf_ptr > self.pdf_buf_size
                    {
                        self.pdf_flush();
                    }
                    ({
                        if self.pdf_buf == 0 {
                            &mut self.pdf_op_buf
                        } else {
                            &mut self.pdf_os_buf
                        }
                    })[self.pdf_ptr as usize] = 10;
                    self.pdf_ptr += 1;
                }
                if self.pdf_bead_list != 0 {
                    k = self.pdf_bead_list;
                    self.pdf_print(1153);
                    while k != 0 {
                        self.pdf_print_int(self.info(k));
                        self.pdf_print(1136);
                        k = self.link(k);
                    }
                    self.pdf_print(93);
                    if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                        self.pdf_os_get_os_buf(1);
                    } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                        self.overflow(994, PDF_OP_BUF_SIZE);
                    } else if !self.pdf_os_mode
                        && 1 + self.pdf_ptr > self.pdf_buf_size
                    {
                        self.pdf_flush();
                    }
                    ({
                        if self.pdf_buf == 0 {
                            &mut self.pdf_op_buf
                        } else {
                            &mut self.pdf_os_buf
                        }
                    })[self.pdf_ptr as usize] = 10;
                    self.pdf_ptr += 1;
                }
                self.pdf_end_dict();
            }
            if self.pdf_obj_list != 0 {
                k = self.pdf_obj_list;
                while k != 0 {
                    if !self.is_obj_written(self.info(k)) {
                        self.pdf_write_obj(self.info(k));
                    }
                    k = self.link(k);
                }
            }
            if self.pdf_ximage_list != 0 {
                k = self.pdf_ximage_list;
                while k != 0 {
                    if !self.is_obj_written(self.info(k)) {
                        self.pdf_write_image(self.info(k));
                    }
                    k = self.link(k);
                }
            }
            if self.pdf_xform_list != 0 {
                k = self.pdf_xform_list;
                while k != 0 {
                    if !self.is_obj_written(self.info(k)) {
                        self.saved_pdf_cur_form = self.pdf_cur_form;
                        self.pdf_cur_form = self.info(k);
                        save_font_list = self.pdf_font_list;
                        save_obj_list = self.pdf_obj_list;
                        save_xform_list = self.pdf_xform_list;
                        save_ximage_list = self.pdf_ximage_list;
                        save_text_procset = (self.pdf_text_procset) as i32;
                        save_image_procset = self.pdf_image_procset;
                        self.pdf_font_list = 0;
                        self.pdf_obj_list = 0;
                        self.pdf_xform_list = 0;
                        self.pdf_ximage_list = 0;
                        self.pdf_text_procset = false;
                        self.pdf_image_procset = 0;
                        self.pdf_ship_out(
                            self.obj_xform_box(self.pdf_cur_form),
                            false,
                        );
                        self.pdf_cur_form = self.saved_pdf_cur_form;
                        self.pdf_font_list = save_font_list;
                        self.pdf_obj_list = save_obj_list;
                        self.pdf_xform_list = save_xform_list;
                        self.pdf_ximage_list = save_ximage_list;
                        self.pdf_text_procset = (save_text_procset != 0);
                        self.pdf_image_procset = save_image_procset;
                    }
                    k = self.link(k);
                }
            }
            if shipping_page {
                self.pdf_origin_h = 0;
                self.pdf_origin_v = self.cur_page_height;
                if self.pdf_annot_list != 0 {
                    k = self.pdf_annot_list;
                    while k != 0 {
                        i = self.obj_aux(self.info(k));
                        self.pdf_begin_dict(self.info(k), 1);
                        self.pdf_print(1159);
                        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                            self.pdf_os_get_os_buf(1);
                        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                            self.overflow(994, PDF_OP_BUF_SIZE);
                        } else if !self.pdf_os_mode
                            && 1 + self.pdf_ptr > self.pdf_buf_size
                        {
                            self.pdf_flush();
                        }
                        ({
                            if self.pdf_buf == 0 {
                                &mut self.pdf_op_buf
                            } else {
                                &mut self.pdf_os_buf
                            }
                        })[self.pdf_ptr as usize] = 10;
                        self.pdf_ptr += 1;
                        self.pdf_print_toks_ln(self.pdf_annot_data(i));
                        self.pdf_rectangle(
                            self.pdf_left(i),
                            self.pdf_top(i),
                            self.pdf_right(i),
                            self.pdf_bottom(i),
                        );
                        self.pdf_end_dict();
                        k = self.link(k);
                    }
                }
                if self.pdf_link_list != 0 {
                    k = self.pdf_link_list;
                    while k != 0 {
                        i = self.obj_aux(self.info(k));
                        self.pdf_begin_dict(self.info(k), 1);
                        self.pdf_print(1159);
                        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                            self.pdf_os_get_os_buf(1);
                        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                            self.overflow(994, PDF_OP_BUF_SIZE);
                        } else if !self.pdf_os_mode
                            && 1 + self.pdf_ptr > self.pdf_buf_size
                        {
                            self.pdf_flush();
                        }
                        ({
                            if self.pdf_buf == 0 {
                                &mut self.pdf_op_buf
                            } else {
                                &mut self.pdf_os_buf
                            }
                        })[self.pdf_ptr as usize] = 10;
                        self.pdf_ptr += 1;
                        if self.type_(self.pdf_link_action(i)) != 3 {
                            self.pdf_print(1160);
                            if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size
                            {
                                self.pdf_os_get_os_buf(1);
                            } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                                self.overflow(994, PDF_OP_BUF_SIZE);
                            } else if !self.pdf_os_mode
                                && 1 + self.pdf_ptr > self.pdf_buf_size
                            {
                                self.pdf_flush();
                            }
                            ({
                                if self.pdf_buf == 0 {
                                    &mut self.pdf_op_buf
                                } else {
                                    &mut self.pdf_os_buf
                                }
                            })[self.pdf_ptr as usize] = 10;
                            self.pdf_ptr += 1;
                        }
                        if self.pdf_link_attr(i) != 0 {
                            self.pdf_print_toks_ln(self.pdf_link_attr(i));
                        }
                        self.pdf_rectangle(
                            self.pdf_left(i),
                            self.pdf_top(i),
                            self.pdf_right(i),
                            self.pdf_bottom(i),
                        );
                        if self.type_(self.pdf_link_action(i)) != 3 {
                            self.pdf_print(1161);
                        }
                        self.write_action(self.pdf_link_action(i));
                        self.pdf_end_dict();
                        k = self.link(k);
                    }
                    k = self.pdf_link_list;
                    while k != 0 {
                        i = self.obj_aux(self.info(k));
                        if self.info(i) == 268435455 {
                            self.flush_whatsit_node(i, 16);
                        }
                        k = self.link(k);
                    }
                }
                if self.pdf_dest_list != 0 {
                    k = self.pdf_dest_list;
                    while k != 0 {
                        if self.is_obj_written(self.info(k)) {
                            self.pdf_error(1155, 1162);
                        } else {
                            i = self.obj_aux(self.info(k));
                            if self.pdf_dest_named_id(i) > 0
                                && self.pdf_dest_objnum(i) == 0
                            {
                                self.pdf_begin_dict(self.info(k), 1);
                                self.pdf_print(1163);
                            } else {
                                self.pdf_begin_obj(self.info(k), 1);
                            };
                            if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size
                            {
                                self.pdf_os_get_os_buf(1);
                            } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                                self.overflow(994, PDF_OP_BUF_SIZE);
                            } else if !self.pdf_os_mode
                                && 1 + self.pdf_ptr > self.pdf_buf_size
                            {
                                self.pdf_flush();
                            }
                            ({
                                if self.pdf_buf == 0 {
                                    &mut self.pdf_op_buf
                                } else {
                                    &mut self.pdf_os_buf
                                }
                            })[self.pdf_ptr as usize] = 91;
                            self.pdf_ptr += 1;
                            if self.pdf_dest_objnum(i) == 0 {
                                self.pdf_print_int(self.pdf_last_page);
                            } else {
                                self.pdf_print_int(self.pdf_dest_objnum(i));
                            };
                            self.pdf_print(1136);
                            match self.pdf_dest_type(i) {
                                0 => {
                                    self.pdf_print(1164);
                                    self.pdf_print_mag_bp(self.pdf_x(self.pdf_left(i)));
                                    if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size
                                    {
                                        self.pdf_os_get_os_buf(1);
                                    } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                                        self.overflow(994, PDF_OP_BUF_SIZE);
                                    } else if !self.pdf_os_mode
                                        && 1 + self.pdf_ptr > self.pdf_buf_size
                                    {
                                        self.pdf_flush();
                                    }
                                    ({
                                        if self.pdf_buf == 0 {
                                            &mut self.pdf_op_buf
                                        } else {
                                            &mut self.pdf_os_buf
                                        }
                                    })[self.pdf_ptr as usize] = 32;
                                    self.pdf_ptr += 1;
                                    self.pdf_print_mag_bp(self.pdf_origin_v - self.pdf_top(i));
                                    if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size
                                    {
                                        self.pdf_os_get_os_buf(1);
                                    } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                                        self.overflow(994, PDF_OP_BUF_SIZE);
                                    } else if !self.pdf_os_mode
                                        && 1 + self.pdf_ptr > self.pdf_buf_size
                                    {
                                        self.pdf_flush();
                                    }
                                    ({
                                        if self.pdf_buf == 0 {
                                            &mut self.pdf_op_buf
                                        } else {
                                            &mut self.pdf_os_buf
                                        }
                                    })[self.pdf_ptr as usize] = 32;
                                    self.pdf_ptr += 1;
                                    if self.pdf_dest_xyz_zoom(i) == 0 {
                                        self.pdf_print(1165);
                                    } else {
                                        self.pdf_print_int(self.pdf_dest_xyz_zoom(i) / 1000);
                                        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size
                                        {
                                            self.pdf_os_get_os_buf(1);
                                        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                                            self.overflow(994, PDF_OP_BUF_SIZE);
                                        } else if !self.pdf_os_mode
                                            && 1 + self.pdf_ptr > self.pdf_buf_size
                                        {
                                            self.pdf_flush();
                                        }
                                        ({
                                            if self.pdf_buf == 0 {
                                                &mut self.pdf_op_buf
                                            } else {
                                                &mut self.pdf_os_buf
                                            }
                                        })[self.pdf_ptr as usize] = 46;
                                        self.pdf_ptr += 1;
                                        self.pdf_print_int(self.pdf_dest_xyz_zoom(i) % 1000);
                                    };
                                }
                                1 => {
                                    self.pdf_print(1166);
                                }
                                2 => {
                                    self.pdf_print(1167);
                                    self.pdf_print_mag_bp(self.pdf_origin_v - self.pdf_top(i));
                                }
                                3 => {
                                    self.pdf_print(1168);
                                    self.pdf_print_mag_bp(self.pdf_x(self.pdf_left(i)));
                                }
                                4 => {
                                    self.pdf_print(1169);
                                }
                                5 => {
                                    self.pdf_print(1170);
                                    self.pdf_print_mag_bp(self.pdf_origin_v - self.pdf_top(i));
                                }
                                6 => {
                                    self.pdf_print(1171);
                                    self.pdf_print_mag_bp(self.pdf_x(self.pdf_left(i)));
                                }
                                7 => {
                                    self.pdf_print(1172);
                                    self.pdf_print_rect_spec(i);
                                }
                                _ => {
                                    self.pdf_error(1155, 1173);
                                }
                            };
                            self.pdf_print(93);
                            if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size
                            {
                                self.pdf_os_get_os_buf(1);
                            } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                                self.overflow(994, PDF_OP_BUF_SIZE);
                            } else if !self.pdf_os_mode
                                && 1 + self.pdf_ptr > self.pdf_buf_size
                            {
                                self.pdf_flush();
                            }
                            ({
                                if self.pdf_buf == 0 {
                                    &mut self.pdf_op_buf
                                } else {
                                    &mut self.pdf_os_buf
                                }
                            })[self.pdf_ptr as usize] = 10;
                            self.pdf_ptr += 1;
                            if self.pdf_dest_named_id(i) > 0
                                && self.pdf_dest_objnum(i) == 0
                            {
                                self.pdf_end_dict();
                            } else {
                                self.pdf_end_obj();
                            };
                        };
                        k = self.link(k);
                    }
                }
                if self.pdf_bead_list != 0 {
                    k = self.pdf_bead_list;
                    while k != 0 {
                        self.pdf_new_obj(0, 0, 1);
                        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                            self.pdf_os_get_os_buf(1);
                        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                            self.overflow(994, PDF_OP_BUF_SIZE);
                        } else if !self.pdf_os_mode
                            && 1 + self.pdf_ptr > self.pdf_buf_size
                        {
                            self.pdf_flush();
                        }
                        ({
                            if self.pdf_buf == 0 {
                                &mut self.pdf_op_buf
                            } else {
                                &mut self.pdf_os_buf
                            }
                        })[self.pdf_ptr as usize] = 91;
                        self.pdf_ptr += 1;
                        i = self.obj_bead_rect(self.info(k));
                        self.pdf_print_rect_spec(i);
                        if self.info(i) == 268435455 {
                            self.flush_whatsit_node(i, 21);
                        }
                        self.pdf_print(93);
                        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                            self.pdf_os_get_os_buf(1);
                        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                            self.overflow(994, PDF_OP_BUF_SIZE);
                        } else if !self.pdf_os_mode
                            && 1 + self.pdf_ptr > self.pdf_buf_size
                        {
                            self.pdf_flush();
                        }
                        ({
                            if self.pdf_buf == 0 {
                                &mut self.pdf_op_buf
                            } else {
                                &mut self.pdf_os_buf
                            }
                        })[self.pdf_ptr as usize] = 10;
                        self.pdf_ptr += 1;
                        self.set_obj_bead_rect(self.info(k), self.obj_ptr);
                        self.pdf_end_obj();
                        k = self.link(k);
                    }
                }
            }
            self.pdf_begin_dict(pdf_last_resources, 1);
            if shipping_page {
                if self.pdf_page_resources() != 0 {
                    self.pdf_print_toks_ln(self.pdf_page_resources());
                }
            } else if self.obj_xform_resources(self.pdf_cur_form) != 0 {
                self.pdf_print_toks_ln(self.obj_xform_resources(self.pdf_cur_form));
                self.delete_token_ref(self.obj_xform_resources(self.pdf_cur_form));
                self.set_obj_xform_resources(self.pdf_cur_form, 0);
            }
            if self.pdf_font_list != 0 {
                self.pdf_print(1135);
                k = self.pdf_font_list;
                while k != 0 {
                    self.pdf_print(1031);
                    if self.pdf_font_num[self.info(k) as usize] < 0 {
                        self.ff = -self.pdf_font_num[self.info(k) as usize];
                    } else {
                        self.ff = self.info(k);
                    };
                    self.pdf_print_int(self.ff);
                    if self.pdf_resname_prefix != 0 {
                        self.pdf_print(self.pdf_resname_prefix);
                    }
                    if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                        self.pdf_os_get_os_buf(1);
                    } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                        self.overflow(994, PDF_OP_BUF_SIZE);
                    } else if !self.pdf_os_mode
                        && 1 + self.pdf_ptr > self.pdf_buf_size
                    {
                        self.pdf_flush();
                    }
                    ({
                        if self.pdf_buf == 0 {
                            &mut self.pdf_op_buf
                        } else {
                            &mut self.pdf_os_buf
                        }
                    })[self.pdf_ptr as usize] = 32;
                    self.pdf_ptr += 1;
                    self.pdf_print_int(self.pdf_font_num[self.ff as usize]);
                    self.pdf_print(1136);
                    k = self.link(k);
                }
                self.pdf_print(1011);
                if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                    self.pdf_os_get_os_buf(1);
                } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                    self.overflow(994, PDF_OP_BUF_SIZE);
                } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                    self.pdf_flush();
                }
                ({
                    if self.pdf_buf == 0 {
                        &mut self.pdf_op_buf
                    } else {
                        &mut self.pdf_os_buf
                    }
                })[self.pdf_ptr as usize] = 10;
                self.pdf_ptr += 1;
                self.pdf_text_procset = true;
            }
            if self.pdf_xform_list != 0 || self.pdf_ximage_list != 0 {
                self.pdf_print(1137);
                k = self.pdf_xform_list;
                while k != 0 {
                    self.pdf_print(1138);
                    self.pdf_print_int(self.obj_info(self.info(k)));
                    if self.pdf_resname_prefix != 0 {
                        self.pdf_print(self.pdf_resname_prefix);
                    }
                    if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                        self.pdf_os_get_os_buf(1);
                    } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                        self.overflow(994, PDF_OP_BUF_SIZE);
                    } else if !self.pdf_os_mode
                        && 1 + self.pdf_ptr > self.pdf_buf_size
                    {
                        self.pdf_flush();
                    }
                    ({
                        if self.pdf_buf == 0 {
                            &mut self.pdf_op_buf
                        } else {
                            &mut self.pdf_os_buf
                        }
                    })[self.pdf_ptr as usize] = 32;
                    self.pdf_ptr += 1;
                    self.pdf_print_int(self.info(k));
                    self.pdf_print(1136);
                    k = self.link(k);
                }
                k = self.pdf_ximage_list;
                while k != 0 {
                    self.pdf_print(1139);
                    self.pdf_print_int(self.obj_info(self.info(k)));
                    if self.pdf_resname_prefix != 0 {
                        self.pdf_print(self.pdf_resname_prefix);
                    }
                    if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                        self.pdf_os_get_os_buf(1);
                    } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                        self.overflow(994, PDF_OP_BUF_SIZE);
                    } else if !self.pdf_os_mode
                        && 1 + self.pdf_ptr > self.pdf_buf_size
                    {
                        self.pdf_flush();
                    }
                    ({
                        if self.pdf_buf == 0 {
                            &mut self.pdf_op_buf
                        } else {
                            &mut self.pdf_os_buf
                        }
                    })[self.pdf_ptr as usize] = 32;
                    self.pdf_ptr += 1;
                    self.pdf_print_int(self.info(k));
                    self.pdf_print(1136);
                    self.update_image_procset(self.obj_ximage_data(self.info(k)));
                    k = self.link(k);
                }
                self.pdf_print(1011);
                if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                    self.pdf_os_get_os_buf(1);
                } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                    self.overflow(994, PDF_OP_BUF_SIZE);
                } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                    self.pdf_flush();
                }
                ({
                    if self.pdf_buf == 0 {
                        &mut self.pdf_op_buf
                    } else {
                        &mut self.pdf_os_buf
                    }
                })[self.pdf_ptr as usize] = 10;
                self.pdf_ptr += 1;
            }
            if self.pdf_omit_procset() < 0
                || self.pdf_omit_procset() == 0 && self.pdf_major_version() < 2
            {
                self.pdf_print(1140);
                if self.pdf_text_procset {
                    self.pdf_print(1141);
                }
                if self.check_image_b(self.pdf_image_procset) {
                    self.pdf_print(1142);
                }
                if self.check_image_c(self.pdf_image_procset) {
                    self.pdf_print(1143);
                }
                if self.check_image_i(self.pdf_image_procset) {
                    self.pdf_print(1144);
                }
                self.pdf_print(1145);
                if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                    self.pdf_os_get_os_buf(1);
                } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                    self.overflow(994, PDF_OP_BUF_SIZE);
                } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                    self.pdf_flush();
                }
                ({
                    if self.pdf_buf == 0 {
                        &mut self.pdf_op_buf
                    } else {
                        &mut self.pdf_os_buf
                    }
                })[self.pdf_ptr as usize] = 10;
                self.pdf_ptr += 1;
            }
            self.pdf_end_dict();
            self.flush_list(self.pdf_font_list);
            self.flush_list(self.pdf_obj_list);
            self.flush_list(self.pdf_xform_list);
            self.flush_list(self.pdf_ximage_list);
            if shipping_page {
                self.flush_list(self.pdf_annot_list);
                self.flush_list(self.pdf_link_list);
                self.flush_list(self.pdf_dest_list);
                self.flush_list(self.pdf_bead_list);
            }
        };
        if self.etex_ex() {
            if self.lr_problems > 0 {
                self.print_ln();
                self.print_nl(2006);
                self.print_int(self.lr_problems / 10000);
                self.print(2007);
                self.print_int(self.lr_problems % 10000);
                self.print(2008);
                self.lr_problems = 0;
                self.print_char(41);
                self.print_ln();
            }
            if self.lr_ptr != 0 || self.cur_dir != LEFT_TO_RIGHT {
                self.confusion(2010);
            }
        }
        if self.tracing_output() <= 0 && shipping_page {
            self.print_char(93);
        }
        self.dead_cycles = 0;
        self.term_out.flush();
        if self.tracing_stats() > 1 {
            self.print_nl(981);
            self.print_int(self.var_used);
            self.print_char(38);
            self.print_int(self.dyn_used);
            self.print_char(59);
        }
        self.flush_node_list(p);
        if self.tracing_stats() > 1 {
            self.print(982);
            self.print_int(self.var_used);
            self.print_char(38);
            self.print_int(self.dyn_used);
            self.print(983);
            self.print_int(self.hi_mem_min - self.lo_mem_max - 1);
            self.print_ln();
        }
    }
    /// Output the box `p`.
    ///
    /// Now we are ready to declare our new procedure `ship_out`.  It will call
    /// `pdf_ship_out` if the integer parameter `pdf_output` is positive; otherwise it
    /// will call `dvi_ship_out`, which is the TeX original `ship_out`.
    ///
    /// §798
    pub fn ship_out(&mut self, mut p: i32) {
        self.fix_pdfoutput();
        if self.pdf_output() > 0 {
            self.pdf_ship_out(p, true);
        } else {
            self.dvi_ship_out(p);
        };
    }
    /// Compare two pdf strings.
    ///
    /// Finishing the PDF output file.
    ///
    /// The following procedures sort the table of destination names.
    ///
    /// §800
    pub fn str_less_str(&mut self, mut s1: i32, mut s2: i32) -> bool {
        let mut ret: bool = false;
        let mut j1: i32 = 0;
        let mut j2: i32 = 0;
        let mut e1: i32 = 0;
        let mut e2: i32 = 0;
        let mut c1: i32 = 0;
        let mut c2: i32 = 0;
        j1 = self.str_start[s1 as usize];
        j2 = self.str_start[s2 as usize];
        e1 = j1 + self.length(s1);
        e2 = j2 + self.length(s2);
        while j1 < e1 && j2 < e2 {
            c1 = self.str_pool[j1 as usize] as i32;
            j1 += 1;
            if c1 == 92 && j1 < e1 {
                c1 = self.str_pool[j1 as usize] as i32;
                j1 += 1;
                if c1 >= 48 && c1 <= 55 {
                    c1 -= 48;
                    if j1 < e1 && self.str_pool[j1 as usize] as i32 >= 48
                        && self.str_pool[j1 as usize] as i32 <= 55
                    {
                        c1 = 8 * c1 + self.str_pool[j1 as usize] as i32 - 48;
                        j1 += 1;
                        if j1 < e1 && self.str_pool[j1 as usize] as i32 >= 48
                            && self.str_pool[j1 as usize] as i32 <= 55 && c1 < 32
                        {
                            c1 = 8 * c1 + self.str_pool[j1 as usize] as i32 - 48;
                            j1 += 1;
                        }
                    }
                } else {
                    match c1 {
                        98 => {
                            c1 = 8;
                        }
                        102 => {
                            c1 = 12;
                        }
                        110 => {
                            c1 = 10;
                        }
                        114 => {
                            c1 = 13;
                        }
                        116 => {
                            c1 = 9;
                        }
                        _ => {}
                    };
                };
            }
            c2 = self.str_pool[j2 as usize] as i32;
            j2 += 1;
            if c2 == 92 && j2 < e2 {
                c2 = self.str_pool[j2 as usize] as i32;
                j2 += 1;
                if c2 >= 48 && c2 <= 55 {
                    c2 -= 48;
                    if j2 < e2 && self.str_pool[j2 as usize] as i32 >= 48
                        && self.str_pool[j2 as usize] as i32 <= 55
                    {
                        c2 = 8 * c2 + self.str_pool[j2 as usize] as i32 - 48;
                        j2 += 1;
                        if j2 < e2 && self.str_pool[j2 as usize] as i32 >= 48
                            && self.str_pool[j2 as usize] as i32 <= 55 && c2 < 32
                        {
                            c2 = 8 * c2 + self.str_pool[j2 as usize] as i32 - 48;
                            j2 += 1;
                        }
                    }
                } else {
                    match c2 {
                        98 => {
                            c2 = 8;
                        }
                        102 => {
                            c2 = 12;
                        }
                        110 => {
                            c2 = 10;
                        }
                        114 => {
                            c2 = 13;
                        }
                        116 => {
                            c2 = 9;
                        }
                        _ => {}
                    };
                };
            }
            if c1 < c2 {
                ret = true;
                return ret;
            } else if c1 > c2 {
                ret = false;
                return ret;
            }
        }
        if j1 >= e1 && j2 < e2 {
            ret = true;
        } else {
            ret = false;
        };
        ret
    }
    /// Sorts `dest_names` by names.
    ///
    /// §800
    pub fn sort_dest_names(&mut self, mut l: i32, mut r: i32) {
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut s: i32 = 0;
        let mut e: DestNameEntry = zero();
        i = l;
        j = r;
        s = self.dest_names[((l + r) / 2) as usize].objname;
        loop {
            while self.str_less_str(self.dest_names[i as usize].objname, s) {
                i += 1;
            }
            while self.str_less_str(s, self.dest_names[j as usize].objname) {
                j -= 1;
            }
            if i <= j {
                e = self.dest_names[i as usize];
                self.dest_names[i as usize] = self.dest_names[j as usize];
                self.dest_names[j as usize] = e;
                i += 1;
                j -= 1;
            }
            if i > j {
                break;
            }
        };
        if l < j {
            self.sort_dest_names(l, j);
        }
        if i < r {
            self.sort_dest_names(i, r);
        }
    }
    /// Destinations that have been referenced but don’t exists have
    /// `obj_dest_ptr=null`. Leaving them undefined might cause troubles for
    /// PDF browsers, so we need to fix them.
    ///
    /// §802
    pub fn pdf_fix_dest(&mut self, mut k: i32) {
        if self.obj_aux(k) != 0 {
            return;
        }
        self.pdf_warning(1182, 347, true, false);
        if self.obj_info(k) < 0 {
            self.print(1183);
            self.print(-self.obj_info(k));
            self.print(125);
        } else {
            self.print(1184);
            self.print_int(self.obj_info(k));
        };
        self.print(1185);
        self.print_ln();
        self.print_ln();
        self.pdf_begin_obj(k, 1);
        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        ({
            if self.pdf_buf == 0 {
                &mut self.pdf_op_buf
            } else {
                &mut self.pdf_os_buf
            }
        })[self.pdf_ptr as usize] = 91;
        self.pdf_ptr += 1;
        self.pdf_print_int(self.head_tab[0]);
        self.pdf_print(1186);
        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        ({
            if self.pdf_buf == 0 {
                &mut self.pdf_op_buf
            } else {
                &mut self.pdf_os_buf
            }
        })[self.pdf_ptr as usize] = 10;
        self.pdf_ptr += 1;
        self.pdf_end_obj();
    }
    /// The same for structure destinations, except that there is no sensible default
    /// object to point to.
    ///
    /// §804
    pub fn pdf_fix_struct_dest(&mut self, mut k: i32) {
        if self.obj_aux(k) != 0 {
            return;
        }
        self.pdf_warning(1187, 347, false, false);
        if self.obj_info(k) < 0 {
            self.print(1183);
            self.print(-self.obj_info(k));
            self.print(125);
        } else {
            self.print(1184);
            self.print_int(self.obj_info(k));
        };
        self.print(1188);
        self.print_ln();
        self.print_ln();
    }
    /// Print info object.
    ///
    /// If the same keys in a dictionary are given several times, then it is not
    /// defined which value is chosen by an application.  Therefore the keys
    /// `/Producer` and `/Creator` are only set if the token list
    /// `pdf_info_toks` converted to a string does not contain these key strings.
    ///
    /// §814
    pub fn pdf_print_info(&mut self) {
        let mut s: i32 = 0;
        let mut creator_given: bool = false;
        let mut producer_given: bool = false;
        let mut creationdate_given: bool = false;
        let mut moddate_given: bool = false;
        let mut trapped_given: bool = false;
        self.pdf_new_dict(0, 0, 3);
        creator_given = false;
        producer_given = false;
        creationdate_given = false;
        moddate_given = false;
        trapped_given = false;
        if self.pdf_info_toks != 0 {
            s = self.tokens_to_string(self.pdf_info_toks);
            creator_given = self.substr_of_str(1206, s);
            producer_given = self.substr_of_str(1207, s);
            creationdate_given = self.substr_of_str(1208, s);
            moddate_given = self.substr_of_str(1209, s);
            trapped_given = self.substr_of_str(1210, s);
        }
        if !producer_given {
            self.pdf_print(1216);
            self.pdf_print_int(140 / 100);
            if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_os_get_os_buf(1);
            } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                self.overflow(994, PDF_OP_BUF_SIZE);
            } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_flush();
            }
            ({
                if self.pdf_buf == 0 {
                    &mut self.pdf_op_buf
                } else {
                    &mut self.pdf_os_buf
                }
            })[self.pdf_ptr as usize] = 46;
            self.pdf_ptr += 1;
            self.pdf_print_int(140 % 100);
            if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_os_get_os_buf(1);
            } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                self.overflow(994, PDF_OP_BUF_SIZE);
            } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_flush();
            }
            ({
                if self.pdf_buf == 0 {
                    &mut self.pdf_op_buf
                } else {
                    &mut self.pdf_os_buf
                }
            })[self.pdf_ptr as usize] = 46;
            self.pdf_ptr += 1;
            self.pdf_print(257);
            self.pdf_print(41);
            if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_os_get_os_buf(1);
            } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                self.overflow(994, PDF_OP_BUF_SIZE);
            } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_flush();
            }
            ({
                if self.pdf_buf == 0 {
                    &mut self.pdf_op_buf
                } else {
                    &mut self.pdf_os_buf
                }
            })[self.pdf_ptr as usize] = 10;
            self.pdf_ptr += 1;
        }
        if self.pdf_info_toks != 0 {
            if self.length(s) > 0 {
                self.pdf_print(s);
                if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                    self.pdf_os_get_os_buf(1);
                } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                    self.overflow(994, PDF_OP_BUF_SIZE);
                } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                    self.pdf_flush();
                }
                ({
                    if self.pdf_buf == 0 {
                        &mut self.pdf_op_buf
                    } else {
                        &mut self.pdf_os_buf
                    }
                })[self.pdf_ptr as usize] = 10;
                self.pdf_ptr += 1;
            }
            self.flush_str(s);
            self.delete_token_ref(self.pdf_info_toks);
            self.pdf_info_toks = 0;
        }
        if !creator_given {
            self.pdf_str_entry_ln(1211, 1212);
        }
        if self.pdf_info_omit_date() == 0 {
            if !creationdate_given {
                self.print_creation_date();
            }
            if !moddate_given {
                self.print_mod_date();
            }
        }
        if !trapped_given {
            self.pdf_print(1213);
            if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_os_get_os_buf(1);
            } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                self.overflow(994, PDF_OP_BUF_SIZE);
            } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_flush();
            }
            ({
                if self.pdf_buf == 0 {
                    &mut self.pdf_op_buf
                } else {
                    &mut self.pdf_os_buf
                }
            })[self.pdf_ptr as usize] = 10;
            self.pdf_ptr += 1;
        }
        if self.pdf_suppress_ptex_info() % 2 == 0 {
            if self.get_ptex_use_underscore() {
                self.pdf_str_entry_ln(1214, self.pdftex_banner);
            } else {
                self.pdf_str_entry_ln(1215, self.pdftex_banner);
            };
        }
        self.pdf_end_dict();
    }
}
