//! Part 15: Implementing the productions
//!
//! # §144
//!
//! When Pascal text is to be processed with the grammar above, we put its
//! initial scraps `s_1…s_n` into two arrays `cat[1..n]` and `trans[1..n]`.
//! The value of `cat[k]` is simply a category code from the list above; the
//! value of `trans[k]` is a text pointer, i.e., an index into `tok_start`.
//! Our production rules have the nice property that the right-hand side is never
//! longer than the left-hand side. Therefore it is convenient to use sequential
//! allocation for the current sequence of scraps. Five pointers are used to
//! manage the parsing:
//!
//! - `pp` (the parsing pointer) is such that we are trying to match
//! the category codes `cat[pp]cat[pp+1]``…` to the left-hand sides
//! of productions.
//!
//! - `scrap_base`, `lo_ptr`, `hi_ptr`, and `scrap_ptr` are such that
//! the current sequence of scraps appears in positions `scrap_base` through
//! `lo_ptr` and `hi_ptr` through `scrap_ptr`, inclusive, in the `cat` and
//! `trans` arrays. Scraps located between `scrap_base` and `lo_ptr` have
//! been examined, while those in positions `>=hi_ptr` have not yet been
//! looked at by the parsing process.
//!
//! Initially `scrap_ptr` is set to the position of the final
//! scrap to be parsed, and it doesn’t change its value. The parsing process
//! makes sure that `lo_ptr>=pp+3`, since productions have as many as four terms,
//! by moving scraps from `hi_ptr` to `lo_ptr`. If there are
//! fewer than `pp+3` scraps left, the positions up to `pp+3` are filled with
//! blanks that will not match in any productions. Parsing stops when
//! `pp=lo_ptr+1` and `hi_ptr=scrap_ptr+1`.
//!
//! The `trans` array elements are declared to be of type `0..10239` instead
//! of type `text_pointer`, because the final sorting phase of `WEAVE`
//! uses this array to contain elements of type `name_pointer`. Both
//! of these types are subranges of `0..10239`.
//!
//! # §146
//!
//! Token lists in `tok_mem` are composed of the following kinds of
//! items for TeX output.
//!
//! - ASCII codes and special codes like `force` and
//! `math_rel` represent themselves;
//!
//! - `id_flag+p` represents `\\{identifier $p$}`;
//!
//! - `res_flag+p` represents `\&{identifier $p$}`;
//!
//! - `mod_flag+p` represents module name `p`;
//!
//! - `tok_flag+p` represents token list number `p`;
//!
//! - `inner_tok_flag+p` represents token list number `p`, to be
//! translated without line-break controls.
//!
//! # §148
//!
//! The production rules listed above are embedded directly into the `WEAVE`
//! program, since it is easier to do this than to write an interpretive system
//! that would handle production systems in general. Several macros are defined
//! here so that the program for each production is fairly short.
//!
//! All of our productions conform to the general notion that some `k`
//! consecutive scraps starting at some position `j` are to be replaced by a
//! single scrap of some category `c` whose translation is composed from the
//! translations of the disappearing scraps. After this production has been
//! applied, the production pointer `pp` should change by an amount `d`. Such
//! a production can be represented by the quadruple `(j,k,c,d)`. For example,
//! the production ‘`simpmath` `⇒` `math`’ would be represented by
//! ‘`(pp,2,math,-1)`’; in this case the pointer `pp` should decrease by 1
//! after the production has been applied, because some productions with
//! `math` in their second positions might now match, but no productions have
//! `math` in the third or fourth position of their left-hand sides. Note that
//! the value of `d` is determined by the whole collection of productions, not
//! by an individual one. Consider the further example
//! ‘`var_headmathcolon` `⇒` `var_headintro`’, which is represented by
//! ‘`(pp+1,2,intro,+1)`’; the `+1` here is deduced by looking at the
//! grammar and seeing that no matches could possibly occur at positions `<=pp`
//! after this production has been applied. The determination of `d` has been
//! done by hand in each case, based on the full set of productions but not on
//! the grammar of Pascal or on the rules for constructing the initial
//! scraps.
//!
//! We also attach a serial number to each production, so that additional
//! information is available when debugging. For example, the program below
//! contains the statement ‘`reduce(pp+1,2,intro,+1)(52)`’ when it implements
//! the production just mentioned.
//!
//! Before calling `reduce`, the program should have appended the tokens of
//! the new translation to the `tok_mem` array. We commonly want to append
//! copies of several existing translations, and macros are defined to
//! simplify these common cases. For example, `app2(pp)` will append the
//! translations of two consecutive scraps, `trans[pp]` and `trans[pp+1]`, to
//! the current token list. If the entire new translation is formed in this
//! way, we write ‘`squash(j,k,c,d)`’ instead of ‘`reduce(j,k,c,d)`’. For
//! example, ‘`squash(pp,2,math,-1)`’ is an abbreviation for ‘`app2(pp); reduce(pp,2,math,-1)`’.
//!
//! The code below is an exact translation of the production rules into
//! Pascal, using such macros, and the reader should have no difficulty
//! understanding the format by comparing the code with the symbolic
//! productions as they were listed earlier.
//!
//! *Caution:* The macros `app`, `app1`, `app2`, and `app3` are
//! sequences of statements that are not enclosed with `begin` and `end`,
//! because such delimiters would make the Pascal program much longer. This
//! means that it is necessary to write `begin` and `end` explicitly when such
//! a macro is used as a single statement. Several mysterious bugs in the
//! original programming of `WEAVE` were caused by a failure to remember
//! this fact.  Next time the author will know better.
//!
//! # §149
//!
//! Let us consider the big case statement for productions now, before looking
//! at its context. We want to design the program so that this case statement
//! works, so we might as well not keep ourselves in suspense about exactly what
//! code needs to be provided with a proper environment.
//!
//! The code here is more complicated than it need be, since some popular
//! Pascal compilers are unable to deal with procedures that contain a lot
//! of program text. The `translate` procedure, which incorporates the `case`
//! statement here, would become too long for those compilers if we did
//! not do something to split the cases into parts. Therefore
//! a separate procedure called `five_cases` has been introduced.
//! This auxiliary procedure contains approximately half of the program text
//! that `translate` would otherwise have had. There’s also a procedure
//! called `alpha_cases`, which turned out to be necessary because the best
//! two-way split wasn’t good enough. The procedure could be split further
//! in an analogous manner, but the present scheme works on all compilers
//! known to the author.
//!
//! # §151
//!
//! Now comes the code that tries to match each production starting
//! with a particular type of scrap. Whenever a match is discovered,
//! the `squash` or `reduce` macro will cause the appropriate action
//! to be performed, followed by `goto found`.
//!
//! # §171
//!
//! The ‘`freeze_text`’ macro is used to give official status to a token list.
//! Before saying `freeze_text`, items are appended to the current token list,
//! and we know that the eventual number of this token list will be the current
//! value of `text_ptr`. But no list of that number really exists as yet,
//! because no ending point for the current list has been
//! stored in the `tok_start` array. After saying `freeze_text`, the
//! old current token list becomes legitimate, and its number is the current
//! value of `text_ptr-1` since `text_ptr` has been increased. The new
//! current token list is empty and ready to be appended to.
//! Note that `freeze_text` does not check to see that `text_ptr` hasn’t gotten
//! too large, since it is assumed that this test was done beforehand.
//!
//! # §175
//!
//! Here now is the code that applies productions as long as possible. It
//! requires two local labels (`found` and `done`), as well as a local
//! variable (`i`).
//!
//! # §176
//!
//! If we get to the end of the scrap list, category codes equal to zero are
//! stored, since zero does not match anything in a production.
//!
//! # §177
//!
//! If `WEAVE` is being run in debugging mode, the production numbers and
//! current stack categories will be printed out when `tracing` is set to 2;
//! a sequence of two or more irreducible scraps will be printed out when
//! `tracing` is set to 1.
//!
//! # §178
//!
//! The `prod` procedure is called in debugging mode just after `reduce` or
//! `squash`; its parameter is the number of the production that has just
//! been applied.
//!
//! # §180
//!
//! If the initial sequence of scraps does not reduce to a single scrap,
//! we concatenate the translations of all remaining scraps, separated by
//! blank spaces, with dollar signs surrounding the translations of `math`
//! scraps.
use super::*;
/// Signifies an identifier.
///
/// §146
pub const ID_FLAG: i32 = 10240;
/// Signifies a module name.
///
/// §146
pub const MOD_FLAG: i32 = 30720;
/// Signifies a reserved word.
///
/// §146
pub const RES_FLAG: i32 = 20480;
impl Weave {
    /// The ‘`reduce`’ macro used in our code for productions actually calls on
    /// a procedure named ‘`red`’, which makes the appropriate changes to the
    /// scrap list.
    ///
    /// §172
    pub fn red(&mut self, mut j: i32, mut k: i32, mut c: i32, mut d: i32) {
        let mut i: i32 = 0;
        self.cat[j as usize] = c as u8;
        self.trans[j as usize] = self.text_ptr as u16;
        self.text_ptr += 1;
        self.tok_start[self.text_ptr as usize] = self.tok_ptr as u16;
        if k > 1 {
            for i0 in j + k..=self.lo_ptr {
                i = i0;
                self.cat[(i - k + 1) as usize] = self.cat[i as usize] as i32 as u8;
                self.trans[(i - k + 1) as usize] = self.trans[i as usize] as i32
                    as u16;
            }
            self.lo_ptr = self.lo_ptr - k + 1;
        }
        if self.pp + d >= self.scrap_base {
            self.pp += d;
        } else {
            self.pp = self.scrap_base;
        };
    }
    /// Similarly, the ‘`squash`’ macro invokes a procedure called ‘`sq`’. This
    /// procedure takes advantage of the simplification that occurs when `k=1`.
    ///
    /// §174
    pub fn sq(&mut self, mut j: i32, mut k: i32, mut c: i32, mut d: i32) {
        let mut i: i32 = 0;
        if k == 1 {
            self.cat[j as usize] = c as u8;
            if self.pp + d >= self.scrap_base {
                self.pp += d;
            } else {
                self.pp = self.scrap_base;
            };
        } else {
            for i0 in j..=j + k - 1 {
                i = i0;
                self.tok_mem[self.tok_ptr as usize] = (40960
                    + self.trans[i as usize] as i32) as u16;
                self.tok_ptr += 1;
            }
            self.red(j, k, c, d);
        };
    }
    /// Handles almost half of the syntax.
    ///
    /// Here are the procedures that need to be present for the reason just
    /// explained.
    ///
    /// §150
    pub fn five_cases(&mut self) {
        match self.cat[self.pp as usize] as i32 {
            BEGINNING => {
                if self.cat[(self.pp + 1) as usize] as i32 == CLOSE {
                    if self.cat[(self.pp + 2) as usize] as i32 == TERMINATOR
                        || self.cat[(self.pp + 2) as usize] as i32 == STMT
                    {
                        self.sq(self.pp, 3, STMT, -2);
                        return;
                    }
                } else if self.cat[(self.pp + 1) as usize] as i32 == STMT {
                    self.tok_mem[self.tok_ptr as usize] = (40960
                        + self.trans[self.pp as usize] as i32) as u16;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = BREAK_SPACE as u16;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = (40960
                        + self.trans[(self.pp + 1) as usize] as i32) as u16;
                    self.tok_ptr += 1;
                    self.red(self.pp, 2, BEGINNING, -1);
                    return;
                }
            }
            INTRO => {
                if self.cat[(self.pp + 1) as usize] as i32 == STMT {
                    self.tok_mem[self.tok_ptr as usize] = (40960
                        + self.trans[self.pp as usize] as i32) as u16;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = 32;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = OPT as u16;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = 55;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = CANCEL as u16;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = (40960
                        + self.trans[(self.pp + 1) as usize] as i32) as u16;
                    self.tok_ptr += 1;
                    self.red(self.pp, 2, STMT, -2);
                    return;
                }
            }
            MATH => {
                if self.cat[(self.pp + 1) as usize] as i32 == CLOSE {
                    self.tok_mem[self.tok_ptr as usize] = 36;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = (40960
                        + self.trans[self.pp as usize] as i32) as u16;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = 36;
                    self.tok_ptr += 1;
                    self.red(self.pp, 1, STMT, -2);
                    return;
                } else if self.cat[(self.pp + 1) as usize] as i32 == COLON {
                    self.tok_mem[self.tok_ptr as usize] = FORCE as u16;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = BACKUP as u16;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = 36;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = (40960
                        + self.trans[self.pp as usize] as i32) as u16;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = 36;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = (40960
                        + self.trans[(self.pp + 1) as usize] as i32) as u16;
                    self.tok_ptr += 1;
                    self.red(self.pp, 2, INTRO, -3);
                    return;
                } else if self.cat[(self.pp + 1) as usize] as i32 == MATH {
                    self.sq(self.pp, 2, MATH, -1);
                    return;
                } else if self.cat[(self.pp + 1) as usize] as i32 == SIMP {
                    self.sq(self.pp, 2, MATH, -1);
                    return;
                } else if self.cat[(self.pp + 1) as usize] as i32 == STMT {
                    self.tok_mem[self.tok_ptr as usize] = 36;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = (40960
                        + self.trans[self.pp as usize] as i32) as u16;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = 36;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = INDENT as u16;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = BREAK_SPACE as u16;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = (40960
                        + self.trans[(self.pp + 1) as usize] as i32) as u16;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = CANCEL as u16;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = OUTDENT as u16;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = FORCE as u16;
                    self.tok_ptr += 1;
                    self.red(self.pp, 2, STMT, -2);
                    return;
                } else if self.cat[(self.pp + 1) as usize] as i32 == TERMINATOR {
                    self.tok_mem[self.tok_ptr as usize] = 36;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = (40960
                        + self.trans[self.pp as usize] as i32) as u16;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = 36;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = (40960
                        + self.trans[(self.pp + 1) as usize] as i32) as u16;
                    self.tok_ptr += 1;
                    self.red(self.pp, 2, STMT, -2);
                    return;
                }
            }
            OPEN => {
                if self.cat[(self.pp + 1) as usize] as i32 == CASE_HEAD
                    && self.cat[(self.pp + 2) as usize] as i32 == CLOSE
                {
                    self.tok_mem[self.tok_ptr as usize] = (40960
                        + self.trans[self.pp as usize] as i32) as u16;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = 36;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = CANCEL as u16;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = (40960
                        + self.trans[(self.pp + 1) as usize] as i32) as u16;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = CANCEL as u16;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = OUTDENT as u16;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = 36;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = (40960
                        + self.trans[(self.pp + 2) as usize] as i32) as u16;
                    self.tok_ptr += 1;
                    self.red(self.pp, 3, MATH, -1);
                    return;
                } else if self.cat[(self.pp + 1) as usize] as i32 == CLOSE {
                    self.tok_mem[self.tok_ptr as usize] = (40960
                        + self.trans[self.pp as usize] as i32) as u16;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = 92;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = 44;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = (40960
                        + self.trans[(self.pp + 1) as usize] as i32) as u16;
                    self.tok_ptr += 1;
                    self.red(self.pp, 2, MATH, -1);
                    return;
                } else if self.cat[(self.pp + 1) as usize] as i32 == MATH {
                    if self.cat[(self.pp + 2) as usize] as i32 == CASE_HEAD
                        && self.cat[(self.pp + 3) as usize] as i32 == CLOSE
                    {
                        self.tok_mem[self.tok_ptr as usize] = (40960
                            + self.trans[self.pp as usize] as i32) as u16;
                        self.tok_ptr += 1;
                        self.tok_mem[self.tok_ptr as usize] = (40960
                            + self.trans[(self.pp + 1) as usize] as i32) as u16;
                        self.tok_ptr += 1;
                        self.tok_mem[self.tok_ptr as usize] = 36;
                        self.tok_ptr += 1;
                        self.tok_mem[self.tok_ptr as usize] = CANCEL as u16;
                        self.tok_ptr += 1;
                        self.tok_mem[self.tok_ptr as usize] = (40960
                            + self.trans[(self.pp + 2) as usize] as i32) as u16;
                        self.tok_ptr += 1;
                        self.tok_mem[self.tok_ptr as usize] = CANCEL as u16;
                        self.tok_ptr += 1;
                        self.tok_mem[self.tok_ptr as usize] = OUTDENT as u16;
                        self.tok_ptr += 1;
                        self.tok_mem[self.tok_ptr as usize] = 36;
                        self.tok_ptr += 1;
                        self.tok_mem[self.tok_ptr as usize] = (40960
                            + self.trans[(self.pp + 3) as usize] as i32) as u16;
                        self.tok_ptr += 1;
                        self.red(self.pp, 4, MATH, -1);
                        return;
                    } else if self.cat[(self.pp + 2) as usize] as i32 == CLOSE {
                        self.sq(self.pp, 3, MATH, -1);
                        return;
                    } else if self.cat[(self.pp + 2) as usize] as i32 == COLON {
                        self.sq(self.pp + 1, 2, MATH, 0);
                        return;
                    } else if self.cat[(self.pp + 2) as usize] as i32 == PROC {
                        if self.cat[(self.pp + 3) as usize] as i32 == INTRO {
                            self.tok_mem[self.tok_ptr as usize] = (40960
                                + self.trans[(self.pp + 1) as usize] as i32) as u16;
                            self.tok_ptr += 1;
                            self.tok_mem[self.tok_ptr as usize] = MATH_OP as u16;
                            self.tok_ptr += 1;
                            self.tok_mem[self.tok_ptr as usize] = CANCEL as u16;
                            self.tok_ptr += 1;
                            self.tok_mem[self.tok_ptr as usize] = (40960
                                + self.trans[(self.pp + 2) as usize] as i32) as u16;
                            self.tok_ptr += 1;
                            self.tok_mem[self.tok_ptr as usize] = 125;
                            self.tok_ptr += 1;
                            self.red(self.pp + 1, 3, MATH, 0);
                            return;
                        }
                    } else if self.cat[(self.pp + 2) as usize] as i32 == SEMI {
                        self.tok_mem[self.tok_ptr as usize] = (40960
                            + self.trans[(self.pp + 1) as usize] as i32) as u16;
                        self.tok_ptr += 1;
                        self.tok_mem[self.tok_ptr as usize] = (40960
                            + self.trans[(self.pp + 2) as usize] as i32) as u16;
                        self.tok_ptr += 1;
                        self.tok_mem[self.tok_ptr as usize] = 92;
                        self.tok_ptr += 1;
                        self.tok_mem[self.tok_ptr as usize] = 44;
                        self.tok_ptr += 1;
                        self.tok_mem[self.tok_ptr as usize] = OPT as u16;
                        self.tok_ptr += 1;
                        self.tok_mem[self.tok_ptr as usize] = 53;
                        self.tok_ptr += 1;
                        self.red(self.pp + 1, 2, MATH, 0);
                        return;
                    } else if self.cat[(self.pp + 2) as usize] as i32 == VAR_HEAD {
                        if self.cat[(self.pp + 3) as usize] as i32 == INTRO {
                            self.tok_mem[self.tok_ptr as usize] = (40960
                                + self.trans[(self.pp + 1) as usize] as i32) as u16;
                            self.tok_ptr += 1;
                            self.tok_mem[self.tok_ptr as usize] = MATH_OP as u16;
                            self.tok_ptr += 1;
                            self.tok_mem[self.tok_ptr as usize] = CANCEL as u16;
                            self.tok_ptr += 1;
                            self.tok_mem[self.tok_ptr as usize] = (40960
                                + self.trans[(self.pp + 2) as usize] as i32) as u16;
                            self.tok_ptr += 1;
                            self.tok_mem[self.tok_ptr as usize] = 125;
                            self.tok_ptr += 1;
                            self.red(self.pp + 1, 3, MATH, 0);
                            return;
                        }
                    }
                } else if self.cat[(self.pp + 1) as usize] as i32 == PROC {
                    if self.cat[(self.pp + 2) as usize] as i32 == INTRO {
                        self.tok_mem[self.tok_ptr as usize] = MATH_OP as u16;
                        self.tok_ptr += 1;
                        self.tok_mem[self.tok_ptr as usize] = CANCEL as u16;
                        self.tok_ptr += 1;
                        self.tok_mem[self.tok_ptr as usize] = (40960
                            + self.trans[(self.pp + 1) as usize] as i32) as u16;
                        self.tok_ptr += 1;
                        self.tok_mem[self.tok_ptr as usize] = 125;
                        self.tok_ptr += 1;
                        self.red(self.pp + 1, 2, MATH, 0);
                        return;
                    }
                } else if self.cat[(self.pp + 1) as usize] as i32 == SIMP {
                    self.sq(self.pp + 1, 1, MATH, 0);
                    return;
                } else if self.cat[(self.pp + 1) as usize] as i32 == STMT
                    && self.cat[(self.pp + 2) as usize] as i32 == CLOSE
                {
                    self.tok_mem[self.tok_ptr as usize] = (40960
                        + self.trans[self.pp as usize] as i32) as u16;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = 36;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = CANCEL as u16;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = (40960
                        + self.trans[(self.pp + 1) as usize] as i32) as u16;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = CANCEL as u16;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = 36;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = (40960
                        + self.trans[(self.pp + 2) as usize] as i32) as u16;
                    self.tok_ptr += 1;
                    self.red(self.pp, 3, MATH, -1);
                    return;
                } else if self.cat[(self.pp + 1) as usize] as i32 == VAR_HEAD {
                    if self.cat[(self.pp + 2) as usize] as i32 == INTRO {
                        self.tok_mem[self.tok_ptr as usize] = MATH_OP as u16;
                        self.tok_ptr += 1;
                        self.tok_mem[self.tok_ptr as usize] = CANCEL as u16;
                        self.tok_ptr += 1;
                        self.tok_mem[self.tok_ptr as usize] = (40960
                            + self.trans[(self.pp + 1) as usize] as i32) as u16;
                        self.tok_ptr += 1;
                        self.tok_mem[self.tok_ptr as usize] = 125;
                        self.tok_ptr += 1;
                        self.red(self.pp + 1, 2, MATH, 0);
                        return;
                    }
                }
            }
            SIMP => {
                if self.cat[(self.pp + 1) as usize] as i32 == CLOSE {
                    self.sq(self.pp, 1, STMT, -2);
                    return;
                } else if self.cat[(self.pp + 1) as usize] as i32 == COLON {
                    self.tok_mem[self.tok_ptr as usize] = FORCE as u16;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = BACKUP as u16;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = (40960
                        + self.trans[self.pp as usize] as i32) as u16;
                    self.tok_ptr += 1;
                    self.tok_mem[self.tok_ptr as usize] = (40960
                        + self.trans[(self.pp + 1) as usize] as i32) as u16;
                    self.tok_ptr += 1;
                    self.red(self.pp, 2, INTRO, -3);
                    return;
                } else if self.cat[(self.pp + 1) as usize] as i32 == MATH {
                    self.sq(self.pp, 2, MATH, -1);
                    return;
                } else if self.cat[(self.pp + 1) as usize] as i32 == MOD_SCRAP {
                    self.sq(self.pp, 2, MOD_SCRAP, 0);
                    return;
                } else if self.cat[(self.pp + 1) as usize] as i32 == SIMP {
                    self.sq(self.pp, 2, SIMP, -2);
                    return;
                } else if self.cat[(self.pp + 1) as usize] as i32 == TERMINATOR {
                    self.sq(self.pp, 2, STMT, -2);
                    return;
                }
            }
            _ => {}
        };
        self.pp += 1;
    }
    /// §150
    pub fn alpha_cases(&mut self) {
        if self.cat[(self.pp + 1) as usize] as i32 == MATH {
            if self.cat[(self.pp + 2) as usize] as i32 == COLON {
                self.sq(self.pp + 1, 2, MATH, 0);
                return;
            } else if self.cat[(self.pp + 2) as usize] as i32 == OMEGA {
                self.tok_mem[self.tok_ptr as usize] = (40960
                    + self.trans[self.pp as usize] as i32) as u16;
                self.tok_ptr += 1;
                self.tok_mem[self.tok_ptr as usize] = 32;
                self.tok_ptr += 1;
                self.tok_mem[self.tok_ptr as usize] = 36;
                self.tok_ptr += 1;
                self.tok_mem[self.tok_ptr as usize] = (40960
                    + self.trans[(self.pp + 1) as usize] as i32) as u16;
                self.tok_ptr += 1;
                self.tok_mem[self.tok_ptr as usize] = 36;
                self.tok_ptr += 1;
                self.tok_mem[self.tok_ptr as usize] = 32;
                self.tok_ptr += 1;
                self.tok_mem[self.tok_ptr as usize] = INDENT as u16;
                self.tok_ptr += 1;
                self.tok_mem[self.tok_ptr as usize] = (40960
                    + self.trans[(self.pp + 2) as usize] as i32) as u16;
                self.tok_ptr += 1;
                self.red(self.pp, 3, CLAUSE, -2);
                return;
            }
        } else if self.cat[(self.pp + 1) as usize] as i32 == OMEGA {
            self.tok_mem[self.tok_ptr as usize] = (40960
                + self.trans[self.pp as usize] as i32) as u16;
            self.tok_ptr += 1;
            self.tok_mem[self.tok_ptr as usize] = 32;
            self.tok_ptr += 1;
            self.tok_mem[self.tok_ptr as usize] = INDENT as u16;
            self.tok_ptr += 1;
            self.tok_mem[self.tok_ptr as usize] = (40960
                + self.trans[(self.pp + 1) as usize] as i32) as u16;
            self.tok_ptr += 1;
            self.red(self.pp, 2, CLAUSE, -2);
            return;
        } else if self.cat[(self.pp + 1) as usize] as i32 == SIMP {
            self.sq(self.pp + 1, 1, MATH, 0);
            return;
        }
        self.pp += 1;
    }
    /// Converts a sequence of scraps.
    ///
    /// The `translate` function assumes that scraps have been stored in
    /// positions `scrap_base` through `scrap_ptr` of `cat` and `trans`. It
    /// appends a `terminator` scrap and begins to apply productions as much as
    /// possible. The result is a token list containing the translation of
    /// the given sequence of scraps.
    ///
    /// After calling `translate`, we will have `text_ptr+3<=max_texts` and
    /// `tok_ptr+6<=max_toks`, so it will be possible to create up to three token
    /// lists with up to six tokens without checking for overflow. Before calling
    /// `translate`, we should have `text_ptr<max_texts` and `scrap_ptr<max_scraps`,
    /// since `translate` might add a new text and a new scrap before it checks
    /// for overflow.
    ///
    /// §179
    pub fn translate(&mut self) -> i32 {
        let mut ret: i32 = 0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        self.pp = self.scrap_base;
        self.lo_ptr = self.pp - 1;
        self.hi_ptr = self.pp;
        'l30: loop {
            if self.lo_ptr < self.pp + 3 {
                loop {
                    if self.hi_ptr <= self.scrap_ptr {
                        self.lo_ptr += 1;
                        self.cat[self.lo_ptr as usize] = self
                            .cat[self.hi_ptr as usize] as i32 as u8;
                        self.trans[self.lo_ptr as usize] = self
                            .trans[self.hi_ptr as usize] as i32 as u16;
                        self.hi_ptr += 1;
                    }
                    if self.hi_ptr > self.scrap_ptr || self.lo_ptr == self.pp + 3 {
                        break;
                    }
                };
                for i1 in self.lo_ptr + 1..=self.pp + 3 {
                    i = i1;
                    self.cat[i as usize] = 0;
                }
            }
            if self.tok_ptr + 8 > MAX_TOKS || self.text_ptr + 4 > MAX_TEXTS {
                self.term_out.write_ln();
                self.term_out.write_text(b"! Sorry, ");
                self.term_out.write_text(b"token/text");
                self.term_out.write_text(b" capacity exceeded");
                self.error();
                self.history = FATAL_MESSAGE;
                self.jump_out();
            }
            if self.pp > self.lo_ptr {
                break 'l30;
            }
            if self.cat[self.pp as usize] as i32 <= ALPHA {
                if (self.cat[self.pp as usize] as i32) < ALPHA {
                    self.five_cases();
                } else {
                    self.alpha_cases();
                };
            } else {
                'l31: {
                    match self.cat[self.pp as usize] as i32 {
                        CASE_HEAD => {
                            if self.cat[(self.pp + 1) as usize] as i32 == CASEY {
                                if self.cat[(self.pp + 2) as usize] as i32 == CLAUSE {
                                    self.tok_mem[self.tok_ptr as usize] = (40960
                                        + self.trans[self.pp as usize] as i32) as u16;
                                    self.tok_ptr += 1;
                                    self.tok_mem[self.tok_ptr as usize] = OUTDENT as u16;
                                    self.tok_ptr += 1;
                                    self.tok_mem[self.tok_ptr as usize] = (40960
                                        + self.trans[(self.pp + 1) as usize] as i32) as u16;
                                    self.tok_ptr += 1;
                                    self.tok_mem[self.tok_ptr as usize] = (40960
                                        + self.trans[(self.pp + 2) as usize] as i32) as u16;
                                    self.tok_ptr += 1;
                                    self.red(self.pp, 3, CASE_HEAD, 0);
                                    break 'l31;
                                }
                            } else if self.cat[(self.pp + 1) as usize] as i32 == CLOSE {
                                if self.cat[(self.pp + 2) as usize] as i32 == TERMINATOR {
                                    self.tok_mem[self.tok_ptr as usize] = (40960
                                        + self.trans[self.pp as usize] as i32) as u16;
                                    self.tok_ptr += 1;
                                    self.tok_mem[self.tok_ptr as usize] = CANCEL as u16;
                                    self.tok_ptr += 1;
                                    self.tok_mem[self.tok_ptr as usize] = OUTDENT as u16;
                                    self.tok_ptr += 1;
                                    self.tok_mem[self.tok_ptr as usize] = (40960
                                        + self.trans[(self.pp + 1) as usize] as i32) as u16;
                                    self.tok_ptr += 1;
                                    self.tok_mem[self.tok_ptr as usize] = (40960
                                        + self.trans[(self.pp + 2) as usize] as i32) as u16;
                                    self.tok_ptr += 1;
                                    self.red(self.pp, 3, STMT, -2);
                                    break 'l31;
                                }
                            } else if self.cat[(self.pp + 1) as usize] as i32 == STMT {
                                self.tok_mem[self.tok_ptr as usize] = (40960
                                    + self.trans[self.pp as usize] as i32) as u16;
                                self.tok_ptr += 1;
                                self.tok_mem[self.tok_ptr as usize] = FORCE as u16;
                                self.tok_ptr += 1;
                                self.tok_mem[self.tok_ptr as usize] = (40960
                                    + self.trans[(self.pp + 1) as usize] as i32) as u16;
                                self.tok_ptr += 1;
                                self.red(self.pp, 2, CASE_HEAD, 0);
                                break 'l31;
                            }
                        }
                        CASEY => {
                            if self.cat[(self.pp + 1) as usize] as i32 == CLAUSE {
                                self.sq(self.pp, 2, CASE_HEAD, 0);
                                break 'l31;
                            }
                        }
                        CLAUSE => {
                            if self.cat[(self.pp + 1) as usize] as i32 == STMT {
                                self.tok_mem[self.tok_ptr as usize] = (40960
                                    + self.trans[self.pp as usize] as i32) as u16;
                                self.tok_ptr += 1;
                                self.tok_mem[self.tok_ptr as usize] = BREAK_SPACE as u16;
                                self.tok_ptr += 1;
                                self.tok_mem[self.tok_ptr as usize] = (40960
                                    + self.trans[(self.pp + 1) as usize] as i32) as u16;
                                self.tok_ptr += 1;
                                self.tok_mem[self.tok_ptr as usize] = CANCEL as u16;
                                self.tok_ptr += 1;
                                self.tok_mem[self.tok_ptr as usize] = OUTDENT as u16;
                                self.tok_ptr += 1;
                                self.tok_mem[self.tok_ptr as usize] = FORCE as u16;
                                self.tok_ptr += 1;
                                self.red(self.pp, 2, STMT, -2);
                                break 'l31;
                            }
                        }
                        COND => {
                            if self.cat[(self.pp + 1) as usize] as i32 == CLAUSE
                                && self.cat[(self.pp + 2) as usize] as i32 == STMT
                            {
                                if self.cat[(self.pp + 3) as usize] as i32 == ELSIE {
                                    self.tok_mem[self.tok_ptr as usize] = (40960
                                        + self.trans[self.pp as usize] as i32) as u16;
                                    self.tok_ptr += 1;
                                    self.tok_mem[self.tok_ptr as usize] = (40960
                                        + self.trans[(self.pp + 1) as usize] as i32) as u16;
                                    self.tok_ptr += 1;
                                    self.tok_mem[self.tok_ptr as usize] = BREAK_SPACE as u16;
                                    self.tok_ptr += 1;
                                    self.tok_mem[self.tok_ptr as usize] = (40960
                                        + self.trans[(self.pp + 2) as usize] as i32) as u16;
                                    self.tok_ptr += 1;
                                    self.tok_mem[self.tok_ptr as usize] = (40960
                                        + self.trans[(self.pp + 3) as usize] as i32) as u16;
                                    self.tok_ptr += 1;
                                    self.tok_mem[self.tok_ptr as usize] = 32;
                                    self.tok_ptr += 1;
                                    self.tok_mem[self.tok_ptr as usize] = CANCEL as u16;
                                    self.tok_ptr += 1;
                                    self.red(self.pp, 4, CLAUSE, -2);
                                    break 'l31;
                                } else {
                                    self.tok_mem[self.tok_ptr as usize] = (40960
                                        + self.trans[self.pp as usize] as i32) as u16;
                                    self.tok_ptr += 1;
                                    self.tok_mem[self.tok_ptr as usize] = (40960
                                        + self.trans[(self.pp + 1) as usize] as i32) as u16;
                                    self.tok_ptr += 1;
                                    self.tok_mem[self.tok_ptr as usize] = BREAK_SPACE as u16;
                                    self.tok_ptr += 1;
                                    self.tok_mem[self.tok_ptr as usize] = (40960
                                        + self.trans[(self.pp + 2) as usize] as i32) as u16;
                                    self.tok_ptr += 1;
                                    self.tok_mem[self.tok_ptr as usize] = CANCEL as u16;
                                    self.tok_ptr += 1;
                                    self.tok_mem[self.tok_ptr as usize] = OUTDENT as u16;
                                    self.tok_ptr += 1;
                                    self.tok_mem[self.tok_ptr as usize] = FORCE as u16;
                                    self.tok_ptr += 1;
                                    self.red(self.pp, 3, STMT, -2);
                                    break 'l31;
                                };
                            }
                        }
                        ELSIE => {
                            self.sq(self.pp, 1, INTRO, -3);
                            break 'l31;
                        }
                        EXP => {
                            if self.cat[(self.pp + 1) as usize] as i32 == MATH {
                                if self.cat[(self.pp + 2) as usize] as i32 == SIMP {
                                    if self.cat[(self.pp + 3) as usize] as i32 != SIMP {
                                        self.tok_mem[self.tok_ptr as usize] = (40960
                                            + self.trans[self.pp as usize] as i32) as u16;
                                        self.tok_ptr += 1;
                                        self.tok_mem[self.tok_ptr as usize] = (40960
                                            + self.trans[(self.pp + 1) as usize] as i32) as u16;
                                        self.tok_ptr += 1;
                                        self.tok_mem[self.tok_ptr as usize] = (40960
                                            + self.trans[(self.pp + 2) as usize] as i32) as u16;
                                        self.tok_ptr += 1;
                                        self.tok_mem[self.tok_ptr as usize] = 125;
                                        self.tok_ptr += 1;
                                        self.red(self.pp, 3, MATH, -1);
                                        break 'l31;
                                    }
                                }
                            } else if self.cat[(self.pp + 1) as usize] as i32 == SIMP {
                                if self.cat[(self.pp + 2) as usize] as i32 != SIMP {
                                    self.tok_mem[self.tok_ptr as usize] = (40960
                                        + self.trans[self.pp as usize] as i32) as u16;
                                    self.tok_ptr += 1;
                                    self.tok_mem[self.tok_ptr as usize] = (40960
                                        + self.trans[(self.pp + 1) as usize] as i32) as u16;
                                    self.tok_ptr += 1;
                                    self.tok_mem[self.tok_ptr as usize] = 125;
                                    self.tok_ptr += 1;
                                    self.red(self.pp, 2, MATH, -1);
                                    break 'l31;
                                }
                            }
                        }
                        MOD_SCRAP => {
                            if self.cat[(self.pp + 1) as usize] as i32 == TERMINATOR
                                || self.cat[(self.pp + 1) as usize] as i32 == SEMI
                            {
                                self.tok_mem[self.tok_ptr as usize] = (40960
                                    + self.trans[self.pp as usize] as i32) as u16;
                                self.tok_ptr += 1;
                                self.tok_mem[self.tok_ptr as usize] = (40960
                                    + self.trans[(self.pp + 1) as usize] as i32) as u16;
                                self.tok_ptr += 1;
                                self.tok_mem[self.tok_ptr as usize] = FORCE as u16;
                                self.tok_ptr += 1;
                                self.red(self.pp, 2, STMT, -2);
                                break 'l31;
                            } else {
                                self.sq(self.pp, 1, SIMP, -2);
                                break 'l31;
                            };
                        }
                        PROC => {
                            if self.cat[(self.pp + 1) as usize] as i32 == BEGINNING {
                                if self.cat[(self.pp + 2) as usize] as i32 == CLOSE
                                    && self.cat[(self.pp + 3) as usize] as i32 == TERMINATOR
                                {
                                    self.tok_mem[self.tok_ptr as usize] = (40960
                                        + self.trans[self.pp as usize] as i32) as u16;
                                    self.tok_ptr += 1;
                                    self.tok_mem[self.tok_ptr as usize] = CANCEL as u16;
                                    self.tok_ptr += 1;
                                    self.tok_mem[self.tok_ptr as usize] = OUTDENT as u16;
                                    self.tok_ptr += 1;
                                    self.tok_mem[self.tok_ptr as usize] = (40960
                                        + self.trans[(self.pp + 1) as usize] as i32) as u16;
                                    self.tok_ptr += 1;
                                    self.tok_mem[self.tok_ptr as usize] = (40960
                                        + self.trans[(self.pp + 2) as usize] as i32) as u16;
                                    self.tok_ptr += 1;
                                    self.tok_mem[self.tok_ptr as usize] = (40960
                                        + self.trans[(self.pp + 3) as usize] as i32) as u16;
                                    self.tok_ptr += 1;
                                    self.red(self.pp, 4, STMT, -2);
                                    break 'l31;
                                }
                            } else if self.cat[(self.pp + 1) as usize] as i32 == STMT {
                                self.tok_mem[self.tok_ptr as usize] = (40960
                                    + self.trans[self.pp as usize] as i32) as u16;
                                self.tok_ptr += 1;
                                self.tok_mem[self.tok_ptr as usize] = BREAK_SPACE as u16;
                                self.tok_ptr += 1;
                                self.tok_mem[self.tok_ptr as usize] = (40960
                                    + self.trans[(self.pp + 1) as usize] as i32) as u16;
                                self.tok_ptr += 1;
                                self.red(self.pp, 2, PROC, -2);
                                break 'l31;
                            }
                        }
                        RECORD_HEAD => {
                            if self.cat[(self.pp + 1) as usize] as i32 == INTRO
                                && self.cat[(self.pp + 2) as usize] as i32 == CASEY
                            {
                                self.tok_mem[self.tok_ptr as usize] = (40960
                                    + self.trans[self.pp as usize] as i32) as u16;
                                self.tok_ptr += 1;
                                self.tok_mem[self.tok_ptr as usize] = (40960
                                    + self.trans[(self.pp + 1) as usize] as i32) as u16;
                                self.tok_ptr += 1;
                                self.tok_mem[self.tok_ptr as usize] = 32;
                                self.tok_ptr += 1;
                                self.tok_mem[self.tok_ptr as usize] = CANCEL as u16;
                                self.tok_ptr += 1;
                                self.tok_mem[self.tok_ptr as usize] = (40960
                                    + self.trans[(self.pp + 2) as usize] as i32) as u16;
                                self.tok_ptr += 1;
                                self.red(self.pp, 3, CASEY, -2);
                                break 'l31;
                            } else {
                                self.tok_mem[self.tok_ptr as usize] = INDENT as u16;
                                self.tok_ptr += 1;
                                self.tok_mem[self.tok_ptr as usize] = (40960
                                    + self.trans[self.pp as usize] as i32) as u16;
                                self.tok_ptr += 1;
                                self.tok_mem[self.tok_ptr as usize] = CANCEL as u16;
                                self.tok_ptr += 1;
                                self.red(self.pp, 1, CASE_HEAD, 0);
                                break 'l31;
                            };
                        }
                        SEMI => {
                            self.sq(self.pp, 1, TERMINATOR, -3);
                            break 'l31;
                        }
                        STMT => {
                            if self.cat[(self.pp + 1) as usize] as i32 == STMT {
                                self.tok_mem[self.tok_ptr as usize] = (40960
                                    + self.trans[self.pp as usize] as i32) as u16;
                                self.tok_ptr += 1;
                                self.tok_mem[self.tok_ptr as usize] = BREAK_SPACE as u16;
                                self.tok_ptr += 1;
                                self.tok_mem[self.tok_ptr as usize] = (40960
                                    + self.trans[(self.pp + 1) as usize] as i32) as u16;
                                self.tok_ptr += 1;
                                self.red(self.pp, 2, STMT, -2);
                                break 'l31;
                            }
                        }
                        TERMINATOR => {
                            self.sq(self.pp, 1, STMT, -2);
                            break 'l31;
                        }
                        VAR_HEAD => {
                            if self.cat[(self.pp + 1) as usize] as i32 == BEGINNING {
                                self.sq(self.pp, 1, STMT, -2);
                                break 'l31;
                            } else if self.cat[(self.pp + 1) as usize] as i32 == MATH {
                                if self.cat[(self.pp + 2) as usize] as i32 == COLON {
                                    self.tok_mem[self.tok_ptr as usize] = 36;
                                    self.tok_ptr += 1;
                                    self.tok_mem[self.tok_ptr as usize] = (40960
                                        + self.trans[(self.pp + 1) as usize] as i32) as u16;
                                    self.tok_ptr += 1;
                                    self.tok_mem[self.tok_ptr as usize] = 36;
                                    self.tok_ptr += 1;
                                    self.tok_mem[self.tok_ptr as usize] = (40960
                                        + self.trans[(self.pp + 2) as usize] as i32) as u16;
                                    self.tok_ptr += 1;
                                    self.red(self.pp + 1, 2, INTRO, 1);
                                    break 'l31;
                                }
                            } else if self.cat[(self.pp + 1) as usize] as i32 == SIMP {
                                if self.cat[(self.pp + 2) as usize] as i32 == COLON {
                                    self.sq(self.pp + 1, 2, INTRO, 1);
                                    break 'l31;
                                }
                            } else if self.cat[(self.pp + 1) as usize] as i32 == STMT {
                                self.tok_mem[self.tok_ptr as usize] = (40960
                                    + self.trans[self.pp as usize] as i32) as u16;
                                self.tok_ptr += 1;
                                self.tok_mem[self.tok_ptr as usize] = BREAK_SPACE as u16;
                                self.tok_ptr += 1;
                                self.tok_mem[self.tok_ptr as usize] = (40960
                                    + self.trans[(self.pp + 1) as usize] as i32) as u16;
                                self.tok_ptr += 1;
                                self.red(self.pp, 2, VAR_HEAD, -2);
                                break 'l31;
                            }
                        }
                        _ => {}
                    };
                    self.pp += 1;
                };
            };
        };
        if self.lo_ptr == self.scrap_base
            && self.cat[self.lo_ptr as usize] as i32 != MATH
        {
            ret = self.trans[self.lo_ptr as usize] as i32;
        } else {
            for i0 in self.scrap_base..=self.lo_ptr {
                j = i0;
                if j != self.scrap_base {
                    self.tok_mem[self.tok_ptr as usize] = 32;
                    self.tok_ptr += 1;
                }
                if self.cat[j as usize] as i32 == MATH {
                    self.tok_mem[self.tok_ptr as usize] = 36;
                    self.tok_ptr += 1;
                }
                self.tok_mem[self.tok_ptr as usize] = (40960
                    + self.trans[j as usize] as i32) as u16;
                self.tok_ptr += 1;
                if self.cat[j as usize] as i32 == MATH {
                    self.tok_mem[self.tok_ptr as usize] = 36;
                    self.tok_ptr += 1;
                }
                if self.tok_ptr + 6 > MAX_TOKS {
                    self.term_out.write_ln();
                    self.term_out.write_text(b"! Sorry, ");
                    self.term_out.write_text(b"token");
                    self.term_out.write_text(b" capacity exceeded");
                    self.error();
                    self.history = FATAL_MESSAGE;
                    self.jump_out();
                }
            }
            self.text_ptr += 1;
            self.tok_start[self.text_ptr as usize] = self.tok_ptr as u16;
            ret = self.text_ptr - 1;
        };
        ret
    }
}
