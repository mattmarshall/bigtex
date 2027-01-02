//! Parsing primary expressions.
//!
//! Methods of [`Mf`]:
//!
//! - [`encapsulate`](crate::Mf::encapsulate): The `encapsulate` subroutine assumes that `dep_final` is the tail of dependency list `p`.
//! - [`install`](crate::Mf::install): The `install` procedure copies a numeric field `q` into field `r` of a big node that will be part of a capsule.
//! - [`make_exp_copy`](crate::Mf::make_exp_copy): Our remaining job is simply to make a copy of the value that has been found.
//! - [`bad_exp`](crate::Mf::bad_exp): Errors at the beginning of expressions are flagged by `bad_exp`.
//! - [`stash_in`](crate::Mf::stash_in): The `stash_in` subroutine puts the current (numeric) expression into a field within a “big node.”
//! - [`back_expr`](crate::Mf::back_expr): Here’s a routine that puts the current expression back to be read again.
//! - [`bad_subscript`](crate::Mf::bad_subscript): Unknown subscripts lead to the following error message.
//! - [`obliterated`](crate::Mf::obliterated): How do things stand now.
//! - [`scan_primary`](crate::Mf::scan_primary): The first parsing routine, `scan_primary`, is also the most complicated one, since it involves so many different cases.
//! - [`scan_suffix`](crate::Mf::scan_suffix): Here is a comparatively simple routine that is used to scan the `suffix` parameters of a macro.
//!
//! # Parsing primary expressions
//!
//! Part 40 of the book, §823 to §861.
//!
//! ## §828
//!
//! In rare cases the current expression can become [`independent`]. There
//! may be many dependency lists pointing to such an independent capsule,
//! so we can’t simply move it into place within a big node. Instead,
//! we copy it, then recycle it.
//!
//! ## §831
//!
//! The local variable `group_line` keeps track of the line
//! where a `begingroup` command occurred; this will be useful
//! in an error message if the group doesn’t actually end.
//!
//! ## §834
//!
//! Later we’ll come to procedures that perform actual operations like
//! addition, square root, and so on; our purpose now is to do the parsing.
//! But we might as well mention those future procedures now, so that the
//! suspense won’t be too bad:
//!
//! [`do_nullary(c)`] does primitive operations that have no operands (e.g.,
//! ‘`true`’ or ‘`pencircle`’);
//!
//! [`do_unary(c)`] applies a primitive operation to the current expression;
//!
//! [`do_binary(p,c)`] applies a primitive operation to the capsule `p`
//! and the current expression.
//!
//! ## §836
//!
//! A numeric token might be a primary by itself, or it might be the
//! numerator of a fraction composed solely of numeric tokens, or it might
//! multiply the primary that follows (provided that the primary doesn’t begin
//! with a plus sign or a minus sign). The code here uses the facts that
//! `max_primary_command=plus_or_minus` and
//! `max_primary_command-1=numeric_token`. If a fraction is found that is less
//! than unity, we try to retain higher precision when we use it in scalar
//! multiplication.
//!
//! ## §841
//!
//! If an internal quantity appears all by itself on the left of an
//! assignment, we return a token list of length one, containing the address
//! of the internal quantity plus `hash_end`. (This accords with the conventions
//! of the save stack, as described earlier.)
//!
//! ## §842
//!
//! The most difficult part of [`scan_primary`] has been saved for last, since
//! it was necessary to build up some confidence first. We can now face the task
//! of scanning a variable.
//!
//! As we scan a variable, we build a token list containing the relevant
//! names and subscript values, simultaneously following along in the
//! “collective” structure to see if we are actually dealing with a macro
//! instead of a value.
//!
//! The local variables `pre_head` and `post_head` will point to the beginning
//! of the prefix and suffix lists; `tail` will point to the end of the list
//! that is currently growing.
//!
//! Another local variable, `tt`, contains partial information about the
//! declared type of the variable-so-far. If `tt>=unsuffixed_macro`, the
//! relation `tt=type(q)` will always hold. If `tt=undefined`, the routine
//! doesn’t bother to update its information about type. And if
//! `undefined<tt<unsuffixed_macro`, the precise value of `tt` isn’t critical.
//!
//! ## §847
//!
//! The left bracket that we thought was introducing a subscript might have
//! actually been the left bracket in a mediation construction like ‘`x[a,b]`’.
//! So we don’t issue an error message at this point; but we do want to back up
//! so as to avoid any embarrassment about our incorrect assumption.
//!
//! ## §850
//!
//! Every time we call [`get_x_next`], there’s a chance that the variable we’ve
//! been looking at will disappear. Thus, we cannot safely keep `q` pointing
//! into the variable structure; we need to start searching from the root each time.
//!
//! ## §852
//!
//! If the variable does exist, we also need to check
//! for a few other special cases before deciding that a plain old ordinary
//! variable has, indeed, been scanned.
//!
//! ## §853
//!
//! The only complication associated with macro calling is that the prefix
//! and “at” parameters must be packaged in an appropriate list of lists.
//!
//! ## §854
//!
//! If the “variable” that turned out to be a suffixed macro no longer exists,
//! we don’t care, because we have reserved a pointer (`macro_ref`) to its
//! token list.
//!
//! ## §857
//!
//! The most tedious case arises when the user refers to a
//! `pair` or [`transform`] variable; we must copy several fields,
//! each of which can be [`independent`], [`dependent`], [`proto_dependent`],
//! or [`known`].
//!
//! ## §859
//!
//! Expressions of the form ‘`a[b,c]`’ are converted into
//! ‘`b+a*(c-b)`’, without checking the types of `b` or `c`,
//! provided that `a` is numeric.
//!
//! [`dependent`]: crate::symbols::commands::DEPENDENT
//! [`do_binary(p,c)`]: crate::Mf::do_binary
//! [`do_nullary(c)`]: crate::Mf::do_nullary
//! [`do_unary(c)`]: crate::Mf::do_unary
//! [`get_x_next`]: crate::Mf::get_x_next
//! [`independent`]: crate::symbols::commands::INDEPENDENT
//! [`known`]: crate::symbols::commands::KNOWN
//! [`proto_dependent`]: crate::symbols::commands::PROTO_DEPENDENT
//! [`scan_primary`]: crate::Mf::scan_primary
//! [`transform`]: crate::parser::operations::Transform

