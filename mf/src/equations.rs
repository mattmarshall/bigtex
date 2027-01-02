//! Dynamic linear equations.
//!
//! Methods of [`Mf`]:
//!
//! - [`print_dependency`](crate::Mf::print_dependency): Here is a procedure that prints a dependency list in symbolic form.
//! - [`p_plus_fq`](crate::Mf::p_plus_fq): The `p_plus_fq` procedure has a fourth parameter, `t`, that should be set to `proto_dependent` if `p` is a proto-dependency list.
//! - [`val_too_big`](crate::Mf::val_too_big): Here’s a simple procedure that reports an error when a variable has just received a known value that’s out of the required range.
//! - [`make_known`](crate::Mf::make_known): When a dependent variable becomes known, the following routine removes its dependency list.
//! - [`fix_dependencies`](crate::Mf::fix_dependencies): The `fix_dependencies` routine is called into action when `fix_needed` has been triggered.
//! - [`p_plus_q`](crate::Mf::p_plus_q): It is convenient to have another subroutine for the special case of `p_plus_fq` when `f=1.0`.
//! - [`p_with_x_becoming_q`](crate::Mf::p_with_x_becoming_q): Here’s another utility routine for dependency lists.
//! - [`const_dependency`](crate::Mf::const_dependency): Here is one of the ways a dependency list gets started.
//! - [`single_dependency`](crate::Mf::single_dependency): And here’s a more interesting way to start a dependency list from scratch.
//! - [`copy_dep_list`](crate::Mf::copy_dep_list): We sometimes need to make an exact copy of a dependency list.
//! - [`linear_eq`](crate::Mf::linear_eq): But how do variables normally become known.
//!
//! # Dynamic linear equations
//!
//! Part 28 of the book, §585 to §617.
//!
//! ## §585
//!
//! METAFONT users define variables implicitly by stating equations that should be
//! satisfied; the computer is supposed to be smart enough to solve those equations.
//! And indeed, the computer tries valiantly to do so, by distinguishing five
//! different types of numeric values:
//!
//! - `type(p)=known` is the nice case, when [`value(p)`] is the [`scaled`] value
//! of the variable whose address is `p`.
//!
//! - `type(p)=dependent` means that [`value(p)`] is not present, but [`dep_list(p)`]
//! points to a *dependency list* that expresses the value of variable `p`
//! as a [`scaled`] number plus a sum of independent variables with [`fraction`]
//! coefficients.
//!
//! - `type(p)=independent` means that `value(p)=64s+m`, where `s>0` is a “serial
//! number” reflecting the time this variable was first used in an equation;
//! also `0<=m<64`, and each dependent variable
//! that refers to this one is actually referring to the future value of
//! this variable times `2^m`. (Usually `m=0`, but higher degrees of
//! scaling are sometimes needed to keep the coefficients in dependency lists
//! from getting too large. The value of `m` will always be even.)
//!
//! - `type(p)=numeric_type` means that variable `p` hasn’t appeared in an
//! equation before, but it has been explicitly declared to be numeric.
//!
//! - `type(p)=undefined` means that variable `p` hasn’t appeared before.
//!
//! We have actually discussed these five types in the reverse order of their
//! history during a computation: Once [`known`], a variable never again
//! becomes [`dependent`]; once [`dependent`], it almost never again becomes
//! [`independent`]; once [`independent`], it never again becomes [`numeric_type`];
//! and once [`numeric_type`], it never again becomes [`undefined`] (except
//! of course when the user specifically decides to scrap the old value
//! and start again). A backward step may, however, take place: Sometimes
//! a [`dependent`] variable becomes [`independent`] again, when one of the
//! independent variables it depends on is reverting to [`undefined`].
//!
//! ## §587
//!
//! But how are dependency lists represented? It’s simple: The linear combination
//! `α_1v_1+⋯+α_kv_k+β` appears in `k+1` value nodes. If
//! `q=dep_list(p)` points to this list, and if `k>0`, then `value(q)=` (which is a [`fraction`]); [`info(q)`] points to the location
//! of `v_1`; and [`link(p)`] points to the dependency list
//! `α_2v_2+⋯+α_kv_k+β`. On the other hand if `k=0`,
//! then `value(q)=` (which is [`scaled`]) and `info(q)=null`.
//! The independent variables `v_1`, …, `v_k` have been sorted so that
//! they appear in decreasing order of their [`value`] fields (i.e., of
//! their serial numbers).  (It is convenient to use decreasing order,
//! since `value(null)=0`. If the independent variables were not sorted by
//! serial number but by some other criterion, such as their location in [`mem`],
//! the equation-solving mechanism would be too system-dependent, because
//! the ordering can affect the computed results.)
//!
//! The [`link`] field in the node that contains the constant term `β` is
//! called the *final link* of the dependency list. METAFONT maintains
//! a doubly-linked master list of all dependency lists, in terms of a permanently
//! allocated node
//! in [`mem`] called `dep_head`. If there are no dependencies, we have
//! `link(dep_head)=dep_head` and `prev_dep(dep_head)=dep_head`;
//! otherwise [`link(dep_head)`] points to the first dependent variable, say `p`,
//! and `prev_dep(p)=dep_head`. We have `type(p)=dependent`, and [`dep_list(p)`]
//! points to its dependency list. If the final link of that dependency list
//! occurs in location `q`, then [`link(q)`] points to the next dependent
//! variable (say `r`); and we have `prev_dep(r)=q`, etc.
//!
//! ## §588
//!
//! Actually the description above contains a little white lie. There’s
//! another kind of variable called [`proto_dependent`], which is
//! just like a [`dependent`] one except that the `α` coefficients
//! in its dependency list are [`scaled`] instead of being fractions.
//! Proto-dependency lists are mixed with dependency lists in the
//! nodes reachable from `dep_head`.
//!
//! ## §592
//!
//! One of the main operations needed on dependency lists is to add a multiple
//! of one list to the other; we call this [`p_plus_fq`], where `p` and `q` point
//! to dependency lists and `f` is a fraction.
//!
//! If the coefficient of any independent variable becomes `coef_bound` or
//! more, in absolute value, this procedure changes the type of that variable
//! to ‘[`independent_needing_fix`]’, and sets the global variable [`fix_needed`]
//! to `true`. The value of `coef_bound=μ` is chosen so that
//! `μ^2+μ<8`; this means that the numbers we deal with won’t
//! get too large. (Instead of the “optimum” `μ=(√33-1)/2≈2.3723`, the safer value 7/3 is taken as the threshold.)
//!
//! The changes mentioned in the preceding paragraph are actually done only if
//! the global variable [`watch_coefs`] is `true`. But it usually is; in fact,
//! it is `false` only when METAFONT is making a dependency list that will soon
//! be equated to zero.
//!
//! Several procedures that act on dependency lists, including [`p_plus_fq`],
//! set the global variable [`dep_final`] to the final (constant term) node of
//! the dependency list that they produce.
//!
//! ## §612
//!
//! Here we want to change the coefficients from [`scaled`] to [`fraction`],
//! except in the constant term. In the common case of a trivial equation
//! like ‘`x=3.14`’, we will have `v=-fraction_one`, `q=p`, and `t=dependent`.
//!
//! ## §617
//!
//! The `check_mem` procedure, which is used only when METAFONT is being
//! debugged, makes sure that the current dependency lists are well formed.
//!
//! [`dep_final`]: field@crate::equations::Equations::dep_final
//! [`dep_list(p)`]: crate::memory::Memory::dep_list
//! [`dependent`]: crate::symbols::commands::DEPENDENT
//! [`fix_needed`]: field@crate::equations::Equations::fix_needed
//! [`fraction`]: crate::arith::Fraction
//! [`independent`]: crate::symbols::commands::INDEPENDENT
//! [`independent_needing_fix`]: crate::equations::INDEPENDENT_NEEDING_FIX
//! [`info(q)`]: crate::memory::Memory::info
//! [`known`]: crate::symbols::commands::KNOWN
//! [`link`]: crate::memory::Memory::link
//! [`link(dep_head)`]: crate::memory::Memory::link
//! [`link(p)`]: crate::memory::Memory::link
//! [`link(q)`]: crate::memory::Memory::link
//! [`mem`]: field@crate::memory::Memory::mem
//! [`numeric_type`]: crate::symbols::commands::NUMERIC_TYPE
//! [`p_plus_fq`]: crate::Mf::p_plus_fq
//! [`proto_dependent`]: crate::symbols::commands::PROTO_DEPENDENT
//! [`scaled`]: crate::arith::Scaled
//! [`undefined`]: crate::symbols::commands::UNDEFINED
//! [`value`]: crate::memory::Memory::value
//! [`value(p)`]: crate::memory::Memory::value
//! [`watch_coefs`]: field@crate::equations::Equations::watch_coefs

