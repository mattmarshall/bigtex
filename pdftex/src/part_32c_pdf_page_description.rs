//! Part 32c: PDF page description
use super::*;
impl Tex {
    /// Convert `x`-coordinate from `DVI` to PDF.
    ///
    /// §698
    pub fn pdf_x(&self, p: i32) -> i32 {
        p - self.pdf_origin_h
    }
    /// Set the origin to `h`, `v`.
    ///
    /// Following procedures implement low-level subroutines to convert TeX
    /// internal structures to PDF page description.
    ///
    /// §699
    pub fn pdf_set_origin(&mut self, mut h: i32, mut v: i32) {
        if (h - self.pdf_origin_h).abs() >= self.min_bp_val
            || (v - self.pdf_origin_v).abs() >= self.min_bp_val
        {
            self.pdf_print(1022);
            self.pdf_print_bp(h - self.pdf_origin_h);
            self.pdf_origin_h += self.scaled_out;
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
            self.pdf_print_bp(self.pdf_origin_v - v);
            self.pdf_origin_v -= self.scaled_out;
            self.pdf_print(1023);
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
        self.pdf_h = self.pdf_origin_h;
        self.pdf_tj_start_h = self.pdf_h;
        self.pdf_v = self.pdf_origin_v;
    }
    /// Set the origin to `h`, `v` inside group.
    ///
    /// §699
    pub fn pdf_set_origin_temp(&mut self, mut h: i32, mut v: i32) {
        if (h - self.pdf_origin_h).abs() >= self.min_bp_val
            || (v - self.pdf_origin_v).abs() >= self.min_bp_val
        {
            self.pdf_print(1022);
            self.pdf_print_bp(h - self.pdf_origin_h);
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
            self.pdf_print_bp(self.pdf_origin_v - v);
            self.pdf_print(1023);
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
    }
    /// End the current string.
    ///
    /// §699
    pub fn pdf_end_string(&mut self) {
        if self.pdf_doing_string {
            self.pdf_print(1024);
            self.pdf_doing_string = false;
        }
    }
    /// End the current string, with new-line.
    ///
    /// §699
    pub fn pdf_end_string_nl(&mut self) {
        if self.pdf_doing_string {
            self.pdf_print(1024);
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
            self.pdf_doing_string = false;
        }
    }
    /// Return `pdf_font_expand_ratio[f]` if f is auto-expanded, 0 otherwise.
    ///
    /// §699
    pub fn get_font_auto_expand_ratio(&mut self, mut f: i32) -> i32 {
        let mut ret: i32 = 0;
        if self.pdf_font_auto_expand[f as usize] {
            ret = self.pdf_font_expand_ratio[f as usize];
        } else {
            ret = 0;
        };
        ret
    }
    /// Set the next starting point for text to `cur_h`, `cur_v`.
    ///
    /// §699
    pub fn pdf_set_text_pos(&mut self, mut v: i32, mut v_out: i32, mut f: i32) {
        let mut pdf_new_tm_a: i32 = 0;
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
        pdf_new_tm_a = self.get_font_auto_expand_ratio(f);
        if pdf_new_tm_a != 0 || pdf_new_tm_a == 0 && self.pdf_cur_tm_a != 0 {
            self.pdf_print_real(1000 + pdf_new_tm_a, 3);
            self.pdf_print(1025);
            self.pdf_print_bp(self.cur_h - self.pdf_origin_h);
            self.pdf_h = self.pdf_origin_h + self.scaled_out;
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
            self.pdf_print_bp(self.pdf_origin_v - self.cur_v);
            self.pdf_v = self.pdf_origin_v - self.scaled_out;
            self.pdf_print(1026);
            self.pdf_cur_tm_a = pdf_new_tm_a;
            self.pdfassert(self.pdf_cur_tm_a > -1000);
        } else {
            self.pdf_print_bp(self.cur_h - self.pdf_tj_start_h);
            self.pdf_h = self.pdf_tj_start_h + self.scaled_out;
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
            self.pdf_print_real(v, self.fixed_decimal_digits);
            self.pdf_v -= v_out;
            self.pdf_print(1027);
        };
        self.pdf_tj_start_h = self.pdf_h;
        self.pdf_delta_h = 0;
    }
    /// Mark `f` as a used font; set `font_used[f]`, `pdf_font_size[f]` and `pdf_font_num[f]`.
    ///
    /// §699
    pub fn pdf_use_font(&mut self, mut f: i32, mut fontnum: i32) {
        if self.divide_scaled(self.font_size[f as usize], self.one_hundred_bp, 6)
            != 0
        {}
        self.pdf_font_size[f as usize] = self.scaled_out;
        self.font_used[f as usize] = true;
        self.pdfassert(
            fontnum > 0 || fontnum < 0 && self.pdf_font_num[-fontnum as usize] > 0,
        );
        self.pdf_font_num[f as usize] = fontnum;
        if self.pdf_move_chars() > 0 {
            self.pdf_warning(0, 1028, true, true);
            self.set_pdf_move_chars(0);
        }
    }
    /// Create a font object.
    ///
    /// To set PDF font we need to find out fonts with the same name, because TeX can load the same font several times for various sizes. For such fonts we
    /// define only one font resource. The array `pdf_font_num` holds the object
    /// number of font resource. A negative value of an entry of `pdf_font_num`
    /// indicates that the corresponding font shares the font resource with the font.
    ///
    /// §700
    pub fn pdf_init_font(&mut self, mut f: i32) {
        let mut k: i32 = 0;
        let mut b: i32 = 0;
        let mut i: i32 = 0;
        self.pdfassert(!self.font_used[f as usize]);
        if self.pdf_font_auto_expand[f as usize]
            && self.pdf_font_blink[f as usize] as i32 != FONT_BASE
        {
            b = self.pdf_font_blink[f as usize] as i32;
            if !self.isscalable(b) {
                self.pdf_error(1029, 1030);
            }
            if !self.font_used[b as usize] {
                self.pdf_init_font(b);
            }
            self.pdf_font_map[f as usize] = self.pdf_font_map[b as usize];
        }
        if self.isscalable(f) {
            i = self.head_tab[2];
            while i != 0 {
                k = self.obj_info(i);
                if self.isscalable(k)
                    && self.pdf_font_map[k as usize] == self.pdf_font_map[f as usize]
                    && (self
                        .str_eq_str(
                            self.font_name[k as usize],
                            self.font_name[f as usize],
                        )
                        || self.pdf_font_auto_expand[f as usize]
                            && self.pdf_font_blink[f as usize] as i32 != FONT_BASE
                            && self
                                .str_eq_str(
                                    self.font_name[k as usize],
                                    self
                                        .font_name[self.pdf_font_blink[f as usize] as i32 as usize],
                                ))
                {
                    self.pdfassert(self.pdf_font_num[k as usize] != 0);
                    if self.pdf_font_num[k as usize] < 0 {
                        self.pdf_use_font(f, self.pdf_font_num[k as usize]);
                    } else {
                        self.pdf_use_font(f, -k);
                    };
                    return;
                }
                i = self.obj_link(i);
            }
        }
        self.pdf_create_obj(3, f);
        self.pdf_font_has_space_char[f as usize] = self.hasspacechar(f)
            && self
                .font_info[(self.width_base[f as usize]
                    + self
                        .font_info[(self.char_base[f as usize] + 32) as usize]
                        .qqqq_b0()) as usize]
                .int() > self.one_bp;
        self.pdf_use_font(f, self.obj_ptr);
    }
    /// §700
    pub fn pdf_init_font_cur_val(&mut self) {
        self.pdf_init_font(self.cur_val);
    }
    /// Set the actual font on PDF page.
    ///
    /// §700
    pub fn pdf_set_font(&mut self, mut f: i32) {
        let mut p: i32 = 0;
        let mut k: i32 = 0;
        'l40: {
            self.pdf_f = f;
            if !self.font_used[f as usize] {
                self.pdf_init_font(f);
            }
            if self.pdf_font_num[f as usize] < 0 {
                self.ff = -self.pdf_font_num[f as usize];
            } else {
                self.ff = f;
            };
            k = self.ff;
            p = self.pdf_font_list;
            while p != 0 {
                if self.pdf_font_num[self.info(p) as usize] < 0 {
                    self.ff = -self.pdf_font_num[self.info(p) as usize];
                } else {
                    self.ff = self.info(p);
                };
                if self.ff == k {
                    break 'l40;
                }
                p = self.link(p);
            }
            self.pdf_append_list_arg = f;
            self.pdf_font_list = self
                .append_ptr(self.pdf_font_list, self.pdf_append_list_arg);
        };
        if k == self.pdf_last_f && self.font_size[f as usize] == self.pdf_last_fs {
            return;
        }
        self.pdf_print(1031);
        self.pdf_print_int(k);
        if self.pdf_resname_prefix != 0 {
            self.pdf_print(self.pdf_resname_prefix);
        }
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
        let t0 = self
            .divide_scaled(self.font_size[f as usize], self.one_hundred_bp, 6);
        self.pdf_print_real(t0, 4);
        self.pdf_print(1032);
        self.pdf_last_f = k;
        self.pdf_last_fs = self.font_size[f as usize];
    }
    /// Begin a text section.
    ///
    /// §700
    pub fn pdf_begin_text(&mut self) {
        self.pdf_set_origin(0, self.cur_page_height);
        self.pdf_print(1033);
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
        self.pdf_doing_text = true;
        self.pdf_f = FONT_BASE;
        self.pdf_last_f = FONT_BASE;
        self.pdf_last_fs = 0;
        self.pdf_doing_string = false;
        self.pdf_cur_tm_a = 0;
    }
    /// §700
    pub fn pdf_read_dummy_font(&mut self) {
        if self.pdf_dummy_font == FONT_BASE {
            self.pdf_dummy_font = self
                .read_font_info(NULL_CS, self.pdf_space_font_name, 347, -1000);
            self.pdfmaplinesp();
            self.pdf_mark_char(self.pdf_dummy_font, 32);
        }
    }
    /// Insert an artificial interword space.
    ///
    /// §700
    pub fn pdf_insert_interword_space(&mut self) {
        self.pdf_read_dummy_font();
        self.pdf_set_font(self.pdf_dummy_font);
        self.pdf_print(1034);
    }
    /// Begin to draw a string.
    ///
    /// §700
    pub fn pdf_begin_string(&mut self, mut f: i32) {
        let mut s_out: i32 = 0;
        let mut v: i32 = 0;
        let mut v_out: i32 = 0;
        let mut s: i32 = 0;
        let mut must_end_string: bool = false;
        let mut must_insert_space: bool = false;
        let mut must_set_text_pos: bool = false;
        let mut move_looks_like_interword_space: bool = false;
        must_end_string = false;
        must_insert_space = false;
        must_set_text_pos = false;
        if !self.pdf_doing_text {
            self.pdf_begin_text();
            must_set_text_pos = true;
        }
        if !self.gen_faked_interword_space && self.pdf_f != f
            || self.gen_faked_interword_space
                && !(self.font_used[f as usize]
                    && self.font_used[self.pdf_f as usize])
        {
            self.pdf_end_string();
            self.pdf_set_font(f);
        }
        if self.pdf_cur_tm_a == 0 {
            s = self
                .divide_scaled(
                    self.cur_h - (self.pdf_tj_start_h + self.pdf_delta_h),
                    self.pdf_font_size[f as usize],
                    3,
                );
            s_out = self.scaled_out;
        } else {
            s = {
                let t0 = self
                    .round_xn_over_d(
                        self.cur_h - (self.pdf_tj_start_h + self.pdf_delta_h),
                        1000,
                        1000 + self.pdf_cur_tm_a,
                    );
                self.divide_scaled(t0, self.pdf_font_size[f as usize], 3)
            };
            if (s).abs() < 32768 {
                s_out = {
                    let t1 = self
                        .round_xn_over_d(
                            self.pdf_font_size[f as usize],
                            (s).abs(),
                            1000,
                        );
                    self.round_xn_over_d(t1, 1000 + self.pdf_cur_tm_a, 1000)
                };
                if s < 0 {
                    s_out = -s_out;
                }
            }
        };
        if (self.cur_v - self.pdf_v).abs() >= self.min_bp_val {
            v = self
                .divide_scaled(
                    self.pdf_v - self.cur_v,
                    self.one_hundred_bp,
                    self.fixed_decimal_digits + 2,
                );
            v_out = self.scaled_out;
        } else {
            v = 0;
            v_out = 0;
        };
        if !must_set_text_pos {
            must_set_text_pos = v != 0 || (s).abs() >= 32768
                || self.get_font_auto_expand_ratio(f) != self.pdf_cur_tm_a
                || self.get_font_auto_expand_ratio(f)
                    != self.get_font_auto_expand_ratio(self.pdf_f);
        }
        if must_set_text_pos {
            must_end_string = true;
        }
        move_looks_like_interword_space = self
            .font_info[(SPACE_CODE + self.param_base[f as usize]) as usize]
            .int() > self.one_bp
            && s_out
                > self
                    .font_info[(SPACE_CODE + self.param_base[f as usize]) as usize]
                    .int()
                    - self
                        .font_info[(SPACE_SHRINK_CODE + self.param_base[f as usize])
                            as usize]
                        .int() - self.one_bp / 10 && v == 0;
        if self.gen_faked_interword_space && move_looks_like_interword_space {
            must_insert_space = true;
        }
        if must_insert_space {
            if self.pdf_font_has_space_char[f as usize] && self.pdf_doing_string {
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
                self.adv_char_width(f, 32);
                s -= self.adv_char_width_s;
                s_out -= self.adv_char_width_s_out;
                self.pdf_mark_char(f, 32);
            } else {
                must_end_string = true;
            };
        }
        if must_end_string {
            self.pdf_end_string();
            if must_insert_space && !self.pdf_font_has_space_char[f as usize] {
                self.pdf_insert_interword_space();
            }
            self.pdf_set_font(f);
            self.pdf_set_text_pos(v, v_out, f);
            s = 0;
        }
        if self.gen_faked_interword_space && self.pdf_f != f {
            self.pdf_end_string();
            self.pdf_set_font(f);
        }
        if !self.pdf_doing_string {
            self.pdf_print(1035);
            if s == 0 {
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
                })[self.pdf_ptr as usize] = 40;
                self.pdf_ptr += 1;
            }
        }
        if s != 0 {
            if self.pdf_doing_string {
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
                })[self.pdf_ptr as usize] = 41;
                self.pdf_ptr += 1;
            }
            self.pdf_print_int(-s);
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
            })[self.pdf_ptr as usize] = 40;
            self.pdf_ptr += 1;
            self.pdf_delta_h += s_out;
        }
        self.pdf_doing_string = true;
    }
    /// §700
    pub fn pdf_insert_fake_space(&mut self) {
        let mut s: i32 = 0;
        s = (self.gen_faked_interword_space) as i32;
        self.gen_faked_interword_space = (0 != 0);
        self.pdf_read_dummy_font();
        self.pdf_begin_string(self.pdf_dummy_font);
        self.pdf_print(32);
        self.adv_char_width(self.pdf_dummy_font, 32);
        self.pdf_end_string_nl();
        self.gen_faked_interword_space = (s != 0);
    }
    /// End a text section.
    ///
    /// §700
    pub fn pdf_end_text(&mut self) {
        if self.pdf_doing_text {
            self.pdf_end_string_nl();
            self.pdf_print(1036);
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
            self.pdf_doing_text = false;
        }
    }
    /// Draw a rule.
    ///
    /// §700
    pub fn pdf_set_rule(&mut self, mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
        self.pdf_end_text();
        self.pdf_print(113);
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
        if h <= self.one_bp {
            self.pdf_set_origin_temp(x, (y as f64 - (h + 1) as f64 / 2.0) as i32);
            self.pdf_print(1037);
            self.pdf_print_bp(h);
            self.pdf_print(1038);
            self.pdf_print_bp(w);
            self.pdf_print(1039);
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
        } else if w <= self.one_bp {
            self.pdf_set_origin_temp((x as f64 + (w + 1) as f64 / 2.0) as i32, y);
            self.pdf_print(1037);
            self.pdf_print_bp(w);
            self.pdf_print(1040);
            self.pdf_print_bp(h);
            self.pdf_print(1041);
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
        } else {
            self.pdf_set_origin_temp(x, y);
            self.pdf_print(1042);
            self.pdf_print_bp(w);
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
            self.pdf_print_bp(h);
            self.pdf_print(1043);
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
        self.pdf_print(81);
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
    /// Output a rectangle specification to PDF file.
    ///
    /// §700
    pub fn pdf_rectangle(
        &mut self,
        mut left: i32,
        mut top: i32,
        mut right: i32,
        mut bottom: i32,
    ) {
        self.prepare_mag();
        self.pdf_print(1044);
        self.pdf_print_mag_bp(self.pdf_x(left));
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
        self.pdf_print_mag_bp(self.pdf_origin_v - bottom);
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
        self.pdf_print_mag_bp(self.pdf_x(right));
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
        self.pdf_print_mag_bp(self.pdf_origin_v - top);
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
    }
    /// §700
    pub fn slow_print_substr(&mut self, mut s: i32, mut max_len: i32) {
        let mut j: i32 = 0;
        if s >= self.str_ptr || s < 256 {
            self.print(s);
        } else {
            j = self.str_start[s as usize];
            while j < self.str_start[(s + 1) as usize]
                && j <= self.str_start[s as usize] + max_len
            {
                self.print(self.str_pool[j as usize] as i32);
                j += 1;
            }
        };
        if j < self.str_start[(s + 1) as usize] {
            self.print(279);
        }
    }
    /// §700
    pub fn literal(&mut self, mut s: i32, mut literal_mode: i32, mut warn: bool) {
        let mut j: i32 = 0;
        j = self.str_start[s as usize];
        if literal_mode == 3 {
            if !(self.str_in_str(s, 1045, 0) || self.str_in_str(s, 1046, 0)) {
                if warn
                    && !(self.str_in_str(s, 1047, 0) || self.str_in_str(s, 1048, 0)
                        || self.length(s) == 0)
                {
                    self.print_nl(1049);
                    self.print_nl(1050);
                    self.slow_print_substr(s, 64);
                    self.print_ln();
                }
                return;
            }
            j += self.length(1045);
            if self.str_in_str(s, 1051, self.length(1045)) {
                j += self.length(1051);
                literal_mode = 2;
            } else if self.str_in_str(s, 1052, self.length(1045)) {
                j += self.length(1052);
                literal_mode = 1;
            } else {
                literal_mode = 0;
            };
        }
        match literal_mode {
            0 => {
                self.pdf_end_text();
                self.pdf_set_origin(self.cur_h, self.cur_v);
            }
            1 => {
                self.pdf_end_text();
            }
            2 => {
                self.pdf_end_string_nl();
            }
            _ => {
                self.confusion(1053);
            }
        };
        while j < self.str_start[(s + 1) as usize] {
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
            })[self.pdf_ptr as usize] = self.str_pool[j as usize] as i32 as u8;
            self.pdf_ptr += 1;
            j += 1;
        }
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
}
