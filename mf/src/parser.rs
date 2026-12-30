//! Parsing expressions.
//!
//! Methods of [`Mf`]:
//!
//! - [`print_dp`](crate::Mf::print_dp)
//! - [`stash_cur_exp`](crate::Mf::stash_cur_exp): Capsules are two-word nodes that have a similar meaning to `cur_type` and `cur_exp`.
//! - [`print_exp`](crate::Mf::print_exp): The following procedure prints the values of expressions in an abbreviated format.
//! - [`disp_err`](crate::Mf::disp_err): When errors are detected during parsing, it is often helpful to display an expression just above the error message, using `exp_err` or `disp_err` instead of `print_err`.
//! - [`recycle_value`](crate::Mf::recycle_value): There’s a much more general procedure that is capable of releasing the storage associated with any two-word value packet.
//! - [`flush_cur_exp`](crate::Mf::flush_cur_exp): If `cur_type` and `cur_exp` contain relevant information that should be recycled, we will use the following procedure, which changes `cur_type` to `known` and stores a given value in `cur_exp`.
//! - [`flush_error`](crate::Mf::flush_error): Here are some routines that provide handy combinations of actions that are often needed during error recovery.
//! - [`put_get_error`](crate::Mf::put_get_error)
//! - [`put_get_flush_error`](crate::Mf::put_get_flush_error)
//!
//! # Introduction to the parsing routines
//!
//! Part 39 of the book, §796 to §822.
//!
//! ## §796
//!
//! We come now to the central nervous system that sparks many of METAFONT’s activities.
//! By evaluating expressions, from their primary constituents to ever larger
//! subexpressions, METAFONT builds the structures that ultimately define fonts of type.
//!
//! Four mutually recursive subroutines are involved in this process: We call them
//!
//! ~~~text
//! scan_primary, scan_secondary, scan_tertiary,
//! and scan_expression.
//! ~~~
//!
//! Each of them is parameterless and begins with the first token to be scanned
//! already represented in [`cur_cmd`], [`cur_mod`], and [`cur_sym`]. After execution,
//! the value of the primary or secondary or tertiary or expression that was
//! found will appear in the global variables [`cur_type`] and [`cur_exp`]. The
//! token following the expression will be represented in [`cur_cmd`], [`cur_mod`],
//! and [`cur_sym`].
//!
//! Technically speaking, the parsing algorithms are “LL(1),” more or less;
//! backup mechanisms have been added in order to provide reasonable error
//! recovery.
//!
//! ## §798
//!
//! Many different kinds of expressions are possible, so it is wise to have
//! precise descriptions of what [`cur_type`] and [`cur_exp`] mean in all cases:
//!
//! - `cur_type=vacuous` means that this expression didn’t turn out to have a
//! value at all, because it arose from a `begingroup``…``endgroup`
//! construction in which there was no expression before the `endgroup`.
//! In this case [`cur_exp`] has some irrelevant value.
//!
//! - `cur_type=boolean_type` means that [`cur_exp`] is either [`true_code`]
//! or [`false_code`].
//!
//! - `cur_type=unknown_boolean` means that [`cur_exp`] points to a capsule
//! node that is in
//! a ring of equivalent booleans whose value has not yet been defined.
//!
//! - `cur_type=string_type` means that [`cur_exp`] is a string number (i.e., an
//! integer in the range `0<=cur_exp<str_ptr`). That string’s reference count
//! includes this particular reference.
//!
//! - `cur_type=unknown_string` means that [`cur_exp`] points to a capsule
//! node that is in
//! a ring of equivalent strings whose value has not yet been defined.
//!
//! - `cur_type=pen_type` means that [`cur_exp`] points to a pen header node. This
//! node contains a reference count, which takes account of this particular
//! reference.
//!
//! - `cur_type=unknown_pen` means that [`cur_exp`] points to a capsule
//! node that is in
//! a ring of equivalent pens whose value has not yet been defined.
//!
//! - `cur_type=future_pen` means that [`cur_exp`] points to a knot list that
//! should eventually be made into a pen. Nobody else points to this particular
//! knot list. The [`future_pen`] option occurs only as an output of [`scan_primary`]
//! and [`scan_secondary`], not as an output of [`scan_tertiary`] or [`scan_expression`].
//!
//! - `cur_type=path_type` means that [`cur_exp`] points to the first node of
//! a path; nobody else points to this particular path. The control points of
//! the path will have been chosen.
//!
//! - `cur_type=unknown_path` means that [`cur_exp`] points to a capsule
//! node that is in
//! a ring of equivalent paths whose value has not yet been defined.
//!
//! - `cur_type=picture_type` means that [`cur_exp`] points to an edges header node.
//! Nobody else points to this particular set of edges.
//!
//! - `cur_type=unknown_picture` means that [`cur_exp`] points to a capsule
//! node that is in
//! a ring of equivalent pictures whose value has not yet been defined.
//!
//! - `cur_type=transform_type` means that [`cur_exp`] points to a [`transform_type`]
//! capsule node. The [`value`] part of this capsule
//! points to a transform node that contains six numeric values,
//! each of which is [`independent`], [`dependent`], [`proto_dependent`], or [`known`].
//!
//! - `cur_type=pair_type` means that [`cur_exp`] points to a capsule
//! node whose type is [`pair_type`]. The [`value`] part of this capsule
//! points to a pair node that contains two numeric values,
//! each of which is [`independent`], [`dependent`], [`proto_dependent`], or [`known`].
//!
//! - `cur_type=known` means that [`cur_exp`] is a [`scaled`] value.
//!
//! - `cur_type=dependent` means that [`cur_exp`] points to a capsule node whose type
//! is [`dependent`]. The [`dep_list`] field in this capsule points to the associated
//! dependency list.
//!
//! - `cur_type=proto_dependent` means that [`cur_exp`] points to a [`proto_dependent`]
//! capsule node. The [`dep_list`] field in this capsule
//! points to the associated dependency list.
//!
//! - `cur_type=independent` means that [`cur_exp`] points to a capsule node
//! whose type is [`independent`]. This somewhat unusual case can arise, for
//! example, in the expression
//! ‘`x+begingroup string x; 0 endgroup`’.
//!
//! - `cur_type=token_list` means that [`cur_exp`] points to a linked list of
//! tokens.
//!
//! The possible settings of [`cur_type`] have been listed here in increasing
//! numerical order. Notice that [`cur_type`] will never be [`numeric_type`] or
//! [`suffixed_macro`] or [`unsuffixed_macro`], although variables of those types
//! are allowed.  Conversely, METAFONT has no variables of type [`vacuous`] or
//! [`token_list`].
//!
//! ## §804
//!
//! Values of type `picture`, `path`, and `pen` are displayed verbosely
//! in the log file only, unless the user has given a positive value to
//! `tracingonline`.
//!
//! ## §806
//!
//! The displayed name of a variable in a ring will not be a capsule unless
//! the ring consists entirely of capsules.
//!
//! ## §812
//!
//! When an independent variable disappears, it simply fades away, unless
//! something depends on it. In the latter case, a dependent variable whose
//! coefficient of dependence is maximal will take its place.
//! The relevant algorithm is due to Ignacio A. Zabala, who implemented it
//! as part of his Ph.D. thesis (Stanford University, December 1982).
//!
//! For example, suppose that variable `x` is being recycled, and that the
//! only variables depending on `x` are `y=2x+a` and `z=x+b`. In this case
//! we want to make `y` independent and `z=.5y-.5a+b`; no other variables
//! will depend on `y`. If `tracingequations>0` in this situation,
//! we will print ‘`### -2x=-y+a`’.
//!
//! There’s a slight complication, however: An independent variable `x`
//! can occur both in dependency lists and in proto-dependency lists.
//! This makes it necessary to be careful when deciding which coefficient
//! is maximal.
//!
//! Furthermore, this complication is not so slight when
//! a proto-dependent variable is chosen to become independent. For example,
//! suppose that `y=2x+100a` is proto-dependent while `z=x+b` is dependent;
//! then we must change `z=.5y-50a+b` to a proto-dependency, because of the
//! large coefficient ‘50’.
//!
//! In order to deal with these complications without wasting too much time,
//! we shall link together the occurrences of `x` among all the linear
//! dependencies, maintaining separate lists for the dependent and
//! proto-dependent cases.
//!
//! ## §813
//!
//! The code for independency removal makes use of three two-word arrays.
//!
//! ## §816
//!
//! Let `s=max_ptr[t]`. At this point we have `value(s)=±max_c[t]`,
//! and [`info(s)`] points to the dependent variable `pp` of type `t` from
//! whose dependency list we have removed node `s`. We must reinsert
//! node `s` into the dependency list, with coefficient `-1.0`, and with
//! `pp` as the new independent variable. Since `pp` will have a larger serial
//! number than any other variable, we can put node `s` at the head of the
//! list.
//!
//! ## §817
//!
//! Now `(-v)` times the formerly independent variable `p` is being replaced
//! by the dependency list `s`.
//!
//! ## §818
//!
//! Finally, there are dependent and proto-dependent variables whose
//! dependency lists must be brought up to date.
//!
//! ## §821
//!
//! A global variable called [`var_flag`] is set to a special command code
//! just before METAFONT calls [`scan_expression`], if the expression should be
//! treated as a variable when this command code immediately follows. For
//! example, [`var_flag`] is set to [`assignment`] at the beginning of a
//! statement, because we want to know the *location* of a variable at
//! the left of ‘`:=`’, not the *value* of that variable.
//!
//! The [`scan_expression`] subroutine calls [`scan_tertiary`],
//! which calls [`scan_secondary`], which calls [`scan_primary`], which sets
//! `var_flag:=0`. In this way each of the scanning routines “knows”
//! when it has been called with a special [`var_flag`], but [`var_flag`] is
//! usually zero.
//!
//! A variable preceding a command that equals [`var_flag`] is converted to a
//! token list rather than a value. Furthermore, an ‘`=`’ sign following an
//! expression with `var_flag=assignment` is not considered to be a relation
//! that produces boolean expressions.
//!
//! [`assignment`]: crate::symbols::commands::ASSIGNMENT
//! [`cur_cmd`]: field@crate::input::lexer::Scanner::cur_cmd
//! [`cur_exp`]: field@crate::parser::Parser::cur_exp
//! [`cur_mod`]: field@crate::input::lexer::Scanner::cur_mod
//! [`cur_sym`]: field@crate::input::lexer::Scanner::cur_sym
//! [`cur_type`]: field@crate::parser::Parser::cur_type
//! [`dep_list`]: crate::memory::Memory::dep_list
//! [`dependent`]: crate::symbols::commands::DEPENDENT
//! [`false_code`]: crate::symbols::commands::FALSE_CODE
//! [`future_pen`]: crate::symbols::commands::FUTURE_PEN
//! [`independent`]: crate::symbols::commands::INDEPENDENT
//! [`info(s)`]: crate::memory::Memory::info
//! [`known`]: crate::symbols::commands::KNOWN
//! [`numeric_type`]: crate::symbols::commands::NUMERIC_TYPE
//! [`pair_type`]: crate::symbols::commands::PAIR_TYPE
//! [`proto_dependent`]: crate::symbols::commands::PROTO_DEPENDENT
//! [`scaled`]: crate::arith::Scaled
//! [`scan_expression`]: crate::Mf::scan_expression
//! [`scan_primary`]: crate::Mf::scan_primary
//! [`scan_secondary`]: crate::Mf::scan_secondary
//! [`scan_tertiary`]: crate::Mf::scan_tertiary
//! [`suffixed_macro`]: crate::symbols::commands::SUFFIXED_MACRO
//! [`token_list`]: crate::symbols::commands::TOKEN_LIST
//! [`transform_type`]: crate::symbols::commands::TRANSFORM_TYPE
//! [`true_code`]: crate::symbols::commands::TRUE_CODE
//! [`unsuffixed_macro`]: crate::symbols::commands::UNSUFFIXED_MACRO
//! [`vacuous`]: crate::symbols::commands::VACUOUS
//! [`value`]: crate::memory::Memory::value
//! [`var_flag`]: field@crate::parser::Parser::var_flag