use crate::Mf;
use crate::config::MEM_MIN;
use crate::arith::{Arithmetic, Fraction, Scaled, round_fraction};
use crate::errors::{ERROR_STOP_MODE, Exit};
use crate::memory::{Memory, Pointer};
use crate::memory::tokens::Type;
use crate::symbols::commands::{DEPENDENT, INDEPENDENT, KNOWN, PROTO_DEPENDENT};
use crate::variables::VALUE_NODE_SIZE;

pub mod nonlinear;

/// The number of words per dependency node.
///
/// §587
pub const DEP_NODE_SIZE: i32 = 2;

/// A [`fraction`] coefficient less than this is zeroed.
///
/// §594
///
/// [`fraction`]: crate::arith::Fraction
pub const FRACTION_THRESHOLD: i32 = 2685;

/// Half of [`fraction_threshold`].
///
/// §594
///
/// [`fraction_threshold`]: crate::equations::FRACTION_THRESHOLD
pub const HALF_FRACTION_THRESHOLD: i32 = 1342;

/// Half of [`scaled_threshold`].
///
/// §594
///
/// [`scaled_threshold`]: crate::equations::SCALED_THRESHOLD
pub const HALF_SCALED_THRESHOLD: i32 = 4;

/// This variable already appears in `s`.
///
/// §605
pub const INDEPENDENT_BEING_FIXED: Type = Type(1);

/// §592
pub const INDEPENDENT_NEEDING_FIX: Type = Type(0);

