//! The values of the properties.
//!
//! Methods of [`Pltotf`]:
//!
//! - [`sort_in`](crate::Pltotf::sort_in): Inserts into list.
//!
//! # Storing the property values
//!
//! Part 7 of the book, §67 to §80.
//!
//! ## §67
//!
//! When property values have been found, they are squirreled away in a bunch
//! of arrays. The header information is unpacked into bytes in an array
//! called [`header_bytes`]. The ligature/kerning program is stored in an array
//! of type `four_bytes`.
//! Another `four_bytes` array holds the specifications of extensible characters.
//! The kerns and parameters are stored in separate arrays of `fix_word` values.
//!
//! Instead of storing the design size in the header array, we will keep it
//! in a `fix_word` variable until the last minute. The number of units in the
//! design size is also kept in a `fix_word`.
//!
//! ## §70
//!
//! We start by setting up the default values.
//!
//! ## §71
//!
//! Most of the dimensions, however, go into the [`memory`] array. There are
//! at most 257 widths, 257 heights, 257 depths, and 257 italic corrections,
//! since the value 0 is required but it need not be used. So [`memory`] has room
//! for 1028 entries, each of which is a `fix_word`. An auxiliary table called
//! [`link`] is used to link these words together in linear lists, so that
//! sorting and other operations can be done conveniently.
//!
//! We also add four “list head” words to the [`memory`] and [`link`] arrays;
//! these are in locations [`width`] through [`italic`], i.e., 1 through 4.
//! For example, `link[height]` points to the smallest element in
//! the sorted list of distinct heights that have appeared so far, and
//! `memory[height]` is the number of distinct heights.
//!
//! ## §72
//!
//! The arrays [`char_wd`], [`char_ht`], [`char_dp`], and [`char_ic`] contain
//! pointers to the [`memory`] array entries where the corresponding dimensions
//! appear. Two other arrays, [`char_tag`] and [`char_remainder`], hold
//! the other information that `TFM` files pack into a `char_info_word`.
//!
//! ## §76
//!
//! When these lists of dimensions are eventually written to the `TFM`
//! file, we may have to do some rounding of values, because the `TFM` file
//! allows at most 256 widths, 16 heights, 16 depths, and 64 italic
//! corrections. The following procedure takes a given list head `h` and a
//! given dimension `d`, and returns the minimum `m` such that the elements of
//! the list can be covered by `m` intervals of width `d`.  It also sets
//! [`next_d`] to the smallest value `d^′>d` such that the covering found
//! by this procedure would be different.  In particular, if `d=0` it computes
//! the number of elements of the list, and sets [`next_d`] to the smallest
//! distance between two list elements. (The covering by intervals of width
//! [`next_d`] is not guaranteed to have fewer than `m` elements, but in practice
//! this seems to happen most of the time.)
//!
//! ## §79
//!
//! When we are nearly ready to output the `TFM` file, we will set
//! `index[p]:=k` if the dimension in `memory[p]` is being rounded to the
//! `k`th element of its list.
//!
//! [`char_dp`]: field@crate::properties::Properties::char_dp
//! [`char_ht`]: field@crate::properties::Properties::char_ht
//! [`char_ic`]: field@crate::properties::Properties::char_ic
//! [`char_remainder`]: field@crate::properties::Properties::char_remainder
//! [`char_tag`]: field@crate::properties::Properties::char_tag
//! [`char_wd`]: field@crate::properties::Properties::char_wd
//! [`header_bytes`]: field@crate::properties::Properties::header_bytes
//! [`italic`]: crate::input::names::ITALIC
//! [`link`]: field@crate::properties::Properties::link
//! [`memory`]: field@crate::properties::Properties::memory
//! [`next_d`]: field@crate::properties::Properties::next_d
//! [`width`]: crate::input::names::WIDTH

