//! Token lists.
//!
//! Methods of [`Mf`]:
//!
//! - [`show_token_list`](crate::Mf::show_token_list): The procedure `show_token_list`, which prints a symbolic form of the token list that starts at a given node `p`, illustrates these conventions.
//! - [`new_num_tok`](crate::Mf::new_num_tok): A numeric token is created by the following trivial routine.
//! - [`flush_token_list`](crate::Mf::flush_token_list): A token list is a singly linked list of nodes in `mem`, where each node contains a token and a link.
//! - [`delete_mac_ref`](crate::Mf::delete_mac_ref): `p` points to the reference count of a macro list that is losing one reference.
//! - [`show_macro`](crate::Mf::show_macro): The following subroutine displays a macro, given a pointer to its reference count.
//! - [`print_capsule`](crate::Mf::print_capsule): The following procedures have been declared `forward` with no parameters, because the author dislikes Pascal’s convention about `forward` procedures with parameters.
//! - [`token_recycle`](crate::Mf::token_recycle)
//!
//! # Token lists
//!
//! Part 14 of the book, §214 to §227.
//!
//! ## §214
//!
//! A METAFONT token is either symbolic or numeric or a string, or it denotes
//! a macro parameter or capsule; so there are five corresponding ways to encode it
//! internally: (1) A symbolic token whose hash code is `p`
//! is represented by the number `p`, in the [`info`] field of a single-word
//! node in [`mem`]. (2) A numeric token whose [`scaled`] value is `v` is
//! represented in a two-word node of [`mem`]; the [`type`] field is [`known`],
//! the [`name_type`] field is [`token`], and the [`value`] field holds `v`.
//! The fact that this token appears in a two-word node rather than a
//! one-word node is, of course, clear from the node address.
//! (3) A string token is also represented in a two-word node; the [`type`]
//! field is [`string_type`], the [`name_type`] field is [`token`], and the
//! [`value`] field holds the corresponding `str_number`.  (4) Capsules have
//! `name_type=capsule`, and their [`type`] and [`value`] fields represent
//! arbitrary values (in ways to be explained later).  (5) Macro parameters
//! are like symbolic tokens in that they appear in [`info`] fields of
//! one-word nodes. The `k`th parameter is represented by `expr_base+k` if it
//! is of type `expr`, or by `suffix_base+k` if it is of type `suffix`, or
//! by `text_base+k` if it is of type [`text`].  (Here `0<=k<param_size`.)
//! Actual values of these parameters are kept in a separate stack, as we will
//! see later.  The constants `expr_base`, `suffix_base`, and `text_base` are,
//! of course, chosen so that there will be no confusion between symbolic
//! tokens and parameters of various types.
//!
//! It turns out that `value(null)=0`, because `null=null_coords`;
//! we will make use of this coincidence later.
//!
//! Incidentally, while we’re speaking of coincidences, we might note that
//! the ‘[`type`]’ field of a node has nothing to do with “type” in a
//! printer’s sense. It’s curious that the same word is used in such different ways.
//!
//! ## §221
//!
//! Strictly speaking, a genuine token will never have `info(p)=0`.
//! But we will see later (in the definition of attribute nodes) that
//! it is convenient to let `info(p)=0` stand for ‘`[]`’.
//!
//! [`info`]: crate::memory::Memory::info
//! [`known`]: crate::symbols::commands::KNOWN
//! [`mem`]: field@crate::memory::Memory::mem
//! [`name_type`]: crate::memory::Memory::name_type
//! [`scaled`]: crate::arith::Scaled
//! [`string_type`]: crate::symbols::commands::STRING_TYPE
//! [`text`]: crate::symbols::Symbols::text
//! [`token`]: crate::symbols::commands::TOKEN
//! [`type`]: crate::memory::Memory::type_
//! [`value`]: crate::memory::Memory::value

use crate::Mf;
use crate::config::{ERROR_LINE, HALF_ERROR_LINE, MEM_MIN};
use crate::strings::{MAX_STR_REF, PoolPointer};
use crate::arith::Scaled;
use crate::errors::Exit;
use crate::memory::{Memory, Pointer};
use crate::symbols::commands::*;
use pascal_rt::code;

/// Preface to a macro with an undelimited `expr` parameter.
///
/// §226
pub const EXPR_MACRO: i32 = 4;

/// Preface to a macro defined with a parameter list.
///
/// §226
pub const GENERAL_MACRO: i32 = 0;

/// Preface to a macro with undelimited ‘`expr` `x` `of` `y`’ parameters.
///
/// §226
pub const OF_MACRO: i32 = 5;

