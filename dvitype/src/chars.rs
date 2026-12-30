//! The character set, and its conversion to and from ASCII.
//!
//! # The character set
//!
//! Part 2 of the book, §8 to §12.
//!
//! ## §8
//!
//! Like all programs written with the  `WEB` system, `DVItype` can be
//! used with any character set. But it uses ASCII code internally, because
//! the programming for portable input-output is easier when a fixed internal
//! code is used, and because `DVI` files use ASCII code for file names
//! and certain other strings.
//!
//! The next few sections of `DVItype` have therefore been copied from the
//! analogous ones in the `WEB` system routines. They have been considerably
//! simplified, since `DVItype` need not deal with the controversial
//! ASCII codes less than 0o40 or greater than 0o176.
//! If such codes appear in the `DVI` file,
//! they will be printed as question marks.
//!
//! ## §9
//!
//! The original Pascal compiler was designed in the late 60s, when six-bit
//! character sets were common, so it did not make provision for lower case
//! letters. Nowadays, of course, we need to deal with both upper and lower case
//! alphabets in a convenient way, especially in a program like `DVItype`.
//! So we shall assume that the Pascal system being used for `DVItype`
//! has a character set containing at least the standard visible characters
//! of ASCII code (`"!"` through `"~"`).
//!
//! Some Pascal compilers use the original name `char` for the data type
//! associated with the characters in text files, while other Pascals
//! consider `char` to be a 64-element subrange of a larger data type that has
//! some other name.  In order to accommodate this difference, we shall use
//! the name `text_char` to stand for the data type of the characters in the
//! output file.  We shall also assume that `text_char` consists of
//! the elements `chr(first_text_char)` through `chr(last_text_char)`,
//! inclusive. The following definitions should be adjusted if necessary.
//!
//! ## §10
//!
//! The `DVItype` processor converts between ASCII code and
//! the user’s external character set by means of arrays [`xord`] and [`xchr`]
//! that are analogous to Pascal’s `ord` and `chr` functions.
//!
//! ## §11
//!
//! Under our assumption that the visible characters of standard ASCII are
//! all present, the following assignment statements initialize the
//! [`xchr`] array properly, without needing any system-dependent changes.
//!
//! ## §12
//!
//! The following system-independent code makes the [`xord`] array contain a
//! suitable inverse to the information in [`xchr`].
//!
//! [`xchr`]: field@crate::chars::Chars::xchr
//! [`xord`]: field@crate::chars::Chars::xord

use pascal_rt::boxed;

/// Ordinal number of the smallest element of `text_char`.
///
/// §9
pub const FIRST_TEXT_CHAR: i32 = 0;

/// Ordinal number of the largest element of `text_char`.
///
/// §9
pub const LAST_TEXT_CHAR: i32 = 127;

/// The character set, and its conversion to and from ASCII.
pub struct Chars {
    /// Specifies conversion of input characters.
    ///
    /// §10
    pub xord: Box<[u8]>,
    /// Specifies conversion of output characters.
    ///
    /// §10
    pub xchr: Box<[u8]>,
}

impl Default for Chars {
    fn default() -> Self {
        Chars {
            xord: boxed(256),
            xchr: boxed(256),
        }
    }
}
