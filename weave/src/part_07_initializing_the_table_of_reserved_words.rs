//! Part 7: Initializing the table of reserved words
//!
//! # §63
//!
//! We have to get Pascal’s reserved words into the hash table, and the
//! simplest way to do this is to insert them every time `WEAVE` is run.
//! A few macros permit us to do the initialization with a compact program.
//!
//! # §64
//!
//! The intended use of the macros above might not be immediately obvious,
//! but the riddle is answered by the following:
