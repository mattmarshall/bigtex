//! Data structures for variables.
//!
//! Methods of [`Mf`]:
//!
//! - [`init_big_node`](crate::Mf::init_big_node): If `type(p)=pair_type` or `transform_type` and if `value(p)=null`, the procedure call `init_big_node(p)` will allocate a pair or transform node for `p`.
//! - [`id_transform`](crate::Mf::id_transform): The `id_transform` function creates a capsule for the identity transformation.
//! - [`new_root`](crate::Mf::new_root): Tokens are of type `tag_token` when they first appear, but they point to `null` until they are first used as the root of a variable.
//! - [`print_variable_name`](crate::Mf::print_variable_name): These conventions for variable representation are illustrated by the `print_variable_name` routine, which displays the full name of a variable given only a pointer to its two-word value packet.
//! - [`new_structure`](crate::Mf::new_structure): Now here is a subroutine that converts an unstructured type into an equivalent structured type, by inserting a `structured` node that is capable of growing.
//! - [`find_variable`](crate::Mf::find_variable): The `find_variable` routine is given a pointer `t` to a nonempty token list of suffixes; it returns a pointer to the corresponding two-word value.
//! - [`flush_below_variable`](crate::Mf::flush_below_variable): The next procedure is simpler; it wipes out everything but `p` itself, which becomes undefined.
//! - [`flush_variable`](crate::Mf::flush_variable): Variables lose their former values when they appear in a type declaration, or when they are defined to be macros or `let` equal to something else.
//! - [`clear_symbol`](crate::Mf::clear_symbol): The `clear_symbol` routine is used when we want to redefine the equivalent of a symbolic token.
//!
//! # Data structures for variables
//!
//! Part 15 of the book, §228 to §249.
//!
//! ## §228
//!
//! The variables of METAFONT programs can be simple, like ‘`x`’, or they can
//! combine the structural properties of arrays and records, like ‘`x20a.b`’.
//! A METAFONT user assigns a type to a variable like `x20a.b` by saying, for
//! example, ‘`boolean` `x[]a.b`’. It’s time for us to study how such
//! things are represented inside of the computer.
//!
//! Each variable value occupies two consecutive words, either in a two-word
//! node called a value node, or as a two-word subfield of a larger node.  One
//! of those two words is called the [`value`] field; it is an integer,
//! containing either a [`scaled`] numeric value or the representation of some
//! other type of quantity. (It might also be subdivided into halfwords, in
//! which case it is referred to by other names instead of [`value`].) The other
//! word is broken into subfields called [`type`], [`name_type`], and [`link`].  The
//! [`type`] field is a quarterword that specifies the variable’s type, and
//! [`name_type`] is a quarterword from which METAFONT can reconstruct the
//! variable’s name (sometimes by using the [`link`] field as well).  Thus, only
//! 1.25 words are actually devoted to the value itself; the other
//! three-quarters of a word are overhead, but they aren’t wasted because they
//! allow METAFONT to deal with sparse arrays and to provide meaningful diagnostics.
//!
//! In this section we shall be concerned only with the structural aspects of
//! variables, not their values. Later parts of the program will change the
//! [`type`] and [`value`] fields, but we shall treat those fields as black boxes
//! whose contents should not be touched.
//!
//! However, if the [`type`] field is [`structured`], there is no [`value`] field,
//! and the second word is broken into two pointer fields called [`attr_head`]
//! and [`subscr_head`]. Those fields point to additional nodes that
//! contain structural information, as we shall see.
//!
//! ## §229
//!
//! An attribute node is three words long. Two of these words contain [`type`]
//! and [`value`] fields as described above, and the third word contains
//! additional information:  There is an [`attr_loc`] field, which contains the
//! hash address of the token that names this attribute; and there’s also a
//! [`parent`] field, which points to the value node of [`structured`] type at the
//! next higher level (i.e., at the level to which this attribute is
//! subsidiary).  The [`name_type`] in an attribute node is ‘[`attr`]’.  The
//! [`link`] field points to the next attribute with the same parent; these are
//! arranged in increasing order, so that [`attr_loc(link(p))>attr_loc(p)`]. The
//! final attribute node links to the constant `end_attr`, whose [`attr_loc`]
//! field is greater than any legal hash address. The [`attr_head`] in the
//! parent points to a node whose [`name_type`] is [`structured_root`]; this
//! node represents the null attribute, i.e., the variable that is relevant
//! when no attributes are attached to the parent. The [`attr_head`] node
//! has the fields of either
//! a value node, a subscript node, or an attribute node, depending on what
//! the parent would be if it were not structured; but the subscript and
//! attribute fields are ignored, so it effectively contains only the data of
//! a value node. The [`link`] field in this special node points to an attribute
//! node whose [`attr_loc`] field is zero; the latter node represents a collective
//! subscript ‘`[]`’ attached to the parent, and its [`link`] field points to
//! the first non-special attribute node (or to `end_attr` if there are none).
//!
//! A subscript node likewise occupies three words, with [`type`] and [`value`] fields
//! plus extra information; its [`name_type`] is [`subscr`]. In this case the
//! third word is called the [`subscript`] field, which is a [`scaled`] integer.
//! The [`link`] field points to the subscript node with the next larger
//! subscript, if any; otherwise the [`link`] points to the attribute node
//! for collective subscripts at this level. We have seen that the latter node
//! contains an upward pointer, so that the parent can be deduced.
//!
//! The [`name_type`] in a parent-less value node is [`root`], and the [`link`]
//! is the hash address of the token that names this value.
//!
//! In other words, variables have a hierarchical structure that includes
//! enough threads running around so that the program is able to move easily
//! between siblings, parents, and children. An example should be helpful:
//! (The reader is advised to draw a picture while reading the following
//! description, since that will help to firm up the ideas.)
//! Suppose that ‘`x`’ and ‘`x.a`’ and ‘`x[]b`’ and ‘`x5`’
//! and ‘`x20b`’ have been mentioned in a user’s program, where
//! `x[]b` has been declared to be of `boolean` type. Let `h(x)`, `h(a)`,
//! and `h(b)` be the hash addresses of `x`, `a`, and `b`. Then
//! `eq_type(h(x))=tag_token` and `equiv(h(x))=p`, where `p` is a two-word value
//! node with `name_type(p)=root` and [`link(p)=h(x)`]. We have `type(p)=structured`,
//! `attr_head(p)=q`, and `subscr_head(p)=r`, where `q` points to a value
//! node and `r` to a subscript node. (Are you still following this? Use
//! a pencil to draw a diagram.) The lone variable ‘`x`’ is represented by
//! [`type(q)`] and [`value(q)`]; furthermore
//! `name_type(q)=structured_root` and `link(q)=q1`, where `q1` points
//! to an attribute node representing ‘`x[]`’. Thus `name_type(q1)=attr`,
//! `attr_loc(q1)=collective_subscript=0`, `parent(q1)=p`,
//! `type(q1)=structured`, `attr_head(q1)=qq`, and `subscr_head(q1)=qq1`;
//! `qq` is a three-word “attribute-as-value” node with `type(qq)=numeric_type`
//! (assuming that `x5` is numeric, because `qq` represents ‘`x[]`’
//! with no further attributes), `name_type(qq)=structured_root`,
//! `attr_loc(qq)=0`, `parent(qq)=p`, and
//! `link(qq)=qq1`. (Now pay attention to the next part.) Node `qq1` is
//! an attribute node representing ‘`x[][]`’, which has never yet
//! occurred; its [`type`] field is [`undefined`], and its [`value`] field is
//! undefined. We have `name_type(qq1)=attr`, `attr_loc(qq1)=collective_subscript`,
//! `parent(qq1)=q1`, and `link(qq1)=qq2`. Since `qq2` represents
//! ‘`x[]b`’, `type(qq2)=unknown_boolean`; also [`attr_loc(qq2)=h(b)`],
//! `parent(qq2)=q1`, `name_type(qq2)=attr`, `link(qq2)=end_attr`.
//! (Maybe colored lines will help untangle your picture.)
//! Node `r` is a subscript node with [`type`] and [`value`]
//! representing ‘`x5`’; `name_type(r)=subscr`, `subscript(r)=5.0`,
//! and `link(r)=r1` is another subscript node. To complete the picture,
//! see if you can guess what [`link(r1)`] is; give up? It’s `q1`.
//! Furthermore `subscript(r1)=20.0`, `name_type(r1)=subscr`,
//! `type(r1)=structured`, `attr_head(r1)=qqq`, `subscr_head(r1)=qqq1`,
//! and we finish things off with three more nodes
//! `qqq`, `qqq1`, and `qqq2` hung onto `r1`. (Perhaps you should start again
//! with a larger sheet of paper.) The value of variable ‘`x20b`’
//! appears in node `qqq2=link(qqq1)`, as you can well imagine.
//! Similarly, the value of ‘`x.a`’ appears in node `q2=link(q1)`, where
//! [`attr_loc(q2)=h(a)`] and `parent(q2)=p`.
//!
//! If the example in the previous paragraph doesn’t make things crystal
//! clear, a glance at some of the simpler subroutines below will reveal how
//! things work out in practice.
//!
//! The only really unusual thing about these conventions is the use of
//! collective subscript attributes. The idea is to avoid repeating a lot of
//! type information when many elements of an array are identical macros
//! (for which distinct values need not be stored) or when they don’t have
//! all of the possible attributes. Branches of the structure below collective
//! subscript attributes do not carry actual values except for macro identifiers;
//! branches of the structure below subscript nodes do not carry significant
//! information in their collective subscript attributes.
//!
//! ## §230
//!
//! Variables of type `pair` will have values that point to four-word
//! nodes containing two numeric values. The first of these values has
//! `name_type=x_part_sector` and the second has `name_type=y_part_sector`;
//! the [`link`] in the first points back to the node whose [`value`] points
//! to this four-word node.
//!
//! Variables of type [`transform`] are similar, but in this case their
//! [`value`] points to a 12-word node containing six values, identified by
//! [`x_part_sector`], [`y_part_sector`], [`xx_part_sector`], [`xy_part_sector`],
//! [`yx_part_sector`], and [`yy_part_sector`].
//!
//! When an entire structured variable is saved, the [`root`] indication
//! is temporarily replaced by [`saved_root`].
//!
//! Some variables have no name; they just are used for temporary storage
//! while expressions are being evaluated. We call them *capsules*.
//!
//! ## §231
//!
//! The [`big_node_size`] array simply contains two constants that METAFONT occasionally needs to know.
//!
//! ## §241
//!
//! If the attribute is [`collective_subscript`], there are two pointers to
//! node `p`, so we must change both of them.
//!
//! ## §243
//!
//! Although `pp` and `p` begin together, they diverge when a subscript occurs;
//! `pp` stays in the collective line while `p` goes through actual subscript
//! values.
//!
//! ## §244
//!
//! We want this part of the program to be reasonably fast, in case there are
//! lots of subscripts at the same level of the data structure. Therefore
//! we store an “infinite” value in the word that appears at the end of the
//! subscript list, even though that word isn’t part of a subscript node.
//!
//! [`attr`]: crate::symbols::commands::ATTR
//! [`attr_head`]: crate::memory::Memory::attr_head
//! [`attr_loc`]: crate::memory::Memory::attr_loc
//! [`attr_loc(link(p))>attr_loc(p)`]: crate::memory::Memory::attr_loc
//! [`attr_loc(q2)=h(a)`]: crate::memory::Memory::attr_loc
//! [`attr_loc(qq2)=h(b)`]: crate::memory::Memory::attr_loc
//! [`big_node_size`]: field@crate::variables::Variables::big_node_size
//! [`collective_subscript`]: crate::variables::COLLECTIVE_SUBSCRIPT
//! [`link`]: crate::memory::Memory::link
//! [`link(p)=h(x)`]: crate::memory::Memory::link
//! [`link(r1)`]: crate::memory::Memory::link
//! [`name_type`]: crate::memory::Memory::name_type
//! [`parent`]: crate::memory::Memory::parent
//! [`root`]: crate::symbols::commands::ROOT
//! [`saved_root`]: crate::symbols::commands::SAVED_ROOT
//! [`scaled`]: crate::arith::Scaled
//! [`structured`]: crate::symbols::commands::STRUCTURED
//! [`structured_root`]: crate::symbols::commands::STRUCTURED_ROOT
//! [`subscr`]: crate::symbols::commands::SUBSCR
//! [`subscr_head`]: crate::memory::Memory::subscr_head
//! [`subscript`]: crate::memory::Memory::subscript
//! [`transform`]: crate::parser::operations::Transform
//! [`type`]: crate::memory::Memory::type_
//! [`type(q)`]: crate::memory::Memory::type_
//! [`undefined`]: crate::symbols::commands::UNDEFINED
//! [`value`]: crate::memory::Memory::value
//! [`value(q)`]: crate::memory::Memory::value
//! [`x_part_sector`]: crate::symbols::commands::X_PART_SECTOR
//! [`xx_part_sector`]: crate::symbols::commands::XX_PART_SECTOR
//! [`xy_part_sector`]: crate::symbols::commands::XY_PART_SECTOR
//! [`y_part_sector`]: crate::symbols::commands::Y_PART_SECTOR
//! [`yx_part_sector`]: crate::symbols::commands::YX_PART_SECTOR
//! [`yy_part_sector`]: crate::symbols::commands::YY_PART_SECTOR

