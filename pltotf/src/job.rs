//! The main program.
//!
//! Methods of [`Pltotf`]:
//!
//! - [`read_lig_kern`](crate::Pltotf::read_lig_kern)
//! - [`read_char_info`](crate::Pltotf::read_char_info)
//! - [`read_input`](crate::Pltotf::read_input)
//! - [`corr_and_check`](crate::Pltotf::corr_and_check)
//! - [`main_program`](crate::Pltotf::main_program): Here is where `PLtoTF` begins and ends.
//!
//! # The main program
//!
//! Part 11 of the book, §146 to §147.
//!
//! # System-dependent changes
//!
//! Part 12 of the book, §148 to §148.
//!
//! ## §148
//!
//! This section should be replaced, if necessary, by changes to the program
//! that are necessary to make `PLtoTF` work at a particular installation.
//! It is usually best to design your change file so that all changes to
//! previous sections preserve the section numbering; then everybody’s version
//! will be consistent with the printed program. More extensive changes,
//! which introduce new sections, can be inserted here; then only the index
//! itself will get a new section number.
//!
//! # Index
//!
//! Part 13 of the book, §149.
//!
//! ## §149
//!
//! Pointers to error messages appear here together with the section numbers
//! where each identifier is used.

use crate::Pltotf;
use crate::config::{HASH_SIZE, MAX_HEADER_BYTES, MAX_KERNS, MAX_LIG_STEPS, MAX_PARAM_WORDS};
use crate::input::names::*;
use crate::input::numbers::FixWord;
use crate::properties::{
    CHECK_SUM_LOC, CODING_SCHEME_LOC, EXT_TAG, FAMILY_LOC, HeaderIndex, LIG_TAG, LIST_TAG, NO_TAG,
    Pointer,
};
use crate::properties::read::{KERN_FLAG, STOP_FLAG};
use crate::check::SIMPLE;
use pascal_rt::round;

impl Names {
    /// The routines sketched out so far need to be packaged into separate procedures,
    /// on some systems, since some Pascal compilers place a strict limit on the
    /// size of a routine. The packaging is done here in an attempt to avoid some
    /// system-dependent changes.
    ///
    /// §146
    pub fn param_enter(&mut self) {
        self.name_length = 5;
        self.cur_name[15] = 83;
        self.cur_name[16] = 76;
        self.cur_name[17] = 65;
        self.cur_name[18] = 78;
        self.cur_name[19] = 84;
        self.enter_name(CurCode(21));
        self.name_length = 5;
        self.cur_name[15] = 83;
        self.cur_name[16] = 80;
        self.cur_name[17] = 65;
        self.cur_name[18] = 67;
        self.cur_name[19] = 69;
        self.enter_name(CurCode(22));
        self.name_length = 7;
        self.cur_name[13] = 83;
        self.cur_name[14] = 84;
        self.cur_name[15] = 82;
        self.cur_name[16] = 69;
        self.cur_name[17] = 84;
        self.cur_name[18] = 67;
        self.cur_name[19] = 72;
        self.enter_name(CurCode(23));
        self.name_length = 6;
        self.cur_name[14] = 83;
        self.cur_name[15] = 72;
        self.cur_name[16] = 82;
        self.cur_name[17] = 73;
        self.cur_name[18] = 78;
        self.cur_name[19] = 75;
        self.enter_name(CurCode(24));
        self.name_length = 7;
        self.cur_name[13] = 88;
        self.cur_name[14] = 72;
        self.cur_name[15] = 69;
        self.cur_name[16] = 73;
        self.cur_name[17] = 71;
        self.cur_name[18] = 72;
        self.cur_name[19] = 84;
        self.enter_name(CurCode(25));
        self.name_length = 4;
        self.cur_name[16] = 81;
        self.cur_name[17] = 85;
        self.cur_name[18] = 65;
        self.cur_name[19] = 68;
        self.enter_name(CurCode(26));
        self.name_length = 10;
        self.cur_name[10] = 69;
        self.cur_name[11] = 88;
        self.cur_name[12] = 84;
        self.cur_name[13] = 82;
        self.cur_name[14] = 65;
        self.cur_name[15] = 83;
        self.cur_name[16] = 80;
        self.cur_name[17] = 65;
        self.cur_name[18] = 67;
        self.cur_name[19] = 69;
        self.enter_name(CurCode(27));
        self.name_length = 4;
        self.cur_name[16] = 78;
        self.cur_name[17] = 85;
        self.cur_name[18] = 77;
        self.cur_name[19] = 49;
        self.enter_name(CurCode(28));
        self.name_length = 4;
        self.cur_name[16] = 78;
        self.cur_name[17] = 85;
        self.cur_name[18] = 77;
        self.cur_name[19] = 50;
        self.enter_name(CurCode(29));
        self.name_length = 4;
        self.cur_name[16] = 78;
        self.cur_name[17] = 85;
        self.cur_name[18] = 77;
        self.cur_name[19] = 51;
        self.enter_name(CurCode(30));
        self.name_length = 6;
        self.cur_name[14] = 68;
        self.cur_name[15] = 69;
        self.cur_name[16] = 78;
        self.cur_name[17] = 79;
        self.cur_name[18] = 77;
        self.cur_name[19] = 49;
        self.enter_name(CurCode(31));
        self.name_length = 6;
        self.cur_name[14] = 68;
        self.cur_name[15] = 69;
        self.cur_name[16] = 78;
        self.cur_name[17] = 79;
        self.cur_name[18] = 77;
        self.cur_name[19] = 50;
        self.enter_name(CurCode(32));
        self.name_length = 4;
        self.cur_name[16] = 83;
        self.cur_name[17] = 85;
        self.cur_name[18] = 80;
        self.cur_name[19] = 49;
        self.enter_name(CurCode(33));
        self.name_length = 4;
        self.cur_name[16] = 83;
        self.cur_name[17] = 85;
        self.cur_name[18] = 80;
        self.cur_name[19] = 50;
        self.enter_name(CurCode(34));
        self.name_length = 4;
        self.cur_name[16] = 83;
        self.cur_name[17] = 85;
        self.cur_name[18] = 80;
        self.cur_name[19] = 51;
        self.enter_name(CurCode(35));
        self.name_length = 4;
        self.cur_name[16] = 83;
        self.cur_name[17] = 85;
        self.cur_name[18] = 66;
        self.cur_name[19] = 49;
        self.enter_name(CurCode(36));
        self.name_length = 4;
        self.cur_name[16] = 83;
        self.cur_name[17] = 85;
        self.cur_name[18] = 66;
        self.cur_name[19] = 50;
        self.enter_name(CurCode(37));
        self.name_length = 7;
        self.cur_name[13] = 83;
        self.cur_name[14] = 85;
        self.cur_name[15] = 80;
        self.cur_name[16] = 68;
        self.cur_name[17] = 82;
        self.cur_name[18] = 79;
        self.cur_name[19] = 80;
        self.enter_name(CurCode(38));
        self.name_length = 7;
        self.cur_name[13] = 83;
        self.cur_name[14] = 85;
        self.cur_name[15] = 66;
        self.cur_name[16] = 68;
        self.cur_name[17] = 82;
        self.cur_name[18] = 79;
        self.cur_name[19] = 80;
        self.enter_name(CurCode(39));
        self.name_length = 6;
        self.cur_name[14] = 68;
        self.cur_name[15] = 69;
        self.cur_name[16] = 76;
        self.cur_name[17] = 73;
        self.cur_name[18] = 77;
        self.cur_name[19] = 49;
        self.enter_name(CurCode(40));
        self.name_length = 6;
        self.cur_name[14] = 68;
        self.cur_name[15] = 69;
        self.cur_name[16] = 76;
        self.cur_name[17] = 73;
        self.cur_name[18] = 77;
        self.cur_name[19] = 50;
        self.enter_name(CurCode(41));
        self.name_length = 10;
        self.cur_name[10] = 65;
        self.cur_name[11] = 88;
        self.cur_name[12] = 73;
        self.cur_name[13] = 83;
        self.cur_name[14] = 72;
        self.cur_name[15] = 69;
        self.cur_name[16] = 73;
        self.cur_name[17] = 71;
        self.cur_name[18] = 72;
        self.cur_name[19] = 84;
        self.enter_name(CurCode(42));
        self.name_length = 20;
        self.cur_name[0] = 68;
        self.cur_name[1] = 69;
        self.cur_name[2] = 70;
        self.cur_name[3] = 65;
        self.cur_name[4] = 85;
        self.cur_name[5] = 76;
        self.cur_name[6] = 84;
        self.cur_name[7] = 82;
        self.cur_name[8] = 85;
        self.cur_name[9] = 76;
        self.cur_name[10] = 69;
        self.cur_name[11] = 84;
        self.cur_name[12] = 72;
        self.cur_name[13] = 73;
        self.cur_name[14] = 67;
        self.cur_name[15] = 75;
        self.cur_name[16] = 78;
        self.cur_name[17] = 69;
        self.cur_name[18] = 83;
        self.cur_name[19] = 83;
        self.enter_name(CurCode(28));
        self.name_length = 13;
        self.cur_name[7] = 66;
        self.cur_name[8] = 73;
        self.cur_name[9] = 71;
        self.cur_name[10] = 79;
        self.cur_name[11] = 80;
        self.cur_name[12] = 83;
        self.cur_name[13] = 80;
        self.cur_name[14] = 65;
        self.cur_name[15] = 67;
        self.cur_name[16] = 73;
        self.cur_name[17] = 78;
        self.cur_name[18] = 71;
        self.cur_name[19] = 49;
        self.enter_name(CurCode(29));
        self.name_length = 13;
        self.cur_name[7] = 66;
        self.cur_name[8] = 73;
        self.cur_name[9] = 71;
        self.cur_name[10] = 79;
        self.cur_name[11] = 80;
        self.cur_name[12] = 83;
        self.cur_name[13] = 80;
        self.cur_name[14] = 65;
        self.cur_name[15] = 67;
        self.cur_name[16] = 73;
        self.cur_name[17] = 78;
        self.cur_name[18] = 71;
        self.cur_name[19] = 50;
        self.enter_name(CurCode(30));
        self.name_length = 13;
        self.cur_name[7] = 66;
        self.cur_name[8] = 73;
        self.cur_name[9] = 71;
        self.cur_name[10] = 79;
        self.cur_name[11] = 80;
        self.cur_name[12] = 83;
        self.cur_name[13] = 80;
        self.cur_name[14] = 65;
        self.cur_name[15] = 67;
        self.cur_name[16] = 73;
        self.cur_name[17] = 78;
        self.cur_name[18] = 71;
        self.cur_name[19] = 51;
        self.enter_name(CurCode(31));
        self.name_length = 13;
        self.cur_name[7] = 66;
        self.cur_name[8] = 73;
        self.cur_name[9] = 71;
        self.cur_name[10] = 79;
        self.cur_name[11] = 80;
        self.cur_name[12] = 83;
        self.cur_name[13] = 80;
        self.cur_name[14] = 65;
        self.cur_name[15] = 67;
        self.cur_name[16] = 73;
        self.cur_name[17] = 78;
        self.cur_name[18] = 71;
        self.cur_name[19] = 52;
        self.enter_name(CurCode(32));
        self.name_length = 13;
        self.cur_name[7] = 66;
        self.cur_name[8] = 73;
        self.cur_name[9] = 71;
        self.cur_name[10] = 79;
        self.cur_name[11] = 80;
        self.cur_name[12] = 83;
        self.cur_name[13] = 80;
        self.cur_name[14] = 65;
        self.cur_name[15] = 67;
        self.cur_name[16] = 73;
        self.cur_name[17] = 78;
        self.cur_name[18] = 71;
        self.cur_name[19] = 53;
        self.enter_name(CurCode(33));
    }

