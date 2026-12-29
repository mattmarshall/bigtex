//! Part 9: Dynamic memory allocation
//!
//! # §139
//!
//! The TeX system does nearly all of its own memory allocation, so that it
//! can readily be transported into environments that do not have automatic
//! facilities for strings, garbage collection, etc., and so that it can be in
//! control of what error messages the user receives. The dynamic storage
//! requirements of TeX are handled by providing a large array `mem` in
//! which consecutive blocks of words are used as nodes by the TeX routines.
//!
//! Pointer variables are indices into this array, or into another array
//! called `eqtb` that will be explained later. A pointer variable might
//! also be a special flag that lies outside the bounds of `mem`, so we
//! allow pointers to assume any `halfword` value. The minimum halfword
//! value represents a null pointer. TeX does not assume that `mem[null]` exists.
//!
//! # §140
//!
//! The `mem` array is divided into two regions that are allocated separately,
//! but the dividing line between these two regions is not fixed; they grow
//! together until finding their “natural” size in a particular job.
//! Locations less than or equal to `lo_mem_max` are used for storing
//! variable-length records consisting of two or more words each. This region
//! is maintained using an algorithm similar to the one described in exercise
//! 2.5–19 of *The Art of Computer Programming*. However, no size field
//! appears in the allocated nodes; the program is responsible for knowing the
//! relevant size when a node is freed. Locations greater than or equal to
//! `hi_mem_min` are used for storing one-word records; a conventional
//! `AVAIL` stack is used for allocation in this region.
//!
//! Locations of `mem` between `mem_bot` and `mem_top` may be dumped as part
//! of preloaded format files, by the `INITEX` preprocessor.
//! Production versions of TeX may extend the memory at both ends in order to
//! provide more space; locations between `mem_min` and `mem_bot` are always
//! used for variable-size nodes, and locations between `mem_top` and `mem_max`
//! are always used for single-word nodes.
//!
//! The key pointers that govern `mem` allocation have a prescribed order:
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
//! # §141
//!
//! In order to study the memory requirements of particular applications, it
//! is possible to prepare a version of TeX that keeps track of current and
//! maximum memory usage. When code between the delimiters `stat` `…`
//! `tats` is not “commented out,” TeX will run a bit slower but it will
//! report these statistics when `tracing_stats` is sufficiently large.
//!
//! # §142
//!
//! Let’s consider the one-word memory region first, since it’s the
//! simplest. The pointer variable `mem_end` holds the highest-numbered location
//! of `mem` that has ever been used. The free locations of `mem` that
//! occur between `hi_mem_min` and `mem_end`, inclusive, are of type
//! `two_halves`, and we write `info(p)` and `link(p)` for the `lh`
//! and `rh` fields of `mem[p]` when it is of this type. The single-word
//! free locations form a linked list
//!
//! ~~~text
//! avail, link(avail), link(link(avail)), …
//! ~~~
//!
//! terminated by `null`.
//!
//! # §143
//!
//! If memory is exhausted, it might mean that the user has forgotten
//! a right brace. We will define some procedures later that try to help
//! pinpoint the trouble.
//!
//! # §145
//!
//! Conversely, a one-word node is recycled by calling `free_avail`.
//! This routine is part of TeX’s “inner loop,” so we want it to be fast.
//!
//! # §146
//!
//! There’s also a `fast_get_avail` routine, which saves the procedure-call
//! overhead at the expense of extra programming. This routine is used in
//! the places that would otherwise account for the most calls of `get_avail`.
//!
//! # §148
//!
//! The available-space list that keeps track of the variable-size portion
//! of `mem` is a nonempty, doubly-linked circular list of empty nodes,
//! pointed to by the roving pointer `rover`.
//!
//! Each empty node has size 2 or more; the first word contains the special
//! value `max_halfword` in its `link` field and the size in its `info` field;
//! the second word contains the two pointers for double linking.
//!
//! Each nonempty node also has size 2 or more. Its first word is of type
//! `two_halves`, and its `link` field is never equal to `max_halfword`.
//! Otherwise there is complete flexibility with respect to the contents
//! of its other fields and its other words.
//!
//! (We require `mem_max<max_halfword` because terrible things can happen
//! when `max_halfword` appears in the `link` field of a nonempty node.)
//!
//! # §150
//!
//! The lower part of `mem` grows by 1000 words at a time, unless
//! we are very close to going under. When it grows, we simply link
//! a new node into the available-space list. This method of controlled
//! growth helps to keep the `mem` usage consecutive when TeX is
//! implemented on “virtual memory” systems.
//!
//! # §151
//!
//! Empirical tests show that the routine in this section performs a
//! node-merging operation about 0.75 times per allocation, on the average,
//! after which it finds that `r>p+1` about 95% of the time.
//!
//! # §153
//!
//! Here we delete node `p` from the ring, and let `rover` rove around.
//!
//! # §156
//!
//! The following `while` loop is guaranteed to
//! terminate, since the list that starts at
//! `rover` ends with `max_halfword` during the sorting procedure.
use super::*;
impl Tex {
    /// The `link` field of a memory word.
    ///
    /// §142
    pub fn link(&self, p: i32) -> i32 {
        self.mem[p as usize].hh_rh()
    }
    /// The `link` field of a memory word.
    ///
    /// §142
    pub fn set_link(&mut self, p: i32, v: i32) {
        self.mem[p as usize].set_hh_rh(v);
    }
    /// The `info` field of a memory word.
    ///
    /// §142
    pub fn info(&self, p: i32) -> i32 {
        self.mem[p as usize].hh_lh()
    }
    /// The `info` field of a memory word.
    ///
    /// §142
    pub fn set_info(&mut self, p: i32, v: i32) {
        self.mem[p as usize].set_hh_lh(v);
    }
    /// Tests for empty node.
    ///
    /// §148
    pub fn is_empty(&self, p: i32) -> bool {
        self.link(p) == 268435455
    }
    /// Left link in doubly-linked list of empty nodes.
    ///
    /// §148
    pub fn llink(&self, p: i32) -> i32 {
        self.info(p + 1)
    }
    /// Left link in doubly-linked list of empty nodes.
    ///
    /// §148
    pub fn set_llink(&mut self, p: i32, v: i32) {
        self.set_info(p + 1, v);
    }
    /// Right link in doubly-linked list of empty nodes.
    ///
    /// §148
    pub fn rlink(&self, p: i32) -> i32 {
        self.link(p + 1)
    }
    /// Right link in doubly-linked list of empty nodes.
    ///
    /// §148
    pub fn set_rlink(&mut self, p: i32, v: i32) {
        self.set_link(p + 1, v);
    }
    /// Single-word node allocation.
    ///
    /// The function `get_avail` returns a pointer to a new one-word node whose
    /// `link` field is null. However, TeX will halt if there is no more room left.
    ///
    /// If the available-space list is empty, i.e., if `avail=null`,
    /// we try first to increase `mem_end`. If that cannot be done, i.e., if
    /// `mem_end=mem_max`, we try to decrease `hi_mem_min`. If that cannot be
    /// done, i.e., if `hi_mem_min=lo_mem_max+1`, we have to quit.
    ///
    /// §144
    pub fn get_avail(&mut self) -> i32 {
        let mut ret: i32 = 0;
        let mut p: i32 = 0;
        p = self.avail;
        if p != 0 {
            self.avail = self.link(self.avail);
        } else if self.mem_end < MEM_MAX {
            self.mem_end += 1;
            p = self.mem_end;
        } else {
            self.hi_mem_min -= 1;
            p = self.hi_mem_min;
            if self.hi_mem_min <= self.lo_mem_max {
                self.runaway();
                self.overflow(306, MEM_MAX + 1 - MEM_MIN);
            }
        };
        self.set_link(p, 0);
        self.dyn_used += 1;
        ret = p;
        ret
    }
    /// Makes list of single-word nodes available.
    ///
    /// The procedure `flush_list(p)` frees an entire linked list of
    /// one-word nodes that starts at position `p`.
    ///
    /// §147
    pub fn flush_list(&mut self, mut p: i32) {
        let mut q: i32 = 0;
        let mut r: i32 = 0;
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
    /// Variable-size node allocation.
    ///
    /// A call to `get_node` with argument `s` returns a pointer to a new node
    /// of size `s`, which must be 2 or more. The `link` field of the first word
    /// of this new node is set to null. An overflow stop occurs if no suitable
    /// space exists.
    ///
    /// If `get_node` is called with `s=2^30`, it simply merges adjacent free
    /// areas and returns the value `max_halfword`.
    ///
    /// §149
    pub fn get_node(&mut self, mut s: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        let mut t: i32 = 0;
        'l40: {
            'l20_loop: loop {
                p = self.rover;
                loop {
                    q = p + self.info(p);
                    while self.is_empty(q) {
                        t = self.rlink(q);
                        if q == self.rover {
                            self.rover = t;
                        }
                        self.set_llink(t, self.llink(q));
                        self.set_rlink(self.llink(q), t);
                        q += self.info(q);
                    }
                    r = q - s;
                    if r > p + 1 {
                        self.set_info(p, r - p);
                        self.rover = p;
                        break 'l40;
                    }
                    if r == p {
                        if self.rlink(p) != p {
                            self.rover = self.rlink(p);
                            t = self.llink(p);
                            self.set_llink(self.rover, t);
                            self.set_rlink(t, self.rover);
                            break 'l40;
                        }
                    }
                    self.set_info(p, q - p);
                    p = self.rlink(p);
                    if p == self.rover {
                        break;
                    }
                };
                if s == 1073741824 {
                    ret = 268435455;
                    return ret;
                }
                if self.lo_mem_max + 2 < self.hi_mem_min {
                    if self.lo_mem_max + 2 <= 268435455 {
                        if self.hi_mem_min - self.lo_mem_max >= 1998 {
                            t = self.lo_mem_max + 1000;
                        } else {
                            t = self.lo_mem_max + 1
                                + (self.hi_mem_min - self.lo_mem_max) / 2;
                        };
                        p = self.llink(self.rover);
                        q = self.lo_mem_max;
                        self.set_rlink(p, q);
                        self.set_llink(self.rover, q);
                        if t > 268435455 {
                            t = 268435455;
                        }
                        self.set_rlink(q, self.rover);
                        self.set_llink(q, p);
                        self.set_link(q, 268435455);
                        self.set_info(q, t - self.lo_mem_max);
                        self.lo_mem_max = t;
                        self.set_link(self.lo_mem_max, 0);
                        self.set_info(self.lo_mem_max, 0);
                        self.rover = q;
                        continue 'l20_loop;
                    }
                }
                self.overflow(306, MEM_MAX + 1 - MEM_MIN);
                break 'l20_loop;
            };
        };
        self.set_link(r, 0);
        self.var_used += s;
        ret = r;
        ret
    }
    /// Variable-size node liberation.
    ///
    /// Conversely, when some variable-size node `p` of size `s` is no longer needed,
    /// the operation `free_node(p,s)` will make its words available, by inserting
    /// `p` as a new empty node just before where `rover` now points.
    ///
    /// §154
    pub fn free_node(&mut self, mut p: i32, mut s: i32) {
        let mut q: i32 = 0;
        self.set_info(p, s);
        self.set_link(p, 268435455);
        q = self.llink(self.rover);
        self.set_llink(p, q);
        self.set_rlink(p, self.rover);
        self.set_llink(self.rover, p);
        self.set_rlink(q, p);
        self.var_used -= s;
    }
    /// Sorts the available variable-size nodes by location.
    ///
    /// Just before `INITEX` writes out the memory, it sorts the doubly linked
    /// available space list. The list is probably very short at such times, so a
    /// simple insertion sort is used. The smallest available location will be
    /// pointed to by `rover`, the next-smallest by `rlink(rover)`, etc.
    ///
    /// §155
    pub fn sort_avail(&mut self) {
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        let mut old_rover: i32 = 0;
        p = self.get_node(1073741824);
        p = self.rlink(self.rover);
        self.set_rlink(self.rover, 268435455);
        old_rover = self.rover;
        while p != old_rover {
            if p < self.rover {
                q = p;
                p = self.rlink(q);
                self.set_rlink(q, self.rover);
                self.rover = q;
            } else {
                q = self.rover;
                while self.rlink(q) < p {
                    q = self.rlink(q);
                }
                r = self.rlink(p);
                self.set_rlink(p, self.rlink(q));
                self.set_rlink(q, p);
                p = r;
            };
        }
        p = self.rover;
        while self.rlink(p) != 268435455 {
            self.set_llink(self.rlink(p), p);
            p = self.rlink(p);
        }
        self.set_rlink(p, self.rover);
        self.set_llink(self.rover, p);
    }
}
