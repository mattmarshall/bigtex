//! Doing the operations.
//!
//! Methods of [`Mf`]:
//!
//! - [`do_nullary`](crate::Mf::do_nullary): OK, let’s look at the simplest `do` procedure first.
//! - [`print_known_or_unknown_type`](crate::Mf::print_known_or_unknown_type)
//! - [`bad_unary`](crate::Mf::bad_unary)
//! - [`pair_to_path`](crate::Mf::pair_to_path): If the current expression is a pair, but the context wants it to be a path, we call `pair_to_path`.
//! - [`take_part`](crate::Mf::take_part): In the following procedure, `cur_exp` points to a capsule, which points to a big node.
//! - [`str_to_num`](crate::Mf::str_to_num): Converts a string to a number.
//! - [`test_known`](crate::Mf::test_known)
//! - [`do_unary`](crate::Mf::do_unary): Things get a bit more interesting when there’s an operand.
//! - [`bad_binary`](crate::Mf::bad_binary)
//! - [`dep_finish`](crate::Mf::dep_finish): Here’s the current situation.
//! - [`add_or_subtract`](crate::Mf::add_or_subtract): The first argument to `add_or_subtract` is the location of a value node in a capsule or pair node that will soon be recycled.
//! - [`dep_mult`](crate::Mf::dep_mult)
//! - [`hard_times`](crate::Mf::hard_times): The `hard_times` routine multiplies a nice pair by a dependency list.
//! - [`dep_div`](crate::Mf::dep_div)
//! - [`set_up_trans`](crate::Mf::set_up_trans): Let `c` be one of the eight transform operators.
//! - [`set_up_known_trans`](crate::Mf::set_up_known_trans): Procedure `set_up_known_trans` is like `set_up_trans`, but it insists that the transformation be entirely known.
//! - [`path_trans`](crate::Mf::path_trans): The simplest transformation procedure applies a transform to all coordinates of a path.
//! - [`edges_trans`](crate::Mf::edges_trans): The next simplest transformation procedure applies to edges.
//! - [`bilin1`](crate::Mf::bilin1): Let `p` point to a two-word value field inside a big node of `cur_exp`, and let `q` point to a another value field.
//! - [`add_mult_dep`](crate::Mf::add_mult_dep): Let `p` be a `proto_dependent` value whose dependency list ends at `dep_final`.
//! - [`bilin2`](crate::Mf::bilin2): The `bilin2` procedure is something like `bilin1`, but with known and unknown quantities reversed.
//! - [`big_trans`](crate::Mf::big_trans): The hard cases of transformation occur when big nodes are involved, and when some of their components are unknown.
//! - [`chop_path`](crate::Mf::chop_path)
//! - [`pair_value`](crate::Mf::pair_value): The `pair_value` routine changes the current expression to a given ordered pair of values.
//! - [`set_up_offset`](crate::Mf::set_up_offset)
//! - [`set_up_direction_time`](crate::Mf::set_up_direction_time)
//! - [`find_point`](crate::Mf::find_point)
//! - [`do_binary`](crate::Mf::do_binary): Finally, we have the operations that combine a capsule `p` with the current expression.
//! - [`frac_mult`](crate::Mf::frac_mult): Multiplies `cur_exp` by `n/d`.
//!
//! # Doing the operations
//!
//! Part 42 of the book, §893 to §988.
//!
//! ## §893
//!
//! The purpose of parsing is primarily to permit people to avoid piles of
//! parentheses. But the real work is done after the structure of an expression
//! has been recognized; that’s when new expressions are generated. We
//! turn now to the guts of METAFONT, which handles individual operators that
//! have come through the parsing mechanism.
//!
//! We’ll start with the easy ones that take no operands, then work our way
//! up to operators with one and ultimately two arguments. In other words,
//! we will write the three procedures [`do_nullary`], [`do_unary`], and [`do_binary`]
//! that are invoked periodically by the expression scanners.
//!
//! First let’s make sure that all of the primitive operators are in the
//! hash table. Although [`scan_primary`] and its relatives made use of the
//! `cmd` code for these operators, the `do` routines base everything
//! on the `mod` code. For example, [`do_binary`] doesn’t care whether the
//! operation it performs is a [`primary_binary`] or [`secondary_binary`], etc.
//!
//! ## §903
//!
//! Negation is easy except when the current expression
//! is of type [`independent`], or when it is a pair with one or more
//! [`independent`] components.
//!
//! It is tempting to argue that the negative of an independent variable
//! is an independent variable, hence we don’t have to do anything when
//! negating it. The fallacy is that other dependent variables pointing
//! to the current expression must change the sign of their
//! coefficients if we make no change to the current expression.
//!
//! Instead, we work around the problem by copying the current expression
//! and recycling it afterwards (cf. the [`stash_in`] routine).
//!
//! ## §915
//!
//! The length operation is somewhat unusual in that it applies to a variety
//! of different types of operands.
//!
//! ## §917
//!
//! The turning number is computed only with respect to null pens. A different
//! pen might affect the turning number, in degenerate cases, because autorounding
//! will produce a slightly different path, or because excessively large coordinates
//! might be truncated.
//!
//! ## §925
//!
//! Several of the binary operations are potentially complicated by the
//! fact that [`independent`] values can sneak into capsules. For example,
//! we’ve seen an instance of this difficulty in the unary operation
//! of negation. In order to reduce the number of cases that need to be
//! handled, we first change the two operands (if necessary)
//! to rid them of [`independent`] components. The original operands are
//! put into capsules called `old_p` and `old_exp`, which will be
//! recycled after the binary operation has been safely carried out.
//!
//! ## §926
//!
//! A big node is considered to be “tarnished” if it contains at least one
//! independent component. We will define a simple function called ‘[`tarnished`]’
//! that returns `null` if and only if its argument is not tarnished.
//!
//! ## §932
//!
//! We prefer [`dependent`] lists to [`proto_dependent`] ones, because it is
//! nice to retain the extra accuracy of [`fraction`] coefficients.
//! But we have to handle both kinds, and mixtures too.
//!
//! ## §936
//!
//! Let’s turn now to the six basic relations of comparison.
//!
//! ## §938
//!
//! When two unknown strings are in the same ring, we know that they are
//! equal. Otherwise, we don’t know whether they are equal or not, so we
//! make no change.
//!
//! ## §940
//!
//! Here we use the sneaky fact that `and_op-false_code=or_op-true_code`.
//!
//! ## §952
//!
//! The next few sections of the program deal with affine transformations
//! of coordinate data.
//!
//! [`dependent`]: crate::symbols::commands::DEPENDENT
//! [`do_binary`]: crate::Mf::do_binary
//! [`do_nullary`]: crate::Mf::do_nullary
//! [`do_unary`]: crate::Mf::do_unary
//! [`fraction`]: crate::arith::Fraction
//! [`independent`]: crate::symbols::commands::INDEPENDENT
//! [`primary_binary`]: crate::symbols::commands::PRIMARY_BINARY
//! [`proto_dependent`]: crate::symbols::commands::PROTO_DEPENDENT
//! [`scan_primary`]: crate::Mf::scan_primary
//! [`secondary_binary`]: crate::symbols::commands::SECONDARY_BINARY
//! [`stash_in`]: crate::Mf::stash_in
//! [`tarnished`]: crate::variables::Variables::tarnished

use crate::Mf;
use crate::config::{MEM_MIN, POOL_SIZE};
use crate::strings::{MAX_STR_REF, PoolPointer, StringPool};
use crate::arith::{
    Arithmetic, Fraction, Scaled, ab_vs_cd, floor_scaled, round_fraction, round_unscaled,
};
use crate::print::NEW_STRING;
use crate::errors::{ERROR_STOP_MODE, Exit, NONSTOP_MODE};
use crate::memory::{Memory, Pointer};
use crate::memory::tokens::Type;
use crate::symbols::commands::*;
use crate::variables::{TRANSFORM_NODE_SIZE, VALUE_NODE_SIZE, Variables};
use crate::paths::{ENDPOINT, KNOT_NODE_SIZE, OPEN};
use crate::paths::octants::CONTOUR_CODE;
use crate::edges::EDGE_HEADER_SIZE;
use crate::parser::Parser;
use pascal_rt::odd;

/// Doing the operations.
pub struct Transform {
    /// Current transform coefficients.
    ///
    /// §954
    pub txx: Scaled,
    /// Current transform coefficients.
    ///
    /// §954
    pub txy: Scaled,
    /// Current transform coefficients.
    ///
    /// §954
    pub tyx: Scaled,
    /// Current transform coefficients.
    ///
    /// §954
    pub tyy: Scaled,
    /// Current transform coefficients.
    ///
    /// §954
    pub tx: Scaled,
    /// Current transform coefficients.
    ///
    /// §954
    pub ty: Scaled,
}

impl Default for Transform {
    fn default() -> Self {
        Transform {
            txx: Scaled(0),
            txy: Scaled(0),
            tyx: Scaled(0),
            tyy: Scaled(0),
            tx: Scaled(0),
            ty: Scaled(0),
        }
    }
}

impl Arithmetic {
    /// Finally, in `bilin3` everything is [`known`].
    ///
    /// §974
    ///
    /// [`known`]: crate::symbols::commands::KNOWN
    pub fn bilin3(
        &mut self,
        mut p: Pointer,
        mut t: Scaled,
        mut v: Scaled,
        mut u: Scaled,
        mut delta: Scaled,
        memory: &mut Memory,
    ) {
        if t != 65536 {
            delta = delta + Scaled(self.take_scaled(memory.value(p), t));
        } else {
            delta += Scaled(memory.value(p));
        };
        if u != 0 {
            let t0 = (delta + Scaled(self.take_scaled(v.0, u))).0;
            memory.set_value(p, t0);
        } else {
            memory.set_value(p, delta.0);
        };
    }
}

impl Memory {
    /// The `nice_pair` function returns `true` if both components of a pair
    /// are known.
    ///
    /// §899
    pub fn nice_pair(&mut self, mut p: i32, mut t: Type) -> bool {
        let mut ret: bool = false;
        if t == PAIR_TYPE {
            p = self.value(Pointer(p));
            if self.type_(Pointer(p)) == KNOWN {
                if self.type_(Pointer(p + 2)) == KNOWN {
                    ret = true;
                    return ret;
                }
            }
        }
        ret = false;
        ret
    }

    /// §904
    pub fn negate_dep_list(&mut self, mut p: Pointer) {
        loop {
            self.set_value(p, -self.value(p));
            if self.info(p) == MEM_MIN {
                return;
            }
            p = self.link(p);
        };
    }
}

impl Parser {
    /// Computes the length of the current path.
    ///
    /// §916
    pub fn path_length(&mut self, memory: &mut Memory) -> Scaled {
        let mut ret: Scaled = Scaled(0);
        let mut n: Scaled = Scaled(0);
        let mut p: Pointer = Pointer(0);
        p = Pointer(self.cur_exp);
        if memory.left_type(p) == ENDPOINT {
            n = Scaled(-65536);
        } else {
            n = Scaled(0);
        };
        loop {
            p = memory.link(p);
            n += 65536;
            if p.0 == self.cur_exp {
                break;
            }
        };
        ret = n;
        ret
    }
}

impl StringPool {
    /// §976
    pub fn cat(
        &mut self,
        mut p: Pointer,
        memory: &mut Memory,
        parser: &mut Parser,
    ) -> Result<(), Exit> {
        let mut a: i32 = 0;
        let mut b: i32 = 0;
        let mut k: PoolPointer = PoolPointer(0);
        a = memory.value(p);
        b = parser.cur_exp;
        if self.pool_ptr + self.length(a) + self.length(b) > self.max_pool_ptr {
            if self.pool_ptr + self.length(a) + self.length(b) > POOL_SIZE {
                return Err(Exit::Overflow(257, POOL_SIZE - self.init_pool_ptr.0));
            }
            self.max_pool_ptr = self.pool_ptr + self.length(a) + self.length(b);
        }
        for i0 in PoolPointer(self.str_start[a as usize] as i32)
            .0..=(PoolPointer(self.str_start[(a + 1) as usize] as i32) - 1).0
        {
            k = PoolPointer(i0);
            self.str_pool[self.pool_ptr.index()] = self.str_pool[k.index()] as i32 as u8;
            self.pool_ptr += 1;
        }
        for i1 in PoolPointer(self.str_start[b as usize] as i32)
            .0..=(PoolPointer(self.str_start[(b + 1) as usize] as i32) - 1).0
        {
            k = PoolPointer(i1);
            self.str_pool[self.pool_ptr.index()] = self.str_pool[k.index()] as i32 as u8;
            self.pool_ptr += 1;
        }
        parser.cur_exp = self.make_string()?;
        if (self.str_ref[b as usize] as i32) < MAX_STR_REF {
            if self.str_ref[b as usize] as i32 > 1 {
                self.str_ref[b as usize] = (self.str_ref[b as usize] as i32 - 1) as u8;
            } else {
                self.flush_string(b);
            };
        }
        Ok(())
    }

