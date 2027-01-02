//! What Pascal programs translated by `lean/PascalH/Lower.lean` need at run
//! time: files, numbers and records as bytes, and jumps out of a routine.
//!
//! There is no `unsafe` here and no global state.

#![forbid(unsafe_code)]

mod file;
mod jump;
mod kind;
mod record;

pub use file::{Item, PascalFile, TextFile, stdout};
pub use jump::{across, run_across};
pub use record::*;

/// The value of a variable before the program assigns it. Pascal leaves it
/// undefined; the translation makes it zero.
pub trait Zero {
    fn zero() -> Self;
}

macro_rules! zero {
    ($($t:ty => $v:expr),*) => { $(impl Zero for $t {
        #[inline]
        fn zero() -> Self { $v }
    })* };
}
zero!(u8 => 0, u16 => 0, i16 => 0, i32 => 0, f32 => 0.0, f64 => 0.0, bool => false);

impl<T: Zero, const N: usize> Zero for [T; N] {
    #[inline]
    fn zero() -> Self {
        std::array::from_fn(|_| T::zero())
    }
}

impl<T> Zero for Box<[T]> {
    #[inline]
    fn zero() -> Self {
        Box::new([])
    }
}

#[inline]
pub fn zero<T: Zero>() -> T {
    T::zero()
}

/// A global array of `n` elements.
///
/// When the zero of `T` is all zero bytes the compiler can ask for memory that
/// is zero already, which the system hands over without touching it. TeX
/// Live's sizes make 140 MB of tables, most of them never used, and filling
/// them takes longer than a short document does.
///
/// Three things let the compiler see that. The empty array is set apart, so
/// that what is left is one allocation filled from end to end. And this
/// function is never inlined: it is compiled once for each `T`, where the
/// filling is in one piece, rather than at each place a program calls it.
/// And every `zero` is `#[inline]`, so that what is filled in is known there
/// even when this crate is compiled apart from the program.
#[inline(never)]
pub fn boxed<T: Zero>(n: usize) -> Box<[T]> {
    if n == 0 {
        return Box::new([]);
    }
    (0..n).map(|_| T::zero()).collect()
}

/// A run-time array made `n` items long: the items it has are kept, and the
/// new ones are zero. It is the `xrealloc_array` of a program written for
/// web2c, which lets a table grow while the program runs.
pub fn resized<T: Zero>(a: Box<[T]>, n: usize) -> Box<[T]> {
    let mut v = a.into_vec();
    v.resize_with(n, T::zero);
    v.into_boxed_slice()
}

/// Move a variable out so that it can be passed by reference to a method.
#[inline]
pub fn take<T: Zero>(x: &mut T) -> T {
    std::mem::replace(x, T::zero())
}

/// Assign a string to a `packed array of char`, padded with spaces.
#[inline]
pub fn set_text(to: &mut [u8], from: &[u8]) {
    let (head, tail) = to.split_at_mut(from.len());
    head.copy_from_slice(from);
    tail.fill(b' ');
}

#[inline]
pub fn odd(n: i32) -> bool {
    n % 2 != 0
}

/// Pascal's `round`: halves go away from zero.
#[inline]
pub fn round(x: f64) -> i32 {
    x.round() as i32
}
