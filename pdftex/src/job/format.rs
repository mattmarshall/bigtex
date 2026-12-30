//! Format files.
//!
//! Methods of [`Tex`]:
//!
//! - [`store_fmt_file`](crate::Tex::store_fmt_file)
//! - [`load_fmt_file`](crate::Tex::load_fmt_file): Corresponding to the procedure that dumps a format file, we have a function that reads one in.
//!
//! # Dumping and undumping the tables
//!
//! Part 50 of the book, §1484 to §1516.
//!
//! ## §1484
//!
//! After `INITEX` has seen a collection of fonts and macros, it
//! can write all the necessary information on an auxiliary file so
//! that production versions of TeX are able to initialize their
//! memory at high speed. The present section of the program takes
//! care of such output and input. We shall consider simultaneously
//! the processes of storing and restoring,
//! so that the inverse relation between them is clear.
//!
//! The global variable [`format_ident`] is a string that is printed right
//! after the `banner` line when TeX is ready to start. For `INITEX` this
//! string says simply ‘`(INITEX)`’; for other versions of TeX it says,
//! for example, ‘`(preloaded format=plain 1982.11.19)`’, showing the year,
//! month, and day that the format file was created. We have `format_ident=0`
//! before TeX’s tables are loaded.
//!
//! ## §1489
//!
//! The user is not allowed to dump a format file unless `save_ptr=0`.
//! This condition implies that `cur_level=level_one`, hence
//! the [`xeq_level`] array is constant and it need not be dumped.
//!
//! ## §1490
//!
//! Format files consist of `memory_word` items, and we use the following
//! macros to dump words of different types:
//!
//! ## §1491
//!
//! The inverse macros are slightly more complicated, since we need to check
//! the range of the values we are reading in. We say ‘`undump(a)(b)(x)`’ to
//! read an integer value `x` that is supposed to be in the range `a<=x<=b`.
//! System error messages should be suppressed when undumping.
//!
//! ## §1492
//!
//! The next few sections of the program should make it clear how we use the
//! dump/undump macros.
//!
//! ## §1493
//!
//! Sections of a `WEB` program that are “commented out” still contribute
//! strings to the string pool; therefore `INITEX` and TeX will have
//! the same strings. (And it is, of course, a good thing that they do.)
//!
//! ## §1496
//!
//! By sorting the list of available spaces in the variable-size portion of
//! [`mem`], we are usually able to get by without having to dump very much
//! of the dynamic memory.
//!
//! We recompute [`var_used`] and [`dyn_used`], so that `INITEX` dumps valid
//! information even when it has not been gathering statistics.
//!
//! ## §1500
//!
//! The table of equivalents usually contains repeated information, so we dump it
//! in compressed form: The sequence of `n+2` values `(n,x_1,…,x_n,m)` in the
//! format file represents `n+m` consecutive entries of [`eqtb`], with `m` extra
//! copies of `x_n`, namely `(x_1,…,x_n,x_n,…,x_n)`.
//!
//! ## §1503
//!
//! A different scheme is used to compress the hash table, since its lower
//! region is usually sparse. When `text(p)<>0` for `p<=hash_used`, we output
//! two words, `p` and `hash[p]`. The hash table is, of course, densely packed
//! for `p>=hash_used`, so the remaining entries are output in a block.
//!
//! ## §1510
//!
//! Only “nonempty” parts of [`op_start`] need to be restored.
//!
//! ## §1511
//!
//! Store some of the pdftex data structures in the format. The idea here is
//! to ensure that any data structures referenced from pdftex-specific whatsit
//! nodes are retained. For the sake of simplicity and speed, all the filled parts
//! of [`pdf_mem`] and [`obj_tab`] are retained, in the present implementation. We also
//! retain three of the linked lists that start from [`head_tab`], so that it is
//! possible to, say, load an image in the `INITEX` run and then reference it in a
//! `VIRTEX` run that uses the dumped format.
//!
//! ## §1512
//!
//! And restoring the pdftex data structures from the format. The
//! two function arguments to `undumpimagemeta` have been restored
//! already in an earlier module.
//!
//! ## §1513
//!
//! We have already printed a lot of statistics, so we set `tracing_stats:=0`
//! to prevent them from appearing again.
//!
//! [`dyn_used`]: field@crate::memory::Memory::dyn_used
//! [`eqtb`]: field@crate::equivalents::Equivalents::eqtb
//! [`format_ident`]: field@crate::job::Job::format_ident
//! [`head_tab`]: field@crate::pdf::objects::PdfObjects::head_tab
//! [`mem`]: field@crate::memory::Memory::mem
//! [`obj_tab`]: field@crate::pdf::objects::PdfObjects::obj_tab
//! [`op_start`]: field@crate::paragraph::patterns::Patterns::op_start
//! [`pdf_mem`]: field@crate::pdf::PdfMemory::pdf_mem
//! [`var_used`]: field@crate::memory::Memory::var_used
//! [`xeq_level`]: field@crate::equivalents::Equivalents::xeq_level

use crate::Tex;
use crate::config::{
    FONT_BASE, FONT_MAX, FONT_MEM_SIZE, HASH_PRIME, HYPH_SIZE, MAX_STRINGS, MEM_BOT, MEM_MIN,
    POOL_SIZE, TRIE_OP_SIZE, TRIE_SIZE,
};
use crate::system::External;
use crate::strings::{PoolPointer, StrNumber};
use crate::arith::Scaled;
use crate::print::{LOG_ONLY, NEW_STRING, TERM_AND_LOG};
use crate::errors::{
    BATCH_MODE, ERROR_STOP_MODE, Exit, FATAL_ERROR_STOP, Interaction, SCROLL_MODE, jump_out,
};
use crate::memory::Pointer;
use crate::memory::word::{FourQuarters, MAX_QUARTERWORD, MIN_QUARTERWORD};
use crate::equivalents::{
    ACTIVE_BASE, EQTB_SIZE, FROZEN_CONTROL_SEQUENCE, HASH_BASE, INT_BASE, PRIM_SIZE,
};
use crate::input::files::w_close;
use crate::input::names::FORMAT_EXTENSION;
use crate::input::scan::{INT_VAL, TOK_VAL};
use crate::fonts::InternalFontNumber;
use crate::paragraph::patterns::TriePointer;
use pascal_rt::{resized, take, zero};