    /// §977
    pub fn chop_string(
        &mut self,
        mut p: Pointer,
        memory: &mut Memory,
        parser: &mut Parser,
    ) -> Result<(), Exit> {
        let mut a: i32 = 0;
        let mut b: i32 = 0;
        let mut l: i32 = 0;
        let mut k: i32 = 0;
        let mut s: i32 = 0;
        let mut reversed: bool = false;
        a = round_unscaled(Scaled(memory.value(p)));
        b = round_unscaled(Scaled(memory.value(p + 2)));
        if a <= b {
            reversed = false;
        } else {
            reversed = true;
            k = a;
            a = b;
            b = k;
        };
        s = parser.cur_exp;
        l = self.length(s);
        if a < 0 {
            a = 0;
            if b < 0 {
                b = 0;
            }
        }
        if b > l {
            b = l;
            if a > l {
                a = l;
            }
        }
        if self.pool_ptr + b - a > self.max_pool_ptr {
            if self.pool_ptr + b - a > POOL_SIZE {
                return Err(Exit::Overflow(257, POOL_SIZE - self.init_pool_ptr.0));
            }
            self.max_pool_ptr = self.pool_ptr + b - a;
        }
        if reversed {
            for i0 in ((PoolPointer(self.str_start[s as usize] as i32) + a)
                .0..=(PoolPointer(self.str_start[s as usize] as i32) + b - 1).0)
                .rev()
            {
                k = i0;
                self.str_pool[self.pool_ptr.index()] = self.str_pool[k as usize] as i32
                    as u8;
                self.pool_ptr += 1;
            }
        } else {
            for i1 in (PoolPointer(self.str_start[s as usize] as i32) + a)
                .0..=(PoolPointer(self.str_start[s as usize] as i32) + b - 1).0
            {
                k = i1;
                self.str_pool[self.pool_ptr.index()] = self.str_pool[k as usize] as i32
                    as u8;
                self.pool_ptr += 1;
            }
        };
        parser.cur_exp = self.make_string()?;
        if (self.str_ref[s as usize] as i32) < MAX_STR_REF {
            if self.str_ref[s as usize] as i32 > 1 {
                self.str_ref[s as usize] = (self.str_ref[s as usize] as i32 - 1) as u8;
            } else {
                self.flush_string(s);
            };
        }
        Ok(())
    }
}

impl Transform {
    /// Here’s a procedure that applies the transform `txx..ty` to a pair of
    /// coordinates in locations `p` and `q`.
    ///
    /// §961
    pub fn trans(
        &mut self,
        mut p: Pointer,
        mut q: Pointer,
        arith: &mut Arithmetic,
        memory: &mut Memory,
    ) {
        let mut v: Scaled = Scaled(0);
        v = Scaled(
            arith.take_scaled(memory.mem[p.index()].int(), self.txx)
                + arith.take_scaled(memory.mem[q.index()].int(), self.txy),
        ) + self.tx;
        let t0 = (Scaled(
            arith.take_scaled(memory.mem[p.index()].int(), self.tyx)
                + arith.take_scaled(memory.mem[q.index()].int(), self.tyy),
        ) + self.ty)
            .0;
        memory.mem[q.index()].set_int(t0);
        memory.mem[p.index()].set_int(v.0);
    }
}

impl Variables {
    /// §928
    pub fn tarnished(&mut self, mut p: Pointer, memory: &mut Memory) -> Pointer {
        let mut ret: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        q = Pointer(memory.value(p));
        r = q + self.big_node_size[(memory.type_(p).0 - 13) as usize] as i32;
        loop {
            r -= 2;
            if memory.type_(r) == INDEPENDENT {
                ret = Pointer(1);
                return ret;
            }
            if r == q {
                break;
            }
        };
        ret = Pointer(MEM_MIN);
        ret
    }
}

/// # Doing the operations
///
/// See [`parser::operations`](crate::parser::operations).
impl Mf {
    /// OK, let’s look at the simplest `do` procedure first.
    ///
    /// §895
    pub fn do_nullary(&mut self, mut c: i32) -> Result<(), Exit> {
        let mut k: i32 = 0;
        if self.arith.arith_error {
            self.clear_arith()?;
        }
        if self.internals.internal[6] > 131072 {
            self.show_cmd_mod(NULLARY.0, c)?;
        }
        match c {
            TRUE_CODE | FALSE_CODE => {
                self.parser.cur_type = BOOLEAN_TYPE;
                self.parser.cur_exp = c;
            }
            NULL_PICTURE_CODE => {
                self.parser.cur_type = PICTURE_TYPE;
                self.parser.cur_exp = self.get_node(EDGE_HEADER_SIZE)?.0;
                self.memory.init_edges(Pointer(self.parser.cur_exp));
            }
            NULL_PEN_CODE => {
                self.parser.cur_type = PEN_TYPE;
                self.parser.cur_exp = 3;
            }
            NORMAL_DEVIATE => {
                self.parser.cur_type = KNOWN;
                self.parser.cur_exp = self.norm_rand()?.0;
            }
            PEN_CIRCLE => {
                self.parser.cur_type = FUTURE_PEN;
                self.parser.cur_exp = self.get_node(KNOT_NODE_SIZE)?.0;
                self.memory.set_left_type(Pointer(self.parser.cur_exp), OPEN);
                self.memory.set_right_type(Pointer(self.parser.cur_exp), OPEN);
                self.memory
                    .set_link(
                        Pointer(self.parser.cur_exp),
                        Pointer(self.parser.cur_exp),
                    );
                self.memory.set_x_coord(Pointer(self.parser.cur_exp), Scaled(0));
                self.memory.set_y_coord(Pointer(self.parser.cur_exp), Scaled(0));
                self.memory.set_left_x(Pointer(self.parser.cur_exp), Scaled(65536));
                self.memory.set_left_y(Pointer(self.parser.cur_exp), Scaled(0));
                self.memory.set_right_x(Pointer(self.parser.cur_exp), Scaled(0));
                self.memory.set_right_y(Pointer(self.parser.cur_exp), Scaled(65536));
            }
            JOB_NAME_OP => {
                if self.files.job_name == 0 {
                    self.open_log_file()?;
                }
                self.parser.cur_type = STRING_TYPE;
                self.parser.cur_exp = self.files.job_name;
            }
            READ_STRING_OP => {
                if self.errors.interaction <= NONSTOP_MODE {
                    return Err(Exit::FatalError(835));
                }
                self.input.begin_file_reading()?;
                self.input.set_name(1);
                self.print(285);
                self.term_input()?;
                if self.strings.pool_ptr + self.input.last - self.input.start()
                    > self.strings.max_pool_ptr
                {
                    if self.strings.pool_ptr + self.input.last - self.input.start()
                        > POOL_SIZE
                    {
                        return Err(
                            Exit::Overflow(257, POOL_SIZE - self.strings.init_pool_ptr.0),
                        );
                    }
                    self.strings.max_pool_ptr = self.strings.pool_ptr + self.input.last
                        - self.input.start();
                }
                for i0 in self.input.start()..=self.input.last - 1 {
                    k = i0;
                    self.strings.str_pool[self.strings.pool_ptr.index()] = self
                        .input
                        .buffer[k as usize] as i32 as u8;
                    self.strings.pool_ptr += 1;
                }
                self.input.end_file_reading()?;
                self.parser.cur_type = STRING_TYPE;
                self.parser.cur_exp = self.strings.make_string()?;
            }
            _ => {}
        };
        if self.arith.arith_error {
            self.clear_arith()?;
        }
        Ok(())
    }

    /// §900
    pub fn print_known_or_unknown_type(&mut self, mut t: Type, mut v: i32) {
        self.print_char(40);
        if t < DEPENDENT {
            if t != PAIR_TYPE {
                self.print_type(t);
            } else if self.memory.nice_pair(v, PAIR_TYPE) {
                self.print(337);
            } else {
                self.print(836);
            };
        } else {
            self.print(837);
        };
        self.print_char(41);
    }

    /// §901
    pub fn bad_unary(&mut self, mut c: i32) -> Result<(), Exit> {
        self.disp_err(Pointer(MEM_MIN), 838)?;
        self.print_op(c);
        self.print_known_or_unknown_type(self.parser.cur_type, self.parser.cur_exp);
        self.errors.help_ptr = 3;
        self.errors.help_line[2] = 839;
        self.errors.help_line[1] = 840;
        self.errors.help_line[0] = 841;
        self.put_get_error()?;
        Ok(())
    }

    /// If the current expression is a pair, but the context wants it to
    /// be a path, we call `pair_to_path`.
    ///
    /// §908
    pub fn pair_to_path(&mut self) -> Result<(), Exit> {
        self.parser.cur_exp = self.new_knot()?.0;
        self.parser.cur_type = PATH_TYPE;
        Ok(())
    }

