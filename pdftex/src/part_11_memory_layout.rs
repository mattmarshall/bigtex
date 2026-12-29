//! Part 11: Memory layout
//!
//! # §186
//!
//! Some areas of `mem` are dedicated to fixed usage, since static allocation is
//! more efficient than dynamic allocation when we can get away with it. For
//! example, locations `mem_bot` to `mem_bot+3` are always used to store the
//! specification for glue that is ‘`0pt plus 0pt minus 0pt`’. The
//! following macro definitions accomplish the static allocation by giving
//! symbolic names to the fixed positions. Static variable-size nodes appear
//! in locations `mem_bot` through `lo_mem_stat_max`, and static single-word nodes
//! appear in locations `hi_mem_stat_min` through `mem_top`, inclusive. It is
//! harmless to let `lig_trick` and `garbage` share the same location of `mem`.
//!
//! # §187
//!
//! The following code gets `mem` off to a good start, when TeX is
//! initializing itself the slow way.
//!
//! # §189
//!
//! If TeX is extended improperly, the `mem` array might get screwed up.
//! For example, some pointers might be wrong, or some “dead” nodes might not
//! have been freed when the last reference to them disappeared. Procedures
//! `check_mem` and `search_mem` are available to help diagnose such
//! problems. These procedures make use of two arrays called `free` and
//! `was_free` that are present only if TeX’s debugging routines have
//! been included. (You may want to decrease the size of `mem` while you
//! are debugging.)
//!
//! # §191
//!
//! Procedure `check_mem` makes sure that the available space lists of
//! `mem` are well formed, and it optionally prints out all locations
//! that are reserved now but were free the last time this procedure was called.
//!
//! # §196
//!
//! The `search_mem` procedure attempts to answer the question “Who points
//! to node `p`?” In doing so, it fetches `link` and `info` fields of `mem`
//! that might not be of type `two_halves`. Strictly speaking, this is
//! undefined in Pascal, and it can lead to “false drops” (words that seem to
//! point to `p` purely by coincidence). But for debugging purposes, we want
//! to rule out the places that do *not* point to `p`, so a few false
//! drops are tolerable.
/// The number of one-word nodes always present.
///
/// §186
pub const HI_MEM_STAT_USAGE: i32 = 15;