    /// Enter all names and their equivalents.
    ///
    /// §146
    pub fn name_enter(&mut self) {
        self.equiv[0] = COMMENT_CODE.0 as u8;
        self.name_length = 8;
        self.cur_name[12] = 67;
        self.cur_name[13] = 72;
        self.cur_name[14] = 69;
        self.cur_name[15] = 67;
        self.cur_name[16] = 75;
        self.cur_name[17] = 83;
        self.cur_name[18] = 85;
        self.cur_name[19] = 77;
        self.enter_name(CHECK_SUM_CODE);
        self.name_length = 10;
        self.cur_name[10] = 68;
        self.cur_name[11] = 69;
        self.cur_name[12] = 83;
        self.cur_name[13] = 73;
        self.cur_name[14] = 71;
        self.cur_name[15] = 78;
        self.cur_name[16] = 83;
        self.cur_name[17] = 73;
        self.cur_name[18] = 90;
        self.cur_name[19] = 69;
        self.enter_name(DESIGN_SIZE_CODE);
        self.name_length = 11;
        self.cur_name[9] = 68;
        self.cur_name[10] = 69;
        self.cur_name[11] = 83;
        self.cur_name[12] = 73;
        self.cur_name[13] = 71;
        self.cur_name[14] = 78;
        self.cur_name[15] = 85;
        self.cur_name[16] = 78;
        self.cur_name[17] = 73;
        self.cur_name[18] = 84;
        self.cur_name[19] = 83;
        self.enter_name(DESIGN_UNITS_CODE);
        self.name_length = 12;
        self.cur_name[8] = 67;
        self.cur_name[9] = 79;
        self.cur_name[10] = 68;
        self.cur_name[11] = 73;
        self.cur_name[12] = 78;
        self.cur_name[13] = 71;
        self.cur_name[14] = 83;
        self.cur_name[15] = 67;
        self.cur_name[16] = 72;
        self.cur_name[17] = 69;
        self.cur_name[18] = 77;
        self.cur_name[19] = 69;
        self.enter_name(CODING_SCHEME_CODE);
        self.name_length = 6;
        self.cur_name[14] = 70;
        self.cur_name[15] = 65;
        self.cur_name[16] = 77;
        self.cur_name[17] = 73;
        self.cur_name[18] = 76;
        self.cur_name[19] = 89;
        self.enter_name(FAMILY_CODE);
        self.name_length = 4;
        self.cur_name[16] = 70;
        self.cur_name[17] = 65;
        self.cur_name[18] = 67;
        self.cur_name[19] = 69;
        self.enter_name(FACE_CODE);
        self.name_length = 16;
        self.cur_name[4] = 83;
        self.cur_name[5] = 69;
        self.cur_name[6] = 86;
        self.cur_name[7] = 69;
        self.cur_name[8] = 78;
        self.cur_name[9] = 66;
        self.cur_name[10] = 73;
        self.cur_name[11] = 84;
        self.cur_name[12] = 83;
        self.cur_name[13] = 65;
        self.cur_name[14] = 70;
        self.cur_name[15] = 69;
        self.cur_name[16] = 70;
        self.cur_name[17] = 76;
        self.cur_name[18] = 65;
        self.cur_name[19] = 71;
        self.enter_name(SEVEN_BIT_SAFE_FLAG_CODE);
        self.name_length = 6;
        self.cur_name[14] = 72;
        self.cur_name[15] = 69;
        self.cur_name[16] = 65;
        self.cur_name[17] = 68;
        self.cur_name[18] = 69;
        self.cur_name[19] = 82;
        self.enter_name(HEADER_CODE);
        self.name_length = 9;
        self.cur_name[11] = 70;
        self.cur_name[12] = 79;
        self.cur_name[13] = 78;
        self.cur_name[14] = 84;
        self.cur_name[15] = 68;
        self.cur_name[16] = 73;
        self.cur_name[17] = 77;
        self.cur_name[18] = 69;
        self.cur_name[19] = 78;
        self.enter_name(FONT_DIMEN_CODE);
        self.name_length = 8;
        self.cur_name[12] = 76;
        self.cur_name[13] = 73;
        self.cur_name[14] = 71;
        self.cur_name[15] = 84;
        self.cur_name[16] = 65;
        self.cur_name[17] = 66;
        self.cur_name[18] = 76;
        self.cur_name[19] = 69;
        self.enter_name(LIG_TABLE_CODE);
        self.name_length = 12;
        self.cur_name[8] = 66;
        self.cur_name[9] = 79;
        self.cur_name[10] = 85;
        self.cur_name[11] = 78;
        self.cur_name[12] = 68;
        self.cur_name[13] = 65;
        self.cur_name[14] = 82;
        self.cur_name[15] = 89;
        self.cur_name[16] = 67;
        self.cur_name[17] = 72;
        self.cur_name[18] = 65;
        self.cur_name[19] = 82;
        self.enter_name(BOUNDARY_CHAR_CODE);
        self.name_length = 9;
        self.cur_name[11] = 67;
        self.cur_name[12] = 72;
        self.cur_name[13] = 65;
        self.cur_name[14] = 82;
        self.cur_name[15] = 65;
        self.cur_name[16] = 67;
        self.cur_name[17] = 84;
        self.cur_name[18] = 69;
        self.cur_name[19] = 82;
        self.enter_name(CHARACTER_CODE);
        self.name_length = 9;
        self.cur_name[11] = 80;
        self.cur_name[12] = 65;
        self.cur_name[13] = 82;
        self.cur_name[14] = 65;
        self.cur_name[15] = 77;
        self.cur_name[16] = 69;
        self.cur_name[17] = 84;
        self.cur_name[18] = 69;
        self.cur_name[19] = 82;
        self.enter_name(PARAMETER_CODE);
        self.name_length = 6;
        self.cur_name[14] = 67;
        self.cur_name[15] = 72;
        self.cur_name[16] = 65;
        self.cur_name[17] = 82;
        self.cur_name[18] = 87;
        self.cur_name[19] = 68;
        self.enter_name(CHAR_WD_CODE);
        self.name_length = 6;
        self.cur_name[14] = 67;
        self.cur_name[15] = 72;
        self.cur_name[16] = 65;
        self.cur_name[17] = 82;
        self.cur_name[18] = 72;
        self.cur_name[19] = 84;
        self.enter_name(CHAR_HT_CODE);
        self.name_length = 6;
        self.cur_name[14] = 67;
        self.cur_name[15] = 72;
        self.cur_name[16] = 65;
        self.cur_name[17] = 82;
        self.cur_name[18] = 68;
        self.cur_name[19] = 80;
        self.enter_name(CHAR_DP_CODE);
        self.name_length = 6;
        self.cur_name[14] = 67;
        self.cur_name[15] = 72;
        self.cur_name[16] = 65;
        self.cur_name[17] = 82;
        self.cur_name[18] = 73;
        self.cur_name[19] = 67;
        self.enter_name(CHAR_IC_CODE);
        self.name_length = 10;
        self.cur_name[10] = 78;
        self.cur_name[11] = 69;
        self.cur_name[12] = 88;
        self.cur_name[13] = 84;
        self.cur_name[14] = 76;
        self.cur_name[15] = 65;
        self.cur_name[16] = 82;
        self.cur_name[17] = 71;
        self.cur_name[18] = 69;
        self.cur_name[19] = 82;
        self.enter_name(NEXT_LARGER_CODE);
        self.name_length = 7;
        self.cur_name[13] = 86;
        self.cur_name[14] = 65;
        self.cur_name[15] = 82;
        self.cur_name[16] = 67;
        self.cur_name[17] = 72;
        self.cur_name[18] = 65;
        self.cur_name[19] = 82;
        self.enter_name(VAR_CHAR_CODE);
        self.name_length = 3;
        self.cur_name[17] = 84;
        self.cur_name[18] = 79;
        self.cur_name[19] = 80;
        self.enter_name(CurCode(57));
        self.name_length = 3;
        self.cur_name[17] = 77;
        self.cur_name[18] = 73;
        self.cur_name[19] = 68;
        self.enter_name(CurCode(58));
        self.name_length = 3;
        self.cur_name[17] = 66;
        self.cur_name[18] = 79;
        self.cur_name[19] = 84;
        self.enter_name(CurCode(59));
        self.name_length = 3;
        self.cur_name[17] = 82;
        self.cur_name[18] = 69;
        self.cur_name[19] = 80;
        self.enter_name(CurCode(60));
        self.name_length = 3;
        self.cur_name[17] = 69;
        self.cur_name[18] = 88;
        self.cur_name[19] = 84;
        self.enter_name(CurCode(60));
        self.name_length = 7;
        self.cur_name[13] = 67;
        self.cur_name[14] = 79;
        self.cur_name[15] = 77;
        self.cur_name[16] = 77;
        self.cur_name[17] = 69;
        self.cur_name[18] = 78;
        self.cur_name[19] = 84;
        self.enter_name(COMMENT_CODE);
        self.name_length = 5;
        self.cur_name[15] = 76;
        self.cur_name[16] = 65;
        self.cur_name[17] = 66;
        self.cur_name[18] = 69;
        self.cur_name[19] = 76;
        self.enter_name(LABEL_CODE);
        self.name_length = 4;
        self.cur_name[16] = 83;
        self.cur_name[17] = 84;
        self.cur_name[18] = 79;
        self.cur_name[19] = 80;
        self.enter_name(STOP_CODE);
        self.name_length = 4;
        self.cur_name[16] = 83;
        self.cur_name[17] = 75;
        self.cur_name[18] = 73;
        self.cur_name[19] = 80;
        self.enter_name(SKIP_CODE);
        self.name_length = 3;
        self.cur_name[17] = 75;
        self.cur_name[18] = 82;
        self.cur_name[19] = 78;
        self.enter_name(KRN_CODE);
        self.name_length = 3;
        self.cur_name[17] = 76;
        self.cur_name[18] = 73;
        self.cur_name[19] = 71;
        self.enter_name(LIG_CODE);
        self.name_length = 4;
        self.cur_name[16] = 47;
        self.cur_name[17] = 76;
        self.cur_name[18] = 73;
        self.cur_name[19] = 71;
        self.enter_name(CurCode(76));
        self.name_length = 5;
        self.cur_name[15] = 47;
        self.cur_name[16] = 76;
        self.cur_name[17] = 73;
        self.cur_name[18] = 71;
        self.cur_name[19] = 62;
        self.enter_name(CurCode(80));
        self.name_length = 4;
        self.cur_name[16] = 76;
        self.cur_name[17] = 73;
        self.cur_name[18] = 71;
        self.cur_name[19] = 47;
        self.enter_name(CurCode(75));
        self.name_length = 5;
        self.cur_name[15] = 76;
        self.cur_name[16] = 73;
        self.cur_name[17] = 71;
        self.cur_name[18] = 47;
        self.cur_name[19] = 62;
        self.enter_name(CurCode(79));
        self.name_length = 5;
        self.cur_name[15] = 47;
        self.cur_name[16] = 76;
        self.cur_name[17] = 73;
        self.cur_name[18] = 71;
        self.cur_name[19] = 47;
        self.enter_name(CurCode(77));
        self.name_length = 6;
        self.cur_name[14] = 47;
        self.cur_name[15] = 76;
        self.cur_name[16] = 73;
        self.cur_name[17] = 71;
        self.cur_name[18] = 47;
        self.cur_name[19] = 62;
        self.enter_name(CurCode(81));
        self.name_length = 7;
        self.cur_name[13] = 47;
        self.cur_name[14] = 76;
        self.cur_name[15] = 73;
        self.cur_name[16] = 71;
        self.cur_name[17] = 47;
        self.cur_name[18] = 62;
        self.cur_name[19] = 62;
        self.enter_name(CurCode(85));
        self.param_enter();
    }
}

