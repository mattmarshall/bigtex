//! Part 5: Scanning property names
//!
//! # §36
//!
//! We have to figure out the meaning of names that appear in the `PL` file,
//! by looking them up in a dictionary of known keywords. Keyword number `n`
//! appears in locations `start[n]` through `start[n+1]-1` of an array called
//! `dictionary`.
//!
//! # §38
//!
//! When we are looking for a name, we put it into the `cur_name` array.
//! When we have found it, the corresponding `start` index will go into
//! the global variable `name_ptr`.
//!
//! # §39
//!
//! A conventional hash table with linear probing (cf. Algorithm 6.4L
//! in *The Art of Computer Programming*) is used for the dictionary
//! operations. If `nhash[h]=0`, the table position is empty, otherwise `nhash[h]`
//! points into the `start` array.
//!
//! # §44
//!
//! The “meaning” of the keyword that begins at `start[k]` in the
//! dictionary is kept in `equiv[k]`. The numeric `equiv` codes are given
//! symbolic meanings by the following definitions.
//!
//! # §46
//!
//! Here are the macros to load a name of up to 20 letters into the
//! dictionary. For example, the macro `load5` is used for five-letter keywords.
//!
//! # §47
//!
//! (Thank goodness for keyboard macros in the text editor used to create this
//! `WEB` file.)
use super::*;
/// §44
pub const BOUNDARY_CHAR_CODE: i32 = 11;
/// §44
pub const CHARACTER_CODE: i32 = 12;
/// §44
pub const CHAR_DP_CODE: i32 = 53;
/// §44
pub const CHAR_HT_CODE: i32 = 52;
/// §44
pub const CHAR_IC_CODE: i32 = 54;
/// §44
pub const CHAR_WD_CODE: i32 = 51;
/// §44
pub const CHECK_SUM_CODE: i32 = 1;
/// §44
pub const CODING_SCHEME_CODE: i32 = 4;
/// §44
pub const COMMENT_CODE: i32 = 0;
/// §44
pub const DEPTH: i32 = 3;
/// §44
pub const DESIGN_SIZE_CODE: i32 = 2;
/// §44
pub const DESIGN_UNITS_CODE: i32 = 3;
/// §44
pub const FACE_CODE: i32 = 6;
/// §44
pub const FAMILY_CODE: i32 = 5;
/// §44
pub const FONT_DIMEN_CODE: i32 = 9;
/// Size of the hash table.
///
/// §39
pub const HASH_PRIME: i32 = 101;
/// §44
pub const HEADER_CODE: i32 = 8;
/// §44
pub const HEIGHT: i32 = 2;
/// §44
pub const ITALIC: i32 = 4;
/// §44
pub const KRN_CODE: i32 = 73;
/// §44
pub const LABEL_CODE: i32 = 70;
/// §44
pub const LIG_CODE: i32 = 74;
/// §44
pub const LIG_TABLE_CODE: i32 = 10;
/// Length of `DEFAULTRULETHICKNESS`.
///
/// §38
pub const LONGEST_NAME: i32 = 20;
/// §44
pub const NEXT_LARGER_CODE: i32 = 55;
/// §44
pub const PARAMETER_CODE: i32 = 20;
/// §44
pub const SEVEN_BIT_SAFE_FLAG_CODE: i32 = 7;
/// §44
pub const SKIP_CODE: i32 = 72;
/// §44
pub const STOP_CODE: i32 = 71;
/// §44
pub const VAR_CHAR_CODE: i32 = 56;
/// §44
pub const WIDTH: i32 = 1;
impl Pltotf {
    /// Finds `cur_name` in the dictionary.
    ///
    /// Since there is no chance of the hash table overflowing, the procedure
    /// is very simple. After `lookup` has done its work, `cur_hash` will point
    /// to the place where the given name was found, or where it should be inserted.
    ///
    /// §42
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
                j = self
                    .start[(self.nhash[self.cur_hash as usize] as i32 - 1) as usize]
                    as i32;
                if self
                    .start[(self.nhash[self.cur_hash as usize] as i32 + 1 - 1)
                    as usize] as i32 == j + self.name_length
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
    /// `cur_name` goes into the dictionary.
    ///
    /// We have to get the keywords into the hash table and into the dictionary in
    /// the first place (sigh). The procedure that does this has the desired
    /// `equiv` code as a parameter. In order to facilitate `WEB` macro writing
    /// for the initialization, the keyword being initialized is placed into the
    /// last positions of `cur_name`, instead of the first positions.
    ///
    /// §45
    pub fn enter_name(&mut self, mut v: i32) {
        let mut k: i32 = 0;
        for i0 in 1..=self.name_length {
            k = i0;
            self.cur_name[(k - 1) as usize] = self
                .cur_name[(k + LONGEST_NAME - self.name_length - 1) as usize] as i32
                as u8;
        }
        self.lookup();
        self.nhash[self.cur_hash as usize] = self.start_ptr as u8;
        self.equiv[self.start_ptr as usize] = v as u8;
        for i1 in 1..=self.name_length {
            k = i1;
            self.dictionary[self.dict_ptr as usize] = self.cur_name[(k - 1) as usize]
                as i32 as u8;
            self.dict_ptr += 1;
        }
        self.start_ptr += 1;
        self.start[(self.start_ptr - 1) as usize] = self.dict_ptr as u16;
    }
    /// When a left parenthesis has been scanned, the following routine
    /// is used to interpret the keyword that follows, and to store the
    /// equivalent value in `cur_code`.
    ///
    /// §49
    pub fn get_name(&mut self) {
        self.loc += 1;
        self.level += 1;
        self.cur_char = 32;
        while self.cur_char == 32 {
            self.get_next();
        }
        if self.cur_char > 41 || self.cur_char < 40 {
            self.loc -= 1;
        }
        self.name_length = 0;
        self.get_keyword_char();
        while self.cur_char != 32 {
            if self.name_length == LONGEST_NAME {
                self.cur_name[0] = 88;
            } else {
                self.name_length += 1;
            };
            self.cur_name[(self.name_length - 1) as usize] = self.cur_char as u8;
            self.get_keyword_char();
        }
        self.lookup();
        if self.name_ptr == 0 {
            if self.chars_on_line > 0 {
                self.output.write_char(b' ');
                self.output.write_ln();
            }
            self.output.write_text(b"Sorry, I don't know that property name");
            self.show_error_context();
        }
        self.cur_code = self.equiv[self.name_ptr as usize] as i32;
    }
}