use crate::Mf;
use crate::config::MEM_MIN;
use crate::strings::MAX_STR_REF;
use crate::arith::Scaled;
use crate::print::NEW_STRING;
use crate::errors::{ERROR_STOP_MODE, Exit};
use crate::memory::Pointer;
use crate::memory::tokens::Type;
use crate::symbols::commands::*;
use crate::variables::VALUE_NODE_SIZE;
use crate::input::BACKED_UP;
use crate::input::lexer::CurCmd;
use crate::equations::{DEP_NODE_SIZE, S_SCALE};

/// # Parsing primary expressions
///
/// See [`parser::primary`](crate::parser::primary).
impl Mf {
    /// The `encapsulate` subroutine assumes that [`dep_final`] is the
    /// tail of dependency list `p`.
    ///
    /// §856
    ///
    /// [`dep_final`]: field@crate::equations::Equations::dep_final
    pub fn encapsulate(&mut self, mut p: Pointer) -> Result<(), Exit> {
        self.parser.cur_exp = self.get_node(VALUE_NODE_SIZE)?.0;
        self.memory.set_type(Pointer(self.parser.cur_exp), self.parser.cur_type);
        self.memory.set_name_type(Pointer(self.parser.cur_exp), CAPSULE);
        self.equations.new_dep(Pointer(self.parser.cur_exp), p, &mut self.memory);
        Ok(())
    }

