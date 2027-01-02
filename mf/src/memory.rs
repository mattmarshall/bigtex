//! Dynamic memory: the array [`mem`] and its allocation.
//!
//! Methods of [`Mf`]:
//!
//! - [`get_avail`](crate::Mf::get_avail): Single-word node allocation.
//! - [`get_node`](crate::Mf::get_node): Variable-size node allocation.
//! - [`sort_avail`](crate::Mf::sort_avail): Sorts the available variable-size nodes by location.
//!
//! # Dynamic memory allocation
//!
//! Part 10 of the book, §158 to §174.
//!
//! ## §158
//!
//! The METAFONT system does nearly all of its own memory allocation, so that it
//! can readily be transported into environments that do not have automatic
//! facilities for strings, garbage collection, etc., and so that it can be in
//! control of what error messages the user receives. The dynamic storage
//! requirements of METAFONT are handled by providing a large array [`mem`] in
//! which consecutive blocks of words are used as nodes by the METAFONT routines.
//!
//! Pointer variables are indices into this array, or into another array
//! called [`eqtb`] that will be explained later. A pointer variable might
//! also be a special flag that lies outside the bounds of [`mem`], so we
//! allow pointers to assume any `halfword` value. The minimum memory
//! index represents a null pointer.
//!
//! ## §159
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
//! Locations of [`mem`] between [`mem_min`] and `mem_top` may be dumped as part
//! of preloaded base files, by the `INIMF` preprocessor.
//! Production versions of METAFONT may extend the memory at the top end in order to
//! provide more space; these locations, between `mem_top` and [`mem_max`],
//! are always used for single-word nodes.
//!
//! The key pointers that govern [`mem`] allocation have a prescribed order:
//!
//! ~~~text
//! null=mem_min<lo_mem_max<hi_mem_min<mem_top<=mem_end<=mem_max.
//! ~~~
//!
//! ## §160
//!
//! Users who wish to study the memory requirements of specific applications can
//! use optional special features that keep track of current and
//! maximum memory usage. When code between the delimiters `stat` `…`
//! `tats` is not “commented out,” METAFONT will run a bit slower but it will
//! report these statistics when [`tracing_stats`] is positive.
//!
//! ## §161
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
//! ## §162
//!
//! If one-word memory is exhausted, it might mean that the user has forgotten
//! a token like ‘`enddef`’ or ‘`endfor`’. We will define some procedures
//! later that try to help pinpoint the trouble.
//!
//! ## §164
//!
//! Conversely, a one-word node is recycled by calling `free_avail`.
//!
//! ## §165
//!
//! There’s also a `fast_get_avail` routine, which saves the procedure-call
//! overhead at the expense of extra programming. This macro is used in
//! the places that would otherwise account for the most calls of [`get_avail`].
//!
//! ## §166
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
//! ## §168
//!
//! The lower part of [`mem`] grows by 1000 words at a time, unless
//! we are very close to going under. When it grows, we simply link
//! a new node into the available-space list. This method of controlled
//! growth helps to keep the [`mem`] usage consecutive when METAFONT is
//! implemented on “virtual memory” systems.
//!
//! ## §171
//!
//! Here we delete node `p` from the ring, and let [`rover`] rove around.
//!
//! ## §174
//!
//! The following `while` loop is guaranteed to
//! terminate, since the list that starts at
//! [`rover`] ends with `max_halfword` during the sorting procedure.
//!
//! # Memory layout
//!
//! Part 11 of the book, §175 to §185.
//!
//! ## §175
//!
//! Some areas of [`mem`] are dedicated to fixed usage, since static allocation is
//! more efficient than dynamic allocation when we can get away with it. For
//! example, locations [`mem_min`] to `mem_min+2` are always used to store the
//! specification for null pen coordinates that are ‘`(0,0)`’. The
//! following macro definitions accomplish the static allocation by giving
//! symbolic names to the fixed positions. Static variable-size nodes appear
//! in locations [`mem_min`] through `lo_mem_stat_max`, and static single-word nodes
//! appear in locations `hi_mem_stat_min` through `mem_top`, inclusive.
//!
//! ## §176
//!
//! The following code gets the dynamic part of [`mem`] off to a good start,
//! when METAFONT is initializing itself the slow way.
//!
//! ## §178
//!
//! If METAFONT is extended improperly, the [`mem`] array might get screwed up.
//! For example, some pointers might be wrong, or some “dead” nodes might not
//! have been freed when the last reference to them disappeared. Procedures
//! `check_mem` and `search_mem` are available to help diagnose such
//! problems. These procedures make use of two arrays called `free` and
//! `was_free` that are present only if METAFONT’s debugging routines have
//! been included. (You may want to decrease the size of [`mem`] while you
//! are debugging.)
//!
//! ## §180
//!
//! Procedure `check_mem` makes sure that the available space lists of
//! [`mem`] are well formed, and it optionally prints out all locations
//! that are reserved now but were free the last time this procedure was called.
//!
//! ## §185
//!
//! The `search_mem` procedure attempts to answer the question “Who points
//! to node `p`?” In doing so, it fetches [`link`] and [`info`] fields of [`mem`]
//! that might not be of type `two_halves`. Strictly speaking, this is
//! undefined in Pascal, and it can lead to “false drops” (words that seem to
//! point to `p` purely by coincidence). But for debugging purposes, we want
//! to rule out the places that do *not* point to `p`, so a few false
//! drops are tolerable.
//!
//! [`eqtb`]: field@crate::symbols::Symbols::eqtb
//! [`get_avail`]: crate::Mf::get_avail
//! [`hi_mem_min`]: field@crate::memory::Memory::hi_mem_min
//! [`info`]: crate::memory::Memory::info
//! [`info(p)`]: crate::memory::Memory::info
//! [`link`]: crate::memory::Memory::link
//! [`link(p)`]: crate::memory::Memory::link
//! [`lo_mem_max`]: field@crate::memory::Memory::lo_mem_max
//! [`mem`]: field@crate::memory::Memory::mem
//! [`mem_end`]: field@crate::memory::Memory::mem_end
//! [`mem_max`]: crate::config::MEM_MAX
//! [`mem_min`]: crate::config::MEM_MIN
//! [`rover`]: field@crate::memory::Memory::rover
//! [`tracing_stats`]: crate::symbols::commands::TRACING_STATS