use crate::Mf;
use crate::config::MEM_MIN;
use crate::arith::Scaled;
use crate::errors::Exit;
use crate::memory::{Memory, Pointer};
use crate::memory::word::MemoryWord;
use crate::memory::tokens::{NameType, Type};
use crate::symbols::commands::*;
use crate::input::lexer::CurCmd;
use crate::equations::S_SCALE;
use pascal_rt::{boxed, zero};

/// The number of words in an attribute node.
///
/// §229
pub const ATTR_NODE_SIZE: i32 = 3;

/// Code for the attribute ‘`[]`’.
///
/// §229
pub const COLLECTIVE_SUBSCRIPT: i32 = 0;

/// The number of words in a pair node.
///
/// §230
pub const PAIR_NODE_SIZE: i32 = 4;

/// The number of words in a subscript node.
///
/// §229
pub const SUBSCR_NODE_SIZE: i32 = 3;

/// The number of words in a transform node.
///
/// §230
pub const TRANSFORM_NODE_SIZE: i32 = 12;

/// The number of words in a value node.
///
/// §228
pub const VALUE_NODE_SIZE: i32 = 2;

/// Data structures for variables.
pub struct Variables {
    /// §230
    pub big_node_size: Box<[u8]>,
}

impl Default for Variables {
    fn default() -> Self {
        Variables {
            big_node_size: boxed(2),
        }
    }
}

