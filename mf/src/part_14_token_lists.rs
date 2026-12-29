//! Part 14: Token lists
//!
//! # §214
//!
//! A METAFONT token is either symbolic or numeric or a string, or it denotes
//! a macro parameter or capsule; so there are five corresponding ways to encode it
//! internally: (1) A symbolic token whose hash code is `p`
//! is represented by the number `p`, in the `info` field of a single-word
//! node in `mem`. (2) A numeric token whose `scaled` value is `v` is
//! represented in a two-word node of `mem`; the `type` field is `known`,
//! the `name_type` field is `token`, and the `value` field holds `v`.
//! The fact that this token appears in a two-word node rather than a
//! one-word node is, of course, clear from the node address.
//! (3) A string token is also represented in a two-word node; the `type`
//! field is `string_type`, the `name_type` field is `token`, and the
//! `value` field holds the corresponding `str_number`.  (4) Capsules have
//! `name_type=capsule`, and their `type` and `value` fields represent
//! arbitrary values (in ways to be explained later).  (5) Macro parameters
//! are like symbolic tokens in that they appear in `info` fields of
//! one-word nodes. The `k`th parameter is represented by `expr_base+k` if it
//! is of type `expr`, or by `suffix_base+k` if it is of type `suffix`, or
//! by `text_base+k` if it is of type `text`.  (Here `0<=k<param_size`.)
//! Actual values of these parameters are kept in a separate stack, as we will
//! see later.  The constants `expr_base`, `suffix_base`, and `text_base` are,
//! of course, chosen so that there will be no confusion between symbolic
//! tokens and parameters of various types.
//!
//! It turns out that `value(null)=0`, because `null=null_coords`;
//! we will make use of this coincidence later.
//!
//! Incidentally, while we’re speaking of coincidences, we might note that
//! the ‘`type`’ field of a node has nothing to do with “type” in a
//! printer’s sense. It’s curious that the same word is used in such different ways.
//!
//! # §221
//!
//! Strictly speaking, a genuine token will never have `info(p)=0`.
//! But we will see later (in the definition of attribute nodes) that
//! it is convenient to let `info(p)=0` stand for ‘`[]`’.
use super::*;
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
/// Preface to a macro with an undelimited `text` parameter.
///
/// §226
pub const TEXT_MACRO: i32 = 7;
/// The number of words in a large token node.
///
/// §214
pub const TOKEN_NODE_SIZE: i32 = 2;
impl Mf {
    /// Identifies what kind of value this is.
    ///
    /// §214
    pub fn type_(&self, p: i32) -> i32 {
        self.mem[p as usize].hh_b0()
    }
    /// Identifies what kind of value this is.
    ///
    /// §214
    pub fn set_type(&mut self, p: i32, v: i32) {
        self.mem[p as usize].set_hh_b0(v);
    }
    /// A clue to the name of this value.
    ///
    /// §214
    pub fn name_type(&self, p: i32) -> i32 {
        self.mem[p as usize].hh_b1()
    }
    /// A clue to the name of this value.
    ///
    /// §214
    pub fn set_name_type(&mut self, p: i32, v: i32) {
        self.mem[p as usize].set_hh_b1(v);
    }
    /// The value stored in a large token node.
    ///
    /// §214
    pub fn value(&self, p: i32) -> i32 {
        self.mem[(p + 1) as usize].int()
    }
    /// The value stored in a large token node.
    ///
    /// §214
    pub fn set_value(&mut self, p: i32, v: i32) {
        self.mem[(p + 1) as usize].set_int(v);
    }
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
    ) {
        let mut class: i32 = 0;
        let mut c: i32 = 0;
        let mut r: i32 = 0;
        let mut v: i32 = 0;
        class = PERCENT_CLASS;
        self.tally = null_tally;
        while p != MEM_MIN && self.tally < l {
            if p == q {
                self.first_count = self.tally;
                self.trick_count = self.tally + 1 + ERROR_LINE - HALF_ERROR_LINE;
                if self.trick_count < ERROR_LINE {
                    self.trick_count = ERROR_LINE;
                }
            }
            c = LETTER_CLASS;
            if p < MEM_MIN || p > self.mem_end {
                self.print(493);
                return;
            }
            if p < self.hi_mem_min {
                if self.name_type(p) == TOKEN {
                    if self.type_(p) == KNOWN {
                        if class == DIGIT_CLASS {
                            self.print_char(32);
                        }
                        v = self.value(p);
                        if v < 0 {
                            if class == LEFT_BRACKET_CLASS {
                                self.print_char(32);
                            }
                            self.print_char(91);
                            self.print_scaled(v);
                            self.print_char(93);
                            c = RIGHT_BRACKET_CLASS;
                        } else {
                            self.print_scaled(v);
                            c = DIGIT_CLASS;
                        };
                    } else if self.type_(p) != STRING_TYPE {
                        self.print(496);
                    } else {
                        self.print_char(34);
                        self.slow_print(self.value(p));
                        self.print_char(34);
                        c = STRING_CLASS;
                    };
                } else if self.name_type(p) != CAPSULE || self.type_(p) < VACUOUS
                    || self.type_(p) > INDEPENDENT
                {
                    self.print(496);
                } else {
                    self.g_pointer = p;
                    self.print_capsule();
                    c = RIGHT_PAREN_CLASS;
                };
            } else {
                r = self.info(p);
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
                    r = self.text(r);
                    if r < 0 || r >= self.str_ptr {
                        self.print(495);
                    } else {
                        c = self
                            .char_class[self
                            .str_pool[self.str_start[r as usize] as i32 as usize] as i32
                            as usize] as i32;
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
            p = self.link(p);
        }
        if p != MEM_MIN {
            self.print(492);
        }
    }
    /// A numeric token is created by the following trivial routine.
    ///
    /// §215
    pub fn new_num_tok(&mut self, mut v: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut p: i32 = 0;
        p = self.get_node(TOKEN_NODE_SIZE);
        self.set_value(p, v);
        self.set_type(p, KNOWN);
        self.set_name_type(p, TOKEN);
        ret = p;
        ret
    }
    /// A token list is a singly linked list of nodes in `mem`, where
    /// each node contains a token and a link.  Here’s a subroutine that gets rid
    /// of a token list when it is no longer needed.
    ///
    /// §216
    pub fn flush_token_list(&mut self, mut p: i32) {
        let mut q: i32 = 0;
        while p != MEM_MIN {
            q = p;
            p = self.link(p);
            if q >= self.hi_mem_min {
                self.set_link(q, self.avail);
                self.avail = q;
            } else {
                match self.type_(q) {
                    VACUOUS | BOOLEAN_TYPE | KNOWN => {}
                    STRING_TYPE => {
                        if (self.str_ref[self.value(q) as usize] as i32)
                            < MAX_STR_REF
                        {
                            if self.str_ref[self.value(q) as usize] as i32 > 1 {
                                self.str_ref[self.value(q) as usize] = (self
                                    .str_ref[self.value(q) as usize] as i32 - 1) as u8;
                            } else {
                                self.flush_string(self.value(q));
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
                    | DEPENDENT
                    | PROTO_DEPENDENT
                    | INDEPENDENT => {
                        self.g_pointer = q;
                        self.token_recycle();
                    }
                    _ => {
                        self.confusion(491);
                    }
                };
                self.free_node(q, TOKEN_NODE_SIZE);
            };
        }
    }
    /// `p` points to the reference count of a macro list that is losing one reference.
    ///
    /// Macro definitions are kept in METAFONT’s memory in the form of token lists
    /// that have a few extra one-word nodes at the beginning.
    ///
    /// The first node contains a reference count that is used to tell when the
    /// list is no longer needed. To emphasize the fact that a reference count is
    /// present, we shall refer to the `info` field of this special node as the
    /// `ref_count` field.
    ///
    /// The next node or nodes after the reference count serve to describe the
    /// formal parameters. They consist of zero or more parameter tokens followed
    /// by a code for the type of macro.
    ///
    /// §226
    pub fn delete_mac_ref(&mut self, mut p: i32) {
        if self.info(p) == MEM_MIN {
            self.flush_token_list(p);
        } else {
            self.set_info(p, self.info(p) - 1);
        };
    }
    /// The following subroutine displays a macro, given a pointer to its
    /// reference count.
    ///
    /// §227
    pub fn show_macro(&mut self, mut p: i32, mut q: i32, mut l: i32) {
        let mut r: i32 = 0;
        p = self.link(p);
        while self.info(p) > TEXT_MACRO {
            r = self.link(p);
            self.set_link(p, MEM_MIN);
            self.show_token_list(p, MEM_MIN, l, 0);
            self.set_link(p, r);
            p = r;
            if l > 0 {
                l -= self.tally;
            } else {
                return;
            };
        }
        self.tally = 0;
        match self.info(p) {
            GENERAL_MACRO => {
                self.print(501);
            }
            PRIMARY_MACRO | SECONDARY_MACRO | TERTIARY_MACRO => {
                self.print_char(60);
                self.print_cmd_mod(PARAM_TYPE, self.info(p));
                self.print(502);
            }
            EXPR_MACRO => {
                self.print(503);
            }
            OF_MACRO => {
                self.print(504);
            }
            SUFFIX_MACRO => {
                self.print(505);
            }
            TEXT_MACRO => {
                self.print(506);
            }
            _ => {}
        };
        self.show_token_list(self.link(p), q, l - self.tally, 0);
    }
    /// The following procedures have been declared `forward` with no parameters,
    /// because the author dislikes Pascal’s convention about `forward` procedures
    /// with parameters. It was necessary to do something, because `show_token_list`
    /// is recursive (although the recursion is limited to one level), and because
    /// `flush_token_list` is syntactically (but not semantically) recursive.
    ///
    /// §224
    pub fn print_capsule(&mut self) {
        self.print_char(40);
        self.print_exp(self.g_pointer, 0);
        self.print_char(41);
    }
    /// §224
    pub fn token_recycle(&mut self) {
        self.recycle_value(self.g_pointer);
    }
}