use crate::Mf;
use crate::config::{MEM_MAX, MEM_MIN};
use crate::errors::Exit;
use crate::memory::word::MemoryWord;
use pascal_rt::{boxed, index};

pub mod word;
pub mod tokens;

/// A flag or a location in `mem` or `eqtb`.
///
/// §158
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Pointer(pub i32);

index!(Pointer);

/// Dynamic memory: the array `mem` and its allocation.
pub struct Memory {
    /// The big dynamic storage area.
    ///
    /// §159
    pub mem: Box<[MemoryWord]>,
    /// The largest location of variable-size memory in use.
    ///
    /// §159
    pub lo_mem_max: Pointer,
    /// The smallest location of one-word memory in use.
    ///
    /// §159
    pub hi_mem_min: Pointer,
    /// How much memory is in use.
    ///
    /// §160
    pub var_used: i32,
    /// How much memory is in use.
    ///
    /// §160
    pub dyn_used: i32,
    /// Head of the list of available one-word nodes.
    ///
    /// §161
    pub avail: Pointer,
    /// The last one-word node used in [`mem`].
    ///
    /// §161
    ///
    /// [`mem`]: field@crate::memory::Memory::mem
    pub mem_end: Pointer,
    /// Points to some node in the list of empties.
    ///
    /// §166
    pub rover: Pointer,
}

