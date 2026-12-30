//! Iterations.
//!
//! Methods of [`Mf`]:
//!
//! - [`bad_for`](crate::Mf::bad_for): If the expressions that define an arithmetic progression in a `for` loop don’t have known numeric values, the `bad_for` subroutine screams at the user.
//! - [`begin_iteration`](crate::Mf::begin_iteration): Here’s what METAFONT does when `for`, `forsuffixes`, or `forever` has just been scanned. (This code requires slight familiarity with expression-parsing routines that we have not yet discussed; but it seems to belong in the present part of the program, even though the author didn’t write it until later.
//! - [`resume_iteration`](crate::Mf::resume_iteration): The loop text is inserted into METAFONT’s scanning apparatus by the `resume_iteration` routine.
//! - [`stop_iteration`](crate::Mf::stop_iteration): A level of loop control disappears when `resume_iteration` has decided not to resume, or when an `exitif` construction has removed the loop text from the input stack.
//!
//! # Iterations
//!
//! Part 37 of the book, §752 to §765.
//!
//! ## §752
//!
//! To bring our treatment of [`get_x_next`] to a close, we need to consider what
//! METAFONT does when it sees `for`, `forsuffixes`, and `forever`.
//!
//! There’s a global variable [`loop_ptr`] that keeps track of the `for` loops
//! that are currently active. If `loop_ptr=null`, no loops are in progress;
//! otherwise [`info(loop_ptr)`] points to the iterative text of the current
//! (innermost) loop, and [`link(loop_ptr)`] points to the data for any other
//! loops that enclose the current one.
//!
//! A loop-control node also has two other fields, called [`loop_type`] and
//! [`loop_list`], whose contents depend on the type of loop:
//!
//! `loop_type(loop_ptr)=null` means that [`loop_list(loop_ptr)`]
//! points to a list of one-word nodes whose [`info`] fields point to the
//! remaining argument values of a suffix list and expression list.
//!
//! `loop_type(loop_ptr)=void` means that the current loop is
//! ‘`forever`’.
//!
//! `loop_type(loop_ptr)=p>void` means that [`value(p)`],
//! [`step_size(p)`], and [`final_value(p)`] contain the data for an arithmetic
//! progression.
//!
//! In the latter case, `p` points to a “progression node”
//! whose first word is not used. (No value could be stored there because the
//! link field of words in the dynamic memory area cannot be arbitrary.)
//!
//! ## §757
//!
//! We append a special `frozen_repeat_loop` token in place of the
//! ‘`endfor`’ at the end of the loop. This will come through METAFONT’s scanner
//! at the proper time to cause the loop to be repeated.
//!
//! (A user who tries some shenanigan like ‘`for` `…` `let` `endfor`’
//! will be foiled by the [`get_symbol`] routine, which keeps frozen
//! tokens unchanged. Furthermore the `frozen_repeat_loop` is an `outer`
//! token, so it won’t be lost accidentally.)
//!
//! ## §764
//!
//! Now that we know all about loop control, we can finish up
//! the missing portion of [`begin_iteration`] and we’ll be done.
//!
//! The following code is performed after the ‘`=`’ has been scanned in
//! a `for` construction (if `m=expr_base`) or a `forsuffixes` construction
//! (if `m=suffix_base`).
//!
//! [`begin_iteration`]: crate::Mf::begin_iteration
//! [`final_value(p)`]: crate::memory::Memory::final_value
//! [`get_symbol`]: crate::Mf::get_symbol
//! [`get_x_next`]: crate::Mf::get_x_next
//! [`info`]: crate::memory::Memory::info
//! [`info(loop_ptr)`]: crate::memory::Memory::info
//! [`link(loop_ptr)`]: crate::memory::Memory::link
//! [`loop_list`]: crate::memory::Memory::loop_list
//! [`loop_list(loop_ptr)`]: crate::memory::Memory::loop_list
//! [`loop_ptr`]: field@crate::input::loops::Loops::loop_ptr
//! [`loop_type`]: crate::memory::Memory::loop_type
//! [`step_size(p)`]: crate::memory::Memory::step_size
//! [`value(p)`]: crate::memory::Memory::value

use crate::Mf;
use crate::config::MEM_MIN;
use crate::arith::Scaled;
use crate::errors::Exit;
use crate::memory::{Memory, Pointer};
use crate::memory::tokens::TOKEN_NODE_SIZE;
use crate::symbols::commands::{
    ASSIGNMENT, COLON, COMMA, EQUALS, ITERATION, KNOWN, STEP_TOKEN, UNTIL_TOKEN, VACUOUS,
};
use crate::variables::VALUE_NODE_SIZE;
use crate::input::{FOREVER_TEXT, LOOP_TEXT};
use crate::input::lexer::{LOOP_DEFINING, NORMAL};
use crate::input::macros::START_FOREVER;

/// The number of words in a loop control node.
///
/// §752
pub const LOOP_NODE_SIZE: i32 = 2;

/// The number of words in a progression node.
///
/// §752
pub const PROGRESSION_NODE_SIZE: i32 = 4;

