//! Part 50: Dumping and undumping the tables
//!
//! # §1302
//!
//! After `INITEX` has seen a collection of fonts and macros, it
//! can write all the necessary information on an auxiliary file so
//! that production versions of TeX are able to initialize their
//! memory at high speed. The present section of the program takes
//! care of such output and input. We shall consider simultaneously
//! the processes of storing and restoring,
//! so that the inverse relation between them is clear.
//!
//! The global variable `format_ident` is a string that is printed right
//! after the `banner` line when TeX is ready to start. For `INITEX` this
//! string says simply ‘`(INITEX)`’; for other versions of TeX it says,
//! for example, ‘`(preloaded format=plain 1982.11.19)`’, showing the year,
//! month, and day that the format file was created. We have `format_ident=0`
//! before TeX’s tables are loaded.
//!
//! # §1307
//!
//! The user is not allowed to dump a format file unless `save_ptr=0`.
//! This condition implies that `cur_level=level_one`, hence
//! the `xeq_level` array is constant and it need not be dumped.
//!
//! # §1308
//!
//! Format files consist of `memory_word` items, and we use the following
//! macros to dump words of different types:
//!
//! # §1309
//!
//! The inverse macros are slightly more complicated, since we need to check
//! the range of the values we are reading in. We say ‘`undump(a)(b)(x)`’ to
//! read an integer value `x` that is supposed to be in the range `a<=x<=b`.
//! System error messages should be suppressed when undumping.
//!
//! # §1310
//!
//! The next few sections of the program should make it clear how we use the
//! dump/undump macros.
//!
//! # §1311
//!
//! Sections of a `WEB` program that are “commented out” still contribute
//! strings to the string pool; therefore `INITEX` and TeX will have
//! the same strings. (And it is, of course, a good thing that they do.)
//!
//! # §1314
//!
//! By sorting the list of available spaces in the variable-size portion of
//! `mem`, we are usually able to get by without having to dump very much
//! of the dynamic memory.
//!
//! We recompute `var_used` and `dyn_used`, so that `INITEX` dumps valid
//! information even when it has not been gathering statistics.
//!
//! # §1318
//!
//! The table of equivalents usually contains repeated information, so we dump it
//! in compressed form: The sequence of `n+2` values `(n,x_1,…,x_n,m)` in the
//! format file represents `n+m` consecutive entries of `eqtb`, with `m` extra
//! copies of `x_n`, namely `(x_1,…,x_n,x_n,…,x_n)`.
//!
//! # §1321
//!
//! A different scheme is used to compress the hash table, since its lower
//! region is usually sparse. When `text(p)<>0` for `p<=hash_used`, we output
//! two words, `p` and `hash[p]`. The hash table is, of course, densely packed
//! for `p>=hash_used`, so the remaining entries are output in a block.
//!
//! # §1328
//!
//! Only “nonempty” parts of `op_start` need to be restored.
//!
//! # §1329
//!
//! We have already printed a lot of statistics, so we set `tracing_stats:=0`
//! to prevent them from appearing again.
use super::*;
impl Tex {
    /// §1305
    pub fn store_fmt_file(&mut self) {
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut l: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut x: i32 = 0;
        let mut w: FourQuarters = zero();
        if self.save_ptr != 0 {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(262);
            self.print(1260);
            self.help_ptr = 1;
            self.help_line[0] = 1261;
            if self.interaction == ERROR_STOP_MODE {
                self.interaction = SCROLL_MODE;
            }
            if self.log_opened {
                self.error();
            }
            self.history = FATAL_ERROR_STOP;
            self.jump_out();
        }
        self.selector = NEW_STRING;
        self.print(1274);
        self.print(self.job_name);
        self.print_char(32);
        self.print_int(self.year());
        self.print_char(46);
        self.print_int(self.month());
        self.print_char(46);
        self.print_int(self.day());
        self.print_char(41);
        if self.interaction == BATCH_MODE {
            self.selector = LOG_ONLY;
        } else {
            self.selector = TERM_AND_LOG;
        };
        if self.pool_ptr + 1 > POOL_SIZE {
            self.overflow(257, POOL_SIZE - self.init_pool_ptr);
        }
        self.format_ident = self.make_string();
        self.pack_job_name(FORMAT_EXTENSION);
        while !{
            let mut t0 = take(&mut self.fmt_file);
            let r1 = self.w_open_out(&mut t0);
            self.fmt_file = t0;
            r1
        } {
            self.prompt_file_name(1275, FORMAT_EXTENSION);
        }
        self.print_nl(1276);
        let t4 = {
            let mut t2 = take(&mut self.fmt_file);
            let r3 = self.w_make_name_string(&mut t2);
            self.fmt_file = t2;
            r3
        };
        self.slow_print(t4);
        self.str_ptr -= 1;
        self.pool_ptr = self.str_start[self.str_ptr as usize];
        self.print_nl(337);
        self.slow_print(self.format_ident);
        self.fmt_file.cur.set_int(354103830);
        self.fmt_file.put();
        self.fmt_file.cur.set_int(MEM_BOT);
        self.fmt_file.put();
        self.fmt_file.cur.set_int(4999999);
        self.fmt_file.put();
        self.fmt_file.cur.set_int(EQTB_SIZE);
        self.fmt_file.put();
        self.fmt_file.cur.set_int(HASH_PRIME);
        self.fmt_file.put();
        self.fmt_file.cur.set_int(HYPH_SIZE);
        self.fmt_file.put();
        self.fmt_file.cur.set_int(self.pool_ptr);
        self.fmt_file.put();
        self.fmt_file.cur.set_int(self.str_ptr);
        self.fmt_file.put();
        for i5 in 0..=self.str_ptr {
            k = i5;
            self.fmt_file.cur.set_int(self.str_start[k as usize]);
            self.fmt_file.put();
        }
        k = 0;
        while k + 4 < self.pool_ptr {
            w.set_b0(self.str_pool[k as usize] as i32);
            w.set_b1(self.str_pool[(k + 1) as usize] as i32);
            w.set_b2(self.str_pool[(k + 2) as usize] as i32);
            w.set_b3(self.str_pool[(k + 3) as usize] as i32);
            self.fmt_file.cur.set_qqqq(w);
            self.fmt_file.put();
            k += 4;
        }
        k = self.pool_ptr - 4;
        w.set_b0(self.str_pool[k as usize] as i32);
        w.set_b1(self.str_pool[(k + 1) as usize] as i32);
        w.set_b2(self.str_pool[(k + 2) as usize] as i32);
        w.set_b3(self.str_pool[(k + 3) as usize] as i32);
        self.fmt_file.cur.set_qqqq(w);
        self.fmt_file.put();
        self.print_ln();
        self.print_int(self.str_ptr);
        self.print(1262);
        self.print_int(self.pool_ptr);
        self.sort_avail();
        self.var_used = 0;
        self.fmt_file.cur.set_int(self.lo_mem_max);
        self.fmt_file.put();
        self.fmt_file.cur.set_int(self.rover);
        self.fmt_file.put();
        p = MEM_BOT;
        q = self.rover;
        x = 0;
        loop {
            for i6 in p..=q + 1 {
                k = i6;
                self.fmt_file.cur = self.mem[k as usize];
                self.fmt_file.put();
            }
            x = x + q + 2 - p;
            self.var_used = self.var_used + q - p;
            p = q + self.info(q);
            q = self.rlink(q);
            if q == self.rover {
                break;
            }
        };
        self.var_used = self.var_used + self.lo_mem_max - p;
        self.dyn_used = self.mem_end + 1 - self.hi_mem_min;
        for i7 in p..=self.lo_mem_max {
            k = i7;
            self.fmt_file.cur = self.mem[k as usize];
            self.fmt_file.put();
        }
        x = x + self.lo_mem_max + 1 - p;
        self.fmt_file.cur.set_int(self.hi_mem_min);
        self.fmt_file.put();
        self.fmt_file.cur.set_int(self.avail);
        self.fmt_file.put();
        for i8 in self.hi_mem_min..=self.mem_end {
            k = i8;
            self.fmt_file.cur = self.mem[k as usize];
            self.fmt_file.put();
        }
        x = x + self.mem_end + 1 - self.hi_mem_min;
        p = self.avail;
        while p != 0 {
            self.dyn_used -= 1;
            p = self.link(p);
        }
        self.fmt_file.cur.set_int(self.var_used);
        self.fmt_file.put();
        self.fmt_file.cur.set_int(self.dyn_used);
        self.fmt_file.put();
        self.print_ln();
        self.print_int(x);
        self.print(1263);
        self.print_int(self.var_used);
        self.print_char(38);
        self.print_int(self.dyn_used);
        k = ACTIVE_BASE;
        loop {
            'l31: {
                'l41: {
                    j = k;
                    while j < 626906 {
                        if self.equiv(j) == self.equiv(j + 1)
                            && self.eq_type(j) == self.eq_type(j + 1)
                            && self.eq_level(j) == self.eq_level(j + 1)
                        {
                            break 'l41;
                        }
                        j += 1;
                    }
                    l = INT_BASE;
                    break 'l31;
                };
                j += 1;
                l = j;
                while j < 626906 {
                    if self.equiv(j) != self.equiv(j + 1)
                        || self.eq_type(j) != self.eq_type(j + 1)
                        || self.eq_level(j) != self.eq_level(j + 1)
                    {
                        break 'l31;
                    }
                    j += 1;
                }
            };
            self.fmt_file.cur.set_int(l - k);
            self.fmt_file.put();
            while k < l {
                self.fmt_file.cur = self.eqtb[(k - 1) as usize];
                self.fmt_file.put();
                k += 1;
            }
            k = j + 1;
            self.fmt_file.cur.set_int(k - l);
            self.fmt_file.put();
            if k == INT_BASE {
                break;
            }
        };
        loop {
            'l32: {
                'l42: {
                    j = k;
                    while j < EQTB_SIZE {
                        if self.eqtb[(j - 1) as usize].int()
                            == self.eqtb[(j + 1 - 1) as usize].int()
                        {
                            break 'l42;
                        }
                        j += 1;
                    }
                    l = 627751;
                    break 'l32;
                };
                j += 1;
                l = j;
                while j < EQTB_SIZE {
                    if self.eqtb[(j - 1) as usize].int()
                        != self.eqtb[(j + 1 - 1) as usize].int()
                    {
                        break 'l32;
                    }
                    j += 1;
                }
            };
            self.fmt_file.cur.set_int(l - k);
            self.fmt_file.put();
            while k < l {
                self.fmt_file.cur = self.eqtb[(k - 1) as usize];
                self.fmt_file.put();
                k += 1;
            }
            k = j + 1;
            self.fmt_file.cur.set_int(k - l);
            self.fmt_file.put();
            if k > EQTB_SIZE {
                break;
            }
        };
        self.fmt_file.cur.set_int(self.par_loc);
        self.fmt_file.put();
        self.fmt_file.cur.set_int(self.write_loc);
        self.fmt_file.put();
        self.fmt_file.cur.set_int(self.hash_used);
        self.fmt_file.put();
        self.cs_count = 615513 - self.hash_used;
        for i9 in HASH_BASE..=self.hash_used {
            p = i9;
            if self.text(p) != 0 {
                self.fmt_file.cur.set_int(p);
                self.fmt_file.put();
                self.fmt_file.cur.set_hh(self.hash[(p - 514) as usize]);
                self.fmt_file.put();
                self.cs_count += 1;
            }
        }
        for i10 in self.hash_used + 1..=624524 {
            p = i10;
            self.fmt_file.cur.set_hh(self.hash[(p - 514) as usize]);
            self.fmt_file.put();
        }
        self.fmt_file.cur.set_int(self.cs_count);
        self.fmt_file.put();
        self.print_ln();
        self.print_int(self.cs_count);
        self.print(1264);
        self.fmt_file.cur.set_int(self.fmem_ptr);
        self.fmt_file.put();
        for i11 in 0..=self.fmem_ptr - 1 {
            k = i11;
            self.fmt_file.cur = self.font_info[k as usize];
            self.fmt_file.put();
        }
        self.fmt_file.cur.set_int(self.font_ptr);
        self.fmt_file.put();
        for i12 in FONT_BASE..=self.font_ptr {
            k = i12;
            self.fmt_file.cur.set_qqqq(self.font_check[k as usize]);
            self.fmt_file.put();
            self.fmt_file.cur.set_int(self.font_size[k as usize]);
            self.fmt_file.put();
            self.fmt_file.cur.set_int(self.font_dsize[k as usize]);
            self.fmt_file.put();
            self.fmt_file.cur.set_int(self.font_params[k as usize]);
            self.fmt_file.put();
            self.fmt_file.cur.set_int(self.hyphen_char[k as usize]);
            self.fmt_file.put();
            self.fmt_file.cur.set_int(self.skew_char[k as usize]);
            self.fmt_file.put();
            self.fmt_file.cur.set_int(self.font_name[k as usize]);
            self.fmt_file.put();
            self.fmt_file.cur.set_int(self.font_area[k as usize]);
            self.fmt_file.put();
            self.fmt_file.cur.set_int(self.font_bc[k as usize] as i32);
            self.fmt_file.put();
            self.fmt_file.cur.set_int(self.font_ec[k as usize] as i32);
            self.fmt_file.put();
            self.fmt_file.cur.set_int(self.char_base[k as usize]);
            self.fmt_file.put();
            self.fmt_file.cur.set_int(self.width_base[k as usize]);
            self.fmt_file.put();
            self.fmt_file.cur.set_int(self.height_base[k as usize]);
            self.fmt_file.put();
            self.fmt_file.cur.set_int(self.depth_base[k as usize]);
            self.fmt_file.put();
            self.fmt_file.cur.set_int(self.italic_base[k as usize]);
            self.fmt_file.put();
            self.fmt_file.cur.set_int(self.lig_kern_base[k as usize]);
            self.fmt_file.put();
            self.fmt_file.cur.set_int(self.kern_base[k as usize]);
            self.fmt_file.put();
            self.fmt_file.cur.set_int(self.exten_base[k as usize]);
            self.fmt_file.put();
            self.fmt_file.cur.set_int(self.param_base[k as usize]);
            self.fmt_file.put();
            self.fmt_file.cur.set_int(self.font_glue[k as usize]);
            self.fmt_file.put();
            self.fmt_file.cur.set_int(self.bchar_label[k as usize]);
            self.fmt_file.put();
            self.fmt_file.cur.set_int(self.font_bchar[k as usize] as i32);
            self.fmt_file.put();
            self.fmt_file.cur.set_int(self.font_false_bchar[k as usize] as i32);
            self.fmt_file.put();
            self.print_nl(1267);
            self.print_esc(self.font_id_text(k));
            self.print_char(61);
            self.print_file_name(
                self.font_name[k as usize],
                self.font_area[k as usize],
                337,
            );
            if self.font_size[k as usize] != self.font_dsize[k as usize] {
                self.print(740);
                self.print_scaled(self.font_size[k as usize]);
                self.print(396);
            }
        }
        self.print_ln();
        self.print_int(self.fmem_ptr - 7);
        self.print(1265);
        self.print_int(self.font_ptr);
        self.print(1266);
        if self.font_ptr != 1 {
            self.print_char(115);
        }
        self.fmt_file.cur.set_int(self.hyph_count);
        self.fmt_file.put();
        for i13 in 0..=HYPH_SIZE {
            k = i13;
            if self.hyph_word[k as usize] != 0 {
                self.fmt_file.cur.set_int(k);
                self.fmt_file.put();
                self.fmt_file.cur.set_int(self.hyph_word[k as usize]);
                self.fmt_file.put();
                self.fmt_file.cur.set_int(self.hyph_list[k as usize]);
                self.fmt_file.put();
            }
        }
        self.print_ln();
        self.print_int(self.hyph_count);
        self.print(1268);
        if self.hyph_count != 1 {
            self.print_char(115);
        }
        if self.trie_not_ready {
            self.init_trie();
        }
        self.fmt_file.cur.set_int(self.trie_max);
        self.fmt_file.put();
        for i14 in 0..=self.trie_max {
            k = i14;
            self.fmt_file.cur.set_hh(self.trie[k as usize]);
            self.fmt_file.put();
        }
        self.fmt_file.cur.set_int(self.trie_op_ptr);
        self.fmt_file.put();
        for i15 in 1..=self.trie_op_ptr {
            k = i15;
            self.fmt_file.cur.set_int(self.hyf_distance[(k - 1) as usize] as i32);
            self.fmt_file.put();
            self.fmt_file.cur.set_int(self.hyf_num[(k - 1) as usize] as i32);
            self.fmt_file.put();
            self.fmt_file.cur.set_int(self.hyf_next[(k - 1) as usize] as i32);
            self.fmt_file.put();
        }
        self.print_nl(1269);
        self.print_int(self.trie_max);
        self.print(1270);
        self.print_int(self.trie_op_ptr);
        self.print(1271);
        if self.trie_op_ptr != 1 {
            self.print_char(115);
        }
        self.print(1272);
        self.print_int(TRIE_OP_SIZE);
        for i16 in (0..=255).rev() {
            k = i16;
            if self.trie_used[k as usize] as i32 > MIN_QUARTERWORD {
                self.print_nl(801);
                self.print_int(self.trie_used[k as usize] as i32);
                self.print(1273);
                self.print_int(k);
                self.fmt_file.cur.set_int(k);
                self.fmt_file.put();
                self.fmt_file.cur.set_int(self.trie_used[k as usize] as i32);
                self.fmt_file.put();
            }
        }
        self.fmt_file.cur.set_int(self.interaction);
        self.fmt_file.put();
        self.fmt_file.cur.set_int(self.format_ident);
        self.fmt_file.put();
        self.fmt_file.cur.set_int(69069);
        self.fmt_file.put();
        self.set_tracing_stats(0);
        let mut t17 = take(&mut self.fmt_file);
        let r18 = self.w_close(&mut t17);
        self.fmt_file = t17;
        r18;
    }
    /// Corresponding to the procedure that dumps a format file, we have a function
    /// that reads one in. The function returns `false` if the dumped format is
    /// incompatible with the present TeX table sizes, etc.
    ///
    /// §1306
    pub fn load_fmt_file(&mut self) -> bool {
        let mut ret: bool = false;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut x: i32 = 0;
        let mut w: FourQuarters = zero();
        'l6666: {
            x = self.fmt_file.cur.int();
            if x != 354103830 {
                break 'l6666;
            }
            self.fmt_file.get();
            x = self.fmt_file.cur.int();
            if x != MEM_BOT {
                break 'l6666;
            }
            self.fmt_file.get();
            x = self.fmt_file.cur.int();
            if x != 4999999 {
                break 'l6666;
            }
            self.fmt_file.get();
            x = self.fmt_file.cur.int();
            if x != EQTB_SIZE {
                break 'l6666;
            }
            self.fmt_file.get();
            x = self.fmt_file.cur.int();
            if x != HASH_PRIME {
                break 'l6666;
            }
            self.fmt_file.get();
            x = self.fmt_file.cur.int();
            if x != HYPH_SIZE {
                break 'l6666;
            }
            self.fmt_file.get();
            x = self.fmt_file.cur.int();
            if x < 0 {
                break 'l6666;
            }
            if x > POOL_SIZE {
                self.term_out.write_text(b"---! Must increase the ");
                self.term_out.write_text(b"string pool size");
                self.term_out.write_ln();
                break 'l6666;
            } else {
                self.pool_ptr = x;
            };
            self.fmt_file.get();
            x = self.fmt_file.cur.int();
            if x < 0 {
                break 'l6666;
            }
            if x > MAX_STRINGS {
                self.term_out.write_text(b"---! Must increase the ");
                self.term_out.write_text(b"max strings");
                self.term_out.write_ln();
                break 'l6666;
            } else {
                self.str_ptr = x;
            };
            for i0 in 0..=self.str_ptr {
                k = i0;
                self.fmt_file.get();
                x = self.fmt_file.cur.int();
                if x < 0 || x > self.pool_ptr {
                    break 'l6666;
                } else {
                    self.str_start[k as usize] = x;
                };
            }
            k = 0;
            while k + 4 < self.pool_ptr {
                self.fmt_file.get();
                w = self.fmt_file.cur.qqqq();
                self.str_pool[k as usize] = w.b0() as u8;
                self.str_pool[(k + 1) as usize] = w.b1() as u8;
                self.str_pool[(k + 2) as usize] = w.b2() as u8;
                self.str_pool[(k + 3) as usize] = w.b3() as u8;
                k += 4;
            }
            k = self.pool_ptr - 4;
            self.fmt_file.get();
            w = self.fmt_file.cur.qqqq();
            self.str_pool[k as usize] = w.b0() as u8;
            self.str_pool[(k + 1) as usize] = w.b1() as u8;
            self.str_pool[(k + 2) as usize] = w.b2() as u8;
            self.str_pool[(k + 3) as usize] = w.b3() as u8;
            self.init_str_ptr = self.str_ptr;
            self.init_pool_ptr = self.pool_ptr;
            self.fmt_file.get();
            x = self.fmt_file.cur.int();
            if x < 1019 || x > 4999985 {
                break 'l6666;
            } else {
                self.lo_mem_max = x;
            };
            self.fmt_file.get();
            x = self.fmt_file.cur.int();
            if x < 20 || x > self.lo_mem_max {
                break 'l6666;
            } else {
                self.rover = x;
            };
            p = MEM_BOT;
            q = self.rover;
            loop {
                for i1 in p..=q + 1 {
                    k = i1;
                    self.fmt_file.get();
                    self.mem[k as usize] = self.fmt_file.cur;
                }
                p = q + self.info(q);
                if p > self.lo_mem_max
                    || q >= self.rlink(q) && self.rlink(q) != self.rover
                {
                    break 'l6666;
                }
                q = self.rlink(q);
                if q == self.rover {
                    break;
                }
            };
            for i2 in p..=self.lo_mem_max {
                k = i2;
                self.fmt_file.get();
                self.mem[k as usize] = self.fmt_file.cur;
            }
            if MEM_MIN < -2 {
                p = self.llink(self.rover);
                q = MEM_MIN + 1;
                self.set_link(MEM_MIN, 0);
                self.set_info(MEM_MIN, 0);
                self.set_rlink(p, q);
                self.set_llink(self.rover, q);
                self.set_rlink(q, self.rover);
                self.set_llink(q, p);
                self.set_link(q, 268435455);
                self.set_info(q, MEM_BOT - q);
            }
            self.fmt_file.get();
            x = self.fmt_file.cur.int();
            if x < self.lo_mem_max + 1 || x > 4999986 {
                break 'l6666;
            } else {
                self.hi_mem_min = x;
            };
            self.fmt_file.get();
            x = self.fmt_file.cur.int();
            if x < 0 || x > 4999999 {
                break 'l6666;
            } else {
                self.avail = x;
            };
            self.mem_end = 4999999;
            for i3 in self.hi_mem_min..=self.mem_end {
                k = i3;
                self.fmt_file.get();
                self.mem[k as usize] = self.fmt_file.cur;
            }
            self.fmt_file.get();
            self.var_used = self.fmt_file.cur.int();
            self.fmt_file.get();
            self.dyn_used = self.fmt_file.cur.int();
            k = ACTIVE_BASE;
            loop {
                self.fmt_file.get();
                x = self.fmt_file.cur.int();
                if x < 1 || k + x > 627751 {
                    break 'l6666;
                }
                for i4 in k..=k + x - 1 {
                    j = i4;
                    self.fmt_file.get();
                    self.eqtb[(j - 1) as usize] = self.fmt_file.cur;
                }
                k += x;
                self.fmt_file.get();
                x = self.fmt_file.cur.int();
                if x < 0 || k + x > 627751 {
                    break 'l6666;
                }
                for i5 in k..=k + x - 1 {
                    j = i5;
                    self.eqtb[(j - 1) as usize] = self.eqtb[(k - 1 - 1) as usize];
                }
                k += x;
                if k > EQTB_SIZE {
                    break;
                }
            };
            self.fmt_file.get();
            x = self.fmt_file.cur.int();
            if x < HASH_BASE || x > FROZEN_CONTROL_SEQUENCE {
                break 'l6666;
            } else {
                self.par_loc = x;
            };
            self.par_token = 4095 + self.par_loc;
            self.fmt_file.get();
            x = self.fmt_file.cur.int();
            if x < HASH_BASE || x > FROZEN_CONTROL_SEQUENCE {
                break 'l6666;
            } else {
                self.write_loc = x;
            };
            self.fmt_file.get();
            x = self.fmt_file.cur.int();
            if x < HASH_BASE || x > FROZEN_CONTROL_SEQUENCE {
                break 'l6666;
            } else {
                self.hash_used = x;
            };
            p = 513;
            loop {
                self.fmt_file.get();
                x = self.fmt_file.cur.int();
                if x < p + 1 || x > self.hash_used {
                    break 'l6666;
                } else {
                    p = x;
                };
                self.fmt_file.get();
                self.hash[(p - 514) as usize] = self.fmt_file.cur.hh();
                if p == self.hash_used {
                    break;
                }
            };
            for i6 in self.hash_used + 1..=624524 {
                p = i6;
                self.fmt_file.get();
                self.hash[(p - 514) as usize] = self.fmt_file.cur.hh();
            }
            self.fmt_file.get();
            self.cs_count = self.fmt_file.cur.int();
            self.fmt_file.get();
            x = self.fmt_file.cur.int();
            if x < 7 {
                break 'l6666;
            }
            if x > FONT_MEM_SIZE {
                self.term_out.write_text(b"---! Must increase the ");
                self.term_out.write_text(b"font mem size");
                self.term_out.write_ln();
                break 'l6666;
            } else {
                self.fmem_ptr = x;
            };
            for i7 in 0..=self.fmem_ptr - 1 {
                k = i7;
                self.fmt_file.get();
                self.font_info[k as usize] = self.fmt_file.cur;
            }
            self.fmt_file.get();
            x = self.fmt_file.cur.int();
            if x < FONT_BASE {
                break 'l6666;
            }
            if x > FONT_MAX {
                self.term_out.write_text(b"---! Must increase the ");
                self.term_out.write_text(b"font max");
                self.term_out.write_ln();
                break 'l6666;
            } else {
                self.font_ptr = x;
            };
            for i8 in FONT_BASE..=self.font_ptr {
                k = i8;
                self.fmt_file.get();
                self.font_check[k as usize] = self.fmt_file.cur.qqqq();
                self.fmt_file.get();
                self.font_size[k as usize] = self.fmt_file.cur.int();
                self.fmt_file.get();
                self.font_dsize[k as usize] = self.fmt_file.cur.int();
                self.fmt_file.get();
                x = self.fmt_file.cur.int();
                if x < 0 || x > 268435455 {
                    break 'l6666;
                } else {
                    self.font_params[k as usize] = x;
                };
                self.fmt_file.get();
                self.hyphen_char[k as usize] = self.fmt_file.cur.int();
                self.fmt_file.get();
                self.skew_char[k as usize] = self.fmt_file.cur.int();
                self.fmt_file.get();
                x = self.fmt_file.cur.int();
                if x < 0 || x > self.str_ptr {
                    break 'l6666;
                } else {
                    self.font_name[k as usize] = x;
                };
                self.fmt_file.get();
                x = self.fmt_file.cur.int();
                if x < 0 || x > self.str_ptr {
                    break 'l6666;
                } else {
                    self.font_area[k as usize] = x;
                };
                self.fmt_file.get();
                x = self.fmt_file.cur.int();
                if x < 0 || x > 255 {
                    break 'l6666;
                } else {
                    self.font_bc[k as usize] = x as u8;
                };
                self.fmt_file.get();
                x = self.fmt_file.cur.int();
                if x < 0 || x > 255 {
                    break 'l6666;
                } else {
                    self.font_ec[k as usize] = x as u8;
                };
                self.fmt_file.get();
                self.char_base[k as usize] = self.fmt_file.cur.int();
                self.fmt_file.get();
                self.width_base[k as usize] = self.fmt_file.cur.int();
                self.fmt_file.get();
                self.height_base[k as usize] = self.fmt_file.cur.int();
                self.fmt_file.get();
                self.depth_base[k as usize] = self.fmt_file.cur.int();
                self.fmt_file.get();
                self.italic_base[k as usize] = self.fmt_file.cur.int();
                self.fmt_file.get();
                self.lig_kern_base[k as usize] = self.fmt_file.cur.int();
                self.fmt_file.get();
                self.kern_base[k as usize] = self.fmt_file.cur.int();
                self.fmt_file.get();
                self.exten_base[k as usize] = self.fmt_file.cur.int();
                self.fmt_file.get();
                self.param_base[k as usize] = self.fmt_file.cur.int();
                self.fmt_file.get();
                x = self.fmt_file.cur.int();
                if x < 0 || x > self.lo_mem_max {
                    break 'l6666;
                } else {
                    self.font_glue[k as usize] = x;
                };
                self.fmt_file.get();
                x = self.fmt_file.cur.int();
                if x < 0 || x > self.fmem_ptr - 1 {
                    break 'l6666;
                } else {
                    self.bchar_label[k as usize] = x;
                };
                self.fmt_file.get();
                x = self.fmt_file.cur.int();
                if x < MIN_QUARTERWORD || x > 256 {
                    break 'l6666;
                } else {
                    self.font_bchar[k as usize] = x as u16;
                };
                self.fmt_file.get();
                x = self.fmt_file.cur.int();
                if x < MIN_QUARTERWORD || x > 256 {
                    break 'l6666;
                } else {
                    self.font_false_bchar[k as usize] = x as u16;
                };
            }
            self.fmt_file.get();
            x = self.fmt_file.cur.int();
            if x < 0 || x > HYPH_SIZE {
                break 'l6666;
            } else {
                self.hyph_count = x;
            };
            for i9 in 1..=self.hyph_count {
                k = i9;
                self.fmt_file.get();
                x = self.fmt_file.cur.int();
                if x < 0 || x > HYPH_SIZE {
                    break 'l6666;
                } else {
                    j = x;
                };
                self.fmt_file.get();
                x = self.fmt_file.cur.int();
                if x < 0 || x > self.str_ptr {
                    break 'l6666;
                } else {
                    self.hyph_word[j as usize] = x;
                };
                self.fmt_file.get();
                x = self.fmt_file.cur.int();
                if x < 0 || x > 268435455 {
                    break 'l6666;
                } else {
                    self.hyph_list[j as usize] = x;
                };
            }
            self.fmt_file.get();
            x = self.fmt_file.cur.int();
            if x < 0 {
                break 'l6666;
            }
            if x > TRIE_SIZE {
                self.term_out.write_text(b"---! Must increase the ");
                self.term_out.write_text(b"trie size");
                self.term_out.write_ln();
                break 'l6666;
            } else {
                j = x;
            };
            self.trie_max = j;
            for i10 in 0..=j {
                k = i10;
                self.fmt_file.get();
                self.trie[k as usize] = self.fmt_file.cur.hh();
            }
            self.fmt_file.get();
            x = self.fmt_file.cur.int();
            if x < 0 {
                break 'l6666;
            }
            if x > TRIE_OP_SIZE {
                self.term_out.write_text(b"---! Must increase the ");
                self.term_out.write_text(b"trie op size");
                self.term_out.write_ln();
                break 'l6666;
            } else {
                j = x;
            };
            self.trie_op_ptr = j;
            for i11 in 1..=j {
                k = i11;
                self.fmt_file.get();
                x = self.fmt_file.cur.int();
                if x < 0 || x > 63 {
                    break 'l6666;
                } else {
                    self.hyf_distance[(k - 1) as usize] = x as u8;
                };
                self.fmt_file.get();
                x = self.fmt_file.cur.int();
                if x < 0 || x > 63 {
                    break 'l6666;
                } else {
                    self.hyf_num[(k - 1) as usize] = x as u8;
                };
                self.fmt_file.get();
                x = self.fmt_file.cur.int();
                if x < MIN_QUARTERWORD || x > MAX_QUARTERWORD {
                    break 'l6666;
                } else {
                    self.hyf_next[(k - 1) as usize] = x as u16;
                };
            }
            for i12 in 0..=255 {
                k = i12;
                self.trie_used[k as usize] = MIN_QUARTERWORD as u16;
            }
            k = 256;
            while j > 0 {
                self.fmt_file.get();
                x = self.fmt_file.cur.int();
                if x < 0 || x > k - 1 {
                    break 'l6666;
                } else {
                    k = x;
                };
                self.fmt_file.get();
                x = self.fmt_file.cur.int();
                if x < 1 || x > j {
                    break 'l6666;
                } else {
                    x = x;
                };
                self.trie_used[k as usize] = x as u16;
                j -= x;
                self.op_start[k as usize] = j as u16;
            }
            self.trie_not_ready = false;
            self.fmt_file.get();
            x = self.fmt_file.cur.int();
            if x < BATCH_MODE || x > ERROR_STOP_MODE {
                break 'l6666;
            } else {
                self.interaction = x;
            };
            self.fmt_file.get();
            x = self.fmt_file.cur.int();
            if x < 0 || x > self.str_ptr {
                break 'l6666;
            } else {
                self.format_ident = x;
            };
            self.fmt_file.get();
            x = self.fmt_file.cur.int();
            if x != 69069 || self.fmt_file.eof() {
                break 'l6666;
            }
            ret = true;
            return ret;
        };
        self.term_out.write_text(b"(Fatal format file error; I'm stymied)");
        self.term_out.write_ln();
        ret = false;
        ret
    }
}