use crate::Mf;
use crate::config::MEM_MIN;
use crate::strings::MAX_STR_REF;
use crate::arith::{Fraction, Scaled, round_fraction};
use crate::print::{TERM_AND_LOG, TERM_ONLY};
use crate::errors::{ERROR_STOP_MODE, Exit};
use crate::memory::{Memory, Pointer};
use crate::memory::tokens::Type;
use crate::symbols::commands::*;
use crate::variables::VALUE_NODE_SIZE;
use crate::input::lexer::CurCmd;
use crate::equations::{DEP_NODE_SIZE, S_SCALE};
use pascal_rt::boxed;

pub mod primary;
pub mod secondary;
pub mod operations;

/// Parsing expressions.
pub struct Parser {
    /// The type of the expression just found.
    ///
    /// §796
    pub cur_type: Type,
    /// The value of the expression just found.
    ///
    /// §796
    pub cur_exp: i32,
    /// Max coefficient magnitude.
    ///
    /// §813
    pub max_c: Box<[i32]>,
    /// Where `p` occurs with [`max_c`].
    ///
    /// §813
    ///
    /// [`max_c`]: field@crate::parser::Parser::max_c
    pub max_ptr: Box<[u16]>,
    /// Other occurrences of `p`.
    ///
    /// §813
    pub max_link: Box<[u16]>,
    /// Command that wants a variable.
    ///
    /// §821
    pub var_flag: CurCmd,
}