/// A [`scaled`] coefficient less than this is zeroed.
///
/// §594
///
/// [`scaled`]: crate::arith::Scaled
pub const SCALED_THRESHOLD: i32 = 8;

/// The serial numbers are multiplied by this factor.
///
/// §585
pub const S_SCALE: i32 = 64;

/// Dynamic linear equations.
pub struct Equations {
    /// The most recent serial number, times [`s_scale`].
    ///
    /// §585
    ///
    /// [`s_scale`]: crate::equations::S_SCALE
    pub serial_no: i32,
    /// Does at least one [`independent`] variable need scaling?
    ///
    /// §592
    ///
    /// [`independent`]: crate::symbols::commands::INDEPENDENT
    pub fix_needed: bool,
    /// Should we scale coefficients that exceed `coef_bound`?
    ///
    /// §592
    pub watch_coefs: bool,
    /// Location of the constant term and final link.
    ///
    /// §592
    pub dep_final: Pointer,
}

impl Default for Equations {
    fn default() -> Self {
        Equations {
            serial_no: 0,
            fix_needed: false,
            watch_coefs: false,
            dep_final: Pointer(0),
        }
    }
}

impl Equations {
    /// Similarly, we sometimes need to divide a dependency list
    /// by a given [`scaled`] constant.
    ///
    /// §600
    ///
    /// [`scaled`]: crate::arith::Scaled
    pub fn p_over_v(
        &mut self,
        mut p: Pointer,
        mut v: Scaled,
        mut t0: i32,
        mut t1: i32,
        arith: &mut Arithmetic,
        memory: &mut Memory,
    ) -> Pointer {
        let mut ret: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut s: Pointer = Pointer(0);
        let mut w: i32 = 0;
        let mut threshold: i32 = 0;
        let mut scaling_down: bool = false;
        if t0 != t1 {
            scaling_down = true;
        } else {
            scaling_down = false;
        };
        if t1 == DEPENDENT {
            threshold = HALF_FRACTION_THRESHOLD;
        } else {
            threshold = HALF_SCALED_THRESHOLD;
        };
        r = Pointer(29999);
        while memory.info(p) != MEM_MIN {
            if scaling_down {
                if (v).abs() < 524288 {
                    w = arith.make_scaled(memory.value(p), (v * 4096).0).0;
                } else {
                    w = {
                        let t0 = round_fraction(Fraction(memory.value(p))).0;
                        arith.make_scaled(t0, v.0)
                    }
                        .0;
                };
            } else {
                w = arith.make_scaled(memory.value(p), v.0).0;
            };
            if (w).abs() <= threshold {
                s = memory.link(p);
                memory.free_node(p, DEP_NODE_SIZE);
                p = s;
            } else {
                if (w).abs() >= 626349397 {
                    self.fix_needed = true;
                    memory.set_type(memory.info(p), INDEPENDENT_NEEDING_FIX);
                }
                memory.set_link(r, p);
                r = p;
                memory.set_value(p, w);
                p = memory.link(p);
            };
        }
        memory.set_link(r, p);
        let t1 = arith.make_scaled(memory.value(p), v.0).0;
        memory.set_value(p, t1);
        ret = memory.link(Pointer(29999));
        ret
    }

    /// A somewhat simpler routine will multiply a dependency list
    /// by a given constant `v`. The constant is either a [`fraction`] less than
    /// `fraction_one`, or it is [`scaled`]. In the latter case we might be forced to
    /// convert a dependency list to a proto-dependency list.
    /// Parameters `t0` and `t1` are the list types before and after;
    /// they should agree unless `t0=dependent` and `t1=proto_dependent`
    /// and `v_is_scaled=true`.
    ///
    /// §599
    ///
    /// [`fraction`]: crate::arith::Fraction
    /// [`scaled`]: crate::arith::Scaled
    pub fn p_times_v(
        &mut self,
        mut p: Pointer,
        mut v: i32,
        mut t0: i32,
        mut t1: i32,
        mut v_is_scaled: bool,
        arith: &mut Arithmetic,
        memory: &mut Memory,
    ) -> Pointer {
        let mut ret: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut s: Pointer = Pointer(0);
        let mut w: i32 = 0;
        let mut threshold: i32 = 0;
        let mut scaling_down: bool = false;
        if t0 != t1 {
            scaling_down = true;
        } else {
            scaling_down = !v_is_scaled;
        };
        if t1 == DEPENDENT {
            threshold = HALF_FRACTION_THRESHOLD;
        } else {
            threshold = HALF_SCALED_THRESHOLD;
        };
        r = Pointer(29999);
        while memory.info(p) != MEM_MIN {
            if scaling_down {
                w = arith.take_fraction(v, Fraction(memory.value(p)));
            } else {
                w = arith.take_scaled(v, Scaled(memory.value(p)));
            };
            if (w).abs() <= threshold {
                s = memory.link(p);
                memory.free_node(p, DEP_NODE_SIZE);
                p = s;
            } else {
                if (w).abs() >= 626349397 {
                    self.fix_needed = true;
                    memory.set_type(memory.info(p), INDEPENDENT_NEEDING_FIX);
                }
                memory.set_link(r, p);
                r = p;
                memory.set_value(p, w);
                p = memory.link(p);
            };
        }
        memory.set_link(r, p);
        if v_is_scaled {
            let t0 = arith.take_scaled(memory.value(p), Scaled(v));
            memory.set_value(p, t0);
        } else {
            let t1 = arith.take_fraction(memory.value(p), Fraction(v));
            memory.set_value(p, t1);
        };
        ret = memory.link(Pointer(29999));
        ret
    }

