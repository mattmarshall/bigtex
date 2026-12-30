//! Parsing secondary and higher expressions.
//!
//! Methods of [`Mf`]:
//!
//! - [`binary_mac`](crate::Mf::binary_mac): The following procedure calls a macro that has two parameters, `p` and `cur_exp`.
//! - [`materialize_pen`](crate::Mf::materialize_pen): A `future_pen` becomes a full-fledged pen here.
//! - [`known_pair`](crate::Mf::known_pair): The `known_pair` subroutine sets `cur_x` and `cur_y` to the components of the current expression, assuming that the current expression is a pair of known numerics.
//! - [`new_knot`](crate::Mf::new_knot): Convert a pair to a knot with two endpoints.
//! - [`scan_direction`](crate::Mf::scan_direction): The `scan_direction` subroutine looks at the directional information that is enclosed in braces, and also scans ahead to the following character.
//! - [`scan_secondary`](crate::Mf::scan_secondary): After the intricacies of `scan_primary`, the `scan_secondary` routine is refreshingly simple.
//! - [`scan_tertiary`](crate::Mf::scan_tertiary): The next procedure, `scan_tertiary`, is pretty much the same deal.
//! - [`scan_expression`](crate::Mf::scan_expression): Finally we reach the deepest level in our quartet of parsing routines.
//! - [`get_boolean`](crate::Mf::get_boolean): Finally, we sometimes need to scan an expression whose value is supposed to be either `true_code` or `false_code`.
//!
//! # Parsing secondary and higher expressions
//!
//! Part 41 of the book, §862 to §892.
//!
//! ## §866
//!
//! We placed the three points `(0,0)`, `(1,0)`, `(0,1)` into a `pencircle`,
//! and they have now been transformed to `(u,v)`, `(A+u,B+v)`, `(C+u,D+v)`;
//! this gives us enough information to deduce the transformation
//! `(x,y)↦(Ax+Cy+u,Bx+Dy+v)`.
//!
//! Given (`A,B,C,D)` we can always find `(a,b,θ,φ)` such that
//!
//! ~~~text
//! \eqalign{A&=a\cos\phi\cos\theta-b\sin\phi\sin\theta;\cr
//! B&=a\cos\phi\sin\theta+b\sin\phi\cos\theta;\cr
//! C&=-a\sin\phi\cos\theta-b\cos\phi\sin\theta;\cr
//! D&=-a\sin\phi\sin\theta+b\cos\phi\cos\theta.\cr}
//! ~~~
//!
//! In this notation, the unit circle `(cos t,sin t)` is transformed into
//!
//! ~~~text
//! (acos (φ+t)cos θ-bsin (φ+t)sin θ,
//! acos (φ+t)sin θ+bsin (φ+t)cos θ) + (u,v),
//! ~~~
//!
//! which is an ellipse with semi-axes `(a,b)`, rotated by `θ` and
//! shifted by `(u,v)`. To solve the stated equations, we note that it is
//! necessary and sufficient to solve
//!
//! ~~~text
//! \eqalign{A-D&=(a-b)\cos(\theta-\phi),\cr
//! B+C&=(a-b)\sin(\theta-\phi),\cr}
//! \qquad
//! \eqalign{A+D&=(a+b)\cos(\theta+\phi),\cr
//! B-C&=(a+b)\sin(\theta+\phi);\cr}
//! ~~~
//!
//! and it is easy to find `a-b`, `a+b`, `θ-φ`, and `θ+φ`
//! from these formulas.
//!
//! The code below uses `(txx,tyx,txy,tyy,tx,ty)` to stand for
//! `(A,B,C,D,u,v)`.
//!
//! ## §869
//!
//! The reader should review the data structure conventions for paths before
//! hoping to understand the next part of this code.
//!
//! ## §874
//!
//! At this point [`cur_cmd`] is either [`ampersand`], [`left_brace`], or [`path_join`].
//!
//! ## §879
//!
//! At this point [`right_type(q)`] is usually [`open`], but it may have been
//! set to some other value by a previous operation. We must maintain
//! the value of [`right_type(q)`] in cases such as
//! ‘`..{curl2}z{0,0}..`’.
//!
//! ## §880
//!
//! Since `left_tension` and [`left_y`] share the same position in knot nodes,
//! and since `left_given` is similarly equivalent to [`left_x`], we use
//! `x` and `y` to hold the given direction and tension information when
//! there are no explicit control points.
//!
//! ## §886
//!
//! If a person tries to define an entire path by saying ‘`(x,y)&cycle`’,
//! we silently change the specification to ‘`(x,y)..cycle`’, since a cycle
//! shouldn’t have length zero.
//!
//! [`ampersand`]: crate::symbols::commands::AMPERSAND
//! [`cur_cmd`]: field@crate::input::lexer::Scanner::cur_cmd
//! [`left_brace`]: crate::symbols::commands::LEFT_BRACE
//! [`left_x`]: crate::memory::Memory::left_x
//! [`left_y`]: crate::memory::Memory::left_y
//! [`open`]: crate::paths::OPEN
//! [`path_join`]: crate::symbols::commands::PATH_JOIN
//! [`right_type(q)`]: crate::memory::Memory::right_type