use crate::Pltotf;
use crate::input::names::WIDTH;
use crate::input::numbers::{FixWord, FourBytes};
use pascal_rt::{boxed, index};

pub mod read;

/// §70
pub const CHECK_SUM_LOC: i32 = 0;

/// §70
pub const CODING_SCHEME_LOC: i32 = 8;

/// §70
pub const DESIGN_SIZE_LOC: i32 = 4;

/// Character is extensible.
///
/// §72
pub const EXT_TAG: i32 = 3;

/// §70
pub const FACE_LOC: i32 = 71;

/// §70
pub const FAMILY_LOC: i32 = 48;

/// Character has a ligature/kerning program.
///
/// §72
pub const LIG_TAG: i32 = 1;

/// Character has a successor in a charlist.
///
/// §72
pub const LIST_TAG: i32 = 2;

/// Number of nonzero memory addresses.
///
/// §71
pub const MEM_SIZE: i32 = 1032;

/// Vanilla character.
///
/// §72
pub const NO_TAG: i32 = 0;

/// §70
pub const SEVEN_FLAG_LOC: i32 = 68;

/// §68
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HeaderIndex(pub i32);

index!(HeaderIndex);

/// An index into memory.
///
/// §71
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Pointer(pub i32);

index!(Pointer);

/// The values of the properties.
pub struct Properties {
    /// The header block.
    ///
    /// §67
    pub header_bytes: Box<[u8]>,
    /// The number of header bytes in use.
    ///
    /// §67
    pub header_ptr: HeaderIndex,
    /// The design size.
    ///
    /// §67
    pub design_size: FixWord,
    /// Reciprocal of the scaling factor.
    ///
    /// §67
    pub design_units: FixWord,
    /// Does the file claim to be seven-bit-safe?
    ///
    /// §67
    pub seven_bit_safe_flag: bool,
    /// The ligature program.
    ///
    /// §67
    pub lig_kern: Box<[FourBytes]>,
    /// The number of ligature/kern instructions so far.
    ///
    /// §67
    pub nl: i32,
    /// The final value of `nl` must be at least this.
    ///
    /// §67
    pub min_nl: i32,
    /// The distinct kerning amounts.
    ///
    /// §67
    pub kern: Box<[FixWord]>,
    /// The number of entries of [`kern`].
    ///
    /// §67
    ///
    /// [`kern`]: field@crate::properties::Properties::kern
    pub nk: i32,
    /// Extensible character specs.
    ///
    /// §67
    pub exten: Box<[FourBytes]>,
    /// The number of extensible characters.
    ///
    /// §67
    pub ne: i32,
    /// `FONTDIMEN` parameters.
    ///
    /// §67
    pub param: Box<[FixWord]>,
    /// The largest parameter set nonzero.
    ///
    /// §67
    pub np: i32,
    /// Did the user name the check sum?
    ///
    /// §67
    pub check_sum_specified: bool,
    /// The right boundary character, or 256 if unspecified.
    ///
    /// §67
    pub bchar: i32,
    /// Character dimensions and kerns.
    ///
    /// §72
    pub memory: Box<[FixWord]>,
    /// Largest [`memory`] word in use.
    ///
    /// §72
    ///
    /// [`memory`]: field@crate::properties::Properties::memory
    pub mem_ptr: Pointer,
    /// To make lists of [`memory`] items.
    ///
    /// §72
    ///
    /// [`memory`]: field@crate::properties::Properties::memory
    pub link: Box<[u16]>,
    /// Pointers to the widths.
    ///
    /// §72
    pub char_wd: Box<[u16]>,
    /// Pointers to the heights.
    ///
    /// §72
    pub char_ht: Box<[u16]>,
    /// Pointers to the depths.
    ///
    /// §72
    pub char_dp: Box<[u16]>,
    /// Pointers to italic corrections.
    ///
    /// §72
    pub char_ic: Box<[u16]>,
    /// Character tags.
    ///
    /// §72
    pub char_tag: Box<[u8]>,
    /// Pointers to ligature labels, next larger characters, or extensible characters.
    ///
    /// §72
    pub char_remainder: Box<[u16]>,
    /// The next larger interval that is worth trying.
    ///
    /// §76
    pub next_d: FixWord,
    /// §79
    pub index: Box<[u8]>,
    /// Number of words to remove, if list is being shortened.
    ///
    /// §79
    pub excess: FixWord,
}