/// Iterations.
pub struct Loops {
    /// Top of the loop-control-node stack.
    ///
    /// §752
    pub loop_ptr: Pointer,
}

impl Default for Loops {
    fn default() -> Self {
        Loops { loop_ptr: Pointer(0) }
    }
}

impl Memory {
    /// The type of `for` loop.
    ///
    /// §752
    pub fn loop_type(&self, p: Pointer) -> Pointer {
        self.info(p + 1)
    }

    /// The type of `for` loop.
    ///
    /// §752
    pub fn set_loop_type(&mut self, p: Pointer, v: Pointer) {
        self.set_info(p + 1, v);
    }

    /// The remaining list elements.
    ///
    /// §752
    pub fn loop_list(&self, p: Pointer) -> Pointer {
        self.link(p + 1)
    }

    /// The remaining list elements.
    ///
    /// §752
    pub fn set_loop_list(&mut self, p: Pointer, v: Pointer) {
        self.set_link(p + 1, v);
    }

    /// The step size in an arithmetic progression.
    ///
    /// §752
    pub fn step_size(&self, p: Pointer) -> i32 {
        self.mem[(p + 2).index()].int()
    }

    /// The step size in an arithmetic progression.
    ///
    /// §752
    pub fn set_step_size(&mut self, p: Pointer, v: i32) {
        self.mem[(p + 2).index()].set_int(v);
    }

    /// The final value in an arithmetic progression.
    ///
    /// §752
    pub fn final_value(&self, p: Pointer) -> i32 {
        self.mem[(p + 3).index()].int()
    }

    /// The final value in an arithmetic progression.
    ///
    /// §752
    pub fn set_final_value(&mut self, p: Pointer, v: i32) {
        self.mem[(p + 3).index()].set_int(v);
    }
}

/// # Iterations
///
/// See [`input::loops`](crate::input::loops).
impl Mf {
    /// If the expressions that define an arithmetic progression in
    /// a `for` loop don’t have known numeric values, the `bad_for`
    /// subroutine screams at the user.
    ///
    /// §754
    pub fn bad_for(&mut self, mut s: i32) -> Result<(), Exit> {
        self.disp_err(Pointer(MEM_MIN), 725)?;
        self.print(s);
        self.print(307);
        self.errors.help_ptr = 4;
        self.errors.help_line[3] = 726;
        self.errors.help_line[2] = 727;
        self.errors.help_line[1] = 728;
        self.errors.help_line[0] = 309;
        self.put_get_flush_error(Scaled(0))?;
        Ok(())
    }

