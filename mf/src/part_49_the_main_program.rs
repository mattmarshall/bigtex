//! Part 49: The main program
//!
//! # §1202
//!
//! This is it: the part of METAFONT that executes all those procedures we have
//! written.
//!
//! Well—almost. We haven’t put the parsing subroutines into the
//! program yet; and we’d better leave space for a few more routines that may
//! have been forgotten.
//!
//! # §1203
//!
//! We’ve noted that there are two versions of METAFONT84. One, called `INIMF`,
//! has to be run first; it initializes everything from scratch, without
//! reading a base file, and it has the capability of dumping a base file.
//! The other one is called ‘`VIRMF`’; it is a “virgin” program that needs
//! to input a base file in order to get started. `VIRMF` typically has
//! a bit more memory capacity than `INIMF`, because it does not need the
//! space consumed by the dumping/undumping routines and the numerous calls on
//! `primitive`, etc.
//!
//! The `VIRMF` program cannot read a base file instantaneously, of course;
//! the best implementations therefore allow for production versions of METAFONT that
//! not only avoid the loading routine for Pascal object code, they also have
//! a base file pre-loaded. This is impossible to do if we stick to standard
//! Pascal; but there is a simple way to fool many systems into avoiding the
//! initialization, as follows: (1) We declare a global integer variable
//! called `ready_already`. The probability is negligible that this
//! variable holds any particular value like 314159 when `VIRMF` is first
//! loaded. (2) After we have read in a base file and initialized
//! everything, we set `ready_already:=314159`. (3) Soon `VIRMF`
//! will print ‘`*`’, waiting for more input; and at this point we
//! interrupt the program and save its core image in some form that the
//! operating system can reload speedily. (4) When that core image is
//! activated, the program starts again at the beginning; but now
//! `ready_already=314159` and all the other global variables have
//! their initial values too. The former chastity has vanished!
//!
//! In other words, if we allow ourselves to test the condition
//! `ready_already=314159`, before `ready_already` has been
//! assigned a value, we can avoid the lengthy initialization. Dirty tricks
//! rarely pay off so handsomely.
//!
//! On systems that allow such preloading, the standard program called `MF`
//! should be the one that has `plain` base preloaded, since that agrees
//! with *The METAFONTbook*.  Other versions, e.g., `CMMF`,
//! should also be provided for commonly used bases such as `cmbase`.
//!
//! # §1206
//!
//! We want to finish the `GF` file if and only if it has already been started;
//! this will be true if and only if `gf_prev_ptr` is positive.
//! We want to produce a `TFM` file if and only if `fontmaking` is positive.
//! The `TFM` widths must be computed if there’s a `GF` file, even if
//! there’s going to be no `TFM` file.
//!
//! We reclaim all of the variable-size memory at this point, so that
//! there is no chance of another memory overflow after the memory capacity
//! has already been exceeded.
//!
//! # §1208
//!
//! The present section goes directly to the log file instead of using
//! `print` commands, because there’s no need for these strings to take
//! up `str_pool` memory when a non-**stat** version of METAFONT is being used.
//!
//! # §1211
//!
//! When we begin the following code, METAFONT’s tables may still contain garbage;
//! the strings might not even be present. Thus we must proceed cautiously to get
//! bootstrapped in.
//!
//! But when we finish this part of the program, METAFONT is ready to call on the
//! `main_control` routine to do its work.
use super::*;
impl Mf {
    /// Here we do whatever is needed to complete METAFONT’s job gracefully on the
    /// local operating system. The code here might come into play after a fatal
    /// error; it must therefore consist entirely of “safe” operations that
    /// cannot produce error messages. For example, it would be a mistake to call
    /// `str_room` or `make_string` at this time, because a call on `overflow`
    /// might lead to an infinite loop.
    ///
    /// If `final_cleanup` is bypassed, this program doesn’t bother to close
    /// the input files that may still be open.
    ///
    /// §1205
    pub fn close_files_and_terminate(&mut self) {
        let mut k: i32 = 0;
        let mut lh: i32 = 0;
        let mut lk_offset: i32 = 0;
        let mut p: i32 = 0;
        let mut x: i32 = 0;
        if self.gf_prev_ptr > 0 || self.internal[32] > 0 {
            self.rover = 23;
            self.set_link(self.rover, 65535);
            self.lo_mem_max = self.hi_mem_min - 1;
            if self.lo_mem_max - self.rover > 65535 {
                self.lo_mem_max = 65535 + self.rover;
            }
            self.set_info(self.rover, self.lo_mem_max - self.rover);
            self.set_llink(self.rover, self.rover);
            self.set_rlink(self.rover, self.rover);
            self.set_link(self.lo_mem_max, MEM_MIN);
            self.set_info(self.lo_mem_max, MEM_MIN);
            self.set_link(29999, 19);
            for i0 in self.bc..=self.ec {
                k = i0;
                if self.char_exists[k as usize] {
                    self.tfm_width[k as usize] = self
                        .sort_in(self.tfm_width[k as usize]);
                }
            }
            self.nw = self.skimp(255) + 1;
            self.dimen_head[0] = self.link(29999) as u16;
            if self.perturbation >= 4096 {
                self.tfm_warning(CHAR_WD);
            }
            self.fix_design_size();
            self.fix_check_sum();
            if self.internal[32] > 0 {
                self.set_link(29999, 19);
                for i1 in self.bc..=self.ec {
                    k = i1;
                    if self.char_exists[k as usize] {
                        if self.tfm_height[k as usize] == 0 {
                            self.tfm_height[k as usize] = 15;
                        } else {
                            self.tfm_height[k as usize] = self
                                .sort_in(self.tfm_height[k as usize]);
                        };
                    }
                }
                self.nh = self.skimp(15) + 1;
                self.dimen_head[1] = self.link(29999) as u16;
                if self.perturbation >= 4096 {
                    self.tfm_warning(CHAR_HT);
                }
                self.set_link(29999, 19);
                for i2 in self.bc..=self.ec {
                    k = i2;
                    if self.char_exists[k as usize] {
                        if self.tfm_depth[k as usize] == 0 {
                            self.tfm_depth[k as usize] = 15;
                        } else {
                            self.tfm_depth[k as usize] = self
                                .sort_in(self.tfm_depth[k as usize]);
                        };
                    }
                }
                self.nd = self.skimp(15) + 1;
                self.dimen_head[2] = self.link(29999) as u16;
                if self.perturbation >= 4096 {
                    self.tfm_warning(CHAR_DP);
                }
                self.set_link(29999, 19);
                for i3 in self.bc..=self.ec {
                    k = i3;
                    if self.char_exists[k as usize] {
                        if self.tfm_ital_corr[k as usize] == 0 {
                            self.tfm_ital_corr[k as usize] = 15;
                        } else {
                            self.tfm_ital_corr[k as usize] = self
                                .sort_in(self.tfm_ital_corr[k as usize]);
                        };
                    }
                }
                self.ni = self.skimp(63) + 1;
                self.dimen_head[3] = self.link(29999) as u16;
                if self.perturbation >= 4096 {
                    self.tfm_warning(CHAR_IC);
                }
                self.internal[32] = 0;
                if self.job_name == 0 {
                    self.open_log_file();
                }
                self.pack_job_name(1045);
                while !{
                    let mut t4 = take(&mut self.tfm_file);
                    let r5 = self.b_open_out(&mut t4);
                    self.tfm_file = t4;
                    r5
                } {
                    self.prompt_file_name(1046, 1045);
                }
                self.metric_file_name = {
                    let mut t6 = take(&mut self.tfm_file);
                    let r7 = self.b_make_name_string(&mut t6);
                    self.tfm_file = t6;
                    r7
                };
                k = HEADER_SIZE;
                while (self.header_byte[(k - 1) as usize] as i32) < 0 {
                    k -= 1;
                }
                lh = (k + 3) / 4;
                if self.bc > self.ec {
                    self.bc = 1;
                }
                self.bchar = self.round_unscaled(self.internal[40]);
                if self.bchar < 0 || self.bchar > 255 {
                    self.bchar = -1;
                    self.lk_started = false;
                    lk_offset = 0;
                } else {
                    self.lk_started = true;
                    lk_offset = 1;
                };
                k = self.label_ptr;
                if self.label_loc[k as usize] as i32 + lk_offset > 255 {
                    lk_offset = 0;
                    self.lk_started = false;
                    loop {
                        self
                            .char_remainder[self.label_char[(k - 1) as usize] as i32
                            as usize] = lk_offset as u16;
                        while self.label_loc[(k - 1) as usize] as i32
                            == self.label_loc[k as usize] as i32
                        {
                            k -= 1;
                            self
                                .char_remainder[self.label_char[(k - 1) as usize] as i32
                                as usize] = lk_offset as u16;
                        }
                        lk_offset += 1;
                        k -= 1;
                        if lk_offset + (self.label_loc[k as usize] as i32) < 256 {
                            break;
                        }
                    };
                }
                if lk_offset > 0 {
                    while k > 0 {
                        self
                            .char_remainder[self.label_char[(k - 1) as usize] as i32
                            as usize] = (self
                            .char_remainder[self.label_char[(k - 1) as usize] as i32
                            as usize] as i32 + lk_offset) as u16;
                        k -= 1;
                    }
                }
                if self.bch_label < LIG_TABLE_SIZE {
                    self.set_skip_byte(self.nl, 255);
                    self.set_next_char(self.nl, 0);
                    self.set_op_byte(self.nl, (self.bch_label + lk_offset) / 256);
                    self.set_rem_byte(self.nl, (self.bch_label + lk_offset) % 256);
                    self.nl += 1;
                }
                self.tfm_two(
                    6 + lh + (self.ec - self.bc + 1) + self.nw + self.nh + self.nd
                        + self.ni + self.nl + lk_offset + self.nk + self.ne + self.np,
                );
                self.tfm_two(lh);
                self.tfm_two(self.bc);
                self.tfm_two(self.ec);
                self.tfm_two(self.nw);
                self.tfm_two(self.nh);
                self.tfm_two(self.nd);
                self.tfm_two(self.ni);
                self.tfm_two(self.nl + lk_offset);
                self.tfm_two(self.nk);
                self.tfm_two(self.ne);
                self.tfm_two(self.np);
                for i8 in 1..=4 * lh {
                    k = i8;
                    if (self.header_byte[(k - 1) as usize] as i32) < 0 {
                        self.header_byte[(k - 1) as usize] = 0;
                    }
                    self.tfm_file
                        .write_item(self.header_byte[(k - 1) as usize] as i32 as u8);
                }
                for i9 in self.bc..=self.ec {
                    k = i9;
                    if !self.char_exists[k as usize] {
                        self.tfm_four(0);
                    } else {
                        self.tfm_file
                            .write_item(self.info(self.tfm_width[k as usize]) as u8);
                        self.tfm_file
                            .write_item(
                                (self.info(self.tfm_height[k as usize]) * 16
                                    + self.info(self.tfm_depth[k as usize])) as u8,
                            );
                        self.tfm_file
                            .write_item(
                                (self.info(self.tfm_ital_corr[k as usize]) * 4
                                    + self.char_tag[k as usize] as i32) as u8,
                            );
                        self.tfm_file
                            .write_item(self.char_remainder[k as usize] as i32 as u8);
                    };
                }
                self.tfm_changed = 0;
                for i10 in 1..=4 {
                    k = i10;
                    self.tfm_four(0);
                    p = self.dimen_head[(k - 1) as usize] as i32;
                    while p != 19 {
                        let t11 = self.dimen_out(self.value(p));
                        self.tfm_four(t11);
                        p = self.link(p);
                    }
                }
                for i12 in 0..=255 {
                    k = i12;
                    if (self.skip_table[k as usize] as i32) < LIG_TABLE_SIZE {
                        self.print_nl(1048);
                        self.print_int(k);
                        self.print(1049);
                        self.ll = self.skip_table[k as usize] as i32;
                        loop {
                            self.lll = self.skip_byte(self.ll);
                            self.set_skip_byte(self.ll, STOP_FLAG);
                            self.ll -= self.lll;
                            if self.lll == 0 {
                                break;
                            }
                        };
                    }
                }
                if self.lk_started {
                    self.tfm_file.write_item(255);
                    self.tfm_file.write_item(self.bchar as u8);
                    self.tfm_two(0);
                } else {
                    for i13 in 1..=lk_offset {
                        k = i13;
                        self.ll = self.label_loc[self.label_ptr as usize] as i32;
                        if self.bchar < 0 {
                            self.tfm_file.write_item(254);
                            self.tfm_file.write_item(0);
                        } else {
                            self.tfm_file.write_item(255);
                            self.tfm_file.write_item(self.bchar as u8);
                        };
                        self.tfm_two(self.ll + lk_offset);
                        loop {
                            self.label_ptr -= 1;
                            if (self.label_loc[self.label_ptr as usize] as i32)
                                < self.ll
                            {
                                break;
                            }
                        };
                    }
                };
                for i14 in 0..=self.nl - 1 {
                    k = i14;
                    self.tfm_qqqq(self.lig_kern[k as usize]);
                }
                for i15 in 0..=self.nk - 1 {
                    k = i15;
                    let t16 = self.dimen_out(self.kern[k as usize]);
                    self.tfm_four(t16);
                }
                for i17 in 0..=self.ne - 1 {
                    k = i17;
                    self.tfm_qqqq(self.exten[k as usize]);
                }
                for i18 in 1..=self.np {
                    k = i18;
                    if k == 1 {
                        if (self.param[0]).abs() < 134217728 {
                            self.tfm_four(self.param[0] * 16);
                        } else {
                            self.tfm_changed += 1;
                            if self.param[0] > 0 {
                                self.tfm_four(2147483647);
                            } else {
                                self.tfm_four(-2147483647);
                            };
                        };
                    } else {
                        let t19 = self.dimen_out(self.param[(k - 1) as usize]);
                        self.tfm_four(t19);
                    };
                }
                if self.tfm_changed > 0 {
                    if self.tfm_changed == 1 {
                        self.print_nl(1050);
                    } else {
                        self.print_nl(40);
                        self.print_int(self.tfm_changed);
                        self.print(1051);
                    };
                    self.print(1052);
                }
                self.print_nl(1047);
                self.slow_print(self.metric_file_name);
                self.print_char(46);
                let mut t20 = take(&mut self.tfm_file);
                let r21 = self.b_close(&mut t20);
                self.tfm_file = t20;
                r21;
            }
            if self.gf_prev_ptr > 0 {
                self.gf_buf[self.gf_ptr as usize] = POST as u8;
                self.gf_ptr += 1;
                if self.gf_ptr == self.gf_limit {
                    self.gf_swap();
                }
                self.gf_four(self.gf_prev_ptr);
                self.gf_prev_ptr = self.gf_offset + self.gf_ptr - 5;
                self.gf_four(self.internal[25] * 16);
                for i22 in 1..=4 {
                    k = i22;
                    self.gf_buf[self.gf_ptr as usize] = self
                        .header_byte[(k - 1) as usize] as i32 as u8;
                    self.gf_ptr += 1;
                    if self.gf_ptr == self.gf_limit {
                        self.gf_swap();
                    }
                }
                self.gf_four(self.internal[26]);
                self.gf_four(self.internal[27]);
                self.gf_four(self.gf_min_m);
                self.gf_four(self.gf_max_m);
                self.gf_four(self.gf_min_n);
                self.gf_four(self.gf_max_n);
                for i23 in 0..=255 {
                    k = i23;
                    if self.char_exists[k as usize] {
                        x = self.gf_dx[k as usize] / 65536;
                        if self.gf_dy[k as usize] == 0 && x >= 0 && x < 256
                            && self.gf_dx[k as usize] == x * 65536
                        {
                            self.gf_buf[self.gf_ptr as usize] = 246;
                            self.gf_ptr += 1;
                            if self.gf_ptr == self.gf_limit {
                                self.gf_swap();
                            }
                            self.gf_buf[self.gf_ptr as usize] = k as u8;
                            self.gf_ptr += 1;
                            if self.gf_ptr == self.gf_limit {
                                self.gf_swap();
                            }
                            self.gf_buf[self.gf_ptr as usize] = x as u8;
                            self.gf_ptr += 1;
                            if self.gf_ptr == self.gf_limit {
                                self.gf_swap();
                            }
                        } else {
                            self.gf_buf[self.gf_ptr as usize] = CHAR_LOC as u8;
                            self.gf_ptr += 1;
                            if self.gf_ptr == self.gf_limit {
                                self.gf_swap();
                            }
                            self.gf_buf[self.gf_ptr as usize] = k as u8;
                            self.gf_ptr += 1;
                            if self.gf_ptr == self.gf_limit {
                                self.gf_swap();
                            }
                            self.gf_four(self.gf_dx[k as usize]);
                            self.gf_four(self.gf_dy[k as usize]);
                        };
                        x = self.value(self.tfm_width[k as usize]);
                        if (x).abs() > self.max_tfm_dimen {
                            if x > 0 {
                                x = 16777215;
                            } else {
                                x = -16777215;
                            };
                        } else {
                            x = self.make_scaled(x * 16, self.internal[25]);
                        };
                        self.gf_four(x);
                        self.gf_four(self.char_ptr[k as usize]);
                    }
                }
                self.gf_buf[self.gf_ptr as usize] = POST_POST as u8;
                self.gf_ptr += 1;
                if self.gf_ptr == self.gf_limit {
                    self.gf_swap();
                }
                self.gf_four(self.gf_prev_ptr);
                self.gf_buf[self.gf_ptr as usize] = GF_ID_BYTE as u8;
                self.gf_ptr += 1;
                if self.gf_ptr == self.gf_limit {
                    self.gf_swap();
                }
                k = 4 + (GF_BUF_SIZE - self.gf_ptr) % 4;
                while k > 0 {
                    self.gf_buf[self.gf_ptr as usize] = 223;
                    self.gf_ptr += 1;
                    if self.gf_ptr == self.gf_limit {
                        self.gf_swap();
                    }
                    k -= 1;
                }
                if self.gf_limit == self.half_buf {
                    self.write_gf(self.half_buf, GF_BUF_SIZE - 1);
                }
                if self.gf_ptr > 0 {
                    self.write_gf(0, self.gf_ptr - 1);
                }
                self.print_nl(1063);
                self.slow_print(self.output_file_name);
                self.print(558);
                self.print_int(self.total_chars);
                self.print(1064);
                if self.total_chars != 1 {
                    self.print_char(115);
                }
                self.print(1065);
                self.print_int(self.gf_offset + self.gf_ptr);
                self.print(1066);
                let mut t24 = take(&mut self.gf_file);
                let r25 = self.b_close(&mut t24);
                self.gf_file = t24;
                r25;
            }
        }
        if self.log_opened {
            self.log_file.write_ln();
            let mut t26 = take(&mut self.log_file);
            let r27 = self.a_close(&mut t26);
            self.log_file = t26;
            r27;
            self.selector -= 2;
            if self.selector == TERM_ONLY {
                self.print_nl(1074);
                self.slow_print(self.log_name);
                self.print_char(46);
            }
        }
    }
    /// We get to the `final_cleanup` routine when `end` or `dump` has
    /// been scanned.
    ///
    /// §1209
    pub fn final_cleanup(&mut self) {
        let mut c: i32 = 0;
        c = self.cur_mod;
        if self.job_name == 0 {
            self.open_log_file();
        }
        while self.input_ptr > 0 {
            if self.token_state() {
                self.end_token_list();
            } else {
                self.end_file_reading();
            };
        }
        while self.loop_ptr != MEM_MIN {
            self.stop_iteration();
        }
        while self.open_parens > 0 {
            self.print(1075);
            self.open_parens -= 1;
        }
        while self.cond_ptr != MEM_MIN {
            self.print_nl(1076);
            self.print_cmd_mod(FI_OR_ELSE, self.cur_if);
            if self.if_line != 0 {
                self.print(1077);
                self.print_int(self.if_line);
            }
            self.print(1078);
            self.if_line = self.if_line_field(self.cond_ptr);
            self.cur_if = self.name_type(self.cond_ptr);
            self.loop_ptr = self.cond_ptr;
            self.cond_ptr = self.link(self.cond_ptr);
            self.free_node(self.loop_ptr, IF_NODE_SIZE);
        }
        if self.history != SPOTLESS {
            if self.history == WARNING_ISSUED || self.interaction < ERROR_STOP_MODE {
                if self.selector == TERM_AND_LOG {
                    self.selector = TERM_ONLY;
                    self.print_nl(1079);
                    self.selector = TERM_AND_LOG;
                }
            }
        }
        if c == 1 {
            self.store_base_file();
            return;
            self.print_nl(1080);
            return;
        }
    }
    /// Initialize all the primitives.
    ///
    /// §1210
    pub fn init_prim(&mut self) {
        self.primitive(410, INTERNAL_QUANTITY, TRACING_TITLES);
        self.primitive(411, INTERNAL_QUANTITY, TRACING_EQUATIONS);
        self.primitive(412, INTERNAL_QUANTITY, TRACING_CAPSULES);
        self.primitive(413, INTERNAL_QUANTITY, TRACING_CHOICES);
        self.primitive(414, INTERNAL_QUANTITY, TRACING_SPECS);
        self.primitive(415, INTERNAL_QUANTITY, TRACING_PENS);
        self.primitive(416, INTERNAL_QUANTITY, TRACING_COMMANDS);
        self.primitive(417, INTERNAL_QUANTITY, TRACING_RESTORES);
        self.primitive(418, INTERNAL_QUANTITY, TRACING_MACROS);
        self.primitive(419, INTERNAL_QUANTITY, TRACING_EDGES);
        self.primitive(420, INTERNAL_QUANTITY, TRACING_OUTPUT);
        self.primitive(421, INTERNAL_QUANTITY, TRACING_STATS);
        self.primitive(422, INTERNAL_QUANTITY, TRACING_ONLINE);
        self.primitive(423, INTERNAL_QUANTITY, YEAR);
        self.primitive(424, INTERNAL_QUANTITY, MONTH);
        self.primitive(425, INTERNAL_QUANTITY, DAY);
        self.primitive(426, INTERNAL_QUANTITY, TIME);
        self.primitive(427, INTERNAL_QUANTITY, CHAR_CODE);
        self.primitive(428, INTERNAL_QUANTITY, CHAR_EXT);
        self.primitive(429, INTERNAL_QUANTITY, CHAR_WD);
        self.primitive(430, INTERNAL_QUANTITY, CHAR_HT);
        self.primitive(431, INTERNAL_QUANTITY, CHAR_DP);
        self.primitive(432, INTERNAL_QUANTITY, CHAR_IC);
        self.primitive(433, INTERNAL_QUANTITY, CHAR_DX);
        self.primitive(434, INTERNAL_QUANTITY, CHAR_DY);
        self.primitive(435, INTERNAL_QUANTITY, DESIGN_SIZE);
        self.primitive(436, INTERNAL_QUANTITY, HPPP);
        self.primitive(437, INTERNAL_QUANTITY, VPPP);
        self.primitive(438, INTERNAL_QUANTITY, X_OFFSET);
        self.primitive(439, INTERNAL_QUANTITY, Y_OFFSET);
        self.primitive(440, INTERNAL_QUANTITY, PAUSING);
        self.primitive(441, INTERNAL_QUANTITY, SHOWSTOPPING);
        self.primitive(442, INTERNAL_QUANTITY, FONTMAKING);
        self.primitive(443, INTERNAL_QUANTITY, PROOFING);
        self.primitive(444, INTERNAL_QUANTITY, SMOOTHING);
        self.primitive(445, INTERNAL_QUANTITY, AUTOROUNDING);
        self.primitive(446, INTERNAL_QUANTITY, GRANULARITY);
        self.primitive(447, INTERNAL_QUANTITY, FILLIN);
        self.primitive(448, INTERNAL_QUANTITY, TURNING_CHECK);
        self.primitive(449, INTERNAL_QUANTITY, WARNING_CHECK);
        self.primitive(450, INTERNAL_QUANTITY, BOUNDARY_CHAR);
        self.primitive(409, PATH_JOIN, 0);
        self.primitive(91, LEFT_BRACKET, 0);
        self.eqtb[2359] = self.eqtb[(self.cur_sym - 1) as usize];
        self.primitive(93, RIGHT_BRACKET, 0);
        self.primitive(125, RIGHT_BRACE, 0);
        self.primitive(123, LEFT_BRACE, 0);
        self.primitive(58, COLON, 0);
        self.eqtb[2361] = self.eqtb[(self.cur_sym - 1) as usize];
        self.primitive(459, DOUBLE_COLON, 0);
        self.primitive(460, BCHAR_LABEL, 0);
        self.primitive(461, ASSIGNMENT, 0);
        self.primitive(44, COMMA, 0);
        self.primitive(59, SEMICOLON, 0);
        self.eqtb[2362] = self.eqtb[(self.cur_sym - 1) as usize];
        self.primitive(92, RELAX, 0);
        self.primitive(462, ADD_TO_COMMAND, 0);
        self.primitive(463, AT_TOKEN, 0);
        self.primitive(464, AT_LEAST, 0);
        self.primitive(465, BEGIN_GROUP, 0);
        self.bg_loc = self.cur_sym;
        self.primitive(466, CONTROLS, 0);
        self.primitive(467, CULL_COMMAND, 0);
        self.primitive(468, CURL_COMMAND, 0);
        self.primitive(469, DELIMITERS, 0);
        self.primitive(470, DISPLAY_COMMAND, 0);
        self.primitive(453, END_GROUP, 0);
        self.eqtb[2366] = self.eqtb[(self.cur_sym - 1) as usize];
        self.eg_loc = self.cur_sym;
        self.primitive(471, EVERY_JOB_COMMAND, 0);
        self.primitive(472, EXIT_TEST, 0);
        self.primitive(473, EXPAND_AFTER, 0);
        self.primitive(474, FROM_TOKEN, 0);
        self.primitive(475, IN_WINDOW, 0);
        self.primitive(476, INTERIM_COMMAND, 0);
        self.primitive(477, LET_COMMAND, 0);
        self.primitive(478, NEW_INTERNAL, 0);
        self.primitive(479, OF_TOKEN, 0);
        self.primitive(480, OPEN_WINDOW, 0);
        self.primitive(481, RANDOM_SEED, 0);
        self.primitive(482, SAVE_COMMAND, 0);
        self.primitive(483, SCAN_TOKENS, 0);
        self.primitive(484, SHIP_OUT_COMMAND, 0);
        self.primitive(485, SKIP_TO, 0);
        self.primitive(486, STEP_TOKEN, 0);
        self.primitive(487, STR_OP, 0);
        self.primitive(488, TENSION, 0);
        self.primitive(489, TO_TOKEN, 0);
        self.primitive(490, UNTIL_TOKEN, 0);
        self.primitive(654, MACRO_DEF, START_DEF);
        self.primitive(655, MACRO_DEF, VAR_DEF);
        self.primitive(656, MACRO_DEF, SECONDARY_PRIMARY_MACRO);
        self.primitive(657, MACRO_DEF, TERTIARY_SECONDARY_MACRO);
        self.primitive(658, MACRO_DEF, EXPRESSION_TERTIARY_MACRO);
        self.primitive(454, MACRO_DEF, END_DEF);
        self.eqtb[2364] = self.eqtb[(self.cur_sym - 1) as usize];
        self.primitive(659, ITERATION, 2370);
        self.primitive(660, ITERATION, 2520);
        self.primitive(661, ITERATION, START_FOREVER);
        self.primitive(455, ITERATION, END_FOR);
        self.eqtb[2363] = self.eqtb[(self.cur_sym - 1) as usize];
        self.primitive(662, MACRO_SPECIAL, QUOTE);
        self.primitive(663, MACRO_SPECIAL, MACRO_PREFIX);
        self.primitive(64, MACRO_SPECIAL, MACRO_AT);
        self.primitive(664, MACRO_SPECIAL, MACRO_SUFFIX);
        self.primitive(675, PARAM_TYPE, 2370);
        self.primitive(676, PARAM_TYPE, 2520);
        self.primitive(677, PARAM_TYPE, 2670);
        self.primitive(678, PARAM_TYPE, PRIMARY_MACRO);
        self.primitive(679, PARAM_TYPE, SECONDARY_MACRO);
        self.primitive(680, PARAM_TYPE, TERTIARY_MACRO);
        self.primitive(690, INPUT, 0);
        self.primitive(616, INPUT, 1);
        self.primitive(717, IF_TEST, IF_CODE);
        self.primitive(452, FI_OR_ELSE, FI_CODE);
        self.eqtb[2365] = self.eqtb[(self.cur_sym - 1) as usize];
        self.primitive(718, FI_OR_ELSE, ELSE_CODE);
        self.primitive(719, FI_OR_ELSE, ELSE_IF_CODE);
        self.primitive(348, NULLARY, TRUE_CODE);
        self.primitive(349, NULLARY, FALSE_CODE);
        self.primitive(350, NULLARY, NULL_PICTURE_CODE);
        self.primitive(351, NULLARY, NULL_PEN_CODE);
        self.primitive(352, NULLARY, JOB_NAME_OP);
        self.primitive(353, NULLARY, READ_STRING_OP);
        self.primitive(354, NULLARY, PEN_CIRCLE);
        self.primitive(355, NULLARY, NORMAL_DEVIATE);
        self.primitive(356, UNARY, ODD_OP);
        self.primitive(357, UNARY, KNOWN_OP);
        self.primitive(358, UNARY, UNKNOWN_OP);
        self.primitive(359, UNARY, NOT_OP);
        self.primitive(360, UNARY, DECIMAL);
        self.primitive(361, UNARY, REVERSE);
        self.primitive(362, UNARY, MAKE_PATH_OP);
        self.primitive(363, UNARY, MAKE_PEN_OP);
        self.primitive(364, UNARY, TOTAL_WEIGHT_OP);
        self.primitive(365, UNARY, OCT_OP);
        self.primitive(366, UNARY, HEX_OP);
        self.primitive(367, UNARY, ASCII_OP);
        self.primitive(368, UNARY, CHAR_OP);
        self.primitive(369, UNARY, LENGTH_OP);
        self.primitive(370, UNARY, TURNING_OP);
        self.primitive(371, UNARY, X_PART);
        self.primitive(372, UNARY, Y_PART);
        self.primitive(373, UNARY, XX_PART);
        self.primitive(374, UNARY, XY_PART);
        self.primitive(375, UNARY, YX_PART);
        self.primitive(376, UNARY, YY_PART);
        self.primitive(377, UNARY, SQRT_OP);
        self.primitive(378, UNARY, M_EXP_OP);
        self.primitive(379, UNARY, M_LOG_OP);
        self.primitive(380, UNARY, SIN_D_OP);
        self.primitive(381, UNARY, COS_D_OP);
        self.primitive(382, UNARY, FLOOR_OP);
        self.primitive(383, UNARY, UNIFORM_DEVIATE);
        self.primitive(384, UNARY, CHAR_EXISTS_OP);
        self.primitive(385, UNARY, ANGLE_OP);
        self.primitive(386, CYCLE, CYCLE_OP);
        self.primitive(43, PLUS_OR_MINUS, PLUS);
        self.primitive(45, PLUS_OR_MINUS, MINUS);
        self.primitive(42, SECONDARY_BINARY, TIMES);
        self.primitive(47, SLASH, OVER);
        self.eqtb[2360] = self.eqtb[(self.cur_sym - 1) as usize];
        self.primitive(387, TERTIARY_BINARY, PYTHAG_ADD);
        self.primitive(311, TERTIARY_BINARY, PYTHAG_SUB);
        self.primitive(389, AND_COMMAND, AND_OP);
        self.primitive(388, TERTIARY_BINARY, OR_OP);
        self.primitive(60, EXPRESSION_BINARY, LESS_THAN);
        self.primitive(390, EXPRESSION_BINARY, LESS_OR_EQUAL);
        self.primitive(62, EXPRESSION_BINARY, GREATER_THAN);
        self.primitive(391, EXPRESSION_BINARY, GREATER_OR_EQUAL);
        self.primitive(61, EQUALS, EQUAL_TO);
        self.primitive(392, EXPRESSION_BINARY, UNEQUAL_TO);
        self.primitive(402, PRIMARY_BINARY, SUBSTRING_OF);
        self.primitive(403, PRIMARY_BINARY, SUBPATH_OF);
        self.primitive(404, PRIMARY_BINARY, DIRECTION_TIME_OF);
        self.primitive(405, PRIMARY_BINARY, POINT_OF);
        self.primitive(406, PRIMARY_BINARY, PRECONTROL_OF);
        self.primitive(407, PRIMARY_BINARY, POSTCONTROL_OF);
        self.primitive(408, PRIMARY_BINARY, PEN_OFFSET_OF);
        self.primitive(38, AMPERSAND, CONCATENATE);
        self.primitive(393, SECONDARY_BINARY, ROTATED_BY);
        self.primitive(394, SECONDARY_BINARY, SLANTED_BY);
        self.primitive(395, SECONDARY_BINARY, SCALED_BY);
        self.primitive(396, SECONDARY_BINARY, SHIFTED_BY);
        self.primitive(397, SECONDARY_BINARY, TRANSFORMED_BY);
        self.primitive(398, SECONDARY_BINARY, X_SCALED);
        self.primitive(399, SECONDARY_BINARY, Y_SCALED);
        self.primitive(400, SECONDARY_BINARY, Z_SCALED);
        self.primitive(401, TERTIARY_BINARY, INTERSECT);
        self.primitive(341, TYPE_NAME, NUMERIC_TYPE);
        self.primitive(327, TYPE_NAME, STRING_TYPE);
        self.primitive(325, TYPE_NAME, BOOLEAN_TYPE);
        self.primitive(332, TYPE_NAME, PATH_TYPE);
        self.primitive(329, TYPE_NAME, PEN_TYPE);
        self.primitive(334, TYPE_NAME, PICTURE_TYPE);
        self.primitive(336, TYPE_NAME, TRANSFORM_TYPE);
        self.primitive(337, TYPE_NAME, PAIR_TYPE);
        self.primitive(912, STOP, 0);
        self.primitive(913, STOP, 1);
        self.primitive(273, MODE_COMMAND, BATCH_MODE);
        self.primitive(274, MODE_COMMAND, NONSTOP_MODE);
        self.primitive(275, MODE_COMMAND, SCROLL_MODE);
        self.primitive(919, MODE_COMMAND, ERROR_STOP_MODE);
        self.primitive(920, PROTECTION_COMMAND, 0);
        self.primitive(921, PROTECTION_COMMAND, 1);
        self.primitive(935, SHOW_COMMAND, SHOW_TOKEN_CODE);
        self.primitive(936, SHOW_COMMAND, SHOW_STATS_CODE);
        self.primitive(937, SHOW_COMMAND, SHOW_CODE);
        self.primitive(938, SHOW_COMMAND, SHOW_VAR_CODE);
        self.primitive(939, SHOW_COMMAND, SHOW_DEPENDENCIES_CODE);
        self.primitive(956, THING_TO_ADD, CONTOUR_CODE);
        self.primitive(957, THING_TO_ADD, DOUBLE_PATH_CODE);
        self.primitive(958, THING_TO_ADD, ALSO_CODE);
        self.primitive(959, WITH_OPTION, PEN_TYPE);
        self.primitive(960, WITH_OPTION, KNOWN);
        self.primitive(961, CULL_OP, DROP_CODE);
        self.primitive(962, CULL_OP, KEEP_CODE);
        self.primitive(992, MESSAGE_COMMAND, MESSAGE_CODE);
        self.primitive(993, MESSAGE_COMMAND, ERR_MESSAGE_CODE);
        self.primitive(994, MESSAGE_COMMAND, ERR_HELP_CODE);
        self.primitive(1004, TFM_COMMAND, CHAR_LIST_CODE);
        self.primitive(1005, TFM_COMMAND, LIG_TABLE_CODE);
        self.primitive(1006, TFM_COMMAND, EXTENSIBLE_CODE);
        self.primitive(1007, TFM_COMMAND, HEADER_BYTE_CODE);
        self.primitive(1008, TFM_COMMAND, FONT_DIMEN_CODE);
        self.primitive(1026, LIG_KERN_TOKEN, 0);
        self.primitive(1027, LIG_KERN_TOKEN, 1);
        self.primitive(1028, LIG_KERN_TOKEN, 5);
        self.primitive(1029, LIG_KERN_TOKEN, 2);
        self.primitive(1030, LIG_KERN_TOKEN, 6);
        self.primitive(1031, LIG_KERN_TOKEN, 3);
        self.primitive(1032, LIG_KERN_TOKEN, 7);
        self.primitive(1033, LIG_KERN_TOKEN, 11);
        self.primitive(1034, LIG_KERN_TOKEN, 128);
        self.primitive(1058, SPECIAL_COMMAND, STRING_TYPE);
        self.primitive(1059, SPECIAL_COMMAND, KNOWN);
    }
    /// Initialize other tables.
    ///
    /// §1210
    pub fn init_tab(&mut self) {
        let mut k: i32 = 0;
        self.rover = 23;
        self.set_link(self.rover, 65535);
        self.set_info(self.rover, 1000);
        self.set_llink(self.rover, self.rover);
        self.set_rlink(self.rover, self.rover);
        self.lo_mem_max = self.rover + 1000;
        self.set_link(self.lo_mem_max, MEM_MIN);
        self.set_info(self.lo_mem_max, MEM_MIN);
        for i0 in 29998..=30000 {
            k = i0;
            self.mem[k as usize] = self.mem[self.lo_mem_max as usize];
        }
        self.avail = MEM_MIN;
        self.mem_end = 30000;
        self.hi_mem_min = 29998;
        self.var_used = 23;
        self.dyn_used = 30001 - self.hi_mem_min;
        self.int_name[0] = 410;
        self.int_name[1] = 411;
        self.int_name[2] = 412;
        self.int_name[3] = 413;
        self.int_name[4] = 414;
        self.int_name[5] = 415;
        self.int_name[6] = 416;
        self.int_name[7] = 417;
        self.int_name[8] = 418;
        self.int_name[9] = 419;
        self.int_name[10] = 420;
        self.int_name[11] = 421;
        self.int_name[12] = 422;
        self.int_name[13] = 423;
        self.int_name[14] = 424;
        self.int_name[15] = 425;
        self.int_name[16] = 426;
        self.int_name[17] = 427;
        self.int_name[18] = 428;
        self.int_name[19] = 429;
        self.int_name[20] = 430;
        self.int_name[21] = 431;
        self.int_name[22] = 432;
        self.int_name[23] = 433;
        self.int_name[24] = 434;
        self.int_name[25] = 435;
        self.int_name[26] = 436;
        self.int_name[27] = 437;
        self.int_name[28] = 438;
        self.int_name[29] = 439;
        self.int_name[30] = 440;
        self.int_name[31] = 441;
        self.int_name[32] = 442;
        self.int_name[33] = 443;
        self.int_name[34] = 444;
        self.int_name[35] = 445;
        self.int_name[36] = 446;
        self.int_name[37] = 447;
        self.int_name[38] = 448;
        self.int_name[39] = 449;
        self.int_name[40] = 450;
        self.hash_used = 2357;
        self.st_count = 0;
        self.set_text(2368, 451);
        self.set_text(2366, 452);
        self.set_text(2367, 453);
        self.set_text(2365, 454);
        self.set_text(2364, 455);
        self.set_text(2363, 59);
        self.set_text(2362, 58);
        self.set_text(2361, 47);
        self.set_text(2360, 91);
        self.set_text(2359, 41);
        self.set_text(2357, 456);
        self.set_eq_type(2359, RIGHT_DELIMITER);
        self.set_attr_loc(17, 2370);
        self.set_parent(17, MEM_MIN);
        self.set_info(30000, 65535);
        self.set_info(3, MEM_MIN);
        self.set_link(3, MEM_MIN);
        self.set_info(4, 1);
        self.set_link(4, MEM_MIN);
        for i1 in 5..=11 {
            k = i1;
            self.mem[k as usize] = self.mem[4];
        }
        self.set_max_offset(3, 0);
        self.set_link(MEM_MIN, MEM_MIN);
        self.set_info(MEM_MIN, MEM_MIN);
        self.set_x_coord(MEM_MIN, 0);
        self.set_y_coord(MEM_MIN, 0);
        self.serial_no = 0;
        self.set_link(13, 13);
        self.set_prev_dep(13, 13);
        self.set_info(13, MEM_MIN);
        self.set_dep_list(13, MEM_MIN);
        self.set_name_type(21, ROOT);
        self.set_link(21, 2368);
        self.set_equiv(2368, 21);
        self.set_eq_type(2368, TAG_TOKEN);
        self.set_eq_type(2358, 91);
        self.set_text(2358, 734);
        self.set_name_type(17, CAPSULE);
        self.set_value(19, 1073741824);
        self.set_value(15, 0);
        self.set_info(15, 0);
        self.base_ident = 1067;
    }
    /// Now this is really it: METAFONT starts and ends here.
    ///
    /// The initial test involving `ready_already` should be deleted if the
    /// Pascal runtime system is smart enough to detect such a “mistake.”
    ///
    /// §1204
    pub fn main_program(&mut self, mut state: usize) {
        'machine0: loop {
            match state {
                0 => {
                    self.history = FATAL_ERROR_STOP;
                    self.term_out.rewrite(b"TTY:");
                    if self.ready_already == 314159 {
                        state = 1;
                        continue 'machine0;
                    }
                    self.bad = 0;
                    if HALF_ERROR_LINE < 30 || HALF_ERROR_LINE > ERROR_LINE - 15 {
                        self.bad = 1;
                    }
                    if MAX_PRINT_LINE < 60 {
                        self.bad = 2;
                    }
                    if GF_BUF_SIZE % 8 != 0 {
                        self.bad = 3;
                    }
                    if 1100 > 30000 {
                        self.bad = 4;
                    }
                    if HASH_PRIME > HASH_SIZE {
                        self.bad = 5;
                    }
                    if HEADER_SIZE % 4 != 0 {
                        self.bad = 6;
                    }
                    if LIG_TABLE_SIZE < 255 || LIG_TABLE_SIZE > 32510 {
                        self.bad = 7;
                    }
                    if MEM_MAX != 30000 {
                        self.bad = 10;
                    }
                    if MEM_MAX < 30000 {
                        self.bad = 10;
                    }
                    if MIN_QUARTERWORD > 0 || MAX_QUARTERWORD < 127 {
                        self.bad = 11;
                    }
                    if 0 > 0 || 65535 < 32767 {
                        self.bad = 12;
                    }
                    if MIN_QUARTERWORD < 0 || MAX_QUARTERWORD > 65535 {
                        self.bad = 13;
                    }
                    if MEM_MIN < 0 || MEM_MAX >= 65535 {
                        self.bad = 14;
                    }
                    if MAX_STRINGS > 65535 {
                        self.bad = 15;
                    }
                    if BUF_SIZE > 65535 {
                        self.bad = 16;
                    }
                    if 255 < 255 || 65535 < 65535 {
                        self.bad = 17;
                    }
                    if 2369 + MAX_INTERNAL > 65535 {
                        self.bad = 21;
                    }
                    if 2820 > 65535 {
                        self.bad = 22;
                    }
                    if 165 > BISTACK_SIZE {
                        self.bad = 31;
                    }
                    if 785 > BISTACK_SIZE {
                        self.bad = 32;
                    }
                    if BASE_DEFAULT_LENGTH > FILE_NAME_SIZE {
                        self.bad = 41;
                    }
                    if self.bad > 0 {
                        self.term_out
                            .write_text(
                                b"Ouch---my internal constants have been clobbered!",
                            );
                        self.term_out.write_text(b"---case ");
                        self.term_out.write_int(self.bad, 1);
                        self.term_out.write_ln();
                        state = 3;
                        continue 'machine0;
                    }
                    self.initialize();
                    if !self.get_strings_started() {
                        state = 3;
                        continue 'machine0;
                    }
                    self.init_tab();
                    self.init_prim();
                    self.init_str_ptr = self.str_ptr;
                    self.init_pool_ptr = self.pool_ptr;
                    self.max_str_ptr = self.str_ptr;
                    self.max_pool_ptr = self.pool_ptr;
                    self.fix_date_and_time();
                    self.ready_already = 314159;
                    state = 1;
                }
                1 => {
                    self.selector = TERM_ONLY;
                    self.tally = 0;
                    self.term_offset = 0;
                    self.file_offset = 0;
                    self.term_out
                        .write_text(b"This is METAFONT, Version 2.71828182");
                    if self.base_ident == 0 {
                        self.term_out.write_text(b" (no base preloaded)");
                        self.term_out.write_ln();
                    } else {
                        self.slow_print(self.base_ident);
                        self.print_ln();
                    };
                    self.term_out.flush();
                    self.job_name = 0;
                    self.log_opened = false;
                    self.output_file_name = 0;
                    self.input_ptr = 0;
                    self.max_in_stack = 0;
                    self.in_open = 0;
                    self.open_parens = 0;
                    self.max_buf_stack = 0;
                    self.param_ptr = 0;
                    self.max_param_stack = 0;
                    self.first = 1;
                    self.set_start(1);
                    self.set_index(0);
                    self.line = 0;
                    self.set_name(0);
                    self.force_eof = false;
                    if !self.init_terminal() {
                        state = 3;
                        continue 'machine0;
                    }
                    self.set_limit(self.last);
                    self.first = self.last + 1;
                    self.scanner_status = NORMAL;
                    if self.base_ident == 0
                        || self.buffer[self.loc() as usize] as i32 == 38
                    {
                        if self.base_ident != 0 {
                            self.initialize();
                        }
                        if !self.open_base_file() {
                            state = 3;
                            continue 'machine0;
                        }
                        if !self.load_base_file() {
                            let mut t1 = take(&mut self.base_file);
                            let r2 = self.w_close(&mut t1);
                            self.base_file = t1;
                            r2;
                            state = 3;
                            continue 'machine0;
                        }
                        let mut t3 = take(&mut self.base_file);
                        let r4 = self.w_close(&mut t3);
                        self.base_file = t3;
                        r4;
                        while self.loc() < self.limit()
                            && self.buffer[self.loc() as usize] as i32 == 32
                        {
                            self.set_loc(self.loc() + 1);
                        }
                    }
                    self.buffer[self.limit() as usize] = 37;
                    self.fix_date_and_time();
                    self.init_randoms(self.sys_time + self.sys_day * 65536);
                    if self.interaction == BATCH_MODE {
                        self.selector = NO_PRINT;
                    } else {
                        self.selector = TERM_ONLY;
                    };
                    if self.loc() < self.limit() {
                        if self.buffer[self.loc() as usize] as i32 != 92 {
                            self.start_input();
                        }
                    }
                    self.history = SPOTLESS;
                    if self.start_sym > 0 {
                        self.cur_sym = self.start_sym;
                        self.back_input();
                    }
                    self.main_control();
                    self.final_cleanup();
                    state = 2;
                }
                2 => {
                    self.close_files_and_terminate();
                    state = 3;
                }
                _ => {
                    self.ready_already = 0;
                    break 'machine0;
                }
            };
        };
    }
}
