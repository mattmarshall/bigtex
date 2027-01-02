//! The main program.
//!
//! Methods of [`Mf`]:
//!
//! - [`close_files_and_terminate`](crate::Mf::close_files_and_terminate): Here we do whatever is needed to complete METAFONT’s job gracefully on the local operating system.
//! - [`final_cleanup`](crate::Mf::final_cleanup): We get to the `final_cleanup` routine when `end` or `dump` has been scanned.
//! - [`init_prim`](crate::Mf::init_prim): Initialize all the primitives.
//! - [`init_tab`](crate::Mf::init_tab): Initialize other tables.
//! - [`main_program`](crate::Mf::main_program): Now this is really it.
//!
//! # The main program
//!
//! Part 49 of the book, §1202 to §1211.
//!
//! ## §1202
//!
//! This is it: the part of METAFONT that executes all those procedures we have
//! written.
//!
//! Well—almost. We haven’t put the parsing subroutines into the
//! program yet; and we’d better leave space for a few more routines that may
//! have been forgotten.
//!
//! ## §1203
//!
//! We’ve noted that there are two versions of METAFONT84. One, called `INIMF`,
//! has to be run first; it initializes everything from scratch, without
//! reading a base file, and it has the capability of dumping a base file.
//! The other one is called ‘`VIRMF`’; it is a “virgin” program that needs
//! to input a base file in order to get started. `VIRMF` typically has
//! a bit more memory capacity than `INIMF`, because it does not need the
//! space consumed by the dumping/undumping routines and the numerous calls on
//! [`primitive`], etc.
//!
//! The `VIRMF` program cannot read a base file instantaneously, of course;
//! the best implementations therefore allow for production versions of METAFONT that
//! not only avoid the loading routine for Pascal object code, they also have
//! a base file pre-loaded. This is impossible to do if we stick to standard
//! Pascal; but there is a simple way to fool many systems into avoiding the
//! initialization, as follows: (1) We declare a global integer variable
//! called [`ready_already`]. The probability is negligible that this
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
//! `ready_already=314159`, before [`ready_already`] has been
//! assigned a value, we can avoid the lengthy initialization. Dirty tricks
//! rarely pay off so handsomely.
//!
//! On systems that allow such preloading, the standard program called `MF`
//! should be the one that has `plain` base preloaded, since that agrees
//! with *The METAFONTbook*.  Other versions, e.g., `CMMF`,
//! should also be provided for commonly used bases such as `cmbase`.
//!
//! ## §1206
//!
//! We want to finish the `GF` file if and only if it has already been started;
//! this will be true if and only if [`gf_prev_ptr`] is positive.
//! We want to produce a `TFM` file if and only if [`fontmaking`] is positive.
//! The `TFM` widths must be computed if there’s a `GF` file, even if
//! there’s going to be no `TFM` file.
//!
//! We reclaim all of the variable-size memory at this point, so that
//! there is no chance of another memory overflow after the memory capacity
//! has already been exceeded.
//!
//! ## §1208
//!
//! The present section goes directly to the log file instead of using
//! [`print`] commands, because there’s no need for these strings to take
//! up [`str_pool`] memory when a non-**stat** version of METAFONT is being used.
//!
//! ## §1211
//!
//! When we begin the following code, METAFONT’s tables may still contain garbage;
//! the strings might not even be present. Thus we must proceed cautiously to get
//! bootstrapped in.
//!
//! But when we finish this part of the program, METAFONT is ready to call on the
//! [`main_control`] routine to do its work.
//!
//! # System-dependent changes
//!
//! Part 51 of the book, §1214 to §1214.
//!
//! ## §1214
//!
//! This section should be replaced, if necessary, by any special
//! modifications of the program
//! that are necessary to make METAFONT work at a particular installation.
//! It is usually best to design your change file so that all changes to
//! previous sections preserve the section numbering; then everybody’s version
//! will be consistent with the published program. More extensive changes,
//! which introduce new sections, can be inserted here; then only the index
//! itself will get a new section number.
//!
//! # Index
//!
//! Part 52 of the book, §1215.
//!
//! ## §1215
//!
//! Here is where you can find all uses of each identifier in the program,
//! with underlined entries pointing to where the identifier was defined.
//! If the identifier is only one letter long, however, you get to see only
//! the underlined entries. *All references are to section numbers instead of
//! page numbers.*
//!
//! This index also lists error messages and other aspects of the program
//! that you might want to look up some day. For example, the entry
//! for “system dependencies” lists all sections that should receive
//! special attention from people who are installing METAFONT in a new
//! operating environment. A list of various things that can’t happen appears
//! under “this can’t happen”.
//! Approximately 25 sections are listed under “inner loop”; these account
//! for more than 60% of METAFONT’s running time, exclusive of input and output.
//!
//! [`fontmaking`]: crate::symbols::commands::FONTMAKING
//! [`gf_prev_ptr`]: field@crate::output::GfWriter::gf_prev_ptr
//! [`main_control`]: crate::Mf::main_control
//! [`primitive`]: crate::Mf::primitive
//! [`print`]: crate::Mf::print
//! [`ready_already`]: field@crate::job::Job::ready_already
//! [`str_pool`]: field@crate::strings::StringPool::str_pool

use crate::Mf;
use crate::config::*;
use crate::arith::{Scaled, round_unscaled};
use crate::print::{NO_PRINT, Selector, TERM_AND_LOG, TERM_ONLY};
use crate::errors::{
    BATCH_MODE, ERROR_STOP_MODE, Exit, FATAL_ERROR_STOP, NONSTOP_MODE, SCROLL_MODE, SPOTLESS,
    WARNING_ISSUED,
};
use crate::memory::Pointer;
use crate::memory::word::{MAX_QUARTERWORD, MIN_QUARTERWORD};
use crate::memory::tokens::{PRIMARY_MACRO, SECONDARY_MACRO, TERTIARY_MACRO};
use crate::symbols::commands::*;
use crate::input::files::{a_close, b_close, w_close};
use crate::input::names::BASE_DEFAULT_LENGTH;
use crate::input::lexer::{CurCmd, NORMAL};
use crate::input::macros::{
    END_DEF, END_FOR, MACRO_AT, MACRO_PREFIX, MACRO_SUFFIX, QUOTE, START_DEF, START_FOREVER,
    VAR_DEF,
};
use crate::input::conditionals::{ELSE_CODE, ELSE_IF_CODE, FI_CODE, IF_CODE, IF_NODE_SIZE};
use crate::paths::octants::{ALSO_CODE, CONTOUR_CODE, DOUBLE_PATH_CODE};
use crate::statements::commands::{
    DROP_CODE, ERR_HELP_CODE, ERR_MESSAGE_CODE, KEEP_CODE, MESSAGE_CODE, SHOW_CODE,
    SHOW_DEPENDENCIES_CODE, SHOW_STATS_CODE, SHOW_TOKEN_CODE, SHOW_VAR_CODE,
};
use crate::output::GfIndex;
use crate::output::metrics::{
    CHAR_LIST_CODE, EXTENSIBLE_CODE, FONT_DIMEN_CODE, HEADER_BYTE_CODE, LIG_TABLE_CODE, STOP_FLAG,
};
use crate::output::format::{CHAR_LOC, GF_ID_BYTE, POST, POST_POST};
use pascal_rt::take;

pub mod format;
pub mod debug;

/// The main program.
pub struct Job {
    /// A sacrifice of purity for economy.
    ///
    /// §1203
    pub ready_already: i32,
}

impl Default for Job {
    fn default() -> Self {
        Job { ready_already: 0 }
    }
}

