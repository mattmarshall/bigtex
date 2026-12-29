//! Part 41: Parsing secondary and higher expressions
//!
//! # §866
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
//! # §869
//!
//! The reader should review the data structure conventions for paths before
//! hoping to understand the next part of this code.
//!
//! # §874
//!
//! At this point `cur_cmd` is either `ampersand`, `left_brace`, or `path_join`.
//!
//! # §879
//!
//! At this point `right_type(q)` is usually `open`, but it may have been
//! set to some other value by a previous operation. We must maintain
//! the value of `right_type(q)` in cases such as
//! ‘`..{curl2}z{0,0}..`’.
//!
//! # §880
//!
//! Since `left_tension` and `left_y` share the same position in knot nodes,
//! and since `left_given` is similarly equivalent to `left_x`, we use
//! `x` and `y` to hold the given direction and tension information when
//! there are no explicit control points.
//!
//! # §886
//!
//! If a person tries to define an entire path by saying ‘`(x,y)&cycle`’,
//! we silently change the specification to ‘`(x,y)..cycle`’, since a cycle
//! shouldn’t have length zero.
use super::*;
impl Mf {
    /// The following procedure calls a macro that has two parameters,
    /// `p` and `cur_exp`.
    ///
    /// §863
    pub fn binary_mac(&mut self, mut p: i32, mut c: i32, mut n: i32) {
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        q = self.get_avail();
        r = self.get_avail();
        self.set_link(q, r);
        self.set_info(q, p);
        let t0 = self.stash_cur_exp();
        self.set_info(r, t0);
        self.macro_call(c, q, n);
    }
    /// A `future_pen` becomes a full-fledged pen here.
    ///
    /// §865
    pub fn materialize_pen(&mut self) {
        let mut a_minus_b: i32 = 0;
        let mut a_plus_b: i32 = 0;
        let mut major_axis: i32 = 0;
        let mut minor_axis: i32 = 0;
        let mut theta: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        'l50: {
            q = self.cur_exp;
            if self.left_type(q) == ENDPOINT {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(261);
                self.print(806);
                self.help_ptr = 2;
                self.help_line[1] = 807;
                self.help_line[0] = 575;
                self.put_get_error();
                self.cur_exp = 3;
                break 'l50;
            } else if self.left_type(q) == OPEN {
                self.tx = self.x_coord(q);
                self.ty = self.y_coord(q);
                self.txx = self.left_x(q) - self.tx;
                self.tyx = self.left_y(q) - self.ty;
                self.txy = self.right_x(q) - self.tx;
                self.tyy = self.right_y(q) - self.ty;
                a_minus_b = self.pyth_add(self.txx - self.tyy, self.tyx + self.txy);
                a_plus_b = self.pyth_add(self.txx + self.tyy, self.tyx - self.txy);
                major_axis = (a_minus_b + a_plus_b) / 2;
                minor_axis = (a_plus_b - a_minus_b).abs() / 2;
                if major_axis == minor_axis {
                    theta = 0;
                } else {
                    theta = (self.n_arg(self.txx - self.tyy, self.tyx + self.txy)
                        + self.n_arg(self.txx + self.tyy, self.tyx - self.txy)) / 2;
                };
                self.free_node(q, KNOT_NODE_SIZE);
                q = self.make_ellipse(major_axis, minor_axis, theta);
                if self.tx != 0 || self.ty != 0 {
                    p = q;
                    loop {
                        self.set_x_coord(p, self.x_coord(p) + self.tx);
                        self.set_y_coord(p, self.y_coord(p) + self.ty);
                        p = self.link(p);
                        if p == q {
                            break;
                        }
                    };
                }
            }
            self.cur_exp = self.make_pen(q);
        };
        self.toss_knot_list(q);
        self.cur_type = PEN_TYPE;
    }
    /// The `known_pair` subroutine sets `cur_x` and `cur_y` to the components
    /// of the current expression, assuming that the current expression is a
    /// pair of known numerics. Unknown components are zeroed, and the
    /// current expression is flushed.
    ///
    /// §872
    pub fn known_pair(&mut self) {
        let mut p: i32 = 0;
        if self.cur_type != PAIR_TYPE {
            self.disp_err(MEM_MIN, 809);
            self.help_ptr = 5;
            self.help_line[4] = 810;
            self.help_line[3] = 811;
            self.help_line[2] = 812;
            self.help_line[1] = 813;
            self.help_line[0] = 814;
            self.put_get_flush_error(0);
            self.cur_x = 0;
            self.cur_y = 0;
        } else {
            p = self.value(self.cur_exp);
            if self.type_(p) == KNOWN {
                self.cur_x = self.value(p);
            } else {
                self.disp_err(p, 815);
                self.help_ptr = 5;
                self.help_line[4] = 816;
                self.help_line[3] = 811;
                self.help_line[2] = 812;
                self.help_line[1] = 813;
                self.help_line[0] = 814;
                self.put_get_error();
                self.recycle_value(p);
                self.cur_x = 0;
            };
            if self.type_(p + 2) == KNOWN {
                self.cur_y = self.value(p + 2);
            } else {
                self.disp_err(p + 2, 817);
                self.help_ptr = 5;
                self.help_line[4] = 818;
                self.help_line[3] = 811;
                self.help_line[2] = 812;
                self.help_line[1] = 813;
                self.help_line[0] = 814;
                self.put_get_error();
                self.recycle_value(p + 2);
                self.cur_y = 0;
            };
            self.flush_cur_exp(0);
        };
    }
    /// Convert a pair to a knot with two endpoints.
    ///
    /// A pair of numeric values is changed into a knot node for a one-point path
    /// when METAFONT discovers that the pair is part of a path.
    ///
    /// §871
    pub fn new_knot(&mut self) -> i32 {
        let mut ret: i32 = 0;
        let mut q: i32 = 0;
        q = self.get_node(KNOT_NODE_SIZE);
        self.set_left_type(q, ENDPOINT);
        self.set_right_type(q, ENDPOINT);
        self.set_link(q, q);
        self.known_pair();
        self.set_x_coord(q, self.cur_x);
        self.set_y_coord(q, self.cur_y);
        ret = q;
        ret
    }
    /// The `scan_direction` subroutine looks at the directional information
    /// that is enclosed in braces, and also scans ahead to the following character.
    /// A type code is returned, either `open` (if the direction was `(0,0)`),
    /// or `curl` (if the direction was a curl of known value `cur_exp`), or
    /// `given` (if the direction is given by the `angle` value that now
    /// appears in `cur_exp`).
    ///
    /// There’s nothing difficult about this subroutine, but the program is rather
    /// lengthy because a variety of potential errors need to be nipped in the bud.
    ///
    /// §875
    pub fn scan_direction(&mut self) -> i32 {
        let mut ret: i32 = 0;
        let mut t: i32 = 0;
        let mut x: i32 = 0;
        self.get_x_next();
        if self.cur_cmd == CURL_COMMAND {
            self.get_x_next();
            self.scan_expression();
            if self.cur_type != KNOWN || self.cur_exp < 0 {
                self.disp_err(MEM_MIN, 821);
                self.help_ptr = 1;
                self.help_line[0] = 822;
                self.put_get_flush_error(65536);
            }
            t = CURL;
        } else {
            self.scan_expression();
            if self.cur_type > PAIR_TYPE {
                if self.cur_type != KNOWN {
                    self.disp_err(MEM_MIN, 815);
                    self.help_ptr = 5;
                    self.help_line[4] = 816;
                    self.help_line[3] = 811;
                    self.help_line[2] = 812;
                    self.help_line[1] = 813;
                    self.help_line[0] = 814;
                    self.put_get_flush_error(0);
                }
                x = self.cur_exp;
                if self.cur_cmd != COMMA {
                    self.missing_err(44);
                    self.help_ptr = 2;
                    self.help_line[1] = 823;
                    self.help_line[0] = 824;
                    self.back_error();
                }
                self.get_x_next();
                self.scan_expression();
                if self.cur_type != KNOWN {
                    self.disp_err(MEM_MIN, 817);
                    self.help_ptr = 5;
                    self.help_line[4] = 818;
                    self.help_line[3] = 811;
                    self.help_line[2] = 812;
                    self.help_line[1] = 813;
                    self.help_line[0] = 814;
                    self.put_get_flush_error(0);
                }
                self.cur_y = self.cur_exp;
                self.cur_x = x;
            } else {
                self.known_pair();
            };
            if self.cur_x == 0 && self.cur_y == 0 {
                t = OPEN;
            } else {
                t = GIVEN;
                self.cur_exp = self.n_arg(self.cur_x, self.cur_y);
            };
        };
        if self.cur_cmd != RIGHT_BRACE {
            self.missing_err(125);
            self.help_ptr = 3;
            self.help_line[2] = 819;
            self.help_line[1] = 820;
            self.help_line[0] = 697;
            self.back_error();
        }
        self.get_x_next();
        ret = t;
        ret
    }
    /// After the intricacies of `scan_primary`,
    /// the `scan_secondary` routine is
    /// refreshingly simple. It’s not trivial, but the operations are relatively
    /// straightforward; the main difficulty is, again, that expressions and data
    /// structures might change drastically every time we call `get_x_next`, so a
    /// cautious approach is mandatory. For example, a macro defined by
    /// `primarydef` might have disappeared by the time its second argument has
    /// been scanned; we solve this by increasing the reference count of its token
    /// list, so that the macro can be called even after it has been clobbered.
    ///
    /// §862
    pub fn scan_secondary(&mut self) {
        let mut p: i32 = 0;
        let mut c: i32 = 0;
        let mut d: i32 = 0;
        let mut mac_name: i32 = 0;
        'l20_loop: loop {
            if self.cur_cmd < MIN_PRIMARY_COMMAND
                || self.cur_cmd > MAX_PRIMARY_COMMAND
            {
                self.bad_exp(804);
            }
            self.scan_primary();
            'l22_loop: loop {
                if self.cur_cmd <= MAX_SECONDARY_COMMAND {
                    if self.cur_cmd >= MIN_SECONDARY_COMMAND {
                        p = self.stash_cur_exp();
                        c = self.cur_mod;
                        d = self.cur_cmd;
                        if d == SECONDARY_PRIMARY_MACRO {
                            mac_name = self.cur_sym;
                            self.set_info(c, self.info(c) + 1);
                        }
                        self.get_x_next();
                        self.scan_primary();
                        if d != SECONDARY_PRIMARY_MACRO {
                            self.do_binary(p, c);
                        } else {
                            self.back_input();
                            self.binary_mac(p, c, mac_name);
                            self.set_info(c, self.info(c) - 1);
                            self.get_x_next();
                            continue 'l20_loop;
                        };
                        continue 'l22_loop;
                    }
                }
                break 'l22_loop;
            };
            break 'l20_loop;
        };
    }
    /// The next procedure, `scan_tertiary`, is pretty much the same deal.
    ///
    /// §864
    pub fn scan_tertiary(&mut self) {
        let mut p: i32 = 0;
        let mut c: i32 = 0;
        let mut d: i32 = 0;
        let mut mac_name: i32 = 0;
        'l20_loop: loop {
            if self.cur_cmd < MIN_PRIMARY_COMMAND
                || self.cur_cmd > MAX_PRIMARY_COMMAND
            {
                self.bad_exp(805);
            }
            self.scan_secondary();
            if self.cur_type == FUTURE_PEN {
                self.materialize_pen();
            }
            'l22_loop: loop {
                if self.cur_cmd <= MAX_TERTIARY_COMMAND {
                    if self.cur_cmd >= MIN_TERTIARY_COMMAND {
                        p = self.stash_cur_exp();
                        c = self.cur_mod;
                        d = self.cur_cmd;
                        if d == TERTIARY_SECONDARY_MACRO {
                            mac_name = self.cur_sym;
                            self.set_info(c, self.info(c) + 1);
                        }
                        self.get_x_next();
                        self.scan_secondary();
                        if d != TERTIARY_SECONDARY_MACRO {
                            self.do_binary(p, c);
                        } else {
                            self.back_input();
                            self.binary_mac(p, c, mac_name);
                            self.set_info(c, self.info(c) - 1);
                            self.get_x_next();
                            continue 'l20_loop;
                        };
                        continue 'l22_loop;
                    }
                }
                break 'l22_loop;
            };
            break 'l20_loop;
        };
    }
    /// Finally we reach the deepest level in our quartet of parsing routines.
    /// This one is much like the others; but it has an extra complication from
    /// paths, which materialize here.
    ///
    /// §868
    pub fn scan_expression(&mut self) {
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        let mut pp: i32 = 0;
        let mut qq: i32 = 0;
        let mut c: i32 = 0;
        let mut d: i32 = 0;
        let mut my_var_flag: i32 = 0;
        let mut mac_name: i32 = 0;
        let mut cycle_hit: bool = false;
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let mut t: i32 = 0;
        my_var_flag = self.var_flag;
        'l20_loop: loop {
            if self.cur_cmd < MIN_PRIMARY_COMMAND
                || self.cur_cmd > MAX_PRIMARY_COMMAND
            {
                self.bad_exp(808);
            }
            self.scan_tertiary();
            'l22_loop: loop {
                if self.cur_cmd <= MAX_EXPRESSION_COMMAND {
                    if self.cur_cmd >= MIN_EXPRESSION_COMMAND {
                        if self.cur_cmd != EQUALS || my_var_flag != ASSIGNMENT {
                            p = self.stash_cur_exp();
                            c = self.cur_mod;
                            d = self.cur_cmd;
                            if d == EXPRESSION_TERTIARY_MACRO {
                                mac_name = self.cur_sym;
                                self.set_info(c, self.info(c) + 1);
                            }
                            if d < AMPERSAND
                                || d == AMPERSAND
                                    && (self.type_(p) == PAIR_TYPE
                                        || self.type_(p) == PATH_TYPE)
                            {
                                'l26: {
                                    cycle_hit = false;
                                    self.unstash_cur_exp(p);
                                    if self.cur_type == PAIR_TYPE {
                                        p = self.new_knot();
                                    } else if self.cur_type == PATH_TYPE {
                                        p = self.cur_exp;
                                    } else {
                                        return;
                                    };
                                    q = p;
                                    while self.link(q) != p {
                                        q = self.link(q);
                                    }
                                    if self.left_type(p) != ENDPOINT {
                                        r = self.copy_knot(p);
                                        self.set_link(q, r);
                                        q = r;
                                    }
                                    self.set_left_type(p, OPEN);
                                    self.set_right_type(q, OPEN);
                                    'l25_loop: loop {
                                        if self.cur_cmd == LEFT_BRACE {
                                            t = self.scan_direction();
                                            if t != OPEN {
                                                self.set_right_type(q, t);
                                                self.set_right_x(q, self.cur_exp);
                                                if self.left_type(q) == OPEN {
                                                    self.set_left_type(q, t);
                                                    self.set_left_x(q, self.cur_exp);
                                                }
                                            }
                                        }
                                        d = self.cur_cmd;
                                        if d == PATH_JOIN {
                                            'l30: {
                                                self.get_x_next();
                                                if self.cur_cmd == TENSION {
                                                    self.get_x_next();
                                                    y = self.cur_cmd;
                                                    if self.cur_cmd == AT_LEAST {
                                                        self.get_x_next();
                                                    }
                                                    self.scan_primary();
                                                    if self.cur_type != KNOWN || self.cur_exp < 49152 {
                                                        self.disp_err(MEM_MIN, 826);
                                                        self.help_ptr = 1;
                                                        self.help_line[0] = 827;
                                                        self.put_get_flush_error(65536);
                                                    }
                                                    if y == AT_LEAST {
                                                        self.cur_exp = -self.cur_exp;
                                                    }
                                                    self.set_right_y(q, self.cur_exp);
                                                    if self.cur_cmd == AND_COMMAND {
                                                        self.get_x_next();
                                                        y = self.cur_cmd;
                                                        if self.cur_cmd == AT_LEAST {
                                                            self.get_x_next();
                                                        }
                                                        self.scan_primary();
                                                        if self.cur_type != KNOWN || self.cur_exp < 49152 {
                                                            self.disp_err(MEM_MIN, 826);
                                                            self.help_ptr = 1;
                                                            self.help_line[0] = 827;
                                                            self.put_get_flush_error(65536);
                                                        }
                                                        if y == AT_LEAST {
                                                            self.cur_exp = -self.cur_exp;
                                                        }
                                                    }
                                                    y = self.cur_exp;
                                                } else if self.cur_cmd == CONTROLS {
                                                    self.set_right_type(q, EXPLICIT);
                                                    t = EXPLICIT;
                                                    self.get_x_next();
                                                    self.scan_primary();
                                                    self.known_pair();
                                                    self.set_right_x(q, self.cur_x);
                                                    self.set_right_y(q, self.cur_y);
                                                    if self.cur_cmd != AND_COMMAND {
                                                        x = self.right_x(q);
                                                        y = self.right_y(q);
                                                    } else {
                                                        self.get_x_next();
                                                        self.scan_primary();
                                                        self.known_pair();
                                                        x = self.cur_x;
                                                        y = self.cur_y;
                                                    };
                                                } else {
                                                    self.set_right_y(q, 65536);
                                                    y = 65536;
                                                    self.back_input();
                                                    break 'l30;
                                                };
                                                if self.cur_cmd != PATH_JOIN {
                                                    self.missing_err(409);
                                                    self.help_ptr = 1;
                                                    self.help_line[0] = 825;
                                                    self.back_error();
                                                }
                                            };
                                        } else if d != AMPERSAND {
                                            break 'l26;
                                        }
                                        self.get_x_next();
                                        if self.cur_cmd == LEFT_BRACE {
                                            t = self.scan_direction();
                                            if self.right_type(q) != EXPLICIT {
                                                x = self.cur_exp;
                                            } else {
                                                t = EXPLICIT;
                                            };
                                        } else if self.right_type(q) != EXPLICIT {
                                            t = OPEN;
                                            x = 0;
                                        }
                                        if self.cur_cmd == CYCLE {
                                            cycle_hit = true;
                                            self.get_x_next();
                                            pp = p;
                                            qq = p;
                                            if d == AMPERSAND {
                                                if p == q {
                                                    d = PATH_JOIN;
                                                    self.set_right_y(q, 65536);
                                                    y = 65536;
                                                }
                                            }
                                        } else {
                                            self.scan_tertiary();
                                            if self.cur_type != PATH_TYPE {
                                                pp = self.new_knot();
                                            } else {
                                                pp = self.cur_exp;
                                            };
                                            qq = pp;
                                            while self.link(qq) != pp {
                                                qq = self.link(qq);
                                            }
                                            if self.left_type(pp) != ENDPOINT {
                                                r = self.copy_knot(pp);
                                                self.set_link(qq, r);
                                                qq = r;
                                            }
                                            self.set_left_type(pp, OPEN);
                                            self.set_right_type(qq, OPEN);
                                        };
                                        if d == AMPERSAND {
                                            if self.x_coord(q) != self.x_coord(pp)
                                                || self.y_coord(q) != self.y_coord(pp)
                                            {
                                                if self.interaction == ERROR_STOP_MODE {}
                                                self.print_nl(261);
                                                self.print(828);
                                                self.help_ptr = 3;
                                                self.help_line[2] = 829;
                                                self.help_line[1] = 830;
                                                self.help_line[0] = 831;
                                                self.put_get_error();
                                                d = PATH_JOIN;
                                                self.set_right_y(q, 65536);
                                                y = 65536;
                                            }
                                        }
                                        if self.right_type(pp) == OPEN {
                                            if t == CURL || t == GIVEN {
                                                self.set_right_type(pp, t);
                                                self.set_right_x(pp, x);
                                            }
                                        }
                                        if d == AMPERSAND {
                                            if self.left_type(q) == OPEN {
                                                if self.right_type(q) == OPEN {
                                                    self.set_left_type(q, CURL);
                                                    self.set_left_x(q, 65536);
                                                }
                                            }
                                            if self.right_type(pp) == OPEN {
                                                if t == OPEN {
                                                    self.set_right_type(pp, CURL);
                                                    self.set_right_x(pp, 65536);
                                                }
                                            }
                                            self.set_right_type(q, self.right_type(pp));
                                            self.set_link(q, self.link(pp));
                                            self.set_right_x(q, self.right_x(pp));
                                            self.set_right_y(q, self.right_y(pp));
                                            self.free_node(pp, KNOT_NODE_SIZE);
                                            if qq == pp {
                                                qq = q;
                                            }
                                        } else {
                                            if self.right_type(q) == OPEN {
                                                if self.left_type(q) == CURL || self.left_type(q) == GIVEN {
                                                    self.set_right_type(q, self.left_type(q));
                                                    self.set_right_x(q, self.left_x(q));
                                                }
                                            }
                                            self.set_link(q, pp);
                                            self.set_left_y(pp, y);
                                            if t != OPEN {
                                                self.set_left_x(pp, x);
                                                self.set_left_type(pp, t);
                                            }
                                        };
                                        q = qq;
                                        if self.cur_cmd >= MIN_EXPRESSION_COMMAND {
                                            if self.cur_cmd <= AMPERSAND {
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
                                    self.set_left_type(p, ENDPOINT);
                                    if self.right_type(p) == OPEN {
                                        self.set_right_type(p, CURL);
                                        self.set_right_x(p, 65536);
                                    }
                                    self.set_right_type(q, ENDPOINT);
                                    if self.left_type(q) == OPEN {
                                        self.set_left_type(q, CURL);
                                        self.set_left_x(q, 65536);
                                    }
                                    self.set_link(q, p);
                                };
                                self.make_choices(p);
                                self.cur_type = PATH_TYPE;
                                self.cur_exp = p;
                            } else {
                                self.get_x_next();
                                self.scan_tertiary();
                                if d != EXPRESSION_TERTIARY_MACRO {
                                    self.do_binary(p, c);
                                } else {
                                    self.back_input();
                                    self.binary_mac(p, c, mac_name);
                                    self.set_info(c, self.info(c) - 1);
                                    self.get_x_next();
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
    }
    /// Finally, we sometimes need to scan an expression whose value is
    /// supposed to be either `true_code` or `false_code`.
    ///
    /// §892
    pub fn get_boolean(&mut self) {
        self.get_x_next();
        self.scan_expression();
        if self.cur_type != BOOLEAN_TYPE {
            self.disp_err(MEM_MIN, 832);
            self.help_ptr = 2;
            self.help_line[1] = 833;
            self.help_line[0] = 834;
            self.put_get_flush_error(FALSE_CODE);
            self.cur_type = BOOLEAN_TYPE;
        }
    }
}
