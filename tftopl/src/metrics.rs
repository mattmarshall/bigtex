//! The font metric data in memory.
//!
//! Methods of [`Tftopl`]:
//!
//! - [`nonexistent`](crate::Tftopl::nonexistent)
//!
//! # Unpacked representation
//!
//! Part 3 of the book, §18 to §25.
//!
//! ## §18
//!
//! The first thing `TFtoPL` does is read the entire [`tfm_file`] into an array of
//! bytes, `tfm[0..(4*lf-1)]`.
//!
//! ## §20
//!
//! The input may, of course, be all screwed up and not a `TFM` file
//! at all. So we begin cautiously.
//!
//! ## §21
//!
//! After the file has been read successfully, we look at the subfile sizes
//! to see if they check out.
//!
//! ## §22
//!
//! Once the input data successfully passes these basic checks,
//! `TFtoPL` believes that it is a `TFM` file, and the conversion
//! to `PL` format will take place. Access to the various subfiles
//! is facilitated by computing the following base addresses. For example,
//! the `char_info` for character `c` will start in location
//! `4*(char_base+c)` of the [`tfm`] array.
//!
//! ## §24
//!
//! Of course we want to define macros that suppress the detail of how the
//! font information is actually encoded. Each word will be referred to by
//! the [`tfm`] index of its first byte. For example, if `c` is a character
//! code between `bc` and `ec`, then `tfm[char_info(c)]` will be the
//! first byte of its `char_info`, i.e., the [`width_index`]; furthermore
//! `width(c)` will point to the `fix_word` for `c`’s width.
//!
//! ## §25
//!
//! One of the things we would like to do is take cognizance of fonts whose
//! character coding scheme is `TeX math symbols` or `TeX math extension`;
//! we will set the [`font_type`] variable to one of the three choices
//! [`vanilla`], [`mathsy`], or [`mathex`].
//!
//! [`font_type`]: field@crate::metrics::Metrics::font_type
//! [`mathex`]: crate::metrics::MATHEX
//! [`mathsy`]: crate::metrics::MATHSY
//! [`tfm`]: field@crate::metrics::Metrics::tfm
//! [`tfm_file`]: field@crate::format::Files::tfm_file
//! [`vanilla`]: crate::metrics::VANILLA
//! [`width_index`]: crate::metrics::Metrics::width_index

use crate::Tftopl;
use pascal_rt::{boxed, code, index};

/// §24
pub const CHECK_SUM: i32 = 24;

/// §24
pub const DESIGN_SIZE: i32 = 28;

/// §24
pub const FAMILY: i32 = 72;

/// `TeX math extension` scheme.
///
/// §25
pub const MATHEX: FontType = FontType(2);

/// `TeX math symbols` scheme.
///
/// §25
pub const MATHSY: FontType = FontType(1);

/// §24
pub const RANDOM_WORD: i32 = 92;

/// §24
pub const SCHEME: i32 = 32;

/// Not a special scheme.
///
/// §25
pub const VANILLA: FontType = FontType(0);

/// Is this font special?
///
/// §25
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FontType(pub i32);

code!(FontType);

/// Address of a byte in `tfm`.
///
/// §18
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Index(pub i32);

index!(Index);

/// §24
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Tag(pub i32);

code!(Tag);

/// The font metric data in memory.
pub struct Metrics {
    /// The input data all goes here.
    ///
    /// §19
    pub tfm: Box<[u8]>,
    /// Base addresses for the subfiles.
    ///
    /// §22
    pub char_base: i32,
    /// Base addresses for the subfiles.
    ///
    /// §22
    pub width_base: i32,
    /// Base addresses for the subfiles.
    ///
    /// §22
    pub height_base: i32,
    /// Base addresses for the subfiles.
    ///
    /// §22
    pub depth_base: i32,
    /// Base addresses for the subfiles.
    ///
    /// §22
    pub italic_base: i32,
    /// Base addresses for the subfiles.
    ///
    /// §22
    pub lig_kern_base: i32,
    /// Base addresses for the subfiles.
    ///
    /// §22
    pub kern_base: i32,
    /// Base addresses for the subfiles.
    ///
    /// §22
    pub exten_base: i32,
    /// Base addresses for the subfiles.
    ///
    /// §22
    pub param_base: i32,
    /// Is this font special?
    ///
    /// §25
    pub font_type: FontType,
}

impl Default for Metrics {
    fn default() -> Self {
        Metrics {
            tfm: boxed(31001),
            char_base: 0,
            width_base: 0,
            height_base: 0,
            depth_base: 0,
            italic_base: 0,
            lig_kern_base: 0,
            kern_base: 0,
            exten_base: 0,
            param_base: 0,
            font_type: FontType(0),
        }
    }
}

impl Metrics {
    /// §24
    pub fn width_index(&self, p: i32) -> i32 {
        self.tfm[(4 * (self.char_base + p) + 1000) as usize] as i32
    }

    /// §24
    pub fn height_index(&self, p: i32) -> i32 {
        self.tfm[(4 * (self.char_base + p) + 1 + 1000) as usize] as i32 / 16
    }

    /// §24
    pub fn depth_index(&self, p: i32) -> i32 {
        self.tfm[(4 * (self.char_base + p) + 1 + 1000) as usize] as i32 % 16
    }

    /// §24
    pub fn italic_index(&self, p: i32) -> i32 {
        self.tfm[(4 * (self.char_base + p) + 2 + 1000) as usize] as i32 / 4
    }

    /// §24
    pub fn tag(&self, p: i32) -> Tag {
        Tag(self.tfm[(4 * (self.char_base + p) + 2 + 1000) as usize] as i32 % 4)
    }

    /// §24
    pub fn remainder(&self, p: i32) -> i32 {
        self.tfm[(4 * (self.char_base + p) + 3 + 1000) as usize] as i32
    }
}

/// # The font metric data in memory
///
/// See [`metrics`](crate::metrics).
impl Tftopl {
    /// §24
    pub fn nonexistent(&self, p: i32) -> bool {
        p < self.files.bc || p > self.files.ec || self.metrics.width_index(p) == 0
    }
}