/// # The main program
///
/// See [`job`](crate::job).
impl Pltotf {
    /// §146
    pub fn read_lig_kern(&mut self) {
        let mut krn_ptr: i32 = 0;
        let mut c: i32 = 0;
        self.reader.lk_step_ended = false;
        while self.input.level == 1 {
            while self.scanner.cur_char == 32 {
                self.get_next();
            }
            if self.scanner.cur_char == 40 {
                self.get_name();
                if self.names.cur_code == COMMENT_CODE {
                    self.skip_to_end_of_item();
                } else if self.names.cur_code < LABEL_CODE {
                    if self.input.chars_on_line > 0 {
                        self.output.output.write_char(b' ');
                        self.output.output.write_ln();
                    }
                    self.output
                        .output
                        .write_text(
                            b"This property name doesn't belong in a LIGTABLE list",
                        );
                    self.input.show_error_context(&mut self.output);
                    self.skip_to_end_of_item();
                } else {
                    match self.names.cur_code {
                        LABEL_CODE => {
                            while self.scanner.cur_char == 32 {
                                self.get_next();
                            }
                            if self.scanner.cur_char == 66 {
                                self.properties.set_bchar_label(self.properties.nl);
                                loop {
                                    self.get_next();
                                    if self.scanner.cur_char == 40
                                        || self.scanner.cur_char == 41
                                    {
                                        break;
                                    }
                                };
                            } else {
                                if self.scanner.cur_char > 41 || self.scanner.cur_char < 40
                                {
                                    self.input.loc -= 1;
                                }
                                c = self.get_byte();
                                self.input
                                    .check_tag(c, &mut self.output, &mut self.properties);
                                self.properties.char_tag[c as usize] = LIG_TAG as u8;
                                self.properties.char_remainder[c as usize] = self
                                    .properties
                                    .nl as u16;
                            };
                            if self.properties.min_nl <= self.properties.nl {
                                self.properties.min_nl = self.properties.nl + 1;
                            }
                            self.reader.lk_step_ended = false;
                        }
                        STOP_CODE => {
                            if !self.reader.lk_step_ended {
                                if self.input.chars_on_line > 0 {
                                    self.output.output.write_char(b' ');
                                    self.output.output.write_ln();
                                }
                                self.output
                                    .output
                                    .write_text(b"STOP must follow LIG or KRN");
                                self.input.show_error_context(&mut self.output);
                            } else {
                                self
                                    .properties
                                    .lig_kern[(self.properties.nl - 1) as usize]
                                    .b0 = STOP_FLAG;
                                self.reader.lk_step_ended = false;
                            };
                        }
                        SKIP_CODE => {
                            if !self.reader.lk_step_ended {
                                if self.input.chars_on_line > 0 {
                                    self.output.output.write_char(b' ');
                                    self.output.output.write_ln();
                                }
                                self.output
                                    .output
                                    .write_text(b"SKIP must follow LIG or KRN");
                                self.input.show_error_context(&mut self.output);
                            } else {
                                c = self.get_byte();
                                if c >= 128 {
                                    if self.input.chars_on_line > 0 {
                                        self.output.output.write_char(b' ');
                                        self.output.output.write_ln();
                                    }
                                    self.output
                                        .output
                                        .write_text(b"Maximum SKIP amount is 127");
                                    self.input.show_error_context(&mut self.output);
                                } else if self.properties.nl + c >= MAX_LIG_STEPS {
                                    if self.input.chars_on_line > 0 {
                                        self.output.output.write_char(b' ');
                                        self.output.output.write_ln();
                                    }
                                    self.output
                                        .output
                                        .write_text(b"Sorry, LIGTABLE too long for me to handle");
                                    self.input.show_error_context(&mut self.output);
                                } else {
                                    self
                                        .properties
                                        .lig_kern[(self.properties.nl - 1) as usize]
                                        .b0 = c;
                                    if self.properties.min_nl <= self.properties.nl + c {
                                        self.properties.min_nl = self.properties.nl + c + 1;
                                    }
                                };
                                self.reader.lk_step_ended = false;
                            };
                        }
                        KRN_CODE => {
                            self.properties.lig_kern[self.properties.nl as usize].b0 = 0;
                            self.properties.lig_kern[self.properties.nl as usize].b1 = self
                                .get_byte();
                            self.properties.kern[self.properties.nk as usize] = self
                                .get_fix();
                            krn_ptr = 0;
                            while self.properties.kern[krn_ptr as usize]
                                != self.properties.kern[self.properties.nk as usize]
                            {
                                krn_ptr += 1;
                            }
                            if krn_ptr == self.properties.nk {
                                if self.properties.nk < MAX_KERNS {
                                    self.properties.nk += 1;
                                } else {
                                    if self.input.chars_on_line > 0 {
                                        self.output.output.write_char(b' ');
                                        self.output.output.write_ln();
                                    }
                                    self.output
                                        .output
                                        .write_text(
                                            b"Sorry, too many different kerns for me to handle",
                                        );
                                    self.input.show_error_context(&mut self.output);
                                    krn_ptr -= 1;
                                };
                            }
                            self.properties.lig_kern[self.properties.nl as usize].b2 = KERN_FLAG
                                + krn_ptr / 256;
                            self.properties.lig_kern[self.properties.nl as usize].b3 = krn_ptr
                                % 256;
                            if self.properties.nl >= MAX_LIG_STEPS - 1 {
                                if self.input.chars_on_line > 0 {
                                    self.output.output.write_char(b' ');
                                    self.output.output.write_ln();
                                }
                                self.output
                                    .output
                                    .write_text(b"Sorry, LIGTABLE too long for me to handle");
                                self.input.show_error_context(&mut self.output);
                            } else {
                                self.properties.nl += 1;
                            };
                            self.reader.lk_step_ended = true;
                        }
                        LIG_CODE
                        | CurCode(75)
                        | CurCode(76)
                        | CurCode(77)
                        | CurCode(79)
                        | CurCode(80)
                        | CurCode(81)
                        | CurCode(85) => {
                            self.properties.lig_kern[self.properties.nl as usize].b0 = 0;
                            self.properties.lig_kern[self.properties.nl as usize].b2 = self
                                .names
                                .cur_code
                                .0 - LIG_CODE.0;
                            self.properties.lig_kern[self.properties.nl as usize].b1 = self
                                .get_byte();
                            self.properties.lig_kern[self.properties.nl as usize].b3 = self
                                .get_byte();
                            if self.properties.nl >= MAX_LIG_STEPS - 1 {
                                if self.input.chars_on_line > 0 {
                                    self.output.output.write_char(b' ');
                                    self.output.output.write_ln();
                                }
                                self.output
                                    .output
                                    .write_text(b"Sorry, LIGTABLE too long for me to handle");
                                self.input.show_error_context(&mut self.output);
                            } else {
                                self.properties.nl += 1;
                            };
                            self.reader.lk_step_ended = true;
                        }
                        _ => {}
                    };
                    self.finish_the_property();
                };
            } else if self.scanner.cur_char == 41 {
                self.skip_to_end_of_item();
            } else {
                self.junk_error();
            };
        }
        self.input.loc -= 1;
        self.input.level += 1;
        self.scanner.cur_char = 41;
    }

