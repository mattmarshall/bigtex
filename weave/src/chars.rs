//! The character set, and its conversion to and from ASCII.
//!
//! # The character set
//!
//! Part 2 of the book, §11 to §18.
//!
//! ## §11
//!
//! One of the main goals in the design of `WEB` has been to make it readily
//! portable between a wide variety of computers. Yet `WEB` by its very
//! nature must use a greater variety of characters than most computer
//! programs deal with, and character encoding is one of the areas in which
//! existing machines differ most widely from each other.
//!
//! To resolve this problem, all input to `WEAVE` and `TANGLE` is
//! converted to an internal eight-bit code that is essentially standard
//! ASCII, the “American Standard Code for Information Interchange.”
//! The conversion is done immediately when each character is read in.
//! Conversely, characters are converted from ASCII to the user’s external
//! representation just before they are output. (The original ASCII code
//! was seven bits only; `WEB` now allows eight bits in an attempt to
//! keep up with modern times.)
//!
//! Such an internal code is relevant to users of `WEB` only because it is
//! the code used for preprocessed constants like `"A"`. If you are writing
//! a program in `WEB` that makes use of such one-character constants, you
//! should convert your input to ASCII form, like `WEAVE` and `TANGLE` do.
//! Otherwise `WEB`’s internal coding scheme does not affect you.
//!
//! Here is a table of the standard visible ASCII codes:
//!
//! ~~~text
//! \def\:{\char\count255\global\advance\count255 by 1}
//! \count255='40
//! \vbox{
//! \hbox{\hbox to 40pt{\it\hfill0\/\hfill}%
//! \hbox to 40pt{\it\hfill1\/\hfill}%
//! \hbox to 40pt{\it\hfill2\/\hfill}%
//! \hbox to 40pt{\it\hfill3\/\hfill}%
//! \hbox to 40pt{\it\hfill4\/\hfill}%
//! \hbox to 40pt{\it\hfill5\/\hfill}%
//! \hbox to 40pt{\it\hfill6\/\hfill}%
//! \hbox to 40pt{\it\hfill7\/\hfill}}
//! \vskip 4pt
//! \hrule
//! \def\^{\vrule height 10.5pt depth 4.5pt}
//! \halign{\hbox to 0pt{\hskip -24pt\O{#0}\hfill}&\^
//! \hbox to 40pt{\tt\hfill#\hfill\^}&
//! &\hbox to 40pt{\tt\hfill#\hfill\^}\cr
//! 04&\:&\:&\:&\:&\:&\:&\:&\:\cr\noalign{\hrule}
//! 05&\:&\:&\:&\:&\:&\:&\:&\:\cr\noalign{\hrule}
//! 06&\:&\:&\:&\:&\:&\:&\:&\:\cr\noalign{\hrule}
//! 07&\:&\:&\:&\:&\:&\:&\:&\:\cr\noalign{\hrule}
//! 10&\:&\:&\:&\:&\:&\:&\:&\:\cr\noalign{\hrule}
//! 11&\:&\:&\:&\:&\:&\:&\:&\:\cr\noalign{\hrule}
//! 12&\:&\:&\:&\:&\:&\:&\:&\:\cr\noalign{\hrule}
//! 13&\:&\:&\:&\:&\:&\:&\:&\:\cr\noalign{\hrule}
//! 14&\:&\:&\:&\:&\:&\:&\:&\:\cr\noalign{\hrule}
//! 15&\:&\:&\:&\:&\:&\:&\:&\:\cr\noalign{\hrule}
//! 16&\:&\:&\:&\:&\:&\:&\:&\:\cr\noalign{\hrule}
//! 17&\:&\:&\:&\:&\:&\:&\:\cr}
//! \hrule width 280pt}
//! ~~~
//!
//! (Actually, of course, code 0o040 is an invisible blank space.)  Code 0o136
//! was once an upward arrow (``), and code 0o137 was
//! once a left arrow (`^`\^X), in olden times when the first draft
//! of ASCII code was prepared; but `WEB` works with today’s standard
//! ASCII in which those codes represent circumflex and underline as shown.
//!
//! ## §12
//!
//! The original Pascal compiler was designed in the late 60s, when six-bit
//! character sets were common, so it did not make provision for lowercase
//! letters. Nowadays, of course, we need to deal with both capital and small
//! letters in a convenient way, so `WEB` assumes that it is being used
//! with a Pascal whose character set contains at least the characters of
//! standard ASCII as listed above. Some Pascal compilers use the original
//! name `char` for the data type associated with the characters in text files,
//! while other Pascals consider `char` to be a 64-element subrange of a larger
//! data type that has some other name.
//!
//! In order to accommodate this difference, we shall use the name `text_char`
//! to stand for the data type of the characters in the input and output
//! files.  We shall also assume that `text_char` consists of the elements
//! `chr(first_text_char)` through `chr(last_text_char)`, inclusive. The
//! following definitions should be adjusted if necessary.
//!
//! ## §13
//!
//! The `WEAVE` and `TANGLE` processors convert between ASCII code and
//! the user’s external character set by means of arrays [`xord`] and [`xchr`]
//! that are analogous to Pascal’s `ord` and `chr` functions.
//!
//! ## §14
//!
//! If we assume that every system using `WEB` is able to read and write the
//! visible characters of standard ASCII (although not necessarily using the
//! ASCII codes to represent them), the following assignment statements initialize
//! most of the [`xchr`] array properly, without needing any system-dependent
//! changes. For example, the statement `xchr[@'101]:='A'` that appears
//! in the present `WEB` file might be encoded in, say, EBCDIC code
//! on the external medium on which it resides, but `TANGLE` will convert from
//! this external code to ASCII and back again. Therefore the assignment
//! statement `XCHR[65]:='A'` will appear in the corresponding Pascal file,
//! and Pascal will compile this statement so that `xchr[65]` receives the
//! character `A` in the external (`char`) code. Note that it would be quite
//! incorrect to say `xchr[@'101]:="A"`, because `"A"` is a constant of
//! type `integer`, not `char`, and because we have `"A"=65` regardless of
//! the external character set.
//!
//! ## §15
//!
//! Some of the ASCII codes below 0o40 have been given symbolic names in
//! `WEAVE` and `TANGLE` because they are used with a special meaning.
//!
//! ## §16
//!
//! When we initialize the [`xord`] array and the remaining parts of [`xchr`],
//! it will be convenient to make use of an index variable, `i`.
//!
//! ## §17
//!
//! Here now is the system-dependent part of the character set.
//! If `WEB` is being implemented on a garden-variety Pascal for which
//! only standard ASCII codes will appear in the input and output files, you
//! don’t need to make any changes here. But if you have, for example, an extended
//! character set like the one in Appendix C of *The TeXbook*, the first
//! line of code in this module should be changed to
//!
//! ~~~text
//! for i:=1 to 0o37 do xchr[i]:=chr(i);
//! ~~~
//!
//! `WEB`’s character set is essentially identical to TeX’s, even with respect to
//! characters less than 0o40.
//!
//! Changes to the present module will make `WEB` more friendly on computers
//! that have an extended character set, so that one can type things like
//! `^`\^Z instead of `<>`. If you have an extended set of characters that
//! are easily incorporated into text files, you can assign codes arbitrarily
//! here, giving an [`xchr`] equivalent to whatever characters the users of
//! `WEB` are allowed to have in their input files, provided that unsuitable
//! characters do not correspond to special codes like `carriage_return`
//! that are listed above.
//!
//! (The present file `WEAVE.WEB` does not contain any of the non-ASCII
//! characters, because it is intended to be used with all implementations of
//! `WEB`.  It was originally created on a Stanford system that has a
//! convenient extended character set, then “sanitized” by applying another
//! program that transliterated all of the non-standard characters into
//! standard equivalents.)
//!
//! ## §18
//!
//! The following system-independent code makes the [`xord`] array contain a
//! suitable inverse to the information in [`xchr`].
//!
//! [`xchr`]: field@crate::chars::Chars::xchr
//! [`xord`]: field@crate::chars::Chars::xord