    /// The `new_dep` routine installs a dependency list `p` into the value node `q`,
    /// linking it into the list of all known dependencies. We assume that
    /// [`dep_final`] points to the final node of list `p`.
    ///
    /// §606
    ///
    /// [`dep_final`]: field@crate::equations::Equations::dep_final
    pub fn new_dep(&mut self, mut q: Pointer, mut p: Pointer, memory: &mut Memory) {
        let mut r: Pointer = Pointer(0);
        memory.set_dep_list(q, p);
        memory.set_prev_dep(q, Pointer(13));
        r = memory.link(Pointer(13));
        memory.set_link(self.dep_final, r);
        memory.set_prev_dep(r, self.dep_final);
        memory.set_link(Pointer(13), q);
    }
}

impl Memory {
    /// Half of the [`value`] field in a [`dependent`] variable.
    ///
    /// §587
    ///
    /// [`dependent`]: crate::symbols::commands::DEPENDENT
    /// [`value`]: crate::memory::Memory::value
    pub fn dep_list(&self, p: Pointer) -> Pointer {
        self.link(p + 1)
    }

    /// Half of the [`value`] field in a [`dependent`] variable.
    ///
    /// §587
    ///
    /// [`dependent`]: crate::symbols::commands::DEPENDENT
    /// [`value`]: crate::memory::Memory::value
    pub fn set_dep_list(&mut self, p: Pointer, v: Pointer) {
        self.set_link(p + 1, v);
    }

    /// The other half; makes a doubly linked list.
    ///
    /// §587
    pub fn prev_dep(&self, p: Pointer) -> Pointer {
        self.info(p + 1)
    }

    /// The other half; makes a doubly linked list.
    ///
    /// §587
    pub fn set_prev_dep(&mut self, p: Pointer, v: Pointer) {
        self.set_info(p + 1, v);
    }

    /// The maximum absolute value of a coefficient in a given dependency list
    /// is returned by the following simple function.
    ///
    /// §591
    pub fn max_coef(&mut self, mut p: Pointer) -> Fraction {
        let mut ret: Fraction = Fraction(0);
        let mut x: Fraction = Fraction(0);
        x = Fraction(0);
        while self.info(p) != MEM_MIN {
            if (self.value(p)).abs() > x.0 {
                x = Fraction((self.value(p)).abs());
            }
            p = self.link(p);
        }
        ret = x;
        ret
    }
}

/// # Dynamic linear equations
///
/// See [`equations`](crate::equations).
impl Mf {
    /// Here is a procedure that prints a dependency list in symbolic form.
    /// The second parameter should be either [`dependent`] or [`proto_dependent`],
    /// to indicate the scaling of the coefficients.
    ///
    /// §589
    ///
    /// [`dependent`]: crate::symbols::commands::DEPENDENT
    /// [`proto_dependent`]: crate::symbols::commands::PROTO_DEPENDENT
    pub fn print_dependency(&mut self, mut p: Pointer, mut t: i32) -> Result<(), Exit> {
        let mut v: i32 = 0;
        let mut pp: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        pp = p;
        loop {
            v = (self.memory.value(p)).abs();
            q = self.memory.info(p);
            if q == MEM_MIN {
                if v != 0 || p == pp {
                    if self.memory.value(p) > 0 {
                        if p != pp {
                            self.print_char(43);
                        }
                    }
                    self.print_scaled(Scaled(self.memory.value(p)));
                }
                return Ok(());
            }
            if self.memory.value(p) < 0 {
                self.print_char(45);
            } else if p != pp {
                self.print_char(43);
            }
            if t == DEPENDENT {
                v = round_fraction(Fraction(v)).0;
            }
            if v != 65536 {
                self.print_scaled(Scaled(v));
            }
            if self.memory.type_(q) != INDEPENDENT {
                return Err(Exit::Confusion(588));
            }
            self.print_variable_name(q)?;
            v = self.memory.value(q) % S_SCALE;
            while v > 0 {
                self.print(589);
                v -= 2;
            }
            p = self.memory.link(p);
        };
    }

