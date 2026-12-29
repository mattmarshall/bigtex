//! Part 32e: Font processing
//!
//! # §710
//!
//! As pdfTeX should also act as a back-end driver,
//! it needs to support virtual fonts too. Information about virtual fonts can be
//! found in the source of some `DVI`-related programs.
//!
//! Whenever we want to write out a character in a font to PDF output, we
//! should check whether the used font is a new (has not been used yet),
//! virtual or real font. The array `pdf_font_type` holds a flag of each used
//! font. After initialization the flag of each font is set to `new_font_type`.
//! The first time a character of a font is written out, pdfTeX looks for
//! the corresponding virtual font. If the corresponding virtual font exists, then
//! the font type is set to `virtual_font_type`; otherwise it will be set to
//! `real_font_type`. `subst_font_type` indicates fonts that have been substituted
//! during adjusting spacing. Such fonts are linked via the `pdf_font_elink` array.
//!
//! # §714
//!
//! We need to hold information about used characters in each font for partial
//! downloading.
//!
//! # §717
//!
//! Here we implement reading information from `VF` file.
//!
//! # §728
//!
//! The `do_vf_packet` procedure is called in order to interpret the
//! character packet for a virtual character. Such a packet may contain the
//! instruction to typeset a character from the same or an other virtual
//! font; in such cases `do_vf_packet` calls itself recursively. The
//! recursion level, i.e., the number of times this has happened, is kept
//! in the global variable `vf_cur_s` and should not exceed `vf_max_recursion`.
//!
//! # §733
//!
//! The following code typesets a character to PDF output.
use super::*;
/// `VF` files shouldn’t recurse beyond this level.
///
/// §728
pub const VF_MAX_RECURSION: i32 = 10;
/// `DVI` files shouldn’t `push` beyond this depth.
///
/// §728
pub const VF_STACK_SIZE: i32 = 100;
/// `VF` command for general character packet.
///
/// §717
pub const LONG_CHAR: i32 = 242;
/// New font (has not been used yet).
///
/// §710
pub const NEW_FONT_TYPE: i32 = 0;
/// Typeset a character.
///
/// §717
pub const PUT1: i32 = 133;
/// Real font.
///
/// §710
pub const REAL_FONT_TYPE: i32 = 2;
/// Identifies `VF` files.
///
/// §717
pub const VF_ID: i32 = 202;
/// Max length of character packet in `VF` file.
///
/// §717
pub const VF_MAX_PACKET_LENGTH: i32 = 10000;
/// Virtual font.
///
/// §710
pub const VIRTUAL_FONT_TYPE: i32 = 1;
impl Tex {
    /// §717
    pub fn tmp_b0(&self) -> i32 {
        self.tmp_w.qqqq_b0()
    }
    /// §717
    pub fn set_tmp_b0(&mut self, v: i32) {
        self.tmp_w.set_qqqq_b0(v);
    }
    /// §717
    pub fn tmp_b1(&self) -> i32 {
        self.tmp_w.qqqq_b1()
    }
    /// §717
    pub fn set_tmp_b1(&mut self, v: i32) {
        self.tmp_w.set_qqqq_b1(v);
    }
    /// §717
    pub fn tmp_b2(&self) -> i32 {
        self.tmp_w.qqqq_b2()
    }
    /// §717
    pub fn set_tmp_b2(&mut self, v: i32) {
        self.tmp_w.set_qqqq_b2(v);
    }
    /// §717
    pub fn tmp_b3(&self) -> i32 {
        self.tmp_w.qqqq_b3()
    }
    /// §717
    pub fn set_tmp_b3(&mut self, v: i32) {
        self.tmp_w.set_qqqq_b3(v);
    }
    /// §717
    pub fn tmp_int(&self) -> i32 {
        self.tmp_w.int()
    }
    /// §717
    pub fn set_tmp_int(&mut self, v: i32) {
        self.tmp_w.set_int(v);
    }
    /// Here come some subroutines to deal with expanded fonts for HZ-algorithm.
    ///
    /// §712
    pub fn set_tag_code(&mut self, mut f: i32, mut c: i32, mut i: i32) {
        let mut fixedi: i32 = 0;
        if self.font_bc[f as usize] as i32 <= c
            && c <= self.font_ec[f as usize] as i32
            && self.font_info[(self.char_base[f as usize] + c) as usize].qqqq_b0()
                > MIN_QUARTERWORD
        {
            fixedi = (self.fix_int(i, -7, 0)).abs();
            if fixedi >= 4 {
                if self
                    .font_info[(self.char_base[f as usize] + c) as usize]
                    .qqqq_b2() % 4 == EXT_TAG
                {
                    self.font_info[(self.char_base[f as usize] + c) as usize]
                        .set_qqqq_b2(
                            self
                                .font_info[(self.char_base[f as usize] + c) as usize]
                                .qqqq_b2() - EXT_TAG,
                        );
                }
                fixedi -= 4;
            }
            if fixedi >= 2 {
                if self
                    .font_info[(self.char_base[f as usize] + c) as usize]
                    .qqqq_b2() % 4 == LIST_TAG
                {
                    self.font_info[(self.char_base[f as usize] + c) as usize]
                        .set_qqqq_b2(
                            self
                                .font_info[(self.char_base[f as usize] + c) as usize]
                                .qqqq_b2() - LIST_TAG,
                        );
                }
                fixedi -= 2;
            }
            if fixedi >= 1 {
                if self
                    .font_info[(self.char_base[f as usize] + c) as usize]
                    .qqqq_b2() % 4 == LIG_TAG
                {
                    self.font_info[(self.char_base[f as usize] + c) as usize]
                        .set_qqqq_b2(
                            self
                                .font_info[(self.char_base[f as usize] + c) as usize]
                                .qqqq_b2() - LIG_TAG,
                        );
                }
            }
        }
    }
    /// §712
    pub fn set_no_ligatures(&mut self, mut f: i32) {
        let mut c: i32 = 0;
        for i0 in self.font_bc[f as usize] as i32..=self.font_ec[f as usize] as i32 {
            c = i0;
            if self.font_info[(self.char_base[f as usize] + c) as usize].qqqq_b0()
                > MIN_QUARTERWORD
            {
                if self
                    .font_info[(self.char_base[f as usize] + c) as usize]
                    .qqqq_b2() % 4 == LIG_TAG
                {
                    self.font_info[(self.char_base[f as usize] + c) as usize]
                        .set_qqqq_b2(
                            self
                                .font_info[(self.char_base[f as usize] + c) as usize]
                                .qqqq_b2() - LIG_TAG,
                        );
                }
            }
        }
    }
    /// §712
    pub fn init_font_base(&mut self, mut v: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        i = self.pdf_get_mem(256);
        for i0 in 0..=255 {
            j = i0;
            self.pdf_mem[(i + j) as usize] = v;
        }
        ret = i;
        ret
    }
    /// §712
    pub fn set_lp_code(&mut self, mut f: i32, mut c: i32, mut i: i32) {
        if self.pdf_font_lp_base[f as usize] == 0 {
            self.pdf_font_lp_base[f as usize] = self.init_font_base(0);
        }
        self.pdf_mem[(self.pdf_font_lp_base[f as usize] + c) as usize] = self
            .fix_int(i, -1000, 1000);
    }
    /// §712
    pub fn set_rp_code(&mut self, mut f: i32, mut c: i32, mut i: i32) {
        if self.pdf_font_rp_base[f as usize] == 0 {
            self.pdf_font_rp_base[f as usize] = self.init_font_base(0);
        }
        self.pdf_mem[(self.pdf_font_rp_base[f as usize] + c) as usize] = self
            .fix_int(i, -1000, 1000);
    }
    /// §712
    pub fn set_ef_code(&mut self, mut f: i32, mut c: i32, mut i: i32) {
        if self.pdf_font_ef_base[f as usize] == 0 {
            self.pdf_font_ef_base[f as usize] = self.init_font_base(1000);
        }
        self.pdf_mem[(self.pdf_font_ef_base[f as usize] + c) as usize] = self
            .fix_int(i, 0, 1000);
    }
    /// §712
    pub fn set_kn_bs_code(&mut self, mut f: i32, mut c: i32, mut i: i32) {
        if self.pdf_font_kn_bs_base[f as usize] == 0 {
            self.pdf_font_kn_bs_base[f as usize] = self.init_font_base(0);
        }
        self.pdf_mem[(self.pdf_font_kn_bs_base[f as usize] + c) as usize] = self
            .fix_int(i, -1000, 1000);
    }
    /// §712
    pub fn set_st_bs_code(&mut self, mut f: i32, mut c: i32, mut i: i32) {
        if self.pdf_font_st_bs_base[f as usize] == 0 {
            self.pdf_font_st_bs_base[f as usize] = self.init_font_base(0);
        }
        self.pdf_mem[(self.pdf_font_st_bs_base[f as usize] + c) as usize] = self
            .fix_int(i, -1000, 1000);
    }
    /// §712
    pub fn set_sh_bs_code(&mut self, mut f: i32, mut c: i32, mut i: i32) {
        if self.pdf_font_sh_bs_base[f as usize] == 0 {
            self.pdf_font_sh_bs_base[f as usize] = self.init_font_base(0);
        }
        self.pdf_mem[(self.pdf_font_sh_bs_base[f as usize] + c) as usize] = self
            .fix_int(i, -1000, 1000);
    }
    /// §712
    pub fn set_kn_bc_code(&mut self, mut f: i32, mut c: i32, mut i: i32) {
        if self.pdf_font_kn_bc_base[f as usize] == 0 {
            self.pdf_font_kn_bc_base[f as usize] = self.init_font_base(0);
        }
        self.pdf_mem[(self.pdf_font_kn_bc_base[f as usize] + c) as usize] = self
            .fix_int(i, -1000, 1000);
    }
    /// §712
    pub fn set_kn_ac_code(&mut self, mut f: i32, mut c: i32, mut i: i32) {
        if self.pdf_font_kn_ac_base[f as usize] == 0 {
            self.pdf_font_kn_ac_base[f as usize] = self.init_font_base(0);
        }
        self.pdf_mem[(self.pdf_font_kn_ac_base[f as usize] + c) as usize] = self
            .fix_int(i, -1000, 1000);
    }
    /// Adjust the interword glue `g` after a character `p`.
    ///
    /// §712
    pub fn adjust_interword_glue(&mut self, mut p: i32, mut g: i32) {
        let mut kn: i32 = 0;
        let mut st: i32 = 0;
        let mut sh: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        let mut c: i32 = 0;
        let mut f: i32 = 0;
        if !(!self.is_char_node(g) && self.type_(g) == GLUE_NODE) {
            self.pdf_warning(1066, 1067, true, true);
            return;
        }
        c = 256;
        if self.is_char_node(p) {
            c = self.subtype(p);
            f = self.type_(p);
        } else if self.type_(p) == LIGATURE_NODE {
            c = self.subtype(p + 1);
            f = self.type_(p + 1);
        } else if self.type_(p) == KERN_NODE && self.subtype(p) == AUTO_KERN
            && self.save_tail != 0
        {
            r = self.save_tail;
            while self.link(r) != 0 && self.link(r) != p {
                r = self.link(r);
            }
            if self.link(r) == p {
                if self.is_char_node(r) {
                    c = self.subtype(r);
                    f = self.type_(r);
                } else if self.type_(r) == LIGATURE_NODE {
                    c = self.subtype(r + 1);
                    f = self.type_(r + 1);
                }
            }
        }
        if c == 256 {
            return;
        }
        kn = self.get_kn_bs_code(f, c);
        st = self.get_st_bs_code(f, c);
        sh = self.get_sh_bs_code(f, c);
        if kn != 0 || st != 0 || sh != 0 {
            q = self.new_spec(self.llink(g));
            self.delete_glue_ref(self.llink(g));
            let t0 = self.width(q)
                + self
                    .round_xn_over_d(
                        self
                            .font_info[(QUAD_CODE + self.param_base[f as usize])
                                as usize]
                            .int(),
                        kn,
                        1000,
                    );
            self.set_width(q, t0);
            let t1 = self.stretch(q)
                + self
                    .round_xn_over_d(
                        self
                            .font_info[(QUAD_CODE + self.param_base[f as usize])
                                as usize]
                            .int(),
                        st,
                        1000,
                    );
            self.set_stretch(q, t1);
            let t2 = self.shrink(q)
                + self
                    .round_xn_over_d(
                        self
                            .font_info[(QUAD_CODE + self.param_base[f as usize])
                                as usize]
                            .int(),
                        sh,
                        1000,
                    );
            self.set_shrink(q, t2);
            self.set_llink(g, q);
        }
    }
    /// Return a pointer to an auto kern node, or `null`.
    ///
    /// §712
    pub fn get_auto_kern(&mut self, mut f: i32, mut l: i32, mut r: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut tmp_w: i32 = 0;
        let mut k: i32 = 0;
        let mut p: i32 = 0;
        self.pdfassert(l >= 0 && r >= 0);
        ret = 0;
        if self.pdf_append_kern() <= 0 && self.pdf_prepend_kern() <= 0 {
            return ret;
        }
        tmp_w = 0;
        if self.pdf_append_kern() > 0 && l < 256 {
            k = self.get_kn_ac_code(f, l);
            if k != 0 {
                tmp_w = self
                    .round_xn_over_d(
                        self
                            .font_info[(QUAD_CODE + self.param_base[f as usize])
                                as usize]
                            .int(),
                        k,
                        1000,
                    );
            }
        }
        if self.pdf_prepend_kern() > 0 && r < 256 {
            k = self.get_kn_bc_code(f, r);
            if k != 0 {
                tmp_w = tmp_w
                    + self
                        .round_xn_over_d(
                            self
                                .font_info[(QUAD_CODE + self.param_base[f as usize])
                                    as usize]
                                .int(),
                            k,
                            1000,
                        );
            }
        }
        if tmp_w != 0 {
            p = self.new_kern(tmp_w);
            self.set_subtype(p, AUTO_KERN);
            ret = p;
        }
        ret
    }
    /// §712
    pub fn expand_font_name(&mut self, mut f: i32, mut e: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut old_setting: i32 = 0;
        old_setting = self.selector;
        self.selector = NEW_STRING;
        self.print(self.font_name[f as usize]);
        if e > 0 {
            self.print(43);
        }
        self.print_int(e);
        self.selector = old_setting;
        ret = self.make_string();
        ret
    }
    /// Creates an expanded font from the base font; doesn’t load expanded tfm at all.
    ///
    /// §712
    pub fn auto_expand_font(&mut self, mut f: i32, mut e: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut k: i32 = 0;
        let mut nw: i32 = 0;
        let mut nk: i32 = 0;
        let mut ni: i32 = 0;
        let mut i: i32 = 0;
        k = self.font_ptr + 1;
        self.font_ptr += 1;
        if self.font_ptr >= FONT_MAX {
            self.overflow(1068, FONT_MAX);
        }
        self.font_name[k as usize] = self.expand_font_name(f, e);
        self.font_area[k as usize] = self.font_area[f as usize];
        self.set_font_id_text(k, self.font_id_text(f));
        self.hyphen_char[k as usize] = self.hyphen_char[f as usize];
        self.skew_char[k as usize] = self.skew_char[f as usize];
        self.font_bchar[k as usize] = self.font_bchar[f as usize] as i32 as u16;
        self.font_false_bchar[k as usize] = self.font_false_bchar[f as usize] as i32
            as u16;
        self.font_bc[k as usize] = self.font_bc[f as usize] as i32 as u8;
        self.font_ec[k as usize] = self.font_ec[f as usize] as i32 as u8;
        self.font_size[k as usize] = self.font_size[f as usize];
        self.font_dsize[k as usize] = self.font_dsize[f as usize];
        self.font_params[k as usize] = self.font_params[f as usize];
        self.font_glue[k as usize] = self.font_glue[f as usize];
        self.bchar_label[k as usize] = self.bchar_label[f as usize];
        self.char_base[k as usize] = self.char_base[f as usize];
        self.height_base[k as usize] = self.height_base[f as usize];
        self.depth_base[k as usize] = self.depth_base[f as usize];
        self.lig_kern_base[k as usize] = self.lig_kern_base[f as usize];
        self.exten_base[k as usize] = self.exten_base[f as usize];
        self.param_base[k as usize] = self.param_base[f as usize];
        nw = self.height_base[f as usize] - self.width_base[f as usize];
        ni = self.lig_kern_base[f as usize] - self.italic_base[f as usize];
        nk = self.exten_base[f as usize] - (self.kern_base[f as usize] + 32768);
        if self.fmem_ptr + nw + ni + nk >= FONT_MEM_SIZE {
            self.overflow(1069, FONT_MEM_SIZE);
        }
        self.width_base[k as usize] = self.fmem_ptr;
        self.italic_base[k as usize] = self.width_base[k as usize] + nw;
        self.kern_base[k as usize] = self.italic_base[k as usize] + ni - 32768;
        self.fmem_ptr = self.fmem_ptr + nw + ni + nk;
        for i0 in 0..=nw - 1 {
            i = i0;
            let t1 = self
                .round_xn_over_d(
                    self.font_info[(self.width_base[f as usize] + i) as usize].int(),
                    1000 + e,
                    1000,
                );
            self.font_info[(self.width_base[k as usize] + i) as usize].set_int(t1);
        }
        for i2 in 0..=ni - 1 {
            i = i2;
            let t3 = self
                .round_xn_over_d(
                    self
                        .font_info[(self.italic_base[f as usize] + i) as usize]
                        .int(),
                    1000 + e,
                    1000,
                );
            self.font_info[(self.italic_base[k as usize] + i) as usize].set_int(t3);
        }
        for i4 in 0..=nk - 1 {
            i = i4;
            let t5 = self
                .round_xn_over_d(
                    self
                        .font_info[(self.kern_base[f as usize] + 32768 + i) as usize]
                        .int(),
                    1000 + e,
                    1000,
                );
            self.font_info[(self.kern_base[k as usize] + 32768 + i) as usize]
                .set_int(t5);
        }
        ret = k;
        ret
    }
    /// Set expansion-related parameters for an expanded font `k`, based on the base font `f` and the expansion amount `e`.
    ///
    /// §712
    pub fn copy_expand_params(&mut self, mut k: i32, mut f: i32, mut e: i32) {
        if self.pdf_font_rp_base[f as usize] == 0 {
            self.pdf_font_rp_base[f as usize] = self.init_font_base(0);
        }
        if self.pdf_font_lp_base[f as usize] == 0 {
            self.pdf_font_lp_base[f as usize] = self.init_font_base(0);
        }
        if self.pdf_font_ef_base[f as usize] == 0 {
            self.pdf_font_ef_base[f as usize] = self.init_font_base(1000);
        }
        self.pdf_font_expand_ratio[k as usize] = e;
        self.pdf_font_step[k as usize] = self.pdf_font_step[f as usize];
        self.pdf_font_auto_expand[k as usize] = self
            .pdf_font_auto_expand[f as usize];
        self.pdf_font_blink[k as usize] = f as u16;
        self.pdf_font_lp_base[k as usize] = self.pdf_font_lp_base[f as usize];
        self.pdf_font_rp_base[k as usize] = self.pdf_font_rp_base[f as usize];
        self.pdf_font_ef_base[k as usize] = self.pdf_font_ef_base[f as usize];
        if self.pdf_font_kn_bs_base[f as usize] == 0 {
            self.pdf_font_kn_bs_base[f as usize] = self.init_font_base(0);
        }
        if self.pdf_font_st_bs_base[f as usize] == 0 {
            self.pdf_font_st_bs_base[f as usize] = self.init_font_base(0);
        }
        if self.pdf_font_sh_bs_base[f as usize] == 0 {
            self.pdf_font_sh_bs_base[f as usize] = self.init_font_base(0);
        }
        if self.pdf_font_kn_bc_base[f as usize] == 0 {
            self.pdf_font_kn_bc_base[f as usize] = self.init_font_base(0);
        }
        if self.pdf_font_kn_ac_base[f as usize] == 0 {
            self.pdf_font_kn_ac_base[f as usize] = self.init_font_base(0);
        }
        self.pdf_font_kn_bs_base[k as usize] = self.pdf_font_kn_bs_base[f as usize];
        self.pdf_font_st_bs_base[k as usize] = self.pdf_font_st_bs_base[f as usize];
        self.pdf_font_sh_bs_base[k as usize] = self.pdf_font_sh_bs_base[f as usize];
        self.pdf_font_kn_bc_base[k as usize] = self.pdf_font_kn_bc_base[f as usize];
        self.pdf_font_kn_ac_base[k as usize] = self.pdf_font_kn_ac_base[f as usize];
    }
    /// Looks up for a TFM with name `s` loaded at `fs` size; if found then flushes `s`.
    ///
    /// §712
    pub fn tfm_lookup(&mut self, mut s: i32, mut fs: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut k: i32 = 0;
        if fs != 0 {
            for i0 in 1..=self.font_ptr {
                k = i0;
                if self.font_area[k as usize] != 1065
                    && self.str_eq_str(self.font_name[k as usize], s)
                    && self.font_size[k as usize] == fs
                {
                    self.flush_str(s);
                    ret = k;
                    return ret;
                }
            }
        } else {
            for i1 in 1..=self.font_ptr {
                k = i1;
                if self.font_area[k as usize] != 1065
                    && self.str_eq_str(self.font_name[k as usize], s)
                {
                    self.flush_str(s);
                    ret = k;
                    return ret;
                }
            }
        };
        ret = FONT_BASE;
        ret
    }
    /// Loads font `f` expanded by `e` thousandths into font memory; `e` is nonzero and is a multiple of `pdf_font_step[f]`.
    ///
    /// §712
    pub fn load_expand_font(&mut self, mut f: i32, mut e: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut s: i32 = 0;
        let mut k: i32 = 0;
        s = self.expand_font_name(f, e);
        k = self.tfm_lookup(s, self.font_size[f as usize]);
        if k == FONT_BASE {
            if self.pdf_font_auto_expand[f as usize] {
                k = self.auto_expand_font(f, e);
            } else {
                k = self.read_font_info(NULL_CS, s, 347, self.font_size[f as usize]);
            };
        }
        if k != FONT_BASE {
            self.copy_expand_params(k, f, e);
        }
        ret = k;
        ret
    }
    /// Return the multiple of `pdf_font_step[f]` that is nearest to `e`.
    ///
    /// §712
    pub fn fix_expand_value(&mut self, mut f: i32, mut e: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut step: i32 = 0;
        let mut max_expand: i32 = 0;
        let mut neg: bool = false;
        ret = 0;
        if e == 0 {
            return ret;
        }
        if e < 0 {
            e = -e;
            neg = true;
            max_expand = -self
                .pdf_font_expand_ratio[self.pdf_font_shrink[f as usize] as usize];
        } else {
            neg = false;
            max_expand = self
                .pdf_font_expand_ratio[self.pdf_font_stretch[f as usize] as usize];
        };
        if e > max_expand {
            e = max_expand;
        } else {
            step = self.pdf_font_step[f as usize];
            if e % step > 0 {
                e = step * self.round_xn_over_d(e, 1, step);
            }
        };
        if neg {
            e = -e;
        }
        ret = e;
        ret
    }
    /// Look up and create if not found an expanded version of `f`; `f` is an expandable font; `e` is nonzero and is a multiple of `pdf_font_step[f]`.
    ///
    /// §712
    pub fn get_expand_font(&mut self, mut f: i32, mut e: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut k: i32 = 0;
        k = self.pdf_font_elink[f as usize] as i32;
        while k != FONT_BASE {
            if self.pdf_font_expand_ratio[k as usize] == e {
                ret = k;
                return ret;
            }
            k = self.pdf_font_elink[k as usize] as i32;
        }
        k = self.load_expand_font(f, e);
        self.pdf_font_elink[k as usize] = self.pdf_font_elink[f as usize] as i32
            as u16;
        self.pdf_font_elink[f as usize] = k as u16;
        ret = k;
        ret
    }
    /// Looks up for font `f` expanded by `e` thousandths, `e` is an arbitrary value between max stretch and max shrink of `f`; if not found then creates it.
    ///
    /// §712
    pub fn expand_font(&mut self, mut f: i32, mut e: i32) -> i32 {
        let mut ret: i32 = 0;
        ret = f;
        if e == 0 {
            return ret;
        }
        e = self.fix_expand_value(f, e);
        if e == 0 {
            return ret;
        }
        if self.pdf_font_elink[f as usize] as i32 == FONT_BASE {
            self.pdf_error(1029, 1070);
        }
        ret = self.get_expand_font(f, e);
        ret
    }
    /// Expand a font with given parameters.
    ///
    /// §712
    pub fn set_expand_params(
        &mut self,
        mut f: i32,
        mut auto_expand: bool,
        mut stretch_limit: i32,
        mut shrink_limit: i32,
        mut font_step: i32,
        mut expand_ratio: i32,
    ) {
        self.pdf_font_step[f as usize] = font_step;
        self.pdf_font_auto_expand[f as usize] = auto_expand;
        if stretch_limit > 0 {
            self.pdf_font_stretch[f as usize] = self
                .get_expand_font(f, stretch_limit);
        }
        if shrink_limit > 0 {
            self.pdf_font_shrink[f as usize] = self
                .get_expand_font(f, -shrink_limit);
        }
        if expand_ratio != 0 {
            self.pdf_font_expand_ratio[f as usize] = expand_ratio;
        }
    }
    /// §712
    pub fn vf_expand_local_fonts(&mut self, mut f: i32) {
        let mut lf: i32 = 0;
        let mut k: i32 = 0;
        self.pdfassert(self.pdf_font_type[f as usize] as i32 == VIRTUAL_FONT_TYPE);
        for i0 in 0..=self.vf_local_font_num[f as usize] as i32 - 1 {
            k = i0;
            lf = self
                .vf_i_fnts[(self.vf_default_font[f as usize] as i32 + k) as usize]
                as i32;
            self.set_expand_params(
                lf,
                self.pdf_font_auto_expand[f as usize],
                self
                    .pdf_font_expand_ratio[self.pdf_font_stretch[f as usize]
                    as usize],
                -self
                    .pdf_font_expand_ratio[self.pdf_font_shrink[f as usize]
                    as usize],
                self.pdf_font_step[f as usize],
                self.pdf_font_expand_ratio[f as usize],
            );
            if self.pdf_font_type[lf as usize] as i32 == VIRTUAL_FONT_TYPE {
                self.vf_expand_local_fonts(lf);
            }
        }
    }
    /// Read font expansion spec and load expanded font.
    ///
    /// §712
    pub fn read_expand_font(&mut self) {
        let mut shrink_limit: i32 = 0;
        let mut stretch_limit: i32 = 0;
        let mut font_step: i32 = 0;
        let mut f: i32 = 0;
        let mut auto_expand: bool = false;
        self.scan_font_ident();
        f = self.cur_val;
        if f == FONT_BASE {
            self.pdf_error(1029, 862);
        }
        if self.pdf_font_blink[f as usize] as i32 != FONT_BASE {
            self.pdf_error(1029, 1071);
        }
        self.scan_optional_equals();
        self.scan_int();
        stretch_limit = self.fix_int(self.cur_val, 0, 1000);
        self.scan_int();
        shrink_limit = self.fix_int(self.cur_val, 0, 500);
        self.scan_int();
        font_step = self.fix_int(self.cur_val, 0, 100);
        if font_step == 0 {
            self.pdf_error(1029, 1072);
        }
        stretch_limit -= stretch_limit % font_step;
        if stretch_limit < 0 {
            stretch_limit = 0;
        }
        shrink_limit -= shrink_limit % font_step;
        if shrink_limit < 0 {
            shrink_limit = 0;
        }
        if stretch_limit == 0 && shrink_limit == 0 {
            self.pdf_error(1029, 1073);
        }
        auto_expand = false;
        if self.scan_keyword(1074) {
            auto_expand = true;
            self.get_x_token();
            if self.cur_cmd != SPACER {
                self.back_input();
            }
        }
        if self.pdf_font_expand_ratio[f as usize] != 0 {
            self.pdf_error(1029, 1075);
        }
        if self.pdf_font_step[f as usize] != 0 {
            if self.pdf_font_step[f as usize] != font_step {
                self.pdf_error(1029, 1076);
            }
            if self.pdf_font_stretch[f as usize] == FONT_BASE && stretch_limit != 0
                || self.pdf_font_stretch[f as usize] != FONT_BASE
                    && self
                        .pdf_font_expand_ratio[self.pdf_font_stretch[f as usize]
                        as usize] != stretch_limit
            {
                self.pdf_error(1029, 1077);
            }
            if self.pdf_font_shrink[f as usize] == FONT_BASE && shrink_limit != 0
                || self.pdf_font_shrink[f as usize] != FONT_BASE
                    && -self
                        .pdf_font_expand_ratio[self.pdf_font_shrink[f as usize]
                        as usize] != shrink_limit
            {
                self.pdf_error(1029, 1078);
            }
            if self.pdf_font_auto_expand[f as usize] != auto_expand {
                self.pdf_error(1029, 1079);
            }
        } else {
            if self.pdf_font_type[f as usize] as i32 != NEW_FONT_TYPE
                && self.pdf_font_type[f as usize] as i32 != VIRTUAL_FONT_TYPE
            {
                self.pdf_warning(1029, 1080, true, true);
            }
            self.set_expand_params(
                f,
                auto_expand,
                stretch_limit,
                shrink_limit,
                font_step,
                0,
            );
            if self.pdf_font_type[f as usize] as i32 == VIRTUAL_FONT_TYPE {
                self.vf_expand_local_fonts(f);
            }
        };
    }
    /// We implement robust letter spacing using virtual font.
    ///
    /// §713
    pub fn letter_space_font(&mut self, mut u: i32, mut f: i32, mut e: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut k: i32 = 0;
        let mut w: i32 = 0;
        let mut r: i32 = 0;
        let mut s: i32 = 0;
        let mut i: i32 = 0;
        let mut nw: i32 = 0;
        let mut old_setting: i32 = 0;
        let mut vf_z: i32 = 0;
        let mut vf_alpha: i32 = 0;
        let mut vf_beta: i32 = 0;
        k = self
            .read_font_info(
                u,
                self.font_name[f as usize],
                347,
                self.font_size[f as usize],
            );
        if self.scan_keyword(1081) {
            self.set_no_ligatures(k);
        }
        nw = self.height_base[k as usize] - self.width_base[k as usize];
        if self.font_info[(QUAD_CODE + self.param_base[k as usize]) as usize].int()
            == 0
            && self
                .font_info[(QUAD_CODE + self.param_base[f as usize]) as usize]
                .int() > 0
        {
            self.font_info[(QUAD_CODE + self.param_base[k as usize]) as usize]
                .set_int(
                    self
                        .font_info[(QUAD_CODE + self.param_base[f as usize])
                            as usize]
                        .int(),
                );
        }
        if self.font_info[(QUAD_CODE + self.param_base[k as usize]) as usize].int()
            == 0
        {
            self.pdf_warning(1082, 1083, true, true);
        }
        for i0 in 0..=nw - 1 {
            i = i0;
            let t1 = self.font_info[(self.width_base[k as usize] + i) as usize].int()
                + self
                    .round_xn_over_d(
                        self
                            .font_info[(QUAD_CODE + self.param_base[k as usize])
                                as usize]
                            .int(),
                        e,
                        1000,
                    );
            self.font_info[(self.width_base[k as usize] + i) as usize].set_int(t1);
        }
        if self.pool_ptr + self.length(self.font_name[k as usize]) + 7 > POOL_SIZE {
            self.overflow(259, POOL_SIZE - self.init_pool_ptr);
        }
        old_setting = self.selector;
        self.selector = NEW_STRING;
        self.print(self.font_name[k as usize]);
        if e > 0 {
            self.print(43);
        }
        self.print_int(e);
        self.print(1084);
        self.selector = old_setting;
        self.font_name[k as usize] = self.make_string();
        self.allocvffnts();
        self.vf_e_fnts[self.vf_nf as usize] = 0;
        self.vf_i_fnts[self.vf_nf as usize] = f as u16;
        self.vf_nf += 1;
        self.vf_local_font_num[k as usize] = 1;
        self.vf_default_font[k as usize] = (self.vf_nf - 1) as u16;
        self.pdf_font_type[k as usize] = VIRTUAL_FONT_TYPE as u8;
        vf_z = self.font_size[f as usize];
        vf_alpha = 16;
        while vf_z >= 8388608 {
            vf_z = vf_z / 2;
            vf_alpha += vf_alpha;
        }
        vf_beta = 256 / vf_alpha;
        vf_alpha *= vf_z;
        w = self
            .round_xn_over_d(
                self
                    .font_info[(QUAD_CODE + self.param_base[f as usize]) as usize]
                    .int(),
                e,
                2000,
            );
        if w >= 0 {
            self.set_tmp_b0(0);
        } else {
            self.set_tmp_b0(255);
            w = vf_alpha + w;
        };
        r = w * vf_beta;
        self.set_tmp_b1(r / vf_z);
        r = r % vf_z;
        if r == 0 {
            self.set_tmp_b2(0);
        } else {
            r *= 256;
            self.set_tmp_b2(r / vf_z);
            r = r % vf_z;
        };
        if r == 0 {
            self.set_tmp_b3(0);
        } else {
            r *= 256;
            self.set_tmp_b3(r / vf_z);
        };
        self.vf_packet_base[k as usize] = self.new_vf_packet(k);
        for i2 in self.font_bc[k as usize] as i32..=self.font_ec[k as usize] as i32 {
            self.c = i2;
            if self.pool_ptr + 12 > POOL_SIZE {
                self.overflow(259, POOL_SIZE - self.init_pool_ptr);
            }
            self.str_pool[self.pool_ptr as usize] = 146;
            self.pool_ptr += 1;
            self.str_pool[self.pool_ptr as usize] = self.tmp_b0() as u8;
            self.pool_ptr += 1;
            self.str_pool[self.pool_ptr as usize] = self.tmp_b1() as u8;
            self.pool_ptr += 1;
            self.str_pool[self.pool_ptr as usize] = self.tmp_b2() as u8;
            self.pool_ptr += 1;
            self.str_pool[self.pool_ptr as usize] = self.tmp_b3() as u8;
            self.pool_ptr += 1;
            if self.c < SET1 {
                self.str_pool[self.pool_ptr as usize] = self.c as u8;
                self.pool_ptr += 1;
            } else {
                self.str_pool[self.pool_ptr as usize] = SET1 as u8;
                self.pool_ptr += 1;
                self.str_pool[self.pool_ptr as usize] = self.c as u8;
                self.pool_ptr += 1;
            };
            self.str_pool[self.pool_ptr as usize] = 146;
            self.pool_ptr += 1;
            self.str_pool[self.pool_ptr as usize] = self.tmp_b0() as u8;
            self.pool_ptr += 1;
            self.str_pool[self.pool_ptr as usize] = self.tmp_b1() as u8;
            self.pool_ptr += 1;
            self.str_pool[self.pool_ptr as usize] = self.tmp_b2() as u8;
            self.pool_ptr += 1;
            self.str_pool[self.pool_ptr as usize] = self.tmp_b3() as u8;
            self.pool_ptr += 1;
            s = self.make_string();
            self.storepacket(k, self.c, s);
            self.flush_str(s);
        }
        ret = k;
        ret
    }
    /// Letter-space a font by creating a virtual font.
    ///
    /// §713
    pub fn new_letterspaced_font(&mut self, mut a: i32) {
        let mut u: i32 = 0;
        let mut t: i32 = 0;
        let mut old_setting: i32 = 0;
        let mut f: i32 = 0;
        let mut k: i32 = 0;
        self.get_r_token();
        u = self.cur_cs;
        if u >= HASH_BASE {
            t = self.text(u);
        } else if u >= SINGLE_BASE {
            if u == NULL_CS {
                t = 1085;
            } else {
                t = u - SINGLE_BASE;
            };
        } else {
            old_setting = self.selector;
            self.selector = NEW_STRING;
            self.print(1085);
            self.print(u - ACTIVE_BASE);
            self.selector = old_setting;
            if self.pool_ptr + 1 > POOL_SIZE {
                self.overflow(259, POOL_SIZE - self.init_pool_ptr);
            }
            t = self.make_string();
        };
        if a >= 4 {
            self.geq_define(u, SET_FONT, FONT_BASE);
        } else {
            self.eq_define(u, SET_FONT, FONT_BASE);
        };
        self.scan_optional_equals();
        self.scan_font_ident();
        k = self.cur_val;
        self.scan_int();
        f = {
            let t0 = u;
            let t1 = k;
            let t2 = self.fix_int(self.cur_val, -1000, 1000);
            self.letter_space_font(t0, t1, t2)
        };
        self.set_equiv(u, f);
        self.eqtb[(FONT_ID_BASE + f - 1) as usize] = self.eqtb[(u - 1) as usize];
        self.set_font_id_text(f, t);
    }
    /// §713
    pub fn is_letterspaced_font(&mut self, mut f: i32) -> bool {
        let mut ret: bool = false;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        ret = false;
        if self.pdf_font_type[f as usize] as i32 != VIRTUAL_FONT_TYPE {
            return ret;
        }
        i = self.str_start[(self.font_name[f as usize] + 1) as usize] - 1;
        j = self.str_start[self.font_name[f as usize] as usize];
        if self.str_pool[(i - 1) as usize] as i32 != (b'l') as i32
            || self.str_pool[i as usize] as i32 != (b's') as i32
        {
            return ret;
        }
        i -= 2;
        'l30: while i >= j {
            if (self.str_pool[i as usize] as i32) < (b'0') as i32
                || self.str_pool[i as usize] as i32 > (b'9') as i32
            {
                break 'l30;
            }
            i -= 1;
        }
        if i < j {
            return ret;
        }
        if self.str_pool[i as usize] as i32 != (b'+') as i32
            && self.str_pool[i as usize] as i32 != (b'-') as i32
        {
            return ret;
        }
        ret = true;
        ret
    }
    /// Create a copy of `f` in the font mem.
    ///
    /// §713
    pub fn copy_font_info(&mut self, mut f: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut lf: i32 = 0;
        let mut bc: i32 = 0;
        let mut ec: i32 = 0;
        let mut i: i32 = 0;
        let mut k: i32 = 0;
        if self.pdf_font_expand_ratio[f as usize] != 0
            || self.pdf_font_step[f as usize] != 0
        {
            self.pdf_error(1086, 1087);
        }
        if self.is_letterspaced_font(f) {
            self.pdf_error(1086, 1088);
        }
        k = self.font_ptr + 1;
        self.font_ptr += 1;
        if self.font_ptr >= FONT_MAX {
            self.overflow(1068, FONT_MAX);
        }
        self.font_name[k as usize] = self.font_name[f as usize];
        self.font_area[k as usize] = 1065;
        self.hyphen_char[k as usize] = self.hyphen_char[f as usize];
        self.skew_char[k as usize] = self.skew_char[f as usize];
        self.font_bchar[k as usize] = self.font_bchar[f as usize] as i32 as u16;
        self.font_false_bchar[k as usize] = self.font_false_bchar[f as usize] as i32
            as u16;
        self.font_bc[k as usize] = self.font_bc[f as usize] as i32 as u8;
        self.font_ec[k as usize] = self.font_ec[f as usize] as i32 as u8;
        self.font_size[k as usize] = self.font_size[f as usize];
        self.font_dsize[k as usize] = self.font_dsize[f as usize];
        self.font_params[k as usize] = self.font_params[f as usize];
        self.font_glue[k as usize] = self.font_glue[f as usize];
        self.bchar_label[k as usize] = self.bchar_label[f as usize];
        bc = self.font_bc[f as usize] as i32;
        ec = self.font_ec[f as usize] as i32;
        self.char_base[k as usize] = self.fmem_ptr - bc;
        self.width_base[k as usize] = self.char_base[k as usize] + ec + 1;
        self.height_base[k as usize] = self.width_base[k as usize]
            + (self.height_base[f as usize] - self.width_base[f as usize]);
        self.depth_base[k as usize] = self.height_base[k as usize]
            + (self.depth_base[f as usize] - self.height_base[f as usize]);
        self.italic_base[k as usize] = self.depth_base[k as usize]
            + (self.italic_base[f as usize] - self.depth_base[f as usize]);
        self.lig_kern_base[k as usize] = self.italic_base[k as usize]
            + (self.lig_kern_base[f as usize] - self.italic_base[f as usize]);
        self.kern_base[k as usize] = self.lig_kern_base[k as usize]
            + (self.kern_base[f as usize] - self.lig_kern_base[f as usize]);
        self.exten_base[k as usize] = self.kern_base[k as usize]
            + (self.exten_base[f as usize] - self.kern_base[f as usize]);
        self.param_base[k as usize] = self.exten_base[k as usize]
            + (self.param_base[f as usize] - self.exten_base[f as usize]);
        lf = self.param_base[f as usize] - self.char_base[f as usize]
            + self.font_params[f as usize] + 1;
        if self.fmem_ptr + lf >= FONT_MEM_SIZE {
            self.overflow(1069, FONT_MEM_SIZE);
        }
        for i0 in 0..=lf - 1 {
            i = i0;
            self.font_info[(self.char_base[k as usize] + bc + i) as usize] = self
                .font_info[(self.char_base[f as usize] + bc + i) as usize];
        }
        self.fmem_ptr += lf;
        ret = k;
        ret
    }
    /// Make a font copy for further use with font expansion.
    ///
    /// §713
    pub fn make_font_copy(&mut self, mut a: i32) {
        let mut u: i32 = 0;
        let mut t: i32 = 0;
        let mut old_setting: i32 = 0;
        let mut f: i32 = 0;
        let mut k: i32 = 0;
        self.get_r_token();
        u = self.cur_cs;
        if u >= HASH_BASE {
            t = self.text(u);
        } else if u >= SINGLE_BASE {
            if u == NULL_CS {
                t = 1085;
            } else {
                t = u - SINGLE_BASE;
            };
        } else {
            old_setting = self.selector;
            self.selector = NEW_STRING;
            self.print(1085);
            self.print(u - ACTIVE_BASE);
            self.selector = old_setting;
            if self.pool_ptr + 1 > POOL_SIZE {
                self.overflow(259, POOL_SIZE - self.init_pool_ptr);
            }
            t = self.make_string();
        };
        if a >= 4 {
            self.geq_define(u, SET_FONT, FONT_BASE);
        } else {
            self.eq_define(u, SET_FONT, FONT_BASE);
        };
        self.scan_optional_equals();
        self.scan_font_ident();
        k = self.cur_val;
        f = self.copy_font_info(k);
        self.set_equiv(u, f);
        self.eqtb[(FONT_ID_BASE + f - 1) as usize] = self.eqtb[(u - 1) as usize];
        self.set_font_id_text(f, t);
    }
    /// The `do_vf` procedure attempts to read the `VF` file for a font, and sets
    /// `pdf_font_type` to `real_font_type` if the `VF` file could not be found
    /// or loaded, otherwise sets `pdf_font_type` to `virtual_font_type`. To
    /// process font definitions in virtual font we call `vf_def_font`.
    ///
    /// §719
    pub fn vf_error(&mut self, mut filename: i32, mut msg: i32) {
        let mut old_setting: i32 = 0;
        let mut s: i32 = 0;
        if self.pool_ptr + self.length(filename) + 3 > POOL_SIZE {
            self.overflow(259, POOL_SIZE - self.init_pool_ptr);
        }
        old_setting = self.selector;
        self.selector = NEW_STRING;
        self.print(filename);
        self.print(1089);
        s = self.make_string();
        self.selector = old_setting;
        self.pdf_error(s, msg);
    }
    /// Read a byte from `vf_file`.
    ///
    /// §719
    pub fn vf_byte(&mut self) -> i32 {
        let mut ret: i32 = 0;
        let mut i: i32 = 0;
        if self.vf_file.eof() {
            self.pdf_error(1090, 1091);
        }
        i = self.vf_file.cur as i32;
        self.vf_file.get();
        ret = i;
        ret
    }
    /// Read `k` bytes as an signed integer from `VF` file.
    ///
    /// §719
    pub fn vf_read_signed(&mut self, mut k: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut i: i32 = 0;
        self.pdfassert(k > 0 && k <= 4);
        i = self.vf_byte();
        if i >= 128 {
            i -= 256;
        }
        k -= 1;
        while k > 0 {
            i = i * 256 + self.vf_byte();
            k -= 1;
        }
        ret = i;
        ret
    }
    /// Read `k` bytes as an unsigned integer from `VF` file.
    ///
    /// §719
    pub fn vf_read_unsigned(&mut self, mut k: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut i: i32 = 0;
        self.pdfassert(k > 0 && k <= 4);
        i = self.vf_byte();
        if k == 4 && i >= 128 {
            self.vf_error(self.font_name[self.f as usize], 1021);
        }
        k -= 1;
        while k > 0 {
            i = i * 256 + self.vf_byte();
            k -= 1;
        }
        ret = i;
        ret
    }
    /// Print a warning message if an error occurs during processing local fonts in `VF` file.
    ///
    /// §719
    pub fn vf_local_font_warning(&mut self, mut f: i32, mut k: i32, mut s: i32) {
        self.print_nl(s);
        self.print(1092);
        self.print(self.font_name[k as usize]);
        self.print(1093);
        self.print(self.font_name[f as usize]);
        self.print(1094);
    }
    /// Process a local font in `VF` file.
    ///
    /// §719
    pub fn vf_def_font(&mut self, mut f: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut k: i32 = 0;
        let mut s: i32 = 0;
        let mut ds: i32 = 0;
        let mut fs: i32 = 0;
        let mut cs: FourQuarters = zero();
        let t0 = self.vf_byte();
        cs.set_b0(t0);
        let t1 = self.vf_byte();
        cs.set_b1(t1);
        let t2 = self.vf_byte();
        cs.set_b2(t2);
        let t3 = self.vf_byte();
        cs.set_b3(t3);
        fs = {
            let t4 = self.vf_read_signed(4);
            self.store_scaled_f(t4, self.font_size[f as usize])
        };
        ds = self.vf_read_signed(4) / 16;
        let t5 = self.vf_byte();
        self.set_tmp_b0(t5);
        let t6 = self.vf_byte();
        self.set_tmp_b1(t6);
        while self.tmp_b0() > 0 {
            self.set_tmp_b0(self.tmp_b0() - 1);
            if self.vf_byte() != 0 {}
        }
        if self.pool_ptr + self.tmp_b1() > POOL_SIZE {
            self.overflow(259, POOL_SIZE - self.init_pool_ptr);
        }
        while self.tmp_b1() > 0 {
            self.set_tmp_b1(self.tmp_b1() - 1);
            self.str_pool[self.pool_ptr as usize] = self.vf_byte() as u8;
            self.pool_ptr += 1;
        }
        s = self.make_string();
        k = self.tfm_lookup(s, fs);
        if k == FONT_BASE {
            k = self.read_font_info(NULL_CS, s, 347, fs);
        }
        if k != FONT_BASE {
            if (cs.b0() != 0 || cs.b1() != 0 || cs.b2() != 0 || cs.b3() != 0)
                && (self.font_check[k as usize].b0() != 0
                    || self.font_check[k as usize].b1() != 0
                    || self.font_check[k as usize].b2() != 0
                    || self.font_check[k as usize].b3() != 0)
                && (cs.b0() != self.font_check[k as usize].b0()
                    || cs.b1() != self.font_check[k as usize].b1()
                    || cs.b2() != self.font_check[k as usize].b2()
                    || cs.b3() != self.font_check[k as usize].b3())
            {
                self.vf_local_font_warning(f, k, 1095);
            }
            if ds != self.font_dsize[k as usize] {
                self.vf_local_font_warning(f, k, 1096);
            }
            if self.pdf_font_step[f as usize] != 0 {
                self.set_expand_params(
                    k,
                    self.pdf_font_auto_expand[f as usize],
                    self
                        .pdf_font_expand_ratio[self.pdf_font_stretch[f as usize]
                        as usize],
                    -self
                        .pdf_font_expand_ratio[self.pdf_font_shrink[f as usize]
                        as usize],
                    self.pdf_font_step[f as usize],
                    self.pdf_font_expand_ratio[f as usize],
                );
            }
        }
        ret = k;
        ret
    }
    /// Process `VF` file with font internal number `f`.
    ///
    /// §719
    pub fn do_vf(&mut self, mut f: i32) {
        let mut cmd: i32 = 0;
        let mut k: i32 = 0;
        let mut n: i32 = 0;
        let mut cc: i32 = 0;
        let mut cmd_length: i32 = 0;
        let mut packet_length: i32 = 0;
        let mut tfm_width: i32 = 0;
        let mut s: i32 = 0;
        let mut stack_level: i32 = 0;
        let mut save_vf_nf: i32 = 0;
        self.pdf_font_type[f as usize] = REAL_FONT_TYPE as u8;
        if self.auto_expand_vf(f) {
            return;
        }
        stack_level = 0;
        self.pack_file_name(self.font_name[f as usize], 347, 1089);
        if !(self.find_font()
            && {
                let mut t0 = take(&mut self.vf_file);
                let r1 = self.b_open_in(&mut t0);
                self.vf_file = t0;
                r1
            })
        {
            return;
        }
        if self.vf_byte() != PRE {
            self.vf_error(self.font_name[f as usize], 1098);
        }
        if self.vf_byte() != VF_ID {
            self.vf_error(self.font_name[f as usize], 1099);
        }
        cmd_length = self.vf_byte();
        for i2 in 1..=cmd_length {
            k = i2;
            if self.vf_byte() != 0 {}
        }
        let t3 = self.vf_byte();
        self.set_tmp_b0(t3);
        let t4 = self.vf_byte();
        self.set_tmp_b1(t4);
        let t5 = self.vf_byte();
        self.set_tmp_b2(t5);
        let t6 = self.vf_byte();
        self.set_tmp_b3(t6);
        if (self.tmp_b0() != 0 || self.tmp_b1() != 0 || self.tmp_b2() != 0
            || self.tmp_b3() != 0)
            && (self.font_check[f as usize].b0() != 0
                || self.font_check[f as usize].b1() != 0
                || self.font_check[f as usize].b2() != 0
                || self.font_check[f as usize].b3() != 0)
            && (self.tmp_b0() != self.font_check[f as usize].b0()
                || self.tmp_b1() != self.font_check[f as usize].b1()
                || self.tmp_b2() != self.font_check[f as usize].b2()
                || self.tmp_b3() != self.font_check[f as usize].b3())
        {
            self.print_nl(1100);
            self.print(self.font_name[f as usize]);
            self.print(1101);
        }
        if self.vf_read_signed(4) / 16 != self.font_dsize[f as usize] {
            self.print_nl(1102);
            self.print(self.font_name[f as usize]);
            self.print(1101);
        }
        self.term_out.flush();
        cmd = self.vf_byte();
        save_vf_nf = self.vf_nf;
        while cmd >= FNT_DEF1 && cmd <= 246 {
            self.allocvffnts();
            self.vf_e_fnts[self.vf_nf as usize] = self.vf_read_unsigned(cmd - 242);
            self.vf_i_fnts[self.vf_nf as usize] = self.vf_def_font(f) as u16;
            self.vf_nf += 1;
            cmd = self.vf_byte();
        }
        self.vf_default_font[f as usize] = save_vf_nf as u16;
        self.vf_local_font_num[f as usize] = (self.vf_nf - save_vf_nf) as u16;
        self.vf_packet_base[f as usize] = self.new_vf_packet(f);
        while cmd <= LONG_CHAR {
            if cmd == LONG_CHAR {
                packet_length = self.vf_read_unsigned(4);
                cc = self.vf_read_unsigned(4);
                if !(self.font_bc[f as usize] as i32 <= cc
                    && cc <= self.font_ec[f as usize] as i32
                    && self
                        .font_info[(self.char_base[f as usize] + cc) as usize]
                        .qqqq_b0() > MIN_QUARTERWORD)
                {
                    self.vf_error(self.font_name[f as usize], 1103);
                }
                tfm_width = {
                    let t7 = self.vf_read_signed(4);
                    self.store_scaled_f(t7, self.font_size[f as usize])
                };
            } else {
                packet_length = cmd;
                cc = self.vf_byte();
                if !(self.font_bc[f as usize] as i32 <= cc
                    && cc <= self.font_ec[f as usize] as i32
                    && self
                        .font_info[(self.char_base[f as usize] + cc) as usize]
                        .qqqq_b0() > MIN_QUARTERWORD)
                {
                    self.vf_error(self.font_name[f as usize], 1103);
                }
                tfm_width = {
                    let t8 = self.vf_read_unsigned(3);
                    self.store_scaled_f(t8, self.font_size[f as usize])
                };
            };
            if packet_length < 0 {
                self.vf_error(self.font_name[f as usize], 1104);
            }
            if packet_length > VF_MAX_PACKET_LENGTH {
                self.vf_error(self.font_name[f as usize], 1105);
            }
            if tfm_width
                != self
                    .font_info[(self.width_base[f as usize]
                        + self
                            .font_info[(self.char_base[f as usize] + cc) as usize]
                            .qqqq_b0()) as usize]
                    .int()
            {
                self.print_nl(1106);
                self.print(self.font_name[f as usize]);
                self.print(1101);
            }
            if self.pool_ptr + packet_length > POOL_SIZE {
                self.overflow(259, POOL_SIZE - self.init_pool_ptr);
            }
            while packet_length > 0 {
                cmd = self.vf_byte();
                packet_length -= 1;
                if cmd >= SET_CHAR_0 && cmd <= 127 {
                    cmd_length = 0;
                } else if FNT_NUM_0 <= cmd && cmd <= 234 || FNT1 <= cmd && cmd <= 238
                {
                    if cmd >= FNT1 {
                        k = self.vf_read_unsigned(cmd - 234);
                        packet_length -= cmd - 234;
                    } else {
                        k = cmd - FNT_NUM_0;
                    };
                    if k >= 256 {
                        self.vf_error(self.font_name[f as usize], 1109);
                    }
                    n = 0;
                    while n < self.vf_local_font_num[f as usize] as i32
                        && self
                            .vf_e_fnts[(self.vf_default_font[f as usize] as i32 + n)
                            as usize] != k
                    {
                        n += 1;
                    }
                    if n == self.vf_local_font_num[f as usize] as i32 {
                        self.vf_error(self.font_name[f as usize], 1110);
                    }
                    if k <= 63 {
                        self.str_pool[self.pool_ptr as usize] = (FNT_NUM_0 + k)
                            as u8;
                        self.pool_ptr += 1;
                    } else {
                        self.str_pool[self.pool_ptr as usize] = FNT1 as u8;
                        self.pool_ptr += 1;
                        self.str_pool[self.pool_ptr as usize] = k as u8;
                        self.pool_ptr += 1;
                    };
                    cmd_length = 0;
                    cmd = NOP;
                } else {
                    match cmd {
                        SET_RULE | PUT_RULE => {
                            cmd_length = 8;
                        }
                        SET1 | 129 | 130 | 131 => {
                            cmd_length = cmd - 127;
                        }
                        PUT1 | 134 | 135 | 136 => {
                            cmd_length = cmd - 132;
                        }
                        RIGHT1 | 144 | 145 | 146 => {
                            cmd_length = cmd - 142;
                        }
                        W1 | 149 | 150 | 151 => {
                            cmd_length = cmd - 147;
                        }
                        X1 | 154 | 155 | 156 => {
                            cmd_length = cmd - 152;
                        }
                        DOWN1 | 158 | 159 | 160 => {
                            cmd_length = cmd - 156;
                        }
                        Y1 | 163 | 164 | 165 => {
                            cmd_length = cmd - 161;
                        }
                        Z1 | 168 | 169 | 170 => {
                            cmd_length = cmd - 166;
                        }
                        XXX1 | 240 | 241 | 242 => {
                            cmd_length = self.vf_read_unsigned(cmd - 238);
                            packet_length -= cmd - 238;
                            if cmd_length > VF_MAX_PACKET_LENGTH {
                                self.vf_error(self.font_name[f as usize], 1105);
                            }
                            if cmd_length < 0 {
                                self.vf_error(self.font_name[f as usize], 1111);
                            }
                            self.str_pool[self.pool_ptr as usize] = XXX1 as u8;
                            self.pool_ptr += 1;
                            self.str_pool[self.pool_ptr as usize] = cmd_length as u8;
                            self.pool_ptr += 1;
                            cmd = NOP;
                        }
                        W0 | X0 | Y0 | Z0 | NOP => {
                            cmd_length = 0;
                        }
                        PUSH | POP => {
                            cmd_length = 0;
                            if cmd == PUSH {
                                if stack_level == VF_STACK_SIZE {
                                    self.overflow(1112, VF_STACK_SIZE);
                                } else {
                                    stack_level += 1;
                                };
                            } else if stack_level == 0 {
                                self.vf_error(self.font_name[f as usize], 1113);
                            } else {
                                stack_level -= 1;
                            };
                        }
                        _ => {
                            self.vf_error(self.font_name[f as usize], 1114);
                        }
                    };
                };
                if cmd != NOP {
                    self.str_pool[self.pool_ptr as usize] = cmd as u8;
                    self.pool_ptr += 1;
                }
                packet_length -= cmd_length;
                while cmd_length > 0 {
                    cmd_length -= 1;
                    self.str_pool[self.pool_ptr as usize] = self.vf_byte() as u8;
                    self.pool_ptr += 1;
                }
            }
            if stack_level != 0 {
                self.vf_error(self.font_name[f as usize], 1107);
            }
            if packet_length != 0 {
                self.vf_error(self.font_name[f as usize], 1108);
            }
            s = self.make_string();
            self.storepacket(f, cc, s);
            self.flush_str(s);
            cmd = self.vf_byte();
        }
        if cmd != POST {
            self.vf_error(self.font_name[f as usize], 1097);
        }
        let mut t9 = take(&mut self.vf_file);
        let r10 = self.b_close(&mut t9);
        self.vf_file = t9;
        r10;
        self.pdf_font_type[f as usize] = VIRTUAL_FONT_TYPE as u8;
    }
    /// §727
    pub fn pdf_check_vf_cur_val(&mut self) {
        let mut f: i32 = 0;
        f = self.cur_val;
        self.do_vf(f);
        if self.pdf_font_type[f as usize] as i32 == VIRTUAL_FONT_TYPE {
            self.pdf_error(586, 1115);
        }
    }
    /// Check for a virtual auto-expanded font.
    ///
    /// §727
    pub fn auto_expand_vf(&mut self, mut f: i32) -> bool {
        let mut ret: bool = false;
        let mut bf: i32 = 0;
        let mut lf: i32 = 0;
        let mut e: i32 = 0;
        let mut k: i32 = 0;
        ret = false;
        if !self.pdf_font_auto_expand[f as usize]
            || self.pdf_font_blink[f as usize] as i32 == FONT_BASE
        {
            return ret;
        }
        bf = self.pdf_font_blink[f as usize] as i32;
        if self.pdf_font_type[bf as usize] as i32 == NEW_FONT_TYPE {
            self.do_vf(bf);
        }
        if self.pdf_font_type[bf as usize] as i32 != VIRTUAL_FONT_TYPE {
            return ret;
        }
        e = self.pdf_font_expand_ratio[f as usize];
        for i0 in 0..=self.vf_local_font_num[bf as usize] as i32 - 1 {
            k = i0;
            lf = self.vf_default_font[bf as usize] as i32 + k;
            self.allocvffnts();
            self.vf_e_fnts[self.vf_nf as usize] = self.vf_e_fnts[lf as usize];
            self.vf_i_fnts[self.vf_nf as usize] = self
                .auto_expand_font(self.vf_i_fnts[lf as usize] as i32, e) as u16;
            self.copy_expand_params(
                self.vf_i_fnts[self.vf_nf as usize] as i32,
                self.vf_i_fnts[lf as usize] as i32,
                e,
            );
            self.vf_nf += 1;
        }
        self.vf_packet_base[f as usize] = self.vf_packet_base[bf as usize];
        self.vf_local_font_num[f as usize] = self.vf_local_font_num[bf as usize]
            as i32 as u16;
        self.vf_default_font[f as usize] = (self.vf_nf
            - self.vf_local_font_num[f as usize] as i32) as u16;
        self.pdf_font_type[f as usize] = VIRTUAL_FONT_TYPE as u8;
        ret = true;
        ret
    }
    /// Read `k` bytes as a signed integer from character packet.
    ///
    /// Some functions for processing character packets.
    ///
    /// §732
    pub fn packet_read_signed(&mut self, mut k: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut i: i32 = 0;
        self.pdfassert(k > 0 && k <= 4);
        i = self.packet_byte();
        if i >= 128 {
            i -= 256;
        }
        k -= 1;
        while k > 0 {
            i = i * 256 + self.packet_byte();
            k -= 1;
        }
        ret = i;
        ret
    }
    /// Read `k` bytes as an unsigned integer from character packet.
    ///
    /// §732
    pub fn packet_read_unsigned(&mut self, mut k: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut i: i32 = 0;
        self.pdfassert(k > 0 && k <= 4);
        i = self.packet_byte();
        if k == 4 && i >= 128 {
            self.vf_error(self.font_name[self.f as usize], 1021);
        }
        k -= 1;
        while k > 0 {
            i = i * 256 + self.packet_byte();
            k -= 1;
        }
        ret = i;
        ret
    }
    /// Get `k` bytes from packet as scaled.
    ///
    /// §732
    pub fn packet_scaled(&mut self, mut k: i32, mut fs: i32) -> i32 {
        let mut ret: i32 = 0;
        ret = {
            let t0 = self.packet_read_signed(k);
            self.store_scaled_f(t0, fs)
        };
        ret
    }
    /// Typeset the `DVI` commands in the character packet for character `c` in current font `f`.
    ///
    /// §732
    pub fn do_vf_packet(&mut self, mut vf_f: i32, mut c: i32) {
        let mut f: i32 = 0;
        let mut k: i32 = 0;
        let mut n: i32 = 0;
        let mut save_cur_h: i32 = 0;
        let mut save_cur_v: i32 = 0;
        let mut cmd: i32 = 0;
        let mut char_move: bool = false;
        let mut w: i32 = 0;
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let mut z: i32 = 0;
        let mut s: i32 = 0;
        self.vf_cur_s += 1;
        if self.vf_cur_s > VF_MAX_RECURSION {
            self.overflow(1116, VF_MAX_RECURSION);
        }
        save_cur_v = self.cur_v;
        save_cur_h = self.cur_h;
        self.push_packet_state();
        self.start_packet(vf_f, c);
        f = self.vf_i_fnts[self.vf_default_font[vf_f as usize] as i32 as usize]
            as i32;
        w = 0;
        x = 0;
        y = 0;
        z = 0;
        while self.vf_packet_length > 0 {
            'l22: {
                'l70: {
                    cmd = self.packet_byte();
                    if cmd >= SET_CHAR_0 && cmd <= 127 {
                        if !(self.font_bc[f as usize] as i32 <= cmd
                            && cmd <= self.font_ec[f as usize] as i32
                            && self
                                .font_info[(self.char_base[f as usize] + cmd) as usize]
                                .qqqq_b0() > MIN_QUARTERWORD)
                        {
                            self.char_warning(f, cmd);
                            break 'l22;
                        }
                        c = cmd;
                        char_move = true;
                        break 'l70;
                    } else if FNT_NUM_0 <= cmd && cmd <= 234 || cmd == FNT1 {
                        if cmd == FNT1 {
                            k = self.packet_byte();
                        } else {
                            k = cmd - FNT_NUM_0;
                        };
                        n = 0;
                        while n < self.vf_local_font_num[vf_f as usize] as i32
                            && self
                                .vf_e_fnts[(self.vf_default_font[vf_f as usize] as i32 + n)
                                as usize] != k
                        {
                            n += 1;
                        }
                        if n == self.vf_local_font_num[vf_f as usize] as i32 {
                            self.pdf_error(1090, 1117);
                        } else {
                            f = self
                                .vf_i_fnts[(self.vf_default_font[vf_f as usize] as i32 + n)
                                as usize] as i32;
                        };
                    } else {
                        match cmd {
                            PUSH => {
                                self.vf_stack[self.vf_stack_ptr as usize].stack_h = self
                                    .cur_h;
                                self.vf_stack[self.vf_stack_ptr as usize].stack_v = self
                                    .cur_v;
                                self.vf_stack[self.vf_stack_ptr as usize].stack_w = w;
                                self.vf_stack[self.vf_stack_ptr as usize].stack_x = x;
                                self.vf_stack[self.vf_stack_ptr as usize].stack_y = y;
                                self.vf_stack[self.vf_stack_ptr as usize].stack_z = z;
                                self.vf_stack_ptr += 1;
                            }
                            POP => {
                                self.vf_stack_ptr -= 1;
                                self.cur_h = self
                                    .vf_stack[self.vf_stack_ptr as usize]
                                    .stack_h;
                                self.cur_v = self
                                    .vf_stack[self.vf_stack_ptr as usize]
                                    .stack_v;
                                w = self.vf_stack[self.vf_stack_ptr as usize].stack_w;
                                x = self.vf_stack[self.vf_stack_ptr as usize].stack_x;
                                y = self.vf_stack[self.vf_stack_ptr as usize].stack_y;
                                z = self.vf_stack[self.vf_stack_ptr as usize].stack_z;
                            }
                            SET1 | 129 | 130 | 131 | PUT1 | 134 | 135 | 136 => {
                                if SET1 <= cmd && cmd <= 131 {
                                    let t0 = self.packet_read_unsigned(cmd - 127);
                                    self.set_tmp_int(t0);
                                    char_move = true;
                                } else {
                                    let t1 = self.packet_read_unsigned(cmd - 132);
                                    self.set_tmp_int(t1);
                                    char_move = false;
                                };
                                if !(self.font_bc[f as usize] as i32 <= self.tmp_int()
                                    && self.tmp_int() <= self.font_ec[f as usize] as i32
                                    && self
                                        .font_info[(self.char_base[f as usize] + self.tmp_int())
                                            as usize]
                                        .qqqq_b0() > MIN_QUARTERWORD)
                                {
                                    self.char_warning(f, self.tmp_int());
                                    break 'l22;
                                }
                                c = self.tmp_int();
                                break 'l70;
                            }
                            SET_RULE | PUT_RULE => {
                                self.rule_ht = self
                                    .packet_scaled(4, self.font_size[vf_f as usize]);
                                self.rule_wd = self
                                    .packet_scaled(4, self.font_size[vf_f as usize]);
                                if self.rule_wd > 0 && self.rule_ht > 0 {
                                    self.pdf_set_rule(
                                        self.cur_h,
                                        self.cur_v,
                                        self.rule_wd,
                                        self.rule_ht,
                                    );
                                    if cmd == SET_RULE {
                                        self.cur_h += self.rule_wd;
                                    }
                                }
                            }
                            RIGHT1 | 144 | 145 | 146 => {
                                self.cur_h = self.cur_h
                                    + self
                                        .packet_scaled(cmd - 142, self.font_size[vf_f as usize]);
                            }
                            W0 | W1 | 149 | 150 | 151 => {
                                if cmd > W0 {
                                    w = self
                                        .packet_scaled(cmd - W0, self.font_size[vf_f as usize]);
                                }
                                self.cur_h += w;
                            }
                            X0 | X1 | 154 | 155 | 156 => {
                                if cmd > X0 {
                                    x = self
                                        .packet_scaled(cmd - X0, self.font_size[vf_f as usize]);
                                }
                                self.cur_h += x;
                            }
                            DOWN1 | 158 | 159 | 160 => {
                                self.cur_v = self.cur_v
                                    + self
                                        .packet_scaled(cmd - 156, self.font_size[vf_f as usize]);
                            }
                            Y0 | Y1 | 163 | 164 | 165 => {
                                if cmd > Y0 {
                                    y = self
                                        .packet_scaled(cmd - Y0, self.font_size[vf_f as usize]);
                                }
                                self.cur_v += y;
                            }
                            Z0 | Z1 | 168 | 169 | 170 => {
                                if cmd > Z0 {
                                    z = self
                                        .packet_scaled(cmd - Z0, self.font_size[vf_f as usize]);
                                }
                                self.cur_v += z;
                            }
                            XXX1 | 240 | 241 | 242 => {
                                let t2 = self.packet_read_unsigned(cmd - 238);
                                self.set_tmp_int(t2);
                                if self.pool_ptr + self.tmp_int() > POOL_SIZE {
                                    self.overflow(259, POOL_SIZE - self.init_pool_ptr);
                                }
                                while self.tmp_int() > 0 {
                                    self.set_tmp_int(self.tmp_int() - 1);
                                    self.str_pool[self.pool_ptr as usize] = self.packet_byte()
                                        as u8;
                                    self.pool_ptr += 1;
                                }
                                s = self.make_string();
                                self.literal(s, 3, false);
                                self.flush_str(s);
                            }
                            _ => {
                                self.pdf_error(1090, 1118);
                            }
                        };
                    };
                    break 'l22;
                };
                if self.font_bc[f as usize] as i32 <= c
                    && c <= self.font_ec[f as usize] as i32
                    && self
                        .font_info[(self.char_base[f as usize] + c) as usize]
                        .qqqq_b0() > MIN_QUARTERWORD
                {
                    if self.pdf_font_type[f as usize] as i32 == NEW_FONT_TYPE {
                        self.do_vf(f);
                    }
                    if self.pdf_font_type[f as usize] as i32 == VIRTUAL_FONT_TYPE {
                        self.do_vf_packet(f, c);
                    } else {
                        self.pdf_begin_string(f);
                        self.pdf_print_char(f, c);
                        self.adv_char_width(f, c);
                    };
                } else {
                    self.char_warning(f, c);
                };
                if char_move {
                    self.cur_h
                        += self
                            .font_info[(self.width_base[f as usize]
                                + self
                                    .font_info[(self.char_base[f as usize] + c) as usize]
                                    .qqqq_b0()) as usize]
                            .int();
                }
            };
        }
        self.pop_packet_state();
        self.cur_v = save_cur_v;
        self.cur_h = save_cur_h;
        self.vf_cur_s -= 1;
    }
}
