//! Dynamic memory: the array [`mem`] and its allocation.
//!
//! Methods of [`Tex`]:
//!
//! - [`get_avail`](crate::Tex::get_avail): Single-word node allocation.
//! - [`get_node`](crate::Tex::get_node): Variable-size node allocation.
//! - [`sort_avail`](crate::Tex::sort_avail): Sorts the available variable-size nodes by location.
//!
//! # Dynamic memory allocation
//!
//! Part 9 of the book, §139 to §156.
//!
//! ## §139
//!
//! The TeX system does nearly all of its own memory allocation, so that it
//! can readily be transported into environments that do not have automatic
//! facilities for strings, garbage collection, etc., and so that it can be in
//! control of what error messages the user receives. The dynamic storage
//! requirements of TeX are handled by providing a large array [`mem`] in
//! which consecutive blocks of words are used as nodes by the TeX routines.
//!
//! Pointer variables are indices into this array, or into another array
//! called [`eqtb`] that will be explained later. A pointer variable might
//! also be a special flag that lies outside the bounds of [`mem`], so we
//! allow pointers to assume any `halfword` value. The minimum halfword
//! value represents a null pointer. TeX does not assume that `mem[null]` exists.
//!
//! ## §140
//!
//! The [`mem`] array is divided into two regions that are allocated separately,
//! but the dividing line between these two regions is not fixed; they grow
//! together until finding their “natural” size in a particular job.
//! Locations less than or equal to [`lo_mem_max`] are used for storing
//! variable-length records consisting of two or more words each. This region
//! is maintained using an algorithm similar to the one described in exercise
//! 2.5–19 of *The Art of Computer Programming*. However, no size field
//! appears in the allocated nodes; the program is responsible for knowing the
//! relevant size when a node is freed. Locations greater than or equal to
//! [`hi_mem_min`] are used for storing one-word records; a conventional
//! `AVAIL` stack is used for allocation in this region.
//!
//! Locations of [`mem`] between [`mem_bot`] and `mem_top` may be dumped as part
//! of preloaded format files, by the `INITEX` preprocessor.
//! Production versions of TeX may extend the memory at both ends in order to
//! provide more space; locations between [`mem_min`] and [`mem_bot`] are always
//! used for variable-size nodes, and locations between `mem_top` and [`mem_max`]
//! are always used for single-word nodes.
//!
//! The key pointers that govern [`mem`] allocation have a prescribed order:
//!
//! ~~~text
//! \advance\thickmuskip-2mu
//! \hbox{|null<=mem_min<=mem_bot<lo_mem_max<
//!   hi_mem_min<mem_top<=mem_end<=mem_max|.}
//! ~~~
//!
//! Empirical tests show that the present implementation of TeX tends to
//! spend about 9% of its running time allocating nodes, and about 6%
//! deallocating them after their use.
//!
//! ## §141
//!
//! In order to study the memory requirements of particular applications, it
//! is possible to prepare a version of TeX that keeps track of current and
//! maximum memory usage. When code between the delimiters `stat` `…`
//! `tats` is not “commented out,” TeX will run a bit slower but it will
//! report these statistics when [`tracing_stats`] is sufficiently large.
//!
//! ## §142
//!
//! Let’s consider the one-word memory region first, since it’s the
//! simplest. The pointer variable [`mem_end`] holds the highest-numbered location
//! of [`mem`] that has ever been used. The free locations of [`mem`] that
//! occur between [`hi_mem_min`] and [`mem_end`], inclusive, are of type
//! `two_halves`, and we write [`info(p)`] and [`link(p)`] for the `lh`
//! and `rh` fields of `mem[p]` when it is of this type. The single-word
//! free locations form a linked list
//!
//! ~~~text
//! avail, link(avail), link(link(avail)), …
//! ~~~
//!
//! terminated by `null`.
//!
//! ## §143
//!
//! If memory is exhausted, it might mean that the user has forgotten
//! a right brace. We will define some procedures later that try to help
//! pinpoint the trouble.
//!
//! ## §145
//!
//! Conversely, a one-word node is recycled by calling `free_avail`.
//! This routine is part of TeX’s “inner loop,” so we want it to be fast.
//!
//! ## §146
//!
//! There’s also a `fast_get_avail` routine, which saves the procedure-call
//! overhead at the expense of extra programming. This routine is used in
//! the places that would otherwise account for the most calls of [`get_avail`].
//!
//! ## §148
//!
//! The available-space list that keeps track of the variable-size portion
//! of [`mem`] is a nonempty, doubly-linked circular list of empty nodes,
//! pointed to by the roving pointer [`rover`].
//!
//! Each empty node has size 2 or more; the first word contains the special
//! value `max_halfword` in its [`link`] field and the size in its [`info`] field;
//! the second word contains the two pointers for double linking.
//!
//! Each nonempty node also has size 2 or more. Its first word is of type
//! `two_halves`, and its [`link`] field is never equal to `max_halfword`.
//! Otherwise there is complete flexibility with respect to the contents
//! of its other fields and its other words.
//!
//! (We require `mem_max<max_halfword` because terrible things can happen
//! when `max_halfword` appears in the [`link`] field of a nonempty node.)
//!
//! ## §150
//!
//! The lower part of [`mem`] grows by 1000 words at a time, unless
//! we are very close to going under. When it grows, we simply link
//! a new node into the available-space list. This method of controlled
//! growth helps to keep the [`mem`] usage consecutive when TeX is
//! implemented on “virtual memory” systems.
//!
//! ## §151
//!
//! Empirical tests show that the routine in this section performs a
//! node-merging operation about 0.75 times per allocation, on the average,
//! after which it finds that `r>p+1` about 95% of the time.
//!
//! ## §153
//!
//! Here we delete node `p` from the ring, and let [`rover`] rove around.
//!
//! ## §156
//!
//! The following `while` loop is guaranteed to
//! terminate, since the list that starts at
//! [`rover`] ends with `max_halfword` during the sorting procedure.
//!
//! # Memory layout
//!
//! Part 11 of the book, §186 to §196.
//!
//! ## §186
//!
//! Some areas of [`mem`] are dedicated to fixed usage, since static allocation is
//! more efficient than dynamic allocation when we can get away with it. For
//! example, locations [`mem_bot`] to `mem_bot+3` are always used to store the
//! specification for glue that is ‘`0pt plus 0pt minus 0pt`’. The
//! following macro definitions accomplish the static allocation by giving
//! symbolic names to the fixed positions. Static variable-size nodes appear
//! in locations [`mem_bot`] through `lo_mem_stat_max`, and static single-word nodes
//! appear in locations `hi_mem_stat_min` through `mem_top`, inclusive. It is
//! harmless to let `lig_trick` and `garbage` share the same location of [`mem`].
//!
//! ## §187
//!
//! The following code gets [`mem`] off to a good start, when TeX is
//! initializing itself the slow way.
//!
//! ## §189
//!
//! If TeX is extended improperly, the [`mem`] array might get screwed up.
//! For example, some pointers might be wrong, or some “dead” nodes might not
//! have been freed when the last reference to them disappeared. Procedures
//! `check_mem` and `search_mem` are available to help diagnose such
//! problems. These procedures make use of two arrays called `free` and
//! `was_free` that are present only if TeX’s debugging routines have
//! been included. (You may want to decrease the size of [`mem`] while you
//! are debugging.)
//!
//! ## §191
//!
//! Procedure `check_mem` makes sure that the available space lists of
//! [`mem`] are well formed, and it optionally prints out all locations
//! that are reserved now but were free the last time this procedure was called.
//!
//! ## §196
//!
//! The `search_mem` procedure attempts to answer the question “Who points
//! to node `p`?” In doing so, it fetches [`link`] and [`info`] fields of [`mem`]
//! that might not be of type `two_halves`. Strictly speaking, this is
//! undefined in Pascal, and it can lead to “false drops” (words that seem to
//! point to `p` purely by coincidence). But for debugging purposes, we want
//! to rule out the places that do *not* point to `p`, so a few false
//! drops are tolerable.
//!
//! [`eqtb`]: field@crate::equivalents::Equivalents::eqtb
//! [`get_avail`]: crate::Tex::get_avail
//! [`hi_mem_min`]: field@crate::memory::Memory::hi_mem_min
//! [`info`]: crate::memory::Memory::info
//! [`info(p)`]: crate::memory::Memory::info
//! [`link`]: crate::memory::Memory::link
//! [`link(p)`]: crate::memory::Memory::link
//! [`lo_mem_max`]: field@crate::memory::Memory::lo_mem_max
//! [`mem`]: field@crate::memory::Memory::mem
//! [`mem_bot`]: crate::config::MEM_BOT
//! [`mem_end`]: field@crate::memory::Memory::mem_end
//! [`mem_max`]: crate::config::MEM_MAX
//! [`mem_min`]: crate::config::MEM_MIN
//! [`rover`]: field@crate::memory::Memory::rover
//! [`tracing_stats`]: crate::equivalents::Equivalents::tracing_stats