/// Preface to a macro with a `primary` parameter.
///
/// §226
pub const PRIMARY_MACRO: i32 = 1;

/// Preface to a macro with a `secondary` parameter.
///
/// §226
pub const SECONDARY_MACRO: i32 = 2;

/// Preface to a macro with an undelimited `suffix` parameter.
///
/// §226
pub const SUFFIX_MACRO: i32 = 6;

/// Preface to a macro with a `tertiary` parameter.
///
/// §226
pub const TERTIARY_MACRO: i32 = 3;

/// Preface to a macro with an undelimited [`text`] parameter.
///
/// §226
///
/// [`text`]: crate::symbols::Symbols::text
pub const TEXT_MACRO: i32 = 7;

/// The number of words in a large token node.
///
/// §214
pub const TOKEN_NODE_SIZE: i32 = 2;

/// A clue to the name of this value.
///
/// §214
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NameType(pub i32);

code!(NameType);

/// Identifies what kind of value this is.
///
/// §214
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Type(pub i32);

code!(Type);

/// Token lists.
pub struct TokenLists {
    /// (global) parameter to the `forward` procedures.
    ///
    /// §225
    pub g_pointer: Pointer,
}

impl Default for TokenLists {
    fn default() -> Self {
        TokenLists {
            g_pointer: Pointer(0),
        }
    }
}

impl Memory {
    /// Identifies what kind of value this is.
    ///
    /// §214
    pub fn type_(&self, p: Pointer) -> Type {
        Type(self.mem[p.index()].hh.b0())
    }

    /// Identifies what kind of value this is.
    ///
    /// §214
    pub fn set_type(&mut self, p: Pointer, v: Type) {
        self.mem[p.index()].hh.set_b0(v.0);
    }

    /// A clue to the name of this value.
    ///
    /// §214
    pub fn name_type(&self, p: Pointer) -> NameType {
        NameType(self.mem[p.index()].hh.b1())
    }

    /// A clue to the name of this value.
    ///
    /// §214
    pub fn set_name_type(&mut self, p: Pointer, v: NameType) {
        self.mem[p.index()].hh.set_b1(v.0);
    }

    /// The value stored in a large token node.
    ///
    /// §214
    pub fn value(&self, p: Pointer) -> i32 {
        self.mem[(p + 1).index()].int()
    }

    /// The value stored in a large token node.
    ///
    /// §214
    pub fn set_value(&mut self, p: Pointer, v: i32) {
        self.mem[(p + 1).index()].set_int(v);
    }
}