impl Internals {
    /// The `interesting` function returns `true` if a given variable is not
    /// in a capsule, or if the user wants to trace capsules.
    ///
    /// §238
    pub fn interesting(&mut self, mut p: Pointer, memory: &mut Memory) -> bool {
        let mut ret: bool = false;
        let mut t: NameType = NameType(0);
        if self.internal[2] > 0 {
            ret = true;
        } else {
            t = memory.name_type(p);
            if t >= X_PART_SECTOR {
                if t != CAPSULE {
                    t = memory.name_type(memory.link(p - 2 * (t.0 - X_PART_SECTOR.0)));
                }
            }
            ret = t != CAPSULE;
        };
        ret
    }
}

impl Memory {
    /// Pointer to attribute info.
    ///
    /// §228
    pub fn attr_head(&self, p: Pointer) -> Pointer {
        self.info(p + 1)
    }

    /// Pointer to attribute info.
    ///
    /// §228
    pub fn set_attr_head(&mut self, p: Pointer, v: Pointer) {
        self.set_info(p + 1, v);
    }

    /// Pointer to subscript info.
    ///
    /// §228
    pub fn subscr_head(&self, p: Pointer) -> Pointer {
        self.link(p + 1)
    }

    /// Pointer to subscript info.
    ///
    /// §228
    pub fn set_subscr_head(&mut self, p: Pointer, v: Pointer) {
        self.set_link(p + 1, v);
    }

