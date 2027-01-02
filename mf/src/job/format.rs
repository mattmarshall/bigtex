//! Dumping and undumping the tables.
//!
//! Methods of [`Mf`]:
//!
//! - [`store_base_file`](crate::Mf::store_base_file)
//! - [`load_base_file`](crate::Mf::load_base_file): Corresponding to the procedure that dumps a base file, we also have a function that reads one in.
//!
//! # Dumping and undumping the tables
//!
//! Part 48 of the book, §1183 to §1201.
//!
//! ## §1183
//!
//! After `INIMF` has seen a collection of macros, it
//! can write all the necessary information on an auxiliary file so
//! that production versions of METAFONT are able to initialize their
//! memory at high speed. The present section of the program takes
//! care of such output and input. We shall consider simultaneously
//! the processes of storing and restoring,
//! so that the inverse relation between them is clear.
//!
//! The global variable [`base_ident`] is a string that is printed right
//! after the `banner` line when METAFONT is ready to start. For `INIMF` this
//! string says simply ‘`(INIMF)`’; for other versions of METAFONT it says,
//! for example, ‘`(preloaded base=plain 1984.2.29)`’, showing the year,
//! month, and day that the base file was created. We have `base_ident=0`
//! before METAFONT’s tables are loaded.
//!
//! ## §1188
//!
//! Base files consist of `memory_word` items, and we use the following
//! macros to dump words of different types:
//!
//! ## §1189
//!
//! The inverse macros are slightly more complicated, since we need to check
//! the range of the values we are reading in. We say ‘`undump(a)(b)(x)`’ to
//! read an integer value `x` that is supposed to be in the range `a<=x<=b`.
//! System error messages should be suppressed when undumping.
//!
//! ## §1190
//!
//! The next few sections of the program should make it clear how we use the
//! dump/undump macros.
//!
//! ## §1191
//!
//! Sections of a `WEB` program that are “commented out” still contribute
//! strings to the string pool; therefore `INIMF` and METAFONT will have
//! the same strings. (And it is, of course, a good thing that they do.)
//!
//! ## §1194
//!
//! By sorting the list of available spaces in the variable-size portion of
//! [`mem`], we are usually able to get by without having to dump very much
//! of the dynamic memory.
//!
//! We recompute [`var_used`] and [`dyn_used`], so that `INIMF` dumps valid
//! information even when it has not been gathering statistics.
//!
//! ## §1196
//!
//! A different scheme is used to compress the hash table, since its lower region
//! is usually sparse. When `text(p)<>0` for `p<=hash_used`, we output three
//! words: `p`, `hash[p]`, and `eqtb[p]`. The hash table is, of course, densely
//! packed for `p>=hash_used`, so the remaining entries are output in a block.
//!
//! ## §1198
//!
//! We have already printed a lot of statistics, so we set `tracing_stats:=0`
//! to prevent them from appearing again.
//!
//! [`base_ident`]: field@crate::job::format::BaseFile::base_ident
//! [`dyn_used`]: field@crate::memory::Memory::dyn_used
//! [`mem`]: field@crate::memory::Memory::mem
//! [`var_used`]: field@crate::memory::Memory::var_used

use crate::Mf;
use crate::config::{
    HASH_PRIME, HASH_SIZE, MAX_INTERNAL, MAX_IN_OPEN, MAX_STRINGS, MEM_MIN, POOL_SIZE,
};
use crate::strings::{MAX_STR_REF, PoolPointer};
use crate::arith::{Scaled, round_unscaled};
use crate::print::{LOG_ONLY, NEW_STRING, TERM_AND_LOG};
use crate::errors::{BATCH_MODE, ERROR_STOP_MODE, Exit, Interaction};
use crate::memory::Pointer;
use crate::memory::word::{FourQuarters, MemoryWord};
use crate::symbols::commands::MAX_GIVEN_INTERNAL;
use crate::input::files::w_close;
use crate::input::names::BASE_EXTENSION;
use pascal_rt::{PascalFile, take, zero};

/// Dumping and undumping the tables.
pub struct BaseFile {
    /// §1183
    pub base_ident: i32,
    /// For input or output of base information.
    ///
    /// §1188
    pub base_file: PascalFile<MemoryWord>,
}

impl Default for BaseFile {
    fn default() -> Self {
        BaseFile {
            base_ident: 0,
            base_file: zero(),
        }
    }
}