use crate::Tex;
use crate::config::{MEM_MAX, MEM_MIN};
use crate::strings::StrNumber;
use crate::errors::Exit;
use crate::memory::word::MemoryWord;
use pascal_rt::{boxed, index};

pub mod word;
pub mod nodes;
pub mod lists;
pub mod show;
pub mod tokens;

/// The number of one-word nodes always present.
///
/// §186
pub const HI_MEM_STAT_USAGE: i32 = 15;

/// A flag or a location in `mem` or `eqtb`.
///
/// §139
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Pointer(pub i32);

index!(Pointer);

/// Dynamic memory: the array `mem` and its allocation.
pub struct Memory {
    /// A pointer variable for occasional emergency use.
    ///
    /// §139
    pub temp_ptr: Pointer,
    /// The big dynamic storage area.
    ///
    /// §140
    pub mem: Box<[MemoryWord]>,
    /// The largest location of variable-size memory in use.
    ///
    /// §140
    pub lo_mem_max: Pointer,
    /// The smallest location of one-word memory in use.
    ///
    /// §140
    pub hi_mem_min: Pointer,
    /// How much memory is in use.
    ///
    /// §141
    pub var_used: i32,
    /// How much memory is in use.
    ///
    /// §141
    pub dyn_used: i32,
    /// Head of the list of available one-word nodes.
    ///
    /// §142
    pub avail: Pointer,
    /// The last one-word node used in [`mem`].
    ///
    /// §142
    ///
    /// [`mem`]: field@crate::memory::Memory::mem
    pub mem_end: Pointer,
    /// Points to some node in the list of empties.
    ///
    /// §148
    pub rover: Pointer,
}

