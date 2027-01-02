//! Memory words, and the ways of reading one.
//!
//! # Packed data
//!
//! Part 9 of the book, §153 to §157.
//!
//! ## §153
//!
//! In order to make efficient use of storage space, METAFONT bases its major data
//! structures on a `memory_word`, which contains either a (signed) integer,
//! possibly scaled, or a small number of fields that are one half or one
//! quarter of the size used for storing integers.
//!
//! If `x` is a variable of type `memory_word`, it contains up to four
//! fields that can be referred to as follows:
//!
//! ~~~text
//! \vbox{\halign{\hfil#&#\hfil&#\hfil\cr
//! |x|&.|int|&(an |integer|)\cr
//! |x|&.|sc|\qquad&(a |scaled| integer)\cr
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
//! its subsidiary types, using packed variant records. METAFONT makes no
//! assumptions about the relative positions of the fields within a word.
//!
//! Since we are assuming 32-bit integers, a halfword must contain at least
//! 16 bits, and a quarterword must contain at least 8 bits.
//! But it doesn’t hurt to have more bits; for example, with enough 36-bit
//! words you might be able to have [`mem_max`] as large as 262142.
//!
//! N.B.: Valuable memory space will be dreadfully wasted unless METAFONT is compiled
//! by a Pascal that packs all of the `memory_word` variants into
//! the space of a single integer. Some Pascal compilers will pack an
//! integer whose subrange is ‘`0..255`’ into an eight-bit field, but others
//! insist on allocating space for an additional sign bit; on such systems you
//! can get 256 values into a quarterword only if the subrange is ‘`-128..127`’.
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
//! ## §154
//!
//! Here are the inequalities that the quarterword and halfword values
//! must satisfy (or rather, the inequalities that they mustn’t satisfy):
//!
//! ## §155
//!
//! The operation of subtracting `min_halfword` occurs rather frequently in
//! METAFONT, so it is convenient to abbreviate this operation by using the macro
//! `ho` defined here.  METAFONT will run faster with respect to compilers that
//! don’t optimize the expression ‘`x-0`’, if this macro is simplified in the
//! obvious way when `min_halfword=0`. Similarly, `qi` and `qo` are used for
//! input to and output from quarterwords.
//!
//! ## §156
//!
//! The reader should study the following definitions closely:
//!
//! ## §157
//!
//! When debugging, we may want to print a `memory_word` without knowing
//! what type it is; so we print it in all modes.
//!
//! [`mem_max`]: crate::config::MEM_MAX

use pascal_rt::{Item, Zero, bytes, zero};

/// Largest allowable value in a `quarterword`.
///
/// §153
pub const MAX_QUARTERWORD: i32 = 255;

/// Smallest allowable value in a `quarterword`.
///
/// §153
pub const MIN_QUARTERWORD: i32 = 0;

/// §156
#[derive(Clone, Copy)]
pub struct TwoHalves {
    pub rh: u16,
    pub lh: u16,
}

impl TwoHalves {
    pub fn b0(&self) -> i32 {
        self.lh as u8 as i32
    }

    pub fn set_b0(&mut self, v: i32) {
        self.lh = self.lh & 0xff00 | v as u8 as u16;
    }

    pub fn b1(&self) -> i32 {
        (self.lh >> 8) as u8 as i32
    }

    pub fn set_b1(&mut self, v: i32) {
        self.lh = self.lh & 0xff | ((v as u8 as u16) << 8);
    }

    pub fn to_bits(&self) -> u32 {
        self.rh as u32 | ((self.lh as u32) << 16)
    }

    pub fn from_bits(bits: u32) -> Self {
        TwoHalves {
            rh: bits as u16,
            lh: (bits >> 16) as u16,
        }
    }
}

impl Zero for TwoHalves {
    fn zero() -> Self {
        TwoHalves { rh: 0, lh: 0 }
    }
}