/// # Dumping and undumping the tables
///
/// See [`job::format`](crate::job::format).
impl Mf {
    /// §1186
    pub fn store_base_file(&mut self) -> Result<(), Exit> {
        let mut k: i32 = 0;
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut x: i32 = 0;
        let mut w: FourQuarters = zero();
        self.printer.selector = NEW_STRING;
        self.print(1071);
        self.print(self.files.job_name);
        self.print_char(32);
        let t0 = round_unscaled(self.internals.internal[13]);
        self.print_int(t0);
        self.print_char(46);
        let t1 = round_unscaled(self.internals.internal[14]);
        self.print_int(t1);
        self.print_char(46);
        let t2 = round_unscaled(self.internals.internal[15]);
        self.print_int(t2);
        self.print_char(41);
        if self.errors.interaction == BATCH_MODE {
            self.printer.selector = LOG_ONLY;
        } else {
            self.printer.selector = TERM_AND_LOG;
        };
        if self.strings.pool_ptr + 1 > self.strings.max_pool_ptr {
            if self.strings.pool_ptr + 1 > POOL_SIZE {
                return Err(
                    Exit::Overflow(257, POOL_SIZE - self.strings.init_pool_ptr.0),
                );
            }
            self.strings.max_pool_ptr = self.strings.pool_ptr + 1;
        }
        self.base.base_ident = self.strings.make_string()?;
        self.strings.str_ref[self.base.base_ident as usize] = MAX_STR_REF as u8;
        self.files.pack_job_name(BASE_EXTENSION, &mut self.chars, &mut self.strings);
        while !{
            let mut t3 = take(&mut self.base.base_file);
            let r4 = self.files.w_open_out(&mut t3);
            self.base.base_file = t3;
            r4
        } {
            self.prompt_file_name(1072, BASE_EXTENSION)?;
        }
        self.print_nl(1073);
        let t7 = {
            let mut t5 = take(&mut self.base.base_file);
            let r6 = self
                .files
                .w_make_name_string(&mut t5, &mut self.chars, &mut self.strings);
            self.base.base_file = t5;
            r6?
        };
        self.slow_print(t7);
        self.strings.flush_string(self.strings.str_ptr - 1);
        self.print_nl(285);
        self.slow_print(self.base.base_ident);
        self.base.base_file.cur.set_int(461259239);
        self.base.base_file.put();
        self.base.base_file.cur.set_int(MEM_MIN);
        self.base.base_file.put();
        self.base.base_file.cur.set_int(30000);
        self.base.base_file.put();
        self.base.base_file.cur.set_int(HASH_SIZE);
        self.base.base_file.put();
        self.base.base_file.cur.set_int(HASH_PRIME);
        self.base.base_file.put();
        self.base.base_file.cur.set_int(MAX_IN_OPEN);
        self.base.base_file.put();
        self.base.base_file.cur.set_int(self.strings.pool_ptr.0);
        self.base.base_file.put();
        self.base.base_file.cur.set_int(self.strings.str_ptr);
        self.base.base_file.put();
        for i8 in 0..=self.strings.str_ptr {
            k = i8;
            self.base
                .base_file
                .cur
                .set_int(PoolPointer(self.strings.str_start[k as usize] as i32).0);
            self.base.base_file.put();
        }
        k = 0;
        while k + 4 < self.strings.pool_ptr.0 {
            w.b0 = self.strings.str_pool[k as usize] as i32 as u8;
            w.b1 = self.strings.str_pool[(k + 1) as usize] as i32 as u8;
            w.b2 = self.strings.str_pool[(k + 2) as usize] as i32 as u8;
            w.b3 = self.strings.str_pool[(k + 3) as usize] as i32 as u8;
            self.base.base_file.cur.set_qqqq(w);
            self.base.base_file.put();
            k += 4;
        }
        k = (self.strings.pool_ptr - 4).0;
        w.b0 = self.strings.str_pool[k as usize] as i32 as u8;
        w.b1 = self.strings.str_pool[(k + 1) as usize] as i32 as u8;
        w.b2 = self.strings.str_pool[(k + 2) as usize] as i32 as u8;
        w.b3 = self.strings.str_pool[(k + 3) as usize] as i32 as u8;
        self.base.base_file.cur.set_qqqq(w);
        self.base.base_file.put();
        self.printer.print_ln(&mut self.input);
        self.print_int(self.strings.str_ptr);
        self.print(1068);
        self.print_int(self.strings.pool_ptr.0);
        self.sort_avail()?;
        self.memory.var_used = 0;
        self.base.base_file.cur.set_int(self.memory.lo_mem_max.0);
        self.base.base_file.put();
        self.base.base_file.cur.set_int(self.memory.rover.0);
        self.base.base_file.put();
        p = Pointer(MEM_MIN);
        q = self.memory.rover;
        x = 0;
        loop {
            for i9 in p.0..=(q + 1).0 {
                k = i9;
                self.base.base_file.cur = self.memory.mem[k as usize];
                self.base.base_file.put();
            }
            x = x + q + 2 - p;
            self.memory.var_used = self.memory.var_used + q - p;
            p = Pointer(q.0 + self.memory.info(q).0);
            q = self.memory.rlink(q);
            if q == self.memory.rover {
                break;
            }
        };
        self.memory.var_used = self.memory.var_used + self.memory.lo_mem_max - p;
        self.memory.dyn_used = self.memory.mem_end + 1 - self.memory.hi_mem_min;
        for i10 in p.0..=self.memory.lo_mem_max.0 {
            k = i10;
            self.base.base_file.cur = self.memory.mem[k as usize];
            self.base.base_file.put();
        }
        x = x + self.memory.lo_mem_max + 1 - p;
        self.base.base_file.cur.set_int(self.memory.hi_mem_min.0);
        self.base.base_file.put();
        self.base.base_file.cur.set_int(self.memory.avail.0);
        self.base.base_file.put();
        for i11 in self.memory.hi_mem_min.0..=self.memory.mem_end.0 {
            k = i11;
            self.base.base_file.cur = self.memory.mem[k as usize];
            self.base.base_file.put();
        }
        x = x + self.memory.mem_end + 1 - self.memory.hi_mem_min;
        p = self.memory.avail;
        while p != MEM_MIN {
            self.memory.dyn_used -= 1;
            p = self.memory.link(p);
        }
        self.base.base_file.cur.set_int(self.memory.var_used);
        self.base.base_file.put();
        self.base.base_file.cur.set_int(self.memory.dyn_used);
        self.base.base_file.put();
        self.printer.print_ln(&mut self.input);
        self.print_int(x);
        self.print(1069);
        self.print_int(self.memory.var_used);
        self.print_char(38);
        self.print_int(self.memory.dyn_used);
        self.base.base_file.cur.set_int(self.symbols.hash_used.0);
        self.base.base_file.put();
        self.symbols.st_count = 2356 - self.symbols.hash_used.0;
        for i12 in 1..=self.symbols.hash_used.0 {
            p = Pointer(i12);
            if self.symbols.text(p) != 0 {
                self.base.base_file.cur.set_int(p.0);
                self.base.base_file.put();
                self.base.base_file.cur.hh = self.symbols.hash[(p.0 - 1) as usize];
                self.base.base_file.put();
                self.base.base_file.cur.hh = self.symbols.eqtb[(p.0 - 1) as usize];
                self.base.base_file.put();
                self.symbols.st_count += 1;
            }
        }
        for i13 in (self.symbols.hash_used + 1).0..=2369 {
            p = Pointer(i13);
            self.base.base_file.cur.hh = self.symbols.hash[(p.0 - 1) as usize];
            self.base.base_file.put();
            self.base.base_file.cur.hh = self.symbols.eqtb[(p.0 - 1) as usize];
            self.base.base_file.put();
        }
        self.base.base_file.cur.set_int(self.symbols.st_count);
        self.base.base_file.put();
        self.printer.print_ln(&mut self.input);
        self.print_int(self.symbols.st_count);
        self.print(1070);
        self.base.base_file.cur.set_int(self.internals.int_ptr);
        self.base.base_file.put();
        for i14 in 1..=self.internals.int_ptr {
            k = i14;
            self.base.base_file.cur.set_int(self.internals.internal[(k - 1) as usize].0);
            self.base.base_file.put();
            self.base
                .base_file
                .cur
                .set_int(self.internals.int_name[(k - 1) as usize] as i32);
            self.base.base_file.put();
        }
        self.base.base_file.cur.set_int(self.commands.start_sym.0);
        self.base.base_file.put();
        self.base.base_file.cur.set_int(self.errors.interaction.0);
        self.base.base_file.put();
        self.base.base_file.cur.set_int(self.base.base_ident);
        self.base.base_file.put();
        self.base.base_file.cur.set_int(self.macros.bg_loc.0);
        self.base.base_file.put();
        self.base.base_file.cur.set_int(self.macros.eg_loc.0);
        self.base.base_file.put();
        self.base.base_file.cur.set_int(self.equations.serial_no);
        self.base.base_file.put();
        self.base.base_file.cur.set_int(69069);
        self.base.base_file.put();
        self.internals.internal[11] = Scaled(0);
        let mut t15 = take(&mut self.base.base_file);
        let r16 = w_close(&mut t15);
        self.base.base_file = t15;
        r16;
        Ok(())
    }