    /// The `install` procedure copies a numeric field `q` into field `r` of
    /// a big node that will be part of a capsule.
    ///
    /// §858
    pub fn install(&mut self, mut r: Pointer, mut q: Pointer) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        if self.memory.type_(q) == KNOWN {
            self.memory.set_value(r, self.memory.value(q));
            self.memory.set_type(r, KNOWN);
        } else if self.memory.type_(q) == INDEPENDENT {
            p = self.single_dependency(q)?;
            if p == self.equations.dep_final {
                self.memory.set_type(r, KNOWN);
                self.memory.set_value(r, 0);
                self.memory.free_node(p, DEP_NODE_SIZE);
            } else {
                self.memory.set_type(r, Type(DEPENDENT));
                self.equations.new_dep(r, p, &mut self.memory);
            };
        } else {
            self.memory.set_type(r, self.memory.type_(q));
            let t0 = r;
            let t1 = self.copy_dep_list(self.memory.dep_list(q))?;
            self.equations.new_dep(t0, t1, &mut self.memory);
        };
        Ok(())
    }

    /// Our remaining job is simply to make a copy of the value that has been
    /// found. Some cases are harder than others, but complexity arises solely
    /// because of the multiplicity of possible cases.
    ///
    /// §855
    pub fn make_exp_copy(&mut self, mut p: Pointer) -> Result<(), Exit> {
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut t: Pointer = Pointer(0);
        'l20_loop: loop {
            self.parser.cur_type = self.memory.type_(p);
            match self.parser.cur_type {
                VACUOUS | BOOLEAN_TYPE | KNOWN => {
                    self.parser.cur_exp = self.memory.value(p);
                }
                UNKNOWN_BOOLEAN
                | UNKNOWN_STRING
                | UNKNOWN_PEN
                | UNKNOWN_PICTURE
                | UNKNOWN_PATH => {
                    self.parser.cur_exp = self.new_ring_entry(p)?.0;
                }
                STRING_TYPE => {
                    self.parser.cur_exp = self.memory.value(p);
                    if (self.strings.str_ref[self.parser.cur_exp as usize] as i32)
                        < MAX_STR_REF
                    {
                        self.strings.str_ref[self.parser.cur_exp as usize] = (self
                            .strings
                            .str_ref[self.parser.cur_exp as usize] as i32 + 1) as u8;
                    }
                }
                PEN_TYPE => {
                    self.parser.cur_exp = self.memory.value(p);
                    self.memory
                        .set_info(
                            Pointer(self.parser.cur_exp),
                            self.memory.info(Pointer(self.parser.cur_exp)) + 1,
                        );
                }
                PICTURE_TYPE => {
                    self.parser.cur_exp = self
                        .copy_edges(Pointer(self.memory.value(p)))?
                        .0;
                }
                PATH_TYPE | FUTURE_PEN => {
                    self.parser.cur_exp = self
                        .copy_path(Pointer(self.memory.value(p)))?
                        .0;
                }
                TRANSFORM_TYPE | PAIR_TYPE => {
                    if self.memory.value(p) == MEM_MIN {
                        self.init_big_node(p)?;
                    }
                    t = self.get_node(VALUE_NODE_SIZE)?;
                    self.memory.set_name_type(t, CAPSULE);
                    self.memory.set_type(t, self.parser.cur_type);
                    self.init_big_node(t)?;
                    q = Pointer(
                        self.memory.value(p)
                            + self
                                .variables
                                .big_node_size[(self.parser.cur_type.0 - 13) as usize]
                                as i32,
                    );
                    r = Pointer(
                        self.memory.value(t)
                            + self
                                .variables
                                .big_node_size[(self.parser.cur_type.0 - 13) as usize]
                                as i32,
                    );
                    loop {
                        q -= 2;
                        r -= 2;
                        self.install(r, q)?;
                        if q.0 == self.memory.value(p) {
                            break;
                        }
                    };
                    self.parser.cur_exp = t.0;
                }
                Type(DEPENDENT) | Type(PROTO_DEPENDENT) => {
                    let t0 = self.copy_dep_list(self.memory.dep_list(p))?;
                    self.encapsulate(t0)?;
                }
                NUMERIC_TYPE => {
                    if self.equations.serial_no > 2147483583 {
                        return Err(
                            Exit::Overflow(587, self.equations.serial_no / S_SCALE),
                        );
                    }
                    self.memory.set_type(p, INDEPENDENT);
                    self.equations.serial_no += S_SCALE;
                    self.memory.set_value(p, self.equations.serial_no);
                    continue 'l20_loop;
                }
                INDEPENDENT => {
                    q = self.single_dependency(p)?;
                    if q == self.equations.dep_final {
                        self.parser.cur_type = KNOWN;
                        self.parser.cur_exp = 0;
                        self.memory.free_node(q, DEP_NODE_SIZE);
                    } else {
                        self.parser.cur_type = Type(DEPENDENT);
                        self.encapsulate(q)?;
                    };
                }
                _ => {
                    return Err(Exit::Confusion(800));
                }
            };
            break 'l20_loop;
        };
        Ok(())
    }

    /// Errors at the beginning of expressions are flagged by `bad_exp`.
    ///
    /// §824
    pub fn bad_exp(&mut self, mut s: i32) -> Result<(), Exit> {
        let mut save_flag: CurCmd = CurCmd(0);
        if self.errors.interaction == ERROR_STOP_MODE {}
        self.print_nl(261);
        self.print(s);
        self.print(770);
        self.print_cmd_mod(self.scanner.cur_cmd.0, self.scanner.cur_mod)?;
        self.print_char(39);
        self.errors.help_ptr = 4;
        self.errors.help_line[3] = 771;
        self.errors.help_line[2] = 772;
        self.errors.help_line[1] = 773;
        self.errors.help_line[0] = 774;
        self.back_input()?;
        self.scanner.cur_sym = Pointer(0);
        self.scanner.cur_cmd = NUMERIC_TOKEN;
        self.scanner.cur_mod = 0;
        self.ins_error()?;
        save_flag = self.parser.var_flag;
        self.parser.var_flag = CurCmd(0);
        self.get_x_next()?;
        self.parser.var_flag = save_flag;
        Ok(())
    }

    /// The `stash_in` subroutine puts the current (numeric) expression into a field
    /// within a “big node.”
    ///
    /// §827
    pub fn stash_in(&mut self, mut p: Pointer) -> Result<(), Exit> {
        let mut q: Pointer = Pointer(0);
        self.memory.set_type(p, self.parser.cur_type);
        if self.parser.cur_type == KNOWN {
            self.memory.set_value(p, self.parser.cur_exp);
        } else {
            if self.parser.cur_type == INDEPENDENT {
                q = self.single_dependency(Pointer(self.parser.cur_exp))?;
                if q == self.equations.dep_final {
                    self.memory.set_type(p, KNOWN);
                    self.memory.set_value(p, 0);
                    self.memory.free_node(q, DEP_NODE_SIZE);
                } else {
                    self.memory.set_type(p, Type(DEPENDENT));
                    self.equations.new_dep(p, q, &mut self.memory);
                };
                self.recycle_value(Pointer(self.parser.cur_exp))?;
            } else {
                self.memory.mem[(p + 1).index()] = self
                    .memory
                    .mem[(self.parser.cur_exp + 1) as usize];
                self.memory.set_link(self.memory.prev_dep(p), p);
            };
            self.memory.free_node(Pointer(self.parser.cur_exp), VALUE_NODE_SIZE);
        };
        self.parser.cur_type = VACUOUS;
        Ok(())
    }

    /// Here’s a routine that puts the current expression back to be read again.
    ///
    /// §848
    pub fn back_expr(&mut self) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        p = self.stash_cur_exp()?;
        self.memory.set_link(p, Pointer(MEM_MIN));
        self.input.begin_token_list(p, BACKED_UP)?;
        Ok(())
    }

    /// Unknown subscripts lead to the following error message.
    ///
    /// §849
    pub fn bad_subscript(&mut self) -> Result<(), Exit> {
        self.disp_err(Pointer(MEM_MIN), 786)?;
        self.errors.help_ptr = 3;
        self.errors.help_line[2] = 787;
        self.errors.help_line[1] = 788;
        self.errors.help_line[0] = 789;
        self.flush_error(Scaled(0))?;
        Ok(())
    }

    /// How do things stand now? Well, we have scanned an entire variable name,
    /// including possible subscripts and/or attributes; [`cur_cmd`], [`cur_mod`], and
    /// [`cur_sym`] represent the token that follows. If `post_head=null`, a
    /// token list for this variable name starts at [`link(pre_head)`], with all
    /// subscripts evaluated. But if `post_head<>null`, the variable turned out
    /// to be a suffixed macro; `pre_head` is the head of the prefix list, while
    /// `post_head` is the head of a token list containing both ‘`@!`’ and
    /// the suffix.
    ///
    /// Our immediate problem is to see if this variable still exists. (Variable
    /// structures can change drastically whenever we call [`get_x_next`]; users
    /// aren’t supposed to do this, but the fact that it is possible means that
    /// we must be cautious.)
    ///
    /// The following procedure prints an error message when a variable
    /// unexpectedly disappears. Its help message isn’t quite right for
    /// our present purposes, but we’ll be able to fix that up.
    ///
    /// §851
    ///
    /// [`cur_cmd`]: field@crate::input::lexer::Scanner::cur_cmd
    /// [`cur_mod`]: field@crate::input::lexer::Scanner::cur_mod
    /// [`cur_sym`]: field@crate::input::lexer::Scanner::cur_sym
    /// [`get_x_next`]: crate::Mf::get_x_next
    /// [`link(pre_head)`]: crate::memory::Memory::link
    pub fn obliterated(&mut self, mut q: Pointer) -> Result<(), Exit> {
        if self.errors.interaction == ERROR_STOP_MODE {}
        self.print_nl(261);
        self.print(790);
        self.show_token_list(q.0, MEM_MIN, 1000, 0)?;
        self.print(791);
        self.errors.help_ptr = 5;
        self.errors.help_line[4] = 792;
        self.errors.help_line[3] = 793;
        self.errors.help_line[2] = 794;
        self.errors.help_line[1] = 795;
        self.errors.help_line[0] = 796;
        Ok(())
    }

    /// The first parsing routine, `scan_primary`, is also the most complicated one,
    /// since it involves so many different cases. But each case—with one
    /// exception—is fairly simple by itself.
    ///
    /// When `scan_primary` begins, the first token of the primary to be scanned
    /// should already appear in [`cur_cmd`], [`cur_mod`], and [`cur_sym`]. The values
    /// of [`cur_type`] and [`cur_exp`] should be either dead or dormant, as explained
    /// earlier. If [`cur_cmd`] is not between [`min_primary_command`] and
    /// [`max_primary_command`], inclusive, a syntax error will be signalled.
    ///
    /// §823
    ///
    /// [`cur_cmd`]: field@crate::input::lexer::Scanner::cur_cmd
    /// [`cur_exp`]: field@crate::parser::Parser::cur_exp
    /// [`cur_mod`]: field@crate::input::lexer::Scanner::cur_mod
    /// [`cur_sym`]: field@crate::input::lexer::Scanner::cur_sym
    /// [`cur_type`]: field@crate::parser::Parser::cur_type
    /// [`max_primary_command`]: crate::symbols::commands::MAX_PRIMARY_COMMAND
    /// [`min_primary_command`]: crate::symbols::commands::MIN_PRIMARY_COMMAND
    pub fn scan_primary(&mut self) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut c: i32 = 0;
        let mut my_var_flag: CurCmd = CurCmd(0);
        let mut l_delim: Pointer = Pointer(0);
        let mut r_delim: Pointer = Pointer(0);
        let mut group_line: i32 = 0;
        let mut num: Scaled = Scaled(0);
        let mut denom: Scaled = Scaled(0);
        let mut pre_head: Pointer = Pointer(0);
        let mut post_head: Pointer = Pointer(0);
        let mut tail: Pointer = Pointer(0);
        let mut tt: Type = Type(0);
        let mut t: Pointer = Pointer(0);
        let mut macro_ref: Pointer = Pointer(0);
        'l30: {
            my_var_flag = self.parser.var_flag;
            self.parser.var_flag = CurCmd(0);
            'l20_loop: loop {
                if self.arith.arith_error {
                    self.clear_arith()?;
                }
                if self.errors.interrupt != 0 {
                    if self.errors.ok_to_interrupt {
                        self.back_input()?;
                        if self.errors.interrupt != 0 {
                            self.pause_for_instructions()?;
                        }
                        self.get_x_next()?;
                    }
                }
                match self.scanner.cur_cmd {
                    LEFT_DELIMITER => {
                        l_delim = self.scanner.cur_sym;
                        r_delim = Pointer(self.scanner.cur_mod);
                        self.get_x_next()?;
                        self.scan_expression()?;
                        if self.scanner.cur_cmd == COMMA && self.parser.cur_type >= KNOWN
                        {
                            p = self.get_node(VALUE_NODE_SIZE)?;
                            self.memory.set_type(p, PAIR_TYPE);
                            self.memory.set_name_type(p, CAPSULE);
                            self.init_big_node(p)?;
                            q = Pointer(self.memory.value(p));
                            self.stash_in(q)?;
                            self.get_x_next()?;
                            self.scan_expression()?;
                            if self.parser.cur_type < KNOWN {
                                self.disp_err(Pointer(MEM_MIN), 775)?;
                                self.errors.help_ptr = 4;
                                self.errors.help_line[3] = 776;
                                self.errors.help_line[2] = 777;
                                self.errors.help_line[1] = 778;
                                self.errors.help_line[0] = 779;
                                self.put_get_flush_error(Scaled(0))?;
                            }
                            self.stash_in(q + 2)?;
                            self.check_delimiter(l_delim, r_delim)?;
                            self.parser.cur_type = PAIR_TYPE;
                            self.parser.cur_exp = p.0;
                        } else {
                            self.check_delimiter(l_delim, r_delim)?;
                        };
                    }
                    BEGIN_GROUP => {
                        group_line = self.input.line;
                        if self.internals.internal[6] > 0 {
                            self.show_cmd_mod(
                                self.scanner.cur_cmd.0,
                                self.scanner.cur_mod,
                            )?;
                        }
                        p = self.get_avail()?;
                        self.memory.set_info(p, Pointer(0));
                        self.memory.set_link(p, self.groups.save_ptr);
                        self.groups.save_ptr = p;
                        loop {
                            self.do_statement()?;
                            if self.scanner.cur_cmd != SEMICOLON {
                                break;
                            }
                        };
                        if self.scanner.cur_cmd != END_GROUP {
                            if self.errors.interaction == ERROR_STOP_MODE {}
                            self.print_nl(261);
                            self.print(780);
                            self.print_int(group_line);
                            self.print(781);
                            self.errors.help_ptr = 2;
                            self.errors.help_line[1] = 782;
                            self.errors.help_line[0] = 783;
                            self.back_error()?;
                            self.scanner.cur_cmd = END_GROUP;
                        }
                        self.unsave()?;
                        if self.internals.internal[6] > 0 {
                            self.show_cmd_mod(
                                self.scanner.cur_cmd.0,
                                self.scanner.cur_mod,
                            )?;
                        }
                    }
                    STRING_TOKEN => {
                        self.parser.cur_type = STRING_TYPE;
                        self.parser.cur_exp = self.scanner.cur_mod;
                    }
                    NUMERIC_TOKEN => {
                        self.parser.cur_exp = self.scanner.cur_mod;
                        self.parser.cur_type = KNOWN;
                        self.get_x_next()?;
                        if self.scanner.cur_cmd != SLASH {
                            num = Scaled(0);
                            denom = Scaled(0);
                        } else {
                            self.get_x_next()?;
                            if self.scanner.cur_cmd != NUMERIC_TOKEN {
                                self.back_input()?;
                                self.scanner.cur_cmd = SLASH;
                                self.scanner.cur_mod = OVER;
                                self.scanner.cur_sym = Pointer(2361);
                                break 'l30;
                            }
                            num = Scaled(self.parser.cur_exp);
                            denom = Scaled(self.scanner.cur_mod);
                            if denom == 0 {
                                if self.errors.interaction == ERROR_STOP_MODE {}
                                self.print_nl(261);
                                self.print(784);
                                self.errors.help_ptr = 1;
                                self.errors.help_line[0] = 785;
                                self.error()?;
                            } else {
                                self.parser.cur_exp = self
                                    .arith
                                    .make_scaled(num.0, denom.0)
                                    .0;
                            };
                            if self.arith.arith_error {
                                self.clear_arith()?;
                            }
                            self.get_x_next()?;
                        };
                        if self.scanner.cur_cmd >= MIN_PRIMARY_COMMAND {
                            if self.scanner.cur_cmd < NUMERIC_TOKEN {
                                p = self.stash_cur_exp()?;
                                self.scan_primary()?;
                                if (num).abs() >= (denom).abs()
                                    || self.parser.cur_type < PAIR_TYPE
                                {
                                    self.do_binary(p, TIMES)?;
                                } else {
                                    self.frac_mult(num, denom)?;
                                    self.memory.free_node(p, VALUE_NODE_SIZE);
                                };
                            }
                        }
                        break 'l30;
                    }
                    NULLARY => {
                        self.do_nullary(self.scanner.cur_mod)?;
                    }
                    UNARY | TYPE_NAME | CYCLE | PLUS_OR_MINUS => {
                        c = self.scanner.cur_mod;
                        self.get_x_next()?;
                        self.scan_primary()?;
                        self.do_unary(c)?;
                        break 'l30;
                    }
                    PRIMARY_BINARY => {
                        c = self.scanner.cur_mod;
                        self.get_x_next()?;
                        self.scan_expression()?;
                        if self.scanner.cur_cmd != OF_TOKEN {
                            self.missing_err(479);
                            self.print(715);
                            self.print_cmd_mod(PRIMARY_BINARY.0, c)?;
                            self.errors.help_ptr = 1;
                            self.errors.help_line[0] = 716;
                            self.back_error()?;
                        }
                        p = self.stash_cur_exp()?;
                        self.get_x_next()?;
                        self.scan_primary()?;
                        self.do_binary(p, c)?;
                        break 'l30;
                    }
                    STR_OP => {
                        self.get_x_next()?;
                        self.scan_suffix()?;
                        self.internals.old_setting = self.printer.selector;
                        self.printer.selector = NEW_STRING;
                        self.show_token_list(self.parser.cur_exp, MEM_MIN, 100000, 0)?;
                        self.flush_token_list(Pointer(self.parser.cur_exp))?;
                        self.parser.cur_exp = self.strings.make_string()?;
                        self.printer.selector = self.internals.old_setting;
                        self.parser.cur_type = STRING_TYPE;
                        break 'l30;
                    }
                    INTERNAL_QUANTITY => {
                        q = Pointer(self.scanner.cur_mod);
                        if my_var_flag == ASSIGNMENT {
                            self.get_x_next()?;
                            if self.scanner.cur_cmd == ASSIGNMENT {
                                self.parser.cur_exp = self.get_avail()?.0;
                                self.memory
                                    .set_info(Pointer(self.parser.cur_exp), q + 2369);
                                self.parser.cur_type = TOKEN_LIST;
                                break 'l30;
                            }
                            self.back_input()?;
                        }
                        self.parser.cur_type = KNOWN;
                        self.parser.cur_exp = self
                            .internals
                            .internal[(q.0 - 1) as usize]
                            .0;
                    }
                    CAPSULE_TOKEN => {
                        self.make_exp_copy(Pointer(self.scanner.cur_mod))?;
                    }
                    TAG_TOKEN => {
                        pre_head = self.memory.avail;
                        if pre_head == MEM_MIN {
                            pre_head = self.get_avail()?;
                        } else {
                            self.memory.avail = self.memory.link(pre_head);
                            self.memory.set_link(pre_head, Pointer(MEM_MIN));
                        };
                        tail = pre_head;
                        post_head = Pointer(MEM_MIN);
                        tt = VACUOUS;
                        'l31: loop {
                            t = self.cur_tok()?;
                            self.memory.set_link(tail, t);
                            if tt != UNDEFINED {
                                'l32: {
                                    p = self.memory.link(pre_head);
                                    q = self.memory.info(p);
                                    tt = UNDEFINED;
                                    if self.symbols.eq_type(q).0 % OUTER_TAG == TAG_TOKEN.0 {
                                        q = self.symbols.equiv(q);
                                        if q == MEM_MIN {
                                            break 'l32;
                                        }
                                        loop {
                                            p = self.memory.link(p);
                                            if p == MEM_MIN {
                                                tt = self.memory.type_(q);
                                                break 'l32;
                                            }
                                            if self.memory.type_(q) != STRUCTURED {
                                                break 'l32;
                                            }
                                            q = self.memory.link(self.memory.attr_head(q));
                                            if p >= self.memory.hi_mem_min {
                                                loop {
                                                    q = self.memory.link(q);
                                                    if self.memory.attr_loc(q) >= self.memory.info(p).0 {
                                                        break;
                                                    }
                                                };
                                                if self.memory.attr_loc(q) > self.memory.info(p).0 {
                                                    break 'l32;
                                                }
                                            }
                                        };
                                    }
                                };
                                if tt >= UNSUFFIXED_MACRO {
                                    self.memory.set_link(tail, Pointer(MEM_MIN));
                                    if tt > UNSUFFIXED_MACRO {
                                        post_head = self.get_avail()?;
                                        tail = post_head;
                                        self.memory.set_link(tail, t);
                                        tt = UNDEFINED;
                                        macro_ref = Pointer(self.memory.value(q));
                                        self.memory
                                            .set_info(macro_ref, self.memory.info(macro_ref) + 1);
                                    } else {
                                        p = self.get_avail()?;
                                        self.memory.set_info(pre_head, self.memory.link(pre_head));
                                        self.memory.set_link(pre_head, p);
                                        self.memory.set_info(p, t);
                                        self.macro_call(
                                            Pointer(self.memory.value(q)),
                                            pre_head,
                                            Pointer(MEM_MIN),
                                        )?;
                                        self.get_x_next()?;
                                        continue 'l20_loop;
                                    };
                                }
                            }
                            self.get_x_next()?;
                            tail = t;
                            if self.scanner.cur_cmd == LEFT_BRACKET {
                                self.get_x_next()?;
                                self.scan_expression()?;
                                if self.scanner.cur_cmd != RIGHT_BRACKET {
                                    self.back_input()?;
                                    self.back_expr()?;
                                    self.scanner.cur_cmd = LEFT_BRACKET;
                                    self.scanner.cur_mod = 0;
                                    self.scanner.cur_sym = Pointer(2360);
                                } else {
                                    if self.parser.cur_type != KNOWN {
                                        self.bad_subscript()?;
                                    }
                                    self.scanner.cur_cmd = NUMERIC_TOKEN;
                                    self.scanner.cur_mod = self.parser.cur_exp;
                                    self.scanner.cur_sym = Pointer(0);
                                };
                            }
                            if self.scanner.cur_cmd > MAX_SUFFIX_TOKEN {
                                break 'l31;
                            }
                            if self.scanner.cur_cmd < MIN_SUFFIX_TOKEN {
                                break 'l31;
                            }
                        };
                        if post_head != MEM_MIN {
                            self.back_input()?;
                            p = self.get_avail()?;
                            q = self.memory.link(post_head);
                            self.memory.set_info(pre_head, self.memory.link(pre_head));
                            self.memory.set_link(pre_head, post_head);
                            self.memory.set_info(post_head, q);
                            self.memory.set_link(post_head, p);
                            self.memory.set_info(p, self.memory.link(q));
                            self.memory.set_link(q, Pointer(MEM_MIN));
                            self.macro_call(macro_ref, pre_head, Pointer(MEM_MIN))?;
                            self.memory
                                .set_info(macro_ref, self.memory.info(macro_ref) - 1);
                            self.get_x_next()?;
                            continue 'l20_loop;
                        }
                        q = self.memory.link(pre_head);
                        self.memory.set_link(pre_head, self.memory.avail);
                        self.memory.avail = pre_head;
                        if self.scanner.cur_cmd == my_var_flag {
                            self.parser.cur_type = TOKEN_LIST;
                            self.parser.cur_exp = q.0;
                            break 'l30;
                        }
                        p = self.find_variable(q)?;
                        if p != MEM_MIN {
                            self.make_exp_copy(p)?;
                        } else {
                            self.obliterated(q)?;
                            self.errors.help_line[2] = 797;
                            self.errors.help_line[1] = 798;
                            self.errors.help_line[0] = 799;
                            self.put_get_flush_error(Scaled(0))?;
                        };
                        self.memory.flush_node_list(q);
                        break 'l30;
                    }
                    _ => {
                        self.bad_exp(769)?;
                        continue 'l20_loop;
                    }
                };
                self.get_x_next()?;
                break 'l20_loop;
            };
        };
        if self.scanner.cur_cmd == LEFT_BRACKET {
            if self.parser.cur_type >= KNOWN {
                p = self.stash_cur_exp()?;
                self.get_x_next()?;
                self.scan_expression()?;
                if self.scanner.cur_cmd != COMMA {
                    self.back_input()?;
                    self.back_expr()?;
                    self.scanner.cur_cmd = LEFT_BRACKET;
                    self.scanner.cur_mod = 0;
                    self.scanner.cur_sym = Pointer(2360);
                    self.parser.unstash_cur_exp(p, &mut self.memory);
                } else {
                    q = self.stash_cur_exp()?;
                    self.get_x_next()?;
                    self.scan_expression()?;
                    if self.scanner.cur_cmd != RIGHT_BRACKET {
                        self.missing_err(93);
                        self.errors.help_ptr = 3;
                        self.errors.help_line[2] = 801;
                        self.errors.help_line[1] = 802;
                        self.errors.help_line[0] = 697;
                        self.back_error()?;
                    }
                    r = self.stash_cur_exp()?;
                    self.make_exp_copy(q)?;
                    self.do_binary(r, MINUS)?;
                    self.do_binary(p, TIMES)?;
                    self.do_binary(q, PLUS)?;
                    self.get_x_next()?;
                };
            }
        }
        Ok(())
    }

    /// Here is a comparatively simple routine that is used to scan the
    /// `suffix` parameters of a macro.
    ///
    /// §860
    pub fn scan_suffix(&mut self) -> Result<(), Exit> {
        let mut h: Pointer = Pointer(0);
        let mut t: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        h = self.get_avail()?;
        t = h;
        'l30: loop {
            if self.scanner.cur_cmd == LEFT_BRACKET {
                self.get_x_next()?;
                self.scan_expression()?;
                if self.parser.cur_type != KNOWN {
                    self.bad_subscript()?;
                }
                if self.scanner.cur_cmd != RIGHT_BRACKET {
                    self.missing_err(93);
                    self.errors.help_ptr = 3;
                    self.errors.help_line[2] = 803;
                    self.errors.help_line[1] = 802;
                    self.errors.help_line[0] = 697;
                    self.back_error()?;
                }
                self.scanner.cur_cmd = NUMERIC_TOKEN;
                self.scanner.cur_mod = self.parser.cur_exp;
            }
            if self.scanner.cur_cmd == NUMERIC_TOKEN {
                p = self.new_num_tok(Scaled(self.scanner.cur_mod))?;
            } else if self.scanner.cur_cmd == TAG_TOKEN
                || self.scanner.cur_cmd == INTERNAL_QUANTITY
            {
                p = self.get_avail()?;
                self.memory.set_info(p, self.scanner.cur_sym);
            } else {
                break 'l30;
            };
            self.memory.set_link(t, p);
            t = p;
            self.get_x_next()?;
        };
        self.parser.cur_exp = self.memory.link(h).0;
        self.memory.set_link(h, self.memory.avail);
        self.memory.avail = h;
        self.parser.cur_type = TOKEN_LIST;
        Ok(())
    }
}
