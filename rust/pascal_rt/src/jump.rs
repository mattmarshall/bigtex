//! `goto` out of a routine, to a label of the main program.

use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};

struct Exit(i32);

/// Leave every active routine and continue the main program at `label`.
pub fn exit_to(label: i32) -> ! {
    resume_unwind(Box::new(Exit(label)))
}

/// Run a main program. `main` starts at the given segment of the program, and
/// `entry` finds the segment that a label starts.
pub fn run<P>(program: &mut P, main: fn(&mut P, usize), entry: fn(i32) -> usize) {
    let mut at = 0;
    while let Err(cause) = catch_unwind(AssertUnwindSafe(|| main(program, at))) {
        match cause.downcast::<Exit>() {
            Ok(exit) => at = entry(exit.0),
            Err(cause) => resume_unwind(cause),
        }
    }
}
