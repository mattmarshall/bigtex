//! The table of names.
//!
//! Methods of [`Tangle`]:
//!
//! - [`print_id`](crate::Tangle::print_id): Print identifier or module name.
//!
//! # Data structures
//!
//! Part 5 of the book, §37 to §49.
//!
//! ## §37
//!
//! Most of the user’s Pascal code is packed into eight-bit integers
//! in two large arrays called [`byte_mem`] and [`tok_mem`].
//! The [`byte_mem`] array holds the names of identifiers, strings, and modules;
//! the [`tok_mem`] array holds the replacement texts
//! for macros and modules. Allocation is sequential, since things are deleted only
//! during Phase II, and only in a last-in-first-out manner.
//!
//! Auxiliary arrays [`byte_start`] and [`tok_start`] are used as directories to
//! [`byte_mem`] and [`tok_mem`], and the [`link`], [`ilk`], [`equiv`], and [`text_link`]
//! arrays give further information about names. These auxiliary arrays
//! consist of sixteen-bit items.
//!
//! ## §38
//!
//! `TANGLE` has been designed to avoid the need for indices that are more
//! than sixteen bits wide, so that it can be used on most computers. But
//! there are programs that need more than 65536 tokens, and some programs
//! even need more than 65536 bytes; TeX is one of these.  To get around
//! this problem, a slight complication has been added to the data structures:
//! [`byte_mem`] and [`tok_mem`] are two-dimensional arrays, whose first index is
//! either 0 or 1 or 2. (For generality, the first index is actually allowed to run
//! between 0 and `ww-1` in [`byte_mem`], or between 0 and `zz-1` in [`tok_mem`],
//! where `ww` and `zz` are set to 2 and 3; the program will work for any
//! positive values of `ww` and `zz`, and it can be simplified in obvious ways
//! if `ww=1` or `zz=1`.)
//!
//! ## §39
//!
//! The names of identifiers are found by computing a hash address `h` and
//! then looking at strings of bytes signified by `hash[h]`, `link[hash[h]]`,
//! `link[link[hash[h]]]`, …, until either finding the desired name
//! or encountering a zero.
//!
//! A ‘`name_pointer`’ variable, which signifies a name, is an index into
//! [`byte_start`]. The actual sequence of characters in the name pointed to by
//! `p` appears in positions `byte_start[p]` to `byte_start[p+ww]-1`, inclusive,
//! in the segment of [`byte_mem`] whose first index is `p mod ww`. Thus, when
//! `ww=2` the even-numbered name bytes appear in `byte_mem[0,]`
//! and the odd-numbered ones appear in `byte_mem[1,]`.
//! The pointer 0 is used for undefined module names; we don’t
//! want to use it for the names of identifiers, since 0 stands for a null
//! pointer in a linked list.
//!
//! Strings are treated like identifiers; the first character (a double-quote)
//! distinguishes a string from an alphabetic name, but for `TANGLE`’s purposes
//! strings behave like numeric macros. (A ‘string’ here refers to the
//! strings delimited by double-quotes that `TANGLE` processes. Pascal string constants delimited by single-quote marks are not given such special
//! treatment; they simply appear as sequences of characters in the Pascal texts.)  The total number of strings in the string
//! pool is called [`string_ptr`], and the total number of names in [`byte_mem`]
//! is called [`name_ptr`]. The total number of bytes occupied in
//! `byte_mem[w,]` is called `byte_ptr[w]`.
//!
//! We usually have `byte_start[name_ptr+w]=byte_ptr[(name_ptr+w) mod ww]`
//! for `0<=w<ww`, since these are the starting positions for the next `ww`
//! names to be stored in [`byte_mem`].
//!
//! ## §43
//!
//! Replacement texts are stored in [`tok_mem`], using similar conventions.
//! A ‘`text_pointer`’ variable is an index into [`tok_start`], and the
//! replacement text that corresponds to `p` runs from positions
//! `tok_start[p]` to `tok_start[p+zz]-1`, inclusive, in the segment of
//! [`tok_mem`] whose first index is `p mod zz`. Thus, when `zz=2` the
//! even-numbered replacement texts appear in `tok_mem[0,]` and the
//! odd-numbered ones appear in `tok_mem[1,]`.  Furthermore,
//! `text_link[p]` is used to connect pieces of text that have the same name,
//! as we shall see later. The pointer 0 is used for undefined replacement
//! texts.
//!
//! The first position of `tok_mem[z,]` that is unoccupied by
//! replacement text is called `tok_ptr[z]`, and the first unused location of
//! [`tok_start`] is called [`text_ptr`].  We usually have the identity
//! `tok_start[text_ptr+z]=tok_ptr[(text_ptr+z) mod zz]`, for `0<=z<zz`, since
//! these are the starting positions for the next `zz` replacement texts to
//! be stored in [`tok_mem`].
//!
//! ## §44
//!
//! It is convenient to maintain a variable `z` that is equal to `text_ptr mod zz`, so that we always insert tokens into segment `z` of [`tok_mem`].
//!
//! ## §47
//!
//! Four types of identifiers are distinguished by their [`ilk`]:
//!
//! - [`normal`] identifiers will appear in the Pascal program as
//! ordinary identifiers since they have not been defined to be macros; the
//! corresponding value in the [`equiv`] array
//! for such identifiers is a link in a secondary hash table that
//! is used to check whether any two of them agree in their first [`unambig_length`]
//! characters after underline symbols are removed and lowercase letters are
//! changed to uppercase.
//!
//! - [`numeric`] identifiers have been defined to be numeric macros;
//! their [`equiv`] value contains the corresponding numeric value plus `2^15`.
//! Strings are treated as numeric macros.
//!
//! - [`simple`] identifiers have been defined to be simple macros;
//! their [`equiv`] value points to the corresponding replacement text.
//!
//! - [`parametric`] identifiers have been defined to be parametric macros;
//! like simple identifiers, their [`equiv`] value points to the replacement text.
//!
//! ## §48
//!
//! The names of modules are stored in [`byte_mem`] together
//! with the identifier names, but a hash table is not used for them because
//! `TANGLE` needs to be able to recognize a module name when given a prefix of
//! that name. A conventional binary search tree is used to retrieve module names,
//! with fields called `llink` and `rlink` in place of [`link`] and [`ilk`]. The
//! root of this tree is `rlink[0]`. If `p` is a pointer to a module name,
//! `equiv[p]` points to its replacement text, just as in simple and parametric
//! macros, unless this replacement text has not yet been defined (in which case
//! `equiv[p]=0`).
//!
//! [`byte_mem`]: field@crate::names::Names::byte_mem
//! [`byte_start`]: field@crate::names::Names::byte_start
//! [`equiv`]: field@crate::names::Names::equiv
//! [`ilk`]: field@crate::names::Names::ilk
//! [`link`]: field@crate::names::Names::link
//! [`name_ptr`]: field@crate::names::Names::name_ptr
//! [`normal`]: crate::names::NORMAL
//! [`numeric`]: crate::input::numeric::Numeric
//! [`parametric`]: crate::names::PARAMETRIC
//! [`simple`]: crate::names::SIMPLE
//! [`string_ptr`]: field@crate::names::Names::string_ptr
//! [`text_link`]: field@crate::tokens::Tokens::text_link
//! [`text_ptr`]: field@crate::tokens::Tokens::text_ptr
//! [`tok_mem`]: field@crate::tokens::Tokens::tok_mem
//! [`tok_start`]: field@crate::tokens::Tokens::tok_start
//! [`unambig_length`]: crate::config::UNAMBIG_LENGTH

