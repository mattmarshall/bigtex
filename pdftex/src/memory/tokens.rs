//! Token lists.
//!
//! Methods of [`Tex`]:
//!
//! - [`show_token_list`](crate::Tex::show_token_list): The procedure `show_token_list`, which prints a symbolic form of the token list that starts at a given node `p`, illustrates these conventions.
//! - [`token_show`](crate::Tex::token_show): Here’s the way we sometimes want to display a token list, given a pointer to its reference count; the pointer may be null.
//! - [`print_meaning`](crate::Tex::print_meaning): The `print_meaning` subroutine displays `cur_cmd` and `cur_chr` in symbolic form, including the expansion of a macro or mark.
//!
//! # Token lists
//!
//! Part 20 of the book, §317 to §324.
//!
//! ## §317
//!
//! A TeX token is either a character or a control sequence, and it is
//! represented internally in one of two ways: (1) A character whose ASCII
//! code number is `c` and whose command code is `m` is represented as the
//! number `2^8m+c`; the command code is in the range `1<=m<=14`. (2) A control
//! sequence whose [`eqtb`] address is `p` is represented as the number
//! `cs_token_flag+p`. Here `cs_token_flag=` is larger than
//! `2^8m+c`, yet it is small enough that `cs_token_flag+p< max_halfword`;
//! thus, a token fits comfortably in a halfword.
//!
//! A token `t` represents a [`left_brace`] command if and only if
//! `t<left_brace_limit`; it represents a [`right_brace`] command if and only if
//! we have `left_brace_limit<=t<right_brace_limit`; and it represents a [`match`] or
//! [`end_match`] command if and only if `match_token<=t<=end_match_token`.
//! The following definitions take care of these token-oriented constants
//! and a few others.
//!
//! ## §319
//!
//! A token list is a singly linked list of one-word nodes in [`mem`], where
//! each word contains a token and a link. Macro definitions, output-routine
//! definitions, marks, `\write` texts, and a few other things
//! are remembered by TeX in the form
//! of token lists, usually preceded by a node with a reference count in its
//! [`token_ref_count`] field. The token stored in location `p` is called
//! [`info(p)`].
//!
//! Three special commands appear in the token lists of macro definitions.
//! When `m=match`, it means that TeX should scan a parameter
//! for the current macro; when `m=end_match`, it means that parameter
//! matching should end and TeX should start reading the macro text; and
//! when `m=out_param`, it means that TeX should insert parameter
//! number `c` into the text at this point.
//!
//! The enclosing `{` and `}` characters of a macro
//! definition are omitted, but an output routine
//! will be enclosed in braces.
//!
//! Here is an example macro definition that illustrates these conventions.
//! After TeX processes the text
//!
//! ~~~text
//! \def\mac a#1#2 \b {#1\-a ##1#2 #2}
//! ~~~
//!
//! the definition of `\mac` is represented as a token list containing
//!
//! ~~~text
//! \def\,{\hskip2pt}
//! \vbox{\halign{\hfil#\hfil\cr
//! (reference count), |letter|\,\.a, |match|\,\#, |match|\,\#, |spacer|\,\.\ ,
//! \.{\\b}, |end_match|,\cr
//! |out_param|\,1, \.{\\-}, |letter|\,\.a, |spacer|\,\.\ , |mac_param|\,\#,
//! |other_char|\,\.1,\cr
//! |out_param|\,2, |spacer|\,\.\ , |out_param|\,2.\cr}}
//! ~~~
//!
//! The procedure [`scan_toks`] builds such token lists, and [`macro_call`]
//! does the parameter matching.
//!
//! Examples such as
//!
//! ~~~text
//! \def\m{\def\m{a} b}
//! ~~~
//!
//! explain why reference counts would be needed even if TeX had no `\let`
//! operation: When the token list for `\m` is being read, the redefinition of
//! `\m` changes the [`eqtb`] entry before the token list has been fully
//! consumed, so we dare not simply destroy a token list when its
//! control sequence is being redefined.
//!
//! If the parameter-matching part of a definition ends with ‘`#{`’,
//! the corresponding token list will have ‘`{`’ just before the ‘[`end_match`]’
//! and also at the very end. The first ‘`{`’ is used to delimit the parameter; the
//! second one keeps the first from disappearing.
//!
//! ## §322
//!
//! The procedure usually “learns” the character code used for macro
//! parameters by seeing one in a [`match`] command before it runs into any
//! [`out_param`] commands.
//!
//! [`end_match`]: crate::commands::END_MATCH
//! [`eqtb`]: field@crate::equivalents::Equivalents::eqtb
//! [`info(p)`]: crate::memory::Memory::info
//! [`left_brace`]: crate::commands::LEFT_BRACE
//! [`macro_call`]: crate::Tex::macro_call
//! [`match`]: crate::commands::MATCH
//! [`mem`]: field@crate::memory::Memory::mem
//! [`out_param`]: crate::commands::OUT_PARAM
//! [`right_brace`]: crate::commands::RIGHT_BRACE
//! [`scan_toks`]: crate::Tex::scan_toks
//! [`token_ref_count`]: crate::memory::Memory::token_ref_count