    /// Here’s what METAFONT does when `for`, `forsuffixes`, or `forever`
    /// has just been scanned. (This code requires slight familiarity with
    /// expression-parsing routines that we have not yet discussed; but it seems
    /// to belong in the present part of the program, even though the author
    /// didn’t write it until later. The reader may wish to come back to it.)
    ///
    /// §755
    pub fn begin_iteration(&mut self) -> Result<(), Exit> {
        let mut m: i32 = 0;
        let mut n: i32 = 0;
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut s: Pointer = Pointer(0);
        let mut pp: Pointer = Pointer(0);
        'l40: {
            m = self.scanner.cur_mod;
            n = self.scanner.cur_sym.0;
            s = self.get_node(LOOP_NODE_SIZE)?;
            if m == START_FOREVER {
                self.memory.set_loop_type(s, Pointer(1));
                p = Pointer(MEM_MIN);
                self.get_x_next()?;
                break 'l40;
            }
            self.get_symbol()?;
            p = self.get_node(TOKEN_NODE_SIZE)?;
            self.memory.set_info(p, self.scanner.cur_sym);
            self.memory.set_value(p, m);
            self.get_x_next()?;
            if self.scanner.cur_cmd != EQUALS && self.scanner.cur_cmd != ASSIGNMENT {
                self.missing_err(61);
                self.errors.help_ptr = 3;
                self.errors.help_line[2] = 729;
                self.errors.help_line[1] = 672;
                self.errors.help_line[0] = 730;
                self.back_error()?;
            }
            self.memory.set_loop_type(s, Pointer(MEM_MIN));
            q = s + 1;
            self.memory.set_link(q, Pointer(MEM_MIN));
            'l30: loop {
                'l22: {
                    self.get_x_next()?;
                    if m != 2370 {
                        self.scan_suffix()?;
                    } else {
                        if self.scanner.cur_cmd >= COLON {
                            if self.scanner.cur_cmd <= COMMA {
                                break 'l22;
                            }
                        }
                        self.scan_expression()?;
                        if self.scanner.cur_cmd == STEP_TOKEN {
                            if q == s + 1 {
                                if self.parser.cur_type != KNOWN {
                                    self.bad_for(736)?;
                                }
                                pp = self.get_node(PROGRESSION_NODE_SIZE)?;
                                self.memory.set_value(pp, self.parser.cur_exp);
                                self.get_x_next()?;
                                self.scan_expression()?;
                                if self.parser.cur_type != KNOWN {
                                    self.bad_for(737)?;
                                }
                                self.memory.set_step_size(pp, self.parser.cur_exp);
                                if self.scanner.cur_cmd != UNTIL_TOKEN {
                                    self.missing_err(490);
                                    self.errors.help_ptr = 2;
                                    self.errors.help_line[1] = 738;
                                    self.errors.help_line[0] = 739;
                                    self.back_error()?;
                                }
                                self.get_x_next()?;
                                self.scan_expression()?;
                                if self.parser.cur_type != KNOWN {
                                    self.bad_for(740)?;
                                }
                                self.memory.set_final_value(pp, self.parser.cur_exp);
                                self.memory.set_loop_type(s, pp);
                                break 'l30;
                            }
                        }
                        self.parser.cur_exp = self.stash_cur_exp()?.0;
                    };
                    let t1 = self.get_avail()?;
                    self.memory.set_link(q, t1);
                    q = self.memory.link(q);
                    self.memory.set_info(q, Pointer(self.parser.cur_exp));
                    self.parser.cur_type = VACUOUS;
                };
                if self.scanner.cur_cmd != COMMA {
                    break;
                }
            };
        };
        if self.scanner.cur_cmd != COLON {
            self.missing_err(58);
            self.errors.help_ptr = 3;
            self.errors.help_line[2] = 731;
            self.errors.help_line[1] = 732;
            self.errors.help_line[0] = 733;
            self.back_error()?;
        }
        q = self.get_avail()?;
        self.memory.set_info(q, Pointer(2358));
        self.scanner.scanner_status = LOOP_DEFINING;
        self.scanner.warning_info = n;
        let t0 = self.scan_toks(ITERATION, p, q, 0)?;
        self.memory.set_info(s, t0);
        self.scanner.scanner_status = NORMAL;
        self.memory.set_link(s, self.loops.loop_ptr);
        self.loops.loop_ptr = s;
        self.resume_iteration()?;
        Ok(())
    }

    /// The loop text is inserted into METAFONT’s scanning apparatus by the
    /// `resume_iteration` routine.
    ///
    /// §760
    pub fn resume_iteration(&mut self) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        'l45: {
            p = self.memory.loop_type(self.loops.loop_ptr);
            if p > 1 {
                self.parser.cur_exp = self.memory.value(p);
                if self.memory.step_size(p) > 0
                    && self.parser.cur_exp > self.memory.final_value(p)
                    || self.memory.step_size(p) < 0
                        && self.parser.cur_exp < self.memory.final_value(p)
                {
                    break 'l45;
                }
                self.parser.cur_type = KNOWN;
                q = self.stash_cur_exp()?;
                self.memory.set_value(p, self.parser.cur_exp + self.memory.step_size(p));
            } else if p < 1 {
                p = self.memory.loop_list(self.loops.loop_ptr);
                if p == MEM_MIN {
                    break 'l45;
                }
                self.memory.set_loop_list(self.loops.loop_ptr, self.memory.link(p));
                q = self.memory.info(p);
                self.memory.set_link(p, self.memory.avail);
                self.memory.avail = p;
            } else {
                self.input
                    .begin_token_list(
                        self.memory.info(self.loops.loop_ptr),
                        FOREVER_TEXT,
                    )?;
                return Ok(());
            };
            self.input
                .begin_token_list(self.memory.info(self.loops.loop_ptr), LOOP_TEXT)?;
            self.input.stack_argument(q)?;
            if self.internals.internal[6] > 65536 {
                self.internals.begin_diagnostic(&mut self.errors, &mut self.printer);
                self.print_nl(735);
                if q != MEM_MIN && self.memory.link(q) == 1 {
                    self.print_exp(q, 1)?;
                } else {
                    self.show_token_list(q.0, MEM_MIN, 50, 0)?;
                };
                self.print_char(125);
                self.end_diagnostic(false);
            }
            return Ok(());
        };
        self.stop_iteration()?;
        Ok(())
    }

    /// A level of loop control disappears when [`resume_iteration`] has decided
    /// not to resume, or when an `exitif` construction has removed the loop text
    /// from the input stack.
    ///
    /// §763
    ///
    /// [`resume_iteration`]: crate::Mf::resume_iteration
    pub fn stop_iteration(&mut self) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        p = self.memory.loop_type(self.loops.loop_ptr);
        if p > 1 {
            self.memory.free_node(p, PROGRESSION_NODE_SIZE);
        } else if p < 1 {
            q = self.memory.loop_list(self.loops.loop_ptr);
            while q != MEM_MIN {
                p = self.memory.info(q);
                if p != MEM_MIN {
                    if self.memory.link(p) == 1 {
                        self.recycle_value(p)?;
                        self.memory.free_node(p, VALUE_NODE_SIZE);
                    } else {
                        self.flush_token_list(p)?;
                    };
                }
                p = q;
                q = self.memory.link(q);
                self.memory.set_link(p, self.memory.avail);
                self.memory.avail = p;
            }
        }
        p = self.loops.loop_ptr;
        self.loops.loop_ptr = self.memory.link(p);
        self.flush_token_list(self.memory.info(p))?;
        self.memory.free_node(p, LOOP_NODE_SIZE);
        Ok(())
    }
}