use crate::Tangle;
use pascal_rt::{boxed, index};

pub mod identifiers;
pub mod modules;

/// Ordinary identifiers have `normal` ilk.
///
/// §47
pub const NORMAL: i32 = 0;

/// Numeric macros and strings have `numeric` ilk.
///
/// §47
pub const NUMERIC: i32 = 1;

/// Parametric macros have `parametric` ilk.
///
/// §47
pub const PARAMETRIC: i32 = 3;

/// Simple macros have `simple` ilk.
///
/// §47
pub const SIMPLE: i32 = 2;

/// We multiply the byte capacity by approximately this amount.
///
/// §38
pub const WW: i32 = 2;

/// We multiply the token capacity by approximately this amount.
///
/// §38
pub const ZZ: i32 = 3;

/// Identifies a name.
///
/// §39
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NamePointer(pub i32);

index!(NamePointer);

/// The table of names.
pub struct Names {
    /// Characters of names.
    ///
    /// §38
    pub byte_mem: Box<[[u8; 45001]]>,
    /// Directory into [`byte_mem`].
    ///
    /// §38
    ///
    /// [`byte_mem`]: field@crate::names::Names::byte_mem
    pub byte_start: Box<[u16]>,
    /// Hash table or tree links.
    ///
    /// §38
    pub link: Box<[u16]>,
    /// Type codes or tree links.
    ///
    /// §38
    pub ilk: Box<[u16]>,
    /// Info corresponding to names.
    ///
    /// §38
    pub equiv: Box<[u16]>,
    /// First unused position in [`byte_start`].
    ///
    /// §40
    ///
    /// [`byte_start`]: field@crate::names::Names::byte_start
    pub name_ptr: NamePointer,
    /// Next number to be given to a string of length `<>1`.
    ///
    /// §40
    pub string_ptr: NamePointer,
    /// First unused position in [`byte_mem`].
    ///
    /// §40
    ///
    /// [`byte_mem`]: field@crate::names::Names::byte_mem
    pub byte_ptr: Box<[u16]>,
    /// Sort of a hash for the whole string pool.
    ///
    /// §40
    pub pool_check_sum: i32,
}

impl Default for Names {
    fn default() -> Self {
        Names {
            byte_mem: boxed(2),
            byte_start: boxed(4001),
            link: boxed(4001),
            ilk: boxed(4001),
            equiv: boxed(4001),
            name_ptr: NamePointer(0),
            string_ptr: NamePointer(0),
            byte_ptr: boxed(2),
            pool_check_sum: 0,
        }
    }
}

/// # The table of names
///
/// See [`names`](crate::names).
impl Tangle {
    /// Print identifier or module name.
    ///
    /// Here is a little procedure that prints the text of a given name.
    ///
    /// §49
    pub fn print_id(&mut self, mut p: NamePointer) {
        let mut k: i32 = 0;
        let mut w: i32 = 0;
        if p >= self.names.name_ptr {
            self.files.term_out.write_text(b"IMPOSSIBLE");
        } else {
            w = p.0 % WW;
            for i0 in self.names.byte_start[p.index()]
                as i32..=self.names.byte_start[(p + WW).index()] as i32 - 1
            {
                k = i0;
                self.files
                    .term_out
                    .write_char(
                        self
                            .chars
                            .xchr[self.names.byte_mem[w as usize][k as usize] as i32
                            as usize],
                    );
            }
        };
    }
}
