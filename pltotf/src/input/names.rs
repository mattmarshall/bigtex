//! Scanning property names.
//!
//! Methods of [`Pltotf`]:
//!
//! - [`get_name`](crate::Pltotf::get_name): When a left parenthesis has been scanned, the following routine is used to interpret the keyword that follows, and to store the equivalent value in `cur_code`.
//!
//! # Scanning property names
//!
//! Part 5 of the book, §36 to §49.
//!
//! ## §36
//!
//! We have to figure out the meaning of names that appear in the `PL` file,
//! by looking them up in a dictionary of known keywords. Keyword number `n`
//! appears in locations `start[n]` through `start[n+1]-1` of an array called
//! [`dictionary`].
//!
//! ## §38
//!
//! When we are looking for a name, we put it into the [`cur_name`] array.
//! When we have found it, the corresponding [`start`] index will go into
//! the global variable [`name_ptr`].
//!
//! ## §39
//!
//! A conventional hash table with linear probing (cf. Algorithm 6.4L
//! in *The Art of Computer Programming*) is used for the dictionary
//! operations. If `nhash[h]=0`, the table position is empty, otherwise `nhash[h]`
//! points into the [`start`] array.
//!
//! ## §44
//!
//! The “meaning” of the keyword that begins at `start[k]` in the
//! dictionary is kept in `equiv[k]`. The numeric [`equiv`] codes are given
//! symbolic meanings by the following definitions.
//!
//! ## §46
//!
//! Here are the macros to load a name of up to 20 letters into the
//! dictionary. For example, the macro `load5` is used for five-letter keywords.
//!
//! ## §47
//!
//! (Thank goodness for keyboard macros in the text editor used to create this
//! `WEB` file.)
//!
//! [`cur_name`]: field@crate::input::names::Names::cur_name
//! [`dictionary`]: field@crate::input::names::Names::dictionary
//! [`equiv`]: field@crate::input::names::Names::equiv
//! [`name_ptr`]: field@crate::input::names::Names::name_ptr
//! [`start`]: field@crate::input::names::Names::start

use crate::Pltotf;
use pascal_rt::{boxed, code};

/// §44
pub const BOUNDARY_CHAR_CODE: CurCode = CurCode(11);

/// §44
pub const CHARACTER_CODE: CurCode = CurCode(12);

/// §44
pub const CHAR_DP_CODE: CurCode = CurCode(53);

/// §44
pub const CHAR_HT_CODE: CurCode = CurCode(52);

/// §44
pub const CHAR_IC_CODE: CurCode = CurCode(54);

/// §44
pub const CHAR_WD_CODE: CurCode = CurCode(51);

/// §44
pub const CHECK_SUM_CODE: CurCode = CurCode(1);

/// §44
pub const CODING_SCHEME_CODE: CurCode = CurCode(4);

/// §44
pub const COMMENT_CODE: CurCode = CurCode(0);

/// §44
pub const DEPTH: i32 = 3;

/// §44
pub const DESIGN_SIZE_CODE: CurCode = CurCode(2);

/// §44
pub const DESIGN_UNITS_CODE: CurCode = CurCode(3);

/// §44
pub const FACE_CODE: CurCode = CurCode(6);

/// §44
pub const FAMILY_CODE: CurCode = CurCode(5);

/// §44
pub const FONT_DIMEN_CODE: CurCode = CurCode(9);

/// Size of the hash table.
///
/// §39
pub const HASH_PRIME: i32 = 101;

/// §44
pub const HEADER_CODE: CurCode = CurCode(8);

/// §44
pub const HEIGHT: i32 = 2;

/// §44
pub const ITALIC: i32 = 4;

/// §44
pub const KRN_CODE: CurCode = CurCode(73);

/// §44
pub const LABEL_CODE: CurCode = CurCode(70);

/// §44
pub const LIG_CODE: CurCode = CurCode(74);

/// §44
pub const LIG_TABLE_CODE: CurCode = CurCode(10);

/// Length of `DEFAULTRULETHICKNESS`.
///
/// §38
pub const LONGEST_NAME: i32 = 20;

/// §44
pub const NEXT_LARGER_CODE: CurCode = CurCode(55);

/// §44
pub const PARAMETER_CODE: CurCode = CurCode(20);

/// §44
pub const SEVEN_BIT_SAFE_FLAG_CODE: CurCode = CurCode(7);

/// §44
pub const SKIP_CODE: CurCode = CurCode(72);

/// §44
pub const STOP_CODE: CurCode = CurCode(71);

/// §44
pub const VAR_CHAR_CODE: CurCode = CurCode(56);

/// §44
pub const WIDTH: i32 = 1;

/// Equivalent most recently found in `equiv`.
///
/// §44
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CurCode(pub i32);

code!(CurCode);

/// Scanning property names.
pub struct Names {
    /// §36
    pub start: Box<[u16]>,
    /// §36
    pub dictionary: Box<[u8]>,
    /// The first available place in [`start`].
    ///
    /// §36
    ///
    /// [`start`]: field@crate::input::names::Names::start
    pub start_ptr: i32,
    /// The first available place in [`dictionary`].
    ///
    /// §36
    ///
    /// [`dictionary`]: field@crate::input::names::Names::dictionary
    pub dict_ptr: i32,
    /// A name to look up.
    ///
    /// §38
    pub cur_name: Box<[u8]>,
    /// Its length.
    ///
    /// §38
    pub name_length: i32,
    /// Its ordinal number in the dictionary.
    ///
    /// §38
    pub name_ptr: i32,
    /// §39
    pub nhash: Box<[u8]>,
    /// Current position in the hash table.
    ///
    /// §39
    pub cur_hash: i32,
    /// §44
    pub equiv: Box<[u8]>,
    /// Equivalent most recently found in [`equiv`].
    ///
    /// §44
    ///
    /// [`equiv`]: field@crate::input::names::Names::equiv
    pub cur_code: CurCode,
}