    /// Hash address of this attribute.
    ///
    /// §229
    pub fn attr_loc(&self, p: Pointer) -> i32 {
        self.info(p + 2).0
    }

    /// Hash address of this attribute.
    ///
    /// §229
    pub fn set_attr_loc(&mut self, p: Pointer, v: i32) {
        self.set_info(p + 2, Pointer(v));
    }

    /// Pointer to [`structured`] variable.
    ///
    /// §229
    ///
    /// [`structured`]: crate::symbols::commands::STRUCTURED
    pub fn parent(&self, p: Pointer) -> Pointer {
        self.link(p + 2)
    }

    /// Pointer to [`structured`] variable.
    ///
    /// §229
    ///
    /// [`structured`]: crate::symbols::commands::STRUCTURED
    pub fn set_parent(&mut self, p: Pointer, v: Pointer) {
        self.set_link(p + 2, v);
    }

    /// Subscript of this variable.
    ///
    /// §229
    pub fn subscript(&self, p: Pointer) -> i32 {
        self.mem[(p + 2).index()].int()
    }

    /// Subscript of this variable.
    ///
    /// §229
    pub fn set_subscript(&mut self, p: Pointer, v: i32) {
        self.mem[(p + 2).index()].set_int(v);
    }

    /// Just before assigning a new value to a variable, we will recycle the
    /// old value and make the old value undefined. The `und_type` routine
    /// determines what type of undefined value should be given, based on
    /// the current type before recycling.
    ///
    /// §248
    pub fn und_type(&mut self, mut p: Pointer) -> Type {
        let mut ret: Type = Type(0);
        match self.type_(p) {
            UNDEFINED | VACUOUS => {
                ret = UNDEFINED;
            }
            BOOLEAN_TYPE | UNKNOWN_BOOLEAN => {
                ret = UNKNOWN_BOOLEAN;
            }
            STRING_TYPE | UNKNOWN_STRING => {
                ret = UNKNOWN_STRING;
            }
            PEN_TYPE | UNKNOWN_PEN | FUTURE_PEN => {
                ret = UNKNOWN_PEN;
            }
            PATH_TYPE | UNKNOWN_PATH => {
                ret = UNKNOWN_PATH;
            }
            PICTURE_TYPE | UNKNOWN_PICTURE => {
                ret = UNKNOWN_PICTURE;
            }
            TRANSFORM_TYPE | PAIR_TYPE | NUMERIC_TYPE => {
                ret = self.type_(p);
            }
            KNOWN | Type(DEPENDENT) | Type(PROTO_DEPENDENT) | INDEPENDENT => {
                ret = NUMERIC_TYPE;
            }
            _ => {}
        };
        ret
    }
}

