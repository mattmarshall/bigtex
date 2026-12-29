//! Part 11: Memory layout
//!
//! # §175
//!
//! Some areas of `mem` are dedicated to fixed usage, since static allocation is
//! more efficient than dynamic allocation when we can get away with it. For
//! example, locations `mem_min` to `mem_min+2` are always used to store the
//! specification for null pen coordinates that are ‘`(0,0)`’. The
//! following macro definitions accomplish the static allocation by giving
//! symbolic names to the fixed positions. Static variable-size nodes appear
//! in locations `mem_min` through `lo_mem_stat_max`, and static single-word nodes
//! appear in locations `hi_mem_stat_min` through `mem_top`, inclusive.
//!
//! # §176
//!
//! The following code gets the dynamic part of `mem` off to a good start,
//! when METAFONT is initializing itself the slow way.
//!
//! # §178
//!
//! If METAFONT is extended improperly, the `mem` array might get screwed up.
//! For example, some pointers might be wrong, or some “dead” nodes might not
//! have been freed when the last reference to them disappeared. Procedures
//! `check_mem` and `search_mem` are available to help diagnose such
//! problems. These procedures make use of two arrays called `free` and
//! `was_free` that are present only if METAFONT’s debugging routines have
//! been included. (You may want to decrease the size of `mem` while you
//! are debugging.)
//!
//! # §180
//!
//! Procedure `check_mem` makes sure that the available space lists of
//! `mem` are well formed, and it optionally prints out all locations
//! that are reserved now but were free the last time this procedure was called.
//!
//! # §185
//!
//! The `search_mem` procedure attempts to answer the question “Who points
//! to node `p`?” In doing so, it fetches `link` and `info` fields of `mem`
//! that might not be of type `two_halves`. Strictly speaking, this is
//! undefined in Pascal, and it can lead to “false drops” (words that seem to
//! point to `p` purely by coincidence). But for debugging purposes, we want
//! to rule out the places that do *not* point to `p`, so a few false
//! drops are tolerable.
use super::*;
impl Mf {
    /// Makes list of single-word nodes available.
    ///
    /// The procedure `flush_list(p)` frees an entire linked list of one-word
    /// nodes that starts at a given position, until coming to `sentinel` or a
    /// pointer that is not in the one-word region. Another procedure,
    /// `flush_node_list`, frees an entire linked list of one-word and two-word
    /// nodes, until coming to a `null` pointer.
    ///
    /// §177
    pub fn flush_list(&mut self, mut p: i32) {
        let mut q: i32 = 0;
        let mut r: i32 = 0;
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
    pub fn flush_node_list(&mut self, mut p: i32) {
        let mut q: i32 = 0;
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