impl Default for Names {
    fn default() -> Self {
        Names {
            start: boxed(88),
            dictionary: boxed(601),
            start_ptr: 0,
            dict_ptr: 0,
            cur_name: boxed(20),
            name_length: 0,
            name_ptr: 0,
            nhash: boxed(101),
            cur_hash: 0,
            equiv: boxed(89),
            cur_code: CurCode(0),
        }
    }
}

impl Names {
    /// Finds [`cur_name`] in the dictionary.
    ///
    /// Since there is no chance of the hash table overflowing, the procedure
    /// is very simple. After `lookup` has done its work, [`cur_hash`] will point
    /// to the place where the given name was found, or where it should be inserted.
    ///
    /// §42
    ///
    /// [`cur_hash`]: field@crate::input::names::Names::cur_hash
    /// [`cur_name`]: field@crate::input::names::Names::cur_name
    pub fn lookup(&mut self) {
        let mut k: i32 = 0;
        let mut j: i32 = 0;
        let mut not_found: bool = false;
        self.cur_hash = self.cur_name[0] as i32;
        for i0 in 2..=self.name_length {
            k = i0;
            self.cur_hash = (self.cur_hash + self.cur_hash
                + self.cur_name[(k - 1) as usize] as i32) % HASH_PRIME;
        }
        not_found = true;
        while not_found {
            if self.cur_hash == 0 {
                self.cur_hash = 100;
            } else {
                self.cur_hash -= 1;
            };
            if self.nhash[self.cur_hash as usize] as i32 == 0 {
                not_found = false;
            } else {
                j = self.start[(self.nhash[self.cur_hash as usize] as i32 - 1) as usize]
                    as i32;
                if self
                    .start[(self.nhash[self.cur_hash as usize] as i32 + 1 - 1) as usize]
                    as i32 == j + self.name_length
                {
                    not_found = false;
                    for i1 in 1..=self.name_length {
                        k = i1;
                        if self.dictionary[(j + k - 1) as usize] as i32
                            != self.cur_name[(k - 1) as usize] as i32
                        {
                            not_found = true;
                        }
                    }
                }
            };
        }
        self.name_ptr = self.nhash[self.cur_hash as usize] as i32;
    }

    /// [`cur_name`] goes into the dictionary.
    ///
    /// We have to get the keywords into the hash table and into the dictionary in
    /// the first place (sigh). The procedure that does this has the desired
    /// [`equiv`] code as a parameter. In order to facilitate `WEB` macro writing
    /// for the initialization, the keyword being initialized is placed into the
    /// last positions of [`cur_name`], instead of the first positions.
    ///
    /// §45
    ///
    /// [`cur_name`]: field@crate::input::names::Names::cur_name
    /// [`equiv`]: field@crate::input::names::Names::equiv
    pub fn enter_name(&mut self, mut v: CurCode) {
        let mut k: i32 = 0;
        for i0 in 1..=self.name_length {
            k = i0;
            self.cur_name[(k - 1) as usize] = self
                .cur_name[(k + LONGEST_NAME - self.name_length - 1) as usize] as i32
                as u8;
        }
        self.lookup();
        self.nhash[self.cur_hash as usize] = self.start_ptr as u8;
        self.equiv[self.start_ptr as usize] = v.0 as u8;
        for i1 in 1..=self.name_length {
            k = i1;
            self.dictionary[self.dict_ptr as usize] = self.cur_name[(k - 1) as usize]
                as i32 as u8;
            self.dict_ptr += 1;
        }
        self.start_ptr += 1;
        self.start[(self.start_ptr - 1) as usize] = self.dict_ptr as u16;
    }
}

/// # Scanning property names
///
/// See [`input::names`](crate::input::names).
impl Pltotf {
    /// When a left parenthesis has been scanned, the following routine
    /// is used to interpret the keyword that follows, and to store the
    /// equivalent value in [`cur_code`].
    ///
    /// §49
    ///
    /// [`cur_code`]: field@crate::input::names::Names::cur_code
    pub fn get_name(&mut self) {
        self.input.loc += 1;
        self.input.level += 1;
        self.scanner.cur_char = 32;
        while self.scanner.cur_char == 32 {
            self.get_next();
        }
        if self.scanner.cur_char > 41 || self.scanner.cur_char < 40 {
            self.input.loc -= 1;
        }
        self.names.name_length = 0;
        self.get_keyword_char();
        while self.scanner.cur_char != 32 {
            if self.names.name_length == LONGEST_NAME {
                self.names.cur_name[0] = 88;
            } else {
                self.names.name_length += 1;
            };
            self.names.cur_name[(self.names.name_length - 1) as usize] = self
                .scanner
                .cur_char as u8;
            self.get_keyword_char();
        }
        self.names.lookup();
        if self.names.name_ptr == 0 {
            if self.input.chars_on_line > 0 {
                self.output.output.write_char(b' ');
                self.output.output.write_ln();
            }
            self.output.output.write_text(b"Sorry, I don't know that property name");
            self.input.show_error_context(&mut self.output);
        }
        self.names.cur_code = CurCode(
            self.names.equiv[self.names.name_ptr as usize] as i32,
        );
    }
}
