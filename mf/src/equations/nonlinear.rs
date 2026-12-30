//! Dynamic nonlinear equations.
//!
//! Methods of [`Mf`]:
//!
//! - [`new_ring_entry`](crate::Mf::new_ring_entry): The following procedure is called when a capsule node is being added to a ring (e.g., when an unknown variable is mentioned in an expression).
//! - [`nonlinear_eq`](crate::Mf::nonlinear_eq): Eventually there might be an equation that assigns values to all of the variables in a ring.
//! - [`ring_merge`](crate::Mf::ring_merge): If two members of rings are equated, and if they have the same type, the `ring_merge` procedure is called on to make them equivalent.
//!
//! # Dynamic nonlinear equations
//!
//! Part 29 of the book, §618 to §623.
//!
//! ## §618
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
//! Before a boolean variable has received a value, its type is [`unknown_boolean`];
//! similarly, there are variables whose type is [`unknown_string`], [`unknown_pen`],
//! [`unknown_path`], and [`unknown_picture`]. In such cases the value is either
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
//!
//! [`unknown_boolean`]: crate::symbols::commands::UNKNOWN_BOOLEAN
//! [`unknown_path`]: crate::symbols::commands::UNKNOWN_PATH
//! [`unknown_pen`]: crate::symbols::commands::UNKNOWN_PEN
//! [`unknown_picture`]: crate::symbols::commands::UNKNOWN_PICTURE
//! [`unknown_string`]: crate::symbols::commands::UNKNOWN_STRING

use crate::Mf;
use crate::config::MEM_MIN;
use crate::strings::MAX_STR_REF;
use crate::errors::{ERROR_STOP_MODE, Exit};
use crate::memory::{Memory, Pointer};
use crate::memory::tokens::Type;
use crate::symbols::commands::{
    BOOLEAN_TYPE, CAPSULE, PATH_TYPE, PEN_TYPE, PICTURE_TYPE, STRING_TYPE, UNKNOWN_TAG, VACUOUS,
};
use crate::variables::VALUE_NODE_SIZE;

impl Memory {
    /// Conversely, we might delete a capsule or a variable before it becomes known.
    /// The following procedure simply detaches a quantity from its ring,
    /// without recycling the storage.
    ///
    /// §620
    pub fn ring_delete(&mut self, mut p: Pointer) {
        let mut q: Pointer = Pointer(0);
        q = Pointer(self.value(p));
        if q != MEM_MIN {
            if q != p {
                while self.value(q) != p.0 {
                    q = Pointer(self.value(q));
                }
                self.set_value(q, self.value(p));
            }
        }
    }
}

/// # Dynamic nonlinear equations
///
/// See [`equations::nonlinear`](crate::equations::nonlinear).
impl Mf {
    /// The following procedure is called when a capsule node is being
    /// added to a ring (e.g., when an unknown variable is mentioned in an expression).
    ///
    /// §619
    pub fn new_ring_entry(&mut self, mut p: Pointer) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        q = self.get_node(VALUE_NODE_SIZE)?;
        self.memory.set_name_type(q, CAPSULE);
        self.memory.set_type(q, self.memory.type_(p));
        if self.memory.value(p) == MEM_MIN {
            self.memory.set_value(q, p.0);
        } else {
            self.memory.set_value(q, self.memory.value(p));
        };
        self.memory.set_value(p, q.0);
        ret = q;
        Ok(ret)
    }

    /// Eventually there might be an equation that assigns values to all of the
    /// variables in a ring. The `nonlinear_eq` subroutine does the necessary
    /// propagation of values.
    ///
    /// If the parameter `flush_p` is `true`, node `p` itself needn’t receive a
    /// value; it will soon be recycled.
    ///
    /// §621
    pub fn nonlinear_eq(
        &mut self,
        mut v: i32,
        mut p: Pointer,
        mut flush_p: bool,
    ) -> Result<(), Exit> {
        let mut t: Type = Type(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        t = Type(self.memory.type_(p).0 - UNKNOWN_TAG);
        q = Pointer(self.memory.value(p));
        if flush_p {
            self.memory.set_type(p, VACUOUS);
        } else {
            p = q;
        };
        loop {
            r = Pointer(self.memory.value(q));
            self.memory.set_type(q, t);
            match t {
                BOOLEAN_TYPE => {
                    self.memory.set_value(q, v);
                }
                STRING_TYPE => {
                    self.memory.set_value(q, v);
                    if (self.strings.str_ref[v as usize] as i32) < MAX_STR_REF {
                        self.strings.str_ref[v as usize] = (self
                            .strings
                            .str_ref[v as usize] as i32 + 1) as u8;
                    }
                }
                PEN_TYPE => {
                    self.memory.set_value(q, v);
                    self.memory.set_info(Pointer(v), self.memory.info(Pointer(v)) + 1);
                }
                PATH_TYPE => {
                    let t0 = self.copy_path(Pointer(v))?.0;
                    self.memory.set_value(q, t0);
                }
                PICTURE_TYPE => {
                    let t1 = self.copy_edges(Pointer(v))?.0;
                    self.memory.set_value(q, t1);
                }
                _ => {}
            };
            q = r;
            if q == p {
                break;
            }
        };
        Ok(())
    }

    /// If two members of rings are equated, and if they have the same type,
    /// the `ring_merge` procedure is called on to make them equivalent.
    ///
    /// §622
    pub fn ring_merge(&mut self, mut p: Pointer, mut q: Pointer) -> Result<(), Exit> {
        let mut r: Pointer = Pointer(0);
        r = Pointer(self.memory.value(p));
        while r != p {
            if r == q {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.print_nl(261);
                self.print(599);
                self.errors.help_ptr = 2;
                self.errors.help_line[1] = 600;
                self.errors.help_line[0] = 601;
                self.put_get_error()?;
                return Ok(());
            }
            r = Pointer(self.memory.value(r));
        }
        r = Pointer(self.memory.value(p));
        self.memory.set_value(p, self.memory.value(q));
        self.memory.set_value(q, r.0);
        Ok(())
    }
}