    /// The `p_plus_fq` procedure has a fourth parameter, `t`, that should be
    /// set to [`proto_dependent`] if `p` is a proto-dependency list. In this
    /// case `f` will be [`scaled`], not a [`fraction`]. Similarly, the fifth parameter `tt`
    /// should be [`proto_dependent`] if `q` is a proto-dependency list.
    ///
    /// List `q` is unchanged by the operation; but list `p` is totally destroyed.
    ///
    /// The final link of the dependency list or proto-dependency list returned
    /// by `p_plus_fq` is the same as the original final link of `p`. Indeed, the
    /// constant term of the result will be located in the same [`mem`] location
    /// as the original constant term of `p`.
    ///
    /// Coefficients of the result are assumed to be zero if they are less than
    /// a certain threshold. This compensates for inevitable rounding errors,
    /// and tends to make more variables ‘[`known`]’. The threshold is approximately
    /// `10^(-5)` in the case of normal dependency lists, `10^(-4)` for
    /// proto-dependencies.
    ///
    /// §594
    ///
    /// [`fraction`]: crate::arith::Fraction
    /// [`known`]: crate::symbols::commands::KNOWN
    /// [`mem`]: field@crate::memory::Memory::mem
    /// [`proto_dependent`]: crate::symbols::commands::PROTO_DEPENDENT
    /// [`scaled`]: crate::arith::Scaled
    pub fn p_plus_fq(
        &mut self,
        mut p: Pointer,
        mut f: i32,
        mut q: Pointer,
        mut t: i32,
        mut tt: i32,
    ) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut pp: Pointer = Pointer(0);
        let mut qq: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut s: Pointer = Pointer(0);
        let mut threshold: i32 = 0;
        let mut v: i32 = 0;
        if t == DEPENDENT {
            threshold = FRACTION_THRESHOLD;
        } else {
            threshold = SCALED_THRESHOLD;
        };
        r = Pointer(29999);
        pp = self.memory.info(p);
        qq = self.memory.info(q);
        'l30: loop {
            if pp == qq {
                if pp == MEM_MIN {
                    break 'l30;
                } else {
                    if tt == DEPENDENT {
                        v = self.memory.value(p)
                            + self
                                .arith
                                .take_fraction(f, Fraction(self.memory.value(q)));
                    } else {
                        v = self.memory.value(p)
                            + self.arith.take_scaled(f, Scaled(self.memory.value(q)));
                    };
                    self.memory.set_value(p, v);
                    s = p;
                    p = self.memory.link(p);
                    if (v).abs() < threshold {
                        self.memory.free_node(s, DEP_NODE_SIZE);
                    } else {
                        if (v).abs() >= 626349397 {
                            if self.equations.watch_coefs {
                                self.memory.set_type(qq, INDEPENDENT_NEEDING_FIX);
                                self.equations.fix_needed = true;
                            }
                        }
                        self.memory.set_link(r, s);
                        r = s;
                    };
                    pp = self.memory.info(p);
                    q = self.memory.link(q);
                    qq = self.memory.info(q);
                };
            } else if self.memory.value(pp) < self.memory.value(qq) {
                if tt == DEPENDENT {
                    v = self.arith.take_fraction(f, Fraction(self.memory.value(q)));
                } else {
                    v = self.arith.take_scaled(f, Scaled(self.memory.value(q)));
                };
                if (v).abs() > threshold / 2 {
                    s = self.get_node(DEP_NODE_SIZE)?;
                    self.memory.set_info(s, qq);
                    self.memory.set_value(s, v);
                    if (v).abs() >= 626349397 {
                        if self.equations.watch_coefs {
                            self.memory.set_type(qq, INDEPENDENT_NEEDING_FIX);
                            self.equations.fix_needed = true;
                        }
                    }
                    self.memory.set_link(r, s);
                    r = s;
                }
                q = self.memory.link(q);
                qq = self.memory.info(q);
            } else {
                self.memory.set_link(r, p);
                r = p;
                p = self.memory.link(p);
                pp = self.memory.info(p);
            };
        };
        if t == DEPENDENT {
            let t2 = {
                let t0 = self.memory.value(p);
                let t1 = self.arith.take_fraction(self.memory.value(q), Fraction(f));
                self.arith.slow_add(t0, t1)
            };
            self.memory.set_value(p, t2);
        } else {
            let t5 = {
                let t3 = self.memory.value(p);
                let t4 = self.arith.take_scaled(self.memory.value(q), Scaled(f));
                self.arith.slow_add(t3, t4)
            };
            self.memory.set_value(p, t5);
        };
        self.memory.set_link(r, p);
        self.equations.dep_final = p;
        ret = self.memory.link(Pointer(29999));
        Ok(ret)
    }

    /// Here’s a simple procedure that reports an error when a variable
    /// has just received a known value that’s out of the required range.
    ///
    /// §602
    pub fn val_too_big(&mut self, mut x: Scaled) -> Result<(), Exit> {
        if self.internals.internal[39] > 0 {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.print_nl(261);
            self.print(590);
            self.print_scaled(x);
            self.print_char(41);
            self.errors.help_ptr = 4;
            self.errors.help_line[3] = 591;
            self.errors.help_line[2] = 592;
            self.errors.help_line[1] = 593;
            self.errors.help_line[0] = 594;
            self.error()?;
        }
        Ok(())
    }

    /// When a dependent variable becomes known, the following routine
    /// removes its dependency list. Here `p` points to the variable, and
    /// `q` points to the dependency list (which is one node long).
    ///
    /// §603
    pub fn make_known(&mut self, mut p: Pointer, mut q: Pointer) -> Result<(), Exit> {
        let mut t: Type = Type(0);
        self.memory.set_prev_dep(self.memory.link(q), self.memory.prev_dep(p));
        self.memory.set_link(self.memory.prev_dep(p), self.memory.link(q));
        t = self.memory.type_(p);
        self.memory.set_type(p, KNOWN);
        self.memory.set_value(p, self.memory.value(q));
        self.memory.free_node(q, DEP_NODE_SIZE);
        if (self.memory.value(p)).abs() >= 268435456 {
            self.val_too_big(Scaled(self.memory.value(p)))?;
        }
        if self.internals.internal[1] > 0 {
            if self.internals.interesting(p, &mut self.memory) {
                self.internals.begin_diagnostic(&mut self.errors, &mut self.printer);
                self.print_nl(595);
                self.print_variable_name(p)?;
                self.print_char(61);
                self.print_scaled(Scaled(self.memory.value(p)));
                self.end_diagnostic(false);
            }
        }
        if self.parser.cur_exp == p.0 {
            if self.parser.cur_type == t {
                self.parser.cur_type = KNOWN;
                self.parser.cur_exp = self.memory.value(p);
                self.memory.free_node(p, VALUE_NODE_SIZE);
            }
        }
        Ok(())
    }

    /// The `fix_dependencies` routine is called into action when [`fix_needed`]
    /// has been triggered. The program keeps a list `s` of independent variables
    /// whose coefficients must be divided by 4.
    ///
    /// In unusual cases, this fixup process might reduce one or more coefficients
    /// to zero, so that a variable will become known more or less by default.
    ///
    /// §604
    ///
    /// [`fix_needed`]: field@crate::equations::Equations::fix_needed
    pub fn fix_dependencies(&mut self) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut s: Pointer = Pointer(0);
        let mut t: Pointer = Pointer(0);
        let mut x: Pointer = Pointer(0);
        r = self.memory.link(Pointer(13));
        s = Pointer(MEM_MIN);
        while r != 13 {
            t = r;
            r = t + 1;
            'l30: loop {
                q = self.memory.link(r);
                x = self.memory.info(q);
                if x == MEM_MIN {
                    break 'l30;
                }
                if self.memory.type_(x) <= INDEPENDENT_BEING_FIXED {
                    if self.memory.type_(x) < INDEPENDENT_BEING_FIXED {
                        p = self.get_avail()?;
                        self.memory.set_link(p, s);
                        s = p;
                        self.memory.set_info(s, x);
                        self.memory.set_type(x, INDEPENDENT_BEING_FIXED);
                    }
                    self.memory.set_value(q, self.memory.value(q) / 4);
                    if self.memory.value(q) == 0 {
                        self.memory.set_link(r, self.memory.link(q));
                        self.memory.free_node(q, DEP_NODE_SIZE);
                        q = r;
                    }
                }
                r = q;
            };
            r = self.memory.link(q);
            if q == self.memory.dep_list(t) {
                self.make_known(t, q)?;
            }
        }
        while s != MEM_MIN {
            p = self.memory.link(s);
            x = self.memory.info(s);
            self.memory.set_link(s, self.memory.avail);
            self.memory.avail = s;
            s = p;
            self.memory.set_type(x, INDEPENDENT);
            self.memory.set_value(x, self.memory.value(x) + 2);
        }
        self.equations.fix_needed = false;
        Ok(())
    }

    /// It is convenient to have another subroutine for the special case
    /// of [`p_plus_fq`] when `f=1.0`. In this routine lists `p` and `q` are
    /// both of the same type `t` (either [`dependent`] or [`proto_dependent`]).
    ///
    /// §597
    ///
    /// [`dependent`]: crate::symbols::commands::DEPENDENT
    /// [`p_plus_fq`]: crate::Mf::p_plus_fq
    /// [`proto_dependent`]: crate::symbols::commands::PROTO_DEPENDENT
    pub fn p_plus_q(
        &mut self,
        mut p: Pointer,
        mut q: Pointer,
        mut t: i32,
    ) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut pp: Pointer = Pointer(0);
        let mut qq: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut s: Pointer = Pointer(0);
        let mut threshold: i32 = 0;
        let mut v: i32 = 0;
        if t == DEPENDENT {
            threshold = FRACTION_THRESHOLD;
        } else {
            threshold = SCALED_THRESHOLD;
        };
        r = Pointer(29999);
        pp = self.memory.info(p);
        qq = self.memory.info(q);
        'l30: loop {
            if pp == qq {
                if pp == MEM_MIN {
                    break 'l30;
                } else {
                    v = self.memory.value(p) + self.memory.value(q);
                    self.memory.set_value(p, v);
                    s = p;
                    p = self.memory.link(p);
                    pp = self.memory.info(p);
                    if (v).abs() < threshold {
                        self.memory.free_node(s, DEP_NODE_SIZE);
                    } else {
                        if (v).abs() >= 626349397 {
                            if self.equations.watch_coefs {
                                self.memory.set_type(qq, INDEPENDENT_NEEDING_FIX);
                                self.equations.fix_needed = true;
                            }
                        }
                        self.memory.set_link(r, s);
                        r = s;
                    };
                    q = self.memory.link(q);
                    qq = self.memory.info(q);
                };
            } else if self.memory.value(pp) < self.memory.value(qq) {
                s = self.get_node(DEP_NODE_SIZE)?;
                self.memory.set_info(s, qq);
                self.memory.set_value(s, self.memory.value(q));
                q = self.memory.link(q);
                qq = self.memory.info(q);
                self.memory.set_link(r, s);
                r = s;
            } else {
                self.memory.set_link(r, p);
                r = p;
                p = self.memory.link(p);
                pp = self.memory.info(p);
            };
        };
        let t0 = self.arith.slow_add(self.memory.value(p), self.memory.value(q));
        self.memory.set_value(p, t0);
        self.memory.set_link(r, p);
        self.equations.dep_final = p;
        ret = self.memory.link(Pointer(29999));
        Ok(ret)
    }

    /// Here’s another utility routine for dependency lists. When an independent
    /// variable becomes dependent, we want to remove it from all existing
    /// dependencies. The `p_with_x_becoming_q` function computes the
    /// dependency list of `p` after variable `x` has been replaced by `q`.
    ///
    /// This procedure has basically the same calling conventions as [`p_plus_fq`]:
    /// List `q` is unchanged; list `p` is destroyed; the constant node and the
    /// final link are inherited from `p`; and the fourth parameter tells whether
    /// or not `p` is [`proto_dependent`]. However, the global variable [`dep_final`]
    /// is not altered if `x` does not occur in list `p`.
    ///
    /// §601
    ///
    /// [`dep_final`]: field@crate::equations::Equations::dep_final
    /// [`p_plus_fq`]: crate::Mf::p_plus_fq
    /// [`proto_dependent`]: crate::symbols::commands::PROTO_DEPENDENT
    pub fn p_with_x_becoming_q(
        &mut self,
        mut p: Pointer,
        mut x: Pointer,
        mut q: Pointer,
        mut t: i32,
    ) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut s: Pointer = Pointer(0);
        let mut v: i32 = 0;
        let mut sx: i32 = 0;
        s = p;
        r = Pointer(29999);
        sx = self.memory.value(x);
        while self.memory.value(self.memory.info(s)) > sx {
            r = s;
            s = self.memory.link(s);
        }
        if self.memory.info(s) != x {
            ret = p;
        } else {
            self.memory.set_link(Pointer(29999), p);
            self.memory.set_link(r, self.memory.link(s));
            v = self.memory.value(s);
            self.memory.free_node(s, DEP_NODE_SIZE);
            ret = self.p_plus_fq(self.memory.link(Pointer(29999)), v, q, t, DEPENDENT)?;
        };
        Ok(ret)
    }

    /// Here is one of the ways a dependency list gets started.
    /// The `const_dependency` routine produces a list that has nothing but
    /// a constant term.
    ///
    /// §607
    pub fn const_dependency(&mut self, mut v: Scaled) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        self.equations.dep_final = self.get_node(DEP_NODE_SIZE)?;
        self.memory.set_value(self.equations.dep_final, v.0);
        self.memory.set_info(self.equations.dep_final, Pointer(MEM_MIN));
        ret = self.equations.dep_final;
        Ok(ret)
    }

    /// And here’s a more interesting way to start a dependency list from scratch:
    /// The parameter to `single_dependency` is the location of an
    /// independent variable `x`, and the result is the simple dependency list
    /// ‘`x+0`’.
    ///
    /// In the unlikely event that the given independent variable has been doubled so
    /// often that we can’t refer to it with a nonzero coefficient,
    /// `single_dependency` returns the simple list ‘0’.  This case can be
    /// recognized by testing that the returned list pointer is equal to
    /// [`dep_final`].
    ///
    /// §608
    ///
    /// [`dep_final`]: field@crate::equations::Equations::dep_final
    pub fn single_dependency(&mut self, mut p: Pointer) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut m: i32 = 0;
        m = self.memory.value(p) % S_SCALE;
        if m > 28 {
            ret = self.const_dependency(Scaled(0))?;
        } else {
            q = self.get_node(DEP_NODE_SIZE)?;
            self.memory.set_value(q, self.functions.two_to_the[(28 - m) as usize]);
            self.memory.set_info(q, p);
            let t0 = self.const_dependency(Scaled(0))?;
            self.memory.set_link(q, t0);
            ret = q;
        };
        Ok(ret)
    }

    /// We sometimes need to make an exact copy of a dependency list.
    ///
    /// §609
    pub fn copy_dep_list(&mut self, mut p: Pointer) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        q = self.get_node(DEP_NODE_SIZE)?;
        self.equations.dep_final = q;
        'l30: loop {
            self.memory.set_info(self.equations.dep_final, self.memory.info(p));
            self.memory.set_value(self.equations.dep_final, self.memory.value(p));
            if self.memory.info(self.equations.dep_final) == MEM_MIN {
                break 'l30;
            }
            let t0 = self.get_node(DEP_NODE_SIZE)?;
            self.memory.set_link(self.equations.dep_final, t0);
            self.equations.dep_final = self.memory.link(self.equations.dep_final);
            p = self.memory.link(p);
        };
        ret = q;
        Ok(ret)
    }

    /// But how do variables normally become known? Ah, now we get to the heart of the
    /// equation-solving mechanism. The `linear_eq` procedure is given a [`dependent`]
    /// or [`proto_dependent`] list, `p`, in which at least one independent variable
    /// appears. It equates this list to zero, by choosing an independent variable
    /// with the largest coefficient and making it dependent on the others. The
    /// newly dependent variable is eliminated from all current dependencies,
    /// thereby possibly making other dependent variables known.
    ///
    /// The given list `p` is, of course, totally destroyed by all this processing.
    ///
    /// §610
    ///
    /// [`dependent`]: crate::symbols::commands::DEPENDENT
    /// [`proto_dependent`]: crate::symbols::commands::PROTO_DEPENDENT
    pub fn linear_eq(&mut self, mut p: Pointer, mut t: i32) -> Result<(), Exit> {
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut s: Pointer = Pointer(0);
        let mut x: Pointer = Pointer(0);
        let mut n: i32 = 0;
        let mut v: i32 = 0;
        let mut prev_r: Pointer = Pointer(0);
        let mut final_node: Pointer = Pointer(0);
        let mut w: i32 = 0;
        q = p;
        r = self.memory.link(p);
        v = self.memory.value(q);
        while self.memory.info(r) != MEM_MIN {
            if (self.memory.value(r)).abs() > (v).abs() {
                q = r;
                v = self.memory.value(r);
            }
            r = self.memory.link(r);
        }
        x = self.memory.info(q);
        n = self.memory.value(x) % S_SCALE;
        s = Pointer(29999);
        self.memory.set_link(s, p);
        r = p;
        loop {
            if r == q {
                self.memory.set_link(s, self.memory.link(r));
                self.memory.free_node(r, DEP_NODE_SIZE);
            } else {
                w = self.arith.make_fraction(self.memory.value(r), v).0;
                if (w).abs() <= HALF_FRACTION_THRESHOLD {
                    self.memory.set_link(s, self.memory.link(r));
                    self.memory.free_node(r, DEP_NODE_SIZE);
                } else {
                    self.memory.set_value(r, -w);
                    s = r;
                };
            };
            r = self.memory.link(s);
            if self.memory.info(r) == MEM_MIN {
                break;
            }
        };
        if t == PROTO_DEPENDENT {
            let t0 = (-self.arith.make_scaled(self.memory.value(r), v)).0;
            self.memory.set_value(r, t0);
        } else if v != -268435456 {
            let t1 = (-self.arith.make_fraction(self.memory.value(r), v)).0;
            self.memory.set_value(r, t1);
        }
        final_node = r;
        p = self.memory.link(Pointer(29999));
        if self.internals.internal[1] > 0 {
            if self.internals.interesting(x, &mut self.memory) {
                self.internals.begin_diagnostic(&mut self.errors, &mut self.printer);
                self.print_nl(596);
                self.print_variable_name(x)?;
                w = n;
                while w > 0 {
                    self.print(589);
                    w -= 2;
                }
                self.print_char(61);
                self.print_dependency(p, DEPENDENT)?;
                self.end_diagnostic(false);
            }
        }
        prev_r = Pointer(13);
        r = self.memory.link(Pointer(13));
        while r != 13 {
            s = self.memory.dep_list(r);
            q = self.p_with_x_becoming_q(s, x, p, self.memory.type_(r).0)?;
            if self.memory.info(q) == MEM_MIN {
                self.make_known(r, q)?;
            } else {
                self.memory.set_dep_list(r, q);
                loop {
                    q = self.memory.link(q);
                    if self.memory.info(q) == MEM_MIN {
                        break;
                    }
                };
                prev_r = q;
            };
            r = self.memory.link(prev_r);
        }
        if n > 0 {
            s = Pointer(29999);
            self.memory.set_link(Pointer(29999), p);
            r = p;
            loop {
                if n > 30 {
                    w = 0;
                } else {
                    w = self.memory.value(r) / self.functions.two_to_the[n as usize];
                };
                if (w).abs() <= HALF_FRACTION_THRESHOLD && self.memory.info(r) != MEM_MIN
                {
                    self.memory.set_link(s, self.memory.link(r));
                    self.memory.free_node(r, DEP_NODE_SIZE);
                } else {
                    self.memory.set_value(r, w);
                    s = r;
                };
                r = self.memory.link(s);
                if self.memory.info(s) == MEM_MIN {
                    break;
                }
            };
            p = self.memory.link(Pointer(29999));
        }
        if self.memory.info(p) == MEM_MIN {
            self.memory.set_type(x, KNOWN);
            self.memory.set_value(x, self.memory.value(p));
            if (self.memory.value(x)).abs() >= 268435456 {
                self.val_too_big(Scaled(self.memory.value(x)))?;
            }
            self.memory.free_node(p, DEP_NODE_SIZE);
            if self.parser.cur_exp == x.0 {
                if self.parser.cur_type == INDEPENDENT {
                    self.parser.cur_exp = self.memory.value(x);
                    self.parser.cur_type = KNOWN;
                    self.memory.free_node(x, VALUE_NODE_SIZE);
                }
            }
        } else {
            self.memory.set_type(x, Type(DEPENDENT));
            self.equations.dep_final = final_node;
            self.equations.new_dep(x, p, &mut self.memory);
            if self.parser.cur_exp == x.0 {
                if self.parser.cur_type == INDEPENDENT {
                    self.parser.cur_type = Type(DEPENDENT);
                }
            }
        };
        if self.equations.fix_needed {
            self.fix_dependencies()?;
        }
        Ok(())
    }
}