/// # Token lists
///
/// See [`memory::tokens`](crate::memory::tokens).
impl Mf {
    /// The procedure `show_token_list`, which prints a symbolic form of
    /// the token list that starts at a given node `p`, illustrates these
    /// conventions. The token list being displayed should not begin with a reference
    /// count. However, the procedure is intended to be fairly robust, so that if the
    /// memory links are awry or if `p` is not really a pointer to a token list,
    /// almost nothing catastrophic can happen.
    ///
    /// An additional parameter `q` is also given; this parameter is either null
    /// or it points to a node in the token list where a certain magic computation
    /// takes place that will be explained later. (Basically, `q` is non-null when
    /// we are printing the two-line context information at the time of an error
    /// message; `q` marks the place corresponding to where the second line
    /// should begin.)
    ///
    /// The generation will stop, and ‘`ETC.`’ will be printed, if the length
    /// of printing exceeds a given limit `l`; the length of printing upon entry is
    /// assumed to be a given amount called `null_tally`. (Note that
    /// `show_token_list` sometimes uses itself recursively to print
    /// variable names within a capsule.)
    ///
    /// Unusual entries are printed in the form of all-caps tokens
    /// preceded by a space, e.g., ‘`BAD`’.
    ///
    /// §217
    pub fn show_token_list(
        &mut self,
        mut p: i32,
        mut q: i32,
        mut l: i32,
        mut null_tally: i32,
    ) -> Result<(), Exit> {
        let mut class: i32 = 0;
        let mut c: i32 = 0;
        let mut r: i32 = 0;
        let mut v: i32 = 0;
        class = PERCENT_CLASS;
        self.printer.tally = null_tally;
        while p != MEM_MIN && self.printer.tally < l {
            if p == q {
                self.printer.first_count = self.printer.tally;
                self.printer.trick_count = self.printer.tally + 1 + ERROR_LINE
                    - HALF_ERROR_LINE;
                if self.printer.trick_count < ERROR_LINE {
                    self.printer.trick_count = ERROR_LINE;
                }
            }
            c = LETTER_CLASS;
            if p < MEM_MIN || p > self.memory.mem_end.0 {
                self.print(493);
                return Ok(());
            }
            if p < self.memory.hi_mem_min.0 {
                if self.memory.name_type(Pointer(p)) == TOKEN {
                    if self.memory.type_(Pointer(p)) == KNOWN {
                        if class == DIGIT_CLASS {
                            self.print_char(32);
                        }
                        v = self.memory.value(Pointer(p));
                        if v < 0 {
                            if class == LEFT_BRACKET_CLASS {
                                self.print_char(32);
                            }
                            self.print_char(91);
                            self.print_scaled(Scaled(v));
                            self.print_char(93);
                            c = RIGHT_BRACKET_CLASS;
                        } else {
                            self.print_scaled(Scaled(v));
                            c = DIGIT_CLASS;
                        };
                    } else if self.memory.type_(Pointer(p)) != STRING_TYPE {
                        self.print(496);
                    } else {
                        self.print_char(34);
                        self.slow_print(self.memory.value(Pointer(p)));
                        self.print_char(34);
                        c = STRING_CLASS;
                    };
                } else if self.memory.name_type(Pointer(p)) != CAPSULE
                    || self.memory.type_(Pointer(p)) < VACUOUS
                    || self.memory.type_(Pointer(p)) > INDEPENDENT
                {
                    self.print(496);
                } else {
                    self.token_lists.g_pointer = Pointer(p);
                    self.print_capsule()?;
                    c = RIGHT_PAREN_CLASS;
                };
            } else {
                r = self.memory.info(Pointer(p)).0;
                if r >= 2370 {
                    if r < 2520 {
                        self.print(498);
                        r -= 2370;
                    } else if r < 2670 {
                        self.print(499);
                        r -= 2520;
                    } else {
                        self.print(500);
                        r -= 2670;
                    };
                    self.print_int(r);
                    self.print_char(41);
                    c = RIGHT_PAREN_CLASS;
                } else if r < 1 {
                    if r == 0 {
                        if class == LEFT_BRACKET_CLASS {
                            self.print_char(32);
                        }
                        self.print(497);
                        c = RIGHT_BRACKET_CLASS;
                    } else {
                        self.print(494);
                    };
                } else {
                    r = self.symbols.text(Pointer(r));
                    if r < 0 || r >= self.strings.str_ptr {
                        self.print(495);
                    } else {
                        c = self
                            .internals
                            .char_class[self
                            .strings
                            .str_pool[PoolPointer(
                                self.strings.str_start[r as usize] as i32,
                            )
                            .index()] as i32 as usize] as i32;
                        if c == class {
                            match c {
                                LETTER_CLASS => {
                                    self.print_char(46);
                                }
                                5 | 6 | 7 | 8 => {}
                                _ => {
                                    self.print_char(32);
                                }
                            };
                        }
                        self.slow_print(r);
                    };
                };
            };
            class = c;
            p = self.memory.link(Pointer(p)).0;
        }
        if p != MEM_MIN {
            self.print(492);
        }
        Ok(())
    }