/// # The main program
///
/// See [`job`](crate::job).
impl Mf {
    /// Here we do whatever is needed to complete METAFONT’s job gracefully on the
    /// local operating system. The code here might come into play after a fatal
    /// error; it must therefore consist entirely of “safe” operations that
    /// cannot produce error messages. For example, it would be a mistake to call
    /// `str_room` or [`make_string`] at this time, because a call on [`overflow`]
    /// might lead to an infinite loop.
    ///
    /// If [`final_cleanup`] is bypassed, this program doesn’t bother to close
    /// the input files that may still be open.
    ///
    /// §1205
    ///
    /// [`final_cleanup`]: crate::Mf::final_cleanup
    /// [`make_string`]: crate::strings::StringPool::make_string
    /// [`overflow`]: crate::Mf::overflow
    pub fn close_files_and_terminate(&mut self) -> Result<(), Exit> {
        let mut k: i32 = 0;
        let mut lh: i32 = 0;
        let mut lk_offset: i32 = 0;
        let mut p: Pointer = Pointer(0);
        let mut x: Scaled = Scaled(0);
        if self.gf.gf_prev_ptr > 0 || self.internals.internal[32] > 0 {
            self.memory.rover = Pointer(23);
            self.memory.set_link(self.memory.rover, Pointer(65535));
            self.memory.lo_mem_max = self.memory.hi_mem_min - 1;
            if self.memory.lo_mem_max - self.memory.rover > 65535 {
                self.memory.lo_mem_max = 65535 + self.memory.rover;
            }
            self.memory
                .set_info(
                    self.memory.rover,
                    Pointer(self.memory.lo_mem_max - self.memory.rover),
                );
            self.memory.set_llink(self.memory.rover, self.memory.rover);
            self.memory.set_rlink(self.memory.rover, self.memory.rover);
            self.memory.set_link(self.memory.lo_mem_max, Pointer(MEM_MIN));
            self.memory.set_info(self.memory.lo_mem_max, Pointer(MEM_MIN));
            self.memory.set_link(Pointer(29999), Pointer(19));
            for i0 in self.metrics.bc..=self.metrics.ec {
                k = i0;
                if self.metrics.char_exists[k as usize] {
                    self.metrics.tfm_width[k as usize] = Scaled(
                        self.sort_in(self.metrics.tfm_width[k as usize])?.0,
                    );
                }
            }
            self.metrics.nw = self.metrics.skimp(255, &mut self.memory) + 1;
            self.metrics.dimen_head[0] = self.memory.link(Pointer(29999)).0 as u16;
            if self.metrics.perturbation >= 4096 {
                self.tfm_warning(CHAR_WD);
            }
            self.fix_design_size();
            self.fix_check_sum();
            if self.internals.internal[32] > 0 {
                self.memory.set_link(Pointer(29999), Pointer(19));
                for i1 in self.metrics.bc..=self.metrics.ec {
                    k = i1;
                    if self.metrics.char_exists[k as usize] {
                        if self.metrics.tfm_height[k as usize] == 0 {
                            self.metrics.tfm_height[k as usize] = Scaled(15);
                        } else {
                            self.metrics.tfm_height[k as usize] = Scaled(
                                self.sort_in(self.metrics.tfm_height[k as usize])?.0,
                            );
                        };
                    }
                }
                self.metrics.nh = self.metrics.skimp(15, &mut self.memory) + 1;
                self.metrics.dimen_head[1] = self.memory.link(Pointer(29999)).0 as u16;
                if self.metrics.perturbation >= 4096 {
                    self.tfm_warning(CHAR_HT);
                }
                self.memory.set_link(Pointer(29999), Pointer(19));
                for i2 in self.metrics.bc..=self.metrics.ec {
                    k = i2;
                    if self.metrics.char_exists[k as usize] {
                        if self.metrics.tfm_depth[k as usize] == 0 {
                            self.metrics.tfm_depth[k as usize] = Scaled(15);
                        } else {
                            self.metrics.tfm_depth[k as usize] = Scaled(
                                self.sort_in(self.metrics.tfm_depth[k as usize])?.0,
                            );
                        };
                    }
                }
                self.metrics.nd = self.metrics.skimp(15, &mut self.memory) + 1;
                self.metrics.dimen_head[2] = self.memory.link(Pointer(29999)).0 as u16;
                if self.metrics.perturbation >= 4096 {
                    self.tfm_warning(CHAR_DP);
                }
                self.memory.set_link(Pointer(29999), Pointer(19));
                for i3 in self.metrics.bc..=self.metrics.ec {
                    k = i3;
                    if self.metrics.char_exists[k as usize] {
                        if self.metrics.tfm_ital_corr[k as usize] == 0 {
                            self.metrics.tfm_ital_corr[k as usize] = Scaled(15);
                        } else {
                            self.metrics.tfm_ital_corr[k as usize] = Scaled(
                                self.sort_in(self.metrics.tfm_ital_corr[k as usize])?.0,
                            );
                        };
                    }
                }
                self.metrics.ni = self.metrics.skimp(63, &mut self.memory) + 1;
                self.metrics.dimen_head[3] = self.memory.link(Pointer(29999)).0 as u16;
                if self.metrics.perturbation >= 4096 {
                    self.tfm_warning(CHAR_IC);
                }
                self.internals.internal[32] = Scaled(0);
                if self.files.job_name == 0 {
                    self.open_log_file()?;
                }
                self.files.pack_job_name(1045, &mut self.chars, &mut self.strings);
                while !{
                    let mut t4 = take(&mut self.metrics.tfm_file);
                    let r5 = self.files.b_open_out(&mut t4);
                    self.metrics.tfm_file = t4;
                    r5
                } {
                    self.prompt_file_name(1046, 1045)?;
                }
                self.metrics.metric_file_name = {
                    let mut t6 = take(&mut self.metrics.tfm_file);
                    let r7 = self
                        .files
                        .b_make_name_string(&mut t6, &mut self.chars, &mut self.strings);
                    self.metrics.tfm_file = t6;
                    r7?
                };
                k = HEADER_SIZE;
                while (self.metrics.header_byte[(k - 1) as usize] as i32) < 0 {
                    k -= 1;
                }
                lh = (k + 3) / 4;
                if self.metrics.bc > self.metrics.ec {
                    self.metrics.bc = 1;
                }
                self.metrics.bchar = round_unscaled(self.internals.internal[40]);
                if self.metrics.bchar < 0 || self.metrics.bchar > 255 {
                    self.metrics.bchar = -1;
                    self.metrics.lk_started = false;
                    lk_offset = 0;
                } else {
                    self.metrics.lk_started = true;
                    lk_offset = 1;
                };
                k = self.metrics.label_ptr;
                if self.metrics.label_loc[k as usize] as i32 + lk_offset > 255 {
                    lk_offset = 0;
                    self.metrics.lk_started = false;
                    loop {
                        self
                            .metrics
                            .char_remainder[self.metrics.label_char[(k - 1) as usize]
                            as i32 as usize] = lk_offset as u16;
                        while self.metrics.label_loc[(k - 1) as usize] as i32
                            == self.metrics.label_loc[k as usize] as i32
                        {
                            k -= 1;
                            self
                                .metrics
                                .char_remainder[self.metrics.label_char[(k - 1) as usize]
                                as i32 as usize] = lk_offset as u16;
                        }
                        lk_offset += 1;
                        k -= 1;
                        if lk_offset + (self.metrics.label_loc[k as usize] as i32) < 256
                        {
                            break;
                        }
                    };
                }
                if lk_offset > 0 {
                    while k > 0 {
                        self
                            .metrics
                            .char_remainder[self.metrics.label_char[(k - 1) as usize]
                            as i32 as usize] = (self
                            .metrics
                            .char_remainder[self.metrics.label_char[(k - 1) as usize]
                            as i32 as usize] as i32 + lk_offset) as u16;
                        k -= 1;
                    }
                }
                if self.metrics.bch_label < LIG_TABLE_SIZE {
                    self.metrics.set_skip_byte(self.metrics.nl, 255);
                    self.metrics.set_next_char(self.metrics.nl, 0);
                    self.metrics
                        .set_op_byte(
                            self.metrics.nl,
                            (self.metrics.bch_label + lk_offset) / 256,
                        );
                    self.metrics
                        .set_rem_byte(
                            self.metrics.nl,
                            (self.metrics.bch_label + lk_offset) % 256,
                        );
                    self.metrics.nl += 1;
                }
                self.metrics
                    .tfm_two(
                        6 + lh + (self.metrics.ec - self.metrics.bc + 1)
                            + self.metrics.nw + self.metrics.nh + self.metrics.nd
                            + self.metrics.ni + self.metrics.nl + lk_offset
                            + self.metrics.nk + self.metrics.ne + self.metrics.np,
                    );
                self.metrics.tfm_two(lh);
                self.metrics.tfm_two(self.metrics.bc);
                self.metrics.tfm_two(self.metrics.ec);
                self.metrics.tfm_two(self.metrics.nw);
                self.metrics.tfm_two(self.metrics.nh);
                self.metrics.tfm_two(self.metrics.nd);
                self.metrics.tfm_two(self.metrics.ni);
                self.metrics.tfm_two(self.metrics.nl + lk_offset);
                self.metrics.tfm_two(self.metrics.nk);
                self.metrics.tfm_two(self.metrics.ne);
                self.metrics.tfm_two(self.metrics.np);
                for i8 in 1..=4 * lh {
                    k = i8;
                    if (self.metrics.header_byte[(k - 1) as usize] as i32) < 0 {
                        self.metrics.header_byte[(k - 1) as usize] = 0;
                    }
                    self.metrics
                        .tfm_file
                        .write_item(
                            self.metrics.header_byte[(k - 1) as usize] as i32 as u8,
                        );
                }
                for i9 in self.metrics.bc..=self.metrics.ec {
                    k = i9;
                    if !self.metrics.char_exists[k as usize] {
                        self.metrics.tfm_four(0);
                    } else {
                        self.metrics
                            .tfm_file
                            .write_item(
                                self
                                    .memory
                                    .info(Pointer(self.metrics.tfm_width[k as usize].0))
                                    .0 as u8,
                            );
                        self.metrics
                            .tfm_file
                            .write_item(
                                (self
                                    .memory
                                    .info(Pointer(self.metrics.tfm_height[k as usize].0))
                                    .0 * 16
                                    + self
                                        .memory
                                        .info(Pointer(self.metrics.tfm_depth[k as usize].0)))
                                    .0 as u8,
                            );
                        self.metrics
                            .tfm_file
                            .write_item(
                                (self
                                    .memory
                                    .info(Pointer(self.metrics.tfm_ital_corr[k as usize].0))
                                    .0 * 4 + self.metrics.char_tag[k as usize] as i32) as u8,
                            );
                        self.metrics
                            .tfm_file
                            .write_item(
                                self.metrics.char_remainder[k as usize] as i32 as u8,
                            );
                    };
                }
                self.metrics.tfm_changed = 0;
                for i10 in 1..=4 {
                    k = i10;
                    self.metrics.tfm_four(0);
                    p = Pointer(self.metrics.dimen_head[(k - 1) as usize] as i32);
                    while p != 19 {
                        let t11 = self
                            .metrics
                            .dimen_out(
                                Scaled(self.memory.value(p)),
                                &mut self.arith,
                                &mut self.internals,
                            );
                        self.metrics.tfm_four(t11);
                        p = self.memory.link(p);
                    }
                }
                for i12 in 0..=255 {
                    k = i12;
                    if (self.metrics.skip_table[k as usize] as i32) < LIG_TABLE_SIZE {
                        self.print_nl(1048);
                        self.print_int(k);
                        self.print(1049);
                        self.metrics.ll = self.metrics.skip_table[k as usize] as i32;
                        loop {
                            self.metrics.lll = self.metrics.skip_byte(self.metrics.ll);
                            self.metrics.set_skip_byte(self.metrics.ll, STOP_FLAG);
                            self.metrics.ll -= self.metrics.lll;
                            if self.metrics.lll == 0 {
                                break;
                            }
                        };
                    }
                }
                if self.metrics.lk_started {
                    self.metrics.tfm_file.write_item(255);
                    self.metrics.tfm_file.write_item(self.metrics.bchar as u8);
                    self.metrics.tfm_two(0);
                } else {
                    for i13 in 1..=lk_offset {
                        k = i13;
                        self.metrics.ll = self
                            .metrics
                            .label_loc[self.metrics.label_ptr as usize] as i32;
                        if self.metrics.bchar < 0 {
                            self.metrics.tfm_file.write_item(254);
                            self.metrics.tfm_file.write_item(0);
                        } else {
                            self.metrics.tfm_file.write_item(255);
                            self.metrics.tfm_file.write_item(self.metrics.bchar as u8);
                        };
                        self.metrics.tfm_two(self.metrics.ll + lk_offset);
                        loop {
                            self.metrics.label_ptr -= 1;
                            if (self.metrics.label_loc[self.metrics.label_ptr as usize]
                                as i32) < self.metrics.ll
                            {
                                break;
                            }
                        };
                    }
                };
                for i14 in 0..=self.metrics.nl - 1 {
                    k = i14;
                    self.metrics.tfm_qqqq(self.metrics.lig_kern[k as usize]);
                }
                for i15 in 0..=self.metrics.nk - 1 {
                    k = i15;
                    let t16 = self
                        .metrics
                        .dimen_out(
                            self.metrics.kern[k as usize],
                            &mut self.arith,
                            &mut self.internals,
                        );
                    self.metrics.tfm_four(t16);
                }
                for i17 in 0..=self.metrics.ne - 1 {
                    k = i17;
                    self.metrics.tfm_qqqq(self.metrics.exten[k as usize]);
                }
                for i18 in 1..=self.metrics.np {
                    k = i18;
                    if k == 1 {
                        if (self.metrics.param[0]).abs() < 134217728 {
                            self.metrics.tfm_four((self.metrics.param[0] * 16).0);
                        } else {
                            self.metrics.tfm_changed += 1;
                            if self.metrics.param[0] > 0 {
                                self.metrics.tfm_four(2147483647);
                            } else {
                                self.metrics.tfm_four(-2147483647);
                            };
                        };
                    } else {
                        let t19 = self
                            .metrics
                            .dimen_out(
                                self.metrics.param[(k - 1) as usize],
                                &mut self.arith,
                                &mut self.internals,
                            );
                        self.metrics.tfm_four(t19);
                    };
                }
                if self.metrics.tfm_changed > 0 {
                    if self.metrics.tfm_changed == 1 {
                        self.print_nl(1050);
                    } else {
                        self.print_nl(40);
                        self.print_int(self.metrics.tfm_changed);
                        self.print(1051);
                    };
                    self.print(1052);
                }
                self.print_nl(1047);
                self.slow_print(self.metrics.metric_file_name);
                self.print_char(46);
                let mut t20 = take(&mut self.metrics.tfm_file);
                let r21 = b_close(&mut t20);
                self.metrics.tfm_file = t20;
                r21;
            }
            if self.gf.gf_prev_ptr > 0 {
                self.gf.gf_buf[self.gf.gf_ptr.index()] = POST as u8;
                self.gf.gf_ptr += 1;
                if self.gf.gf_ptr == self.gf.gf_limit {
                    self.gf.gf_swap(&mut self.files);
                }
                self.gf.gf_four(self.gf.gf_prev_ptr, &mut self.files);
                self.gf.gf_prev_ptr = (self.gf.gf_offset + self.gf.gf_ptr - 5).0;
                self.gf.gf_four((self.internals.internal[25] * 16).0, &mut self.files);
                for i22 in 1..=4 {
                    k = i22;
                    self.gf.gf_buf[self.gf.gf_ptr.index()] = self
                        .metrics
                        .header_byte[(k - 1) as usize] as i32 as u8;
                    self.gf.gf_ptr += 1;
                    if self.gf.gf_ptr == self.gf.gf_limit {
                        self.gf.gf_swap(&mut self.files);
                    }
                }
                self.gf.gf_four(self.internals.internal[26].0, &mut self.files);
                self.gf.gf_four(self.internals.internal[27].0, &mut self.files);
                self.gf.gf_four(self.gf.gf_min_m, &mut self.files);
                self.gf.gf_four(self.gf.gf_max_m, &mut self.files);
                self.gf.gf_four(self.gf.gf_min_n, &mut self.files);
                self.gf.gf_four(self.gf.gf_max_n, &mut self.files);
                for i23 in 0..=255 {
                    k = i23;
                    if self.metrics.char_exists[k as usize] {
                        x = Scaled(self.gf.gf_dx[k as usize] / 65536);
                        if self.gf.gf_dy[k as usize] == 0 && x >= 0 && x < 256
                            && self.gf.gf_dx[k as usize] == (x * 65536).0
                        {
                            self.gf.gf_buf[self.gf.gf_ptr.index()] = 246;
                            self.gf.gf_ptr += 1;
                            if self.gf.gf_ptr == self.gf.gf_limit {
                                self.gf.gf_swap(&mut self.files);
                            }
                            self.gf.gf_buf[self.gf.gf_ptr.index()] = k as u8;
                            self.gf.gf_ptr += 1;
                            if self.gf.gf_ptr == self.gf.gf_limit {
                                self.gf.gf_swap(&mut self.files);
                            }
                            self.gf.gf_buf[self.gf.gf_ptr.index()] = x.0 as u8;
                            self.gf.gf_ptr += 1;
                            if self.gf.gf_ptr == self.gf.gf_limit {
                                self.gf.gf_swap(&mut self.files);
                            }
                        } else {
                            self.gf.gf_buf[self.gf.gf_ptr.index()] = CHAR_LOC as u8;
                            self.gf.gf_ptr += 1;
                            if self.gf.gf_ptr == self.gf.gf_limit {
                                self.gf.gf_swap(&mut self.files);
                            }
                            self.gf.gf_buf[self.gf.gf_ptr.index()] = k as u8;
                            self.gf.gf_ptr += 1;
                            if self.gf.gf_ptr == self.gf.gf_limit {
                                self.gf.gf_swap(&mut self.files);
                            }
                            self.gf.gf_four(self.gf.gf_dx[k as usize], &mut self.files);
                            self.gf.gf_four(self.gf.gf_dy[k as usize], &mut self.files);
                        };
                        x = Scaled(
                            self
                                .memory
                                .value(Pointer(self.metrics.tfm_width[k as usize].0)),
                        );
                        if (x).abs() > self.metrics.max_tfm_dimen {
                            if x > 0 {
                                x = Scaled(16777215);
                            } else {
                                x = Scaled(-16777215);
                            };
                        } else {
                            x = self
                                .arith
                                .make_scaled((x * 16).0, self.internals.internal[25].0);
                        };
                        self.gf.gf_four(x.0, &mut self.files);
                        self.gf.gf_four(self.gf.char_ptr[k as usize], &mut self.files);
                    }
                }
                self.gf.gf_buf[self.gf.gf_ptr.index()] = POST_POST as u8;
                self.gf.gf_ptr += 1;
                if self.gf.gf_ptr == self.gf.gf_limit {
                    self.gf.gf_swap(&mut self.files);
                }
                self.gf.gf_four(self.gf.gf_prev_ptr, &mut self.files);
                self.gf.gf_buf[self.gf.gf_ptr.index()] = GF_ID_BYTE as u8;
                self.gf.gf_ptr += 1;
                if self.gf.gf_ptr == self.gf.gf_limit {
                    self.gf.gf_swap(&mut self.files);
                }
                k = 4 + (GF_BUF_SIZE - self.gf.gf_ptr.0) % 4;
                while k > 0 {
                    self.gf.gf_buf[self.gf.gf_ptr.index()] = 223;
                    self.gf.gf_ptr += 1;
                    if self.gf.gf_ptr == self.gf.gf_limit {
                        self.gf.gf_swap(&mut self.files);
                    }
                    k -= 1;
                }
                if self.gf.gf_limit == self.gf.half_buf {
                    self.gf
                        .write_gf(
                            self.gf.half_buf,
                            GfIndex(GF_BUF_SIZE - 1),
                            &mut self.files,
                        );
                }
                if self.gf.gf_ptr > 0 {
                    self.gf.write_gf(GfIndex(0), self.gf.gf_ptr - 1, &mut self.files);
                }
                self.print_nl(1063);
                self.slow_print(self.files.output_file_name);
                self.print(558);
                self.print_int(self.gf.total_chars);
                self.print(1064);
                if self.gf.total_chars != 1 {
                    self.print_char(115);
                }
                self.print(1065);
                self.print_int((self.gf.gf_offset + self.gf.gf_ptr).0);
                self.print(1066);
                let mut t24 = take(&mut self.files.gf_file);
                let r25 = b_close(&mut t24);
                self.files.gf_file = t24;
                r25;
            }
        }
        if self.files.log_opened {
            self.printer.log_file.write_ln();
            let mut t26 = take(&mut self.printer.log_file);
            let r27 = a_close(&mut t26);
            self.printer.log_file = t26;
            r27;
            self.printer.selector = Selector(self.printer.selector.0 - 2);
            if self.printer.selector == TERM_ONLY {
                self.print_nl(1074);
                self.slow_print(self.files.log_name);
                self.print_char(46);
            }
        }
        Ok(())
    }

