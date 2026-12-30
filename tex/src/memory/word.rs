//! Memory words, and the ways of reading one.
//!
//! # Packed data
//!
//! Part 8 of the book, §113 to §117.
//!
//! ## §113
//!
//! In order to make efficient use of storage space, TeX bases its major data
//! structures on a `memory_word`, which contains either a (signed) integer,
//! possibly scaled, or a (signed) `glue_ratio`, or a small number of
//! fields that are one half or one quarter of the size used for storing
//! integers.
//!
//! If `x` is a variable of type `memory_word`, it contains up to four
//! fields that can be referred to as follows:
//!
//! ~~~text
//! \vbox{\halign{\hfil#&#\hfil&#\hfil\cr
//! |x|&.|int|&(an |integer|)\cr
//! |x|&.|sc|\qquad&(a |scaled| integer)\cr
//! |x|&.|gr|&(a |glue_ratio|)\cr
//! |x.hh.lh|, |x.hh|&.|rh|&(two halfword fields)\cr
//! |x.hh.b0|, |x.hh.b1|, |x.hh|&.|rh|&(two quarterword fields, one halfword
//!   field)\cr
//! |x.qqqq.b0|, |x.qqqq.b1|, |x.qqqq|&.|b2|, |x.qqqq.b3|\hskip-100pt
//!   &\qquad\qquad\qquad(four quarterword fields)\cr}}
//! ~~~
//!
//! This is somewhat cumbersome to write, and not very readable either, but
//! macros will be used to make the notation shorter and more transparent.
//! The Pascal code below gives a formal definition of `memory_word` and
//! its subsidiary types, using packed variant records. TeX makes no
//! assumptions about the relative positions of the fields within a word.
//!
//! Since we are assuming 32-bit integers, a halfword must contain at least
//! 16 bits, and a quarterword must contain at least 8 bits.
//! But it doesn’t hurt to have more bits; for example, with enough 36-bit
//! words you might be able to have [`mem_max`] as large as 262142, which is
//! eight times as much memory as anybody had during the first four years of
//! TeX’s existence.
//!
//! N.B.: Valuable memory space will be dreadfully wasted unless TeX is compiled
//! by a Pascal that packs all of the `memory_word` variants into
//! the space of a single integer. This means, for example, that `glue_ratio`
//! words should be `short_real` instead of `real` on some computers. Some
//! Pascal compilers will pack an integer whose subrange is ‘`0..255`’ into
//! an eight-bit field, but others insist on allocating space for an additional
//! sign bit; on such systems you can get 256 values into a quarterword only
//! if the subrange is ‘`-128..127`’.
//!
//! The present implementation tries to accommodate as many variations as possible,
//! so it makes few assumptions. If integers having the subrange
//! ‘`min_quarterword..max_quarterword`’ can be packed into a quarterword,
//! and if integers having the subrange ‘`min_halfword..max_halfword`’
//! can be packed into a halfword, everything should work satisfactorily.
//!
//! It is usually most efficient to have `min_quarterword=min_halfword=0`,
//! so one should try to achieve this unless it causes a severe problem.
//! The values defined here are recommended for most 32-bit computers.
//!
//! ## §114
//!
//! Here are the inequalities that the quarterword and halfword values
//! must satisfy (or rather, the inequalities that they mustn’t satisfy):
//!
//! ## §115
//!
//! The operation of adding or subtracting [`min_quarterword`] occurs quite
//! frequently in TeX, so it is convenient to abbreviate this operation
//! by using the macros `qi` and `qo` for input and output to and from
//! quarterword format.
//!
//! The inner loop of TeX will run faster with respect to compilers
//! that don’t optimize expressions like ‘`x+0`’ and ‘`x-0`’, if these
//! macros are simplified in the obvious way when `min_quarterword=0`.
//!
//! ## §116
//!
//! The reader should study the following definitions closely:
//!
//! ## §117
//!
//! When debugging, we may want to print a `memory_word` without knowing
//! what type it is; so we print it in all modes.
//!
//! [`mem_max`]: crate::config::MEM_MAX
//! [`min_quarterword`]: crate::memory::word::MIN_QUARTERWORD

use pascal_rt::{
    Item, Zero, bytes, get_f64, get_i32, get_item, get_u16, put_f64, put_i32, put_item, put_u16,
    zero,
};

/// Largest allowable value of [`font_max`].
///
/// §113
///
/// [`font_max`]: crate::config::FONT_MAX
pub const MAX_FONT_MAX: i32 = 9000;

/// Largest allowable value in a `quarterword`.
///
/// §113
pub const MAX_QUARTERWORD: i32 = 255;

/// Smallest allowable value in a `quarterword`.
///
/// §113
pub const MIN_QUARTERWORD: i32 = 0;

/// Largest value that fits in one.
///
/// §113
pub const WIDE_QUARTERWORD: i32 = 65535;

/// §116
#[derive(Clone, Copy)]
pub struct TwoHalves {
    pub bytes: [u8; 8],
}

impl TwoHalves {
    pub fn rh(&self) -> i32 {
        get_i32(&self.bytes, 0)
    }

    pub fn set_rh(&mut self, v: i32) {
        put_i32(&mut self.bytes, 0, v);
    }

    pub fn lh(&self) -> i32 {
        get_i32(&self.bytes, 4)
    }

    pub fn set_lh(&mut self, v: i32) {
        put_i32(&mut self.bytes, 4, v);
    }

    pub fn b0(&self) -> i32 {
        get_u16(&self.bytes, 4)
    }