/// # Data structures for variables
///
/// See [`variables`](crate::variables).
impl Mf {
    /// If `type(p)=pair_type` or [`transform_type`] and if `value(p)=null`, the
    /// procedure call `init_big_node(p)` will allocate a pair or transform node
    /// for `p`.  The individual parts of such nodes are initially of type
    /// [`independent`].
    ///
    /// §232
    ///
    /// [`independent`]: crate::symbols::commands::INDEPENDENT
    /// [`transform_type`]: crate::symbols::commands::TRANSFORM_TYPE
    pub fn init_big_node(&mut self, mut p: Pointer) -> Result<(), Exit> {
        let mut q: Pointer = Pointer(0);
        let mut s: i32 = 0;
        s = self.variables.big_node_size[(self.memory.type_(p).0 - 13) as usize] as i32;
        q = self.get_node(s)?;
        loop {
            s -= 2;
            if self.equations.serial_no > 2147483583 {
                return Err(Exit::Overflow(587, self.equations.serial_no / S_SCALE));
            }
            self.memory.set_type(q + s, INDEPENDENT);
            self.equations.serial_no += S_SCALE;
            self.memory.set_value(q + s, self.equations.serial_no);
            self.memory.set_name_type(q + s, NameType(s / 2 + X_PART_SECTOR.0));
            self.memory.set_link(q + s, Pointer(MEM_MIN));
            if s == 0 {
                break;
            }
        };
        self.memory.set_link(q, p);
        self.memory.set_value(p, q.0);
        Ok(())
    }