    /// §146
    pub fn read_char_info(&mut self) {
        let mut c: i32 = 0;
        c = self.get_byte();
        if self.input.chars_on_line == 8 {
            self.output.output.write_char(b' ');
            self.output.output.write_ln();
            self.input.chars_on_line = 1;
        } else {
            if self.input.chars_on_line > 0 {
                self.output.output.write_char(b' ');
            }
            self.input.chars_on_line += 1;
        };
        self.output.print_octal(c);
        while self.input.level == 1 {
            while self.scanner.cur_char == 32 {
                self.get_next();
            }
            if self.scanner.cur_char == 40 {
                self.get_name();
                if self.names.cur_code == COMMENT_CODE {
                    self.skip_to_end_of_item();
                } else if self.names.cur_code < CHAR_WD_CODE
                    || self.names.cur_code > VAR_CHAR_CODE
                {
                    if self.input.chars_on_line > 0 {
                        self.output.output.write_char(b' ');
                        self.output.output.write_ln();
                    }
                    self.output
                        .output
                        .write_text(
                            b"This property name doesn't belong in a CHARACTER list",
                        );
                    self.input.show_error_context(&mut self.output);
                    self.skip_to_end_of_item();
                } else {
                    match self.names.cur_code {
                        CHAR_WD_CODE => {
                            self.properties.char_wd[c as usize] = {
                                let t0 = self.get_fix();
                                self.properties
                                    .sort_in(
                                        Pointer(WIDTH),
                                        t0,
                                        &mut self.input,
                                        &mut self.output,
                                    )
                            }
                                .0 as u16;
                        }
                        CHAR_HT_CODE => {
                            self.properties.char_ht[c as usize] = {
                                let t1 = self.get_fix();
                                self.properties
                                    .sort_in(
                                        Pointer(HEIGHT),
                                        t1,
                                        &mut self.input,
                                        &mut self.output,
                                    )
                            }
                                .0 as u16;
                        }
                        CHAR_DP_CODE => {
                            self.properties.char_dp[c as usize] = {
                                let t2 = self.get_fix();
                                self.properties
                                    .sort_in(
                                        Pointer(DEPTH),
                                        t2,
                                        &mut self.input,
                                        &mut self.output,
                                    )
                            }
                                .0 as u16;
                        }
                        CHAR_IC_CODE => {
                            self.properties.char_ic[c as usize] = {
                                let t3 = self.get_fix();
                                self.properties
                                    .sort_in(
                                        Pointer(ITALIC),
                                        t3,
                                        &mut self.input,
                                        &mut self.output,
                                    )
                            }
                                .0 as u16;
                        }
                        NEXT_LARGER_CODE => {
                            self.input
                                .check_tag(c, &mut self.output, &mut self.properties);
                            self.properties.char_tag[c as usize] = LIST_TAG as u8;
                            self.properties.char_remainder[c as usize] = self.get_byte()
                                as u16;
                        }
                        VAR_CHAR_CODE => {
                            if self.properties.ne == 256 {
                                if self.input.chars_on_line > 0 {
                                    self.output.output.write_char(b' ');
                                    self.output.output.write_ln();
                                }
                                self.output
                                    .output
                                    .write_text(b"At most 256 VARCHAR specs are allowed");
                                self.input.show_error_context(&mut self.output);
                            } else {
                                self.input
                                    .check_tag(c, &mut self.output, &mut self.properties);
                                self.properties.char_tag[c as usize] = EXT_TAG as u8;
                                self.properties.char_remainder[c as usize] = self
                                    .properties
                                    .ne as u16;
                                self.properties.exten[self.properties.ne as usize].b0 = 0;
                                self.properties.exten[self.properties.ne as usize].b1 = 0;
                                self.properties.exten[self.properties.ne as usize].b2 = 0;
                                self.properties.exten[self.properties.ne as usize].b3 = 0;
                                while self.input.level == 2 {
                                    while self.scanner.cur_char == 32 {
                                        self.get_next();
                                    }
                                    if self.scanner.cur_char == 40 {
                                        self.get_name();
                                        if self.names.cur_code == COMMENT_CODE {
                                            self.skip_to_end_of_item();
                                        } else if self.names.cur_code < 57
                                            || self.names.cur_code > 60
                                        {
                                            if self.input.chars_on_line > 0 {
                                                self.output.output.write_char(b' ');
                                                self.output.output.write_ln();
                                            }
                                            self.output
                                                .output
                                                .write_text(
                                                    b"This property name doesn't belong in a VARCHAR list",
                                                );
                                            self.input.show_error_context(&mut self.output);
                                            self.skip_to_end_of_item();
                                        } else {
                                            match self.names.cur_code.0 - 57 {
                                                0 => {
                                                    self.properties.exten[self.properties.ne as usize].b0 = self
                                                        .get_byte();
                                                }
                                                1 => {
                                                    self.properties.exten[self.properties.ne as usize].b1 = self
                                                        .get_byte();
                                                }
                                                2 => {
                                                    self.properties.exten[self.properties.ne as usize].b2 = self
                                                        .get_byte();
                                                }
                                                3 => {
                                                    self.properties.exten[self.properties.ne as usize].b3 = self
                                                        .get_byte();
                                                }
                                                _ => {}
                                            };
                                            self.finish_the_property();
                                        };
                                    } else if self.scanner.cur_char == 41 {
                                        self.skip_to_end_of_item();
                                    } else {
                                        self.junk_error();
                                    };
                                }
                                self.properties.ne += 1;
                                self.input.loc -= 1;
                                self.input.level += 1;
                                self.scanner.cur_char = 41;
                            };
                        }
                        _ => {}
                    };
                    self.finish_the_property();
                };
            } else if self.scanner.cur_char == 41 {
                self.skip_to_end_of_item();
            } else {
                self.junk_error();
            };
        }
        if Pointer(self.properties.char_wd[c as usize] as i32) == 0 {
            self.properties.char_wd[c as usize] = self
                .properties
                .sort_in(Pointer(WIDTH), FixWord(0), &mut self.input, &mut self.output)
                .0 as u16;
        }
        self.input.loc -= 1;
        self.input.level += 1;
        self.scanner.cur_char = 41;
    }

    /// §146
    pub fn read_input(&mut self) {
        let mut c: i32 = 0;
        self.scanner.cur_char = 32;
        loop {
            while self.scanner.cur_char == 32 {
                self.get_next();
            }
            if self.scanner.cur_char == 40 {
                self.get_name();
                if self.names.cur_code == COMMENT_CODE {
                    self.skip_to_end_of_item();
                } else if self.names.cur_code > CHARACTER_CODE {
                    if self.input.chars_on_line > 0 {
                        self.output.output.write_char(b' ');
                        self.output.output.write_ln();
                    }
                    self.output
                        .output
                        .write_text(
                            b"This property name doesn't belong on the outer level",
                        );
                    self.input.show_error_context(&mut self.output);
                    self.skip_to_end_of_item();
                } else {
                    match self.names.cur_code {
                        CHECK_SUM_CODE => {
                            self.properties.check_sum_specified = true;
                            self.read_four_bytes(HeaderIndex(CHECK_SUM_LOC));
                        }
                        DESIGN_SIZE_CODE => {
                            self.properties.next_d = self.get_fix();
                            if self.properties.next_d < 1048576 {
                                if self.input.chars_on_line > 0 {
                                    self.output.output.write_char(b' ');
                                    self.output.output.write_ln();
                                }
                                self.output
                                    .output
                                    .write_text(b"The design size must be at least 1");
                                self.input.show_error_context(&mut self.output);
                            } else {
                                self.properties.design_size = self.properties.next_d;
                            };
                        }
                        DESIGN_UNITS_CODE => {
                            self.properties.next_d = self.get_fix();
                            if self.properties.next_d <= 0 {
                                if self.input.chars_on_line > 0 {
                                    self.output.output.write_char(b' ');
                                    self.output.output.write_ln();
                                }
                                self.output
                                    .output
                                    .write_text(
                                        b"The number of units per design size must be positive",
                                    );
                                self.input.show_error_context(&mut self.output);
                            } else {
                                self.properties.design_units = self.properties.next_d;
                            };
                        }
                        CODING_SCHEME_CODE => {
                            self.read_bcpl(HeaderIndex(CODING_SCHEME_LOC), 40);
                        }
                        FAMILY_CODE => {
                            self.read_bcpl(HeaderIndex(FAMILY_LOC), 20);
                        }
                        FACE_CODE => {
                            self.properties.header_bytes[71] = self.get_byte() as u8;
                        }
                        SEVEN_BIT_SAFE_FLAG_CODE => {
                            while self.scanner.cur_char == 32 {
                                self.get_next();
                            }
                            if self.scanner.cur_char == 84 {
                                self.properties.seven_bit_safe_flag = true;
                            } else if self.scanner.cur_char == 70 {
                                self.properties.seven_bit_safe_flag = false;
                            } else {
                                if self.input.chars_on_line > 0 {
                                    self.output.output.write_char(b' ');
                                    self.output.output.write_ln();
                                }
                                self.output
                                    .output
                                    .write_text(
                                        b"The flag value should be \"TRUE\" or \"FALSE\"",
                                    );
                                self.input.show_error_context(&mut self.output);
                            };
                            loop {
                                self.get_next();
                                if self.scanner.cur_char == 40
                                    || self.scanner.cur_char == 41
                                {
                                    break;
                                }
                            };
                        }
                        HEADER_CODE => {
                            c = self.get_byte();
                            if c < 18 {
                                if self.input.chars_on_line > 0 {
                                    self.output.output.write_char(b' ');
                                    self.output.output.write_ln();
                                }
                                self.output
                                    .output
                                    .write_text(b"HEADER indices should be 18 or more");
                                self.input.show_error_context(&mut self.output);
                                loop {
                                    self.get_next();
                                    if self.scanner.cur_char == 40
                                        || self.scanner.cur_char == 41
                                    {
                                        break;
                                    }
                                };
                            } else if 4 * c + 4 > MAX_HEADER_BYTES {
                                if self.input.chars_on_line > 0 {
                                    self.output.output.write_char(b' ');
                                    self.output.output.write_ln();
                                }
                                self.output
                                    .output
                                    .write_text(
                                        b"This HEADER index is too big for my present table size",
                                    );
                                self.input.show_error_context(&mut self.output);
                                loop {
                                    self.get_next();
                                    if self.scanner.cur_char == 40
                                        || self.scanner.cur_char == 41
                                    {
                                        break;
                                    }
                                };
                            } else {
                                while self.properties.header_ptr.0 < 4 * c + 4 {
                                    self
                                        .properties
                                        .header_bytes[self.properties.header_ptr.index()] = 0;
                                    self.properties.header_ptr += 1;
                                }
                                self.read_four_bytes(HeaderIndex(4 * c));
                            };
                        }
                        FONT_DIMEN_CODE => {
                            while self.input.level == 1 {
                                while self.scanner.cur_char == 32 {
                                    self.get_next();
                                }
                                if self.scanner.cur_char == 40 {
                                    self.get_name();
                                    if self.names.cur_code == COMMENT_CODE {
                                        self.skip_to_end_of_item();
                                    } else if self.names.cur_code < PARAMETER_CODE
                                        || self.names.cur_code >= CHAR_WD_CODE
                                    {
                                        if self.input.chars_on_line > 0 {
                                            self.output.output.write_char(b' ');
                                            self.output.output.write_ln();
                                        }
                                        self.output
                                            .output
                                            .write_text(
                                                b"This property name doesn't belong in a FONTDIMEN list",
                                            );
                                        self.input.show_error_context(&mut self.output);
                                        self.skip_to_end_of_item();
                                    } else {
                                        if self.names.cur_code == PARAMETER_CODE {
                                            c = self.get_byte();
                                        } else {
                                            c = self.names.cur_code.0 - PARAMETER_CODE.0;
                                        };
                                        if c == 0 {
                                            if self.input.chars_on_line > 0 {
                                                self.output.output.write_char(b' ');
                                                self.output.output.write_ln();
                                            }
                                            self.output
                                                .output
                                                .write_text(b"PARAMETER index must not be zero");
                                            self.input.show_error_context(&mut self.output);
                                            self.skip_to_end_of_item();
                                        } else if c > MAX_PARAM_WORDS {
                                            if self.input.chars_on_line > 0 {
                                                self.output.output.write_char(b' ');
                                                self.output.output.write_ln();
                                            }
                                            self.output
                                                .output
                                                .write_text(
                                                    b"This PARAMETER index is too big for my present table size",
                                                );
                                            self.input.show_error_context(&mut self.output);
                                            self.skip_to_end_of_item();
                                        } else {
                                            while self.properties.np < c {
                                                self.properties.np += 1;
                                                self.properties.param[(self.properties.np - 1) as usize] = FixWord(
                                                    0,
                                                );
                                            }
                                            self.properties.param[(c - 1) as usize] = self.get_fix();
                                            self.finish_the_property();
                                        };
                                    };
                                } else if self.scanner.cur_char == 41 {
                                    self.skip_to_end_of_item();
                                } else {
                                    self.junk_error();
                                };
                            }
                            self.input.loc -= 1;
                            self.input.level += 1;
                            self.scanner.cur_char = 41;
                        }
                        LIG_TABLE_CODE => {
                            self.read_lig_kern();
                        }
                        BOUNDARY_CHAR_CODE => {
                            self.properties.bchar = self.get_byte();
                        }
                        CHARACTER_CODE => {
                            self.read_char_info();
                        }
                        _ => {}
                    };
                    self.finish_the_property();
                };
            } else if self.scanner.cur_char == 41 && !self.input.input_has_ended {
                if self.input.chars_on_line > 0 {
                    self.output.output.write_char(b' ');
                    self.output.output.write_ln();
                }
                self.output.output.write_text(b"Extra right parenthesis");
                self.input.show_error_context(&mut self.output);
                self.input.loc += 1;
                self.scanner.cur_char = 32;
            } else if !self.input.input_has_ended {
                self.junk_error();
            }
            if self.input.input_has_ended {
                break;
            }
        };
    }