impl Default for Memory {
    fn default() -> Self {
        Memory {
            temp_ptr: Pointer(0),
            mem: boxed(5000000),
            lo_mem_max: Pointer(0),
            hi_mem_min: Pointer(0),
            var_used: 0,
            dyn_used: 0,
            avail: Pointer(0),
            mem_end: Pointer(0),
            rover: Pointer(0),
        }
    }
}

impl Memory {
    /// The `link` field of a memory word.
    ///
    /// §142
    pub fn link(&self, p: Pointer) -> Pointer {
        Pointer(self.mem[p.index()].hh_rh())
    }

    /// The [`link`] field of a memory word.
    ///
    /// §142
    ///
    /// [`link`]: crate::memory::Memory::link
    pub fn set_link(&mut self, p: Pointer, v: Pointer) {
        self.mem[p.index()].set_hh_rh(v.0);
    }

    /// The `info` field of a memory word.
    ///
    /// §142
    pub fn info(&self, p: Pointer) -> i32 {
        self.mem[p.index()].hh_lh()
    }

    /// The [`info`] field of a memory word.
    ///
    /// §142
    ///
    /// [`info`]: crate::memory::Memory::info
    pub fn set_info(&mut self, p: Pointer, v: i32) {
        self.mem[p.index()].set_hh_lh(v);
    }

    /// Tests for empty node.
    ///
    /// §148
    pub fn is_empty(&self, p: Pointer) -> bool {
        self.link(p) == 268435455
    }

    /// Left link in doubly-linked list of empty nodes.
    ///
    /// §148
    pub fn llink(&self, p: Pointer) -> Pointer {
        Pointer(self.info(p + 1))
    }

    /// Left link in doubly-linked list of empty nodes.
    ///
    /// §148
    pub fn set_llink(&mut self, p: Pointer, v: Pointer) {
        self.set_info(p + 1, v.0);
    }