impl Default for Parser {
    fn default() -> Self {
        Parser {
            cur_type: Type(0),
            cur_exp: 0,
            max_c: boxed(2),
            max_ptr: boxed(2),
            max_link: boxed(2),
            var_flag: CurCmd(0),
        }
    }
}

impl Parser {
    /// The inverse of [`stash_cur_exp`] is the following procedure, which
    /// deletes an unnecessary capsule and puts its contents into [`cur_type`]
    /// and [`cur_exp`].
    ///
    /// The program steps of METAFONT can be divided into two categories: those in
    /// which [`cur_type`] and [`cur_exp`] are “alive” and those in which they are
    /// “dead,” in the sense that [`cur_type`] and [`cur_exp`] contain relevant
    /// information or not. It’s important not to ignore them when they’re alive,
    /// and it’s important not to pay attention to them when they’re dead.
    ///
    /// There’s also an intermediate category: If `cur_type=vacuous`, then
    /// [`cur_exp`] is irrelevant, hence we can proceed without caring if [`cur_type`]
    /// and [`cur_exp`] are alive or dead. In such cases we say that [`cur_type`]
    /// and [`cur_exp`] are *dormant*. It is permissible to call [`get_x_next`]
    /// only when they are alive or dormant.
    ///
    /// The `stash` procedure above assumes that [`cur_type`] and [`cur_exp`]
    /// are alive or dormant. The `unstash` procedure assumes that they are
    /// dead or dormant; it resuscitates them.
    ///
    /// §800
    ///
    /// [`cur_exp`]: field@crate::parser::Parser::cur_exp
    /// [`cur_type`]: field@crate::parser::Parser::cur_type
    /// [`get_x_next`]: crate::Mf::get_x_next
    /// [`stash_cur_exp`]: crate::Mf::stash_cur_exp
    pub fn unstash_cur_exp(&mut self, mut p: Pointer, memory: &mut Memory) {
        self.cur_type = memory.type_(p);
        match self.cur_type {
            UNKNOWN_BOOLEAN
            | UNKNOWN_STRING
            | UNKNOWN_PEN
            | UNKNOWN_PICTURE
            | UNKNOWN_PATH
            | TRANSFORM_TYPE
            | PAIR_TYPE
            | Type(DEPENDENT)
            | Type(PROTO_DEPENDENT)
            | INDEPENDENT => {
                self.cur_exp = p.0;
            }
            _ => {
                self.cur_exp = memory.value(p);
                memory.free_node(p, VALUE_NODE_SIZE);
            }
        };
    }
}