impl Default for Memory {
    fn default() -> Self {
        Memory {
            mem: boxed(30001),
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
    /// §161
    pub fn link(&self, p: Pointer) -> Pointer {
        Pointer(self.mem[p.index()].hh.rh as i32)
    }

    /// The [`link`] field of a memory word.
    ///
    /// §161
    ///
    /// [`link`]: crate::memory::Memory::link
    pub fn set_link(&mut self, p: Pointer, v: Pointer) {
        self.mem[p.index()].hh.rh = v.0 as u16;
    }

    /// The `info` field of a memory word.
    ///
    /// §161
    pub fn info(&self, p: Pointer) -> Pointer {
        Pointer(self.mem[p.index()].hh.lh as i32)
    }

    /// The [`info`] field of a memory word.
    ///
    /// §161
    ///
    /// [`info`]: crate::memory::Memory::info
    pub fn set_info(&mut self, p: Pointer, v: Pointer) {
        self.mem[p.index()].hh.lh = v.0 as u16;
    }

    /// Tests for empty node.
    ///
    /// §166
    pub fn is_empty(&self, p: Pointer) -> bool {
        self.link(p) == 65535
    }

    /// Left link in doubly-linked list of empty nodes.
    ///
    /// §166
    pub fn llink(&self, p: Pointer) -> Pointer {
        self.info(p + 1)
    }

    /// Left link in doubly-linked list of empty nodes.
    ///
    /// §166
    pub fn set_llink(&mut self, p: Pointer, v: Pointer) {
        self.set_info(p + 1, v);
    }

    /// Right link in doubly-linked list of empty nodes.
    ///
    /// §166
    pub fn rlink(&self, p: Pointer) -> Pointer {
        self.link(p + 1)
    }

    /// Right link in doubly-linked list of empty nodes.
    ///
    /// §166
    pub fn set_rlink(&mut self, p: Pointer, v: Pointer) {
        self.set_link(p + 1, v);
    }

    /// Variable-size node liberation.
    ///
    /// Conversely, when some variable-size node `p` of size `s` is no longer needed,
    /// the operation `free_node(p,s)` will make its words available, by inserting
    /// `p` as a new empty node just before where [`rover`] now points.
    ///
    /// §172
    ///
    /// [`rover`]: field@crate::memory::Memory::rover
    pub fn free_node(&mut self, mut p: Pointer, mut s: i32) {
        let mut q: Pointer = Pointer(0);
        self.set_info(p, Pointer(s));
        self.set_link(p, Pointer(65535));
        q = self.llink(self.rover);
        self.set_llink(p, q);
        self.set_rlink(p, self.rover);
        self.set_llink(self.rover, p);
        self.set_rlink(q, p);
    }

    /// Makes list of single-word nodes available.
    ///
    /// The procedure `flush_list(p)` frees an entire linked list of one-word
    /// nodes that starts at a given position, until coming to `sentinel` or a
    /// pointer that is not in the one-word region. Another procedure,
    /// [`flush_node_list`], frees an entire linked list of one-word and two-word
    /// nodes, until coming to a `null` pointer.
    ///
    /// §177
    ///
    /// [`flush_node_list`]: crate::memory::Memory::flush_node_list
    pub fn flush_list(&mut self, mut p: Pointer) {
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        if p >= self.hi_mem_min {
            if p != 30000 {
                r = p;
                'l30: loop {
                    q = r;
                    r = self.link(r);
                    if r < self.hi_mem_min {
                        break 'l30;
                    }
                    if r == 30000 {
                        break;
                    }
                };
                self.set_link(q, self.avail);
                self.avail = p;
            }
        }
    }

    /// §177
    pub fn flush_node_list(&mut self, mut p: Pointer) {
        let mut q: Pointer = Pointer(0);
        while p != MEM_MIN {
            q = p;
            p = self.link(p);
            if q < self.hi_mem_min {
                self.free_node(q, 2);
            } else {
                self.set_link(q, self.avail);
                self.avail = q;
            };
        }
    }
}

/// # Dynamic memory: the array `mem` and its allocation
///
/// See [`memory`](crate::memory).
impl Mf {
    /// Single-word node allocation.
    ///
    /// The function `get_avail` returns a pointer to a new one-word node whose
    /// [`link`] field is null. However, METAFONT will halt if there is no more room left.
    ///
    /// §163
    ///
    /// [`link`]: crate::memory::Memory::link
    pub fn get_avail(&mut self) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        p = self.memory.avail;
        if p != MEM_MIN {
            self.memory.avail = self.memory.link(self.memory.avail);
        } else if self.memory.mem_end < MEM_MAX {
            self.memory.mem_end += 1;
            p = self.memory.mem_end;
        } else {
            self.memory.hi_mem_min -= 1;
            p = self.memory.hi_mem_min;
            if self.memory.hi_mem_min <= self.memory.lo_mem_max {
                self.runaway()?;
                return Err(Exit::Overflow(316, MEM_MAX + 1));
            }
        };
        self.memory.set_link(p, Pointer(MEM_MIN));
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
    /// §167
    ///
    /// [`link`]: crate::memory::Memory::link
    pub fn get_node(&mut self, mut s: i32) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: i32 = 0;
        let mut t: i32 = 0;
        let mut tt: i32 = 0;
        'l40: {
            'l20_loop: loop {
                p = self.memory.rover;
                loop {
                    q = Pointer(p.0 + self.memory.info(p).0);
                    while self.memory.is_empty(q) {
                        t = self.memory.rlink(q).0;
                        tt = self.memory.llink(q).0;
                        if q == self.memory.rover {
                            self.memory.rover = Pointer(t);
                        }
                        self.memory.set_llink(Pointer(t), Pointer(tt));
                        self.memory.set_rlink(Pointer(tt), Pointer(t));
                        q = Pointer(q.0 + self.memory.info(q).0);
                    }
                    r = (q - s).0;
                    if r > (p + 1).0 {
                        self.memory.set_info(p, Pointer(r - p.0));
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
                    self.memory.set_info(p, Pointer(q - p));
                    p = self.memory.rlink(p);
                    if p == self.memory.rover {
                        break;
                    }
                };
                if s == 1073741824 {
                    ret = Pointer(65535);
                    return Ok(ret);
                }
                if self.memory.lo_mem_max + 2 < self.memory.hi_mem_min {
                    if self.memory.lo_mem_max + 2 <= 65535 {
                        if self.memory.hi_mem_min - self.memory.lo_mem_max >= 1998 {
                            t = (self.memory.lo_mem_max + 1000).0;
                        } else {
                            t = (self.memory.lo_mem_max + 1
                                + (self.memory.hi_mem_min - self.memory.lo_mem_max) / 2)
                                .0;
                        };
                        if t > 65535 {
                            t = 65535;
                        }
                        p = self.memory.llink(self.memory.rover);
                        q = self.memory.lo_mem_max;
                        self.memory.set_rlink(p, q);
                        self.memory.set_llink(self.memory.rover, q);
                        self.memory.set_rlink(q, self.memory.rover);
                        self.memory.set_llink(q, p);
                        self.memory.set_link(q, Pointer(65535));
                        self.memory.set_info(q, Pointer(t - self.memory.lo_mem_max.0));
                        self.memory.lo_mem_max = Pointer(t);
                        self.memory.set_link(self.memory.lo_mem_max, Pointer(MEM_MIN));
                        self.memory.set_info(self.memory.lo_mem_max, Pointer(MEM_MIN));
                        self.memory.rover = q;
                        continue 'l20_loop;
                    }
                }
                self.overflow(316, MEM_MAX + 1)?;
                break 'l20_loop;
            };
        };
        self.memory.set_link(Pointer(r), Pointer(MEM_MIN));
        ret = Pointer(r);
        Ok(ret)
    }

    /// Sorts the available variable-size nodes by location.
    ///
    /// Just before `INIMF` writes out the memory, it sorts the doubly linked
    /// available space list. The list is probably very short at such times, so a
    /// simple insertion sort is used. The smallest available location will be
    /// pointed to by [`rover`], the next-smallest by [`rlink(rover)`], etc.
    ///
    /// §173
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
        self.memory.set_rlink(self.memory.rover, Pointer(65535));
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
        while self.memory.rlink(p) != 65535 {
            self.memory.set_llink(self.memory.rlink(p), p);
            p = self.memory.rlink(p);
        }
        self.memory.set_rlink(p, self.memory.rover);
        self.memory.set_llink(self.memory.rover, p);
        Ok(())
    }
}
