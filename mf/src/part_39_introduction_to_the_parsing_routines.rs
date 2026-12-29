//! Part 39: Introduction to the parsing routines
//!
//! # §796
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
//! already represented in `cur_cmd`, `cur_mod`, and `cur_sym`. After execution,
//! the value of the primary or secondary or tertiary or expression that was
//! found will appear in the global variables `cur_type` and `cur_exp`. The
//! token following the expression will be represented in `cur_cmd`, `cur_mod`,
//! and `cur_sym`.
//!
//! Technically speaking, the parsing algorithms are “LL(1),” more or less;
//! backup mechanisms have been added in order to provide reasonable error
//! recovery.
//!
//! # §798
//!
//! Many different kinds of expressions are possible, so it is wise to have
//! precise descriptions of what `cur_type` and `cur_exp` mean in all cases:
//!
//! - `cur_type=vacuous` means that this expression didn’t turn out to have a
//! value at all, because it arose from a `begingroup``…``endgroup`
//! construction in which there was no expression before the `endgroup`.
//! In this case `cur_exp` has some irrelevant value.
//!
//! - `cur_type=boolean_type` means that `cur_exp` is either `true_code`
//! or `false_code`.
//!
//! - `cur_type=unknown_boolean` means that `cur_exp` points to a capsule
//! node that is in
//! a ring of equivalent booleans whose value has not yet been defined.
//!
//! - `cur_type=string_type` means that `cur_exp` is a string number (i.e., an
//! integer in the range `0<=cur_exp<str_ptr`). That string’s reference count
//! includes this particular reference.
//!
//! - `cur_type=unknown_string` means that `cur_exp` points to a capsule
//! node that is in
//! a ring of equivalent strings whose value has not yet been defined.
//!
//! - `cur_type=pen_type` means that `cur_exp` points to a pen header node. This
//! node contains a reference count, which takes account of this particular
//! reference.
//!
//! - `cur_type=unknown_pen` means that `cur_exp` points to a capsule
//! node that is in
//! a ring of equivalent pens whose value has not yet been defined.
//!
//! - `cur_type=future_pen` means that `cur_exp` points to a knot list that
//! should eventually be made into a pen. Nobody else points to this particular
//! knot list. The `future_pen` option occurs only as an output of `scan_primary`
//! and `scan_secondary`, not as an output of `scan_tertiary` or `scan_expression`.
//!
//! - `cur_type=path_type` means that `cur_exp` points to the first node of
//! a path; nobody else points to this particular path. The control points of
//! the path will have been chosen.
//!
//! - `cur_type=unknown_path` means that `cur_exp` points to a capsule
//! node that is in
//! a ring of equivalent paths whose value has not yet been defined.
//!
//! - `cur_type=picture_type` means that `cur_exp` points to an edges header node.
//! Nobody else points to this particular set of edges.
//!
//! - `cur_type=unknown_picture` means that `cur_exp` points to a capsule
//! node that is in
//! a ring of equivalent pictures whose value has not yet been defined.
//!
//! - `cur_type=transform_type` means that `cur_exp` points to a `transform_type`
//! capsule node. The `value` part of this capsule
//! points to a transform node that contains six numeric values,
//! each of which is `independent`, `dependent`, `proto_dependent`, or `known`.
//!
//! - `cur_type=pair_type` means that `cur_exp` points to a capsule
//! node whose type is `pair_type`. The `value` part of this capsule
//! points to a pair node that contains two numeric values,
//! each of which is `independent`, `dependent`, `proto_dependent`, or `known`.
//!
//! - `cur_type=known` means that `cur_exp` is a `scaled` value.
//!
//! - `cur_type=dependent` means that `cur_exp` points to a capsule node whose type
//! is `dependent`. The `dep_list` field in this capsule points to the associated
//! dependency list.
//!
//! - `cur_type=proto_dependent` means that `cur_exp` points to a `proto_dependent`
//! capsule node. The `dep_list` field in this capsule
//! points to the associated dependency list.
//!
//! - `cur_type=independent` means that `cur_exp` points to a capsule node
//! whose type is `independent`. This somewhat unusual case can arise, for
//! example, in the expression
//! ‘`x+begingroup string x; 0 endgroup`’.
//!
//! - `cur_type=token_list` means that `cur_exp` points to a linked list of
//! tokens.
//!
//! The possible settings of `cur_type` have been listed here in increasing
//! numerical order. Notice that `cur_type` will never be `numeric_type` or
//! `suffixed_macro` or `unsuffixed_macro`, although variables of those types
//! are allowed.  Conversely, METAFONT has no variables of type `vacuous` or
//! `token_list`.
//!
//! # §804
//!
//! Values of type `picture`, `path`, and `pen` are displayed verbosely
//! in the log file only, unless the user has given a positive value to
//! `tracingonline`.
//!
//! # §806
//!
//! The displayed name of a variable in a ring will not be a capsule unless
//! the ring consists entirely of capsules.
//!
//! # §812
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
//! # §813
//!
//! The code for independency removal makes use of three two-word arrays.
//!
//! # §816
//!
//! Let `s=max_ptr[t]`. At this point we have `value(s)=±max_c[t]`,
//! and `info(s)` points to the dependent variable `pp` of type `t` from
//! whose dependency list we have removed node `s`. We must reinsert
//! node `s` into the dependency list, with coefficient `-1.0`, and with
//! `pp` as the new independent variable. Since `pp` will have a larger serial
//! number than any other variable, we can put node `s` at the head of the
//! list.
//!
//! # §817
//!
//! Now `(-v)` times the formerly independent variable `p` is being replaced
//! by the dependency list `s`.
//!
//! # §818
//!
//! Finally, there are dependent and proto-dependent variables whose
//! dependency lists must be brought up to date.
//!
//! # §821
//!
//! A global variable called `var_flag` is set to a special command code
//! just before METAFONT calls `scan_expression`, if the expression should be
//! treated as a variable when this command code immediately follows. For
//! example, `var_flag` is set to `assignment` at the beginning of a
//! statement, because we want to know the *location* of a variable at
//! the left of ‘`:=`’, not the *value* of that variable.
//!
//! The `scan_expression` subroutine calls `scan_tertiary`,
//! which calls `scan_secondary`, which calls `scan_primary`, which sets
//! `var_flag:=0`. In this way each of the scanning routines “knows”
//! when it has been called with a special `var_flag`, but `var_flag` is
//! usually zero.
//!
//! A variable preceding a command that equals `var_flag` is converted to a
//! token list rather than a value. Furthermore, an ‘`=`’ sign following an
//! expression with `var_flag=assignment` is not considered to be a relation
//! that produces boolean expressions.
use super::*;
impl Mf {
    /// §805
    pub fn print_dp(&mut self, mut t: i32, mut p: i32, mut verbosity: i32) {
        let mut q: i32 = 0;
        q = self.link(p);
        if self.info(q) == MEM_MIN || verbosity > 0 {
            self.print_dependency(p, t);
        } else {
            self.print(764);
        };
    }
    /// Capsules are two-word nodes that have a similar meaning
    /// to `cur_type` and `cur_exp`. Such nodes have `name_type=capsule`,
    /// and their `type` field is one of the possibilities for `cur_type` listed above.
    /// Also `link<=void` in capsules that aren’t part of a token list.
    ///
    /// The `value` field of a capsule is, in most cases, the value that
    /// corresponds to its `type`, as `cur_exp` corresponds to `cur_type`.
    /// However, when `cur_exp` would point to a capsule,
    /// no extra layer of indirection is present; the `value`
    /// field is what would have been called `value(cur_exp)` if it had not been
    /// encapsulated.  Furthermore, if the type is `dependent` or
    /// `proto_dependent`, the `value` field of a capsule is replaced by
    /// `dep_list` and `prev_dep` fields, since dependency lists in capsules are
    /// always part of the general `dep_list` structure.
    ///
    /// The `get_x_next` routine is careful not to change the values of `cur_type`
    /// and `cur_exp` when it gets an expanded token. However, `get_x_next` might
    /// call a macro, which might parse an expression, which might execute lots of
    /// commands in a group; hence it’s possible that `cur_type` might change
    /// from, say, `unknown_boolean` to `boolean_type`, or from `dependent` to
    /// `known` or `independent`, during the time `get_x_next` is called. The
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
    pub fn stash_cur_exp(&mut self) -> i32 {
        let mut ret: i32 = 0;
        let mut p: i32 = 0;
        match self.cur_type {
            UNKNOWN_BOOLEAN
            | UNKNOWN_STRING
            | UNKNOWN_PEN
            | UNKNOWN_PICTURE
            | UNKNOWN_PATH
            | TRANSFORM_TYPE
            | PAIR_TYPE
            | DEPENDENT
            | PROTO_DEPENDENT
            | INDEPENDENT => {
                p = self.cur_exp;
            }
            _ => {
                p = self.get_node(VALUE_NODE_SIZE);
                self.set_name_type(p, CAPSULE);
                self.set_type(p, self.cur_type);
                self.set_value(p, self.cur_exp);
            }
        };
        self.cur_type = VACUOUS;
        self.set_link(p, 1);
        ret = p;
        ret
    }
    /// The inverse of `stash_cur_exp` is the following procedure, which
    /// deletes an unnecessary capsule and puts its contents into `cur_type`
    /// and `cur_exp`.
    ///
    /// The program steps of METAFONT can be divided into two categories: those in
    /// which `cur_type` and `cur_exp` are “alive” and those in which they are
    /// “dead,” in the sense that `cur_type` and `cur_exp` contain relevant
    /// information or not. It’s important not to ignore them when they’re alive,
    /// and it’s important not to pay attention to them when they’re dead.
    ///
    /// There’s also an intermediate category: If `cur_type=vacuous`, then
    /// `cur_exp` is irrelevant, hence we can proceed without caring if `cur_type`
    /// and `cur_exp` are alive or dead. In such cases we say that `cur_type`
    /// and `cur_exp` are *dormant*. It is permissible to call `get_x_next`
    /// only when they are alive or dormant.
    ///
    /// The `stash` procedure above assumes that `cur_type` and `cur_exp`
    /// are alive or dormant. The `unstash` procedure assumes that they are
    /// dead or dormant; it resuscitates them.
    ///
    /// §800
    pub fn unstash_cur_exp(&mut self, mut p: i32) {
        self.cur_type = self.type_(p);
        match self.cur_type {
            UNKNOWN_BOOLEAN
            | UNKNOWN_STRING
            | UNKNOWN_PEN
            | UNKNOWN_PICTURE
            | UNKNOWN_PATH
            | TRANSFORM_TYPE
            | PAIR_TYPE
            | DEPENDENT
            | PROTO_DEPENDENT
            | INDEPENDENT => {
                self.cur_exp = p;
            }
            _ => {
                self.cur_exp = self.value(p);
                self.free_node(p, VALUE_NODE_SIZE);
            }
        };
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
    pub fn print_exp(&mut self, mut p: i32, mut verbosity: i32) {
        let mut restore_cur_exp: bool = false;
        let mut t: i32 = 0;
        let mut v: i32 = 0;
        let mut q: i32 = 0;
        if p != MEM_MIN {
            restore_cur_exp = false;
        } else {
            p = self.stash_cur_exp();
            restore_cur_exp = true;
        };
        t = self.type_(p);
        if t < DEPENDENT {
            v = self.value(p);
        } else if t < INDEPENDENT {
            v = self.dep_list(p);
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
                    while self.name_type(v) == CAPSULE && v != p {
                        v = self.value(v);
                    }
                    self.print_variable_name(v);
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
                    if self.selector == TERM_AND_LOG {
                        if self.internal[12] <= 0 {
                            self.selector = TERM_ONLY;
                            self.print_type(t);
                            self.print(762);
                            self.selector = TERM_AND_LOG;
                        }
                    }
                    match t {
                        PEN_TYPE => {
                            self.print_pen(v, 285, false);
                        }
                        FUTURE_PEN => {
                            self.print_path(v, 763, false);
                        }
                        PATH_TYPE => {
                            self.print_path(v, 285, false);
                        }
                        PICTURE_TYPE => {
                            self.cur_edges = v;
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
                    q = v + self.big_node_size[(t - 13) as usize] as i32;
                    loop {
                        if self.type_(v) == KNOWN {
                            self.print_scaled(self.value(v));
                        } else if self.type_(v) == INDEPENDENT {
                            self.print_variable_name(v);
                        } else {
                            self.print_dp(self.type_(v), self.dep_list(v), verbosity);
                        };
                        v += 2;
                        if v != q {
                            self.print_char(44);
                        }
                        if v == q {
                            break;
                        }
                    };
                    self.print_char(41);
                };
            }
            KNOWN => {
                self.print_scaled(v);
            }
            DEPENDENT | PROTO_DEPENDENT => {
                self.print_dp(t, v, verbosity);
            }
            INDEPENDENT => {
                self.print_variable_name(p);
            }
            _ => {
                self.confusion(761);
            }
        };
        if restore_cur_exp {
            self.unstash_cur_exp(p);
        }
    }
    /// When errors are detected during parsing, it is often helpful to
    /// display an expression just above the error message, using `exp_err`
    /// or `disp_err` instead of `print_err`.
    ///
    /// §807
    pub fn disp_err(&mut self, mut p: i32, mut s: i32) {
        if self.interaction == ERROR_STOP_MODE {}
        self.print_nl(765);
        self.print_exp(p, 1);
        if s != 285 {
            self.print_nl(261);
            self.print(s);
        }
    }
    /// There’s a much more general procedure that is capable of releasing
    /// the storage associated with any two-word value packet.
    ///
    /// §809
    pub fn recycle_value(&mut self, mut p: i32) {
        let mut t: i32 = 0;
        let mut v: i32 = 0;
        let mut vv: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        let mut s: i32 = 0;
        let mut pp: i32 = 0;
        t = self.type_(p);
        if t < DEPENDENT {
            v = self.value(p);
        }
        match t {
            UNDEFINED | VACUOUS | BOOLEAN_TYPE | KNOWN | NUMERIC_TYPE => {}
            UNKNOWN_BOOLEAN
            | UNKNOWN_STRING
            | UNKNOWN_PEN
            | UNKNOWN_PICTURE
            | UNKNOWN_PATH => {
                self.ring_delete(p);
            }
            STRING_TYPE => {
                if (self.str_ref[v as usize] as i32) < MAX_STR_REF {
                    if self.str_ref[v as usize] as i32 > 1 {
                        self.str_ref[v as usize] = (self.str_ref[v as usize] as i32
                            - 1) as u8;
                    } else {
                        self.flush_string(v);
                    };
                }
            }
            PEN_TYPE => {
                if self.info(v) == MEM_MIN {
                    self.toss_pen(v);
                } else {
                    self.set_info(v, self.info(v) - 1);
                };
            }
            PATH_TYPE | FUTURE_PEN => {
                self.toss_knot_list(v);
            }
            PICTURE_TYPE => {
                self.toss_edges(v);
            }
            PAIR_TYPE | TRANSFORM_TYPE => {
                if v != MEM_MIN {
                    q = v + self.big_node_size[(t - 13) as usize] as i32;
                    loop {
                        q -= 2;
                        self.recycle_value(q);
                        if q == v {
                            break;
                        }
                    };
                    self.free_node(v, self.big_node_size[(t - 13) as usize] as i32);
                }
            }
            DEPENDENT | PROTO_DEPENDENT => {
                q = self.dep_list(p);
                while self.info(q) != MEM_MIN {
                    q = self.link(q);
                }
                self.set_link(self.prev_dep(p), self.link(q));
                self.set_prev_dep(self.link(q), self.prev_dep(p));
                self.set_link(q, MEM_MIN);
                self.flush_node_list(self.dep_list(p));
            }
            INDEPENDENT => {
                self.max_c[0] = 0;
                self.max_c[1] = 0;
                self.max_link[0] = MEM_MIN as u16;
                self.max_link[1] = MEM_MIN as u16;
                q = self.link(13);
                while q != 13 {
                    s = q + 1;
                    'l30: loop {
                        r = self.link(s);
                        if self.info(r) == MEM_MIN {
                            break 'l30;
                        }
                        if self.info(r) != p {
                            s = r;
                        } else {
                            t = self.type_(q);
                            self.set_link(s, self.link(r));
                            self.set_info(r, q);
                            if (self.value(r)).abs() > self.max_c[(t - 17) as usize] {
                                if self.max_c[(t - 17) as usize] > 0 {
                                    self.set_link(
                                        self.max_ptr[(t - 17) as usize] as i32,
                                        self.max_link[(t - 17) as usize] as i32,
                                    );
                                    self.max_link[(t - 17) as usize] = self
                                        .max_ptr[(t - 17) as usize] as i32 as u16;
                                }
                                self.max_c[(t - 17) as usize] = (self.value(r)).abs();
                                self.max_ptr[(t - 17) as usize] = r as u16;
                            } else {
                                self.set_link(r, self.max_link[(t - 17) as usize] as i32);
                                self.max_link[(t - 17) as usize] = r as u16;
                            };
                        };
                    };
                    q = self.link(r);
                }
                if self.max_c[0] > 0 || self.max_c[1] > 0 {
                    if self.max_c[0] / 4096 >= self.max_c[1] {
                        t = DEPENDENT;
                    } else {
                        t = PROTO_DEPENDENT;
                    };
                    s = self.max_ptr[(t - 17) as usize] as i32;
                    pp = self.info(s);
                    v = self.value(s);
                    if t == DEPENDENT {
                        self.set_value(s, -268435456);
                    } else {
                        self.set_value(s, -65536);
                    };
                    r = self.dep_list(pp);
                    self.set_link(s, r);
                    while self.info(r) != MEM_MIN {
                        r = self.link(r);
                    }
                    q = self.link(r);
                    self.set_link(r, MEM_MIN);
                    self.set_prev_dep(q, self.prev_dep(pp));
                    self.set_link(self.prev_dep(pp), q);
                    if self.serial_no > 2147483583 {
                        self.overflow(587, self.serial_no / S_SCALE);
                    }
                    self.set_type(pp, INDEPENDENT);
                    self.serial_no += S_SCALE;
                    self.set_value(pp, self.serial_no);
                    if self.cur_exp == pp {
                        if self.cur_type == t {
                            self.cur_type = INDEPENDENT;
                        }
                    }
                    if self.internal[1] > 0 {
                        if self.interesting(p) {
                            self.begin_diagnostic();
                            self.print_nl(767);
                            if v > 0 {
                                self.print_char(45);
                            }
                            if t == DEPENDENT {
                                vv = self.round_fraction(self.max_c[0]);
                            } else {
                                vv = self.max_c[1];
                            };
                            if vv != 65536 {
                                self.print_scaled(vv);
                            }
                            self.print_variable_name(p);
                            while self.value(p) % S_SCALE > 0 {
                                self.print(589);
                                self.set_value(p, self.value(p) - 2);
                            }
                            if t == DEPENDENT {
                                self.print_char(61);
                            } else {
                                self.print(768);
                            };
                            self.print_dependency(s, t);
                            self.end_diagnostic(false);
                        }
                    }
                    t = 35 - t;
                    if self.max_c[(t - 17) as usize] > 0 {
                        self.set_link(
                            self.max_ptr[(t - 17) as usize] as i32,
                            self.max_link[(t - 17) as usize] as i32,
                        );
                        self.max_link[(t - 17) as usize] = self
                            .max_ptr[(t - 17) as usize] as i32 as u16;
                    }
                    if t != DEPENDENT {
                        for i0 in DEPENDENT..=PROTO_DEPENDENT {
                            t = i0;
                            r = self.max_link[(t - 17) as usize] as i32;
                            while r != MEM_MIN {
                                q = self.info(r);
                                let t3 = {
                                    let t1 = self.dep_list(q);
                                    let t2 = self.make_fraction(self.value(r), -v);
                                    self.p_plus_fq(t1, t2, s, t, DEPENDENT)
                                };
                                self.set_dep_list(q, t3);
                                if self.dep_list(q) == self.dep_final {
                                    self.make_known(q, self.dep_final);
                                }
                                q = r;
                                r = self.link(r);
                                self.free_node(q, DEP_NODE_SIZE);
                            }
                        }
                    } else {
                        for i4 in DEPENDENT..=PROTO_DEPENDENT {
                            t = i4;
                            r = self.max_link[(t - 17) as usize] as i32;
                            while r != MEM_MIN {
                                q = self.info(r);
                                if t == DEPENDENT {
                                    if self.cur_exp == q {
                                        if self.cur_type == DEPENDENT {
                                            self.cur_type = PROTO_DEPENDENT;
                                        }
                                    }
                                    let t5 = self
                                        .p_over_v(
                                            self.dep_list(q),
                                            65536,
                                            DEPENDENT,
                                            PROTO_DEPENDENT,
                                        );
                                    self.set_dep_list(q, t5);
                                    self.set_type(q, PROTO_DEPENDENT);
                                    let t6 = self.round_fraction(self.value(r));
                                    self.set_value(r, t6);
                                }
                                let t9 = {
                                    let t7 = self.dep_list(q);
                                    let t8 = self.make_scaled(self.value(r), -v);
                                    self.p_plus_fq(t7, t8, s, PROTO_DEPENDENT, PROTO_DEPENDENT)
                                };
                                self.set_dep_list(q, t9);
                                if self.dep_list(q) == self.dep_final {
                                    self.make_known(q, self.dep_final);
                                }
                                q = r;
                                r = self.link(r);
                                self.free_node(q, DEP_NODE_SIZE);
                            }
                        }
                    };
                    self.flush_node_list(s);
                    if self.fix_needed {
                        self.fix_dependencies();
                    }
                    if self.arith_error {
                        self.clear_arith();
                    }
                }
            }
            TOKEN_LIST | STRUCTURED => {
                self.confusion(766);
            }
            UNSUFFIXED_MACRO | SUFFIXED_MACRO => {
                self.delete_mac_ref(self.value(p));
            }
            _ => {}
        };
        self.set_type(p, UNDEFINED);
    }
    /// If `cur_type` and `cur_exp` contain relevant information that should
    /// be recycled, we will use the following procedure, which changes `cur_type`
    /// to `known` and stores a given value in `cur_exp`. We can think of `cur_type`
    /// and `cur_exp` as either alive or dormant after this has been done,
    /// because `cur_exp` will not contain a pointer value.
    ///
    /// §808
    pub fn flush_cur_exp(&mut self, mut v: i32) {
        match self.cur_type {
            UNKNOWN_BOOLEAN
            | UNKNOWN_STRING
            | UNKNOWN_PEN
            | UNKNOWN_PICTURE
            | UNKNOWN_PATH
            | TRANSFORM_TYPE
            | PAIR_TYPE
            | DEPENDENT
            | PROTO_DEPENDENT
            | INDEPENDENT => {
                self.recycle_value(self.cur_exp);
                self.free_node(self.cur_exp, VALUE_NODE_SIZE);
            }
            PEN_TYPE => {
                if self.info(self.cur_exp) == MEM_MIN {
                    self.toss_pen(self.cur_exp);
                } else {
                    self.set_info(self.cur_exp, self.info(self.cur_exp) - 1);
                };
            }
            STRING_TYPE => {
                if (self.str_ref[self.cur_exp as usize] as i32) < MAX_STR_REF {
                    if self.str_ref[self.cur_exp as usize] as i32 > 1 {
                        self.str_ref[self.cur_exp as usize] = (self
                            .str_ref[self.cur_exp as usize] as i32 - 1) as u8;
                    } else {
                        self.flush_string(self.cur_exp);
                    };
                }
            }
            FUTURE_PEN | PATH_TYPE => {
                self.toss_knot_list(self.cur_exp);
            }
            PICTURE_TYPE => {
                self.toss_edges(self.cur_exp);
            }
            _ => {}
        };
        self.cur_type = KNOWN;
        self.cur_exp = v;
    }
    /// Here are some routines that provide handy combinations of actions
    /// that are often needed during error recovery. For example,
    /// ‘`flush_error`’ flushes the current expression, replaces it by
    /// a given value, and calls `error`.
    ///
    /// Errors often are detected after an extra token has already been scanned.
    /// The ‘`put_get`’ routines put that token back before calling `error`;
    /// then they get it back again. (Or perhaps they get another token, if
    /// the user has changed things.)
    ///
    /// §820
    pub fn flush_error(&mut self, mut v: i32) {
        self.error();
        self.flush_cur_exp(v);
    }
    /// §820
    pub fn put_get_error(&mut self) {
        self.back_error();
        self.get_x_next();
    }
    /// §820
    pub fn put_get_flush_error(&mut self, mut v: i32) {
        self.put_get_error();
        self.flush_cur_exp(v);
    }
}