/// # Parsing expressions
///
/// See [`parser`](crate::parser).
impl Mf {
    /// §805
    pub fn print_dp(
        &mut self,
        mut t: Type,
        mut p: Pointer,
        mut verbosity: i32,
    ) -> Result<(), Exit> {
        let mut q: Pointer = Pointer(0);
        q = self.memory.link(p);
        if self.memory.info(q) == MEM_MIN || verbosity > 0 {
            self.print_dependency(p, t.0)?;
        } else {
            self.print(764);
        };
        Ok(())
    }

    /// Capsules are two-word nodes that have a similar meaning
    /// to [`cur_type`] and [`cur_exp`]. Such nodes have `name_type=capsule`,
    /// and their [`type`] field is one of the possibilities for [`cur_type`] listed above.
    /// Also `link<=void` in capsules that aren’t part of a token list.
    ///
    /// The [`value`] field of a capsule is, in most cases, the value that
    /// corresponds to its [`type`], as [`cur_exp`] corresponds to [`cur_type`].
    /// However, when [`cur_exp`] would point to a capsule,
    /// no extra layer of indirection is present; the [`value`]
    /// field is what would have been called [`value(cur_exp)`] if it had not been
    /// encapsulated.  Furthermore, if the type is [`dependent`] or
    /// [`proto_dependent`], the [`value`] field of a capsule is replaced by
    /// [`dep_list`] and [`prev_dep`] fields, since dependency lists in capsules are
    /// always part of the general [`dep_list`] structure.
    ///
    /// The [`get_x_next`] routine is careful not to change the values of [`cur_type`]
    /// and [`cur_exp`] when it gets an expanded token. However, [`get_x_next`] might
    /// call a macro, which might parse an expression, which might execute lots of
    /// commands in a group; hence it’s possible that [`cur_type`] might change
    /// from, say, [`unknown_boolean`] to [`boolean_type`], or from [`dependent`] to
    /// [`known`] or [`independent`], during the time [`get_x_next`] is called. The
    /// programs below are careful to stash sensitive intermediate results in
    /// capsules, so that METAFONT’s generality doesn’t cause trouble.
    ///
    /// Here’s a procedure that illustrates these conventions. It takes
    /// the contents of `(cur_type,cur_exp)`
    /// and stashes them away in a
    /// capsule. It is not used when `cur_type=token_list`.
    /// After the operation, `cur_type=vacuous`; hence there is no need to
    /// copy path lists or to update reference counts, etc.
    ///
    /// The special link `void` is put on the capsule returned by
    /// `stash_cur_exp`, because this procedure is used to store macro parameters
    /// that must be easily distinguishable from token lists.
    ///
    /// §799
    ///
    /// [`boolean_type`]: crate::symbols::commands::BOOLEAN_TYPE
    /// [`cur_exp`]: field@crate::parser::Parser::cur_exp
    /// [`cur_type`]: field@crate::parser::Parser::cur_type
    /// [`dep_list`]: crate::memory::Memory::dep_list
    /// [`dependent`]: crate::symbols::commands::DEPENDENT
    /// [`get_x_next`]: crate::Mf::get_x_next
    /// [`independent`]: crate::symbols::commands::INDEPENDENT
    /// [`known`]: crate::symbols::commands::KNOWN
    /// [`prev_dep`]: crate::memory::Memory::prev_dep
    /// [`proto_dependent`]: crate::symbols::commands::PROTO_DEPENDENT
    /// [`type`]: crate::memory::Memory::type_
    /// [`unknown_boolean`]: crate::symbols::commands::UNKNOWN_BOOLEAN
    /// [`value`]: crate::memory::Memory::value
    /// [`value(cur_exp)`]: crate::memory::Memory::value
    pub fn stash_cur_exp(&mut self) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        match self.parser.cur_type {
            UNKNOWN_BOOLEAN
            | UNKNOWN_STRING
            | UNKNOWN_PEN
            | UNKNOWN_PICTURE
            | UNKNOWN_PATH
            | TRANSFORM_TYPE
            | PAIR_TYPE
            | Type(DEPENDENT)
            | Type(PROTO_DEPENDENT)
            | INDEPENDENT => {
                p = Pointer(self.parser.cur_exp);
            }
            _ => {
                p = self.get_node(VALUE_NODE_SIZE)?;
                self.memory.set_name_type(p, CAPSULE);
                self.memory.set_type(p, self.parser.cur_type);
                self.memory.set_value(p, self.parser.cur_exp);
            }
        };
        self.parser.cur_type = VACUOUS;
        self.memory.set_link(p, Pointer(1));
        ret = p;
        Ok(ret)
    }

    /// The following procedure prints the values of expressions in an
    /// abbreviated format. If its first parameter `p` is null, the value of
    /// `(cur_type,cur_exp)` is displayed; otherwise `p` should be a capsule
    /// containing the desired value. The second parameter controls the amount of
    /// output. If it is 0, dependency lists will be abbreviated to
    /// ‘`linearform`’ unless they consist of a single term.  If it is greater
    /// than 1, complicated structures (pens, pictures, and paths) will be displayed
    /// in full.
    ///
    /// §801
    pub fn print_exp(&mut self, mut p: Pointer, mut verbosity: i32) -> Result<(), Exit> {
        let mut restore_cur_exp: bool = false;
        let mut t: Type = Type(0);
        let mut v: i32 = 0;
        let mut q: Pointer = Pointer(0);
        if p != MEM_MIN {
            restore_cur_exp = false;
        } else {
            p = self.stash_cur_exp()?;
            restore_cur_exp = true;
        };
        t = self.memory.type_(p);
        if t < DEPENDENT {
            v = self.memory.value(p);
        } else if t < INDEPENDENT {
            v = self.memory.dep_list(p).0;
        }
        match t {
            VACUOUS => {
                self.print(324);
            }
            BOOLEAN_TYPE => {
                if v == TRUE_CODE {
                    self.print(348);
                } else {
                    self.print(349);
                };
            }
            UNKNOWN_BOOLEAN
            | UNKNOWN_STRING
            | UNKNOWN_PEN
            | UNKNOWN_PICTURE
            | UNKNOWN_PATH
            | NUMERIC_TYPE => {
                self.print_type(t);
                if v != MEM_MIN {
                    self.print_char(32);
                    while self.memory.name_type(Pointer(v)) == CAPSULE && v != p.0 {
                        v = self.memory.value(Pointer(v));
                    }
                    self.print_variable_name(Pointer(v))?;
                }
            }
            STRING_TYPE => {
                self.print_char(34);
                self.slow_print(v);
                self.print_char(34);
            }
            PEN_TYPE | FUTURE_PEN | PATH_TYPE | PICTURE_TYPE => {
                if verbosity <= 1 {
                    self.print_type(t);
                } else {
                    if self.printer.selector == TERM_AND_LOG {
                        if self.internals.internal[12] <= 0 {
                            self.printer.selector = TERM_ONLY;
                            self.print_type(t);
                            self.print(762);
                            self.printer.selector = TERM_AND_LOG;
                        }
                    }
                    match t {
                        PEN_TYPE => {
                            self.print_pen(Pointer(v), 285, false);
                        }
                        FUTURE_PEN => {
                            self.print_path(Pointer(v), 763, false);
                        }
                        PATH_TYPE => {
                            self.print_path(Pointer(v), 285, false);
                        }
                        PICTURE_TYPE => {
                            self.edges.cur_edges = Pointer(v);
                            self.print_edges(285, false, 0, 0);
                        }
                        _ => {}
                    };
                };
            }
            TRANSFORM_TYPE | PAIR_TYPE => {
                if v == MEM_MIN {
                    self.print_type(t);
                } else {
                    self.print_char(40);
                    q = Pointer(
                        v + self.variables.big_node_size[(t.0 - 13) as usize] as i32,
                    );
                    loop {
                        if self.memory.type_(Pointer(v)) == KNOWN {
                            self.print_scaled(Scaled(self.memory.value(Pointer(v))));
                        } else if self.memory.type_(Pointer(v)) == INDEPENDENT {
                            self.print_variable_name(Pointer(v))?;
                        } else {
                            self.print_dp(
                                self.memory.type_(Pointer(v)),
                                self.memory.dep_list(Pointer(v)),
                                verbosity,
                            )?;
                        };
                        v += 2;
                        if v != q.0 {
                            self.print_char(44);
                        }
                        if v == q.0 {
                            break;
                        }
                    };
                    self.print_char(41);
                };
            }
            KNOWN => {
                self.print_scaled(Scaled(v));
            }
            Type(DEPENDENT) | Type(PROTO_DEPENDENT) => {
                self.print_dp(t, Pointer(v), verbosity)?;
            }
            INDEPENDENT => {
                self.print_variable_name(p)?;
            }
            _ => {
                return Err(Exit::Confusion(761));
            }
        };
        if restore_cur_exp {
            self.parser.unstash_cur_exp(p, &mut self.memory);
        }
        Ok(())
    }

    /// When errors are detected during parsing, it is often helpful to
    /// display an expression just above the error message, using `exp_err`
    /// or `disp_err` instead of `print_err`.
    ///
    /// §807
    pub fn disp_err(&mut self, mut p: Pointer, mut s: i32) -> Result<(), Exit> {
        if self.errors.interaction == ERROR_STOP_MODE {}
        self.print_nl(765);
        self.print_exp(p, 1)?;
        if s != 285 {
            self.print_nl(261);
            self.print(s);
        }
        Ok(())
    }

    /// There’s a much more general procedure that is capable of releasing
    /// the storage associated with any two-word value packet.
    ///
    /// §809
    pub fn recycle_value(&mut self, mut p: Pointer) -> Result<(), Exit> {
        let mut t: i32 = 0;
        let mut v: i32 = 0;
        let mut vv: i32 = 0;
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut s: Pointer = Pointer(0);
        let mut pp: Pointer = Pointer(0);
        t = self.memory.type_(p).0;
        if t < DEPENDENT {
            v = self.memory.value(p);
        }
        match Type(t) {
            UNDEFINED | VACUOUS | BOOLEAN_TYPE | KNOWN | NUMERIC_TYPE => {}
            UNKNOWN_BOOLEAN
            | UNKNOWN_STRING
            | UNKNOWN_PEN
            | UNKNOWN_PICTURE
            | UNKNOWN_PATH => {
                self.memory.ring_delete(p);
            }
            STRING_TYPE => {
                if (self.strings.str_ref[v as usize] as i32) < MAX_STR_REF {
                    if self.strings.str_ref[v as usize] as i32 > 1 {
                        self.strings.str_ref[v as usize] = (self
                            .strings
                            .str_ref[v as usize] as i32 - 1) as u8;
                    } else {
                        self.strings.flush_string(v);
                    };
                }
            }
            PEN_TYPE => {
                if self.memory.info(Pointer(v)) == MEM_MIN {
                    self.memory.toss_pen(Pointer(v));
                } else {
                    self.memory.set_info(Pointer(v), self.memory.info(Pointer(v)) - 1);
                };
            }
            PATH_TYPE | FUTURE_PEN => {
                self.memory.toss_knot_list(Pointer(v));
            }
            PICTURE_TYPE => {
                self.memory.toss_edges(Pointer(v));
            }
            PAIR_TYPE | TRANSFORM_TYPE => {
                if v != MEM_MIN {
                    q = Pointer(
                        v + self.variables.big_node_size[(t - 13) as usize] as i32,
                    );
                    loop {
                        q -= 2;
                        self.recycle_value(q)?;
                        if q.0 == v {
                            break;
                        }
                    };
                    self.memory
                        .free_node(
                            Pointer(v),
                            self.variables.big_node_size[(t - 13) as usize] as i32,
                        );
                }
            }
            Type(DEPENDENT) | Type(PROTO_DEPENDENT) => {
                q = self.memory.dep_list(p);
                while self.memory.info(q) != MEM_MIN {
                    q = self.memory.link(q);
                }
                self.memory.set_link(self.memory.prev_dep(p), self.memory.link(q));
                self.memory.set_prev_dep(self.memory.link(q), self.memory.prev_dep(p));
                self.memory.set_link(q, Pointer(MEM_MIN));
                self.memory.flush_node_list(self.memory.dep_list(p));
            }
            INDEPENDENT => {
                self.parser.max_c[0] = 0;
                self.parser.max_c[1] = 0;
                self.parser.max_link[0] = MEM_MIN as u16;
                self.parser.max_link[1] = MEM_MIN as u16;
                q = self.memory.link(Pointer(13));
                while q != 13 {
                    s = q + 1;
                    'l30: loop {
                        r = self.memory.link(s);
                        if self.memory.info(r) == MEM_MIN {
                            break 'l30;
                        }
                        if self.memory.info(r) != p {
                            s = r;
                        } else {
                            t = self.memory.type_(q).0;
                            self.memory.set_link(s, self.memory.link(r));
                            self.memory.set_info(r, q);
                            if (self.memory.value(r)).abs()
                                > self.parser.max_c[(t - 17) as usize]
                            {
                                if self.parser.max_c[(t - 17) as usize] > 0 {
                                    self.memory
                                        .set_link(
                                            Pointer(self.parser.max_ptr[(t - 17) as usize] as i32),
                                            Pointer(self.parser.max_link[(t - 17) as usize] as i32),
                                        );
                                    self.parser.max_link[(t - 17) as usize] = Pointer(
                                            self.parser.max_ptr[(t - 17) as usize] as i32,
                                        )
                                        .0 as u16;
                                }
                                self.parser.max_c[(t - 17) as usize] = (self
                                    .memory
                                    .value(r))
                                    .abs();
                                self.parser.max_ptr[(t - 17) as usize] = r.0 as u16;
                            } else {
                                self.memory
                                    .set_link(
                                        r,
                                        Pointer(self.parser.max_link[(t - 17) as usize] as i32),
                                    );
                                self.parser.max_link[(t - 17) as usize] = r.0 as u16;
                            };
                        };
                    };
                    q = self.memory.link(r);
                }
                if self.parser.max_c[0] > 0 || self.parser.max_c[1] > 0 {
                    if self.parser.max_c[0] / 4096 >= self.parser.max_c[1] {
                        t = DEPENDENT;
                    } else {
                        t = PROTO_DEPENDENT;
                    };
                    s = Pointer(self.parser.max_ptr[(t - 17) as usize] as i32);
                    pp = self.memory.info(s);
                    v = self.memory.value(s);
                    if t == DEPENDENT {
                        self.memory.set_value(s, -268435456);
                    } else {
                        self.memory.set_value(s, -65536);
                    };
                    r = self.memory.dep_list(pp);
                    self.memory.set_link(s, r);
                    while self.memory.info(r) != MEM_MIN {
                        r = self.memory.link(r);
                    }
                    q = self.memory.link(r);
                    self.memory.set_link(r, Pointer(MEM_MIN));
                    self.memory.set_prev_dep(q, self.memory.prev_dep(pp));
                    self.memory.set_link(self.memory.prev_dep(pp), q);
                    if self.equations.serial_no > 2147483583 {
                        return Err(
                            Exit::Overflow(587, self.equations.serial_no / S_SCALE),
                        );
                    }
                    self.memory.set_type(pp, INDEPENDENT);
                    self.equations.serial_no += S_SCALE;
                    self.memory.set_value(pp, self.equations.serial_no);
                    if self.parser.cur_exp == pp.0 {
                        if self.parser.cur_type.0 == t {
                            self.parser.cur_type = INDEPENDENT;
                        }
                    }
                    if self.internals.internal[1] > 0 {
                        if self.internals.interesting(p, &mut self.memory) {
                            self.internals
                                .begin_diagnostic(&mut self.errors, &mut self.printer);
                            self.print_nl(767);
                            if v > 0 {
                                self.print_char(45);
                            }
                            if t == DEPENDENT {
                                vv = round_fraction(Fraction(self.parser.max_c[0])).0;
                            } else {
                                vv = self.parser.max_c[1];
                            };
                            if vv != 65536 {
                                self.print_scaled(Scaled(vv));
                            }
                            self.print_variable_name(p)?;
                            while self.memory.value(p) % S_SCALE > 0 {
                                self.print(589);
                                self.memory.set_value(p, self.memory.value(p) - 2);
                            }
                            if t == DEPENDENT {
                                self.print_char(61);
                            } else {
                                self.print(768);
                            };
                            self.print_dependency(s, t)?;
                            self.end_diagnostic(false);
                        }
                    }
                    t = 35 - t;
                    if self.parser.max_c[(t - 17) as usize] > 0 {
                        self.memory
                            .set_link(
                                Pointer(self.parser.max_ptr[(t - 17) as usize] as i32),
                                Pointer(self.parser.max_link[(t - 17) as usize] as i32),
                            );
                        self.parser.max_link[(t - 17) as usize] = Pointer(
                                self.parser.max_ptr[(t - 17) as usize] as i32,
                            )
                            .0 as u16;
                    }
                    if t != DEPENDENT {
                        for i0 in DEPENDENT..=PROTO_DEPENDENT {
                            t = i0;
                            r = Pointer(self.parser.max_link[(t - 17) as usize] as i32);
                            while r != MEM_MIN {
                                q = self.memory.info(r);
                                let t3 = {
                                    let t1 = self.memory.dep_list(q);
                                    let t2 = self
                                        .arith
                                        .make_fraction(self.memory.value(r), -v)
                                        .0;
                                    self.p_plus_fq(t1, t2, s, t, DEPENDENT)?
                                };
                                self.memory.set_dep_list(q, t3);
                                if self.memory.dep_list(q) == self.equations.dep_final {
                                    self.make_known(q, self.equations.dep_final)?;
                                }
                                q = r;
                                r = self.memory.link(r);
                                self.memory.free_node(q, DEP_NODE_SIZE);
                            }
                        }
                    } else {
                        for i4 in DEPENDENT..=PROTO_DEPENDENT {
                            t = i4;
                            r = Pointer(self.parser.max_link[(t - 17) as usize] as i32);
                            while r != MEM_MIN {
                                q = self.memory.info(r);
                                if t == DEPENDENT {
                                    if self.parser.cur_exp == q.0 {
                                        if self.parser.cur_type == DEPENDENT {
                                            self.parser.cur_type = Type(PROTO_DEPENDENT);
                                        }
                                    }
                                    let t5 = self
                                        .equations
                                        .p_over_v(
                                            self.memory.dep_list(q),
                                            Scaled(65536),
                                            DEPENDENT,
                                            PROTO_DEPENDENT,
                                            &mut self.arith,
                                            &mut self.memory,
                                        );
                                    self.memory.set_dep_list(q, t5);
                                    self.memory.set_type(q, Type(PROTO_DEPENDENT));
                                    let t6 = round_fraction(Fraction(self.memory.value(r))).0;
                                    self.memory.set_value(r, t6);
                                }
                                let t9 = {
                                    let t7 = self.memory.dep_list(q);
                                    let t8 = self.arith.make_scaled(self.memory.value(r), -v).0;
                                    self.p_plus_fq(t7, t8, s, PROTO_DEPENDENT, PROTO_DEPENDENT)?
                                };
                                self.memory.set_dep_list(q, t9);
                                if self.memory.dep_list(q) == self.equations.dep_final {
                                    self.make_known(q, self.equations.dep_final)?;
                                }
                                q = r;
                                r = self.memory.link(r);
                                self.memory.free_node(q, DEP_NODE_SIZE);
                            }
                        }
                    };
                    self.memory.flush_node_list(s);
                    if self.equations.fix_needed {
                        self.fix_dependencies()?;
                    }
                    if self.arith.arith_error {
                        self.clear_arith()?;
                    }
                }
            }
            TOKEN_LIST | STRUCTURED => {
                return Err(Exit::Confusion(766));
            }
            UNSUFFIXED_MACRO | Type(SUFFIXED_MACRO) => {
                self.delete_mac_ref(Pointer(self.memory.value(p)))?;
            }
            _ => {}
        };
        self.memory.set_type(p, UNDEFINED);
        Ok(())
    }

    /// If [`cur_type`] and [`cur_exp`] contain relevant information that should
    /// be recycled, we will use the following procedure, which changes [`cur_type`]
    /// to [`known`] and stores a given value in [`cur_exp`]. We can think of [`cur_type`]
    /// and [`cur_exp`] as either alive or dormant after this has been done,
    /// because [`cur_exp`] will not contain a pointer value.
    ///
    /// §808
    ///
    /// [`cur_exp`]: field@crate::parser::Parser::cur_exp
    /// [`cur_type`]: field@crate::parser::Parser::cur_type
    /// [`known`]: crate::symbols::commands::KNOWN
    pub fn flush_cur_exp(&mut self, mut v: Scaled) -> Result<(), Exit> {
        match self.parser.cur_type {
            UNKNOWN_BOOLEAN
            | UNKNOWN_STRING
            | UNKNOWN_PEN
            | UNKNOWN_PICTURE
            | UNKNOWN_PATH
            | TRANSFORM_TYPE
            | PAIR_TYPE
            | Type(DEPENDENT)
            | Type(PROTO_DEPENDENT)
            | INDEPENDENT => {
                self.recycle_value(Pointer(self.parser.cur_exp))?;
                self.memory.free_node(Pointer(self.parser.cur_exp), VALUE_NODE_SIZE);
            }
            PEN_TYPE => {
                if self.memory.info(Pointer(self.parser.cur_exp)) == MEM_MIN {
                    self.memory.toss_pen(Pointer(self.parser.cur_exp));
                } else {
                    self.memory
                        .set_info(
                            Pointer(self.parser.cur_exp),
                            self.memory.info(Pointer(self.parser.cur_exp)) - 1,
                        );
                };
            }
            STRING_TYPE => {
                if (self.strings.str_ref[self.parser.cur_exp as usize] as i32)
                    < MAX_STR_REF
                {
                    if self.strings.str_ref[self.parser.cur_exp as usize] as i32 > 1 {
                        self.strings.str_ref[self.parser.cur_exp as usize] = (self
                            .strings
                            .str_ref[self.parser.cur_exp as usize] as i32 - 1) as u8;
                    } else {
                        self.strings.flush_string(self.parser.cur_exp);
                    };
                }
            }
            FUTURE_PEN | PATH_TYPE => {
                self.memory.toss_knot_list(Pointer(self.parser.cur_exp));
            }
            PICTURE_TYPE => {
                self.memory.toss_edges(Pointer(self.parser.cur_exp));
            }
            _ => {}
        };
        self.parser.cur_type = KNOWN;
        self.parser.cur_exp = v.0;
        Ok(())
    }

    /// Here are some routines that provide handy combinations of actions
    /// that are often needed during error recovery. For example,
    /// ‘`flush_error`’ flushes the current expression, replaces it by
    /// a given value, and calls [`error`].
    ///
    /// Errors often are detected after an extra token has already been scanned.
    /// The ‘`put_get`’ routines put that token back before calling [`error`];
    /// then they get it back again. (Or perhaps they get another token, if
    /// the user has changed things.)
    ///
    /// §820
    ///
    /// [`error`]: crate::Mf::error
    pub fn flush_error(&mut self, mut v: Scaled) -> Result<(), Exit> {
        self.error()?;
        self.flush_cur_exp(v)?;
        Ok(())
    }

    /// §820
    pub fn put_get_error(&mut self) -> Result<(), Exit> {
        self.back_error()?;
        self.get_x_next()?;
        Ok(())
    }

    /// §820
    pub fn put_get_flush_error(&mut self, mut v: Scaled) -> Result<(), Exit> {
        self.put_get_error()?;
        self.flush_cur_exp(v)?;
        Ok(())
    }
}