impl Default for Properties {
    fn default() -> Self {
        Properties {
            header_bytes: boxed(101),
            header_ptr: HeaderIndex(0),
            design_size: FixWord(0),
            design_units: FixWord(0),
            seven_bit_safe_flag: false,
            lig_kern: boxed(5001),
            nl: 0,
            min_nl: 0,
            kern: boxed(501),
            nk: 0,
            exten: boxed(256),
            ne: 0,
            param: boxed(30),
            np: 0,
            check_sum_specified: false,
            bchar: 0,
            memory: boxed(1033),
            mem_ptr: Pointer(0),
            link: boxed(1033),
            char_wd: boxed(256),
            char_ht: boxed(256),
            char_dp: boxed(256),
            char_ic: boxed(256),
            char_tag: boxed(256),
            char_remainder: boxed(257),
            next_d: FixWord(0),
            index: boxed(1033),
            excess: FixWord(0),
        }
    }
}

impl Properties {
    /// Beginning of ligature program for left boundary.
    ///
    /// §72
    pub fn bchar_label(&self) -> i32 {
        self.char_remainder[256] as i32
    }

    /// Beginning of ligature program for left boundary.
    ///
    /// §72
    pub fn set_bchar_label(&mut self, v: i32) {
        self.char_remainder[256] = v as u16;
    }

    /// Once again we can make good use of the fact that `memory[0]` is “infinite.”
    ///
    /// §77
    pub fn min_cover(&mut self, mut h: Pointer, mut d: FixWord) -> i32 {
        let mut ret: i32 = 0;
        let mut p: Pointer = Pointer(0);
        let mut l: FixWord = FixWord(0);
        let mut m: i32 = 0;
        m = 0;
        p = Pointer(self.link[h.index()] as i32);
        self.next_d = self.memory[0];
        while p != 0 {
            m += 1;
            l = self.memory[p.index()];
            while self.memory[Pointer(self.link[p.index()] as i32).index()] <= l + d {
                p = Pointer(self.link[p.index()] as i32);
            }
            p = Pointer(self.link[p.index()] as i32);
            if self.memory[p.index()] - l < self.next_d {
                self.next_d = self.memory[p.index()] - l;
            }
        }
        ret = m;
        ret
    }

    /// Finds best way to round.
    ///
    /// The following procedure uses [`min_cover`] to determine the smallest `d`
    /// such that a given list can be covered with at most a given number of
    /// intervals.
    ///
    /// §78
    ///
    /// [`min_cover`]: crate::properties::Properties::min_cover
    pub fn shorten(&mut self, mut h: Pointer, mut m: i32) -> FixWord {
        let mut ret: FixWord = FixWord(0);
        let mut d: FixWord = FixWord(0);
        let mut k: i32 = 0;
        if self.memory[h.index()].0 > m {
            self.excess = self.memory[h.index()] - FixWord(m);
            k = self.min_cover(h, FixWord(0));
            d = self.next_d;
            loop {
                d += d;
                k = self.min_cover(h, d);
                if k <= m {
                    break;
                }
            };
            d = d / 2;
            k = self.min_cover(h, d);
            while k > m {
                d = self.next_d;
                k = self.min_cover(h, d);
            }
            ret = d;
        } else {
            ret = FixWord(0);
        };
        ret
    }

