//! `goto` out of a routine, where a routine in another language is in between.
//!
//! A program's own routines hand an exit on as a `Result`. A function of a C
//! library that the program calls, and that calls the program back, has no such
//! result: an exit unwinds it.

use std::any::Any;
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};

/// The value, or the exit on its way through what does not know of exits.
pub fn across<T, X: Any + Send>(result: Result<T, X>) -> T {
    result.unwrap_or_else(|exit| resume_unwind(Box::new(exit)))
}

/// Run a program from `start`, and again from each exit that comes `across`.
pub fn run_across<X: Any + Send>(start: X, mut go_on: impl FnMut(X)) {
    let mut from = start;
    while let Err(cause) = catch_unwind(AssertUnwindSafe(|| go_on(from))) {
        match cause.downcast::<X>() {
            Ok(exit) => from = *exit,
            Err(cause) => resume_unwind(cause),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_exit_comes_across_and_starts_the_program_again() {
        let mut from = vec![];
        run_across(0, |at| {
            from.push(at);
            if at < 2 {
                let _: i32 = across(Err(at + 1));
                unreachable!();
            }
            assert_eq!(across(Ok::<_, i32>(7)), 7);
        });
        assert_eq!(from, [0, 1, 2]);
    }

    #[test]
    fn a_panic_is_not_an_exit() {
        let run = || run_across(0, |_| resume_unwind(Box::new("another cause")));
        let cause = catch_unwind(run).unwrap_err();
        assert_eq!(cause.downcast_ref(), Some(&"another cause"));
    }
}