    /// §146
    pub fn corr_and_check(&mut self) {
        let mut c: i32 = 0;
        let mut hh: i32 = 0;
        let mut lig_ptr: i32 = 0;
        let mut g: i32 = 0;
        if self.properties.nl > 0 {
            if self.properties.bchar_label() < 32767 {
                self.properties.lig_kern[self.properties.nl as usize].b0 = 255;
                self.properties.lig_kern[self.properties.nl as usize].b1 = 0;
                self.properties.lig_kern[self.properties.nl as usize].b2 = 0;
                self.properties.lig_kern[self.properties.nl as usize].b3 = 0;
                self.properties.nl += 1;
            }
            while self.properties.min_nl > self.properties.nl {
                self.properties.lig_kern[self.properties.nl as usize].b0 = 255;
                self.properties.lig_kern[self.properties.nl as usize].b1 = 0;
                self.properties.lig_kern[self.properties.nl as usize].b2 = 0;
                self.properties.lig_kern[self.properties.nl as usize].b3 = 0;
                self.properties.nl += 1;
            }
            if self.properties.lig_kern[(self.properties.nl - 1) as usize].b0 == 0 {
                self.properties.lig_kern[(self.properties.nl - 1) as usize].b0 = STOP_FLAG;
            }
        }
        self.check.seven_unsafe = false;
        for i0 in 0..=255 {
            c = i0;
            if Pointer(self.properties.char_wd[c as usize] as i32) != 0 {
                match self.properties.char_tag[c as usize] as i32 {
                    NO_TAG => {}
                    LIG_TAG => {
                        lig_ptr = self.properties.char_remainder[c as usize] as i32;
                        loop {
                            if self.check.hash_input(lig_ptr, c, &mut self.properties) {
                                if self.properties.lig_kern[lig_ptr as usize].b2 < KERN_FLAG
                                {
                                    if self.properties.lig_kern[lig_ptr as usize].b1
                                        != self.properties.bchar
                                    {
                                        g = self.properties.lig_kern[lig_ptr as usize].b1;
                                        if Pointer(self.properties.char_wd[g as usize] as i32) == 0
                                        {
                                            self.properties.char_wd[g as usize] = self
                                                .properties
                                                .sort_in(
                                                    Pointer(WIDTH),
                                                    FixWord(0),
                                                    &mut self.input,
                                                    &mut self.output,
                                                )
                                                .0 as u16;
                                            self.output.output.write_text(b"LIG character examined by");
                                            self.output.output.write_char(b' ');
                                            self.output.print_octal(c);
                                            self.output.output.write_text(b" had no CHARACTER spec.");
                                            self.output.output.write_ln();
                                        }
                                    }
                                    g = self.properties.lig_kern[lig_ptr as usize].b3;
                                    if Pointer(self.properties.char_wd[g as usize] as i32) == 0
                                    {
                                        self.properties.char_wd[g as usize] = self
                                            .properties
                                            .sort_in(
                                                Pointer(WIDTH),
                                                FixWord(0),
                                                &mut self.input,
                                                &mut self.output,
                                            )
                                            .0 as u16;
                                        self.output
                                            .output
                                            .write_text(b"LIG character generated by");
                                        self.output.output.write_char(b' ');
                                        self.output.print_octal(c);
                                        self.output.output.write_text(b" had no CHARACTER spec.");
                                        self.output.output.write_ln();
                                    }
                                    if self.properties.lig_kern[lig_ptr as usize].b3 >= 128 {
                                        if c < 128 || c == 256 {
                                            if self.properties.lig_kern[lig_ptr as usize].b1 < 128
                                                || self.properties.lig_kern[lig_ptr as usize].b1
                                                    == self.properties.bchar
                                            {
                                                self.check.seven_unsafe = true;
                                            }
                                        }
                                    }
                                } else if self.properties.lig_kern[lig_ptr as usize].b1
                                    != self.properties.bchar
                                {
                                    g = self.properties.lig_kern[lig_ptr as usize].b1;
                                    if Pointer(self.properties.char_wd[g as usize] as i32) == 0
                                    {
                                        self.properties.char_wd[g as usize] = self
                                            .properties
                                            .sort_in(
                                                Pointer(WIDTH),
                                                FixWord(0),
                                                &mut self.input,
                                                &mut self.output,
                                            )
                                            .0 as u16;
                                        self.output.output.write_text(b"KRN character examined by");
                                        self.output.output.write_char(b' ');
                                        self.output.print_octal(c);
                                        self.output.output.write_text(b" had no CHARACTER spec.");
                                        self.output.output.write_ln();
                                    }
                                }
                            }
                            if self.properties.lig_kern[lig_ptr as usize].b0 >= STOP_FLAG
                            {
                                lig_ptr = self.properties.nl;
                            } else {
                                lig_ptr = lig_ptr + 1
                                    + self.properties.lig_kern[lig_ptr as usize].b0;
                            };
                            if lig_ptr >= self.properties.nl {
                                break;
                            }
                        };
                    }
                    LIST_TAG => {
                        g = self.properties.char_remainder[c as usize] as i32;
                        if g >= 128 && c < 128 {
                            self.check.seven_unsafe = true;
                        }
                        if Pointer(self.properties.char_wd[g as usize] as i32) == 0 {
                            self.properties.char_wd[g as usize] = self
                                .properties
                                .sort_in(
                                    Pointer(WIDTH),
                                    FixWord(0),
                                    &mut self.input,
                                    &mut self.output,
                                )
                                .0 as u16;
                            self.output
                                .output
                                .write_text(b"The character NEXTLARGER than");
                            self.output.output.write_char(b' ');
                            self.output.print_octal(c);
                            self.output.output.write_text(b" had no CHARACTER spec.");
                            self.output.output.write_ln();
                        }
                    }
                    EXT_TAG => {
                        if self
                            .properties
                            .exten[self.properties.char_remainder[c as usize] as i32
                                as usize]
                            .b0 > 0
                        {
                            g = self
                                .properties
                                .exten[self.properties.char_remainder[c as usize] as i32
                                    as usize]
                                .b0;
                            if g >= 128 && c < 128 {
                                self.check.seven_unsafe = true;
                            }
                            if Pointer(self.properties.char_wd[g as usize] as i32) == 0 {
                                self.properties.char_wd[g as usize] = self
                                    .properties
                                    .sort_in(
                                        Pointer(WIDTH),
                                        FixWord(0),
                                        &mut self.input,
                                        &mut self.output,
                                    )
                                    .0 as u16;
                                self.output.output.write_text(b"TOP piece of character");
                                self.output.output.write_char(b' ');
                                self.output.print_octal(c);
                                self.output.output.write_text(b" had no CHARACTER spec.");
                                self.output.output.write_ln();
                            }
                        }
                        if self
                            .properties
                            .exten[self.properties.char_remainder[c as usize] as i32
                                as usize]
                            .b1 > 0
                        {
                            g = self
                                .properties
                                .exten[self.properties.char_remainder[c as usize] as i32
                                    as usize]
                                .b1;
                            if g >= 128 && c < 128 {
                                self.check.seven_unsafe = true;
                            }
                            if Pointer(self.properties.char_wd[g as usize] as i32) == 0 {
                                self.properties.char_wd[g as usize] = self
                                    .properties
                                    .sort_in(
                                        Pointer(WIDTH),
                                        FixWord(0),
                                        &mut self.input,
                                        &mut self.output,
                                    )
                                    .0 as u16;
                                self.output.output.write_text(b"MID piece of character");
                                self.output.output.write_char(b' ');
                                self.output.print_octal(c);
                                self.output.output.write_text(b" had no CHARACTER spec.");
                                self.output.output.write_ln();
                            }
                        }
                        if self
                            .properties
                            .exten[self.properties.char_remainder[c as usize] as i32
                                as usize]
                            .b2 > 0
                        {
                            g = self
                                .properties
                                .exten[self.properties.char_remainder[c as usize] as i32
                                    as usize]
                                .b2;
                            if g >= 128 && c < 128 {
                                self.check.seven_unsafe = true;
                            }
                            if Pointer(self.properties.char_wd[g as usize] as i32) == 0 {
                                self.properties.char_wd[g as usize] = self
                                    .properties
                                    .sort_in(
                                        Pointer(WIDTH),
                                        FixWord(0),
                                        &mut self.input,
                                        &mut self.output,
                                    )
                                    .0 as u16;
                                self.output.output.write_text(b"BOT piece of character");
                                self.output.output.write_char(b' ');
                                self.output.print_octal(c);
                                self.output.output.write_text(b" had no CHARACTER spec.");
                                self.output.output.write_ln();
                            }
                        }
                        g = self
                            .properties
                            .exten[self.properties.char_remainder[c as usize] as i32
                                as usize]
                            .b3;
                        if g >= 128 && c < 128 {
                            self.check.seven_unsafe = true;
                        }
                        if Pointer(self.properties.char_wd[g as usize] as i32) == 0 {
                            self.properties.char_wd[g as usize] = self
                                .properties
                                .sort_in(
                                    Pointer(WIDTH),
                                    FixWord(0),
                                    &mut self.input,
                                    &mut self.output,
                                )
                                .0 as u16;
                            self.output.output.write_text(b"REP piece of character");
                            self.output.output.write_char(b' ');
                            self.output.print_octal(c);
                            self.output.output.write_text(b" had no CHARACTER spec.");
                            self.output.output.write_ln();
                        }
                    }
                    _ => {}
                };
            }
        }
        if self.properties.bchar_label() < 32767 {
            c = 256;
            lig_ptr = self.properties.char_remainder[c as usize] as i32;
            loop {
                if self.check.hash_input(lig_ptr, c, &mut self.properties) {
                    if self.properties.lig_kern[lig_ptr as usize].b2 < KERN_FLAG {
                        if self.properties.lig_kern[lig_ptr as usize].b1
                            != self.properties.bchar
                        {
                            g = self.properties.lig_kern[lig_ptr as usize].b1;
                            if Pointer(self.properties.char_wd[g as usize] as i32) == 0 {
                                self.properties.char_wd[g as usize] = self
                                    .properties
                                    .sort_in(
                                        Pointer(WIDTH),
                                        FixWord(0),
                                        &mut self.input,
                                        &mut self.output,
                                    )
                                    .0 as u16;
                                self.output.output.write_text(b"LIG character examined by");
                                self.output.output.write_char(b' ');
                                self.output.print_octal(c);
                                self.output.output.write_text(b" had no CHARACTER spec.");
                                self.output.output.write_ln();
                            }
                        }
                        g = self.properties.lig_kern[lig_ptr as usize].b3;
                        if Pointer(self.properties.char_wd[g as usize] as i32) == 0 {
                            self.properties.char_wd[g as usize] = self
                                .properties
                                .sort_in(
                                    Pointer(WIDTH),
                                    FixWord(0),
                                    &mut self.input,
                                    &mut self.output,
                                )
                                .0 as u16;
                            self.output.output.write_text(b"LIG character generated by");
                            self.output.output.write_char(b' ');
                            self.output.print_octal(c);
                            self.output.output.write_text(b" had no CHARACTER spec.");
                            self.output.output.write_ln();
                        }
                        if self.properties.lig_kern[lig_ptr as usize].b3 >= 128 {
                            if c < 128 || c == 256 {
                                if self.properties.lig_kern[lig_ptr as usize].b1 < 128
                                    || self.properties.lig_kern[lig_ptr as usize].b1
                                        == self.properties.bchar
                                {
                                    self.check.seven_unsafe = true;
                                }
                            }
                        }
                    } else if self.properties.lig_kern[lig_ptr as usize].b1
                        != self.properties.bchar
                    {
                        g = self.properties.lig_kern[lig_ptr as usize].b1;
                        if Pointer(self.properties.char_wd[g as usize] as i32) == 0 {
                            self.properties.char_wd[g as usize] = self
                                .properties
                                .sort_in(
                                    Pointer(WIDTH),
                                    FixWord(0),
                                    &mut self.input,
                                    &mut self.output,
                                )
                                .0 as u16;
                            self.output.output.write_text(b"KRN character examined by");
                            self.output.output.write_char(b' ');
                            self.output.print_octal(c);
                            self.output.output.write_text(b" had no CHARACTER spec.");
                            self.output.output.write_ln();
                        }
                    }
                }
                if self.properties.lig_kern[lig_ptr as usize].b0 >= STOP_FLAG {
                    lig_ptr = self.properties.nl;
                } else {
                    lig_ptr = lig_ptr + 1
                        + self.properties.lig_kern[lig_ptr as usize].b0;
                };
                if lig_ptr >= self.properties.nl {
                    break;
                }
            };
        }
        if self.properties.seven_bit_safe_flag && self.check.seven_unsafe {
            self.output.output.write_text(b"The font is not really seven-bit-safe!");
            self.output.output.write_ln();
        }
        if self.check.hash_ptr < HASH_SIZE {
            for i1 in 1..=self.check.hash_ptr {
                hh = i1;
                self.check.tt = self.check.hash_list[hh as usize] as i32;
                if self.check.class[self.check.tt as usize] as i32 > SIMPLE {
                    self.check.tt = self
                        .check
                        .f(
                            self.check.tt,
                            (self.check.hash[self.check.tt as usize] - 1) / 256,
                            (self.check.hash[self.check.tt as usize] - 1) % 256,
                        );
                }
            }
        }
        if self.check.hash_ptr == HASH_SIZE || self.check.y_lig_cycle < 256 {
            if self.check.hash_ptr < HASH_SIZE {
                self.output.output.write_text(b"Infinite ligature loop starting with ");
                if self.check.x_lig_cycle == 256 {
                    self.output.output.write_text(b"boundary");
                } else {
                    self.output.print_octal(self.check.x_lig_cycle);
                };
                self.output.output.write_text(b" and ");
                self.output.print_octal(self.check.y_lig_cycle);
                self.output.output.write_char(b'!');
                self.output.output.write_ln();
            } else {
                self.output
                    .output
                    .write_text(
                        b"Sorry, I haven't room for so many ligature/kern pairs!",
                    );
                self.output.output.write_ln();
            };
            self.output.output.write_text(b"All ligatures will be cleared.");
            self.output.output.write_ln();
            for i2 in 0..=255 {
                c = i2;
                if self.properties.char_tag[c as usize] as i32 == LIG_TAG {
                    self.properties.char_tag[c as usize] = NO_TAG as u8;
                    self.properties.char_remainder[c as usize] = 0;
                }
            }
            self.properties.nl = 0;
            self.properties.bchar = 256;
            self.properties.set_bchar_label(32767);
        }
        if self.properties.nl > 0 {
            for i3 in 0..=self.properties.nl - 1 {
                lig_ptr = i3;
                if self.properties.lig_kern[lig_ptr as usize].b2 < KERN_FLAG {
                    if self.properties.lig_kern[lig_ptr as usize].b0 < 255 {
                        c = self.properties.lig_kern[lig_ptr as usize].b1;
                        if Pointer(self.properties.char_wd[c as usize] as i32) == 0 {
                            if c != self.properties.bchar {
                                self.properties.lig_kern[lig_ptr as usize].b1 = 0;
                                if Pointer(self.properties.char_wd[0] as i32) == 0 {
                                    self.properties.char_wd[0] = self
                                        .properties
                                        .sort_in(
                                            Pointer(WIDTH),
                                            FixWord(0),
                                            &mut self.input,
                                            &mut self.output,
                                        )
                                        .0 as u16;
                                }
                                self.output.output.write_text(b"Unused ");
                                self.output.output.write_text(b"LIG step");
                                self.output
                                    .output
                                    .write_text(b" refers to nonexistent character ");
                                self.output.print_octal(c);
                                self.output.output.write_char(b'!');
                                self.output.output.write_ln();
                            }
                        }
                        c = self.properties.lig_kern[lig_ptr as usize].b3;
                        if Pointer(self.properties.char_wd[c as usize] as i32) == 0 {
                            if c != self.properties.bchar {
                                self.properties.lig_kern[lig_ptr as usize].b3 = 0;
                                if Pointer(self.properties.char_wd[0] as i32) == 0 {
                                    self.properties.char_wd[0] = self
                                        .properties
                                        .sort_in(
                                            Pointer(WIDTH),
                                            FixWord(0),
                                            &mut self.input,
                                            &mut self.output,
                                        )
                                        .0 as u16;
                                }
                                self.output.output.write_text(b"Unused ");
                                self.output.output.write_text(b"LIG step");
                                self.output
                                    .output
                                    .write_text(b" refers to nonexistent character ");
                                self.output.print_octal(c);
                                self.output.output.write_char(b'!');
                                self.output.output.write_ln();
                            }
                        }
                    }
                } else {
                    c = self.properties.lig_kern[lig_ptr as usize].b1;
                    if Pointer(self.properties.char_wd[c as usize] as i32) == 0 {
                        if c != self.properties.bchar {
                            self.properties.lig_kern[lig_ptr as usize].b1 = 0;
                            if Pointer(self.properties.char_wd[0] as i32) == 0 {
                                self.properties.char_wd[0] = self
                                    .properties
                                    .sort_in(
                                        Pointer(WIDTH),
                                        FixWord(0),
                                        &mut self.input,
                                        &mut self.output,
                                    )
                                    .0 as u16;
                            }
                            self.output.output.write_text(b"Unused ");
                            self.output.output.write_text(b"KRN step");
                            self.output
                                .output
                                .write_text(b" refers to nonexistent character ");
                            self.output.print_octal(c);
                            self.output.output.write_char(b'!');
                            self.output.output.write_ln();
                        }
                    }
                };
            }
        }
        if self.properties.ne > 0 {
            for i4 in 0..=self.properties.ne - 1 {
                g = i4;
                c = self.properties.exten[g as usize].b0;
                if c > 0 {
                    if Pointer(self.properties.char_wd[c as usize] as i32) == 0 {
                        self.properties.exten[g as usize].b0 = 0;
                        if Pointer(self.properties.char_wd[0] as i32) == 0 {
                            self.properties.char_wd[0] = self
                                .properties
                                .sort_in(
                                    Pointer(WIDTH),
                                    FixWord(0),
                                    &mut self.input,
                                    &mut self.output,
                                )
                                .0 as u16;
                        }
                        self.output.output.write_text(b"Unused ");
                        self.output.output.write_text(b"VARCHAR TOP");
                        self.output
                            .output
                            .write_text(b" refers to nonexistent character ");
                        self.output.print_octal(c);
                        self.output.output.write_char(b'!');
                        self.output.output.write_ln();
                    }
                }
                c = self.properties.exten[g as usize].b1;
                if c > 0 {
                    if Pointer(self.properties.char_wd[c as usize] as i32) == 0 {
                        self.properties.exten[g as usize].b1 = 0;
                        if Pointer(self.properties.char_wd[0] as i32) == 0 {
                            self.properties.char_wd[0] = self
                                .properties
                                .sort_in(
                                    Pointer(WIDTH),
                                    FixWord(0),
                                    &mut self.input,
                                    &mut self.output,
                                )
                                .0 as u16;
                        }
                        self.output.output.write_text(b"Unused ");
                        self.output.output.write_text(b"VARCHAR MID");
                        self.output
                            .output
                            .write_text(b" refers to nonexistent character ");
                        self.output.print_octal(c);
                        self.output.output.write_char(b'!');
                        self.output.output.write_ln();
                    }
                }
                c = self.properties.exten[g as usize].b2;
                if c > 0 {
                    if Pointer(self.properties.char_wd[c as usize] as i32) == 0 {
                        self.properties.exten[g as usize].b2 = 0;
                        if Pointer(self.properties.char_wd[0] as i32) == 0 {
                            self.properties.char_wd[0] = self
                                .properties
                                .sort_in(
                                    Pointer(WIDTH),
                                    FixWord(0),
                                    &mut self.input,
                                    &mut self.output,
                                )
                                .0 as u16;
                        }
                        self.output.output.write_text(b"Unused ");
                        self.output.output.write_text(b"VARCHAR BOT");
                        self.output
                            .output
                            .write_text(b" refers to nonexistent character ");
                        self.output.print_octal(c);
                        self.output.output.write_char(b'!');
                        self.output.output.write_ln();
                    }
                }
                c = self.properties.exten[g as usize].b3;
                if Pointer(self.properties.char_wd[c as usize] as i32) == 0 {
                    self.properties.exten[g as usize].b3 = 0;
                    if Pointer(self.properties.char_wd[0] as i32) == 0 {
                        self.properties.char_wd[0] = self
                            .properties
                            .sort_in(
                                Pointer(WIDTH),
                                FixWord(0),
                                &mut self.input,
                                &mut self.output,
                            )
                            .0 as u16;
                    }
                    self.output.output.write_text(b"Unused ");
                    self.output.output.write_text(b"VARCHAR REP");
                    self.output.output.write_text(b" refers to nonexistent character ");
                    self.output.print_octal(c);
                    self.output.output.write_char(b'!');
                    self.output.output.write_ln();
                }
            }
        }
        for i5 in 0..=255 {
            c = i5;
            if self.properties.char_tag[c as usize] as i32 == LIST_TAG {
                g = self.properties.char_remainder[c as usize] as i32;
                while g < c && self.properties.char_tag[g as usize] as i32 == LIST_TAG {
                    g = self.properties.char_remainder[g as usize] as i32;
                }
                if g == c {
                    self.properties.char_tag[c as usize] = NO_TAG as u8;
                    self.output
                        .output
                        .write_text(
                            b"A cycle of NEXTLARGER characters has been broken at ",
                        );
                    self.output.print_octal(c);
                    self.output.output.write_char(b'.');
                    self.output.output.write_ln();
                }
            }
        }
        self.check.delta = self.properties.shorten(Pointer(WIDTH), 255);
        self.properties.set_indices(Pointer(WIDTH), self.check.delta);
        if self.check.delta > 0 {
            self.output.output.write_text(b"I had to round some ");
            self.output.output.write_text(b"width");
            self.output.output.write_text(b"s by ");
            self.output
                .output
                .write_real(((self.check.delta + 1) / 2).0 as f64 / 1048576.0, 1, 7);
            self.output.output.write_text(b" units.");
            self.output.output.write_ln();
        }
        self.check.delta = self.properties.shorten(Pointer(HEIGHT), 15);
        self.properties.set_indices(Pointer(HEIGHT), self.check.delta);
        if self.check.delta > 0 {
            self.output.output.write_text(b"I had to round some ");
            self.output.output.write_text(b"height");
            self.output.output.write_text(b"s by ");
            self.output
                .output
                .write_real(((self.check.delta + 1) / 2).0 as f64 / 1048576.0, 1, 7);
            self.output.output.write_text(b" units.");
            self.output.output.write_ln();
        }
        self.check.delta = self.properties.shorten(Pointer(DEPTH), 15);
        self.properties.set_indices(Pointer(DEPTH), self.check.delta);
        if self.check.delta > 0 {
            self.output.output.write_text(b"I had to round some ");
            self.output.output.write_text(b"depth");
            self.output.output.write_text(b"s by ");
            self.output
                .output
                .write_real(((self.check.delta + 1) / 2).0 as f64 / 1048576.0, 1, 7);
            self.output.output.write_text(b" units.");
            self.output.output.write_ln();
        }
        self.check.delta = self.properties.shorten(Pointer(ITALIC), 63);
        self.properties.set_indices(Pointer(ITALIC), self.check.delta);
        if self.check.delta > 0 {
            self.output.output.write_text(b"I had to round some ");
            self.output.output.write_text(b"italic correction");
            self.output.output.write_text(b"s by ");
            self.output
                .output
                .write_real(((self.check.delta + 1) / 2).0 as f64 / 1048576.0, 1, 7);
            self.output.output.write_text(b" units.");
            self.output.output.write_ln();
        }
    }