    /// Corresponding to the procedure that dumps a base file, we also have a function
    /// that reads one in. The function returns `false` if the dumped base is
    /// incompatible with the present METAFONT table sizes, etc.
    ///
    /// §1187
    pub fn load_base_file(&mut self) -> bool {
        let mut ret: bool = false;
        let mut k: i32 = 0;
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut x: i32 = 0;
        let mut w: FourQuarters = zero();
        'l6666: {
            x = self.base.base_file.cur.int();
            if x != 461259239 {
                break 'l6666;
            }
            self.base.base_file.get();
            x = self.base.base_file.cur.int();
            if x != MEM_MIN {
                break 'l6666;
            }
            self.base.base_file.get();
            x = self.base.base_file.cur.int();
            if x != 30000 {
                break 'l6666;
            }
            self.base.base_file.get();
            x = self.base.base_file.cur.int();
            if x != HASH_SIZE {
                break 'l6666;
            }
            self.base.base_file.get();
            x = self.base.base_file.cur.int();
            if x != HASH_PRIME {
                break 'l6666;
            }
            self.base.base_file.get();
            x = self.base.base_file.cur.int();
            if x != MAX_IN_OPEN {
                break 'l6666;
            }
            self.base.base_file.get();
            x = self.base.base_file.cur.int();
            if x < 0 {
                break 'l6666;
            }
            if x > POOL_SIZE {
                self.input.term_out.write_text(b"---! Must increase the ");
                self.input.term_out.write_text(b"string pool size");
                self.input.term_out.write_ln();
                break 'l6666;
            } else {
                self.strings.pool_ptr = PoolPointer(x);
            };
            self.base.base_file.get();
            x = self.base.base_file.cur.int();
            if x < 0 {
                break 'l6666;
            }
            if x > MAX_STRINGS {
                self.input.term_out.write_text(b"---! Must increase the ");
                self.input.term_out.write_text(b"max strings");
                self.input.term_out.write_ln();
                break 'l6666;
            } else {
                self.strings.str_ptr = x;
            };
            for i0 in 0..=self.strings.str_ptr {
                k = i0;
                self.base.base_file.get();
                x = self.base.base_file.cur.int();
                if x < 0 || x > self.strings.pool_ptr.0 {
                    break 'l6666;
                } else {
                    self.strings.str_start[k as usize] = x as u16;
                };
                self.strings.str_ref[k as usize] = MAX_STR_REF as u8;
            }
            k = 0;
            while k + 4 < self.strings.pool_ptr.0 {
                self.base.base_file.get();
                w = self.base.base_file.cur.qqqq();
                self.strings.str_pool[k as usize] = w.b0 as i32 as u8;
                self.strings.str_pool[(k + 1) as usize] = w.b1 as i32 as u8;
                self.strings.str_pool[(k + 2) as usize] = w.b2 as i32 as u8;
                self.strings.str_pool[(k + 3) as usize] = w.b3 as i32 as u8;
                k += 4;
            }
            k = (self.strings.pool_ptr - 4).0;
            self.base.base_file.get();
            w = self.base.base_file.cur.qqqq();
            self.strings.str_pool[k as usize] = w.b0 as i32 as u8;
            self.strings.str_pool[(k + 1) as usize] = w.b1 as i32 as u8;
            self.strings.str_pool[(k + 2) as usize] = w.b2 as i32 as u8;
            self.strings.str_pool[(k + 3) as usize] = w.b3 as i32 as u8;
            self.strings.init_str_ptr = self.strings.str_ptr;
            self.strings.init_pool_ptr = self.strings.pool_ptr;
            self.strings.max_str_ptr = self.strings.str_ptr;
            self.strings.max_pool_ptr = self.strings.pool_ptr;
            self.base.base_file.get();
            x = self.base.base_file.cur.int();
            if x < 1022 || x > 29997 {
                break 'l6666;
            } else {
                self.memory.lo_mem_max = Pointer(x);
            };
            self.base.base_file.get();
            x = self.base.base_file.cur.int();
            if x < 23 || x > self.memory.lo_mem_max.0 {
                break 'l6666;
            } else {
                self.memory.rover = Pointer(x);
            };
            p = Pointer(MEM_MIN);
            q = self.memory.rover;
            loop {
                for i1 in p.0..=(q + 1).0 {
                    k = i1;
                    self.base.base_file.get();
                    self.memory.mem[k as usize] = self.base.base_file.cur;
                }
                p = Pointer(q.0 + self.memory.info(q).0);
                if p > self.memory.lo_mem_max
                    || q >= self.memory.rlink(q)
                        && self.memory.rlink(q) != self.memory.rover
                {
                    break 'l6666;
                }
                q = self.memory.rlink(q);
                if q == self.memory.rover {
                    break;
                }
            };
            for i2 in p.0..=self.memory.lo_mem_max.0 {
                k = i2;
                self.base.base_file.get();
                self.memory.mem[k as usize] = self.base.base_file.cur;
            }
            self.base.base_file.get();
            x = self.base.base_file.cur.int();
            if x < (self.memory.lo_mem_max + 1).0 || x > 29998 {
                break 'l6666;
            } else {
                self.memory.hi_mem_min = Pointer(x);
            };
            self.base.base_file.get();
            x = self.base.base_file.cur.int();
            if x < MEM_MIN || x > 30000 {
                break 'l6666;
            } else {
                self.memory.avail = Pointer(x);
            };
            self.memory.mem_end = Pointer(30000);
            for i3 in self.memory.hi_mem_min.0..=self.memory.mem_end.0 {
                k = i3;
                self.base.base_file.get();
                self.memory.mem[k as usize] = self.base.base_file.cur;
            }
            self.base.base_file.get();
            self.memory.var_used = self.base.base_file.cur.int();
            self.base.base_file.get();
            self.memory.dyn_used = self.base.base_file.cur.int();
            self.base.base_file.get();
            x = self.base.base_file.cur.int();
            if x < 1 || x > 2357 {
                break 'l6666;
            } else {
                self.symbols.hash_used = Pointer(x);
            };
            p = Pointer(0);
            loop {
                self.base.base_file.get();
                x = self.base.base_file.cur.int();
                if x < (p + 1).0 || x > self.symbols.hash_used.0 {
                    break 'l6666;
                } else {
                    p = Pointer(x);
                };
                self.base.base_file.get();
                self.symbols.hash[(p.0 - 1) as usize] = self.base.base_file.cur.hh;
                self.base.base_file.get();
                self.symbols.eqtb[(p.0 - 1) as usize] = self.base.base_file.cur.hh;
                if p == self.symbols.hash_used {
                    break;
                }
            };
            for i4 in (self.symbols.hash_used + 1).0..=2369 {
                p = Pointer(i4);
                self.base.base_file.get();
                self.symbols.hash[(p.0 - 1) as usize] = self.base.base_file.cur.hh;
                self.base.base_file.get();
                self.symbols.eqtb[(p.0 - 1) as usize] = self.base.base_file.cur.hh;
            }
            self.base.base_file.get();
            self.symbols.st_count = self.base.base_file.cur.int();
            self.base.base_file.get();
            x = self.base.base_file.cur.int();
            if x < MAX_GIVEN_INTERNAL || x > MAX_INTERNAL {
                break 'l6666;
            } else {
                self.internals.int_ptr = x;
            };
            for i5 in 1..=self.internals.int_ptr {
                k = i5;
                self.base.base_file.get();
                self.internals.internal[(k - 1) as usize] = Scaled(
                    self.base.base_file.cur.int(),
                );
                self.base.base_file.get();
                x = self.base.base_file.cur.int();
                if x < 0 || x > self.strings.str_ptr {
                    break 'l6666;
                } else {
                    self.internals.int_name[(k - 1) as usize] = x as u16;
                };
            }
            self.base.base_file.get();
            x = self.base.base_file.cur.int();
            if x < 0 || x > 2357 {
                break 'l6666;
            } else {
                self.commands.start_sym = Pointer(x);
            };
            self.base.base_file.get();
            x = self.base.base_file.cur.int();
            if x < BATCH_MODE.0 || x > ERROR_STOP_MODE.0 {
                break 'l6666;
            } else {
                self.errors.interaction = Interaction(x);
            };
            self.base.base_file.get();
            x = self.base.base_file.cur.int();
            if x < 0 || x > self.strings.str_ptr {
                break 'l6666;
            } else {
                self.base.base_ident = x;
            };
            self.base.base_file.get();
            x = self.base.base_file.cur.int();
            if x < 1 || x > 2369 {
                break 'l6666;
            } else {
                self.macros.bg_loc = Pointer(x);
            };
            self.base.base_file.get();
            x = self.base.base_file.cur.int();
            if x < 1 || x > 2369 {
                break 'l6666;
            } else {
                self.macros.eg_loc = Pointer(x);
            };
            self.base.base_file.get();
            self.equations.serial_no = self.base.base_file.cur.int();
            self.base.base_file.get();
            x = self.base.base_file.cur.int();
            if x != 69069 || self.base.base_file.eof() {
                break 'l6666;
            }
            ret = true;
            return ret;
        };
        self.input.term_out.write_text(b"(Fatal base file error; I'm stymied)");
        self.input.term_out.write_ln();
        ret = false;
        ret
    }
}