/// # Format files
///
/// See [`job::format`](crate::job::format).
impl Tex {
    /// §1487
    pub fn store_fmt_file(&mut self) -> Result<(), Exit> {
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut l: i32 = 0;
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut x: i32 = 0;
        let mut w: FourQuarters = zero();
        if self.groups.save_ptr != 0 {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
            self.printer.print(1675, &mut self.equivalents, &mut self.strings);
            self.errors.help_ptr = 1;
            self.errors.help_line[0] = StrNumber(1676);
            if self.errors.interaction == ERROR_STOP_MODE {
                self.errors.interaction = SCROLL_MODE;
            }
            if self.files.log_opened {
                self.error()?;
            }
            self.errors.history = FATAL_ERROR_STOP;
            jump_out()?;
        }
        self.printer.selector = NEW_STRING;
        self.printer.print(1691, &mut self.equivalents, &mut self.strings);
        self.printer
            .print(self.files.job_name.0, &mut self.equivalents, &mut self.strings);
        self.printer.print_char(32, &mut self.equivalents, &mut self.strings);
        self.printer
            .print_int(
                self.equivalents.year(),
                &mut self.equivalents,
                &mut self.strings,
            );
        self.printer.print_char(46, &mut self.equivalents, &mut self.strings);
        self.printer
            .print_int(
                self.equivalents.month(),
                &mut self.equivalents,
                &mut self.strings,
            );
        self.printer.print_char(46, &mut self.equivalents, &mut self.strings);
        self.printer
            .print_int(self.equivalents.day(), &mut self.equivalents, &mut self.strings);
        self.printer.print_char(41, &mut self.equivalents, &mut self.strings);
        if self.errors.interaction == BATCH_MODE {
            self.printer.selector = LOG_ONLY;
        } else {
            self.printer.selector = TERM_AND_LOG;
        };
        if self.strings.pool_ptr + 1 > POOL_SIZE {
            return Err(
                Exit::Overflow(StrNumber(259), POOL_SIZE - self.strings.init_pool_ptr.0),
            );
        }
        self.job.format_ident = self.strings.make_string()?;
        self.files.pack_job_name(StrNumber(FORMAT_EXTENSION), &mut self.strings);
        while !{
            let mut t0 = take(&mut self.job.fmt_file);
            let r1 = self.files.w_open_out(&mut t0);
            self.job.fmt_file = t0;
            r1
        } {
            self.prompt_file_name(StrNumber(1692), StrNumber(FORMAT_EXTENSION))?;
        }
        self.printer.print_nl(StrNumber(1693), &mut self.equivalents, &mut self.strings);
        let t4 = {
            let mut t2 = take(&mut self.job.fmt_file);
            let r3 = self.files.w_make_name_string(&mut t2, &mut self.strings);
            self.job.fmt_file = t2;
            r3?
        }
            .0;
        self.printer.slow_print(t4, &mut self.equivalents, &mut self.strings);
        self.strings.str_ptr -= 1;
        self.strings.pool_ptr = self.strings.str_start[self.strings.str_ptr.index()];
        self.printer.print_nl(StrNumber(347), &mut self.equivalents, &mut self.strings);
        self.printer
            .slow_print(
                self.job.format_ident.0,
                &mut self.equivalents,
                &mut self.strings,
            );
        self.job.fmt_file.cur.set_int(245263748);
        self.job.fmt_file.put();
        self.job.fmt_file.cur.set_int(self.etex.etex_mode);
        self.job.fmt_file.put();
        for i5 in 0..=0 {
            j = i5;
            self.equivalents.set_etex_state(j, 0);
        }
        while self.etex.pseudo_files != 0 {
            self.etex.pseudo_close(&mut self.memory);
        }
        self.job.fmt_file.cur.set_int(MEM_BOT);
        self.job.fmt_file.put();
        self.job.fmt_file.cur.set_int(4999999);
        self.job.fmt_file.put();
        self.job.fmt_file.cur.set_int(EQTB_SIZE);
        self.job.fmt_file.put();
        self.job.fmt_file.cur.set_int(HASH_PRIME);
        self.job.fmt_file.put();
        self.job.fmt_file.cur.set_int(HYPH_SIZE);
        self.job.fmt_file.put();
        self.job.fmt_file.cur.set_int(self.strings.pool_ptr.0);
        self.job.fmt_file.put();
        self.job.fmt_file.cur.set_int(self.strings.str_ptr.0);
        self.job.fmt_file.put();
        for i6 in 0..=self.strings.str_ptr.0 {
            k = i6;
            self.job.fmt_file.cur.set_int(self.strings.str_start[k as usize].0);
            self.job.fmt_file.put();
        }
        k = 0;
        while k + 4 < self.strings.pool_ptr.0 {
            w.set_b0(self.strings.str_pool[k as usize] as i32);
            w.set_b1(self.strings.str_pool[(k + 1) as usize] as i32);
            w.set_b2(self.strings.str_pool[(k + 2) as usize] as i32);
            w.set_b3(self.strings.str_pool[(k + 3) as usize] as i32);
            self.job.fmt_file.cur.set_qqqq(w);
            self.job.fmt_file.put();
            k += 4;
        }
        k = (self.strings.pool_ptr - 4).0;
        w.set_b0(self.strings.str_pool[k as usize] as i32);
        w.set_b1(self.strings.str_pool[(k + 1) as usize] as i32);
        w.set_b2(self.strings.str_pool[(k + 2) as usize] as i32);
        w.set_b3(self.strings.str_pool[(k + 3) as usize] as i32);
        self.job.fmt_file.cur.set_qqqq(w);
        self.job.fmt_file.put();
        self.printer.print_ln();
        self.printer
            .print_int(self.strings.str_ptr.0, &mut self.equivalents, &mut self.strings);
        self.printer.print(1677, &mut self.equivalents, &mut self.strings);
        self.printer
            .print_int(
                self.strings.pool_ptr.0,
                &mut self.equivalents,
                &mut self.strings,
            );
        self.sort_avail()?;
        self.memory.var_used = 0;
        self.job.fmt_file.cur.set_int(self.memory.lo_mem_max.0);
        self.job.fmt_file.put();
        self.job.fmt_file.cur.set_int(self.memory.rover.0);
        self.job.fmt_file.put();
        if self.etex.etex_ex() {
            for i7 in INT_VAL.0..=TOK_VAL.0 {
                k = i7;
                self.job.fmt_file.cur.set_int(self.etex.sa_root[k as usize].0);
                self.job.fmt_file.put();
            }
        }
        p = Pointer(MEM_BOT);
        q = self.memory.rover;
        x = 0;
        loop {
            for i8 in p.0..=(q + 1).0 {
                k = i8;
                self.job.fmt_file.cur = self.memory.mem[k as usize];
                self.job.fmt_file.put();
            }
            x = x + q + 2 - p;
            self.memory.var_used = self.memory.var_used + q - p;
            p = q + self.memory.info(q);
            q = self.memory.rlink(q);
            if q == self.memory.rover {
                break;
            }
        };
        self.memory.var_used = self.memory.var_used + self.memory.lo_mem_max - p;
        self.memory.dyn_used = self.memory.mem_end + 1 - self.memory.hi_mem_min;
        for i9 in p.0..=self.memory.lo_mem_max.0 {
            k = i9;
            self.job.fmt_file.cur = self.memory.mem[k as usize];
            self.job.fmt_file.put();
        }
        x = x + self.memory.lo_mem_max + 1 - p;
        self.job.fmt_file.cur.set_int(self.memory.hi_mem_min.0);
        self.job.fmt_file.put();
        self.job.fmt_file.cur.set_int(self.memory.avail.0);
        self.job.fmt_file.put();
        for i10 in self.memory.hi_mem_min.0..=self.memory.mem_end.0 {
            k = i10;
            self.job.fmt_file.cur = self.memory.mem[k as usize];
            self.job.fmt_file.put();
        }
        x = x + self.memory.mem_end + 1 - self.memory.hi_mem_min;
        p = self.memory.avail;
        while p != 0 {
            self.memory.dyn_used -= 1;
            p = self.memory.link(p);
        }
        self.job.fmt_file.cur.set_int(self.memory.var_used);
        self.job.fmt_file.put();
        self.job.fmt_file.cur.set_int(self.memory.dyn_used);
        self.job.fmt_file.put();
        self.printer.print_ln();
        self.printer.print_int(x, &mut self.equivalents, &mut self.strings);
        self.printer.print(1678, &mut self.equivalents, &mut self.strings);
        self.printer
            .print_int(self.memory.var_used, &mut self.equivalents, &mut self.strings);
        self.printer.print_char(38, &mut self.equivalents, &mut self.strings);
        self.printer
            .print_int(self.memory.dyn_used, &mut self.equivalents, &mut self.strings);
        k = ACTIVE_BASE;
        loop {
            'l31: {
                'l41: {
                    j = k;
                    while j < 629017 {
                        if self.equivalents.equiv(j) == self.equivalents.equiv(j + 1)
                            && self.equivalents.eq_type(j)
                                == self.equivalents.eq_type(j + 1)
                            && self.equivalents.eq_level(j)
                                == self.equivalents.eq_level(j + 1)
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
                while j < 629017 {
                    if self.equivalents.equiv(j) != self.equivalents.equiv(j + 1)
                        || self.equivalents.eq_type(j) != self.equivalents.eq_type(j + 1)
                        || self.equivalents.eq_level(j)
                            != self.equivalents.eq_level(j + 1)
                    {
                        break 'l31;
                    }
                    j += 1;
                }
            };
            self.job.fmt_file.cur.set_int(l - k);
            self.job.fmt_file.put();
            while k < l {
                self.job.fmt_file.cur = self.equivalents.eqtb[(k - 1) as usize];
                self.job.fmt_file.put();
                k += 1;
            }
            k = j + 1;
            self.job.fmt_file.cur.set_int(k - l);
            self.job.fmt_file.put();
            if k == INT_BASE {
                break;
            }
        };
        loop {
            'l32: {
                'l42: {
                    j = k;
                    while j < EQTB_SIZE {
                        if self.equivalents.eqtb[(j - 1) as usize].int()
                            == self.equivalents.eqtb[(j + 1 - 1) as usize].int()
                        {
                            break 'l42;
                        }
                        j += 1;
                    }
                    l = 629923;
                    break 'l32;
                };
                j += 1;
                l = j;
                while j < EQTB_SIZE {
                    if self.equivalents.eqtb[(j - 1) as usize].int()
                        != self.equivalents.eqtb[(j + 1 - 1) as usize].int()
                    {
                        break 'l32;
                    }
                    j += 1;
                }
            };
            self.job.fmt_file.cur.set_int(l - k);
            self.job.fmt_file.put();
            while k < l {
                self.job.fmt_file.cur = self.equivalents.eqtb[(k - 1) as usize];
                self.job.fmt_file.put();
                k += 1;
            }
            k = j + 1;
            self.job.fmt_file.cur.set_int(k - l);
            self.job.fmt_file.put();
            if k > EQTB_SIZE {
                break;
            }
        };
        self.job.fmt_file.cur.set_int(self.input.par_loc.0);
        self.job.fmt_file.put();
        self.job.fmt_file.cur.set_int(self.printer.write_loc.0);
        self.job.fmt_file.put();
        for i11 in 0..=PRIM_SIZE {
            p = Pointer(i11);
            self.job.fmt_file.cur.set_hh(self.equivalents.prim[p.index()]);
            self.job.fmt_file.put();
        }
        self.job.fmt_file.cur.set_int(self.equivalents.hash_used.0);
        self.job.fmt_file.put();
        self.equivalents.cs_count = 615513 - self.equivalents.hash_used.0;
        for i12 in HASH_BASE..=self.equivalents.hash_used.0 {
            p = Pointer(i12);
            if self.equivalents.text(p) != 0 {
                self.job.fmt_file.cur.set_int(p.0);
                self.job.fmt_file.put();
                self.job
                    .fmt_file
                    .cur
                    .set_hh(self.equivalents.hash[(p.0 - 514) as usize]);
                self.job.fmt_file.put();
                self.equivalents.cs_count += 1;
            }
        }
        for i13 in (self.equivalents.hash_used + 1).0..=626626 {
            p = Pointer(i13);
            self.job.fmt_file.cur.set_hh(self.equivalents.hash[(p.0 - 514) as usize]);
            self.job.fmt_file.put();
        }
        self.job.fmt_file.cur.set_int(self.equivalents.cs_count);
        self.job.fmt_file.put();
        self.printer.print_ln();
        self.printer
            .print_int(
                self.equivalents.cs_count,
                &mut self.equivalents,
                &mut self.strings,
            );
        self.printer.print(1679, &mut self.equivalents, &mut self.strings);
        self.job.fmt_file.cur.set_int(self.fonts.fmem_ptr);
        self.job.fmt_file.put();
        for i14 in 0..=self.fonts.fmem_ptr - 1 {
            k = i14;
            self.job.fmt_file.cur = self.fonts.font_info[k as usize];
            self.job.fmt_file.put();
        }
        self.job.fmt_file.cur.set_int(self.fonts.font_ptr.0);
        self.job.fmt_file.put();
        for i15 in FONT_BASE..=self.fonts.font_ptr.0 {
            k = i15;
            self.job.fmt_file.cur.set_qqqq(self.fonts.font_check[k as usize]);
            self.job.fmt_file.put();
            self.job.fmt_file.cur.set_int(self.fonts.font_size[k as usize].0);
            self.job.fmt_file.put();
            self.job.fmt_file.cur.set_int(self.fonts.font_dsize[k as usize].0);
            self.job.fmt_file.put();
            self.job.fmt_file.cur.set_int(self.fonts.font_params[k as usize]);
            self.job.fmt_file.put();
            self.job.fmt_file.cur.set_int(self.fonts.hyphen_char[k as usize]);
            self.job.fmt_file.put();
            self.job.fmt_file.cur.set_int(self.fonts.skew_char[k as usize]);
            self.job.fmt_file.put();
            self.job.fmt_file.cur.set_int(self.fonts.font_name[k as usize].0);
            self.job.fmt_file.put();
            self.job.fmt_file.cur.set_int(self.fonts.font_area[k as usize].0);
            self.job.fmt_file.put();
            self.job.fmt_file.cur.set_int(self.fonts.font_bc[k as usize] as i32);
            self.job.fmt_file.put();
            self.job.fmt_file.cur.set_int(self.fonts.font_ec[k as usize] as i32);
            self.job.fmt_file.put();
            self.job.fmt_file.cur.set_int(self.fonts.char_base[k as usize]);
            self.job.fmt_file.put();
            self.job.fmt_file.cur.set_int(self.fonts.width_base[k as usize]);
            self.job.fmt_file.put();
            self.job.fmt_file.cur.set_int(self.fonts.height_base[k as usize]);
            self.job.fmt_file.put();
            self.job.fmt_file.cur.set_int(self.fonts.depth_base[k as usize]);
            self.job.fmt_file.put();
            self.job.fmt_file.cur.set_int(self.fonts.italic_base[k as usize]);
            self.job.fmt_file.put();
            self.job.fmt_file.cur.set_int(self.fonts.lig_kern_base[k as usize]);
            self.job.fmt_file.put();
            self.job.fmt_file.cur.set_int(self.fonts.kern_base[k as usize]);
            self.job.fmt_file.put();
            self.job.fmt_file.cur.set_int(self.fonts.exten_base[k as usize]);
            self.job.fmt_file.put();
            self.job.fmt_file.cur.set_int(self.fonts.param_base[k as usize]);
            self.job.fmt_file.put();
            self.job.fmt_file.cur.set_int(self.fonts.font_glue[k as usize].0);
            self.job.fmt_file.put();
            self.job.fmt_file.cur.set_int(self.fonts.bchar_label[k as usize]);
            self.job.fmt_file.put();
            self.job.fmt_file.cur.set_int(self.fonts.font_bchar[k as usize] as i32);
            self.job.fmt_file.put();
            self.job
                .fmt_file
                .cur
                .set_int(self.fonts.font_false_bchar[k as usize] as i32);
            self.job.fmt_file.put();
            self.printer
                .print_nl(StrNumber(1682), &mut self.equivalents, &mut self.strings);
            self.printer
                .print_esc(
                    self.equivalents.font_id_text(InternalFontNumber(k)),
                    &mut self.equivalents,
                    &mut self.strings,
                );
            self.printer.print_char(61, &mut self.equivalents, &mut self.strings);
            self.equivalents
                .print_file_name(
                    self.fonts.font_name[k as usize].0,
                    self.fonts.font_area[k as usize].0,
                    347,
                    &mut self.printer,
                    &mut self.strings,
                );
            if self.fonts.font_size[k as usize] != self.fonts.font_dsize[k as usize] {
                self.printer.print(884, &mut self.equivalents, &mut self.strings);
                self.equivalents
                    .print_scaled(
                        self.fonts.font_size[k as usize],
                        &mut self.printer,
                        &mut self.strings,
                    );
                self.printer.print(314, &mut self.equivalents, &mut self.strings);
            }
        }
        self.printer.print_ln();
        self.printer
            .print_int(
                self.fonts.fmem_ptr - 7,
                &mut self.equivalents,
                &mut self.strings,
            );
        self.printer.print(1680, &mut self.equivalents, &mut self.strings);
        self.printer
            .print_int(self.fonts.font_ptr.0, &mut self.equivalents, &mut self.strings);
        self.printer.print(1681, &mut self.equivalents, &mut self.strings);
        if self.fonts.font_ptr != 1 {
            self.printer.print_char(115, &mut self.equivalents, &mut self.strings);
        }
        self.job.fmt_file.cur.set_int(self.patterns.hyph_count);
        self.job.fmt_file.put();
        for i16 in 0..=HYPH_SIZE {
            k = i16;
            if self.patterns.hyph_word[k as usize] != 0 {
                self.job.fmt_file.cur.set_int(k);
                self.job.fmt_file.put();
                self.job.fmt_file.cur.set_int(self.patterns.hyph_word[k as usize].0);
                self.job.fmt_file.put();
                self.job.fmt_file.cur.set_int(self.patterns.hyph_list[k as usize].0);
                self.job.fmt_file.put();
            }
        }
        self.printer.print_ln();
        self.printer
            .print_int(
                self.patterns.hyph_count,
                &mut self.equivalents,
                &mut self.strings,
            );
        self.printer.print(1683, &mut self.equivalents, &mut self.strings);
        if self.patterns.hyph_count != 1 {
            self.printer.print_char(115, &mut self.equivalents, &mut self.strings);
        }
        if self.patterns.trie_not_ready {
            self.patterns.init_trie(&mut self.etex)?;
        }
        self.job.fmt_file.cur.set_int(self.patterns.trie_max.0);
        self.job.fmt_file.put();
        self.job.fmt_file.cur.set_int(self.etex.hyph_start.0);
        self.job.fmt_file.put();
        for i17 in 0..=self.patterns.trie_max.0 {
            k = i17;
            self.job.fmt_file.cur.set_hh(self.patterns.trie[k as usize]);
            self.job.fmt_file.put();
        }
        self.job.fmt_file.cur.set_int(self.patterns.trie_op_ptr);
        self.job.fmt_file.put();
        for i18 in 1..=self.patterns.trie_op_ptr {
            k = i18;
            self.job
                .fmt_file
                .cur
                .set_int(self.patterns.hyf_distance[(k - 1) as usize] as i32);
            self.job.fmt_file.put();
            self.job
                .fmt_file
                .cur
                .set_int(self.patterns.hyf_num[(k - 1) as usize] as i32);
            self.job.fmt_file.put();
            self.job
                .fmt_file
                .cur
                .set_int(self.patterns.hyf_next[(k - 1) as usize] as i32);
            self.job.fmt_file.put();
        }
        self.printer.print_nl(StrNumber(1684), &mut self.equivalents, &mut self.strings);
        self.printer
            .print_int(
                self.patterns.trie_max.0,
                &mut self.equivalents,
                &mut self.strings,
            );
        self.printer.print(1685, &mut self.equivalents, &mut self.strings);
        self.printer
            .print_int(
                self.patterns.trie_op_ptr,
                &mut self.equivalents,
                &mut self.strings,
            );
        self.printer.print(1686, &mut self.equivalents, &mut self.strings);
        if self.patterns.trie_op_ptr != 1 {
            self.printer.print_char(115, &mut self.equivalents, &mut self.strings);
        }
        self.printer.print(1687, &mut self.equivalents, &mut self.strings);
        self.printer.print_int(TRIE_OP_SIZE, &mut self.equivalents, &mut self.strings);
        for i19 in (0..=255).rev() {
            k = i19;
            if self.patterns.trie_used[k as usize] as i32 > MIN_QUARTERWORD {
                self.printer
                    .print_nl(StrNumber(947), &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_int(
                        self.patterns.trie_used[k as usize] as i32,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
                self.printer.print(1688, &mut self.equivalents, &mut self.strings);
                self.printer.print_int(k, &mut self.equivalents, &mut self.strings);
                self.job.fmt_file.cur.set_int(k);
                self.job.fmt_file.put();
                self.job
                    .fmt_file
                    .cur
                    .set_int(self.patterns.trie_used[k as usize] as i32);
                self.job.fmt_file.put();
            }
        }
        self.dumpimagemeta();
        self.job.fmt_file.cur.set_int(self.pdf_memory.pdf_mem_size);
        self.job.fmt_file.put();
        self.job.fmt_file.cur.set_int(self.pdf_memory.pdf_mem_ptr);
        self.job.fmt_file.put();
        for i20 in 1..=self.pdf_memory.pdf_mem_ptr - 1 {
            k = i20;
            self.job.fmt_file.cur.set_int(self.pdf_memory.pdf_mem[k as usize]);
            self.job.fmt_file.put();
        }
        self.printer.print_ln();
        self.printer
            .print_int(
                self.pdf_memory.pdf_mem_ptr - 1,
                &mut self.equivalents,
                &mut self.strings,
            );
        self.printer.print(1689, &mut self.equivalents, &mut self.strings);
        self.job.fmt_file.cur.set_int(self.pdf_objects.obj_tab_size);
        self.job.fmt_file.put();
        self.job.fmt_file.cur.set_int(self.pdf_objects.obj_ptr);
        self.job.fmt_file.put();
        self.job.fmt_file.cur.set_int(self.pdf_objects.sys_obj_ptr);
        self.job.fmt_file.put();
        for i21 in 1..=self.pdf_objects.sys_obj_ptr {
            k = i21;
            self.job.fmt_file.cur.set_int(self.pdf_objects.obj_tab[k as usize].int0);
            self.job.fmt_file.put();
            self.job.fmt_file.cur.set_int(self.pdf_objects.obj_tab[k as usize].int1);
            self.job.fmt_file.put();
            self.job.fmt_file.cur.set_int(self.pdf_objects.obj_tab[k as usize].int3);
            self.job.fmt_file.put();
            self.job.fmt_file.cur.set_int(self.pdf_objects.obj_tab[k as usize].int4);
            self.job.fmt_file.put();
        }
        self.printer.print_ln();
        self.printer
            .print_int(
                self.pdf_objects.sys_obj_ptr,
                &mut self.equivalents,
                &mut self.strings,
            );
        self.printer.print(1690, &mut self.equivalents, &mut self.strings);
        self.job.fmt_file.cur.set_int(self.extensions.pdf_obj_count);
        self.job.fmt_file.put();
        self.job.fmt_file.cur.set_int(self.extensions.pdf_xform_count);
        self.job.fmt_file.put();
        self.job.fmt_file.cur.set_int(self.extensions.pdf_ximage_count);
        self.job.fmt_file.put();
        self.job.fmt_file.cur.set_int(self.pdf_objects.head_tab[6]);
        self.job.fmt_file.put();
        self.job.fmt_file.cur.set_int(self.pdf_objects.head_tab[7]);
        self.job.fmt_file.put();
        self.job.fmt_file.cur.set_int(self.pdf_objects.head_tab[8]);
        self.job.fmt_file.put();
        self.job.fmt_file.cur.set_int(self.extensions.pdf_last_obj);
        self.job.fmt_file.put();
        self.job.fmt_file.cur.set_int(self.extensions.pdf_last_xform);
        self.job.fmt_file.put();
        self.job.fmt_file.cur.set_int(self.extensions.pdf_last_ximage);
        self.job.fmt_file.put();
        self.dumptounicode();
        self.job.fmt_file.cur.set_int(self.errors.interaction.0);
        self.job.fmt_file.put();
        self.job.fmt_file.cur.set_int(self.job.format_ident.0);
        self.job.fmt_file.put();
        self.job.fmt_file.cur.set_int(69069);
        self.job.fmt_file.put();
        self.equivalents.set_tracing_stats(0);
        let mut t22 = take(&mut self.job.fmt_file);
        let r23 = w_close(&mut t22);
        self.job.fmt_file = t22;
        r23;
        Ok(())
    }

    /// Corresponding to the procedure that dumps a format file, we have a function
    /// that reads one in. The function returns `false` if the dumped format is
    /// incompatible with the present TeX table sizes, etc.
    ///
    /// §1488
    pub fn load_fmt_file(&mut self) -> bool {
        let mut ret: bool = false;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut x: i32 = 0;
        let mut w: FourQuarters = zero();
        'l6666: {
            x = self.job.fmt_file.cur.int();
            if x != 245263748 {
                break 'l6666;
            }
            self.job.fmt_file.get();
            x = self.job.fmt_file.cur.int();
            if x < 0 || x > 1 {
                break 'l6666;
            } else {
                self.etex.etex_mode = x;
            };
            if self.etex.etex_ex() {
                self.etex.max_reg_num = 32767;
                self.etex.max_reg_help_line = StrNumber(2046);
            } else {
                self.etex.max_reg_num = 255;
                self.etex.max_reg_help_line = StrNumber(778);
            };
            self.job.fmt_file.get();
            x = self.job.fmt_file.cur.int();
            if x != MEM_BOT {
                break 'l6666;
            }
            self.job.fmt_file.get();
            x = self.job.fmt_file.cur.int();
            if x != 4999999 {
                break 'l6666;
            }
            self.job.fmt_file.get();
            x = self.job.fmt_file.cur.int();
            if x != EQTB_SIZE {
                break 'l6666;
            }
            self.job.fmt_file.get();
            x = self.job.fmt_file.cur.int();
            if x != HASH_PRIME {
                break 'l6666;
            }
            self.job.fmt_file.get();
            x = self.job.fmt_file.cur.int();
            if x != HYPH_SIZE {
                break 'l6666;
            }
            self.job.fmt_file.get();
            x = self.job.fmt_file.cur.int();
            if x < 0 {
                break 'l6666;
            }
            if x > POOL_SIZE {
                self.printer.term_out.write_text(b"---! Must increase the ");
                self.printer.term_out.write_text(b"string pool size");
                self.printer.term_out.write_ln();
                break 'l6666;
            } else {
                self.strings.pool_ptr = PoolPointer(x);
            };
            self.job.fmt_file.get();
            x = self.job.fmt_file.cur.int();
            if x < 0 {
                break 'l6666;
            }
            if x > MAX_STRINGS {
                self.printer.term_out.write_text(b"---! Must increase the ");
                self.printer.term_out.write_text(b"max strings");
                self.printer.term_out.write_ln();
                break 'l6666;
            } else {
                self.strings.str_ptr = StrNumber(x);
            };
            for i0 in 0..=self.strings.str_ptr.0 {
                k = i0;
                self.job.fmt_file.get();
                x = self.job.fmt_file.cur.int();
                if x < 0 || x > self.strings.pool_ptr.0 {
                    break 'l6666;
                } else {
                    self.strings.str_start[k as usize] = PoolPointer(x);
                };
            }
            k = 0;
            while k + 4 < self.strings.pool_ptr.0 {
                self.job.fmt_file.get();
                w = self.job.fmt_file.cur.qqqq();
                self.strings.str_pool[k as usize] = w.b0() as u8;
                self.strings.str_pool[(k + 1) as usize] = w.b1() as u8;
                self.strings.str_pool[(k + 2) as usize] = w.b2() as u8;
                self.strings.str_pool[(k + 3) as usize] = w.b3() as u8;
                k += 4;
            }
            k = (self.strings.pool_ptr - 4).0;
            self.job.fmt_file.get();
            w = self.job.fmt_file.cur.qqqq();
            self.strings.str_pool[k as usize] = w.b0() as u8;
            self.strings.str_pool[(k + 1) as usize] = w.b1() as u8;
            self.strings.str_pool[(k + 2) as usize] = w.b2() as u8;
            self.strings.str_pool[(k + 3) as usize] = w.b3() as u8;
            self.strings.init_str_ptr = self.strings.str_ptr;
            self.strings.init_pool_ptr = self.strings.pool_ptr;
            self.job.fmt_file.get();
            x = self.job.fmt_file.cur.int();
            if x < 1019 || x > 4999984 {
                break 'l6666;
            } else {
                self.memory.lo_mem_max = Pointer(x);
            };
            self.job.fmt_file.get();
            x = self.job.fmt_file.cur.int();
            if x < 20 || x > self.memory.lo_mem_max.0 {
                break 'l6666;
            } else {
                self.memory.rover = Pointer(x);
            };
            if self.etex.etex_ex() {
                for i1 in INT_VAL.0..=TOK_VAL.0 {
                    k = i1;
                    self.job.fmt_file.get();
                    x = self.job.fmt_file.cur.int();
                    if x < 0 || x > self.memory.lo_mem_max.0 {
                        break 'l6666;
                    } else {
                        self.etex.sa_root[k as usize] = Pointer(x);
                    };
                }
            }
            p = Pointer(MEM_BOT);
            q = self.memory.rover;
            loop {
                for i2 in p.0..=(q + 1).0 {
                    k = i2;
                    self.job.fmt_file.get();
                    self.memory.mem[k as usize] = self.job.fmt_file.cur;
                }
                p = q + self.memory.info(q);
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
            for i3 in p.0..=self.memory.lo_mem_max.0 {
                k = i3;
                self.job.fmt_file.get();
                self.memory.mem[k as usize] = self.job.fmt_file.cur;
            }
            if MEM_MIN < -2 {
                p = self.memory.llink(self.memory.rover);
                q = Pointer(MEM_MIN + 1);
                self.memory.set_link(Pointer(MEM_MIN), Pointer(0));
                self.memory.set_info(Pointer(MEM_MIN), 0);
                self.memory.set_rlink(p, q);
                self.memory.set_llink(self.memory.rover, q);
                self.memory.set_rlink(q, self.memory.rover);
                self.memory.set_llink(q, p);
                self.memory.set_link(q, Pointer(268435455));
                self.memory.set_info(q, MEM_BOT - q.0);
            }
            self.job.fmt_file.get();
            x = self.job.fmt_file.cur.int();
            if x < (self.memory.lo_mem_max + 1).0 || x > 4999985 {
                break 'l6666;
            } else {
                self.memory.hi_mem_min = Pointer(x);
            };
            self.job.fmt_file.get();
            x = self.job.fmt_file.cur.int();
            if x < 0 || x > 4999999 {
                break 'l6666;
            } else {
                self.memory.avail = Pointer(x);
            };
            self.memory.mem_end = Pointer(4999999);
            for i4 in self.memory.hi_mem_min.0..=self.memory.mem_end.0 {
                k = i4;
                self.job.fmt_file.get();
                self.memory.mem[k as usize] = self.job.fmt_file.cur;
            }
            self.job.fmt_file.get();
            self.memory.var_used = self.job.fmt_file.cur.int();
            self.job.fmt_file.get();
            self.memory.dyn_used = self.job.fmt_file.cur.int();
            k = ACTIVE_BASE;
            loop {
                self.job.fmt_file.get();
                x = self.job.fmt_file.cur.int();
                if x < 1 || k + x > 629923 {
                    break 'l6666;
                }
                for i5 in k..=k + x - 1 {
                    j = i5;
                    self.job.fmt_file.get();
                    self.equivalents.eqtb[(j - 1) as usize] = self.job.fmt_file.cur;
                }
                k += x;
                self.job.fmt_file.get();
                x = self.job.fmt_file.cur.int();
                if x < 0 || k + x > 629923 {
                    break 'l6666;
                }
                for i6 in k..=k + x - 1 {
                    j = i6;
                    self.equivalents.eqtb[(j - 1) as usize] = self
                        .equivalents
                        .eqtb[(k - 1 - 1) as usize];
                }
                k += x;
                if k > EQTB_SIZE {
                    break;
                }
            };
            self.job.fmt_file.get();
            x = self.job.fmt_file.cur.int();
            if x < HASH_BASE || x > FROZEN_CONTROL_SEQUENCE {
                break 'l6666;
            } else {
                self.input.par_loc = Pointer(x);
            };
            self.input.par_token = (4095 + self.input.par_loc).0;
            self.job.fmt_file.get();
            x = self.job.fmt_file.cur.int();
            if x < HASH_BASE || x > FROZEN_CONTROL_SEQUENCE {
                break 'l6666;
            } else {
                self.printer.write_loc = Pointer(x);
            };
            for i7 in 0..=PRIM_SIZE {
                p = Pointer(i7);
                self.job.fmt_file.get();
                self.equivalents.prim[p.index()] = self.job.fmt_file.cur.hh();
            }
            self.job.fmt_file.get();
            x = self.job.fmt_file.cur.int();
            if x < HASH_BASE || x > FROZEN_CONTROL_SEQUENCE {
                break 'l6666;
            } else {
                self.equivalents.hash_used = Pointer(x);
            };
            p = Pointer(513);
            loop {
                self.job.fmt_file.get();
                x = self.job.fmt_file.cur.int();
                if x < (p + 1).0 || x > self.equivalents.hash_used.0 {
                    break 'l6666;
                } else {
                    p = Pointer(x);
                };
                self.job.fmt_file.get();
                self.equivalents.hash[(p.0 - 514) as usize] = self.job.fmt_file.cur.hh();
                if p == self.equivalents.hash_used {
                    break;
                }
            };
            for i8 in (self.equivalents.hash_used + 1).0..=626626 {
                p = Pointer(i8);
                self.job.fmt_file.get();
                self.equivalents.hash[(p.0 - 514) as usize] = self.job.fmt_file.cur.hh();
            }
            self.job.fmt_file.get();
            self.equivalents.cs_count = self.job.fmt_file.cur.int();
            self.job.fmt_file.get();
            x = self.job.fmt_file.cur.int();
            if x < 7 {
                break 'l6666;
            }
            if x > FONT_MEM_SIZE {
                self.printer.term_out.write_text(b"---! Must increase the ");
                self.printer.term_out.write_text(b"font mem size");
                self.printer.term_out.write_ln();
                break 'l6666;
            } else {
                self.fonts.fmem_ptr = x;
            };
            for i9 in 0..=self.fonts.fmem_ptr - 1 {
                k = i9;
                self.job.fmt_file.get();
                self.fonts.font_info[k as usize] = self.job.fmt_file.cur;
            }
            self.job.fmt_file.get();
            x = self.job.fmt_file.cur.int();
            if x < FONT_BASE {
                break 'l6666;
            }
            if x > FONT_MAX {
                self.printer.term_out.write_text(b"---! Must increase the ");
                self.printer.term_out.write_text(b"font max");
                self.printer.term_out.write_ln();
                break 'l6666;
            } else {
                self.fonts.font_ptr = InternalFontNumber(x);
            };
            for i10 in FONT_BASE..=self.fonts.font_ptr.0 {
                k = i10;
                self.job.fmt_file.get();
                self.fonts.font_check[k as usize] = self.job.fmt_file.cur.qqqq();
                self.job.fmt_file.get();
                self.fonts.font_size[k as usize] = Scaled(self.job.fmt_file.cur.int());
                self.job.fmt_file.get();
                self.fonts.font_dsize[k as usize] = Scaled(self.job.fmt_file.cur.int());
                self.job.fmt_file.get();
                x = self.job.fmt_file.cur.int();
                if x < 0 || x > 268435455 {
                    break 'l6666;
                } else {
                    self.fonts.font_params[k as usize] = x;
                };
                self.job.fmt_file.get();
                self.fonts.hyphen_char[k as usize] = self.job.fmt_file.cur.int();
                self.job.fmt_file.get();
                self.fonts.skew_char[k as usize] = self.job.fmt_file.cur.int();
                self.job.fmt_file.get();
                x = self.job.fmt_file.cur.int();
                if x < 0 || x > self.strings.str_ptr.0 {
                    break 'l6666;
                } else {
                    self.fonts.font_name[k as usize] = StrNumber(x);
                };
                self.job.fmt_file.get();
                x = self.job.fmt_file.cur.int();
                if x < 0 || x > self.strings.str_ptr.0 {
                    break 'l6666;
                } else {
                    self.fonts.font_area[k as usize] = StrNumber(x);
                };
                self.job.fmt_file.get();
                x = self.job.fmt_file.cur.int();
                if x < 0 || x > 255 {
                    break 'l6666;
                } else {
                    self.fonts.font_bc[k as usize] = x as u8;
                };
                self.job.fmt_file.get();
                x = self.job.fmt_file.cur.int();
                if x < 0 || x > 255 {
                    break 'l6666;
                } else {
                    self.fonts.font_ec[k as usize] = x as u8;
                };
                self.job.fmt_file.get();
                self.fonts.char_base[k as usize] = self.job.fmt_file.cur.int();
                self.job.fmt_file.get();
                self.fonts.width_base[k as usize] = self.job.fmt_file.cur.int();
                self.job.fmt_file.get();
                self.fonts.height_base[k as usize] = self.job.fmt_file.cur.int();
                self.job.fmt_file.get();
                self.fonts.depth_base[k as usize] = self.job.fmt_file.cur.int();
                self.job.fmt_file.get();
                self.fonts.italic_base[k as usize] = self.job.fmt_file.cur.int();
                self.job.fmt_file.get();
                self.fonts.lig_kern_base[k as usize] = self.job.fmt_file.cur.int();
                self.job.fmt_file.get();
                self.fonts.kern_base[k as usize] = self.job.fmt_file.cur.int();
                self.job.fmt_file.get();
                self.fonts.exten_base[k as usize] = self.job.fmt_file.cur.int();
                self.job.fmt_file.get();
                self.fonts.param_base[k as usize] = self.job.fmt_file.cur.int();
                self.job.fmt_file.get();
                x = self.job.fmt_file.cur.int();
                if x < 0 || x > self.memory.lo_mem_max.0 {
                    break 'l6666;
                } else {
                    self.fonts.font_glue[k as usize] = Pointer(x);
                };
                self.job.fmt_file.get();
                x = self.job.fmt_file.cur.int();
                if x < 0 || x > self.fonts.fmem_ptr - 1 {
                    break 'l6666;
                } else {
                    self.fonts.bchar_label[k as usize] = x;
                };
                self.job.fmt_file.get();
                x = self.job.fmt_file.cur.int();
                if x < MIN_QUARTERWORD || x > 256 {
                    break 'l6666;
                } else {
                    self.fonts.font_bchar[k as usize] = x as u16;
                };
                self.job.fmt_file.get();
                x = self.job.fmt_file.cur.int();
                if x < MIN_QUARTERWORD || x > 256 {
                    break 'l6666;
                } else {
                    self.fonts.font_false_bchar[k as usize] = x as u16;
                };
            }
            self.job.fmt_file.get();
            x = self.job.fmt_file.cur.int();
            if x < 0 || x > HYPH_SIZE {
                break 'l6666;
            } else {
                self.patterns.hyph_count = x;
            };
            for i11 in 1..=self.patterns.hyph_count {
                k = i11;
                self.job.fmt_file.get();
                x = self.job.fmt_file.cur.int();
                if x < 0 || x > HYPH_SIZE {
                    break 'l6666;
                } else {
                    j = x;
                };
                self.job.fmt_file.get();
                x = self.job.fmt_file.cur.int();
                if x < 0 || x > self.strings.str_ptr.0 {
                    break 'l6666;
                } else {
                    self.patterns.hyph_word[j as usize] = StrNumber(x);
                };
                self.job.fmt_file.get();
                x = self.job.fmt_file.cur.int();
                if x < 0 || x > 268435455 {
                    break 'l6666;
                } else {
                    self.patterns.hyph_list[j as usize] = Pointer(x);
                };
            }
            self.job.fmt_file.get();
            x = self.job.fmt_file.cur.int();
            if x < 0 {
                break 'l6666;
            }
            if x > TRIE_SIZE {
                self.printer.term_out.write_text(b"---! Must increase the ");
                self.printer.term_out.write_text(b"trie size");
                self.printer.term_out.write_ln();
                break 'l6666;
            } else {
                j = x;
            };
            self.patterns.trie_max = TriePointer(j);
            self.job.fmt_file.get();
            x = self.job.fmt_file.cur.int();
            if x < 0 || x > j {
                break 'l6666;
            } else {
                self.etex.hyph_start = TriePointer(x);
            };
            for i12 in 0..=j {
                k = i12;
                self.job.fmt_file.get();
                self.patterns.trie[k as usize] = self.job.fmt_file.cur.hh();
            }
            self.job.fmt_file.get();
            x = self.job.fmt_file.cur.int();
            if x < 0 {
                break 'l6666;
            }
            if x > TRIE_OP_SIZE {
                self.printer.term_out.write_text(b"---! Must increase the ");
                self.printer.term_out.write_text(b"trie op size");
                self.printer.term_out.write_ln();
                break 'l6666;
            } else {
                j = x;
            };
            self.patterns.trie_op_ptr = j;
            for i13 in 1..=j {
                k = i13;
                self.job.fmt_file.get();
                x = self.job.fmt_file.cur.int();
                if x < 0 || x > 63 {
                    break 'l6666;
                } else {
                    self.patterns.hyf_distance[(k - 1) as usize] = x as u8;
                };
                self.job.fmt_file.get();
                x = self.job.fmt_file.cur.int();
                if x < 0 || x > 63 {
                    break 'l6666;
                } else {
                    self.patterns.hyf_num[(k - 1) as usize] = x as u8;
                };
                self.job.fmt_file.get();
                x = self.job.fmt_file.cur.int();
                if x < MIN_QUARTERWORD || x > MAX_QUARTERWORD {
                    break 'l6666;
                } else {
                    self.patterns.hyf_next[(k - 1) as usize] = x as u16;
                };
            }
            for i14 in 0..=255 {
                k = i14;
                self.patterns.trie_used[k as usize] = MIN_QUARTERWORD as u16;
            }
            k = 256;
            while j > 0 {
                self.job.fmt_file.get();
                x = self.job.fmt_file.cur.int();
                if x < 0 || x > k - 1 {
                    break 'l6666;
                } else {
                    k = x;
                };
                self.job.fmt_file.get();
                x = self.job.fmt_file.cur.int();
                if x < 1 || x > j {
                    break 'l6666;
                } else {
                    x = x;
                };
                self.patterns.trie_used[k as usize] = x as u16;
                j -= x;
                self.patterns.op_start[k as usize] = j as u16;
            }
            self.patterns.trie_not_ready = false;
            self.undumpimagemeta(
                self.equivalents.pdf_major_version(),
                self.equivalents.pdf_minor_version(),
                self.equivalents.pdf_inclusion_errorlevel(),
            );
            self.job.fmt_file.get();
            self.pdf_memory.pdf_mem_size = self.job.fmt_file.cur.int();
            self.pdf_memory.pdf_mem = resized(
                take(&mut self.pdf_memory.pdf_mem),
                (self.pdf_memory.pdf_mem_size + 1) as usize,
            );
            self.job.fmt_file.get();
            self.pdf_memory.pdf_mem_ptr = self.job.fmt_file.cur.int();
            for i15 in 1..=self.pdf_memory.pdf_mem_ptr - 1 {
                k = i15;
                self.job.fmt_file.get();
                self.pdf_memory.pdf_mem[k as usize] = self.job.fmt_file.cur.int();
            }
            self.job.fmt_file.get();
            self.pdf_objects.obj_tab_size = self.job.fmt_file.cur.int();
            self.job.fmt_file.get();
            self.pdf_objects.obj_ptr = self.job.fmt_file.cur.int();
            self.job.fmt_file.get();
            self.pdf_objects.sys_obj_ptr = self.job.fmt_file.cur.int();
            for i16 in 1..=self.pdf_objects.sys_obj_ptr {
                k = i16;
                self.job.fmt_file.get();
                self.pdf_objects.obj_tab[k as usize].int0 = self.job.fmt_file.cur.int();
                self.job.fmt_file.get();
                self.pdf_objects.obj_tab[k as usize].int1 = self.job.fmt_file.cur.int();
                self.pdf_objects.obj_tab[k as usize].int2 = -1;
                self.job.fmt_file.get();
                self.pdf_objects.obj_tab[k as usize].int3 = self.job.fmt_file.cur.int();
                self.job.fmt_file.get();
                self.pdf_objects.obj_tab[k as usize].int4 = self.job.fmt_file.cur.int();
            }
            self.job.fmt_file.get();
            self.extensions.pdf_obj_count = self.job.fmt_file.cur.int();
            self.job.fmt_file.get();
            self.extensions.pdf_xform_count = self.job.fmt_file.cur.int();
            self.job.fmt_file.get();
            self.extensions.pdf_ximage_count = self.job.fmt_file.cur.int();
            self.job.fmt_file.get();
            self.pdf_objects.head_tab[6] = self.job.fmt_file.cur.int();
            self.job.fmt_file.get();
            self.pdf_objects.head_tab[7] = self.job.fmt_file.cur.int();
            self.job.fmt_file.get();
            self.pdf_objects.head_tab[8] = self.job.fmt_file.cur.int();
            self.job.fmt_file.get();
            self.extensions.pdf_last_obj = self.job.fmt_file.cur.int();
            self.job.fmt_file.get();
            self.extensions.pdf_last_xform = self.job.fmt_file.cur.int();
            self.job.fmt_file.get();
            self.extensions.pdf_last_ximage = self.job.fmt_file.cur.int();
            self.undumptounicode();
            self.job.fmt_file.get();
            x = self.job.fmt_file.cur.int();
            if x < BATCH_MODE.0 || x > ERROR_STOP_MODE.0 {
                break 'l6666;
            } else {
                self.errors.interaction = Interaction(x);
            };
            self.job.fmt_file.get();
            x = self.job.fmt_file.cur.int();
            if x < 0 || x > self.strings.str_ptr.0 {
                break 'l6666;
            } else {
                self.job.format_ident = StrNumber(x);
            };
            self.job.fmt_file.get();
            x = self.job.fmt_file.cur.int();
            if x != 69069 || self.job.fmt_file.eof() {
                break 'l6666;
            }
            self.modes.set_prev_depth(self.equivalents.pdf_ignored_dimen());
            ret = true;
            return ret;
        };
        self.printer.term_out.write_text(b"(Fatal format file error; I'm stymied)");
        self.printer.term_out.write_ln();
        ret = false;
        ret
    }
}