use crate::Mf;
use crate::config::MEM_MIN;
use crate::arith::Scaled;
use crate::errors::{ERROR_STOP_MODE, Exit};
use crate::memory::Pointer;
use crate::symbols::commands::*;
use crate::input::lexer::CurCmd;
use crate::paths::{CURL, ENDPOINT, EXPLICIT, GIVEN, KNOT_NODE_SIZE, OPEN, RightType};

/// # Parsing secondary and higher expressions
///
/// See [`parser::secondary`](crate::parser::secondary).
impl Mf {
    /// The following procedure calls a macro that has two parameters,
    /// `p` and [`cur_exp`].
    ///
    /// §863
    ///
    /// [`cur_exp`]: field@crate::parser::Parser::cur_exp
    pub fn binary_mac(
        &mut self,
        mut p: Pointer,
        mut c: Pointer,
        mut n: Pointer,
    ) -> Result<(), Exit> {
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        q = self.get_avail()?;
        r = self.get_avail()?;
        self.memory.set_link(q, r);
        self.memory.set_info(q, p);
        let t0 = self.stash_cur_exp()?;
        self.memory.set_info(r, t0);
        self.macro_call(c, q, n)?;
        Ok(())
    }

    /// A [`future_pen`] becomes a full-fledged pen here.
    ///
    /// §865
    ///
    /// [`future_pen`]: crate::symbols::commands::FUTURE_PEN
    pub fn materialize_pen(&mut self) -> Result<(), Exit> {
        let mut a_minus_b: Scaled = Scaled(0);
        let mut a_plus_b: Scaled = Scaled(0);
        let mut major_axis: Scaled = Scaled(0);
        let mut minor_axis: Scaled = Scaled(0);
        let mut theta: i32 = 0;
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        'l50: {
            q = Pointer(self.parser.cur_exp);
            if self.memory.left_type(q) == ENDPOINT {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.print_nl(261);
                self.print(806);
                self.errors.help_ptr = 2;
                self.errors.help_line[1] = 807;
                self.errors.help_line[0] = 575;
                self.put_get_error()?;
                self.parser.cur_exp = 3;
                break 'l50;
            } else if self.memory.left_type(q) == OPEN {
                self.transform.tx = self.memory.x_coord(q);
                self.transform.ty = self.memory.y_coord(q);
                self.transform.txx = self.memory.left_x(q) - self.transform.tx;
                self.transform.tyx = self.memory.left_y(q) - self.transform.ty;
                self.transform.txy = self.memory.right_x(q) - self.transform.tx;
                self.transform.tyy = self.memory.right_y(q) - self.transform.ty;
                a_minus_b = Scaled(
                    self
                        .arith
                        .pyth_add(
                            (self.transform.txx - self.transform.tyy).0,
                            (self.transform.tyx + self.transform.txy).0,
                        ),
                );
                a_plus_b = Scaled(
                    self
                        .arith
                        .pyth_add(
                            (self.transform.txx + self.transform.tyy).0,
                            (self.transform.tyx - self.transform.txy).0,
                        ),
                );
                major_axis = (a_minus_b + a_plus_b) / 2;
                minor_axis = (a_plus_b - a_minus_b).abs() / 2;
                if major_axis == minor_axis {
                    theta = 0;
                } else {
                    theta = (self
                        .n_arg(
                            (self.transform.txx - self.transform.tyy).0,
                            (self.transform.tyx + self.transform.txy).0,
                        )?
                        + self
                            .n_arg(
                                (self.transform.txx + self.transform.tyy).0,
                                (self.transform.tyx - self.transform.txy).0,
                            )?) / 2;
                };
                self.memory.free_node(q, KNOT_NODE_SIZE);
                q = self.make_ellipse(major_axis, minor_axis, theta)?;
                if self.transform.tx != 0 || self.transform.ty != 0 {
                    p = q;
                    loop {
                        self.memory
                            .set_x_coord(p, self.memory.x_coord(p) + self.transform.tx);
                        self.memory
                            .set_y_coord(p, self.memory.y_coord(p) + self.transform.ty);
                        p = self.memory.link(p);
                        if p == q {
                            break;
                        }
                    };
                }
            }
            self.parser.cur_exp = self.make_pen(q)?.0;
        };
        self.memory.toss_knot_list(q);
        self.parser.cur_type = PEN_TYPE;
        Ok(())
    }

    /// The `known_pair` subroutine sets [`cur_x`] and [`cur_y`] to the components
    /// of the current expression, assuming that the current expression is a
    /// pair of known numerics. Unknown components are zeroed, and the
    /// current expression is flushed.
    ///
    /// §872
    ///
    /// [`cur_x`]: field@crate::paths::octants::Octants::cur_x
    /// [`cur_y`]: field@crate::paths::octants::Octants::cur_y
    pub fn known_pair(&mut self) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        if self.parser.cur_type != PAIR_TYPE {
            self.disp_err(Pointer(MEM_MIN), 809)?;
            self.errors.help_ptr = 5;
            self.errors.help_line[4] = 810;
            self.errors.help_line[3] = 811;
            self.errors.help_line[2] = 812;
            self.errors.help_line[1] = 813;
            self.errors.help_line[0] = 814;
            self.put_get_flush_error(Scaled(0))?;
            self.octants.cur_x = Scaled(0);
            self.octants.cur_y = Scaled(0);
        } else {
            p = Pointer(self.memory.value(Pointer(self.parser.cur_exp)));
            if self.memory.type_(p) == KNOWN {
                self.octants.cur_x = Scaled(self.memory.value(p));
            } else {
                self.disp_err(p, 815)?;
                self.errors.help_ptr = 5;
                self.errors.help_line[4] = 816;
                self.errors.help_line[3] = 811;
                self.errors.help_line[2] = 812;
                self.errors.help_line[1] = 813;
                self.errors.help_line[0] = 814;
                self.put_get_error()?;
                self.recycle_value(p)?;
                self.octants.cur_x = Scaled(0);
            };
            if self.memory.type_(p + 2) == KNOWN {
                self.octants.cur_y = Scaled(self.memory.value(p + 2));
            } else {
                self.disp_err(p + 2, 817)?;
                self.errors.help_ptr = 5;
                self.errors.help_line[4] = 818;
                self.errors.help_line[3] = 811;
                self.errors.help_line[2] = 812;
                self.errors.help_line[1] = 813;
                self.errors.help_line[0] = 814;
                self.put_get_error()?;
                self.recycle_value(p + 2)?;
                self.octants.cur_y = Scaled(0);
            };
            self.flush_cur_exp(Scaled(0))?;
        };
        Ok(())
    }

    /// Convert a pair to a knot with two endpoints.
    ///
    /// A pair of numeric values is changed into a knot node for a one-point path
    /// when METAFONT discovers that the pair is part of a path.
    ///
    /// §871
    pub fn new_knot(&mut self) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        q = self.get_node(KNOT_NODE_SIZE)?;
        self.memory.set_left_type(q, ENDPOINT);
        self.memory.set_right_type(q, ENDPOINT);
        self.memory.set_link(q, q);
        self.known_pair()?;
        self.memory.set_x_coord(q, self.octants.cur_x);
        self.memory.set_y_coord(q, self.octants.cur_y);
        ret = q;
        Ok(ret)
    }

    /// The `scan_direction` subroutine looks at the directional information
    /// that is enclosed in braces, and also scans ahead to the following character.
    /// A type code is returned, either [`open`] (if the direction was `(0,0)`),
    /// or [`curl`] (if the direction was a curl of known value [`cur_exp`]), or
    /// [`given`] (if the direction is given by the `angle` value that now
    /// appears in [`cur_exp`]).
    ///
    /// There’s nothing difficult about this subroutine, but the program is rather
    /// lengthy because a variety of potential errors need to be nipped in the bud.
    ///
    /// §875
    ///
    /// [`cur_exp`]: field@crate::parser::Parser::cur_exp
    /// [`curl`]: crate::paths::CURL
    /// [`given`]: crate::paths::GIVEN
    /// [`open`]: crate::paths::OPEN
    pub fn scan_direction(&mut self) -> Result<RightType, Exit> {
        let mut ret: RightType = RightType(0);
        let mut t: RightType = RightType(0);
        let mut x: Scaled = Scaled(0);
        self.get_x_next()?;
        if self.scanner.cur_cmd == CURL_COMMAND {
            self.get_x_next()?;
            self.scan_expression()?;
            if self.parser.cur_type != KNOWN || self.parser.cur_exp < 0 {
                self.disp_err(Pointer(MEM_MIN), 821)?;
                self.errors.help_ptr = 1;
                self.errors.help_line[0] = 822;
                self.put_get_flush_error(Scaled(65536))?;
            }
            t = CURL;
        } else {
            self.scan_expression()?;
            if self.parser.cur_type > PAIR_TYPE {
                if self.parser.cur_type != KNOWN {
                    self.disp_err(Pointer(MEM_MIN), 815)?;
                    self.errors.help_ptr = 5;
                    self.errors.help_line[4] = 816;
                    self.errors.help_line[3] = 811;
                    self.errors.help_line[2] = 812;
                    self.errors.help_line[1] = 813;
                    self.errors.help_line[0] = 814;
                    self.put_get_flush_error(Scaled(0))?;
                }
                x = Scaled(self.parser.cur_exp);
                if self.scanner.cur_cmd != COMMA {
                    self.missing_err(44);
                    self.errors.help_ptr = 2;
                    self.errors.help_line[1] = 823;
                    self.errors.help_line[0] = 824;
                    self.back_error()?;
                }
                self.get_x_next()?;
                self.scan_expression()?;
                if self.parser.cur_type != KNOWN {
                    self.disp_err(Pointer(MEM_MIN), 817)?;
                    self.errors.help_ptr = 5;
                    self.errors.help_line[4] = 818;
                    self.errors.help_line[3] = 811;
                    self.errors.help_line[2] = 812;
                    self.errors.help_line[1] = 813;
                    self.errors.help_line[0] = 814;
                    self.put_get_flush_error(Scaled(0))?;
                }
                self.octants.cur_y = Scaled(self.parser.cur_exp);
                self.octants.cur_x = x;
            } else {
                self.known_pair()?;
            };
            if self.octants.cur_x == 0 && self.octants.cur_y == 0 {
                t = OPEN;
            } else {
                t = GIVEN;
                self.parser.cur_exp = self
                    .n_arg(self.octants.cur_x.0, self.octants.cur_y.0)?;
            };
        };
        if self.scanner.cur_cmd != RIGHT_BRACE {
            self.missing_err(125);
            self.errors.help_ptr = 3;
            self.errors.help_line[2] = 819;
            self.errors.help_line[1] = 820;
            self.errors.help_line[0] = 697;
            self.back_error()?;
        }
        self.get_x_next()?;
        ret = t;
        Ok(ret)
    }

    /// After the intricacies of [`scan_primary`],
    /// the `scan_secondary` routine is
    /// refreshingly simple. It’s not trivial, but the operations are relatively
    /// straightforward; the main difficulty is, again, that expressions and data
    /// structures might change drastically every time we call [`get_x_next`], so a
    /// cautious approach is mandatory. For example, a macro defined by
    /// `primarydef` might have disappeared by the time its second argument has
    /// been scanned; we solve this by increasing the reference count of its token
    /// list, so that the macro can be called even after it has been clobbered.
    ///
    /// §862
    ///
    /// [`get_x_next`]: crate::Mf::get_x_next
    /// [`scan_primary`]: crate::Mf::scan_primary
    pub fn scan_secondary(&mut self) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut c: Pointer = Pointer(0);
        let mut d: i32 = 0;
        let mut mac_name: Pointer = Pointer(0);
        'l20_loop: loop {
            if self.scanner.cur_cmd < MIN_PRIMARY_COMMAND
                || self.scanner.cur_cmd > MAX_PRIMARY_COMMAND
            {
                self.bad_exp(804)?;
            }
            self.scan_primary()?;
            'l22_loop: loop {
                if self.scanner.cur_cmd <= MAX_SECONDARY_COMMAND {
                    if self.scanner.cur_cmd >= MIN_SECONDARY_COMMAND {
                        p = self.stash_cur_exp()?;
                        c = Pointer(self.scanner.cur_mod);
                        d = self.scanner.cur_cmd.0;
                        if d == SECONDARY_PRIMARY_MACRO {
                            mac_name = self.scanner.cur_sym;
                            self.memory.set_info(c, self.memory.info(c) + 1);
                        }
                        self.get_x_next()?;
                        self.scan_primary()?;
                        if d != SECONDARY_PRIMARY_MACRO {
                            self.do_binary(p, c.0)?;
                        } else {
                            self.back_input()?;
                            self.binary_mac(p, c, mac_name)?;
                            self.memory.set_info(c, self.memory.info(c) - 1);
                            self.get_x_next()?;
                            continue 'l20_loop;
                        };
                        continue 'l22_loop;
                    }
                }
                break 'l22_loop;
            };
            break 'l20_loop;
        };
        Ok(())
    }

    /// The next procedure, `scan_tertiary`, is pretty much the same deal.
    ///
    /// §864
    pub fn scan_tertiary(&mut self) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut c: Pointer = Pointer(0);
        let mut d: i32 = 0;
        let mut mac_name: Pointer = Pointer(0);
        'l20_loop: loop {
            if self.scanner.cur_cmd < MIN_PRIMARY_COMMAND
                || self.scanner.cur_cmd > MAX_PRIMARY_COMMAND
            {
                self.bad_exp(805)?;
            }
            self.scan_secondary()?;
            if self.parser.cur_type == FUTURE_PEN {
                self.materialize_pen()?;
            }
            'l22_loop: loop {
                if self.scanner.cur_cmd <= MAX_TERTIARY_COMMAND {
                    if self.scanner.cur_cmd >= MIN_TERTIARY_COMMAND {
                        p = self.stash_cur_exp()?;
                        c = Pointer(self.scanner.cur_mod);
                        d = self.scanner.cur_cmd.0;
                        if d == TERTIARY_SECONDARY_MACRO {
                            mac_name = self.scanner.cur_sym;
                            self.memory.set_info(c, self.memory.info(c) + 1);
                        }
                        self.get_x_next()?;
                        self.scan_secondary()?;
                        if d != TERTIARY_SECONDARY_MACRO {
                            self.do_binary(p, c.0)?;
                        } else {
                            self.back_input()?;
                            self.binary_mac(p, c, mac_name)?;
                            self.memory.set_info(c, self.memory.info(c) - 1);
                            self.get_x_next()?;
                            continue 'l20_loop;
                        };
                        continue 'l22_loop;
                    }
                }
                break 'l22_loop;
            };
            break 'l20_loop;
        };
        Ok(())
    }

    /// Finally we reach the deepest level in our quartet of parsing routines.
    /// This one is much like the others; but it has an extra complication from
    /// paths, which materialize here.
    ///
    /// §868
    pub fn scan_expression(&mut self) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut pp: Pointer = Pointer(0);
        let mut qq: Pointer = Pointer(0);
        let mut c: Pointer = Pointer(0);
        let mut d: CurCmd = CurCmd(0);
        let mut my_var_flag: CurCmd = CurCmd(0);
        let mut mac_name: Pointer = Pointer(0);
        let mut cycle_hit: bool = false;
        let mut x: Scaled = Scaled(0);
        let mut y: Scaled = Scaled(0);
        let mut t: RightType = RightType(0);
        my_var_flag = self.parser.var_flag;
        'l20_loop: loop {
            if self.scanner.cur_cmd < MIN_PRIMARY_COMMAND
                || self.scanner.cur_cmd > MAX_PRIMARY_COMMAND
            {
                self.bad_exp(808)?;
            }
            self.scan_tertiary()?;
            'l22_loop: loop {
                if self.scanner.cur_cmd <= MAX_EXPRESSION_COMMAND {
                    if self.scanner.cur_cmd >= MIN_EXPRESSION_COMMAND {
                        if self.scanner.cur_cmd != EQUALS || my_var_flag != ASSIGNMENT {
                            p = self.stash_cur_exp()?;
                            c = Pointer(self.scanner.cur_mod);
                            d = self.scanner.cur_cmd;
                            if d == EXPRESSION_TERTIARY_MACRO {
                                mac_name = self.scanner.cur_sym;
                                self.memory.set_info(c, self.memory.info(c) + 1);
                            }
                            if d < AMPERSAND
                                || d == AMPERSAND
                                    && (self.memory.type_(p) == PAIR_TYPE
                                        || self.memory.type_(p) == PATH_TYPE)
                            {
                                'l26: {
                                    cycle_hit = false;
                                    self.parser.unstash_cur_exp(p, &mut self.memory);
                                    if self.parser.cur_type == PAIR_TYPE {
                                        p = self.new_knot()?;
                                    } else if self.parser.cur_type == PATH_TYPE {
                                        p = Pointer(self.parser.cur_exp);
                                    } else {
                                        return Ok(());
                                    };
                                    q = p;
                                    while self.memory.link(q) != p {
                                        q = self.memory.link(q);
                                    }
                                    if self.memory.left_type(p) != ENDPOINT {
                                        r = self.copy_knot(p)?;
                                        self.memory.set_link(q, r);
                                        q = r;
                                    }
                                    self.memory.set_left_type(p, OPEN);
                                    self.memory.set_right_type(q, OPEN);
                                    'l25_loop: loop {
                                        if self.scanner.cur_cmd == LEFT_BRACE {
                                            t = self.scan_direction()?;
                                            if t != OPEN {
                                                self.memory.set_right_type(q, t);
                                                self.memory.set_right_x(q, Scaled(self.parser.cur_exp));
                                                if self.memory.left_type(q) == OPEN {
                                                    self.memory.set_left_type(q, t);
                                                    self.memory.set_left_x(q, Scaled(self.parser.cur_exp));
                                                }
                                            }
                                        }
                                        d = self.scanner.cur_cmd;
                                        if d == PATH_JOIN {
                                            'l30: {
                                                self.get_x_next()?;
                                                if self.scanner.cur_cmd == TENSION {
                                                    self.get_x_next()?;
                                                    y = Scaled(self.scanner.cur_cmd.0);
                                                    if self.scanner.cur_cmd == AT_LEAST {
                                                        self.get_x_next()?;
                                                    }
                                                    self.scan_primary()?;
                                                    if self.parser.cur_type != KNOWN
                                                        || self.parser.cur_exp < 49152
                                                    {
                                                        self.disp_err(Pointer(MEM_MIN), 826)?;
                                                        self.errors.help_ptr = 1;
                                                        self.errors.help_line[0] = 827;
                                                        self.put_get_flush_error(Scaled(65536))?;
                                                    }
                                                    if y == AT_LEAST {
                                                        self.parser.cur_exp = -self.parser.cur_exp;
                                                    }
                                                    self.memory.set_right_y(q, Scaled(self.parser.cur_exp));
                                                    if self.scanner.cur_cmd == AND_COMMAND {
                                                        self.get_x_next()?;
                                                        y = Scaled(self.scanner.cur_cmd.0);
                                                        if self.scanner.cur_cmd == AT_LEAST {
                                                            self.get_x_next()?;
                                                        }
                                                        self.scan_primary()?;
                                                        if self.parser.cur_type != KNOWN
                                                            || self.parser.cur_exp < 49152
                                                        {
                                                            self.disp_err(Pointer(MEM_MIN), 826)?;
                                                            self.errors.help_ptr = 1;
                                                            self.errors.help_line[0] = 827;
                                                            self.put_get_flush_error(Scaled(65536))?;
                                                        }
                                                        if y == AT_LEAST {
                                                            self.parser.cur_exp = -self.parser.cur_exp;
                                                        }
                                                    }
                                                    y = Scaled(self.parser.cur_exp);
                                                } else if self.scanner.cur_cmd == CONTROLS {
                                                    self.memory.set_right_type(q, EXPLICIT);
                                                    t = EXPLICIT;
                                                    self.get_x_next()?;
                                                    self.scan_primary()?;
                                                    self.known_pair()?;
                                                    self.memory.set_right_x(q, self.octants.cur_x);
                                                    self.memory.set_right_y(q, self.octants.cur_y);
                                                    if self.scanner.cur_cmd != AND_COMMAND {
                                                        x = self.memory.right_x(q);
                                                        y = self.memory.right_y(q);
                                                    } else {
                                                        self.get_x_next()?;
                                                        self.scan_primary()?;
                                                        self.known_pair()?;
                                                        x = self.octants.cur_x;
                                                        y = self.octants.cur_y;
                                                    };
                                                } else {
                                                    self.memory.set_right_y(q, Scaled(65536));
                                                    y = Scaled(65536);
                                                    self.back_input()?;
                                                    break 'l30;
                                                };
                                                if self.scanner.cur_cmd != PATH_JOIN {
                                                    self.missing_err(409);
                                                    self.errors.help_ptr = 1;
                                                    self.errors.help_line[0] = 825;
                                                    self.back_error()?;
                                                }
                                            };
                                        } else if d != AMPERSAND {
                                            break 'l26;
                                        }
                                        self.get_x_next()?;
                                        if self.scanner.cur_cmd == LEFT_BRACE {
                                            t = self.scan_direction()?;
                                            if self.memory.right_type(q) != EXPLICIT {
                                                x = Scaled(self.parser.cur_exp);
                                            } else {
                                                t = EXPLICIT;
                                            };
                                        } else if self.memory.right_type(q) != EXPLICIT {
                                            t = OPEN;
                                            x = Scaled(0);
                                        }
                                        if self.scanner.cur_cmd == CYCLE {
                                            cycle_hit = true;
                                            self.get_x_next()?;
                                            pp = p;
                                            qq = p;
                                            if d == AMPERSAND {
                                                if p == q {
                                                    d = PATH_JOIN;
                                                    self.memory.set_right_y(q, Scaled(65536));
                                                    y = Scaled(65536);
                                                }
                                            }
                                        } else {
                                            self.scan_tertiary()?;
                                            if self.parser.cur_type != PATH_TYPE {
                                                pp = self.new_knot()?;
                                            } else {
                                                pp = Pointer(self.parser.cur_exp);
                                            };
                                            qq = pp;
                                            while self.memory.link(qq) != pp {
                                                qq = self.memory.link(qq);
                                            }
                                            if self.memory.left_type(pp) != ENDPOINT {
                                                r = self.copy_knot(pp)?;
                                                self.memory.set_link(qq, r);
                                                qq = r;
                                            }
                                            self.memory.set_left_type(pp, OPEN);
                                            self.memory.set_right_type(qq, OPEN);
                                        };
                                        if d == AMPERSAND {
                                            if self.memory.x_coord(q) != self.memory.x_coord(pp)
                                                || self.memory.y_coord(q) != self.memory.y_coord(pp)
                                            {
                                                if self.errors.interaction == ERROR_STOP_MODE {}
                                                self.print_nl(261);
                                                self.print(828);
                                                self.errors.help_ptr = 3;
                                                self.errors.help_line[2] = 829;
                                                self.errors.help_line[1] = 830;
                                                self.errors.help_line[0] = 831;
                                                self.put_get_error()?;
                                                d = PATH_JOIN;
                                                self.memory.set_right_y(q, Scaled(65536));
                                                y = Scaled(65536);
                                            }
                                        }
                                        if self.memory.right_type(pp) == OPEN {
                                            if t == CURL || t == GIVEN {
                                                self.memory.set_right_type(pp, t);
                                                self.memory.set_right_x(pp, x);
                                            }
                                        }
                                        if d == AMPERSAND {
                                            if self.memory.left_type(q) == OPEN {
                                                if self.memory.right_type(q) == OPEN {
                                                    self.memory.set_left_type(q, CURL);
                                                    self.memory.set_left_x(q, Scaled(65536));
                                                }
                                            }
                                            if self.memory.right_type(pp) == OPEN {
                                                if t == OPEN {
                                                    self.memory.set_right_type(pp, CURL);
                                                    self.memory.set_right_x(pp, Scaled(65536));
                                                }
                                            }
                                            self.memory.set_right_type(q, self.memory.right_type(pp));
                                            self.memory.set_link(q, self.memory.link(pp));
                                            self.memory.set_right_x(q, self.memory.right_x(pp));
                                            self.memory.set_right_y(q, self.memory.right_y(pp));
                                            self.memory.free_node(pp, KNOT_NODE_SIZE);
                                            if qq == pp {
                                                qq = q;
                                            }
                                        } else {
                                            if self.memory.right_type(q) == OPEN {
                                                if self.memory.left_type(q) == CURL
                                                    || self.memory.left_type(q) == GIVEN
                                                {
                                                    self.memory.set_right_type(q, self.memory.left_type(q));
                                                    self.memory.set_right_x(q, self.memory.left_x(q));
                                                }
                                            }
                                            self.memory.set_link(q, pp);
                                            self.memory.set_left_y(pp, y);
                                            if t != OPEN {
                                                self.memory.set_left_x(pp, x);
                                                self.memory.set_left_type(pp, t);
                                            }
                                        };
                                        q = qq;
                                        if self.scanner.cur_cmd >= MIN_EXPRESSION_COMMAND {
                                            if self.scanner.cur_cmd <= AMPERSAND {
                                                if !cycle_hit {
                                                    continue 'l25_loop;
                                                }
                                            }
                                        }
                                        break 'l25_loop;
                                    };
                                };
                                if cycle_hit {
                                    if d == AMPERSAND {
                                        p = q;
                                    }
                                } else {
                                    self.memory.set_left_type(p, ENDPOINT);
                                    if self.memory.right_type(p) == OPEN {
                                        self.memory.set_right_type(p, CURL);
                                        self.memory.set_right_x(p, Scaled(65536));
                                    }
                                    self.memory.set_right_type(q, ENDPOINT);
                                    if self.memory.left_type(q) == OPEN {
                                        self.memory.set_left_type(q, CURL);
                                        self.memory.set_left_x(q, Scaled(65536));
                                    }
                                    self.memory.set_link(q, p);
                                };
                                self.make_choices(p)?;
                                self.parser.cur_type = PATH_TYPE;
                                self.parser.cur_exp = p.0;
                            } else {
                                self.get_x_next()?;
                                self.scan_tertiary()?;
                                if d != EXPRESSION_TERTIARY_MACRO {
                                    self.do_binary(p, c.0)?;
                                } else {
                                    self.back_input()?;
                                    self.binary_mac(p, c, mac_name)?;
                                    self.memory.set_info(c, self.memory.info(c) - 1);
                                    self.get_x_next()?;
                                    continue 'l20_loop;
                                };
                            };
                            continue 'l22_loop;
                        }
                    }
                }
                break 'l22_loop;
            };
            break 'l20_loop;
        };
        Ok(())
    }

    /// Finally, we sometimes need to scan an expression whose value is
    /// supposed to be either [`true_code`] or [`false_code`].
    ///
    /// §892
    ///
    /// [`false_code`]: crate::symbols::commands::FALSE_CODE
    /// [`true_code`]: crate::symbols::commands::TRUE_CODE
    pub fn get_boolean(&mut self) -> Result<(), Exit> {
        self.get_x_next()?;
        self.scan_expression()?;
        if self.parser.cur_type != BOOLEAN_TYPE {
            self.disp_err(Pointer(MEM_MIN), 832)?;
            self.errors.help_ptr = 2;
            self.errors.help_line[1] = 833;
            self.errors.help_line[0] = 834;
            self.put_get_flush_error(Scaled(FALSE_CODE))?;
            self.parser.cur_type = BOOLEAN_TYPE;
        }
        Ok(())
    }
}