impl Item for TwoHalves {
    fn size() -> usize {
        4
    }

    fn load(b: &[u8]) -> Self {
        Self::from_bits(u32::from_le_bytes(bytes(b)))
    }

    fn save(&self, b: &mut [u8]) {
        b.copy_from_slice(&self.to_bits().to_le_bytes());
    }
}

/// §156
#[derive(Clone, Copy)]
pub struct FourQuarters {
    pub b0: u8,
    pub b1: u8,
    pub b2: u8,
    pub b3: u8,
}

impl FourQuarters {
    pub fn to_bits(&self) -> u32 {
        self.b0 as u32 | ((self.b1 as u32) << 8) | ((self.b2 as u32) << 16)
            | ((self.b3 as u32) << 24)
    }

    pub fn from_bits(bits: u32) -> Self {
        FourQuarters {
            b0: bits as u8,
            b1: (bits >> 8) as u8,
            b2: (bits >> 16) as u8,
            b3: (bits >> 24) as u8,
        }
    }
}

impl Zero for FourQuarters {
    fn zero() -> Self {
        FourQuarters {
            b0: 0,
            b1: 0,
            b2: 0,
            b3: 0,
        }
    }
}

impl Item for FourQuarters {
    fn size() -> usize {
        4
    }

    fn load(b: &[u8]) -> Self {
        Self::from_bits(u32::from_le_bytes(bytes(b)))
    }

    fn save(&self, b: &mut [u8]) {
        b.copy_from_slice(&self.to_bits().to_le_bytes());
    }
}

/// §156
#[derive(Clone, Copy)]
pub struct MemoryWord {
    pub hh: TwoHalves,
}

impl MemoryWord {
    pub fn int(&self) -> i32 {
        self.to_bits() as i32
    }

    pub fn set_int(&mut self, v: i32) {
        *self = Self::from_bits(v as u32);
    }

    pub fn qqqq(&self) -> FourQuarters {
        FourQuarters::from_bits(self.to_bits())
    }

    pub fn set_qqqq(&mut self, v: FourQuarters) {
        *self = Self::from_bits(v.to_bits());
    }

    pub fn qqqq_b0(&self) -> i32 {
        self.hh.rh as u8 as i32
    }

    pub fn set_qqqq_b0(&mut self, v: i32) {
        self.hh.rh = self.hh.rh & 0xff00 | v as u8 as u16;
    }

    pub fn qqqq_b1(&self) -> i32 {
        (self.hh.rh >> 8) as u8 as i32
    }

    pub fn set_qqqq_b1(&mut self, v: i32) {
        self.hh.rh = self.hh.rh & 0xff | ((v as u8 as u16) << 8);
    }

    pub fn qqqq_b2(&self) -> i32 {
        self.hh.lh as u8 as i32
    }

    pub fn set_qqqq_b2(&mut self, v: i32) {
        self.hh.lh = self.hh.lh & 0xff00 | v as u8 as u16;
    }

    pub fn qqqq_b3(&self) -> i32 {
        (self.hh.lh >> 8) as u8 as i32
    }

    pub fn set_qqqq_b3(&mut self, v: i32) {
        self.hh.lh = self.hh.lh & 0xff | ((v as u8 as u16) << 8);
    }

    pub fn to_bits(&self) -> u32 {
        self.hh.to_bits()
    }

    pub fn from_bits(bits: u32) -> Self {
        MemoryWord {
            hh: TwoHalves::from_bits(bits),
        }
    }
}

impl Zero for MemoryWord {
    fn zero() -> Self {
        MemoryWord { hh: zero() }
    }
}

impl Item for MemoryWord {
    fn size() -> usize {
        4
    }

    fn load(b: &[u8]) -> Self {
        Self::from_bits(u32::from_le_bytes(bytes(b)))
    }

    fn save(&self, b: &mut [u8]) {
        b.copy_from_slice(&self.to_bits().to_le_bytes());
    }
}
