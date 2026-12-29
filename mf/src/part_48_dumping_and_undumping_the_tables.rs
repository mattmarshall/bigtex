//! Part 48: Dumping and undumping the tables
//!
//! # §1183
//!
//! After `INIMF` has seen a collection of macros, it
//! can write all the necessary information on an auxiliary file so
//! that production versions of METAFONT are able to initialize their
//! memory at high speed. The present section of the program takes
//! care of such output and input. We shall consider simultaneously
//! the processes of storing and restoring,
//! so that the inverse relation between them is clear.
//!
//! The global variable `base_ident` is a string that is printed right
//! after the `banner` line when METAFONT is ready to start. For `INIMF` this
//! string says simply ‘`(INIMF)`’; for other versions of METAFONT it says,
//! for example, ‘`(preloaded base=plain 1984.2.29)`’, showing the year,
//! month, and day that the base file was created. We have `base_ident=0`
//! before METAFONT’s tables are loaded.
//!
//! # §1188
//!
//! Base files consist of `memory_word` items, and we use the following
//! macros to dump words of different types:
//!
//! # §1189
//!
//! The inverse macros are slightly more complicated, since we need to check
//! the range of the values we are reading in. We say ‘`undump(a)(b)(x)`’ to
//! read an integer value `x` that is supposed to be in the range `a<=x<=b`.
//! System error messages should be suppressed when undumping.
//!
//! # §1190
//!
//! The next few sections of the program should make it clear how we use the
//! dump/undump macros.
//!
//! # §1191
//!
//! Sections of a `WEB` program that are “commented out” still contribute
//! strings to the string pool; therefore `INIMF` and METAFONT will have
//! the same strings. (And it is, of course, a good thing that they do.)
//!
//! # §1194
//!
//! By sorting the list of available spaces in the variable-size portion of
//! `mem`, we are usually able to get by without having to dump very much
//! of the dynamic memory.
//!
//! We recompute `var_used` and `dyn_used`, so that `INIMF` dumps valid
//! information even when it has not been gathering statistics.
//!
//! # §1196
//!
//! A different scheme is used to compress the hash table, since its lower region
//! is usually sparse. When `text(p)<>0` for `p<=hash_used`, we output three
//! words: `p`, `hash[p]`, and `eqtb[p]`. The hash table is, of course, densely
//! packed for `p>=hash_used`, so the remaining entries are output in a block.
//!
//! # §1198
//!
//! We have already printed a lot of statistics, so we set `tracing_stats:=0`
//! to prevent them from appearing again.
use super::*;
impl Mf {
    /// §1186
    pub fn store_base_file(&mut self) {
        let mut k: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut x: i32 = 0;
        let mut w: FourQuarters = zero();
        self.selector = NEW_STRING;
        self.print(1071);
        self.print(self.job_name);
        self.print_char(32);
        let t0 = self.round_unscaled(self.internal[13]);
        self.print_int(t0);
        self.print_char(46);
        let t1 = self.round_unscaled(self.internal[14]);
        self.print_int(t1);
        self.print_char(46);
        let t2 = self.round_unscaled(self.internal[15]);
        self.print_int(t2);
        self.print_char(41);
        if self.interaction == BATCH_MODE {
            self.selector = LOG_ONLY;
        } else {
            self.selector = TERM_AND_LOG;
        };
        if self.pool_ptr + 1 > self.max_pool_ptr {
            if self.pool_ptr + 1 > POOL_SIZE {
                self.overflow(257, POOL_SIZE - self.init_pool_ptr);
            }
            self.max_pool_ptr = self.pool_ptr + 1;
        }
        self.base_ident = self.make_string();
        self.str_ref[self.base_ident as usize] = MAX_STR_REF as u8;
        self.pack_job_name(BASE_EXTENSION);
        while !{
            let mut t3 = take(&mut self.base_file);
            let r4 = self.w_open_out(&mut t3);
            self.base_file = t3;
            r4
        } {
            self.prompt_file_name(1072, BASE_EXTENSION);
        }
        self.print_nl(1073);
        let t7 = {
            let mut t5 = take(&mut self.base_file);
            let r6 = self.w_make_name_string(&mut t5);
            self.base_file = t5;
            r6
        };
        self.slow_print(t7);
        self.flush_string(self.str_ptr - 1);
        self.print_nl(285);
        self.slow_print(self.base_ident);
        self.base_file.cur.set_int(461259239);
        self.base_file.put();
        self.base_file.cur.set_int(MEM_MIN);
        self.base_file.put();
        self.base_file.cur.set_int(30000);
        self.base_file.put();
        self.base_file.cur.set_int(HASH_SIZE);
        self.base_file.put();
        self.base_file.cur.set_int(HASH_PRIME);
        self.base_file.put();
        self.base_file.cur.set_int(MAX_IN_OPEN);
        self.base_file.put();
        self.base_file.cur.set_int(self.pool_ptr);
        self.base_file.put();
        self.base_file.cur.set_int(self.str_ptr);
        self.base_file.put();
        for i8 in 0..=self.str_ptr {
            k = i8;
            self.base_file.cur.set_int(self.str_start[k as usize] as i32);
            self.base_file.put();
        }
        k = 0;
        while k + 4 < self.pool_ptr {
            w.set_b0(self.str_pool[k as usize] as i32);
            w.set_b1(self.str_pool[(k + 1) as usize] as i32);
            w.set_b2(self.str_pool[(k + 2) as usize] as i32);
            w.set_b3(self.str_pool[(k + 3) as usize] as i32);
            self.base_file.cur.set_qqqq(w);
            self.base_file.put();
            k += 4;
        }
        k = self.pool_ptr - 4;
        w.set_b0(self.str_pool[k as usize] as i32);
        w.set_b1(self.str_pool[(k + 1) as usize] as i32);
        w.set_b2(self.str_pool[(k + 2) as usize] as i32);
        w.set_b3(self.str_pool[(k + 3) as usize] as i32);
        self.base_file.cur.set_qqqq(w);
        self.base_file.put();
        self.print_ln();
        self.print_int(self.str_ptr);
        self.print(1068);
        self.print_int(self.pool_ptr);
        self.sort_avail();
        self.var_used = 0;
        self.base_file.cur.set_int(self.lo_mem_max);
        self.base_file.put();
        self.base_file.cur.set_int(self.rover);
        self.base_file.put();
        p = MEM_MIN;
        q = self.rover;
        x = 0;
        loop {
            for i9 in p..=q + 1 {
                k = i9;
                self.base_file.cur = self.mem[k as usize];
                self.base_file.put();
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
        for i10 in p..=self.lo_mem_max {
            k = i10;
            self.base_file.cur = self.mem[k as usize];
            self.base_file.put();
        }
        x = x + self.lo_mem_max + 1 - p;
        self.base_file.cur.set_int(self.hi_mem_min);
        self.base_file.put();
        self.base_file.cur.set_int(self.avail);
        self.base_file.put();
        for i11 in self.hi_mem_min..=self.mem_end {
            k = i11;
            self.base_file.cur = self.mem[k as usize];
            self.base_file.put();
        }
        x = x + self.mem_end + 1 - self.hi_mem_min;
        p = self.avail;
        while p != MEM_MIN {
            self.dyn_used -= 1;
            p = self.link(p);
        }
        self.base_file.cur.set_int(self.var_used);
        self.base_file.put();
        self.base_file.cur.set_int(self.dyn_used);
        self.base_file.put();
        self.print_ln();
        self.print_int(x);
        self.print(1069);
        self.print_int(self.var_used);
        self.print_char(38);
        self.print_int(self.dyn_used);
        self.base_file.cur.set_int(self.hash_used);
        self.base_file.put();
        self.st_count = 2356 - self.hash_used;
        for i12 in 1..=self.hash_used {
            p = i12;
            if self.text(p) != 0 {
                self.base_file.cur.set_int(p);
                self.base_file.put();
                self.base_file.cur.set_hh(self.hash[(p - 1) as usize]);
                self.base_file.put();
                self.base_file.cur.set_hh(self.eqtb[(p - 1) as usize]);
                self.base_file.put();
                self.st_count += 1;
            }
        }
        for i13 in self.hash_used + 1..=2369 {
            p = i13;
            self.base_file.cur.set_hh(self.hash[(p - 1) as usize]);
            self.base_file.put();
            self.base_file.cur.set_hh(self.eqtb[(p - 1) as usize]);
            self.base_file.put();
        }
        self.base_file.cur.set_int(self.st_count);
        self.base_file.put();
        self.print_ln();
        self.print_int(self.st_count);
        self.print(1070);
        self.base_file.cur.set_int(self.int_ptr);
        self.base_file.put();
        for i14 in 1..=self.int_ptr {
            k = i14;
            self.base_file.cur.set_int(self.internal[(k - 1) as usize]);
            self.base_file.put();
            self.base_file.cur.set_int(self.int_name[(k - 1) as usize] as i32);
            self.base_file.put();
        }
        self.base_file.cur.set_int(self.start_sym);
        self.base_file.put();
        self.base_file.cur.set_int(self.interaction);
        self.base_file.put();
        self.base_file.cur.set_int(self.base_ident);
        self.base_file.put();
        self.base_file.cur.set_int(self.bg_loc);
        self.base_file.put();
        self.base_file.cur.set_int(self.eg_loc);
        self.base_file.put();
        self.base_file.cur.set_int(self.serial_no);
        self.base_file.put();
        self.base_file.cur.set_int(69069);
        self.base_file.put();
        self.internal[11] = 0;
        let mut t15 = take(&mut self.base_file);
        let r16 = self.w_close(&mut t15);
        self.base_file = t15;
        r16;
    }
    /// Corresponding to the procedure that dumps a base file, we also have a function
    /// that reads one in. The function returns `false` if the dumped base is
    /// incompatible with the present METAFONT table sizes, etc.
    ///
    /// §1187
    pub fn load_base_file(&mut self) -> bool {
        let mut ret: bool = false;
        let mut k: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut x: i32 = 0;
        let mut w: FourQuarters = zero();
        'l6666: {
            x = self.base_file.cur.int();
            if x != 461259239 {
                break 'l6666;
            }
            self.base_file.get();
            x = self.base_file.cur.int();
            if x != MEM_MIN {
                break 'l6666;
            }
            self.base_file.get();
            x = self.base_file.cur.int();
            if x != 30000 {
                break 'l6666;
            }
            self.base_file.get();
            x = self.base_file.cur.int();
            if x != HASH_SIZE {
                break 'l6666;
            }
            self.base_file.get();
            x = self.base_file.cur.int();
            if x != HASH_PRIME {
                break 'l6666;
            }
            self.base_file.get();
            x = self.base_file.cur.int();
            if x != MAX_IN_OPEN {
                break 'l6666;
            }
            self.base_file.get();
            x = self.base_file.cur.int();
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
            self.base_file.get();
            x = self.base_file.cur.int();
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
                self.base_file.get();
                x = self.base_file.cur.int();
                if x < 0 || x > self.pool_ptr {
                    break 'l6666;
                } else {
                    self.str_start[k as usize] = x as u16;
                };
                self.str_ref[k as usize] = MAX_STR_REF as u8;
            }
            k = 0;
            while k + 4 < self.pool_ptr {
                self.base_file.get();
                w = self.base_file.cur.qqqq();
                self.str_pool[k as usize] = w.b0() as u8;
                self.str_pool[(k + 1) as usize] = w.b1() as u8;
                self.str_pool[(k + 2) as usize] = w.b2() as u8;
                self.str_pool[(k + 3) as usize] = w.b3() as u8;
                k += 4;
            }
            k = self.pool_ptr - 4;
            self.base_file.get();
            w = self.base_file.cur.qqqq();
            self.str_pool[k as usize] = w.b0() as u8;
            self.str_pool[(k + 1) as usize] = w.b1() as u8;
            self.str_pool[(k + 2) as usize] = w.b2() as u8;
            self.str_pool[(k + 3) as usize] = w.b3() as u8;
            self.init_str_ptr = self.str_ptr;
            self.init_pool_ptr = self.pool_ptr;
            self.max_str_ptr = self.str_ptr;
            self.max_pool_ptr = self.pool_ptr;
            self.base_file.get();
            x = self.base_file.cur.int();
            if x < 1022 || x > 29997 {
                break 'l6666;
            } else {
                self.lo_mem_max = x;
            };
            self.base_file.get();
            x = self.base_file.cur.int();
            if x < 23 || x > self.lo_mem_max {
                break 'l6666;
            } else {
                self.rover = x;
            };
            p = MEM_MIN;
            q = self.rover;
            loop {
                for i1 in p..=q + 1 {
                    k = i1;
                    self.base_file.get();
                    self.mem[k as usize] = self.base_file.cur;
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
                self.base_file.get();
                self.mem[k as usize] = self.base_file.cur;
            }
            self.base_file.get();
            x = self.base_file.cur.int();
            if x < self.lo_mem_max + 1 || x > 29998 {
                break 'l6666;
            } else {
                self.hi_mem_min = x;
            };
            self.base_file.get();
            x = self.base_file.cur.int();
            if x < MEM_MIN || x > 30000 {
                break 'l6666;
            } else {
                self.avail = x;
            };
            self.mem_end = 30000;
            for i3 in self.hi_mem_min..=self.mem_end {
                k = i3;
                self.base_file.get();
                self.mem[k as usize] = self.base_file.cur;
            }
            self.base_file.get();
            self.var_used = self.base_file.cur.int();
            self.base_file.get();
            self.dyn_used = self.base_file.cur.int();
            self.base_file.get();
            x = self.base_file.cur.int();
            if x < 1 || x > 2357 {
                break 'l6666;
            } else {
                self.hash_used = x;
            };
            p = 0;
            loop {
                self.base_file.get();
                x = self.base_file.cur.int();
                if x < p + 1 || x > self.hash_used {
                    break 'l6666;
                } else {
                    p = x;
                };
                self.base_file.get();
                self.hash[(p - 1) as usize] = self.base_file.cur.hh();
                self.base_file.get();
                self.eqtb[(p - 1) as usize] = self.base_file.cur.hh();
                if p == self.hash_used {
                    break;
                }
            };
            for i4 in self.hash_used + 1..=2369 {
                p = i4;
                self.base_file.get();
                self.hash[(p - 1) as usize] = self.base_file.cur.hh();
                self.base_file.get();
                self.eqtb[(p - 1) as usize] = self.base_file.cur.hh();
            }
            self.base_file.get();
            self.st_count = self.base_file.cur.int();
            self.base_file.get();
            x = self.base_file.cur.int();
            if x < MAX_GIVEN_INTERNAL || x > MAX_INTERNAL {
                break 'l6666;
            } else {
                self.int_ptr = x;
            };
            for i5 in 1..=self.int_ptr {
                k = i5;
                self.base_file.get();
                self.internal[(k - 1) as usize] = self.base_file.cur.int();
                self.base_file.get();
                x = self.base_file.cur.int();
                if x < 0 || x > self.str_ptr {
                    break 'l6666;
                } else {
                    self.int_name[(k - 1) as usize] = x as u16;
                };
            }
            self.base_file.get();
            x = self.base_file.cur.int();
            if x < 0 || x > 2357 {
                break 'l6666;
            } else {
                self.start_sym = x;
            };
            self.base_file.get();
            x = self.base_file.cur.int();
            if x < BATCH_MODE || x > ERROR_STOP_MODE {
                break 'l6666;
            } else {
                self.interaction = x;
            };
            self.base_file.get();
            x = self.base_file.cur.int();
            if x < 0 || x > self.str_ptr {
                break 'l6666;
            } else {
                self.base_ident = x;
            };
            self.base_file.get();
            x = self.base_file.cur.int();
            if x < 1 || x > 2369 {
                break 'l6666;
            } else {
                self.bg_loc = x;
            };
            self.base_file.get();
            x = self.base_file.cur.int();
            if x < 1 || x > 2369 {
                break 'l6666;
            } else {
                self.eg_loc = x;
            };
            self.base_file.get();
            self.serial_no = self.base_file.cur.int();
            self.base_file.get();
            x = self.base_file.cur.int();
            if x != 69069 || self.base_file.eof() {
                break 'l6666;
            }
            ret = true;
            return ret;
        };
        self.term_out.write_text(b"(Fatal base file error; I'm stymied)");
        self.term_out.write_ln();
        ret = false;
        ret
    }
}
