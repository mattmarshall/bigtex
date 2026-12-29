//! Part 47: Shipping characters out
//!
//! # §1149
//!
//! The `ship_out` procedure, to be described below, is given a pointer to
//! an edge structure. Its mission is to describe the positive pixels
//! in `GF` form, outputting a “character” to `gf_file`.
//!
//! Several global variables hold information about the font file as a whole: `gf_min_m`, `gf_max_m`, `gf_min_n`, and `gf_max_n` are the minimum and
//! maximum `GF` coordinates output so far; `gf_prev_ptr` is the byte number
//! following the preamble or the last `eoc` command in the output;
//! `total_chars` is the total number of characters (i.e., `boc..eoc` segments)
//! shipped out.  There’s also an array, `char_ptr`, containing the starting
//! positions of each character in the file, as required for the postamble. If
//! character code `c` has not yet been output, `char_ptr[c]=-1`.
//!
//! # §1151
//!
//! The `GF` bytes are output to a buffer instead of being sent
//! byte-by-byte to `gf_file`, because this tends to save a lot of
//! subroutine-call overhead. METAFONT uses the same conventions for `gf_file`
//! as TeX uses for its `dvi_file`; hence if system-dependent
//! changes are needed, they should probably be the same for both programs.
//!
//! The output buffer is divided into two parts of equal size; the bytes found
//! in `gf_buf[0..half_buf-1]` constitute the first half, and those in
//! `gf_buf[half_buf..gf_buf_size-1]` constitute the second. The global
//! variable `gf_ptr` points to the position that will receive the next
//! output byte. When `gf_ptr` reaches `gf_limit`, which is always equal
//! to one of the two values `half_buf` or `gf_buf_size`, the half buffer that
//! is about to be invaded next is sent to the output and `gf_limit` is
//! changed to its other value. Thus, there is always at least a half buffer’s
//! worth of information present, except at the very beginning of the job.
//!
//! Bytes of the `GF` file are numbered sequentially starting with 0;
//! the next byte to be generated will be number `gf_offset+gf_ptr`.
//!
//! # §1152
//!
//! Some systems may find it more efficient to make `gf_buf` a `packed`
//! array, since output of four bytes at once may be facilitated.
//!
//! # §1153
//!
//! Initially the buffer is all in one piece; we will output half of it only
//! after it first fills up.
//!
//! # §1156
//!
//! Here is how we clean out the buffer when METAFONT is all through; `gf_ptr`
//! will be a multiple of 4.
//!
//! # §1162
//!
//! Two of the parameters to `gf_boc` are global.
//!
//! # §1169
//!
//! In this loop, `prev_w` represents the weight at column `prev_m`, which is
//! the most recent column reflected in the output so far; `w` represents the
//! weight at column `m`, which is the most recent column in the edge data.
//! Several edges might cancel at the same column position, so we need to
//! look ahead to column `mm` before actually outputting anything.
//!
//! # §1175
//!
//! Now that we’ve finished `ship_out`, let’s look at the other commands
//! by which a user can send things to the `GF` file.
//!
//! # §1182
//!
//! At the end of the program we must finish things off by writing the postamble.
//! The `TFM` information should have been computed first.
//!
//! An integer variable `k` and a `scaled` variable `x` will be declared for
//! use by this routine.
use super::*;
impl Mf {
    /// The actual output of `gf_buf[a..b]` to `gf_file` is performed by calling
    /// `write_gf(a,b)`. It is safe to assume that `a` and `b+1` will both be
    /// multiples of 4 when `write_gf(a,b)` is called; therefore it is possible on
    /// many machines to use efficient methods to pack four bytes per word and to
    /// output an array of words with one system call.
    ///
    /// §1154
    pub fn write_gf(&mut self, mut a: i32, mut b: i32) {
        let mut k: i32 = 0;
        for i0 in a..=b {
            k = i0;
            self.gf_file.write_item(self.gf_buf[k as usize] as i32 as u8);
        }
    }
    /// Outputs half of the buffer.
    ///
    /// To put a byte in the buffer without paying the cost of invoking a procedure
    /// each time, we use the macro `gf_out`.
    ///
    /// §1155
    pub fn gf_swap(&mut self) {
        if self.gf_limit == GF_BUF_SIZE {
            self.write_gf(0, self.half_buf - 1);
            self.gf_limit = self.half_buf;
            self.gf_offset += GF_BUF_SIZE;
            self.gf_ptr = 0;
        } else {
            self.write_gf(self.half_buf, GF_BUF_SIZE - 1);
            self.gf_limit = GF_BUF_SIZE;
        };
    }
    /// The `gf_four` procedure outputs four bytes in two’s complement notation,
    /// without risking arithmetic overflow.
    ///
    /// §1157
    pub fn gf_four(&mut self, mut x: i32) {
        if x >= 0 {
            self.gf_buf[self.gf_ptr as usize] = (x / 16777216) as u8;
            self.gf_ptr += 1;
            if self.gf_ptr == self.gf_limit {
                self.gf_swap();
            }
        } else {
            x += 1073741824;
            x += 1073741824;
            self.gf_buf[self.gf_ptr as usize] = (x / 16777216 + 128) as u8;
            self.gf_ptr += 1;
            if self.gf_ptr == self.gf_limit {
                self.gf_swap();
            }
        };
        x = x % 16777216;
        self.gf_buf[self.gf_ptr as usize] = (x / 65536) as u8;
        self.gf_ptr += 1;
        if self.gf_ptr == self.gf_limit {
            self.gf_swap();
        }
        x = x % 65536;
        self.gf_buf[self.gf_ptr as usize] = (x / 256) as u8;
        self.gf_ptr += 1;
        if self.gf_ptr == self.gf_limit {
            self.gf_swap();
        }
        self.gf_buf[self.gf_ptr as usize] = (x % 256) as u8;
        self.gf_ptr += 1;
        if self.gf_ptr == self.gf_limit {
            self.gf_swap();
        }
    }
    /// Of course, it’s even easier to output just two or three bytes.
    ///
    /// §1158
    pub fn gf_two(&mut self, mut x: i32) {
        self.gf_buf[self.gf_ptr as usize] = (x / 256) as u8;
        self.gf_ptr += 1;
        if self.gf_ptr == self.gf_limit {
            self.gf_swap();
        }
        self.gf_buf[self.gf_ptr as usize] = (x % 256) as u8;
        self.gf_ptr += 1;
        if self.gf_ptr == self.gf_limit {
            self.gf_swap();
        }
    }
    /// §1158
    pub fn gf_three(&mut self, mut x: i32) {
        self.gf_buf[self.gf_ptr as usize] = (x / 65536) as u8;
        self.gf_ptr += 1;
        if self.gf_ptr == self.gf_limit {
            self.gf_swap();
        }
        self.gf_buf[self.gf_ptr as usize] = (x % 65536 / 256) as u8;
        self.gf_ptr += 1;
        if self.gf_ptr == self.gf_limit {
            self.gf_swap();
        }
        self.gf_buf[self.gf_ptr as usize] = (x % 256) as u8;
        self.gf_ptr += 1;
        if self.gf_ptr == self.gf_limit {
            self.gf_swap();
        }
    }
    /// Here `0<=d<65536`.
    ///
    /// We need a simple routine to generate a `paint`
    /// command of the appropriate type.
    ///
    /// §1159
    pub fn gf_paint(&mut self, mut d: i32) {
        if d < 64 {
            self.gf_buf[self.gf_ptr as usize] = (PAINT_0 + d) as u8;
            self.gf_ptr += 1;
            if self.gf_ptr == self.gf_limit {
                self.gf_swap();
            }
        } else if d < 256 {
            self.gf_buf[self.gf_ptr as usize] = PAINT1 as u8;
            self.gf_ptr += 1;
            if self.gf_ptr == self.gf_limit {
                self.gf_swap();
            }
            self.gf_buf[self.gf_ptr as usize] = d as u8;
            self.gf_ptr += 1;
            if self.gf_ptr == self.gf_limit {
                self.gf_swap();
            }
        } else {
            self.gf_buf[self.gf_ptr as usize] = 65;
            self.gf_ptr += 1;
            if self.gf_ptr == self.gf_limit {
                self.gf_swap();
            }
            self.gf_two(d);
        };
    }
    /// And `gf_string` outputs one or two strings. If the first string number
    /// is nonzero, an `xxx` command is generated.
    ///
    /// §1160
    pub fn gf_string(&mut self, mut s: i32, mut t: i32) {
        let mut k: i32 = 0;
        let mut l: i32 = 0;
        if s != 0 {
            l = self.length(s);
            if t != 0 {
                l += self.length(t);
            }
            if l <= 255 {
                self.gf_buf[self.gf_ptr as usize] = XXX1 as u8;
                self.gf_ptr += 1;
                if self.gf_ptr == self.gf_limit {
                    self.gf_swap();
                }
                self.gf_buf[self.gf_ptr as usize] = l as u8;
                self.gf_ptr += 1;
                if self.gf_ptr == self.gf_limit {
                    self.gf_swap();
                }
            } else {
                self.gf_buf[self.gf_ptr as usize] = XXX3 as u8;
                self.gf_ptr += 1;
                if self.gf_ptr == self.gf_limit {
                    self.gf_swap();
                }
                self.gf_three(l);
            };
            for i0 in self.str_start[s as usize]
                as i32..=self.str_start[(s + 1) as usize] as i32 - 1
            {
                k = i0;
                self.gf_buf[self.gf_ptr as usize] = self.str_pool[k as usize] as i32
                    as u8;
                self.gf_ptr += 1;
                if self.gf_ptr == self.gf_limit {
                    self.gf_swap();
                }
            }
        }
        if t != 0 {
            for i1 in self.str_start[t as usize]
                as i32..=self.str_start[(t + 1) as usize] as i32 - 1
            {
                k = i1;
                self.gf_buf[self.gf_ptr as usize] = self.str_pool[k as usize] as i32
                    as u8;
                self.gf_ptr += 1;
                if self.gf_ptr == self.gf_limit {
                    self.gf_swap();
                }
            }
        }
    }
    /// The choice between `boc` commands is handled by `gf_boc`.
    ///
    /// §1161
    pub fn gf_boc(
        &mut self,
        mut min_m: i32,
        mut max_m: i32,
        mut min_n: i32,
        mut max_n: i32,
    ) {
        if min_m < self.gf_min_m {
            self.gf_min_m = min_m;
        }
        if max_n > self.gf_max_n {
            self.gf_max_n = max_n;
        }
        if self.boc_p == -1 {
            if self.boc_c >= 0 {
                if self.boc_c < 256 {
                    if max_m - min_m >= 0 {
                        if max_m - min_m < 256 {
                            if max_m >= 0 {
                                if max_m < 256 {
                                    if max_n - min_n >= 0 {
                                        if max_n - min_n < 256 {
                                            if max_n >= 0 {
                                                if max_n < 256 {
                                                    self.gf_buf[self.gf_ptr as usize] = BOC1 as u8;
                                                    self.gf_ptr += 1;
                                                    if self.gf_ptr == self.gf_limit {
                                                        self.gf_swap();
                                                    }
                                                    self.gf_buf[self.gf_ptr as usize] = self.boc_c as u8;
                                                    self.gf_ptr += 1;
                                                    if self.gf_ptr == self.gf_limit {
                                                        self.gf_swap();
                                                    }
                                                    self.gf_buf[self.gf_ptr as usize] = (max_m - min_m) as u8;
                                                    self.gf_ptr += 1;
                                                    if self.gf_ptr == self.gf_limit {
                                                        self.gf_swap();
                                                    }
                                                    self.gf_buf[self.gf_ptr as usize] = max_m as u8;
                                                    self.gf_ptr += 1;
                                                    if self.gf_ptr == self.gf_limit {
                                                        self.gf_swap();
                                                    }
                                                    self.gf_buf[self.gf_ptr as usize] = (max_n - min_n) as u8;
                                                    self.gf_ptr += 1;
                                                    if self.gf_ptr == self.gf_limit {
                                                        self.gf_swap();
                                                    }
                                                    self.gf_buf[self.gf_ptr as usize] = max_n as u8;
                                                    self.gf_ptr += 1;
                                                    if self.gf_ptr == self.gf_limit {
                                                        self.gf_swap();
                                                    }
                                                    return;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        self.gf_buf[self.gf_ptr as usize] = BOC as u8;
        self.gf_ptr += 1;
        if self.gf_ptr == self.gf_limit {
            self.gf_swap();
        }
        self.gf_four(self.boc_c);
        self.gf_four(self.boc_p);
        self.gf_four(min_m);
        self.gf_four(max_m);
        self.gf_four(min_n);
        self.gf_four(max_n);
    }
    /// Here is a routine that gets a `GF` file off to a good start.
    ///
    /// §1163
    pub fn init_gf(&mut self) {
        let mut k: i32 = 0;
        let mut t: i32 = 0;
        self.gf_min_m = 4096;
        self.gf_max_m = -4096;
        self.gf_min_n = 4096;
        self.gf_max_n = -4096;
        for i0 in 0..=255 {
            k = i0;
            self.char_ptr[k as usize] = -1;
        }
        if self.internal[26] <= 0 {
            self.gf_ext = 1054;
        } else {
            self.old_setting = self.selector;
            self.selector = NEW_STRING;
            self.print_char(46);
            let t1 = self.make_scaled(self.internal[26], 59429463);
            self.print_int(t1);
            self.print(1055);
            self.gf_ext = self.make_string();
            self.selector = self.old_setting;
        };
        if self.job_name == 0 {
            self.open_log_file();
        }
        self.pack_job_name(self.gf_ext);
        while !{
            let mut t2 = take(&mut self.gf_file);
            let r3 = self.b_open_out(&mut t2);
            self.gf_file = t2;
            r3
        } {
            self.prompt_file_name(756, self.gf_ext);
        }
        self.output_file_name = {
            let mut t4 = take(&mut self.gf_file);
            let r5 = self.b_make_name_string(&mut t4);
            self.gf_file = t4;
            r5
        };
        self.gf_buf[self.gf_ptr as usize] = PRE as u8;
        self.gf_ptr += 1;
        if self.gf_ptr == self.gf_limit {
            self.gf_swap();
        }
        self.gf_buf[self.gf_ptr as usize] = GF_ID_BYTE as u8;
        self.gf_ptr += 1;
        if self.gf_ptr == self.gf_limit {
            self.gf_swap();
        }
        self.old_setting = self.selector;
        self.selector = NEW_STRING;
        self.print(1053);
        let t6 = self.round_unscaled(self.internal[13]);
        self.print_int(t6);
        self.print_char(46);
        let t7 = self.round_unscaled(self.internal[14]);
        self.print_dd(t7);
        self.print_char(46);
        let t8 = self.round_unscaled(self.internal[15]);
        self.print_dd(t8);
        self.print_char(58);
        t = self.round_unscaled(self.internal[16]);
        self.print_dd(t / 60);
        self.print_dd(t % 60);
        self.selector = self.old_setting;
        self.gf_buf[self.gf_ptr as usize] = self.cur_length() as u8;
        self.gf_ptr += 1;
        if self.gf_ptr == self.gf_limit {
            self.gf_swap();
        }
        let t9 = self.make_string();
        self.gf_string(0, t9);
        self.str_ptr -= 1;
        self.pool_ptr = self.str_start[self.str_ptr as usize] as i32;
        self.gf_prev_ptr = self.gf_offset + self.gf_ptr;
    }
    /// With those preliminaries out of the way, `ship_out` is not especially
    /// difficult.
    ///
    /// §1165
    pub fn ship_out(&mut self, mut c: i32) {
        let mut f: i32 = 0;
        let mut prev_m: i32 = 0;
        let mut m: i32 = 0;
        let mut mm: i32 = 0;
        let mut prev_n: i32 = 0;
        let mut n: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut prev_w: i32 = 0;
        let mut w: i32 = 0;
        let mut ww: i32 = 0;
        let mut d: i32 = 0;
        let mut delta: i32 = 0;
        let mut cur_min_m: i32 = 0;
        let mut x_off: i32 = 0;
        let mut y_off: i32 = 0;
        if self.output_file_name == 0 {
            self.init_gf();
        }
        f = self.round_unscaled(self.internal[18]);
        x_off = self.round_unscaled(self.internal[28]);
        y_off = self.round_unscaled(self.internal[29]);
        if self.term_offset > MAX_PRINT_LINE - 9 {
            self.print_ln();
        } else if self.term_offset > 0 || self.file_offset > 0 {
            self.print_char(32);
        }
        self.print_char(91);
        self.print_int(c);
        if f != 0 {
            self.print_char(46);
            self.print_int(f);
        }
        self.term_out.flush();
        self.boc_c = 256 * f + c;
        self.boc_p = self.char_ptr[c as usize];
        self.char_ptr[c as usize] = self.gf_prev_ptr;
        if self.internal[33] > 0 {
            if x_off != 0 {
                self.gf_string(438, 0);
                self.gf_buf[self.gf_ptr as usize] = YYY as u8;
                self.gf_ptr += 1;
                if self.gf_ptr == self.gf_limit {
                    self.gf_swap();
                }
                self.gf_four(x_off * 65536);
            }
            if y_off != 0 {
                self.gf_string(439, 0);
                self.gf_buf[self.gf_ptr as usize] = YYY as u8;
                self.gf_ptr += 1;
                if self.gf_ptr == self.gf_limit {
                    self.gf_swap();
                }
                self.gf_four(y_off * 65536);
            }
        }
        prev_n = 4096;
        p = self.info(self.cur_edges);
        n = self.n_max(self.cur_edges) - ZERO_FIELD;
        while p != self.cur_edges {
            if self.unsorted(p) > 1 {
                self.sort_edges(p);
            }
            q = self.sorted(p);
            w = 0;
            prev_m = -268435456;
            ww = 0;
            prev_w = 0;
            m = prev_m;
            loop {
                if q == 30000 {
                    mm = 268435456;
                } else {
                    d = self.info(q);
                    mm = d / 8;
                    ww = ww + d % 8 - ZERO_W;
                };
                if mm != m {
                    if prev_w <= 0 {
                        if w > 0 {
                            if prev_m == -268435456 {
                                'l30: {
                                    if prev_n == 4096 {
                                        self.gf_boc(
                                            self.m_min(self.cur_edges) + x_off - ZERO_FIELD,
                                            self.m_max(self.cur_edges) + x_off - ZERO_FIELD,
                                            self.n_min(self.cur_edges) + y_off - ZERO_FIELD,
                                            n + y_off,
                                        );
                                        cur_min_m = self.m_min(self.cur_edges) - ZERO_FIELD
                                            + self.m_offset(self.cur_edges);
                                    } else if prev_n > n + 1 {
                                        delta = prev_n - n - 1;
                                        if delta < 256 {
                                            self.gf_buf[self.gf_ptr as usize] = SKIP1 as u8;
                                            self.gf_ptr += 1;
                                            if self.gf_ptr == self.gf_limit {
                                                self.gf_swap();
                                            }
                                            self.gf_buf[self.gf_ptr as usize] = delta as u8;
                                            self.gf_ptr += 1;
                                            if self.gf_ptr == self.gf_limit {
                                                self.gf_swap();
                                            }
                                        } else {
                                            self.gf_buf[self.gf_ptr as usize] = 72;
                                            self.gf_ptr += 1;
                                            if self.gf_ptr == self.gf_limit {
                                                self.gf_swap();
                                            }
                                            self.gf_two(delta);
                                        };
                                    } else {
                                        delta = m - cur_min_m;
                                        if delta > MAX_NEW_ROW {
                                            self.gf_buf[self.gf_ptr as usize] = SKIP0 as u8;
                                            self.gf_ptr += 1;
                                            if self.gf_ptr == self.gf_limit {
                                                self.gf_swap();
                                            }
                                        } else {
                                            self.gf_buf[self.gf_ptr as usize] = (NEW_ROW_0 + delta)
                                                as u8;
                                            self.gf_ptr += 1;
                                            if self.gf_ptr == self.gf_limit {
                                                self.gf_swap();
                                            }
                                            break 'l30;
                                        };
                                    };
                                    self.gf_paint(m - cur_min_m);
                                };
                                prev_n = n;
                            } else {
                                self.gf_paint(m - prev_m);
                            };
                            prev_m = m;
                            prev_w = w;
                        }
                    } else if w <= 0 {
                        self.gf_paint(m - prev_m);
                        prev_m = m;
                        prev_w = w;
                    }
                    m = mm;
                }
                w = ww;
                q = self.link(q);
                if mm == 268435456 {
                    break;
                }
            };
            if w != 0 {
                self.print_nl(1057);
            }
            if prev_m - self.m_offset(self.cur_edges) + x_off > self.gf_max_m {
                self.gf_max_m = prev_m - self.m_offset(self.cur_edges) + x_off;
            }
            p = self.info(p);
            n -= 1;
        }
        if prev_n == 4096 {
            self.gf_boc(0, 0, 0, 0);
            if self.gf_max_m < 0 {
                self.gf_max_m = 0;
            }
            if self.gf_min_n > 0 {
                self.gf_min_n = 0;
            }
        } else if prev_n + y_off < self.gf_min_n {
            self.gf_min_n = prev_n + y_off;
        }
        self.gf_buf[self.gf_ptr as usize] = EOC as u8;
        self.gf_ptr += 1;
        if self.gf_ptr == self.gf_limit {
            self.gf_swap();
        }
        self.gf_prev_ptr = self.gf_offset + self.gf_ptr;
        self.total_chars += 1;
        self.print_char(93);
        self.term_out.flush();
        if self.internal[10] > 0 {
            self.print_edges(1056, true, x_off, y_off);
        }
    }
    /// §1177
    pub fn do_special(&mut self) {
        let mut m: i32 = 0;
        m = self.cur_mod;
        self.get_x_next();
        self.scan_expression();
        if self.internal[33] >= 0 {
            if self.cur_type != m {
                self.disp_err(MEM_MIN, 1060);
                self.help_ptr = 1;
                self.help_line[0] = 1061;
                self.put_get_error();
            } else {
                if self.output_file_name == 0 {
                    self.init_gf();
                }
                if m == STRING_TYPE {
                    self.gf_string(self.cur_exp, 0);
                } else {
                    self.gf_buf[self.gf_ptr as usize] = YYY as u8;
                    self.gf_ptr += 1;
                    if self.gf_ptr == self.gf_limit {
                        self.gf_swap();
                    }
                    self.gf_four(self.cur_exp);
                };
            };
        }
        self.flush_cur_exp(0);
    }
}