use crate::phases::one::NextControl;
use pascal_rt::boxed;

/// Equivalent to ‘`and`’.
///
/// §15
pub const AND_SIGN: NextControl = NextControl(4);

/// Equivalent to ‘`==`’.
///
/// §15
pub const EQUIVALENCE_SIGN: NextControl = NextControl(30);

/// Ordinal number of the smallest element of `text_char`.
///
/// §12
pub const FIRST_TEXT_CHAR: i32 = 0;

/// Equivalent to ‘`>=`’.
///
/// §15
pub const GREATER_OR_EQUAL: NextControl = NextControl(29);

/// Ordinal number of the largest element of `text_char`.
///
/// §12
pub const LAST_TEXT_CHAR: i32 = 255;

/// Equivalent to ‘`:=`’.
///
/// §15
pub const LEFT_ARROW: NextControl = NextControl(24);

/// Equivalent to ‘`<=`’.
///
/// §15
pub const LESS_OR_EQUAL: NextControl = NextControl(28);

/// Equivalent to ‘`<>`’.
///
/// §15
pub const NOT_EQUAL: NextControl = NextControl(26);

/// Equivalent to ‘`not`’.
///
/// §15
pub const NOT_SIGN: NextControl = NextControl(5);

/// Equivalent to ‘`or`’.
///
/// §15
pub const OR_SIGN: NextControl = NextControl(31);

/// Equivalent to ‘`in`’.
///
/// §15
pub const SET_ELEMENT_SIGN: NextControl = NextControl(6);

/// ASCII code used as tab-skip.
///
/// §15
pub const TAB_MARK: i32 = 9;

/// The character set, and its conversion to and from ASCII.
pub struct Chars {
    /// Specifies conversion of input characters.
    ///
    /// §13
    pub xord: Box<[u8]>,
    /// Specifies conversion of output characters.
    ///
    /// §13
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