    /// We get to the `final_cleanup` routine when `end` or `dump` has
    /// been scanned.
    ///
    /// §1209
    pub fn final_cleanup(&mut self) -> Result<(), Exit> {
        let mut c: i32 = 0;
        c = self.scanner.cur_mod;
        if self.files.job_name == 0 {
            self.open_log_file()?;
        }
        while self.input.input_ptr > 0 {
            if self.input.token_state() {
                self.end_token_list()?;
            } else {
                self.input.end_file_reading()?;
            };
        }
        while self.loops.loop_ptr != MEM_MIN {
            self.stop_iteration()?;
        }
        while self.input.open_parens > 0 {
            self.print(1075);
            self.input.open_parens -= 1;
        }
        while self.conditionals.cond_ptr != MEM_MIN {
            self.print_nl(1076);
            self.print_cmd_mod(FI_OR_ELSE.0, self.conditionals.cur_if.0)?;
            if self.conditionals.if_line != 0 {
                self.print(1077);
                self.print_int(self.conditionals.if_line);
            }
            self.print(1078);
            self.conditionals.if_line = self
                .memory
                .if_line_field(self.conditionals.cond_ptr);
            self.conditionals.cur_if = self.memory.name_type(self.conditionals.cond_ptr);
            self.loops.loop_ptr = self.conditionals.cond_ptr;
            self.conditionals.cond_ptr = self.memory.link(self.conditionals.cond_ptr);
            self.memory.free_node(self.loops.loop_ptr, IF_NODE_SIZE);
        }
        if self.errors.history != SPOTLESS {
            if self.errors.history == WARNING_ISSUED
                || self.errors.interaction < ERROR_STOP_MODE
            {
                if self.printer.selector == TERM_AND_LOG {
                    self.printer.selector = TERM_ONLY;
                    self.print_nl(1079);
                    self.printer.selector = TERM_AND_LOG;
                }
            }
        }
        if c == 1 {
            self.store_base_file()?;
            return Ok(());
            self.print_nl(1080);
            return Ok(());
        }
        Ok(())
    }