    /// Reduces and indexes a list.
    ///
    /// Here is the procedure that sets the [`index`] values. It also shortens
    /// the list so that there is only one element per covering interval;
    /// the remaining elements are the midpoints of their clusters.
    ///
    /// §80
    ///
    /// [`index`]: field@crate::properties::Properties::index
    pub fn set_indices(&mut self, mut h: Pointer, mut d: FixWord) {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut m: i32 = 0;
        let mut l: FixWord = FixWord(0);
        q = h;
        p = Pointer(self.link[q.index()] as i32);
        m = 0;
        while p != 0 {
            m += 1;
            l = self.memory[p.index()];
            self.index[p.index()] = m as u8;
            while self.memory[Pointer(self.link[p.index()] as i32).index()] <= l + d {
                p = Pointer(self.link[p.index()] as i32);
                self.index[p.index()] = m as u8;
                self.excess -= 1;
                if self.excess == 0 {
                    d = FixWord(0);
                }
            }
            self.link[q.index()] = p.0 as u16;
            self.memory[p.index()] = l + (self.memory[p.index()] - l) / 2;
            q = p;
            p = Pointer(self.link[p.index()] as i32);
        }
        self.memory[h.index()] = FixWord(m);
    }
}

/// # The values of the properties
///
/// See [`properties`](crate::properties).
impl Pltotf {
    /// Inserts into list.
    ///
    /// As an example of these data structures, let us consider the simple
    /// routine that inserts a potentially new element into one of the dimension
    /// lists. The first parameter indicates the list head (i.e., `h=width` for
    /// the width list, etc.); the second parameter is the value that is to be
    /// inserted into the list if it is not already present.  The procedure
    /// returns the value of the location where the dimension appears in [`memory`].
    /// The fact that `memory[0]` is larger than any legal dimension makes the
    /// algorithm particularly short.
    ///
    /// We do have to handle two somewhat subtle situations. A width of zero must be
    /// put into the list, so that a zero-width character in the font will not appear
    /// to be nonexistent (i.e., so that its [`char_wd`] index will not be zero), but
    /// this does not need to be done for heights, depths, or italic corrections.
    /// Furthermore, it is necessary to test for memory overflow even though we
    /// have provided room for the maximum number of different dimensions in any
    /// legal font, since the `PL` file might foolishly give any number of
    /// different sizes to the same character.
    ///
    /// §75
    ///
    /// [`char_wd`]: field@crate::properties::Properties::char_wd
    /// [`memory`]: field@crate::properties::Properties::memory
    pub fn sort_in(&mut self, mut h: Pointer, mut d: FixWord) -> Pointer {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        if d == 0 && h != WIDTH {
            ret = Pointer(0);
        } else {
            p = h;
            while d
                >= self
                    .properties
                    .memory[Pointer(self.properties.link[p.index()] as i32).index()]
            {
                p = Pointer(self.properties.link[p.index()] as i32);
            }
            if d == self.properties.memory[p.index()] && p != h {
                ret = p;
            } else if self.properties.mem_ptr == MEM_SIZE {
                if self.input.chars_on_line > 0 {
                    self.output.output.write_char(b' ');
                    self.output.output.write_ln();
                }
                self.output
                    .output
                    .write_text(b"Memory overflow: more than 1028 widths, etc");
                self.show_error_context();
                self.output
                    .output
                    .write_text(b"Congratulations! It's hard to make this error.");
                self.output.output.write_ln();
                ret = p;
            } else {
                self.properties.mem_ptr += 1;
                self.properties.memory[self.properties.mem_ptr.index()] = d;
                self.properties.link[self.properties.mem_ptr.index()] = Pointer(
                        self.properties.link[p.index()] as i32,
                    )
                    .0 as u16;
                self.properties.link[p.index()] = self.properties.mem_ptr.0 as u16;
                self.properties.memory[h.index()] = self.properties.memory[h.index()]
                    + 1;
                ret = self.properties.mem_ptr;
            };
        };
        ret
    }
}
