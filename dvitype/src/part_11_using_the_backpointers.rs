//! Part 11: Using the backpointers
//!
//! # §100
//!
//! The routines in this section of the program are brought into play only
//! if `random_reading` is `true` (and only if `out_mode=the_works`).
//! First comes a routine that illustrates how to find the postamble quickly.
//!
//! # §101
//!
//! Note that the last steps of the above code save the locations of the
//! `post` byte and the final `bop`.  We had better declare these global
//! variables, together with two more that we will need shortly.
//!
//! # §102
//!
//! The next little routine shows how the backpointers can be followed
//! to move through a `DVI` file in reverse order. Ordinarily a `DVI`-reading
//! program would do this only if it wants to print the pages backwards or
//! if it wants to find a specified starting page that is not necessarily the
//! first page in the file; otherwise it would of course be simpler and faster
//! just to read the whole file from the beginning.