    /// Initialize all the primitives.
    ///
    /// §1210
    pub fn init_prim(&mut self) -> Result<(), Exit> {
        self.primitive(410, INTERNAL_QUANTITY, TRACING_TITLES)?;
        self.primitive(411, INTERNAL_QUANTITY, TRACING_EQUATIONS)?;
        self.primitive(412, INTERNAL_QUANTITY, TRACING_CAPSULES)?;
        self.primitive(413, INTERNAL_QUANTITY, TRACING_CHOICES)?;
        self.primitive(414, INTERNAL_QUANTITY, TRACING_SPECS)?;
        self.primitive(415, INTERNAL_QUANTITY, TRACING_PENS)?;
        self.primitive(416, INTERNAL_QUANTITY, TRACING_COMMANDS)?;
        self.primitive(417, INTERNAL_QUANTITY, TRACING_RESTORES)?;
        self.primitive(418, INTERNAL_QUANTITY, TRACING_MACROS)?;
        self.primitive(419, INTERNAL_QUANTITY, TRACING_EDGES)?;
        self.primitive(420, INTERNAL_QUANTITY, TRACING_OUTPUT)?;
        self.primitive(421, INTERNAL_QUANTITY, TRACING_STATS)?;
        self.primitive(422, INTERNAL_QUANTITY, TRACING_ONLINE)?;
        self.primitive(423, INTERNAL_QUANTITY, YEAR)?;
        self.primitive(424, INTERNAL_QUANTITY, MONTH)?;
        self.primitive(425, INTERNAL_QUANTITY, DAY)?;
        self.primitive(426, INTERNAL_QUANTITY, TIME)?;
        self.primitive(427, INTERNAL_QUANTITY, CHAR_CODE)?;
        self.primitive(428, INTERNAL_QUANTITY, CHAR_EXT)?;
        self.primitive(429, INTERNAL_QUANTITY, CHAR_WD)?;
        self.primitive(430, INTERNAL_QUANTITY, CHAR_HT)?;
        self.primitive(431, INTERNAL_QUANTITY, CHAR_DP)?;
        self.primitive(432, INTERNAL_QUANTITY, CHAR_IC)?;
        self.primitive(433, INTERNAL_QUANTITY, CHAR_DX)?;
        self.primitive(434, INTERNAL_QUANTITY, CHAR_DY)?;
        self.primitive(435, INTERNAL_QUANTITY, DESIGN_SIZE)?;
        self.primitive(436, INTERNAL_QUANTITY, HPPP)?;
        self.primitive(437, INTERNAL_QUANTITY, VPPP)?;
        self.primitive(438, INTERNAL_QUANTITY, X_OFFSET)?;
        self.primitive(439, INTERNAL_QUANTITY, Y_OFFSET)?;
        self.primitive(440, INTERNAL_QUANTITY, PAUSING)?;
        self.primitive(441, INTERNAL_QUANTITY, SHOWSTOPPING)?;
        self.primitive(442, INTERNAL_QUANTITY, FONTMAKING)?;
        self.primitive(443, INTERNAL_QUANTITY, PROOFING)?;
        self.primitive(444, INTERNAL_QUANTITY, SMOOTHING)?;
        self.primitive(445, INTERNAL_QUANTITY, AUTOROUNDING)?;
        self.primitive(446, INTERNAL_QUANTITY, GRANULARITY)?;
        self.primitive(447, INTERNAL_QUANTITY, FILLIN)?;
        self.primitive(448, INTERNAL_QUANTITY, TURNING_CHECK)?;
        self.primitive(449, INTERNAL_QUANTITY, WARNING_CHECK)?;
        self.primitive(450, INTERNAL_QUANTITY, BOUNDARY_CHAR)?;
        self.primitive(409, PATH_JOIN, 0)?;
        self.primitive(91, LEFT_BRACKET, 0)?;
        self.symbols.eqtb[2359] = self
            .symbols
            .eqtb[(self.scanner.cur_sym.0 - 1) as usize];
        self.primitive(93, RIGHT_BRACKET, 0)?;
        self.primitive(125, RIGHT_BRACE, 0)?;
        self.primitive(123, LEFT_BRACE, 0)?;
        self.primitive(58, COLON, 0)?;
        self.symbols.eqtb[2361] = self
            .symbols
            .eqtb[(self.scanner.cur_sym.0 - 1) as usize];
        self.primitive(459, DOUBLE_COLON, 0)?;
        self.primitive(460, BCHAR_LABEL, 0)?;
        self.primitive(461, ASSIGNMENT, 0)?;
        self.primitive(44, COMMA, 0)?;
        self.primitive(59, SEMICOLON, 0)?;
        self.symbols.eqtb[2362] = self
            .symbols
            .eqtb[(self.scanner.cur_sym.0 - 1) as usize];
        self.primitive(92, RELAX, 0)?;
        self.primitive(462, ADD_TO_COMMAND, 0)?;
        self.primitive(463, CurCmd(AT_TOKEN), 0)?;
        self.primitive(464, CurCmd(AT_LEAST), 0)?;
        self.primitive(465, BEGIN_GROUP, 0)?;
        self.macros.bg_loc = self.scanner.cur_sym;
        self.primitive(466, CONTROLS, 0)?;
        self.primitive(467, CULL_COMMAND, 0)?;
        self.primitive(468, CURL_COMMAND, 0)?;
        self.primitive(469, DELIMITERS, 0)?;
        self.primitive(470, DISPLAY_COMMAND, 0)?;
        self.primitive(453, END_GROUP, 0)?;
        self.symbols.eqtb[2366] = self
            .symbols
            .eqtb[(self.scanner.cur_sym.0 - 1) as usize];
        self.macros.eg_loc = self.scanner.cur_sym;
        self.primitive(471, EVERY_JOB_COMMAND, 0)?;
        self.primitive(472, EXIT_TEST, 0)?;
        self.primitive(473, EXPAND_AFTER, 0)?;
        self.primitive(474, CurCmd(FROM_TOKEN), 0)?;
        self.primitive(475, IN_WINDOW, 0)?;
        self.primitive(476, INTERIM_COMMAND, 0)?;
        self.primitive(477, LET_COMMAND, 0)?;
        self.primitive(478, NEW_INTERNAL, 0)?;
        self.primitive(479, OF_TOKEN, 0)?;
        self.primitive(480, OPEN_WINDOW, 0)?;
        self.primitive(481, RANDOM_SEED, 0)?;
        self.primitive(482, SAVE_COMMAND, 0)?;
        self.primitive(483, SCAN_TOKENS, 0)?;
        self.primitive(484, SHIP_OUT_COMMAND, 0)?;
        self.primitive(485, SKIP_TO, 0)?;
        self.primitive(486, STEP_TOKEN, 0)?;
        self.primitive(487, STR_OP, 0)?;
        self.primitive(488, TENSION, 0)?;
        self.primitive(489, CurCmd(TO_TOKEN), 0)?;
        self.primitive(490, UNTIL_TOKEN, 0)?;
        self.primitive(654, MACRO_DEF, START_DEF)?;
        self.primitive(655, MACRO_DEF, VAR_DEF)?;
        self.primitive(656, MACRO_DEF, SECONDARY_PRIMARY_MACRO)?;
        self.primitive(657, MACRO_DEF, TERTIARY_SECONDARY_MACRO)?;
        self.primitive(658, MACRO_DEF, EXPRESSION_TERTIARY_MACRO)?;
        self.primitive(454, MACRO_DEF, END_DEF)?;
        self.symbols.eqtb[2364] = self
            .symbols
            .eqtb[(self.scanner.cur_sym.0 - 1) as usize];
        self.primitive(659, ITERATION, 2370)?;
        self.primitive(660, ITERATION, 2520)?;
        self.primitive(661, ITERATION, START_FOREVER)?;
        self.primitive(455, ITERATION, END_FOR)?;
        self.symbols.eqtb[2363] = self
            .symbols
            .eqtb[(self.scanner.cur_sym.0 - 1) as usize];
        self.primitive(662, MACRO_SPECIAL, QUOTE)?;
        self.primitive(663, MACRO_SPECIAL, MACRO_PREFIX)?;
        self.primitive(64, MACRO_SPECIAL, MACRO_AT)?;
        self.primitive(664, MACRO_SPECIAL, MACRO_SUFFIX)?;
        self.primitive(675, PARAM_TYPE, 2370)?;
        self.primitive(676, PARAM_TYPE, 2520)?;
        self.primitive(677, PARAM_TYPE, 2670)?;
        self.primitive(678, PARAM_TYPE, PRIMARY_MACRO)?;
        self.primitive(679, PARAM_TYPE, SECONDARY_MACRO)?;
        self.primitive(680, PARAM_TYPE, TERTIARY_MACRO)?;
        self.primitive(690, INPUT, 0)?;
        self.primitive(616, INPUT, 1)?;
        self.primitive(717, IF_TEST, IF_CODE)?;
        self.primitive(452, FI_OR_ELSE, FI_CODE)?;
        self.symbols.eqtb[2365] = self
            .symbols
            .eqtb[(self.scanner.cur_sym.0 - 1) as usize];
        self.primitive(718, FI_OR_ELSE, ELSE_CODE)?;
        self.primitive(719, FI_OR_ELSE, ELSE_IF_CODE)?;
        self.primitive(348, NULLARY, TRUE_CODE)?;
        self.primitive(349, NULLARY, FALSE_CODE)?;
        self.primitive(350, NULLARY, NULL_PICTURE_CODE)?;
        self.primitive(351, NULLARY, NULL_PEN_CODE)?;
        self.primitive(352, NULLARY, JOB_NAME_OP)?;
        self.primitive(353, NULLARY, READ_STRING_OP)?;
        self.primitive(354, NULLARY, PEN_CIRCLE)?;
        self.primitive(355, NULLARY, NORMAL_DEVIATE)?;
        self.primitive(356, UNARY, ODD_OP)?;
        self.primitive(357, UNARY, KNOWN_OP)?;
        self.primitive(358, UNARY, UNKNOWN_OP)?;
        self.primitive(359, UNARY, NOT_OP)?;
        self.primitive(360, UNARY, DECIMAL)?;
        self.primitive(361, UNARY, REVERSE)?;
        self.primitive(362, UNARY, MAKE_PATH_OP)?;
        self.primitive(363, UNARY, MAKE_PEN_OP)?;
        self.primitive(364, UNARY, TOTAL_WEIGHT_OP)?;
        self.primitive(365, UNARY, OCT_OP)?;
        self.primitive(366, UNARY, HEX_OP)?;
        self.primitive(367, UNARY, ASCII_OP)?;
        self.primitive(368, UNARY, CHAR_OP)?;
        self.primitive(369, UNARY, LENGTH_OP)?;
        self.primitive(370, UNARY, TURNING_OP)?;
        self.primitive(371, UNARY, X_PART)?;
        self.primitive(372, UNARY, Y_PART)?;
        self.primitive(373, UNARY, XX_PART)?;
        self.primitive(374, UNARY, XY_PART)?;
        self.primitive(375, UNARY, YX_PART)?;
        self.primitive(376, UNARY, YY_PART)?;
        self.primitive(377, UNARY, SQRT_OP)?;
        self.primitive(378, UNARY, M_EXP_OP)?;
        self.primitive(379, UNARY, M_LOG_OP)?;
        self.primitive(380, UNARY, SIN_D_OP)?;
        self.primitive(381, UNARY, COS_D_OP)?;
        self.primitive(382, UNARY, FLOOR_OP)?;
        self.primitive(383, UNARY, UNIFORM_DEVIATE)?;
        self.primitive(384, UNARY, CHAR_EXISTS_OP)?;
        self.primitive(385, UNARY, ANGLE_OP)?;
        self.primitive(386, CYCLE, CYCLE_OP)?;
        self.primitive(43, PLUS_OR_MINUS, PLUS)?;
        self.primitive(45, PLUS_OR_MINUS, MINUS)?;
        self.primitive(42, SECONDARY_BINARY, TIMES)?;
        self.primitive(47, SLASH, OVER)?;
        self.symbols.eqtb[2360] = self
            .symbols
            .eqtb[(self.scanner.cur_sym.0 - 1) as usize];
        self.primitive(387, TERTIARY_BINARY, PYTHAG_ADD)?;
        self.primitive(311, TERTIARY_BINARY, PYTHAG_SUB)?;
        self.primitive(389, AND_COMMAND, AND_OP)?;
        self.primitive(388, TERTIARY_BINARY, OR_OP)?;
        self.primitive(60, EXPRESSION_BINARY, LESS_THAN)?;
        self.primitive(390, EXPRESSION_BINARY, LESS_OR_EQUAL)?;
        self.primitive(62, EXPRESSION_BINARY, GREATER_THAN)?;
        self.primitive(391, EXPRESSION_BINARY, GREATER_OR_EQUAL)?;
        self.primitive(61, EQUALS, EQUAL_TO)?;
        self.primitive(392, EXPRESSION_BINARY, UNEQUAL_TO)?;
        self.primitive(402, PRIMARY_BINARY, SUBSTRING_OF)?;
        self.primitive(403, PRIMARY_BINARY, SUBPATH_OF)?;
        self.primitive(404, PRIMARY_BINARY, DIRECTION_TIME_OF)?;
        self.primitive(405, PRIMARY_BINARY, POINT_OF)?;
        self.primitive(406, PRIMARY_BINARY, PRECONTROL_OF)?;
        self.primitive(407, PRIMARY_BINARY, POSTCONTROL_OF)?;
        self.primitive(408, PRIMARY_BINARY, PEN_OFFSET_OF)?;
        self.primitive(38, AMPERSAND, CONCATENATE)?;
        self.primitive(393, SECONDARY_BINARY, ROTATED_BY)?;
        self.primitive(394, SECONDARY_BINARY, SLANTED_BY)?;
        self.primitive(395, SECONDARY_BINARY, SCALED_BY)?;
        self.primitive(396, SECONDARY_BINARY, SHIFTED_BY)?;
        self.primitive(397, SECONDARY_BINARY, TRANSFORMED_BY)?;
        self.primitive(398, SECONDARY_BINARY, X_SCALED)?;
        self.primitive(399, SECONDARY_BINARY, Y_SCALED)?;
        self.primitive(400, SECONDARY_BINARY, Z_SCALED)?;
        self.primitive(401, TERTIARY_BINARY, INTERSECT)?;
        self.primitive(341, TYPE_NAME, NUMERIC_TYPE.0)?;
        self.primitive(327, TYPE_NAME, STRING_TYPE.0)?;
        self.primitive(325, TYPE_NAME, BOOLEAN_TYPE.0)?;
        self.primitive(332, TYPE_NAME, PATH_TYPE.0)?;
        self.primitive(329, TYPE_NAME, PEN_TYPE.0)?;
        self.primitive(334, TYPE_NAME, PICTURE_TYPE.0)?;
        self.primitive(336, TYPE_NAME, TRANSFORM_TYPE.0)?;
        self.primitive(337, TYPE_NAME, PAIR_TYPE.0)?;
        self.primitive(912, STOP, 0)?;
        self.primitive(913, STOP, 1)?;
        self.primitive(273, MODE_COMMAND, BATCH_MODE.0)?;
        self.primitive(274, MODE_COMMAND, NONSTOP_MODE.0)?;
        self.primitive(275, MODE_COMMAND, SCROLL_MODE.0)?;
        self.primitive(919, MODE_COMMAND, ERROR_STOP_MODE.0)?;
        self.primitive(920, PROTECTION_COMMAND, 0)?;
        self.primitive(921, PROTECTION_COMMAND, 1)?;
        self.primitive(935, SHOW_COMMAND, SHOW_TOKEN_CODE)?;
        self.primitive(936, SHOW_COMMAND, SHOW_STATS_CODE)?;
        self.primitive(937, SHOW_COMMAND, SHOW_CODE)?;
        self.primitive(938, SHOW_COMMAND, SHOW_VAR_CODE)?;
        self.primitive(939, SHOW_COMMAND, SHOW_DEPENDENCIES_CODE)?;
        self.primitive(956, THING_TO_ADD, CONTOUR_CODE)?;
        self.primitive(957, THING_TO_ADD, DOUBLE_PATH_CODE)?;
        self.primitive(958, THING_TO_ADD, ALSO_CODE)?;
        self.primitive(959, WITH_OPTION, PEN_TYPE.0)?;
        self.primitive(960, WITH_OPTION, KNOWN.0)?;
        self.primitive(961, CULL_OP, DROP_CODE)?;
        self.primitive(962, CULL_OP, KEEP_CODE)?;
        self.primitive(992, MESSAGE_COMMAND, MESSAGE_CODE)?;
        self.primitive(993, MESSAGE_COMMAND, ERR_MESSAGE_CODE)?;
        self.primitive(994, MESSAGE_COMMAND, ERR_HELP_CODE)?;
        self.primitive(1004, TFM_COMMAND, CHAR_LIST_CODE)?;
        self.primitive(1005, TFM_COMMAND, LIG_TABLE_CODE)?;
        self.primitive(1006, TFM_COMMAND, EXTENSIBLE_CODE)?;
        self.primitive(1007, TFM_COMMAND, HEADER_BYTE_CODE)?;
        self.primitive(1008, TFM_COMMAND, FONT_DIMEN_CODE)?;
        self.primitive(1026, LIG_KERN_TOKEN, 0)?;
        self.primitive(1027, LIG_KERN_TOKEN, 1)?;
        self.primitive(1028, LIG_KERN_TOKEN, 5)?;
        self.primitive(1029, LIG_KERN_TOKEN, 2)?;
        self.primitive(1030, LIG_KERN_TOKEN, 6)?;
        self.primitive(1031, LIG_KERN_TOKEN, 3)?;
        self.primitive(1032, LIG_KERN_TOKEN, 7)?;
        self.primitive(1033, LIG_KERN_TOKEN, 11)?;
        self.primitive(1034, LIG_KERN_TOKEN, 128)?;
        self.primitive(1058, SPECIAL_COMMAND, STRING_TYPE.0)?;
        self.primitive(1059, SPECIAL_COMMAND, KNOWN.0)?;
        Ok(())
    }

