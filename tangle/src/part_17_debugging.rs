//! Part 17: Debugging
//!
//! # §179
//!
//! The Pascal debugger with which `TANGLE` was developed allows breakpoints
//! to be set, and variables can be read and changed, but procedures cannot be
//! executed. Therefore a ‘`debug_help`’ procedure has been inserted in the main
//! loops of each phase of the program; when `ddt` and `dd` are set to appropriate
//! values, symbolic printouts of various tables will appear.
//!
//! The idea is to set a breakpoint inside the `debug_help` routine, at the
//! place of ‘`breakpoint:`’ below.  Then when
//! `debug_help` is to be activated, set `trouble_shooting` equal to `true`.
//! The `debug_help` routine will prompt you for values of `ddt` and `dd`,
//! discontinuing this when `ddt<=0`; thus you type `2n+1` integers, ending
//! with zero or a negative number. Then control either passes to the
//! breakpoint, allowing you to look at and/or change variables (if you typed
//! zero), or to exit the routine (if you typed a negative value).
//!
//! Another global variable, `debug_cycle`, can be used to skip silently
//! past calls on `debug_help`. If you set `debug_cycle>1`, the program stops
//! only every `debug_cycle` times `debug_help` is called; however,
//! any error stop will set `debug_cycle` to zero.
//!
//! # §180
//!
//! The debugging routine needs to read from the user’s terminal.