    /// A numeric token is created by the following trivial routine.
    ///
    /// §215
    pub fn new_num_tok(&mut self, mut v: Scaled) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        p = self.get_node(TOKEN_NODE_SIZE)?;
        self.memory.set_value(p, v.0);
        self.memory.set_type(p, KNOWN);
        self.memory.set_name_type(p, TOKEN);
        ret = p;
        Ok(ret)
    }

    /// A token list is a singly linked list of nodes in [`mem`], where
    /// each node contains a token and a link.  Here’s a subroutine that gets rid
    /// of a token list when it is no longer needed.
    ///
    /// §216
    ///
    /// [`mem`]: field@crate::memory::Memory::mem
    pub fn flush_token_list(&mut self, mut p: Pointer) -> Result<(), Exit> {
        let mut q: Pointer = Pointer(0);
        while p != MEM_MIN {
            q = p;
            p = self.memory.link(p);
            if q >= self.memory.hi_mem_min {
                self.memory.set_link(q, self.memory.avail);
                self.memory.avail = q;
            } else {
                match self.memory.type_(q) {
                    VACUOUS | BOOLEAN_TYPE | KNOWN => {}
                    STRING_TYPE => {
                        if (self.strings.str_ref[self.memory.value(q) as usize] as i32)
                            < MAX_STR_REF
                        {
                            if self.strings.str_ref[self.memory.value(q) as usize] as i32
                                > 1
                            {
                                self.strings.str_ref[self.memory.value(q) as usize] = (self
                                    .strings
                                    .str_ref[self.memory.value(q) as usize] as i32 - 1) as u8;
                            } else {
                                self.strings.flush_string(self.memory.value(q));
                            };
                        }
                    }
                    UNKNOWN_BOOLEAN
                    | UNKNOWN_STRING
                    | UNKNOWN_PEN
                    | UNKNOWN_PICTURE
                    | UNKNOWN_PATH
                    | PEN_TYPE
                    | PATH_TYPE
                    | FUTURE_PEN
                    | PICTURE_TYPE
                    | PAIR_TYPE
                    | TRANSFORM_TYPE
                    | Type(DEPENDENT)
                    | Type(PROTO_DEPENDENT)
                    | INDEPENDENT => {
                        self.token_lists.g_pointer = q;
                        self.token_recycle()?;
                    }
                    _ => {
                        return Err(Exit::Confusion(491));
                    }
                };
                self.memory.free_node(q, TOKEN_NODE_SIZE);
            };
        }
        Ok(())
    }

    /// `p` points to the reference count of a macro list that is losing one reference.
    ///
    /// Macro definitions are kept in METAFONT’s memory in the form of token lists
    /// that have a few extra one-word nodes at the beginning.
    ///
    /// The first node contains a reference count that is used to tell when the
    /// list is no longer needed. To emphasize the fact that a reference count is
    /// present, we shall refer to the [`info`] field of this special node as the
    /// `ref_count` field.
    ///
    /// The next node or nodes after the reference count serve to describe the
    /// formal parameters. They consist of zero or more parameter tokens followed
    /// by a code for the type of macro.
    ///
    /// §226
    ///
    /// [`info`]: crate::memory::Memory::info
    pub fn delete_mac_ref(&mut self, mut p: Pointer) -> Result<(), Exit> {
        if self.memory.info(p) == MEM_MIN {
            self.flush_token_list(p)?;
        } else {
            self.memory.set_info(p, self.memory.info(p) - 1);
        };
        Ok(())
    }

    /// The following subroutine displays a macro, given a pointer to its
    /// reference count.
    ///
    /// §227
    pub fn show_macro(
        &mut self,
        mut p: Pointer,
        mut q: i32,
        mut l: i32,
    ) -> Result<(), Exit> {
        let mut r: Pointer = Pointer(0);
        p = self.memory.link(p);
        while self.memory.info(p) > TEXT_MACRO {
            r = self.memory.link(p);
            self.memory.set_link(p, Pointer(MEM_MIN));
            self.show_token_list(p.0, MEM_MIN, l, 0)?;
            self.memory.set_link(p, r);
            p = r;
            if l > 0 {
                l -= self.printer.tally;
            } else {
                return Ok(());
            };
        }
        self.printer.tally = 0;
        match self.memory.info(p) {
            Pointer(GENERAL_MACRO) => {
                self.print(501);
            }
            Pointer(PRIMARY_MACRO)
            | Pointer(SECONDARY_MACRO)
            | Pointer(TERTIARY_MACRO) => {
                self.print_char(60);
                self.print_cmd_mod(PARAM_TYPE.0, self.memory.info(p).0)?;
                self.print(502);
            }
            Pointer(EXPR_MACRO) => {
                self.print(503);
            }
            Pointer(OF_MACRO) => {
                self.print(504);
            }
            Pointer(SUFFIX_MACRO) => {
                self.print(505);
            }
            Pointer(TEXT_MACRO) => {
                self.print(506);
            }
            _ => {}
        };
        self.show_token_list(self.memory.link(p).0, q, l - self.printer.tally, 0)?;
        Ok(())
    }

    /// The following procedures have been declared `forward` with no parameters,
    /// because the author dislikes Pascal’s convention about `forward` procedures
    /// with parameters. It was necessary to do something, because [`show_token_list`]
    /// is recursive (although the recursion is limited to one level), and because
    /// [`flush_token_list`] is syntactically (but not semantically) recursive.
    ///
    /// §224
    ///
    /// [`flush_token_list`]: crate::Mf::flush_token_list
    /// [`show_token_list`]: crate::Mf::show_token_list
    pub fn print_capsule(&mut self) -> Result<(), Exit> {
        self.print_char(40);
        self.print_exp(self.token_lists.g_pointer, 0)?;
        self.print_char(41);
        Ok(())
    }

    /// §224
    pub fn token_recycle(&mut self) -> Result<(), Exit> {
        self.recycle_value(self.token_lists.g_pointer)?;
        Ok(())
    }
}