    /// Right link in doubly-linked list of empty nodes.
    ///
    /// §148
    pub fn rlink(&self, p: Pointer) -> Pointer {
        self.link(p + 1)
    }

    /// Right link in doubly-linked list of empty nodes.
    ///
    /// §148
    pub fn set_rlink(&mut self, p: Pointer, v: Pointer) {
        self.set_link(p + 1, v);
    }

    /// Makes list of single-word nodes available.
    ///
    /// The procedure `flush_list(p)` frees an entire linked list of
    /// one-word nodes that starts at position `p`.
    ///
    /// §147
    pub fn flush_list(&mut self, mut p: Pointer) {
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        if p != 0 {
            r = p;
            loop {
                q = r;
                r = self.link(r);
                self.dyn_used -= 1;
                if r == 0 {
                    break;
                }
            };
            self.set_link(q, self.avail);
            self.avail = p;
        }
    }

    /// Variable-size node liberation.
    ///
    /// Conversely, when some variable-size node `p` of size `s` is no longer needed,
    /// the operation `free_node(p,s)` will make its words available, by inserting
    /// `p` as a new empty node just before where [`rover`] now points.
    ///
    /// §154
    ///
    /// [`rover`]: field@crate::memory::Memory::rover
    pub fn free_node(&mut self, mut p: Pointer, mut s: i32) {
        let mut q: Pointer = Pointer(0);
        self.set_info(p, s);
        self.set_link(p, Pointer(268435455));
        q = self.llink(self.rover);
        self.set_llink(p, q);
        self.set_rlink(p, self.rover);
        self.set_llink(self.rover, p);
        self.set_rlink(q, p);
        self.var_used -= s;
    }
}