    /// In the following procedure, [`cur_exp`] points to a capsule, which points to
    /// a big node. We want to delete all but one part of the big node.
    ///
    /// §910
    ///
    /// [`cur_exp`]: field@crate::parser::Parser::cur_exp
    pub fn take_part(&mut self, mut c: i32) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        p = Pointer(self.memory.value(Pointer(self.parser.cur_exp)));
        self.memory.set_value(Pointer(17), p.0);
        self.memory.set_type(Pointer(17), self.parser.cur_type);
        self.memory.set_link(p, Pointer(17));
        self.memory.free_node(Pointer(self.parser.cur_exp), VALUE_NODE_SIZE);
        self.make_exp_copy(p + 2 * (c - X_PART))?;
        self.recycle_value(Pointer(17))?;
        Ok(())
    }

    /// Converts a string to a number.
    ///
    /// §913
    pub fn str_to_num(&mut self, mut c: i32) -> Result<(), Exit> {
        let mut n: i32 = 0;
        let mut m: i32 = 0;
        let mut k: PoolPointer = PoolPointer(0);
        let mut b: i32 = 0;
        let mut bad_char: bool = false;
        if c == ASCII_OP {
            if self.strings.length(self.parser.cur_exp) == 0 {
                n = -1;
            } else {
                n = self
                    .strings
                    .str_pool[PoolPointer(
                        self.strings.str_start[self.parser.cur_exp as usize] as i32,
                    )
                    .index()] as i32;
            };
        } else {
            if c == OCT_OP {
                b = 8;
            } else {
                b = 16;
            };
            n = 0;
            bad_char = false;
            for i0 in PoolPointer(
                    self.strings.str_start[self.parser.cur_exp as usize] as i32,
                )
                .0..=(PoolPointer(
                self.strings.str_start[(self.parser.cur_exp + 1) as usize] as i32,
            ) - 1)
                .0
            {
                k = PoolPointer(i0);
                m = self.strings.str_pool[k.index()] as i32;
                if m >= 48 && m <= 57 {
                    m -= 48;
                } else if m >= 65 && m <= 70 {
                    m -= 55;
                } else if m >= 97 && m <= 102 {
                    m -= 87;
                } else {
                    bad_char = true;
                    m = 0;
                };
                if m >= b {
                    bad_char = true;
                    m = 0;
                }
                if n < 32768 / b {
                    n = n * b + m;
                } else {
                    n = 32767;
                };
            }
            if bad_char {
                self.disp_err(Pointer(MEM_MIN), 843)?;
                if c == OCT_OP {
                    self.errors.help_ptr = 1;
                    self.errors.help_line[0] = 844;
                } else {
                    self.errors.help_ptr = 1;
                    self.errors.help_line[0] = 845;
                };
                self.put_get_error()?;
            }
            if n > 4095 {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.print_nl(261);
                self.print(846);
                self.print_int(n);
                self.print_char(41);
                self.errors.help_ptr = 1;
                self.errors.help_line[0] = 847;
                self.put_get_error()?;
            }
        };
        self.flush_cur_exp(Scaled(n * 65536))?;
        Ok(())
    }

    /// §919
    pub fn test_known(&mut self, mut c: i32) -> Result<(), Exit> {
        let mut b: i32 = 0;
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        b = FALSE_CODE;
        match self.parser.cur_type {
            VACUOUS
            | BOOLEAN_TYPE
            | STRING_TYPE
            | PEN_TYPE
            | FUTURE_PEN
            | PATH_TYPE
            | PICTURE_TYPE
            | KNOWN => {
                b = TRUE_CODE;
            }
            TRANSFORM_TYPE | PAIR_TYPE => {
                'l30: {
                    p = Pointer(self.memory.value(Pointer(self.parser.cur_exp)));
                    q = p
                        + self
                            .variables
                            .big_node_size[(self.parser.cur_type.0 - 13) as usize]
                            as i32;
                    loop {
                        q -= 2;
                        if self.memory.type_(q) != KNOWN {
                            break 'l30;
                        }
                        if q == p {
                            break;
                        }
                    };
                    b = TRUE_CODE;
                };
            }
            _ => {}
        };
        if c == KNOWN_OP {
            self.flush_cur_exp(Scaled(b))?;
        } else {
            self.flush_cur_exp(Scaled(61 - b))?;
        };
        self.parser.cur_type = BOOLEAN_TYPE;
        Ok(())
    }

    /// Things get a bit more interesting when there’s an operand. The
    /// operand to `do_unary` appears in [`cur_type`] and [`cur_exp`].
    ///
    /// §898
    ///
    /// [`cur_exp`]: field@crate::parser::Parser::cur_exp
    /// [`cur_type`]: field@crate::parser::Parser::cur_type
    pub fn do_unary(&mut self, mut c: i32) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut x: i32 = 0;
        if self.arith.arith_error {
            self.clear_arith()?;
        }
        if self.internals.internal[6] > 131072 {
            self.internals.begin_diagnostic(&mut self.errors, &mut self.printer);
            self.print_nl(123);
            self.print_op(c);
            self.print_char(40);
            self.print_exp(Pointer(MEM_MIN), 0)?;
            self.print(842);
            self.end_diagnostic(false);
        }
        match Type(c) {
            Type(PLUS) => {
                if self.parser.cur_type < PAIR_TYPE {
                    if self.parser.cur_type != PICTURE_TYPE {
                        self.bad_unary(PLUS)?;
                    }
                }
            }
            Type(MINUS) => {
                match self.parser.cur_type {
                    PAIR_TYPE | INDEPENDENT => {
                        q = Pointer(self.parser.cur_exp);
                        self.make_exp_copy(q)?;
                        if self.parser.cur_type == DEPENDENT {
                            self.memory
                                .negate_dep_list(
                                    self.memory.dep_list(Pointer(self.parser.cur_exp)),
                                );
                        } else if self.parser.cur_type == PAIR_TYPE {
                            p = Pointer(self.memory.value(Pointer(self.parser.cur_exp)));
                            if self.memory.type_(p) == KNOWN {
                                self.memory.set_value(p, -self.memory.value(p));
                            } else {
                                self.memory.negate_dep_list(self.memory.dep_list(p));
                            };
                            if self.memory.type_(p + 2) == KNOWN {
                                self.memory.set_value(p + 2, -self.memory.value(p + 2));
                            } else {
                                self.memory.negate_dep_list(self.memory.dep_list(p + 2));
                            };
                        }
                        self.recycle_value(q)?;
                        self.memory.free_node(q, VALUE_NODE_SIZE);
                    }
                    Type(DEPENDENT) | Type(PROTO_DEPENDENT) => {
                        self.memory
                            .negate_dep_list(
                                self.memory.dep_list(Pointer(self.parser.cur_exp)),
                            );
                    }
                    KNOWN => {
                        self.parser.cur_exp = -self.parser.cur_exp;
                    }
                    PICTURE_TYPE => {
                        self.memory.negate_edges(Pointer(self.parser.cur_exp));
                    }
                    _ => {
                        self.bad_unary(MINUS)?;
                    }
                };
            }
            Type(NOT_OP) => {
                if self.parser.cur_type != BOOLEAN_TYPE {
                    self.bad_unary(NOT_OP)?;
                } else {
                    self.parser.cur_exp = 61 - self.parser.cur_exp;
                };
            }
            Type(SQRT_OP)
            | Type(M_EXP_OP)
            | Type(M_LOG_OP)
            | Type(SIN_D_OP)
            | Type(COS_D_OP)
            | Type(FLOOR_OP)
            | Type(UNIFORM_DEVIATE)
            | Type(ODD_OP)
            | Type(CHAR_EXISTS_OP) => {
                if self.parser.cur_type != KNOWN {
                    self.bad_unary(c)?;
                } else {
                    match c {
                        SQRT_OP => {
                            self.parser.cur_exp = self
                                .square_rt(Scaled(self.parser.cur_exp))?
                                .0;
                        }
                        M_EXP_OP => {
                            self.parser.cur_exp = self
                                .functions
                                .m_exp(Scaled(self.parser.cur_exp), &mut self.arith)
                                .0;
                        }
                        M_LOG_OP => {
                            self.parser.cur_exp = self
                                .m_log(Scaled(self.parser.cur_exp))?
                                .0;
                        }
                        SIN_D_OP | COS_D_OP => {
                            self.functions
                                .n_sin_cos(
                                    self.parser.cur_exp % 23592960 * 16,
                                    &mut self.arith,
                                );
                            if c == SIN_D_OP {
                                self.parser.cur_exp = round_fraction(self.functions.n_sin)
                                    .0;
                            } else {
                                self.parser.cur_exp = round_fraction(self.functions.n_cos)
                                    .0;
                            };
                        }
                        FLOOR_OP => {
                            self.parser.cur_exp = floor_scaled(
                                    Scaled(self.parser.cur_exp),
                                )
                                .0;
                        }
                        UNIFORM_DEVIATE => {
                            self.parser.cur_exp = self
                                .functions
                                .unif_rand(Scaled(self.parser.cur_exp), &mut self.arith)
                                .0;
                        }
                        ODD_OP => {
                            if odd(round_unscaled(Scaled(self.parser.cur_exp))) {
                                self.parser.cur_exp = TRUE_CODE;
                            } else {
                                self.parser.cur_exp = FALSE_CODE;
                            };
                            self.parser.cur_type = BOOLEAN_TYPE;
                        }
                        CHAR_EXISTS_OP => {
                            self.parser.cur_exp = round_unscaled(
                                Scaled(self.parser.cur_exp),
                            ) % 256;
                            if self.parser.cur_exp < 0 {
                                self.parser.cur_exp += 256;
                            }
                            if self.metrics.char_exists[self.parser.cur_exp as usize] {
                                self.parser.cur_exp = TRUE_CODE;
                            } else {
                                self.parser.cur_exp = FALSE_CODE;
                            };
                            self.parser.cur_type = BOOLEAN_TYPE;
                        }
                        _ => {}
                    };
                };
            }
            Type(ANGLE_OP) => {
                if self.memory.nice_pair(self.parser.cur_exp, self.parser.cur_type) {
                    p = Pointer(self.memory.value(Pointer(self.parser.cur_exp)));
                    x = self.n_arg(self.memory.value(p), self.memory.value(p + 2))?;
                    if x >= 0 {
                        self.flush_cur_exp(Scaled((x + 8) / 16))?;
                    } else {
                        self.flush_cur_exp(Scaled(-((-x + 8) / 16)))?;
                    };
                } else {
                    self.bad_unary(ANGLE_OP)?;
                };
            }
            Type(X_PART) | Type(Y_PART) => {
                if self.parser.cur_type <= PAIR_TYPE
                    && self.parser.cur_type >= TRANSFORM_TYPE
                {
                    self.take_part(c)?;
                } else {
                    self.bad_unary(c)?;
                };
            }
            Type(XX_PART) | Type(XY_PART) | Type(YX_PART) | Type(YY_PART) => {
                if self.parser.cur_type == TRANSFORM_TYPE {
                    self.take_part(c)?;
                } else {
                    self.bad_unary(c)?;
                };
            }
            Type(CHAR_OP) => {
                if self.parser.cur_type != KNOWN {
                    self.bad_unary(CHAR_OP)?;
                } else {
                    self.parser.cur_exp = round_unscaled(Scaled(self.parser.cur_exp))
                        % 256;
                    self.parser.cur_type = STRING_TYPE;
                    if self.parser.cur_exp < 0 {
                        self.parser.cur_exp += 256;
                    }
                    if self.strings.length(self.parser.cur_exp) != 1 {
                        if self.strings.pool_ptr + 1 > self.strings.max_pool_ptr {
                            if self.strings.pool_ptr + 1 > POOL_SIZE {
                                return Err(
                                    Exit::Overflow(
                                        257,
                                        POOL_SIZE - self.strings.init_pool_ptr.0,
                                    ),
                                );
                            }
                            self.strings.max_pool_ptr = self.strings.pool_ptr + 1;
                        }
                        self.strings.str_pool[self.strings.pool_ptr.index()] = self
                            .parser
                            .cur_exp as u8;
                        self.strings.pool_ptr += 1;
                        self.parser.cur_exp = self.strings.make_string()?;
                    }
                };
            }
            Type(DECIMAL) => {
                if self.parser.cur_type != KNOWN {
                    self.bad_unary(DECIMAL)?;
                } else {
                    self.internals.old_setting = self.printer.selector;
                    self.printer.selector = NEW_STRING;
                    self.print_scaled(Scaled(self.parser.cur_exp));
                    self.parser.cur_exp = self.strings.make_string()?;
                    self.printer.selector = self.internals.old_setting;
                    self.parser.cur_type = STRING_TYPE;
                };
            }
            Type(OCT_OP) | Type(HEX_OP) | Type(ASCII_OP) => {
                if self.parser.cur_type != STRING_TYPE {
                    self.bad_unary(c)?;
                } else {
                    self.str_to_num(c)?;
                };
            }
            Type(LENGTH_OP) => {
                if self.parser.cur_type == STRING_TYPE {
                    self.flush_cur_exp(
                        Scaled(self.strings.length(self.parser.cur_exp) * 65536),
                    )?;
                } else if self.parser.cur_type == PATH_TYPE {
                    let t0 = self.parser.path_length(&mut self.memory);
                    self.flush_cur_exp(t0)?;
                } else if self.parser.cur_type == KNOWN {
                    self.parser.cur_exp = (self.parser.cur_exp).abs();
                } else if self
                    .memory
                    .nice_pair(self.parser.cur_exp, self.parser.cur_type)
                {
                    let t1 = Scaled(
                        self
                            .arith
                            .pyth_add(
                                self
                                    .memory
                                    .value(
                                        Pointer(self.memory.value(Pointer(self.parser.cur_exp))),
                                    ),
                                self
                                    .memory
                                    .value(
                                        Pointer(self.memory.value(Pointer(self.parser.cur_exp)) + 2),
                                    ),
                            ),
                    );
                    self.flush_cur_exp(t1)?;
                } else {
                    self.bad_unary(c)?;
                };
            }
            Type(TURNING_OP) => {
                if self.parser.cur_type == PAIR_TYPE {
                    self.flush_cur_exp(Scaled(0))?;
                } else if self.parser.cur_type != PATH_TYPE {
                    self.bad_unary(TURNING_OP)?;
                } else if self.memory.left_type(Pointer(self.parser.cur_exp)) == ENDPOINT
                {
                    self.flush_cur_exp(Scaled(0))?;
                } else {
                    self.octants.cur_pen = Pointer(3);
                    self.octants.cur_path_type = CONTOUR_CODE;
                    self.parser.cur_exp = self
                        .make_spec(Pointer(self.parser.cur_exp), Scaled(-1879080960), 0)?
                        .0;
                    self.flush_cur_exp(Scaled(self.octants.turning_number * 65536))?;
                };
            }
            BOOLEAN_TYPE => {
                if self.parser.cur_type >= BOOLEAN_TYPE
                    && self.parser.cur_type <= UNKNOWN_BOOLEAN
                {
                    self.flush_cur_exp(Scaled(TRUE_CODE))?;
                } else {
                    self.flush_cur_exp(Scaled(FALSE_CODE))?;
                };
                self.parser.cur_type = BOOLEAN_TYPE;
            }
            STRING_TYPE => {
                if self.parser.cur_type >= STRING_TYPE
                    && self.parser.cur_type <= UNKNOWN_STRING
                {
                    self.flush_cur_exp(Scaled(TRUE_CODE))?;
                } else {
                    self.flush_cur_exp(Scaled(FALSE_CODE))?;
                };
                self.parser.cur_type = BOOLEAN_TYPE;
            }
            PEN_TYPE => {
                if self.parser.cur_type >= PEN_TYPE && self.parser.cur_type <= FUTURE_PEN
                {
                    self.flush_cur_exp(Scaled(TRUE_CODE))?;
                } else {
                    self.flush_cur_exp(Scaled(FALSE_CODE))?;
                };
                self.parser.cur_type = BOOLEAN_TYPE;
            }
            PATH_TYPE => {
                if self.parser.cur_type >= PATH_TYPE
                    && self.parser.cur_type <= UNKNOWN_PATH
                {
                    self.flush_cur_exp(Scaled(TRUE_CODE))?;
                } else {
                    self.flush_cur_exp(Scaled(FALSE_CODE))?;
                };
                self.parser.cur_type = BOOLEAN_TYPE;
            }
            PICTURE_TYPE => {
                if self.parser.cur_type >= PICTURE_TYPE
                    && self.parser.cur_type <= UNKNOWN_PICTURE
                {
                    self.flush_cur_exp(Scaled(TRUE_CODE))?;
                } else {
                    self.flush_cur_exp(Scaled(FALSE_CODE))?;
                };
                self.parser.cur_type = BOOLEAN_TYPE;
            }
            TRANSFORM_TYPE | PAIR_TYPE => {
                if self.parser.cur_type.0 == c {
                    self.flush_cur_exp(Scaled(TRUE_CODE))?;
                } else {
                    self.flush_cur_exp(Scaled(FALSE_CODE))?;
                };
                self.parser.cur_type = BOOLEAN_TYPE;
            }
            NUMERIC_TYPE => {
                if self.parser.cur_type >= KNOWN && self.parser.cur_type <= INDEPENDENT {
                    self.flush_cur_exp(Scaled(TRUE_CODE))?;
                } else {
                    self.flush_cur_exp(Scaled(FALSE_CODE))?;
                };
                self.parser.cur_type = BOOLEAN_TYPE;
            }
            Type(KNOWN_OP) | Type(UNKNOWN_OP) => {
                self.test_known(c)?;
            }
            Type(CYCLE_OP) => {
                if self.parser.cur_type != PATH_TYPE {
                    self.flush_cur_exp(Scaled(FALSE_CODE))?;
                } else if self.memory.left_type(Pointer(self.parser.cur_exp)) != ENDPOINT
                {
                    self.flush_cur_exp(Scaled(TRUE_CODE))?;
                } else {
                    self.flush_cur_exp(Scaled(FALSE_CODE))?;
                };
                self.parser.cur_type = BOOLEAN_TYPE;
            }
            Type(MAKE_PEN_OP) => {
                if self.parser.cur_type == PAIR_TYPE {
                    self.pair_to_path()?;
                }
                if self.parser.cur_type == PATH_TYPE {
                    self.parser.cur_type = FUTURE_PEN;
                } else {
                    self.bad_unary(MAKE_PEN_OP)?;
                };
            }
            Type(MAKE_PATH_OP) => {
                if self.parser.cur_type == FUTURE_PEN {
                    self.materialize_pen()?;
                }
                if self.parser.cur_type != PEN_TYPE {
                    self.bad_unary(MAKE_PATH_OP)?;
                } else {
                    let t2 = Scaled(self.make_path(Pointer(self.parser.cur_exp))?.0);
                    self.flush_cur_exp(t2)?;
                    self.parser.cur_type = PATH_TYPE;
                };
            }
            Type(TOTAL_WEIGHT_OP) => {
                if self.parser.cur_type != PICTURE_TYPE {
                    self.bad_unary(TOTAL_WEIGHT_OP)?;
                } else {
                    let t3 = Scaled(
                        self.memory.total_weight(Pointer(self.parser.cur_exp)),
                    );
                    self.flush_cur_exp(t3)?;
                };
            }
            Type(REVERSE) => {
                if self.parser.cur_type == PATH_TYPE {
                    p = self.htap_ypoc(Pointer(self.parser.cur_exp))?;
                    if self.memory.right_type(p) == ENDPOINT {
                        p = self.memory.link(p);
                    }
                    self.memory.toss_knot_list(Pointer(self.parser.cur_exp));
                    self.parser.cur_exp = p.0;
                } else if self.parser.cur_type == PAIR_TYPE {
                    self.pair_to_path()?;
                } else {
                    self.bad_unary(REVERSE)?;
                };
            }
            _ => {}
        };
        if self.arith.arith_error {
            self.clear_arith()?;
        }
        Ok(())
    }

    /// §923
    pub fn bad_binary(&mut self, mut p: Pointer, mut c: i32) -> Result<(), Exit> {
        self.disp_err(p, 285)?;
        self.disp_err(Pointer(MEM_MIN), 838)?;
        if c >= MIN_OF {
            self.print_op(c);
        }
        self.print_known_or_unknown_type(self.memory.type_(p), p.0);
        if c >= MIN_OF {
            self.print(479);
        } else {
            self.print_op(c);
        };
        self.print_known_or_unknown_type(self.parser.cur_type, self.parser.cur_exp);
        self.errors.help_ptr = 3;
        self.errors.help_line[2] = 839;
        self.errors.help_line[1] = 848;
        self.errors.help_line[0] = 849;
        self.put_get_error()?;
        Ok(())
    }

    /// Here’s the current situation: The dependency list `v` of type `t`
    /// should either be put into the current expression (if `q=null`) or
    /// into location `q` within a pair node (otherwise). The destination ([`cur_exp`]
    /// or `q`) formerly held a dependency list with the same
    /// final pointer as the list `v`.
    ///
    /// §935
    ///
    /// [`cur_exp`]: field@crate::parser::Parser::cur_exp
    pub fn dep_finish(
        &mut self,
        mut v: Pointer,
        mut q: Pointer,
        mut t: i32,
    ) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut vv: Scaled = Scaled(0);
        if q == MEM_MIN {
            p = Pointer(self.parser.cur_exp);
        } else {
            p = q;
        };
        self.memory.set_dep_list(p, v);
        self.memory.set_type(p, Type(t));
        if self.memory.info(v) == MEM_MIN {
            vv = Scaled(self.memory.value(v));
            if q == MEM_MIN {
                self.flush_cur_exp(vv)?;
            } else {
                self.recycle_value(p)?;
                self.memory.set_type(q, KNOWN);
                self.memory.set_value(q, vv.0);
            };
        } else if q == MEM_MIN {
            self.parser.cur_type = Type(t);
        }
        if self.equations.fix_needed {
            self.fix_dependencies()?;
        }
        Ok(())
    }

    /// The first argument to `add_or_subtract` is the location of a value node
    /// in a capsule or pair node that will soon be recycled. The second argument
    /// is either a location within a pair or transform node of [`cur_exp`],
    /// or it is null (which means that [`cur_exp`] itself should be the second
    /// argument).  The third argument is either [`plus`] or [`minus`].
    ///
    /// The sum or difference of the numeric quantities will replace the second
    /// operand.  Arithmetic overflow may go undetected; users aren’t supposed to
    /// be monkeying around with really big values.
    ///
    /// §930
    ///
    /// [`cur_exp`]: field@crate::parser::Parser::cur_exp
    /// [`minus`]: crate::symbols::commands::MINUS
    /// [`plus`]: crate::symbols::commands::PLUS
    pub fn add_or_subtract(
        &mut self,
        mut p: Pointer,
        mut q: Pointer,
        mut c: i32,
    ) -> Result<(), Exit> {
        let mut s: i32 = 0;
        let mut t: i32 = 0;
        let mut r: Pointer = Pointer(0);
        let mut v: i32 = 0;
        if q == MEM_MIN {
            t = self.parser.cur_type.0;
            if t < DEPENDENT {
                v = self.parser.cur_exp;
            } else {
                v = self.memory.dep_list(Pointer(self.parser.cur_exp)).0;
            };
        } else {
            t = self.memory.type_(q).0;
            if t < DEPENDENT {
                v = self.memory.value(q);
            } else {
                v = self.memory.dep_list(q).0;
            };
        };
        if t == KNOWN.0 {
            if c == MINUS {
                v = -v;
            }
            if self.memory.type_(p) == KNOWN {
                v = self.arith.slow_add(self.memory.value(p), v);
                if q == MEM_MIN {
                    self.parser.cur_exp = v;
                } else {
                    self.memory.set_value(q, v);
                };
                return Ok(());
            }
            r = self.memory.dep_list(p);
            while self.memory.info(r) != MEM_MIN {
                r = self.memory.link(r);
            }
            let t0 = self.arith.slow_add(self.memory.value(r), v);
            self.memory.set_value(r, t0);
            if q == MEM_MIN {
                q = self.get_node(VALUE_NODE_SIZE)?;
                self.parser.cur_exp = q.0;
                self.parser.cur_type = self.memory.type_(p);
                self.memory.set_name_type(q, CAPSULE);
            }
            self.memory.set_dep_list(q, self.memory.dep_list(p));
            self.memory.set_type(q, self.memory.type_(p));
            self.memory.set_prev_dep(q, self.memory.prev_dep(p));
            self.memory.set_link(self.memory.prev_dep(p), q);
            self.memory.set_type(p, KNOWN);
        } else {
            if c == MINUS {
                self.memory.negate_dep_list(Pointer(v));
            }
            if self.memory.type_(p) == KNOWN {
                while self.memory.info(Pointer(v)) != MEM_MIN {
                    v = self.memory.link(Pointer(v)).0;
                }
                let t1 = self
                    .arith
                    .slow_add(self.memory.value(p), self.memory.value(Pointer(v)));
                self.memory.set_value(Pointer(v), t1);
            } else {
                'l30: {
                    s = self.memory.type_(p).0;
                    r = self.memory.dep_list(p);
                    if t == DEPENDENT {
                        if s == DEPENDENT {
                            if (self.memory.max_coef(r)
                                + self.memory.max_coef(Pointer(v)))
                                .0 < 626349397
                            {
                                v = self.p_plus_q(Pointer(v), r, DEPENDENT)?.0;
                                break 'l30;
                            }
                        }
                        t = PROTO_DEPENDENT;
                        v = self
                            .equations
                            .p_over_v(
                                Pointer(v),
                                Scaled(65536),
                                DEPENDENT,
                                PROTO_DEPENDENT,
                                &mut self.arith,
                                &mut self.memory,
                            )
                            .0;
                    }
                    if s == PROTO_DEPENDENT {
                        v = self.p_plus_q(Pointer(v), r, PROTO_DEPENDENT)?.0;
                    } else {
                        v = self
                            .p_plus_fq(Pointer(v), 65536, r, PROTO_DEPENDENT, DEPENDENT)?
                            .0;
                    };
                };
                if q != MEM_MIN {
                    self.dep_finish(Pointer(v), q, t)?;
                } else {
                    self.parser.cur_type = Type(t);
                    self.dep_finish(Pointer(v), Pointer(MEM_MIN), t)?;
                };
            };
        };
        Ok(())
    }

    /// §943
    pub fn dep_mult(
        &mut self,
        mut p: Pointer,
        mut v: i32,
        mut v_is_scaled: bool,
    ) -> Result<(), Exit> {
        let mut q: Pointer = Pointer(0);
        let mut s: i32 = 0;
        let mut t: i32 = 0;
        if p == MEM_MIN {
            q = Pointer(self.parser.cur_exp);
        } else if self.memory.type_(p) != KNOWN {
            q = p;
        } else {
            if v_is_scaled {
                let t0 = self.arith.take_scaled(self.memory.value(p), Scaled(v));
                self.memory.set_value(p, t0);
            } else {
                let t1 = self.arith.take_fraction(self.memory.value(p), Fraction(v));
                self.memory.set_value(p, t1);
            };
            return Ok(());
        };
        t = self.memory.type_(q).0;
        q = self.memory.dep_list(q);
        s = t;
        if t == DEPENDENT {
            if v_is_scaled {
                if {
                    let t2 = self.memory.max_coef(q).0;
                    ab_vs_cd(t2, (v).abs(), 626349396, 65536)
                } >= 0
                {
                    t = PROTO_DEPENDENT;
                }
            }
        }
        q = self
            .equations
            .p_times_v(q, v, s, t, v_is_scaled, &mut self.arith, &mut self.memory);
        self.dep_finish(q, p, t)?;
        Ok(())
    }

    /// The `hard_times` routine multiplies a nice pair by a dependency list.
    ///
    /// §946
    pub fn hard_times(&mut self, mut p: Pointer) -> Result<(), Exit> {
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut u: Scaled = Scaled(0);
        let mut v: Scaled = Scaled(0);
        if self.memory.type_(p) == PAIR_TYPE {
            q = self.stash_cur_exp()?;
            self.parser.unstash_cur_exp(p, &mut self.memory);
            p = q;
        }
        r = Pointer(self.memory.value(Pointer(self.parser.cur_exp)));
        u = Scaled(self.memory.value(r));
        v = Scaled(self.memory.value(r + 2));
        self.memory.set_type(r + 2, self.memory.type_(p));
        let t0 = r + 2;
        let t1 = self.copy_dep_list(self.memory.dep_list(p))?;
        self.equations.new_dep(t0, t1, &mut self.memory);
        self.memory.set_type(r, self.memory.type_(p));
        self.memory.mem[(r + 1).index()] = self.memory.mem[(p + 1).index()];
        self.memory.set_link(self.memory.prev_dep(p), r);
        self.memory.free_node(p, VALUE_NODE_SIZE);
        self.dep_mult(r, u.0, true)?;
        self.dep_mult(r + 2, v.0, true)?;
        Ok(())
    }

    /// §949
    pub fn dep_div(&mut self, mut p: Pointer, mut v: Scaled) -> Result<(), Exit> {
        let mut q: Pointer = Pointer(0);
        let mut s: i32 = 0;
        let mut t: i32 = 0;
        if p == MEM_MIN {
            q = Pointer(self.parser.cur_exp);
        } else if self.memory.type_(p) != KNOWN {
            q = p;
        } else {
            let t0 = self.arith.make_scaled(self.memory.value(p), v.0).0;
            self.memory.set_value(p, t0);
            return Ok(());
        };
        t = self.memory.type_(q).0;
        q = self.memory.dep_list(q);
        s = t;
        if t == DEPENDENT {
            if {
                let t1 = self.memory.max_coef(q).0;
                ab_vs_cd(t1, 65536, 626349396, (v).abs().0)
            } >= 0
            {
                t = PROTO_DEPENDENT;
            }
        }
        q = self.equations.p_over_v(q, v, s, t, &mut self.arith, &mut self.memory);
        self.dep_finish(q, p, t)?;
        Ok(())
    }

    /// Let `c` be one of the eight transform operators. The procedure call
    /// `set_up_trans(c)` first changes [`cur_exp`] to a transform that corresponds to
    /// `c` and the original value of [`cur_exp`]. (In particular, [`cur_exp`] doesn’t
    /// change at all if `c=transformed_by`.)
    ///
    /// Then, if all components of the resulting transform are [`known`], they are
    /// moved to the global variables [`txx`], [`txy`], [`tyx`], [`tyy`], `tx`, `ty`;
    /// and [`cur_exp`] is changed to the known value zero.
    ///
    /// §953
    ///
    /// [`cur_exp`]: field@crate::parser::Parser::cur_exp
    /// [`known`]: crate::symbols::commands::KNOWN
    /// [`txx`]: field@crate::parser::operations::Transform::txx
    /// [`txy`]: field@crate::parser::operations::Transform::txy
    /// [`tyx`]: field@crate::parser::operations::Transform::tyx
    /// [`tyy`]: field@crate::parser::operations::Transform::tyy
    pub fn set_up_trans(&mut self, mut c: i32) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        if c != TRANSFORMED_BY || self.parser.cur_type != TRANSFORM_TYPE {
            'l30: {
                p = self.stash_cur_exp()?;
                self.parser.cur_exp = self.id_transform()?.0;
                self.parser.cur_type = TRANSFORM_TYPE;
                q = Pointer(self.memory.value(Pointer(self.parser.cur_exp)));
                match c {
                    ROTATED_BY => {
                        if self.memory.type_(p) == KNOWN {
                            self.functions
                                .n_sin_cos(
                                    self.memory.value(p) % 23592960 * 16,
                                    &mut self.arith,
                                );
                            let t0 = round_fraction(self.functions.n_cos).0;
                            self.memory.set_value(q + 4, t0);
                            let t1 = round_fraction(self.functions.n_sin).0;
                            self.memory.set_value(q + 8, t1);
                            self.memory.set_value(q + 6, -self.memory.value(q + 8));
                            self.memory.set_value(q + 10, self.memory.value(q + 4));
                            break 'l30;
                        }
                    }
                    SLANTED_BY => {
                        if self.memory.type_(p) > PAIR_TYPE {
                            self.install(q + 6, p)?;
                            break 'l30;
                        }
                    }
                    SCALED_BY => {
                        if self.memory.type_(p) > PAIR_TYPE {
                            self.install(q + 4, p)?;
                            self.install(q + 10, p)?;
                            break 'l30;
                        }
                    }
                    SHIFTED_BY => {
                        if self.memory.type_(p) == PAIR_TYPE {
                            r = Pointer(self.memory.value(p));
                            self.install(q, r)?;
                            self.install(q + 2, r + 2)?;
                            break 'l30;
                        }
                    }
                    X_SCALED => {
                        if self.memory.type_(p) > PAIR_TYPE {
                            self.install(q + 4, p)?;
                            break 'l30;
                        }
                    }
                    Y_SCALED => {
                        if self.memory.type_(p) > PAIR_TYPE {
                            self.install(q + 10, p)?;
                            break 'l30;
                        }
                    }
                    Z_SCALED => {
                        if self.memory.type_(p) == PAIR_TYPE {
                            r = Pointer(self.memory.value(p));
                            self.install(q + 4, r)?;
                            self.install(q + 10, r)?;
                            self.install(q + 8, r + 2)?;
                            if self.memory.type_(r + 2) == KNOWN {
                                self.memory.set_value(r + 2, -self.memory.value(r + 2));
                            } else {
                                self.memory.negate_dep_list(self.memory.dep_list(r + 2));
                            };
                            self.install(q + 6, r + 2)?;
                            break 'l30;
                        }
                    }
                    TRANSFORMED_BY => {}
                    _ => {}
                };
                self.disp_err(p, 858)?;
                self.errors.help_ptr = 3;
                self.errors.help_line[2] = 859;
                self.errors.help_line[1] = 860;
                self.errors.help_line[0] = 538;
                self.put_get_error()?;
            };
            self.recycle_value(p)?;
            self.memory.free_node(p, VALUE_NODE_SIZE);
        }
        q = Pointer(self.memory.value(Pointer(self.parser.cur_exp)));
        r = q + TRANSFORM_NODE_SIZE;
        loop {
            r -= 2;
            if self.memory.type_(r) != KNOWN {
                return Ok(());
            }
            if r == q {
                break;
            }
        };
        self.transform.txx = Scaled(self.memory.value(q + 4));
        self.transform.txy = Scaled(self.memory.value(q + 6));
        self.transform.tyx = Scaled(self.memory.value(q + 8));
        self.transform.tyy = Scaled(self.memory.value(q + 10));
        self.transform.tx = Scaled(self.memory.value(q));
        self.transform.ty = Scaled(self.memory.value(q + 2));
        self.flush_cur_exp(Scaled(0))?;
        Ok(())
    }

    /// Procedure `set_up_known_trans` is like [`set_up_trans`], but it
    /// insists that the transformation be entirely known.
    ///
    /// §960
    ///
    /// [`set_up_trans`]: crate::Mf::set_up_trans
    pub fn set_up_known_trans(&mut self, mut c: i32) -> Result<(), Exit> {
        self.set_up_trans(c)?;
        if self.parser.cur_type != KNOWN {
            self.disp_err(Pointer(MEM_MIN), 861)?;
            self.errors.help_ptr = 3;
            self.errors.help_line[2] = 862;
            self.errors.help_line[1] = 863;
            self.errors.help_line[0] = 538;
            self.put_get_flush_error(Scaled(0))?;
            self.transform.txx = Scaled(65536);
            self.transform.txy = Scaled(0);
            self.transform.tyx = Scaled(0);
            self.transform.tyy = Scaled(65536);
            self.transform.tx = Scaled(0);
            self.transform.ty = Scaled(0);
        }
        Ok(())
    }

    /// The simplest transformation procedure applies a transform to all
    /// coordinates of a path. The `null_pen` remains unchanged if it isn’t
    /// being shifted.
    ///
    /// §962
    pub fn path_trans(&mut self, mut p: Pointer, mut c: i32) -> Result<(), Exit> {
        let mut q: Pointer = Pointer(0);
        self.set_up_known_trans(c)?;
        self.parser.unstash_cur_exp(p, &mut self.memory);
        if self.parser.cur_type == PEN_TYPE {
            if self.memory.max_offset(Pointer(self.parser.cur_exp)) == 0 {
                if self.transform.tx == 0 {
                    if self.transform.ty == 0 {
                        return Ok(());
                    }
                }
            }
            let t0 = Scaled(self.make_path(Pointer(self.parser.cur_exp))?.0);
            self.flush_cur_exp(t0)?;
            self.parser.cur_type = FUTURE_PEN;
        }
        q = Pointer(self.parser.cur_exp);
        loop {
            if self.memory.left_type(q) != ENDPOINT {
                self.transform.trans(q + 3, q + 4, &mut self.arith, &mut self.memory);
            }
            self.transform.trans(q + 1, q + 2, &mut self.arith, &mut self.memory);
            if self.memory.right_type(q) != ENDPOINT {
                self.transform.trans(q + 5, q + 6, &mut self.arith, &mut self.memory);
            }
            q = self.memory.link(q);
            if q.0 == self.parser.cur_exp {
                break;
            }
        };
        Ok(())
    }

    /// The next simplest transformation procedure applies to edges.
    /// It is simple primarily because METAFONT doesn’t allow very general
    /// transformations to be made, and because the tricky subroutines
    /// for edge transformation have already been written.
    ///
    /// §963
    pub fn edges_trans(&mut self, mut p: Pointer, mut c: i32) -> Result<(), Exit> {
        self.set_up_known_trans(c)?;
        self.parser.unstash_cur_exp(p, &mut self.memory);
        self.edges.cur_edges = Pointer(self.parser.cur_exp);
        if self.memory.link(self.edges.cur_edges) == self.edges.cur_edges {
            return Ok(());
        }
        if self.transform.txx == 0 {
            if self.transform.tyy == 0 {
                if self.transform.txy.0 % 65536 == 0 {
                    if self.transform.tyx.0 % 65536 == 0 {
                        self.xy_swap_edges()?;
                        self.transform.txx = self.transform.txy;
                        self.transform.tyy = self.transform.tyx;
                        self.transform.txy = Scaled(0);
                        self.transform.tyx = Scaled(0);
                        if self.memory.link(self.edges.cur_edges) == self.edges.cur_edges
                        {
                            return Ok(());
                        }
                    }
                }
            }
        }
        if self.transform.txy == 0 {
            if self.transform.tyx == 0 {
                if self.transform.txx.0 % 65536 == 0 {
                    if self.transform.tyy.0 % 65536 == 0 {
                        if self.transform.txx == 0 || self.transform.tyy == 0 {
                            self.memory.toss_edges(self.edges.cur_edges);
                            self.parser.cur_exp = self.get_node(EDGE_HEADER_SIZE)?.0;
                            self.memory.init_edges(Pointer(self.parser.cur_exp));
                        } else {
                            if self.transform.txx < 0 {
                                self.edges.x_reflect_edges(&mut self.memory);
                                self.transform.txx = -self.transform.txx;
                            }
                            if self.transform.tyy < 0 {
                                self.edges.y_reflect_edges(&mut self.memory);
                                self.transform.tyy = -self.transform.tyy;
                            }
                            if self.transform.txx != 65536 {
                                self.x_scale_edges((self.transform.txx / 65536).0)?;
                            }
                            if self.transform.tyy != 65536 {
                                self.y_scale_edges((self.transform.tyy / 65536).0)?;
                            }
                            self.transform.tx = Scaled(
                                round_unscaled(self.transform.tx),
                            );
                            self.transform.ty = Scaled(
                                round_unscaled(self.transform.ty),
                            );
                            if Scaled(self.memory.m_min(self.edges.cur_edges))
                                + self.transform.tx <= 0
                                || Scaled(self.memory.m_max(self.edges.cur_edges))
                                    + self.transform.tx >= 8192
                                || Scaled(self.memory.n_min(self.edges.cur_edges))
                                    + self.transform.ty <= 0
                                || Scaled(self.memory.n_max(self.edges.cur_edges))
                                    + self.transform.ty >= 8191
                                || (self.transform.tx).abs() >= 4096
                                || (self.transform.ty).abs() >= 4096
                            {
                                if self.errors.interaction == ERROR_STOP_MODE {}
                                self.print_nl(261);
                                self.print(867);
                                self.errors.help_ptr = 3;
                                self.errors.help_line[2] = 868;
                                self.errors.help_line[1] = 537;
                                self.errors.help_line[0] = 538;
                                self.put_get_error()?;
                            } else {
                                if self.transform.tx != 0 {
                                    if !((Scaled(self.memory.m_offset(self.edges.cur_edges))
                                        - self.transform.tx - 4096)
                                        .abs() < 4096)
                                    {
                                        self.edges.fix_offset(&mut self.memory);
                                    }
                                    self.memory
                                        .set_m_min(
                                            self.edges.cur_edges,
                                            (Scaled(self.memory.m_min(self.edges.cur_edges))
                                                + self.transform.tx)
                                                .0,
                                        );
                                    self.memory
                                        .set_m_max(
                                            self.edges.cur_edges,
                                            (Scaled(self.memory.m_max(self.edges.cur_edges))
                                                + self.transform.tx)
                                                .0,
                                        );
                                    self.memory
                                        .set_m_offset(
                                            self.edges.cur_edges,
                                            (Scaled(self.memory.m_offset(self.edges.cur_edges))
                                                - self.transform.tx)
                                                .0,
                                        );
                                    self.memory.set_last_window_time(self.edges.cur_edges, 0);
                                }
                                if self.transform.ty != 0 {
                                    self.memory
                                        .set_n_min(
                                            self.edges.cur_edges,
                                            (Scaled(self.memory.n_min(self.edges.cur_edges))
                                                + self.transform.ty)
                                                .0,
                                        );
                                    self.memory
                                        .set_n_max(
                                            self.edges.cur_edges,
                                            (Scaled(self.memory.n_max(self.edges.cur_edges))
                                                + self.transform.ty)
                                                .0,
                                        );
                                    self.memory
                                        .set_n_pos(
                                            self.edges.cur_edges,
                                            (Scaled(self.memory.n_pos(self.edges.cur_edges))
                                                + self.transform.ty)
                                                .0,
                                        );
                                    self.memory.set_last_window_time(self.edges.cur_edges, 0);
                                }
                            };
                        };
                        return Ok(());
                    }
                }
            }
        }
        if self.errors.interaction == ERROR_STOP_MODE {}
        self.print_nl(261);
        self.print(864);
        self.errors.help_ptr = 3;
        self.errors.help_line[2] = 865;
        self.errors.help_line[1] = 866;
        self.errors.help_line[0] = 538;
        self.put_get_error()?;
        Ok(())
    }

    /// Let `p` point to a two-word value field inside a big node of [`cur_exp`],
    /// and let `q` point to a another value field. The `bilin1` procedure
    /// replaces `p` by `p·t+q·u+δ`.
    ///
    /// §968
    ///
    /// [`cur_exp`]: field@crate::parser::Parser::cur_exp
    pub fn bilin1(
        &mut self,
        mut p: Pointer,
        mut t: Scaled,
        mut q: Pointer,
        mut u: Scaled,
        mut delta: Scaled,
    ) -> Result<(), Exit> {
        let mut r: Pointer = Pointer(0);
        if t != 65536 {
            self.dep_mult(p, t.0, true)?;
        }
        if u != 0 {
            if self.memory.type_(q) == KNOWN {
                delta = delta + Scaled(self.arith.take_scaled(self.memory.value(q), u));
            } else {
                if self.memory.type_(p) != PROTO_DEPENDENT {
                    if self.memory.type_(p) == KNOWN {
                        let t0 = p;
                        let t1 = self.const_dependency(Scaled(self.memory.value(p)))?;
                        self.equations.new_dep(t0, t1, &mut self.memory);
                    } else {
                        let t2 = self
                            .equations
                            .p_times_v(
                                self.memory.dep_list(p),
                                65536,
                                DEPENDENT,
                                PROTO_DEPENDENT,
                                true,
                                &mut self.arith,
                                &mut self.memory,
                            );
                        self.memory.set_dep_list(p, t2);
                    };
                    self.memory.set_type(p, Type(PROTO_DEPENDENT));
                }
                let t3 = self
                    .p_plus_fq(
                        self.memory.dep_list(p),
                        u.0,
                        self.memory.dep_list(q),
                        PROTO_DEPENDENT,
                        self.memory.type_(q).0,
                    )?;
                self.memory.set_dep_list(p, t3);
            };
        }
        if self.memory.type_(p) == KNOWN {
            self.memory.set_value(p, (Scaled(self.memory.value(p)) + delta).0);
        } else {
            r = self.memory.dep_list(p);
            while self.memory.info(r) != MEM_MIN {
                r = self.memory.link(r);
            }
            delta = Scaled(self.memory.value(r)) + delta;
            if r != self.memory.dep_list(p) {
                self.memory.set_value(r, delta.0);
            } else {
                self.recycle_value(p)?;
                self.memory.set_type(p, KNOWN);
                self.memory.set_value(p, delta.0);
            };
        };
        if self.equations.fix_needed {
            self.fix_dependencies()?;
        }
        Ok(())
    }

    /// Let `p` be a [`proto_dependent`] value whose dependency list ends
    /// at [`dep_final`]. The following procedure adds `v` times another
    /// numeric quantity to `p`.
    ///
    /// §971
    ///
    /// [`dep_final`]: field@crate::equations::Equations::dep_final
    /// [`proto_dependent`]: crate::symbols::commands::PROTO_DEPENDENT
    pub fn add_mult_dep(
        &mut self,
        mut p: Pointer,
        mut v: Scaled,
        mut r: Pointer,
    ) -> Result<(), Exit> {
        if self.memory.type_(r) == KNOWN {
            let t0 = self.memory.value(self.equations.dep_final)
                + self.arith.take_scaled(self.memory.value(r), v);
            self.memory.set_value(self.equations.dep_final, t0);
        } else {
            let t1 = self
                .p_plus_fq(
                    self.memory.dep_list(p),
                    v.0,
                    self.memory.dep_list(r),
                    PROTO_DEPENDENT,
                    self.memory.type_(r).0,
                )?;
            self.memory.set_dep_list(p, t1);
            if self.equations.fix_needed {
                self.fix_dependencies()?;
            }
        };
        Ok(())
    }

    /// The `bilin2` procedure is something like [`bilin1`], but with known
    /// and unknown quantities reversed. Parameter `p` points to a value field
    /// within the big node for [`cur_exp`]; and `type(p)=known`. Parameters
    /// `t` and `u` point to value fields elsewhere; so does parameter `q`,
    /// unless it is `null` (which stands for zero). Location `p` will be
    /// replaced by `p·t+v·u+q`.
    ///
    /// §972
    ///
    /// [`bilin1`]: crate::Mf::bilin1
    /// [`cur_exp`]: field@crate::parser::Parser::cur_exp
    pub fn bilin2(
        &mut self,
        mut p: Pointer,
        mut t: Pointer,
        mut v: Scaled,
        mut u: Pointer,
        mut q: Pointer,
    ) -> Result<(), Exit> {
        let mut vv: Scaled = Scaled(0);
        vv = Scaled(self.memory.value(p));
        self.memory.set_type(p, Type(PROTO_DEPENDENT));
        let t0 = p;
        let t1 = self.const_dependency(Scaled(0))?;
        self.equations.new_dep(t0, t1, &mut self.memory);
        if vv != 0 {
            self.add_mult_dep(p, vv, t)?;
        }
        if v != 0 {
            self.add_mult_dep(p, v, u)?;
        }
        if q != MEM_MIN {
            self.add_mult_dep(p, Scaled(65536), q)?;
        }
        if self.memory.dep_list(p) == self.equations.dep_final {
            vv = Scaled(self.memory.value(self.equations.dep_final));
            self.recycle_value(p)?;
            self.memory.set_type(p, KNOWN);
            self.memory.set_value(p, vv.0);
        }
        Ok(())
    }

    /// The hard cases of transformation occur when big nodes are involved,
    /// and when some of their components are unknown.
    ///
    /// §966
    pub fn big_trans(&mut self, mut p: Pointer, mut c: i32) -> Result<(), Exit> {
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut pp: Pointer = Pointer(0);
        let mut qq: Pointer = Pointer(0);
        let mut s: i32 = 0;
        s = self.variables.big_node_size[(self.memory.type_(p).0 - 13) as usize] as i32;
        q = Pointer(self.memory.value(p));
        r = q + s;
        loop {
            r -= 2;
            if self.memory.type_(r) != KNOWN {
                self.set_up_known_trans(c)?;
                self.make_exp_copy(p)?;
                r = Pointer(self.memory.value(Pointer(self.parser.cur_exp)));
                if self.parser.cur_type == TRANSFORM_TYPE {
                    self.bilin1(
                        r + 10,
                        self.transform.tyy,
                        q + 6,
                        self.transform.tyx,
                        Scaled(0),
                    )?;
                    self.bilin1(
                        r + 8,
                        self.transform.tyy,
                        q + 4,
                        self.transform.tyx,
                        Scaled(0),
                    )?;
                    self.bilin1(
                        r + 6,
                        self.transform.txx,
                        q + 10,
                        self.transform.txy,
                        Scaled(0),
                    )?;
                    self.bilin1(
                        r + 4,
                        self.transform.txx,
                        q + 8,
                        self.transform.txy,
                        Scaled(0),
                    )?;
                }
                self.bilin1(
                    r + 2,
                    self.transform.tyy,
                    q,
                    self.transform.tyx,
                    self.transform.ty,
                )?;
                self.bilin1(
                    r,
                    self.transform.txx,
                    q + 2,
                    self.transform.txy,
                    self.transform.tx,
                )?;
                return Ok(());
            }
            if r == q {
                break;
            }
        };
        self.set_up_trans(c)?;
        if self.parser.cur_type == KNOWN {
            self.make_exp_copy(p)?;
            r = Pointer(self.memory.value(Pointer(self.parser.cur_exp)));
            if self.parser.cur_type == TRANSFORM_TYPE {
                self.arith
                    .bilin3(
                        r + 10,
                        self.transform.tyy,
                        Scaled(self.memory.value(q + 6)),
                        self.transform.tyx,
                        Scaled(0),
                        &mut self.memory,
                    );
                self.arith
                    .bilin3(
                        r + 8,
                        self.transform.tyy,
                        Scaled(self.memory.value(q + 4)),
                        self.transform.tyx,
                        Scaled(0),
                        &mut self.memory,
                    );
                self.arith
                    .bilin3(
                        r + 6,
                        self.transform.txx,
                        Scaled(self.memory.value(q + 10)),
                        self.transform.txy,
                        Scaled(0),
                        &mut self.memory,
                    );
                self.arith
                    .bilin3(
                        r + 4,
                        self.transform.txx,
                        Scaled(self.memory.value(q + 8)),
                        self.transform.txy,
                        Scaled(0),
                        &mut self.memory,
                    );
            }
            self.arith
                .bilin3(
                    r + 2,
                    self.transform.tyy,
                    Scaled(self.memory.value(q)),
                    self.transform.tyx,
                    self.transform.ty,
                    &mut self.memory,
                );
            self.arith
                .bilin3(
                    r,
                    self.transform.txx,
                    Scaled(self.memory.value(q + 2)),
                    self.transform.txy,
                    self.transform.tx,
                    &mut self.memory,
                );
        } else {
            pp = self.stash_cur_exp()?;
            qq = Pointer(self.memory.value(pp));
            self.make_exp_copy(p)?;
            r = Pointer(self.memory.value(Pointer(self.parser.cur_exp)));
            if self.parser.cur_type == TRANSFORM_TYPE {
                self.bilin2(
                    r + 10,
                    qq + 10,
                    Scaled(self.memory.value(q + 6)),
                    qq + 8,
                    Pointer(MEM_MIN),
                )?;
                self.bilin2(
                    r + 8,
                    qq + 10,
                    Scaled(self.memory.value(q + 4)),
                    qq + 8,
                    Pointer(MEM_MIN),
                )?;
                self.bilin2(
                    r + 6,
                    qq + 4,
                    Scaled(self.memory.value(q + 10)),
                    qq + 6,
                    Pointer(MEM_MIN),
                )?;
                self.bilin2(
                    r + 4,
                    qq + 4,
                    Scaled(self.memory.value(q + 8)),
                    qq + 6,
                    Pointer(MEM_MIN),
                )?;
            }
            self.bilin2(r + 2, qq + 10, Scaled(self.memory.value(q)), qq + 8, qq + 2)?;
            self.bilin2(r, qq + 4, Scaled(self.memory.value(q + 2)), qq + 6, qq)?;
            self.recycle_value(pp)?;
            self.memory.free_node(pp, VALUE_NODE_SIZE);
        };
        Ok(())
    }

    /// §978
    pub fn chop_path(&mut self, mut p: Pointer) -> Result<(), Exit> {
        let mut q: Pointer = Pointer(0);
        let mut pp: Pointer = Pointer(0);
        let mut qq: Pointer = Pointer(0);
        let mut rr: Pointer = Pointer(0);
        let mut ss: Pointer = Pointer(0);
        let mut a: Scaled = Scaled(0);
        let mut b: Scaled = Scaled(0);
        let mut k: Scaled = Scaled(0);
        let mut l: Scaled = Scaled(0);
        let mut reversed: bool = false;
        l = self.parser.path_length(&mut self.memory);
        a = Scaled(self.memory.value(p));
        b = Scaled(self.memory.value(p + 2));
        if a <= b {
            reversed = false;
        } else {
            reversed = true;
            k = a;
            a = b;
            b = k;
        };
        if a < 0 {
            if self.memory.left_type(Pointer(self.parser.cur_exp)) == ENDPOINT {
                a = Scaled(0);
                if b < 0 {
                    b = Scaled(0);
                }
            } else {
                loop {
                    a += l;
                    b += l;
                    if a >= 0 {
                        break;
                    }
                };
            };
        }
        if b > l {
            if self.memory.left_type(Pointer(self.parser.cur_exp)) == ENDPOINT {
                b = l;
                if a > l {
                    a = l;
                }
            } else {
                while a >= l {
                    a -= l;
                    b -= l;
                }
            };
        }
        q = Pointer(self.parser.cur_exp);
        while a >= 65536 {
            q = self.memory.link(q);
            a -= 65536;
            b -= 65536;
        }
        if b == a {
            if a > 0 {
                qq = self.memory.link(q);
                self.split_cubic(
                    q,
                    Fraction((a * 4096).0),
                    self.memory.x_coord(qq),
                    self.memory.y_coord(qq),
                )?;
                q = self.memory.link(q);
            }
            pp = self.copy_knot(q)?;
            qq = pp;
        } else {
            pp = self.copy_knot(q)?;
            qq = pp;
            loop {
                q = self.memory.link(q);
                rr = qq;
                qq = self.copy_knot(q)?;
                self.memory.set_link(rr, qq);
                b -= 65536;
                if b <= 0 {
                    break;
                }
            };
            if a > 0 {
                ss = pp;
                pp = self.memory.link(pp);
                self.split_cubic(
                    ss,
                    Fraction((a * 4096).0),
                    self.memory.x_coord(pp),
                    self.memory.y_coord(pp),
                )?;
                pp = self.memory.link(ss);
                self.memory.free_node(ss, KNOT_NODE_SIZE);
                if rr == ss {
                    b = self.arith.make_scaled(b.0, (65536 - a).0);
                    rr = pp;
                }
            }
            if b < 0 {
                self.split_cubic(
                    rr,
                    Fraction(((b + 65536) * 4096).0),
                    self.memory.x_coord(qq),
                    self.memory.y_coord(qq),
                )?;
                self.memory.free_node(qq, KNOT_NODE_SIZE);
                qq = self.memory.link(rr);
            }
        };
        self.memory.set_left_type(pp, ENDPOINT);
        self.memory.set_right_type(qq, ENDPOINT);
        self.memory.set_link(qq, pp);
        self.memory.toss_knot_list(Pointer(self.parser.cur_exp));
        if reversed {
            self.parser.cur_exp = {
                let t0 = self.htap_ypoc(pp)?;
                self.memory.link(t0)
            }
                .0;
            self.memory.toss_knot_list(pp);
        } else {
            self.parser.cur_exp = pp.0;
        };
        Ok(())
    }

    /// The `pair_value` routine changes the current expression to a
    /// given ordered pair of values.
    ///
    /// §982
    pub fn pair_value(&mut self, mut x: Scaled, mut y: Scaled) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        p = self.get_node(VALUE_NODE_SIZE)?;
        self.flush_cur_exp(Scaled(p.0))?;
        self.parser.cur_type = PAIR_TYPE;
        self.memory.set_type(p, PAIR_TYPE);
        self.memory.set_name_type(p, CAPSULE);
        self.init_big_node(p)?;
        p = Pointer(self.memory.value(p));
        self.memory.set_type(p, KNOWN);
        self.memory.set_value(p, x.0);
        self.memory.set_type(p + 2, KNOWN);
        self.memory.set_value(p + 2, y.0);
        Ok(())
    }

    /// §984
    pub fn set_up_offset(&mut self, mut p: Pointer) -> Result<(), Exit> {
        self.octants
            .find_offset(
                Scaled(self.memory.value(p)),
                Scaled(self.memory.value(p + 2)),
                Pointer(self.parser.cur_exp),
                &mut self.memory,
            );
        self.pair_value(self.octants.cur_x, self.octants.cur_y)?;
        Ok(())
    }

    /// §984
    pub fn set_up_direction_time(&mut self, mut p: Pointer) -> Result<(), Exit> {
        let t0 = self
            .find_direction_time(
                Scaled(self.memory.value(p)),
                Scaled(self.memory.value(p + 2)),
                Pointer(self.parser.cur_exp),
            )?;
        self.flush_cur_exp(t0)?;
        Ok(())
    }

    /// §985
    pub fn find_point(&mut self, mut v: Scaled, mut c: i32) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut n: Scaled = Scaled(0);
        let mut q: Pointer = Pointer(0);
        p = Pointer(self.parser.cur_exp);
        if self.memory.left_type(p) == ENDPOINT {
            n = Scaled(-65536);
        } else {
            n = Scaled(0);
        };
        loop {
            p = self.memory.link(p);
            n += 65536;
            if p.0 == self.parser.cur_exp {
                break;
            }
        };
        if n == 0 {
            v = Scaled(0);
        } else if v < 0 {
            if self.memory.left_type(p) == ENDPOINT {
                v = Scaled(0);
            } else {
                v = n - 1 - Scaled((-v - 1).0 % n.0);
            };
        } else if v > n {
            if self.memory.left_type(p) == ENDPOINT {
                v = n;
            } else {
                v = Scaled(v.0 % n.0);
            };
        }
        p = Pointer(self.parser.cur_exp);
        while v >= 65536 {
            p = self.memory.link(p);
            v -= 65536;
        }
        if v != 0 {
            q = self.memory.link(p);
            self.split_cubic(
                p,
                Fraction((v * 4096).0),
                self.memory.x_coord(q),
                self.memory.y_coord(q),
            )?;
            p = self.memory.link(p);
        }
        match c {
            POINT_OF => {
                self.pair_value(self.memory.x_coord(p), self.memory.y_coord(p))?;
            }
            PRECONTROL_OF => {
                if self.memory.left_type(p) == ENDPOINT {
                    self.pair_value(self.memory.x_coord(p), self.memory.y_coord(p))?;
                } else {
                    self.pair_value(self.memory.left_x(p), self.memory.left_y(p))?;
                };
            }
            POSTCONTROL_OF => {
                if self.memory.right_type(p) == ENDPOINT {
                    self.pair_value(self.memory.x_coord(p), self.memory.y_coord(p))?;
                } else {
                    self.pair_value(self.memory.right_x(p), self.memory.right_y(p))?;
                };
            }
            _ => {}
        };
        Ok(())
    }

    /// Finally, we have the operations that combine a capsule `p`
    /// with the current expression.
    ///
    /// §922
    pub fn do_binary(&mut self, mut p: Pointer, mut c: i32) -> Result<(), Exit> {
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut rr: Pointer = Pointer(0);
        let mut old_p: Pointer = Pointer(0);
        let mut old_exp: Pointer = Pointer(0);
        let mut v: i32 = 0;
        'l10: {
            if self.arith.arith_error {
                self.clear_arith()?;
            }
            if self.internals.internal[6] > 131072 {
                self.internals.begin_diagnostic(&mut self.errors, &mut self.printer);
                self.print_nl(850);
                self.print_exp(p, 0)?;
                self.print_char(41);
                self.print_op(c);
                self.print_char(40);
                self.print_exp(Pointer(MEM_MIN), 0)?;
                self.print(842);
                self.end_diagnostic(false);
            }
            match self.memory.type_(p) {
                TRANSFORM_TYPE | PAIR_TYPE => {
                    old_p = self.variables.tarnished(p, &mut self.memory);
                }
                INDEPENDENT => {
                    old_p = Pointer(1);
                }
                _ => {
                    old_p = Pointer(MEM_MIN);
                }
            };
            if old_p != MEM_MIN {
                q = self.stash_cur_exp()?;
                old_p = p;
                self.make_exp_copy(old_p)?;
                p = self.stash_cur_exp()?;
                self.parser.unstash_cur_exp(q, &mut self.memory);
            }
            match self.parser.cur_type {
                TRANSFORM_TYPE | PAIR_TYPE => {
                    old_exp = self
                        .variables
                        .tarnished(Pointer(self.parser.cur_exp), &mut self.memory);
                }
                INDEPENDENT => {
                    old_exp = Pointer(1);
                }
                _ => {
                    old_exp = Pointer(MEM_MIN);
                }
            };
            if old_exp != MEM_MIN {
                old_exp = Pointer(self.parser.cur_exp);
                self.make_exp_copy(old_exp)?;
            }
            match c {
                PLUS | MINUS => {
                    if self.parser.cur_type < PAIR_TYPE
                        || self.memory.type_(p) < PAIR_TYPE
                    {
                        if self.parser.cur_type == PICTURE_TYPE
                            && self.memory.type_(p) == PICTURE_TYPE
                        {
                            if c == MINUS {
                                self.memory.negate_edges(Pointer(self.parser.cur_exp));
                            }
                            self.edges.cur_edges = Pointer(self.parser.cur_exp);
                            self.merge_edges(Pointer(self.memory.value(p)))?;
                        } else {
                            self.bad_binary(p, c)?;
                        };
                    } else if self.parser.cur_type == PAIR_TYPE {
                        if self.memory.type_(p) != PAIR_TYPE {
                            self.bad_binary(p, c)?;
                        } else {
                            q = Pointer(self.memory.value(p));
                            r = Pointer(self.memory.value(Pointer(self.parser.cur_exp)));
                            self.add_or_subtract(q, r, c)?;
                            self.add_or_subtract(q + 2, r + 2, c)?;
                        };
                    } else if self.memory.type_(p) == PAIR_TYPE {
                        self.bad_binary(p, c)?;
                    } else {
                        self.add_or_subtract(p, Pointer(MEM_MIN), c)?;
                    };
                }
                LESS_THAN
                | LESS_OR_EQUAL
                | GREATER_THAN
                | GREATER_OR_EQUAL
                | EQUAL_TO
                | UNEQUAL_TO => {
                    'l30: {
                        if self.parser.cur_type > PAIR_TYPE
                            && self.memory.type_(p) > PAIR_TYPE
                        {
                            self.add_or_subtract(p, Pointer(MEM_MIN), MINUS)?;
                        } else if self.parser.cur_type != self.memory.type_(p) {
                            self.bad_binary(p, c)?;
                            break 'l30;
                        } else if self.parser.cur_type == STRING_TYPE {
                            let t0 = Scaled(
                                self
                                    .strings
                                    .str_vs_str(self.memory.value(p), self.parser.cur_exp),
                            );
                            self.flush_cur_exp(t0)?;
                        } else if self.parser.cur_type == UNKNOWN_STRING
                            || self.parser.cur_type == UNKNOWN_BOOLEAN
                        {
                            q = Pointer(self.memory.value(Pointer(self.parser.cur_exp)));
                            while q.0 != self.parser.cur_exp && q != p {
                                q = Pointer(self.memory.value(q));
                            }
                            if q == p {
                                self.flush_cur_exp(Scaled(0))?;
                            }
                        } else if self.parser.cur_type == PAIR_TYPE
                            || self.parser.cur_type == TRANSFORM_TYPE
                        {
                            q = Pointer(self.memory.value(p));
                            r = Pointer(self.memory.value(Pointer(self.parser.cur_exp)));
                            rr = r
                                + self
                                    .variables
                                    .big_node_size[(self.parser.cur_type.0 - 13) as usize]
                                    as i32 - 2;
                            'l31: loop {
                                self.add_or_subtract(q, r, MINUS)?;
                                if self.memory.type_(r) != KNOWN {
                                    break 'l31;
                                }
                                if self.memory.value(r) != 0 {
                                    break 'l31;
                                }
                                if r == rr {
                                    break 'l31;
                                }
                                q += 2;
                                r += 2;
                            };
                            self.take_part(
                                X_PART
                                    + (r - self.memory.value(Pointer(self.parser.cur_exp))).0
                                        / 2,
                            )?;
                        } else if self.parser.cur_type == BOOLEAN_TYPE {
                            self.flush_cur_exp(
                                Scaled(self.parser.cur_exp - self.memory.value(p)),
                            )?;
                        } else {
                            self.bad_binary(p, c)?;
                            break 'l30;
                        };
                        if self.parser.cur_type != KNOWN {
                            if self.parser.cur_type < KNOWN {
                                self.disp_err(p, 285)?;
                                self.errors.help_ptr = 1;
                                self.errors.help_line[0] = 851;
                            } else {
                                self.errors.help_ptr = 2;
                                self.errors.help_line[1] = 852;
                                self.errors.help_line[0] = 853;
                            };
                            self.disp_err(Pointer(MEM_MIN), 854)?;
                            self.put_get_flush_error(Scaled(FALSE_CODE))?;
                        } else {
                            match c {
                                LESS_THAN => {
                                    if self.parser.cur_exp < 0 {
                                        self.parser.cur_exp = TRUE_CODE;
                                    } else {
                                        self.parser.cur_exp = FALSE_CODE;
                                    };
                                }
                                LESS_OR_EQUAL => {
                                    if self.parser.cur_exp <= 0 {
                                        self.parser.cur_exp = TRUE_CODE;
                                    } else {
                                        self.parser.cur_exp = FALSE_CODE;
                                    };
                                }
                                GREATER_THAN => {
                                    if self.parser.cur_exp > 0 {
                                        self.parser.cur_exp = TRUE_CODE;
                                    } else {
                                        self.parser.cur_exp = FALSE_CODE;
                                    };
                                }
                                GREATER_OR_EQUAL => {
                                    if self.parser.cur_exp >= 0 {
                                        self.parser.cur_exp = TRUE_CODE;
                                    } else {
                                        self.parser.cur_exp = FALSE_CODE;
                                    };
                                }
                                EQUAL_TO => {
                                    if self.parser.cur_exp == 0 {
                                        self.parser.cur_exp = TRUE_CODE;
                                    } else {
                                        self.parser.cur_exp = FALSE_CODE;
                                    };
                                }
                                UNEQUAL_TO => {
                                    if self.parser.cur_exp != 0 {
                                        self.parser.cur_exp = TRUE_CODE;
                                    } else {
                                        self.parser.cur_exp = FALSE_CODE;
                                    };
                                }
                                _ => {}
                            };
                        };
                        self.parser.cur_type = BOOLEAN_TYPE;
                    };
                }
                AND_OP | OR_OP => {
                    if self.memory.type_(p) != BOOLEAN_TYPE
                        || self.parser.cur_type != BOOLEAN_TYPE
                    {
                        self.bad_binary(p, c)?;
                    } else if self.memory.value(p) == c - 45 {
                        self.parser.cur_exp = self.memory.value(p);
                    }
                }
                TIMES => {
                    if self.parser.cur_type < PAIR_TYPE
                        || self.memory.type_(p) < PAIR_TYPE
                    {
                        self.bad_binary(p, TIMES)?;
                    } else if self.parser.cur_type == KNOWN
                        || self.memory.type_(p) == KNOWN
                    {
                        if self.memory.type_(p) == KNOWN {
                            v = self.memory.value(p);
                            self.memory.free_node(p, VALUE_NODE_SIZE);
                        } else {
                            v = self.parser.cur_exp;
                            self.parser.unstash_cur_exp(p, &mut self.memory);
                        };
                        if self.parser.cur_type == KNOWN {
                            self.parser.cur_exp = self
                                .arith
                                .take_scaled(self.parser.cur_exp, Scaled(v));
                        } else if self.parser.cur_type == PAIR_TYPE {
                            p = Pointer(self.memory.value(Pointer(self.parser.cur_exp)));
                            self.dep_mult(p, v, true)?;
                            self.dep_mult(p + 2, v, true)?;
                        } else {
                            self.dep_mult(Pointer(MEM_MIN), v, true)?;
                        };
                        break 'l10;
                    } else if self.memory.nice_pair(p.0, self.memory.type_(p))
                        && self.parser.cur_type > PAIR_TYPE
                        || self
                            .memory
                            .nice_pair(self.parser.cur_exp, self.parser.cur_type)
                            && self.memory.type_(p) > PAIR_TYPE
                    {
                        self.hard_times(p)?;
                        break 'l10;
                    } else {
                        self.bad_binary(p, TIMES)?;
                    };
                }
                OVER => {
                    if self.parser.cur_type != KNOWN || self.memory.type_(p) < PAIR_TYPE
                    {
                        self.bad_binary(p, OVER)?;
                    } else {
                        v = self.parser.cur_exp;
                        self.parser.unstash_cur_exp(p, &mut self.memory);
                        if v == 0 {
                            self.disp_err(Pointer(MEM_MIN), 784)?;
                            self.errors.help_ptr = 2;
                            self.errors.help_line[1] = 856;
                            self.errors.help_line[0] = 857;
                            self.put_get_error()?;
                        } else if self.parser.cur_type == KNOWN {
                            self.parser.cur_exp = self
                                .arith
                                .make_scaled(self.parser.cur_exp, v)
                                .0;
                        } else if self.parser.cur_type == PAIR_TYPE {
                            p = Pointer(self.memory.value(Pointer(self.parser.cur_exp)));
                            self.dep_div(p, Scaled(v))?;
                            self.dep_div(p + 2, Scaled(v))?;
                        } else {
                            self.dep_div(Pointer(MEM_MIN), Scaled(v))?;
                        };
                        break 'l10;
                    };
                }
                PYTHAG_ADD | PYTHAG_SUB => {
                    if self.parser.cur_type == KNOWN && self.memory.type_(p) == KNOWN {
                        if c == PYTHAG_ADD {
                            self.parser.cur_exp = self
                                .arith
                                .pyth_add(self.memory.value(p), self.parser.cur_exp);
                        } else {
                            self.parser.cur_exp = self
                                .pyth_sub(self.memory.value(p), self.parser.cur_exp)?;
                        };
                    } else {
                        self.bad_binary(p, c)?;
                    };
                }
                ROTATED_BY
                | SLANTED_BY
                | SCALED_BY
                | SHIFTED_BY
                | TRANSFORMED_BY
                | X_SCALED
                | Y_SCALED
                | Z_SCALED => {
                    if self.memory.type_(p) == PATH_TYPE
                        || self.memory.type_(p) == FUTURE_PEN
                        || self.memory.type_(p) == PEN_TYPE
                    {
                        self.path_trans(p, c)?;
                        break 'l10;
                    } else if self.memory.type_(p) == PAIR_TYPE
                        || self.memory.type_(p) == TRANSFORM_TYPE
                    {
                        self.big_trans(p, c)?;
                    } else if self.memory.type_(p) == PICTURE_TYPE {
                        self.edges_trans(p, c)?;
                        break 'l10;
                    } else {
                        self.bad_binary(p, c)?;
                    };
                }
                CONCATENATE => {
                    if self.parser.cur_type == STRING_TYPE
                        && self.memory.type_(p) == STRING_TYPE
                    {
                        self.strings.cat(p, &mut self.memory, &mut self.parser)?;
                    } else {
                        self.bad_binary(p, CONCATENATE)?;
                    };
                }
                SUBSTRING_OF => {
                    if self.memory.nice_pair(p.0, self.memory.type_(p))
                        && self.parser.cur_type == STRING_TYPE
                    {
                        self.strings
                            .chop_string(
                                Pointer(self.memory.value(p)),
                                &mut self.memory,
                                &mut self.parser,
                            )?;
                    } else {
                        self.bad_binary(p, SUBSTRING_OF)?;
                    };
                }
                SUBPATH_OF => {
                    if self.parser.cur_type == PAIR_TYPE {
                        self.pair_to_path()?;
                    }
                    if self.memory.nice_pair(p.0, self.memory.type_(p))
                        && self.parser.cur_type == PATH_TYPE
                    {
                        self.chop_path(Pointer(self.memory.value(p)))?;
                    } else {
                        self.bad_binary(p, SUBPATH_OF)?;
                    };
                }
                POINT_OF | PRECONTROL_OF | POSTCONTROL_OF => {
                    if self.parser.cur_type == PAIR_TYPE {
                        self.pair_to_path()?;
                    }
                    if self.parser.cur_type == PATH_TYPE && self.memory.type_(p) == KNOWN
                    {
                        self.find_point(Scaled(self.memory.value(p)), c)?;
                    } else {
                        self.bad_binary(p, c)?;
                    };
                }
                PEN_OFFSET_OF => {
                    if self.parser.cur_type == FUTURE_PEN {
                        self.materialize_pen()?;
                    }
                    if self.parser.cur_type == PEN_TYPE
                        && self.memory.nice_pair(p.0, self.memory.type_(p))
                    {
                        self.set_up_offset(Pointer(self.memory.value(p)))?;
                    } else {
                        self.bad_binary(p, PEN_OFFSET_OF)?;
                    };
                }
                DIRECTION_TIME_OF => {
                    if self.parser.cur_type == PAIR_TYPE {
                        self.pair_to_path()?;
                    }
                    if self.parser.cur_type == PATH_TYPE
                        && self.memory.nice_pair(p.0, self.memory.type_(p))
                    {
                        self.set_up_direction_time(Pointer(self.memory.value(p)))?;
                    } else {
                        self.bad_binary(p, DIRECTION_TIME_OF)?;
                    };
                }
                INTERSECT => {
                    if self.memory.type_(p) == PAIR_TYPE {
                        q = self.stash_cur_exp()?;
                        self.parser.unstash_cur_exp(p, &mut self.memory);
                        self.pair_to_path()?;
                        p = self.stash_cur_exp()?;
                        self.parser.unstash_cur_exp(q, &mut self.memory);
                    }
                    if self.parser.cur_type == PAIR_TYPE {
                        self.pair_to_path()?;
                    }
                    if self.parser.cur_type == PATH_TYPE
                        && self.memory.type_(p) == PATH_TYPE
                    {
                        self.intersections
                            .path_intersection(
                                Pointer(self.memory.value(p)),
                                Pointer(self.parser.cur_exp),
                                &mut self.memory,
                                &mut self.moves,
                            );
                        self.pair_value(
                            Scaled(self.intersections.cur_t),
                            Scaled(self.intersections.cur_tt),
                        )?;
                    } else {
                        self.bad_binary(p, INTERSECT)?;
                    };
                }
                _ => {}
            };
            self.recycle_value(p)?;
            self.memory.free_node(p, VALUE_NODE_SIZE);
        };
        if self.arith.arith_error {
            self.clear_arith()?;
        }
        if old_p != MEM_MIN {
            self.recycle_value(old_p)?;
            self.memory.free_node(old_p, VALUE_NODE_SIZE);
        }
        if old_exp != MEM_MIN {
            self.recycle_value(old_exp)?;
            self.memory.free_node(old_exp, VALUE_NODE_SIZE);
        }
        Ok(())
    }

    /// Multiplies [`cur_exp`] by `n/d`.
    ///
    /// Here is a routine that is similar to [`times`]; but it is invoked only
    /// internally, when `v` is a [`fraction`] whose magnitude is at most 1,
    /// and when `cur_type>=pair_type`.
    ///
    /// §944
    ///
    /// [`cur_exp`]: field@crate::parser::Parser::cur_exp
    /// [`fraction`]: crate::arith::Fraction
    /// [`times`]: crate::symbols::commands::TIMES
    pub fn frac_mult(&mut self, mut n: Scaled, mut d: Scaled) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut old_exp: Pointer = Pointer(0);
        let mut v: Fraction = Fraction(0);
        if self.internals.internal[6] > 131072 {
            self.internals.begin_diagnostic(&mut self.errors, &mut self.printer);
            self.print_nl(850);
            self.print_scaled(n);
            self.print_char(47);
            self.print_scaled(d);
            self.print(855);
            self.print_exp(Pointer(MEM_MIN), 0)?;
            self.print(842);
            self.end_diagnostic(false);
        }
        match self.parser.cur_type {
            TRANSFORM_TYPE | PAIR_TYPE => {
                old_exp = self
                    .variables
                    .tarnished(Pointer(self.parser.cur_exp), &mut self.memory);
            }
            INDEPENDENT => {
                old_exp = Pointer(1);
            }
            _ => {
                old_exp = Pointer(MEM_MIN);
            }
        };
        if old_exp != MEM_MIN {
            old_exp = Pointer(self.parser.cur_exp);
            self.make_exp_copy(old_exp)?;
        }
        v = self.arith.make_fraction(n.0, d.0);
        if self.parser.cur_type == KNOWN {
            self.parser.cur_exp = self.arith.take_fraction(self.parser.cur_exp, v);
        } else if self.parser.cur_type == PAIR_TYPE {
            p = Pointer(self.memory.value(Pointer(self.parser.cur_exp)));
            self.dep_mult(p, v.0, false)?;
            self.dep_mult(p + 2, v.0, false)?;
        } else {
            self.dep_mult(Pointer(MEM_MIN), v.0, false)?;
        };
        if old_exp != MEM_MIN {
            self.recycle_value(old_exp)?;
            self.memory.free_node(old_exp, VALUE_NODE_SIZE);
        }
        Ok(())
    }
}