    /// The `id_transform` function creates a capsule for the
    /// identity transformation.
    ///
    /// §233
    pub fn id_transform(&mut self) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        p = self.get_node(VALUE_NODE_SIZE)?;
        self.memory.set_type(p, TRANSFORM_TYPE);
        self.memory.set_name_type(p, CAPSULE);
        self.memory.set_value(p, MEM_MIN);
        self.init_big_node(p)?;
        q = Pointer(self.memory.value(p));
        r = q + TRANSFORM_NODE_SIZE;
        loop {
            r -= 2;
            self.memory.set_type(r, KNOWN);
            self.memory.set_value(r, 0);
            if r == q {
                break;
            }
        };
        self.memory.set_value(q + 4, 65536);
        self.memory.set_value(q + 10, 65536);
        ret = p;
        Ok(ret)
    }

    /// Tokens are of type [`tag_token`] when they first appear, but they point
    /// to `null` until they are first used as the root of a variable.
    /// The following subroutine establishes the root node on such grand occasions.
    ///
    /// §234
    ///
    /// [`tag_token`]: crate::symbols::commands::TAG_TOKEN
    pub fn new_root(&mut self, mut x: Pointer) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        p = self.get_node(VALUE_NODE_SIZE)?;
        self.memory.set_type(p, UNDEFINED);
        self.memory.set_name_type(p, ROOT);
        self.memory.set_link(p, x);
        self.symbols.set_equiv(x, p);
        Ok(())
    }

    /// These conventions for variable representation are illustrated by the
    /// `print_variable_name` routine, which displays the full name of a
    /// variable given only a pointer to its two-word value packet.
    ///
    /// §235
    pub fn print_variable_name(&mut self, mut p: Pointer) -> Result<(), Exit> {
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        while self.memory.name_type(p) >= X_PART_SECTOR {
            match self.memory.name_type(p) {
                X_PART_SECTOR => {
                    self.print_char(120);
                }
                Y_PART_SECTOR => {
                    self.print_char(121);
                }
                XX_PART_SECTOR => {
                    self.print(509);
                }
                XY_PART_SECTOR => {
                    self.print(510);
                }
                YX_PART_SECTOR => {
                    self.print(511);
                }
                YY_PART_SECTOR => {
                    self.print(512);
                }
                CAPSULE => {
                    self.print(513);
                    self.print_int(p.0);
                    return Ok(());
                }
                _ => {}
            };
            self.print(514);
            p = self.memory.link(p - 2 * (self.memory.name_type(p).0 - X_PART_SECTOR.0));
        }
        q = Pointer(MEM_MIN);
        while self.memory.name_type(p) > SAVED_ROOT {
            'l40: {
                if self.memory.name_type(p) == SUBSCR {
                    r = self.new_num_tok(Scaled(self.memory.subscript(p)))?;
                    loop {
                        p = self.memory.link(p);
                        if self.memory.name_type(p) == ATTR {
                            break;
                        }
                    };
                } else if self.memory.name_type(p) == STRUCTURED_ROOT {
                    p = self.memory.link(p);
                    break 'l40;
                } else {
                    if self.memory.name_type(p) != ATTR {
                        return Err(Exit::Confusion(508));
                    }
                    r = self.get_avail()?;
                    self.memory.set_info(r, Pointer(self.memory.attr_loc(p)));
                };
                self.memory.set_link(r, q);
                q = r;
            };
            p = self.memory.parent(p);
        }
        r = self.get_avail()?;
        self.memory.set_info(r, self.memory.link(p));
        self.memory.set_link(r, q);
        if self.memory.name_type(p) == SAVED_ROOT {
            self.print(507);
        }
        self.show_token_list(r.0, MEM_MIN, 2147483647, self.printer.tally)?;
        self.flush_token_list(r)?;
        Ok(())
    }

    /// Now here is a subroutine that converts an unstructured type into an
    /// equivalent structured type, by inserting a [`structured`] node that is
    /// capable of growing. This operation is done only when `name_type(p)=root`,
    /// [`subscr`], or [`attr`].
    ///
    /// The procedure returns a pointer to the new node that has taken node `p`’s
    /// place in the structure. Node `p` itself does not move, nor are its
    /// [`value`] or [`type`] fields changed in any way.
    ///
    /// §239
    ///
    /// [`attr`]: crate::symbols::commands::ATTR
    /// [`structured`]: crate::symbols::commands::STRUCTURED
    /// [`subscr`]: crate::symbols::commands::SUBSCR
    /// [`type`]: crate::memory::Memory::type_
    /// [`value`]: crate::memory::Memory::value
    pub fn new_structure(&mut self, mut p: Pointer) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        match self.memory.name_type(p) {
            ROOT => {
                q = self.memory.link(p);
                r = self.get_node(VALUE_NODE_SIZE)?;
                self.symbols.set_equiv(q, r);
            }
            SUBSCR => {
                q = p;
                loop {
                    q = self.memory.link(q);
                    if self.memory.name_type(q) == ATTR {
                        break;
                    }
                };
                q = self.memory.parent(q);
                r = q + 1;
                loop {
                    q = r;
                    r = self.memory.link(r);
                    if r == p {
                        break;
                    }
                };
                r = self.get_node(SUBSCR_NODE_SIZE)?;
                self.memory.set_link(q, r);
                self.memory.set_subscript(r, self.memory.subscript(p));
            }
            ATTR => {
                q = self.memory.parent(p);
                r = self.memory.attr_head(q);
                loop {
                    q = r;
                    r = self.memory.link(r);
                    if r == p {
                        break;
                    }
                };
                r = self.get_node(ATTR_NODE_SIZE)?;
                self.memory.set_link(q, r);
                self.memory.mem[(r + 2).index()] = self.memory.mem[(p + 2).index()];
                if self.memory.attr_loc(p) == COLLECTIVE_SUBSCRIPT {
                    q = self.memory.parent(p) + 1;
                    while self.memory.link(q) != p {
                        q = self.memory.link(q);
                    }
                    self.memory.set_link(q, r);
                }
            }
            _ => {
                return Err(Exit::Confusion(515));
            }
        };
        self.memory.set_link(r, self.memory.link(p));
        self.memory.set_type(r, STRUCTURED);
        self.memory.set_name_type(r, self.memory.name_type(p));
        self.memory.set_attr_head(r, p);
        self.memory.set_name_type(p, STRUCTURED_ROOT);
        q = self.get_node(ATTR_NODE_SIZE)?;
        self.memory.set_link(p, q);
        self.memory.set_subscr_head(r, q);
        self.memory.set_parent(q, r);
        self.memory.set_type(q, UNDEFINED);
        self.memory.set_name_type(q, ATTR);
        self.memory.set_link(q, Pointer(17));
        self.memory.set_attr_loc(q, COLLECTIVE_SUBSCRIPT);
        ret = r;
        Ok(ret)
    }

    /// The `find_variable` routine is given a pointer `t` to a nonempty token
    /// list of suffixes; it returns a pointer to the corresponding two-word
    /// value. For example, if `t` points to token `x` followed by a numeric
    /// token containing the value 7, `find_variable` finds where the value of
    /// `x7` is stored in memory. This may seem a simple task, and it
    /// usually is, except when `x7` has never been referenced before.
    /// Indeed, `x` may never have even been subscripted before; complexities
    /// arise with respect to updating the collective subscript information.
    ///
    /// If a macro type is detected anywhere along path `t`, or if the first
    /// item on `t` isn’t a [`tag_token`], the value `null` is returned.
    /// Otherwise `p` will be a non-null pointer to a node such that
    /// `undefined<type(p)<structured`.
    ///
    /// §242
    ///
    /// [`tag_token`]: crate::symbols::commands::TAG_TOKEN
    pub fn find_variable(&mut self, mut t: Pointer) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut s: Pointer = Pointer(0);
        let mut pp: Pointer = Pointer(0);
        let mut qq: Pointer = Pointer(0);
        let mut rr: Pointer = Pointer(0);
        let mut ss: Pointer = Pointer(0);
        let mut n: i32 = 0;
        let mut save_word: MemoryWord = zero();
        p = self.memory.info(t);
        t = self.memory.link(t);
        if self.symbols.eq_type(p).0 % OUTER_TAG != TAG_TOKEN.0 {
            ret = Pointer(MEM_MIN);
            return Ok(ret);
        }
        if self.symbols.equiv(p) == MEM_MIN {
            self.new_root(p)?;
        }
        p = self.symbols.equiv(p);
        pp = p;
        while t != MEM_MIN {
            if self.memory.type_(pp) != STRUCTURED {
                if self.memory.type_(pp) > STRUCTURED {
                    ret = Pointer(MEM_MIN);
                    return Ok(ret);
                }
                ss = self.new_structure(pp)?;
                if p == pp {
                    p = ss;
                }
                pp = ss;
            }
            if self.memory.type_(p) != STRUCTURED {
                p = self.new_structure(p)?;
            }
            if t < self.memory.hi_mem_min {
                n = self.memory.value(t);
                pp = self.memory.link(self.memory.attr_head(pp));
                q = self.memory.link(self.memory.attr_head(p));
                save_word = self.memory.mem[(q + 2).index()];
                self.memory.set_subscript(q, 2147483647);
                s = p + 1;
                loop {
                    r = s;
                    s = self.memory.link(s);
                    if n <= self.memory.subscript(s) {
                        break;
                    }
                };
                if n == self.memory.subscript(s) {
                    p = s;
                } else {
                    p = self.get_node(SUBSCR_NODE_SIZE)?;
                    self.memory.set_link(r, p);
                    self.memory.set_link(p, s);
                    self.memory.set_subscript(p, n);
                    self.memory.set_name_type(p, SUBSCR);
                    self.memory.set_type(p, UNDEFINED);
                };
                self.memory.mem[(q + 2).index()] = save_word;
            } else {
                n = self.memory.info(t).0;
                ss = self.memory.attr_head(pp);
                loop {
                    rr = ss;
                    ss = self.memory.link(ss);
                    if n <= self.memory.attr_loc(ss) {
                        break;
                    }
                };
                if n < self.memory.attr_loc(ss) {
                    qq = self.get_node(ATTR_NODE_SIZE)?;
                    self.memory.set_link(rr, qq);
                    self.memory.set_link(qq, ss);
                    self.memory.set_attr_loc(qq, n);
                    self.memory.set_name_type(qq, ATTR);
                    self.memory.set_type(qq, UNDEFINED);
                    self.memory.set_parent(qq, pp);
                    ss = qq;
                }
                if p == pp {
                    p = ss;
                    pp = ss;
                } else {
                    pp = ss;
                    s = self.memory.attr_head(p);
                    loop {
                        r = s;
                        s = self.memory.link(s);
                        if n <= self.memory.attr_loc(s) {
                            break;
                        }
                    };
                    if n == self.memory.attr_loc(s) {
                        p = s;
                    } else {
                        q = self.get_node(ATTR_NODE_SIZE)?;
                        self.memory.set_link(r, q);
                        self.memory.set_link(q, s);
                        self.memory.set_attr_loc(q, n);
                        self.memory.set_name_type(q, ATTR);
                        self.memory.set_type(q, UNDEFINED);
                        self.memory.set_parent(q, p);
                        p = q;
                    };
                };
            };
            t = self.memory.link(t);
        }
        if self.memory.type_(pp) >= STRUCTURED {
            if self.memory.type_(pp) == STRUCTURED {
                pp = self.memory.attr_head(pp);
            } else {
                ret = Pointer(MEM_MIN);
                return Ok(ret);
            };
        }
        if self.memory.type_(p) == STRUCTURED {
            p = self.memory.attr_head(p);
        }
        if self.memory.type_(p) == UNDEFINED {
            if self.memory.type_(pp) == UNDEFINED {
                self.memory.set_type(pp, NUMERIC_TYPE);
                self.memory.set_value(pp, MEM_MIN);
            }
            self.memory.set_type(p, self.memory.type_(pp));
            self.memory.set_value(p, MEM_MIN);
        }
        ret = p;
        Ok(ret)
    }

    /// The next procedure is simpler; it wipes out everything but `p` itself,
    /// which becomes undefined.
    ///
    /// §247
    pub fn flush_below_variable(&mut self, mut p: Pointer) -> Result<(), Exit> {
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        if self.memory.type_(p) != STRUCTURED {
            self.recycle_value(p)?;
        } else {
            q = self.memory.subscr_head(p);
            while self.memory.name_type(q) == SUBSCR {
                self.flush_below_variable(q)?;
                r = q;
                q = self.memory.link(q);
                self.memory.free_node(r, SUBSCR_NODE_SIZE);
            }
            r = self.memory.attr_head(p);
            q = self.memory.link(r);
            self.recycle_value(r)?;
            if self.memory.name_type(p) <= SAVED_ROOT {
                self.memory.free_node(r, VALUE_NODE_SIZE);
            } else {
                self.memory.free_node(r, SUBSCR_NODE_SIZE);
            };
            loop {
                self.flush_below_variable(q)?;
                r = q;
                q = self.memory.link(q);
                self.memory.free_node(r, ATTR_NODE_SIZE);
                if q == 17 {
                    break;
                }
            };
            self.memory.set_type(p, UNDEFINED);
        };
        Ok(())
    }

    /// Variables lose their former values when they appear in a type declaration,
    /// or when they are defined to be macros or `let` equal to something else.
    /// A subroutine will be defined later that recycles the storage associated
    /// with any particular [`type`] or [`value`]; our goal now is to study a higher
    /// level process called `flush_variable`, which selectively frees parts of a
    /// variable structure.
    ///
    /// ~~~text
    /// This routine has some complexity because of examples such as
    /// `\hbox{\tt numeric x[]a[]b}',
    /// which recycles all variables of the form \.{x[i]a[j]b} (and no others), while
    /// `\hbox{\tt vardef x[]a[]=...}'
    /// discards all variables of the form \.{x[i]a[j]} followed by an arbitrary
    /// suffix, except for the collective node \.{x[]a[]} itself. The obvious way
    /// to handle such examples is to use recursion; so that's what we~do.
    /// ~~~
    ///
    /// Parameter `p` points to the root information of the variable;
    /// parameter `t` points to a list of one-word nodes that represent
    /// suffixes, with `info=collective_subscript` for subscripts.
    ///
    /// §246
    ///
    /// [`type`]: crate::memory::Memory::type_
    /// [`value`]: crate::memory::Memory::value
    pub fn flush_variable(
        &mut self,
        mut p: Pointer,
        mut t: Pointer,
        mut discard_suffixes: bool,
    ) -> Result<(), Exit> {
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut n: i32 = 0;
        while t != MEM_MIN {
            if self.memory.type_(p) != STRUCTURED {
                return Ok(());
            }
            n = self.memory.info(t).0;
            t = self.memory.link(t);
            if n == COLLECTIVE_SUBSCRIPT {
                r = p + 1;
                q = self.memory.link(r);
                while self.memory.name_type(q) == SUBSCR {
                    self.flush_variable(q, t, discard_suffixes)?;
                    if t == MEM_MIN {
                        if self.memory.type_(q) == STRUCTURED {
                            r = q;
                        } else {
                            self.memory.set_link(r, self.memory.link(q));
                            self.memory.free_node(q, SUBSCR_NODE_SIZE);
                        };
                    } else {
                        r = q;
                    };
                    q = self.memory.link(r);
                }
            }
            p = self.memory.attr_head(p);
            loop {
                r = p;
                p = self.memory.link(p);
                if self.memory.attr_loc(p) >= n {
                    break;
                }
            };
            if self.memory.attr_loc(p) != n {
                return Ok(());
            }
        }
        if discard_suffixes {
            self.flush_below_variable(p)?;
        } else {
            if self.memory.type_(p) == STRUCTURED {
                p = self.memory.attr_head(p);
            }
            self.recycle_value(p)?;
        };
        Ok(())
    }

    /// The `clear_symbol` routine is used when we want to redefine the equivalent
    /// of a symbolic token. It must remove any variable structure or macro
    /// definition that is currently attached to that symbol. If the `saving`
    /// parameter is true, a subsidiary structure is saved instead of destroyed.
    ///
    /// §249
    pub fn clear_symbol(
        &mut self,
        mut p: Pointer,
        mut saving: bool,
    ) -> Result<(), Exit> {
        let mut q: Pointer = Pointer(0);
        q = self.symbols.equiv(p);
        match CurCmd(self.symbols.eq_type(p).0 % OUTER_TAG) {
            DEFINED_MACRO
            | CurCmd(SECONDARY_PRIMARY_MACRO)
            | CurCmd(TERTIARY_SECONDARY_MACRO)
            | CurCmd(EXPRESSION_TERTIARY_MACRO) => {
                if !saving {
                    self.delete_mac_ref(q)?;
                }
            }
            TAG_TOKEN => {
                if q != MEM_MIN {
                    if saving {
                        self.memory.set_name_type(q, SAVED_ROOT);
                    } else {
                        self.flush_below_variable(q)?;
                        self.memory.free_node(q, VALUE_NODE_SIZE);
                    };
                }
            }
            _ => {}
        };
        self.symbols.eqtb[(p.0 - 1) as usize] = self.symbols.eqtb[2368];
        Ok(())
    }
}