/// # Dynamic memory: the array `mem` and its allocation
///
/// See [`memory`](crate::memory).
impl Tex {
    /// Single-word node allocation.
    ///
    /// The function `get_avail` returns a pointer to a new one-word node whose
    /// [`link`] field is null. However, TeX will halt if there is no more room left.
    ///
    /// If the available-space list is empty, i.e., if `avail=null`,
    /// we try first to increase [`mem_end`]. If that cannot be done, i.e., if
    /// `mem_end=mem_max`, we try to decrease [`hi_mem_min`]. If that cannot be
    /// done, i.e., if `hi_mem_min=lo_mem_max+1`, we have to quit.
    ///
    /// §144
    ///
    /// [`hi_mem_min`]: field@crate::memory::Memory::hi_mem_min
    /// [`link`]: crate::memory::Memory::link
    /// [`mem_end`]: field@crate::memory::Memory::mem_end
    pub fn get_avail(&mut self) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        p = self.memory.avail;
        if p != 0 {
            self.memory.avail = self.memory.link(self.memory.avail);
        } else if self.memory.mem_end < MEM_MAX {
            self.memory.mem_end += 1;
            p = self.memory.mem_end;
        } else {
            self.memory.hi_mem_min -= 1;
            p = self.memory.hi_mem_min;
            if self.memory.hi_mem_min <= self.memory.lo_mem_max {
                self.runaway();
                return Err(Exit::Overflow(StrNumber(306), MEM_MAX + 1 - MEM_MIN));
            }
        };
        self.memory.set_link(p, Pointer(0));
        self.memory.dyn_used += 1;
        ret = p;
        Ok(ret)
    }

    /// Variable-size node allocation.
    ///
    /// A call to `get_node` with argument `s` returns a pointer to a new node
    /// of size `s`, which must be 2 or more. The [`link`] field of the first word
    /// of this new node is set to null. An overflow stop occurs if no suitable
    /// space exists.
    ///
    /// If `get_node` is called with `s=2^30`, it simply merges adjacent free
    /// areas and returns the value `max_halfword`.
    ///
    /// §149
    ///
    /// [`link`]: crate::memory::Memory::link
    pub fn get_node(&mut self, mut s: i32) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: i32 = 0;
        let mut t: i32 = 0;
        'l40: {
            'l20_loop: loop {
                p = self.memory.rover;
                loop {
                    q = p + self.memory.info(p);
                    while self.memory.is_empty(q) {
                        t = self.memory.rlink(q).0;
                        if q == self.memory.rover {
                            self.memory.rover = Pointer(t);
                        }
                        self.memory.set_llink(Pointer(t), self.memory.llink(q));
                        self.memory.set_rlink(self.memory.llink(q), Pointer(t));
                        q += self.memory.info(q);
                    }
                    r = (q - s).0;
                    if r > (p + 1).0 {
                        self.memory.set_info(p, r - p.0);
                        self.memory.rover = p;
                        break 'l40;
                    }
                    if r == p.0 {
                        if self.memory.rlink(p) != p {
                            self.memory.rover = self.memory.rlink(p);
                            t = self.memory.llink(p).0;
                            self.memory.set_llink(self.memory.rover, Pointer(t));
                            self.memory.set_rlink(Pointer(t), self.memory.rover);
                            break 'l40;
                        }
                    }
                    self.memory.set_info(p, q - p);
                    p = self.memory.rlink(p);
                    if p == self.memory.rover {
                        break;
                    }
                };
                if s == 1073741824 {
                    ret = Pointer(268435455);
                    return Ok(ret);
                }
                if self.memory.lo_mem_max + 2 < self.memory.hi_mem_min {
                    if self.memory.lo_mem_max + 2 <= 268435455 {
                        if self.memory.hi_mem_min - self.memory.lo_mem_max >= 1998 {
                            t = (self.memory.lo_mem_max + 1000).0;
                        } else {
                            t = (self.memory.lo_mem_max + 1
                                + (self.memory.hi_mem_min - self.memory.lo_mem_max) / 2)
                                .0;
                        };
                        p = self.memory.llink(self.memory.rover);
                        q = self.memory.lo_mem_max;
                        self.memory.set_rlink(p, q);
                        self.memory.set_llink(self.memory.rover, q);
                        if t > 268435455 {
                            t = 268435455;
                        }
                        self.memory.set_rlink(q, self.memory.rover);
                        self.memory.set_llink(q, p);
                        self.memory.set_link(q, Pointer(268435455));
                        self.memory.set_info(q, t - self.memory.lo_mem_max.0);
                        self.memory.lo_mem_max = Pointer(t);
                        self.memory.set_link(self.memory.lo_mem_max, Pointer(0));
                        self.memory.set_info(self.memory.lo_mem_max, 0);
                        self.memory.rover = q;
                        continue 'l20_loop;
                    }
                }
                self.overflow(StrNumber(306), MEM_MAX + 1 - MEM_MIN)?;
                break 'l20_loop;
            };
        };
        self.memory.set_link(Pointer(r), Pointer(0));
        self.memory.var_used += s;
        ret = Pointer(r);
        Ok(ret)
    }

    /// Sorts the available variable-size nodes by location.
    ///
    /// Just before `INITEX` writes out the memory, it sorts the doubly linked
    /// available space list. The list is probably very short at such times, so a
    /// simple insertion sort is used. The smallest available location will be
    /// pointed to by [`rover`], the next-smallest by [`rlink(rover)`], etc.
    ///
    /// §155
    ///
    /// [`rlink(rover)`]: crate::memory::Memory::rlink
    /// [`rover`]: field@crate::memory::Memory::rover
    pub fn sort_avail(&mut self) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut old_rover: Pointer = Pointer(0);
        p = self.get_node(1073741824)?;
        p = self.memory.rlink(self.memory.rover);
        self.memory.set_rlink(self.memory.rover, Pointer(268435455));
        old_rover = self.memory.rover;
        while p != old_rover {
            if p < self.memory.rover {
                q = p;
                p = self.memory.rlink(q);
                self.memory.set_rlink(q, self.memory.rover);
                self.memory.rover = q;
            } else {
                q = self.memory.rover;
                while self.memory.rlink(q) < p {
                    q = self.memory.rlink(q);
                }
                r = self.memory.rlink(p);
                self.memory.set_rlink(p, self.memory.rlink(q));
                self.memory.set_rlink(q, p);
                p = r;
            };
        }
        p = self.memory.rover;
        while self.memory.rlink(p) != 268435455 {
            self.memory.set_llink(self.memory.rlink(p), p);
            p = self.memory.rlink(p);
        }
        self.memory.set_rlink(p, self.memory.rover);
        self.memory.set_llink(self.memory.rover, p);
        Ok(())
    }
}