    pub fn set_b0(&mut self, v: i32) {
        put_u16(&mut self.bytes, 4, v);
    }

    pub fn b1(&self) -> i32 {
        get_u16(&self.bytes, 6)
    }

    pub fn set_b1(&mut self, v: i32) {
        put_u16(&mut self.bytes, 6, v);
    }
}

impl Zero for TwoHalves {
    fn zero() -> Self {
        TwoHalves { bytes: zero() }
    }
}

impl Item for TwoHalves {
    fn size() -> usize {
        8
    }

    fn load(b: &[u8]) -> Self {
        TwoHalves { bytes: bytes(b) }
    }

    fn save(&self, b: &mut [u8]) {
        b.copy_from_slice(&self.bytes);
    }
}

/// §116
#[derive(Clone, Copy)]
pub struct FourQuarters {
    pub bytes: [u8; 8],
}

impl FourQuarters {
    pub fn b0(&self) -> i32 {
        get_u16(&self.bytes, 0)
    }

    pub fn set_b0(&mut self, v: i32) {
        put_u16(&mut self.bytes, 0, v);
    }

    pub fn b1(&self) -> i32 {
        get_u16(&self.bytes, 2)
    }

    pub fn set_b1(&mut self, v: i32) {
        put_u16(&mut self.bytes, 2, v);
    }

    pub fn b2(&self) -> i32 {
        get_u16(&self.bytes, 4)
    }

    pub fn set_b2(&mut self, v: i32) {
        put_u16(&mut self.bytes, 4, v);
    }

    pub fn b3(&self) -> i32 {
        get_u16(&self.bytes, 6)
    }

    pub fn set_b3(&mut self, v: i32) {
        put_u16(&mut self.bytes, 6, v);
    }
}

impl Zero for FourQuarters {
    fn zero() -> Self {
        FourQuarters { bytes: zero() }
    }
}

impl Item for FourQuarters {
    fn size() -> usize {
        8
    }

    fn load(b: &[u8]) -> Self {
        FourQuarters { bytes: bytes(b) }
    }

    fn save(&self, b: &mut [u8]) {
        b.copy_from_slice(&self.bytes);
    }
}

/// §116
#[derive(Clone, Copy)]
pub struct MemoryWord {
    pub bytes: [u8; 8],
}

impl MemoryWord {
    pub fn int(&self) -> i32 {
        get_i32(&self.bytes, 0)
    }

    pub fn set_int(&mut self, v: i32) {
        put_i32(&mut self.bytes, 0, v);
    }

    pub fn gr(&self) -> f64 {
        get_f64(&self.bytes, 0)
    }

    pub fn set_gr(&mut self, v: f64) {
        put_f64(&mut self.bytes, 0, v);
    }

    pub fn hh(&self) -> TwoHalves {
        get_item(&self.bytes, 0)
    }

    pub fn set_hh(&mut self, v: TwoHalves) {
        put_item(&mut self.bytes, 0, &v);
    }

    pub fn hh_rh(&self) -> i32 {
        get_i32(&self.bytes, 0)
    }

    pub fn set_hh_rh(&mut self, v: i32) {
        put_i32(&mut self.bytes, 0, v);
    }

    pub fn hh_lh(&self) -> i32 {
        get_i32(&self.bytes, 4)
    }

    pub fn set_hh_lh(&mut self, v: i32) {
        put_i32(&mut self.bytes, 4, v);
    }

    pub fn hh_b0(&self) -> i32 {
        get_u16(&self.bytes, 4)
    }

    pub fn set_hh_b0(&mut self, v: i32) {
        put_u16(&mut self.bytes, 4, v);
    }

    pub fn hh_b1(&self) -> i32 {
        get_u16(&self.bytes, 6)
    }

    pub fn set_hh_b1(&mut self, v: i32) {
        put_u16(&mut self.bytes, 6, v);
    }

    pub fn qqqq(&self) -> FourQuarters {
        get_item(&self.bytes, 0)
    }

    pub fn set_qqqq(&mut self, v: FourQuarters) {
        put_item(&mut self.bytes, 0, &v);
    }

    pub fn qqqq_b0(&self) -> i32 {
        get_u16(&self.bytes, 0)
    }

    pub fn set_qqqq_b0(&mut self, v: i32) {
        put_u16(&mut self.bytes, 0, v);
    }

    pub fn qqqq_b1(&self) -> i32 {
        get_u16(&self.bytes, 2)
    }

    pub fn set_qqqq_b1(&mut self, v: i32) {
        put_u16(&mut self.bytes, 2, v);
    }

    pub fn qqqq_b2(&self) -> i32 {
        get_u16(&self.bytes, 4)
    }

    pub fn set_qqqq_b2(&mut self, v: i32) {
        put_u16(&mut self.bytes, 4, v);
    }

    pub fn qqqq_b3(&self) -> i32 {
        get_u16(&self.bytes, 6)
    }

    pub fn set_qqqq_b3(&mut self, v: i32) {
        put_u16(&mut self.bytes, 6, v);
    }
}

impl Zero for MemoryWord {
    fn zero() -> Self {
        MemoryWord { bytes: zero() }
    }
}

impl Item for MemoryWord {
    fn size() -> usize {
        8
    }

    fn load(b: &[u8]) -> Self {
        MemoryWord { bytes: bytes(b) }
    }

    fn save(&self, b: &mut [u8]) {
        b.copy_from_slice(&self.bytes);
    }
}