    /// Here is where `PLtoTF` begins and ends.
    ///
    /// §147
    pub fn main_program(&mut self, mut state: usize) {
        'machine0: loop {
            match state {
                _ => {
                    self.initialize();
                    self.names.name_enter();
                    self.read_input();
                    self.output.output.write_char(b'.');
                    self.output.output.write_ln();
                    self.corr_and_check();
                    self.output.lh = HeaderIndex(self.properties.header_ptr.0 / 4);
                    self.output.not_found = true;
                    self.output.bc = 0;
                    while self.output.not_found {
                        if Pointer(
                            self.properties.char_wd[self.output.bc as usize] as i32,
                        ) > 0 || self.output.bc == 255
                        {
                            self.output.not_found = false;
                        } else {
                            self.output.bc += 1;
                        };
                    }
                    self.output.not_found = true;
                    self.output.ec = 255;
                    while self.output.not_found {
                        if Pointer(
                            self.properties.char_wd[self.output.ec as usize] as i32,
                        ) > 0 || self.output.ec == 0
                        {
                            self.output.not_found = false;
                        } else {
                            self.output.ec -= 1;
                        };
                    }
                    if self.output.bc > self.output.ec {
                        self.output.bc = 1;
                    }
                    self.properties.memory[1] = self.properties.memory[1] + 1;
                    self.properties.memory[2] = self.properties.memory[2] + 1;
                    self.properties.memory[3] = self.properties.memory[3] + 1;
                    self.properties.memory[4] = self.properties.memory[4] + 1;
                    self.output.label_ptr = 0;
                    self.output.label_table[0].rr = -1;
                    for i1 in self.output.bc..=self.output.ec {
                        self.reader.c = i1;
                        if self.properties.char_tag[self.reader.c as usize] as i32
                            == LIG_TAG
                        {
                            self.output.sort_ptr = self.output.label_ptr;
                            while self
                                .output
                                .label_table[self.output.sort_ptr as usize]
                                .rr
                                > self.properties.char_remainder[self.reader.c as usize]
                                    as i32
                            {
                                self
                                    .output
                                    .label_table[(self.output.sort_ptr + 1) as usize] = self
                                    .output
                                    .label_table[self.output.sort_ptr as usize];
                                self.output.sort_ptr -= 1;
                            }
                            self
                                .output
                                .label_table[(self.output.sort_ptr + 1) as usize]
                                .cc = self.reader.c;
                            self
                                .output
                                .label_table[(self.output.sort_ptr + 1) as usize]
                                .rr = self.properties.char_remainder[self.reader.c as usize]
                                as i32;
                            self.output.label_ptr += 1;
                        }
                    }
                    if self.properties.bchar < 256 {
                        self.output.extra_loc_needed = true;
                        self.output.lk_offset = 1;
                    } else {
                        self.output.extra_loc_needed = false;
                        self.output.lk_offset = 0;
                    };
                    self.output.sort_ptr = self.output.label_ptr;
                    if self.output.label_table[self.output.sort_ptr as usize].rr
                        + self.output.lk_offset > 255
                    {
                        self.output.lk_offset = 0;
                        self.output.extra_loc_needed = false;
                        loop {
                            self
                                .properties
                                .char_remainder[self
                                .output
                                .label_table[self.output.sort_ptr as usize]
                                .cc as usize] = self.output.lk_offset as u16;
                            while self
                                .output
                                .label_table[(self.output.sort_ptr - 1) as usize]
                                .rr
                                == self.output.label_table[self.output.sort_ptr as usize].rr
                            {
                                self.output.sort_ptr -= 1;
                                self
                                    .properties
                                    .char_remainder[self
                                    .output
                                    .label_table[self.output.sort_ptr as usize]
                                    .cc as usize] = self.output.lk_offset as u16;
                            }
                            self.output.lk_offset += 1;
                            self.output.sort_ptr -= 1;
                            if self.output.lk_offset
                                + self.output.label_table[self.output.sort_ptr as usize].rr
                                < 256
                            {
                                break;
                            }
                        };
                    }
                    if self.output.lk_offset > 0 {
                        while self.output.sort_ptr > 0 {
                            self
                                .properties
                                .char_remainder[self
                                .output
                                .label_table[self.output.sort_ptr as usize]
                                .cc as usize] = (self
                                .properties
                                .char_remainder[self
                                .output
                                .label_table[self.output.sort_ptr as usize]
                                .cc as usize] as i32 + self.output.lk_offset) as u16;
                            self.output.sort_ptr -= 1;
                        }
                    }
                    if self.properties.bchar_label() < 32767 {
                        self.properties.lig_kern[(self.properties.nl - 1) as usize].b2 = (self
                            .properties
                            .bchar_label() + self.output.lk_offset) / 256;
                        self.properties.lig_kern[(self.properties.nl - 1) as usize].b3 = (self
                            .properties
                            .bchar_label() + self.output.lk_offset) % 256;
                    }
                    self.output.lf = (6 + self.output.lh
                        + (self.output.ec - self.output.bc + 1)
                        + self.properties.memory[1].0 + self.properties.memory[2].0
                        + self.properties.memory[3].0 + self.properties.memory[4].0
                        + self.properties.nl + self.output.lk_offset + self.properties.nk
                        + self.properties.ne + self.properties.np)
                        .0;
                    self.files.tfm_file.write_item((self.output.lf / 256) as u8);
                    self.files.tfm_file.write_item((self.output.lf % 256) as u8);
                    self.files.tfm_file.write_item((self.output.lh.0 / 256) as u8);
                    self.files.tfm_file.write_item((self.output.lh.0 % 256) as u8);
                    self.files.tfm_file.write_item((self.output.bc / 256) as u8);
                    self.files.tfm_file.write_item((self.output.bc % 256) as u8);
                    self.files.tfm_file.write_item((self.output.ec / 256) as u8);
                    self.files.tfm_file.write_item((self.output.ec % 256) as u8);
                    self.files
                        .tfm_file
                        .write_item((self.properties.memory[1] / 256).0 as u8);
                    self.files
                        .tfm_file
                        .write_item((self.properties.memory[1].0 % 256) as u8);
                    self.files
                        .tfm_file
                        .write_item((self.properties.memory[2] / 256).0 as u8);
                    self.files
                        .tfm_file
                        .write_item((self.properties.memory[2].0 % 256) as u8);
                    self.files
                        .tfm_file
                        .write_item((self.properties.memory[3] / 256).0 as u8);
                    self.files
                        .tfm_file
                        .write_item((self.properties.memory[3].0 % 256) as u8);
                    self.files
                        .tfm_file
                        .write_item((self.properties.memory[4] / 256).0 as u8);
                    self.files
                        .tfm_file
                        .write_item((self.properties.memory[4].0 % 256) as u8);
                    self.files
                        .tfm_file
                        .write_item(
                            ((self.properties.nl + self.output.lk_offset) / 256) as u8,
                        );
                    self.files
                        .tfm_file
                        .write_item(
                            ((self.properties.nl + self.output.lk_offset) % 256) as u8,
                        );
                    self.files.tfm_file.write_item((self.properties.nk / 256) as u8);
                    self.files.tfm_file.write_item((self.properties.nk % 256) as u8);
                    self.files.tfm_file.write_item((self.properties.ne / 256) as u8);
                    self.files.tfm_file.write_item((self.properties.ne % 256) as u8);
                    self.files.tfm_file.write_item((self.properties.np / 256) as u8);
                    self.files.tfm_file.write_item((self.properties.np % 256) as u8);
                    if !self.properties.check_sum_specified {
                        self.numbers.set_c0(self.output.bc);
                        self.numbers.set_c1(self.output.ec);
                        self.numbers.set_c2(self.output.bc);
                        self.numbers.set_c3(self.output.ec);
                        for i2 in self.output.bc..=self.output.ec {
                            self.reader.c = i2;
                            if Pointer(
                                self.properties.char_wd[self.reader.c as usize] as i32,
                            ) > 0
                            {
                                self.output.temp_width = self
                                    .properties
                                    .memory[Pointer(
                                        self.properties.char_wd[self.reader.c as usize] as i32,
                                    )
                                    .index()];
                                if self.properties.design_units != 1048576 {
                                    self.output.temp_width = FixWord(
                                        round(
                                            self.output.temp_width.0 as f64
                                                / self.properties.design_units.0 as f64 * 1048576.0,
                                        ),
                                    );
                                }
                                self.output.temp_width
                                    += FixWord((self.reader.c + 4) * 4194304);
                                self.numbers
                                    .set_c0(
                                        (FixWord(self.numbers.c0() + self.numbers.c0())
                                            + self.output.temp_width)
                                            .0 % 255,
                                    );
                                self.numbers
                                    .set_c1(
                                        (FixWord(self.numbers.c1() + self.numbers.c1())
                                            + self.output.temp_width)
                                            .0 % 253,
                                    );
                                self.numbers
                                    .set_c2(
                                        (FixWord(self.numbers.c2() + self.numbers.c2())
                                            + self.output.temp_width)
                                            .0 % 251,
                                    );
                                self.numbers
                                    .set_c3(
                                        (FixWord(self.numbers.c3() + self.numbers.c3())
                                            + self.output.temp_width)
                                            .0 % 247,
                                    );
                            }
                        }
                        self.properties.header_bytes[0] = self.numbers.c0() as u8;
                        self.properties.header_bytes[1] = self.numbers.c1() as u8;
                        self.properties.header_bytes[2] = self.numbers.c2() as u8;
                        self.properties.header_bytes[3] = self.numbers.c3() as u8;
                    }
                    self.properties.header_bytes[4] = (self.properties.design_size
                        / 16777216)
                        .0 as u8;
                    self.properties.header_bytes[5] = ((self.properties.design_size
                        / 65536)
                        .0 % 256) as u8;
                    self.properties.header_bytes[6] = ((self.properties.design_size
                        / 256)
                        .0 % 256) as u8;
                    self.properties.header_bytes[7] = (self.properties.design_size.0
                        % 256) as u8;
                    if !self.check.seven_unsafe {
                        self.properties.header_bytes[68] = 128;
                    }
                    for i3 in 0..=(self.properties.header_ptr - 1).0 {
                        self.output.j = HeaderIndex(i3);
                        self.files
                            .tfm_file
                            .write_item(
                                self.properties.header_bytes[self.output.j.index()] as i32
                                    as u8,
                            );
                    }
                    self.properties.index[0] = 0;
                    for i4 in self.output.bc..=self.output.ec {
                        self.reader.c = i4;
                        self.files
                            .tfm_file
                            .write_item(
                                self
                                    .properties
                                    .index[Pointer(
                                        self.properties.char_wd[self.reader.c as usize] as i32,
                                    )
                                    .index()] as i32 as u8,
                            );
                        self.files
                            .tfm_file
                            .write_item(
                                (self
                                    .properties
                                    .index[Pointer(
                                        self.properties.char_ht[self.reader.c as usize] as i32,
                                    )
                                    .index()] as i32 * 16
                                    + self
                                        .properties
                                        .index[Pointer(
                                            self.properties.char_dp[self.reader.c as usize] as i32,
                                        )
                                        .index()] as i32) as u8,
                            );
                        self.files
                            .tfm_file
                            .write_item(
                                (self
                                    .properties
                                    .index[Pointer(
                                        self.properties.char_ic[self.reader.c as usize] as i32,
                                    )
                                    .index()] as i32 * 4
                                    + self.properties.char_tag[self.reader.c as usize] as i32)
                                    as u8,
                            );
                        self.files
                            .tfm_file
                            .write_item(
                                self.properties.char_remainder[self.reader.c as usize]
                                    as i32 as u8,
                            );
                    }
                    for i5 in WIDTH..=ITALIC {
                        self.output.q = Pointer(i5);
                        self.files.tfm_file.write_item(0);
                        self.files.tfm_file.write_item(0);
                        self.files.tfm_file.write_item(0);
                        self.files.tfm_file.write_item(0);
                        self.output.p = Pointer(
                            self.properties.link[self.output.q.index()] as i32,
                        );
                        while self.output.p > 0 {
                            self.output
                                .out_scaled(
                                    self.properties.memory[self.output.p.index()],
                                    &mut self.files,
                                    &mut self.properties,
                                );
                            self.output.p = Pointer(
                                self.properties.link[self.output.p.index()] as i32,
                            );
                        }
                    }
                    if self.output.extra_loc_needed {
                        self.files.tfm_file.write_item(255);
                        self.files.tfm_file.write_item(self.properties.bchar as u8);
                        self.files.tfm_file.write_item(0);
                        self.files.tfm_file.write_item(0);
                    } else {
                        for i6 in 1..=self.output.lk_offset {
                            self.output.sort_ptr = i6;
                            self.output.t = self
                                .output
                                .label_table[self.output.label_ptr as usize]
                                .rr;
                            if self.properties.bchar < 256 {
                                self.files.tfm_file.write_item(255);
                                self.files.tfm_file.write_item(self.properties.bchar as u8);
                            } else {
                                self.files.tfm_file.write_item(254);
                                self.files.tfm_file.write_item(0);
                            };
                            self.files
                                .tfm_file
                                .write_item(
                                    ((self.output.t + self.output.lk_offset) / 256) as u8,
                                );
                            self.files
                                .tfm_file
                                .write_item(
                                    ((self.output.t + self.output.lk_offset) % 256) as u8,
                                );
                            loop {
                                self.output.label_ptr -= 1;
                                if self
                                    .output
                                    .label_table[self.output.label_ptr as usize]
                                    .rr < self.output.t
                                {
                                    break;
                                }
                            };
                        }
                    };
                    if self.properties.nl > 0 {
                        for i7 in 0..=self.properties.nl - 1 {
                            self.check.lig_ptr = i7;
                            self.files
                                .tfm_file
                                .write_item(
                                    self.properties.lig_kern[self.check.lig_ptr as usize].b0
                                        as u8,
                                );
                            self.files
                                .tfm_file
                                .write_item(
                                    self.properties.lig_kern[self.check.lig_ptr as usize].b1
                                        as u8,
                                );
                            self.files
                                .tfm_file
                                .write_item(
                                    self.properties.lig_kern[self.check.lig_ptr as usize].b2
                                        as u8,
                                );
                            self.files
                                .tfm_file
                                .write_item(
                                    self.properties.lig_kern[self.check.lig_ptr as usize].b3
                                        as u8,
                                );
                        }
                    }
                    if self.properties.nk > 0 {
                        for i8 in 0..=self.properties.nk - 1 {
                            self.reader.krn_ptr = i8;
                            self.output
                                .out_scaled(
                                    self.properties.kern[self.reader.krn_ptr as usize],
                                    &mut self.files,
                                    &mut self.properties,
                                );
                        }
                    }
                    if self.properties.ne > 0 {
                        for i9 in 0..=self.properties.ne - 1 {
                            self.reader.c = i9;
                            self.files
                                .tfm_file
                                .write_item(
                                    self.properties.exten[self.reader.c as usize].b0 as u8,
                                );
                            self.files
                                .tfm_file
                                .write_item(
                                    self.properties.exten[self.reader.c as usize].b1 as u8,
                                );
                            self.files
                                .tfm_file
                                .write_item(
                                    self.properties.exten[self.reader.c as usize].b2 as u8,
                                );
                            self.files
                                .tfm_file
                                .write_item(
                                    self.properties.exten[self.reader.c as usize].b3 as u8,
                                );
                        }
                    }
                    for i10 in 1..=self.properties.np {
                        self.output.par_ptr = i10;
                        if self.output.par_ptr == 1 {
                            if self.properties.param[0] < 0 {
                                self.properties.param[0] = self.properties.param[0]
                                    + 1073741824;
                                self.files
                                    .tfm_file
                                    .write_item(
                                        (self.properties.param[0] / 16777216 + 192).0 as u8,
                                    );
                            } else {
                                self.files
                                    .tfm_file
                                    .write_item((self.properties.param[0] / 16777216).0 as u8);
                            };
                            self.files
                                .tfm_file
                                .write_item(
                                    ((self.properties.param[0] / 65536).0 % 256) as u8,
                                );
                            self.files
                                .tfm_file
                                .write_item(
                                    ((self.properties.param[0] / 256).0 % 256) as u8,
                                );
                            self.files
                                .tfm_file
                                .write_item((self.properties.param[0].0 % 256) as u8);
                        } else {
                            self.output
                                .out_scaled(
                                    self.properties.param[(self.output.par_ptr - 1) as usize],
                                    &mut self.files,
                                    &mut self.properties,
                                );
                        };
                    }
                    break 'machine0;
                }
            };
        };
    }
}
