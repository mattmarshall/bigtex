//! Part 29: Dynamic nonlinear equations
//!
//! # §618
//!
//! Variables of numeric type are maintained by the general scheme of
//! independent, dependent, and known values that we have just studied;
//! and the components of pair and transform variables are handled in the
//! same way. But METAFONT also has five other types of values: `boolean`,
//! `string`, `pen`, `path`, and `picture`; what about them?
//!
//! Equations are allowed between nonlinear quantities, but only in a
//! simple form. Two variables that haven’t yet been assigned values are
//! either equal to each other, or they’re not.
//!
//! Before a boolean variable has received a value, its type is `unknown_boolean`;
//! similarly, there are variables whose type is `unknown_string`, `unknown_pen`,
//! `unknown_path`, and `unknown_picture`. In such cases the value is either
//! `null` (which means that no other variables are equivalent to this one), or
//! it points to another variable of the same undefined type. The pointers in the
//! latter case form a cycle of nodes, which we shall call a “ring.”
//! Rings of undefined variables may include capsules, which arise as
//! intermediate results within expressions or as `expr` parameters to macros.
//!
//! When one member of a ring receives a value, the same value is given to
//! all the other members. In the case of paths and pictures, this implies
//! making separate copies of a potentially large data structure; users should
//! restrain their enthusiasm for such generality, unless they have lots and
//! lots of memory space.
use super::*;
impl Mf {
    /// Conversely, we might delete a capsule or a variable before it becomes known.
    /// The following procedure simply detaches a quantity from its ring,
    /// without recycling the storage.
    ///
    /// §620
    pub fn ring_delete(&mut self, mut p: i32) {
        let mut q: i32 = 0;
        q = self.value(p);
        if q != MEM_MIN {
            if q != p {
                while self.value(q) != p {
                    q = self.value(q);
                }
                self.set_value(q, self.value(p));
            }
        }
    }
    /// The following procedure is called when a capsule node is being
    /// added to a ring (e.g., when an unknown variable is mentioned in an expression).
    ///
    /// §619
    pub fn new_ring_entry(&mut self, mut p: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut q: i32 = 0;
        q = self.get_node(VALUE_NODE_SIZE);
        self.set_name_type(q, CAPSULE);
        self.set_type(q, self.type_(p));
        if self.value(p) == MEM_MIN {
            self.set_value(q, p);
        } else {
            self.set_value(q, self.value(p));
        };
        self.set_value(p, q);
        ret = q;
        ret
    }
    /// Eventually there might be an equation that assigns values to all of the
    /// variables in a ring. The `nonlinear_eq` subroutine does the necessary
    /// propagation of values.
    ///
    /// If the parameter `flush_p` is `true`, node `p` itself needn’t receive a
    /// value; it will soon be recycled.
    ///
    /// §621
    pub fn nonlinear_eq(&mut self, mut v: i32, mut p: i32, mut flush_p: bool) {
        let mut t: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        t = self.type_(p) - UNKNOWN_TAG;
        q = self.value(p);
        if flush_p {
            self.set_type(p, VACUOUS);
        } else {
            p = q;
        };
        loop {
            r = self.value(q);
            self.set_type(q, t);
            match t {
                BOOLEAN_TYPE => {
                    self.set_value(q, v);
                }
                STRING_TYPE => {
                    self.set_value(q, v);
                    if (self.str_ref[v as usize] as i32) < MAX_STR_REF {
                        self.str_ref[v as usize] = (self.str_ref[v as usize] as i32
                            + 1) as u8;
                    }
                }
                PEN_TYPE => {
                    self.set_value(q, v);
                    self.set_info(v, self.info(v) + 1);
                }
                PATH_TYPE => {
                    let t0 = self.copy_path(v);
                    self.set_value(q, t0);
                }
                PICTURE_TYPE => {
                    let t1 = self.copy_edges(v);
                    self.set_value(q, t1);
                }
                _ => {}
            };
            q = r;
            if q == p {
                break;
            }
        };
    }
    /// If two members of rings are equated, and if they have the same type,
    /// the `ring_merge` procedure is called on to make them equivalent.
    ///
    /// §622
    pub fn ring_merge(&mut self, mut p: i32, mut q: i32) {
        let mut r: i32 = 0;
        r = self.value(p);
        while r != p {
            if r == q {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(261);
                self.print(599);
                self.help_ptr = 2;
                self.help_line[1] = 600;
                self.help_line[0] = 601;
                self.put_get_error();
                return;
            }
            r = self.value(r);
        }
        r = self.value(p);
        self.set_value(p, self.value(q));
        self.set_value(q, r);
    }
}