use crate::Tex;
use crate::config::{ERROR_LINE, HALF_ERROR_LINE};
use crate::strings::StrNumber;
use crate::memory::Pointer;
use crate::commands::*;

/// `2^8·end_match`.
///
/// §317
pub const END_MATCH_TOKEN: i32 = 3584;

/// `2^8·(left_brace+1)`.
///
/// §317
pub const LEFT_BRACE_LIMIT: i32 = 512;

/// `2^8·match`.
///
/// §317
pub const MATCH_TOKEN: i32 = 3328;

/// `2^8·other_char`.
///
/// §317
pub const OTHER_TOKEN: i32 = 3072;

/// `2^8·end_match+1`.
///
/// §317
pub const PROTECTED_TOKEN: i32 = 3585;

/// `2^8·(right_brace+1)`.
///
/// §317
pub const RIGHT_BRACE_LIMIT: i32 = 768;

/// `2^8·spacer+" "`.
///
/// §317
pub const SPACE_TOKEN: i32 = 2592;

/// # Token lists
///
/// See [`memory::tokens`](crate::memory::tokens).
impl Tex {
    /// The procedure `show_token_list`, which prints a symbolic form of
    /// the token list that starts at a given node `p`, illustrates these
    /// conventions. The token list being displayed should not begin with a reference
    /// count. However, the procedure is intended to be robust, so that if the
    /// memory links are awry or if `p` is not really a pointer to a token list,
    /// nothing catastrophic will happen.
    ///
    /// An additional parameter `q` is also given; this parameter is either null
    /// or it points to a node in the token list where a certain magic computation
    /// takes place that will be explained later. (Basically, `q` is non-null when
    /// we are printing the two-line context information at the time of an error
    /// message; `q` marks the place corresponding to where the second line
    /// should begin.)
    ///
    /// For example, if `p` points to the node containing the first `a` in the
    /// token list above, then `show_token_list` will print the string
    ///
    /// ~~~text
    /// `a#1#2 \b ->#1\-a ##1#2 #2';
    /// ~~~
    ///
    /// and if `q` points to the node containing the second `a`,
    /// the magic computation will be performed just before the second `a` is printed.
    ///
    /// The generation will stop, and ‘`\ETC.`’ will be printed, if the length
    /// of printing exceeds a given limit `l`. Anomalous entries are printed in the
    /// form of control sequences that are not followed by a blank space, e.g.,
    /// ‘`\BAD.`’; this cannot be confused with actual control sequences because
    /// a real control sequence named `BAD` would come out ‘`\BAD`’.
    ///
    /// §320
    pub fn show_token_list(&mut self, mut p: i32, mut q: i32, mut l: i32) {
        let mut m: i32 = 0;
        let mut c: i32 = 0;
        let mut match_chr: i32 = 0;
        let mut n: i32 = 0;
        match_chr = 35;
        n = 48;
        self.printer.tally = 0;
        while p != 0 && self.printer.tally < l {
            if p == q {
                self.printer.first_count = self.printer.tally;
                self.printer.trick_count = self.printer.tally + 1 + ERROR_LINE
                    - HALF_ERROR_LINE;
                if self.printer.trick_count < ERROR_LINE {
                    self.printer.trick_count = ERROR_LINE;
                }
            }
            if p < self.memory.hi_mem_min.0 || p > self.memory.mem_end.0 {
                self.printer
                    .print_esc(StrNumber(316), &mut self.equivalents, &mut self.strings);
                return;
            }
            if self.memory.info(Pointer(p)) >= 4095 {
                self.strings
                    .print_cs(
                        self.memory.info(Pointer(p)) - 4095,
                        &mut self.equivalents,
                        &mut self.printer,
                    );
            } else {
                m = self.memory.info(Pointer(p)) / 256;
                c = self.memory.info(Pointer(p)) % 256;
                if self.memory.info(Pointer(p)) < 0 {
                    self.printer
                        .print_esc(
                            StrNumber(629),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else {
                    match CurCmd(m) {
                        LEFT_BRACE
                        | RIGHT_BRACE
                        | MATH_SHIFT
                        | TAB_MARK
                        | SUP_MARK
                        | CurCmd(SUB_MARK)
                        | SPACER
                        | LETTER
                        | OTHER_CHAR => {
                            self.printer
                                .print(c, &mut self.equivalents, &mut self.strings);
                        }
                        MAC_PARAM => {
                            self.printer
                                .print(c, &mut self.equivalents, &mut self.strings);
                            self.printer
                                .print(c, &mut self.equivalents, &mut self.strings);
                        }
                        CurCmd(OUT_PARAM) => {
                            self.printer
                                .print(match_chr, &mut self.equivalents, &mut self.strings);
                            if c <= 9 {
                                self.printer
                                    .print_char(
                                        c + 48,
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            } else {
                                self.printer
                                    .print_char(33, &mut self.equivalents, &mut self.strings);
                                return;
                            };
                        }
                        CurCmd(MATCH) => {
                            match_chr = c;
                            self.printer
                                .print(c, &mut self.equivalents, &mut self.strings);
                            n += 1;
                            self.printer
                                .print_char(n, &mut self.equivalents, &mut self.strings);
                            if n > 57 {
                                return;
                            }
                        }
                        CurCmd(END_MATCH) => {
                            if c == 0 {
                                self.printer
                                    .print(630, &mut self.equivalents, &mut self.strings);
                            }
                        }
                        _ => {
                            self.printer
                                .print_esc(
                                    StrNumber(629),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                        }
                    };
                };
            };
            p = self.memory.link(Pointer(p)).0;
        }
        if p != 0 {
            self.printer
                .print_esc(StrNumber(423), &mut self.equivalents, &mut self.strings);
        }
    }

    /// Here’s the way we sometimes want to display a token list, given a pointer
    /// to its reference count; the pointer may be null.
    ///
    /// §323
    pub fn token_show(&mut self, mut p: Pointer) {
        if p != 0 {
            self.show_token_list(self.memory.link(p).0, 0, 10000000);
        }
    }

    /// The `print_meaning` subroutine displays [`cur_cmd`] and [`cur_chr`] in
    /// symbolic form, including the expansion of a macro or mark.
    ///
    /// §324
    ///
    /// [`cur_chr`]: field@crate::input::Input::cur_chr
    /// [`cur_cmd`]: field@crate::input::Input::cur_cmd
    pub fn print_meaning(&mut self) {
        self.print_cmd_chr(self.input.cur_cmd, self.input.cur_chr);
        if self.input.cur_cmd >= CALL {
            self.printer.print_char(58, &mut self.equivalents, &mut self.strings);
            self.printer.print_ln();
            self.token_show(Pointer(self.input.cur_chr));
        } else if self.input.cur_cmd == TOP_BOT_MARK && self.input.cur_chr < 5 {
            self.printer.print_char(58, &mut self.equivalents, &mut self.strings);
            self.printer.print_ln();
            self.token_show(self.expansion.cur_mark[self.input.cur_chr as usize]);
        }
    }
}