    /// Initialize other tables.
    ///
    /// §1210
    pub fn init_tab(&mut self) {
        let mut k: i32 = 0;
        self.memory.rover = Pointer(23);
        self.memory.set_link(self.memory.rover, Pointer(65535));
        self.memory.set_info(self.memory.rover, Pointer(1000));
        self.memory.set_llink(self.memory.rover, self.memory.rover);
        self.memory.set_rlink(self.memory.rover, self.memory.rover);
        self.memory.lo_mem_max = self.memory.rover + 1000;
        self.memory.set_link(self.memory.lo_mem_max, Pointer(MEM_MIN));
        self.memory.set_info(self.memory.lo_mem_max, Pointer(MEM_MIN));
        for i0 in 29998..=30000 {
            k = i0;
            self.memory.mem[k as usize] = self
                .memory
                .mem[self.memory.lo_mem_max.index()];
        }
        self.memory.avail = Pointer(MEM_MIN);
        self.memory.mem_end = Pointer(30000);
        self.memory.hi_mem_min = Pointer(29998);
        self.memory.var_used = 23;
        self.memory.dyn_used = 30001 - self.memory.hi_mem_min.0;
        self.internals.int_name[0] = 410;
        self.internals.int_name[1] = 411;
        self.internals.int_name[2] = 412;
        self.internals.int_name[3] = 413;
        self.internals.int_name[4] = 414;
        self.internals.int_name[5] = 415;
        self.internals.int_name[6] = 416;
        self.internals.int_name[7] = 417;
        self.internals.int_name[8] = 418;
        self.internals.int_name[9] = 419;
        self.internals.int_name[10] = 420;
        self.internals.int_name[11] = 421;
        self.internals.int_name[12] = 422;
        self.internals.int_name[13] = 423;
        self.internals.int_name[14] = 424;
        self.internals.int_name[15] = 425;
        self.internals.int_name[16] = 426;
        self.internals.int_name[17] = 427;
        self.internals.int_name[18] = 428;
        self.internals.int_name[19] = 429;
        self.internals.int_name[20] = 430;
        self.internals.int_name[21] = 431;
        self.internals.int_name[22] = 432;
        self.internals.int_name[23] = 433;
        self.internals.int_name[24] = 434;
        self.internals.int_name[25] = 435;
        self.internals.int_name[26] = 436;
        self.internals.int_name[27] = 437;
        self.internals.int_name[28] = 438;
        self.internals.int_name[29] = 439;
        self.internals.int_name[30] = 440;
        self.internals.int_name[31] = 441;
        self.internals.int_name[32] = 442;
        self.internals.int_name[33] = 443;
        self.internals.int_name[34] = 444;
        self.internals.int_name[35] = 445;
        self.internals.int_name[36] = 446;
        self.internals.int_name[37] = 447;
        self.internals.int_name[38] = 448;
        self.internals.int_name[39] = 449;
        self.internals.int_name[40] = 450;
        self.symbols.hash_used = Pointer(2357);
        self.symbols.st_count = 0;
        self.symbols.set_text(Pointer(2368), 451);
        self.symbols.set_text(Pointer(2366), 452);
        self.symbols.set_text(Pointer(2367), 453);
        self.symbols.set_text(Pointer(2365), 454);
        self.symbols.set_text(Pointer(2364), 455);
        self.symbols.set_text(Pointer(2363), 59);
        self.symbols.set_text(Pointer(2362), 58);
        self.symbols.set_text(Pointer(2361), 47);
        self.symbols.set_text(Pointer(2360), 91);
        self.symbols.set_text(Pointer(2359), 41);
        self.symbols.set_text(Pointer(2357), 456);
        self.symbols.set_eq_type(Pointer(2359), RIGHT_DELIMITER);
        self.memory.set_attr_loc(Pointer(17), 2370);
        self.memory.set_parent(Pointer(17), Pointer(MEM_MIN));
        self.memory.set_info(Pointer(30000), Pointer(65535));
        self.memory.set_info(Pointer(3), Pointer(MEM_MIN));
        self.memory.set_link(Pointer(3), Pointer(MEM_MIN));
        self.memory.set_info(Pointer(4), Pointer(1));
        self.memory.set_link(Pointer(4), Pointer(MEM_MIN));
        for i1 in 5..=11 {
            k = i1;
            self.memory.mem[k as usize] = self.memory.mem[4];
        }
        self.memory.set_max_offset(Pointer(3), Scaled(0));
        self.memory.set_link(Pointer(MEM_MIN), Pointer(MEM_MIN));
        self.memory.set_info(Pointer(MEM_MIN), Pointer(MEM_MIN));
        self.memory.set_x_coord(Pointer(MEM_MIN), Scaled(0));
        self.memory.set_y_coord(Pointer(MEM_MIN), Scaled(0));
        self.equations.serial_no = 0;
        self.memory.set_link(Pointer(13), Pointer(13));
        self.memory.set_prev_dep(Pointer(13), Pointer(13));
        self.memory.set_info(Pointer(13), Pointer(MEM_MIN));
        self.memory.set_dep_list(Pointer(13), Pointer(MEM_MIN));
        self.memory.set_name_type(Pointer(21), ROOT);
        self.memory.set_link(Pointer(21), Pointer(2368));
        self.symbols.set_equiv(Pointer(2368), Pointer(21));
        self.symbols.set_eq_type(Pointer(2368), TAG_TOKEN);
        self.symbols.set_eq_type(Pointer(2358), CurCmd(91));
        self.symbols.set_text(Pointer(2358), 734);
        self.memory.set_name_type(Pointer(17), CAPSULE);
        self.memory.set_value(Pointer(19), 1073741824);
        self.memory.set_value(Pointer(15), 0);
        self.memory.set_info(Pointer(15), Pointer(0));
        self.base.base_ident = 1067;
    }

