//! The character set, and its conversion to and from ASCII.
//!
//! # The character set
//!
//! Part 2 of the book, §17 to §23.
//!
//! ## §17
//!
//! In order to make METAFONT readily portable to a wide variety of
//! computers, all of its input text is converted to an internal eight-bit
//! code that includes standard ASCII, the “American Standard Code for
//! Information Interchange.”  This conversion is done immediately when each
//! character is read in. Conversely, characters are converted from ASCII to
//! the user’s external representation just before they are output to a
//! text file.
//!
//! Such an internal code is relevant to users of METAFONT only with respect to
//! the `char` and `ASCII` operations, and the comparison of strings.
//!
//! ## §18
//!
//! Characters of text that have been converted to METAFONT’s internal form
//! are said to be of type `ASCII_code`, which is a subrange of the integers.
//!
//! ## §19
//!
//! The original Pascal compiler was designed in the late 60s, when six-bit
//! character sets were common, so it did not make provision for lowercase
//! letters. Nowadays, of course, we need to deal with both capital and small
//! letters in a convenient way, especially in a program for font design;
//! so the present specification of METAFONT has been written under the assumption
//! that the Pascal compiler and run-time system permit the use of text files
//! with more than 64 distinguishable characters. More precisely, we assume that
//! the character set contains at least the letters and symbols associated
//! with ASCII codes 0o40 through 0o176; all of these characters are now
//! available on most computer terminals.
//!
//! Since we are dealing with more characters than were present in the first
//! Pascal compilers, we have to decide what to call the associated data
//! type. Some Pascals use the original name `char` for the
//! characters in text files, even though there now are more than 64 such
//! characters, while other Pascals consider `char` to be a 64-element
//! subrange of a larger data type that has some other name.
//!
//! In order to accommodate this difference, we shall use the name `text_char`
//! to stand for the data type of the characters that are converted to and
//! from `ASCII_code` when they are input and output. We shall also assume
//! that `text_char` consists of the elements `chr(first_text_char)` through
//! `chr(last_text_char)`, inclusive. The following definitions should be
//! adjusted if necessary.
//!
//! ## §20
//!
//! The METAFONT processor converts between ASCII code and
//! the user’s external character set by means of arrays [`xord`] and [`xchr`]
//! that are analogous to Pascal’s `ord` and `chr` functions.
//!
//! ## §21
//!
//! Since we are assuming that our Pascal system is able to read and
//! write the visible characters of standard ASCII (although not
//! necessarily using the ASCII codes to represent them), the following
//! assignment statements initialize the standard part of the [`xchr`] array
//! properly, without needing any system-dependent changes. On the other
//! hand, it is possible to implement METAFONT with less complete character
//! sets, and in such cases it will be necessary to change something here.
//!
//! ## §22
//!
//! The ASCII code is “standard” only to a certain extent, since many
//! computer installations have found it advantageous to have ready access
//! to more than 94 printing characters.  If METAFONT is being used
//! on a garden-variety Pascal for which only standard ASCII
//! codes will appear in the input and output files, it doesn’t really matter
//! what codes are specified in `xchr[0..0o37]`, but the safest policy is to
//! blank everything out by using the code shown below.
//!
//! However, other settings of [`xchr`] will make METAFONT more friendly on
//! computers that have an extended character set, so that users can type things
//! like ‘`^`\^Z’ instead of ‘`<>`’.
//! People with extended character sets can
//! assign codes arbitrarily, giving an [`xchr`] equivalent to whatever
//! characters the users of METAFONT are allowed to have in their input files.
//! Appropriate changes to METAFONT’s [`char_class`] table should then be made.
//! (Unlike TeX, each installation of METAFONT has a fixed assignment of category
//! codes, called the [`char_class`].) Such changes make portability of programs
//! more difficult, so they should be introduced cautiously if at all.
//!
//! ## §23
//!
//! The following system-independent code makes the [`xord`] array contain a
//! suitable inverse to the information in [`xchr`]. Note that if `xchr[i]=xchr[j]`
//! where `i<j<0o177`, the value of `xord[xchr[i]]` will turn out to be
//! `j` or more; hence, standard ASCII code numbers will be used instead of
//! codes below 0o40 in case there is a coincidence.
//!
//! [`char_class`]: field@crate::symbols::commands::Internals::char_class
//! [`xchr`]: field@crate::strings::chars::Chars::xchr
//! [`xord`]: field@crate::strings::chars::Chars::xord

use pascal_rt::boxed;

/// Ordinal number of the smallest element of `text_char`.
///
/// §19
pub const FIRST_TEXT_CHAR: i32 = 0;

/// Ordinal number of the largest element of `text_char`.
///
/// §19
pub const LAST_TEXT_CHAR: i32 = 255;

/// The character set, and its conversion to and from ASCII.
pub struct Chars {
    /// Specifies conversion of input characters.
    ///
    /// §20
    pub xord: Box<[u8]>,
    /// Specifies conversion of output characters.
    ///
    /// §20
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