    /// Now this is really it: METAFONT starts and ends here.
    ///
    /// The initial test involving [`ready_already`] should be deleted if the
    /// Pascal runtime system is smart enough to detect such a “mistake.”
    ///
    /// §1204
    ///
    /// [`ready_already`]: field@crate::job::Job::ready_already
    pub fn main_program(&mut self, mut state: usize) -> Result<(), Exit> {
        'machine0: loop {
            match state {
                0 => {
                    self.errors.history = FATAL_ERROR_STOP;
                    self.input.term_out.rewrite(b"TTY:");
                    if self.job.ready_already == 314159 {
                        state = 1;
                        continue 'machine0;
                    }
                    self.errors.bad = 0;
                    if HALF_ERROR_LINE < 30 || HALF_ERROR_LINE > ERROR_LINE - 15 {
                        self.errors.bad = 1;
                    }
                    if MAX_PRINT_LINE < 60 {
                        self.errors.bad = 2;
                    }
                    if GF_BUF_SIZE % 8 != 0 {
                        self.errors.bad = 3;
                    }
                    if 1100 > 30000 {
                        self.errors.bad = 4;
                    }
                    if HASH_PRIME > HASH_SIZE {
                        self.errors.bad = 5;
                    }
                    if HEADER_SIZE % 4 != 0 {
                        self.errors.bad = 6;
                    }
                    if LIG_TABLE_SIZE < 255 || LIG_TABLE_SIZE > 32510 {
                        self.errors.bad = 7;
                    }
                    if MEM_MAX != 30000 {
                        self.errors.bad = 10;
                    }
                    if MEM_MAX < 30000 {
                        self.errors.bad = 10;
                    }
                    if MIN_QUARTERWORD > 0 || MAX_QUARTERWORD < 127 {
                        self.errors.bad = 11;
                    }
                    if 0 > 0 || 65535 < 32767 {
                        self.errors.bad = 12;
                    }
                    if MIN_QUARTERWORD < 0 || MAX_QUARTERWORD > 65535 {
                        self.errors.bad = 13;
                    }
                    if MEM_MIN < 0 || MEM_MAX >= 65535 {
                        self.errors.bad = 14;
                    }
                    if MAX_STRINGS > 65535 {
                        self.errors.bad = 15;
                    }
                    if BUF_SIZE > 65535 {
                        self.errors.bad = 16;
                    }
                    if 255 < 255 || 65535 < 65535 {
                        self.errors.bad = 17;
                    }
                    if 2369 + MAX_INTERNAL > 65535 {
                        self.errors.bad = 21;
                    }
                    if 2820 > 65535 {
                        self.errors.bad = 22;
                    }
                    if 165 > BISTACK_SIZE {
                        self.errors.bad = 31;
                    }
                    if 785 > BISTACK_SIZE {
                        self.errors.bad = 32;
                    }
                    if BASE_DEFAULT_LENGTH > FILE_NAME_SIZE {
                        self.errors.bad = 41;
                    }
                    if self.errors.bad > 0 {
                        self.input
                            .term_out
                            .write_text(
                                b"Ouch---my internal constants have been clobbered!",
                            );
                        self.input.term_out.write_text(b"---case ");
                        self.input.term_out.write_int(self.errors.bad, 1);
                        self.input.term_out.write_ln();
                        state = 3;
                        continue 'machine0;
                    }
                    self.initialize();
                    if !self.get_strings_started()? {
                        state = 3;
                        continue 'machine0;
                    }
                    self.init_tab();
                    self.init_prim()?;
                    self.strings.init_str_ptr = self.strings.str_ptr;
                    self.strings.init_pool_ptr = self.strings.pool_ptr;
                    self.strings.max_str_ptr = self.strings.str_ptr;
                    self.strings.max_pool_ptr = self.strings.pool_ptr;
                    self.internals.fix_date_and_time();
                    self.job.ready_already = 314159;
                    state = 1;
                }
                1 => {
                    self.printer.selector = TERM_ONLY;
                    self.printer.tally = 0;
                    self.printer.term_offset = 0;
                    self.printer.file_offset = 0;
                    self.input
                        .term_out
                        .write_text(b"This is METAFONT, Version 2.71828182");
                    if self.base.base_ident == 0 {
                        self.input.term_out.write_text(b" (no base preloaded)");
                        self.input.term_out.write_ln();
                    } else {
                        self.slow_print(self.base.base_ident);
                        self.printer.print_ln(&mut self.input);
                    };
                    self.input.term_out.flush();
                    self.files.job_name = 0;
                    self.files.log_opened = false;
                    self.files.output_file_name = 0;
                    self.input.input_ptr = 0;
                    self.input.max_in_stack = 0;
                    self.input.in_open = 0;
                    self.input.open_parens = 0;
                    self.input.max_buf_stack = 0;
                    self.input.param_ptr = 0;
                    self.input.max_param_stack = 0;
                    self.input.first = 1;
                    self.input.set_start(1);
                    self.input.set_index(0);
                    self.input.line = 0;
                    self.input.set_name(0);
                    self.scanner.force_eof = false;
                    if !self.input.init_terminal(&mut self.base, &mut self.chars)? {
                        state = 3;
                        continue 'machine0;
                    }
                    self.input.set_limit(self.input.last);
                    self.input.first = self.input.last + 1;
                    self.scanner.scanner_status = NORMAL;
                    if self.base.base_ident == 0
                        || self.input.buffer[self.input.loc() as usize] as i32 == 38
                    {
                        if self.base.base_ident != 0 {
                            self.initialize();
                        }
                        if !self.open_base_file() {
                            state = 3;
                            continue 'machine0;
                        }
                        if !self.load_base_file() {
                            let mut t1 = take(&mut self.base.base_file);
                            let r2 = w_close(&mut t1);
                            self.base.base_file = t1;
                            r2;
                            state = 3;
                            continue 'machine0;
                        }
                        let mut t3 = take(&mut self.base.base_file);
                        let r4 = w_close(&mut t3);
                        self.base.base_file = t3;
                        r4;
                        while self.input.loc() < self.input.limit()
                            && self.input.buffer[self.input.loc() as usize] as i32 == 32
                        {
                            self.input.set_loc(self.input.loc() + 1);
                        }
                    }
                    self.input.buffer[self.input.limit() as usize] = 37;
                    self.internals.fix_date_and_time();
                    self.functions
                        .init_randoms(
                            Scaled(
                                self.internals.sys_time + self.internals.sys_day * 65536,
                            ),
                        );
                    if self.errors.interaction == BATCH_MODE {
                        self.printer.selector = NO_PRINT;
                    } else {
                        self.printer.selector = TERM_ONLY;
                    };
                    if self.input.loc() < self.input.limit() {
                        if self.input.buffer[self.input.loc() as usize] as i32 != 92 {
                            self.start_input()?;
                        }
                    }
                    self.errors.history = SPOTLESS;
                    if self.commands.start_sym > 0 {
                        self.scanner.cur_sym = self.commands.start_sym;
                        self.back_input()?;
                    }
                    self.main_control()?;
                    self.final_cleanup()?;
                    state = 2;
                }
                2 => {
                    self.close_files_and_terminate()?;
                    state = 3;
                }
                _ => {
                    self.job.ready_already = 0;
                    break 'machine0;
                }
            };
        };
        Ok(())
    }
}
