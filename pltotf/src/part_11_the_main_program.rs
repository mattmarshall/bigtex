//! Part 11: The main program
use super::*;
impl Pltotf {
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
        self.enter_name(21);
        self.name_length = 5;
        self.cur_name[15] = 83;
        self.cur_name[16] = 80;
        self.cur_name[17] = 65;
        self.cur_name[18] = 67;
        self.cur_name[19] = 69;
        self.enter_name(22);
        self.name_length = 7;
        self.cur_name[13] = 83;
        self.cur_name[14] = 84;
        self.cur_name[15] = 82;
        self.cur_name[16] = 69;
        self.cur_name[17] = 84;
        self.cur_name[18] = 67;
        self.cur_name[19] = 72;
        self.enter_name(23);
        self.name_length = 6;
        self.cur_name[14] = 83;
        self.cur_name[15] = 72;
        self.cur_name[16] = 82;
        self.cur_name[17] = 73;
        self.cur_name[18] = 78;
        self.cur_name[19] = 75;
        self.enter_name(24);
        self.name_length = 7;
        self.cur_name[13] = 88;
        self.cur_name[14] = 72;
        self.cur_name[15] = 69;
        self.cur_name[16] = 73;
        self.cur_name[17] = 71;
        self.cur_name[18] = 72;
        self.cur_name[19] = 84;
        self.enter_name(25);
        self.name_length = 4;
        self.cur_name[16] = 81;
        self.cur_name[17] = 85;
        self.cur_name[18] = 65;
        self.cur_name[19] = 68;
        self.enter_name(26);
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
        self.enter_name(27);
        self.name_length = 4;
        self.cur_name[16] = 78;
        self.cur_name[17] = 85;
        self.cur_name[18] = 77;
        self.cur_name[19] = 49;
        self.enter_name(28);
        self.name_length = 4;
        self.cur_name[16] = 78;
        self.cur_name[17] = 85;
        self.cur_name[18] = 77;
        self.cur_name[19] = 50;
        self.enter_name(29);
        self.name_length = 4;
        self.cur_name[16] = 78;
        self.cur_name[17] = 85;
        self.cur_name[18] = 77;
        self.cur_name[19] = 51;
        self.enter_name(30);
        self.name_length = 6;
        self.cur_name[14] = 68;
        self.cur_name[15] = 69;
        self.cur_name[16] = 78;
        self.cur_name[17] = 79;
        self.cur_name[18] = 77;
        self.cur_name[19] = 49;
        self.enter_name(31);
        self.name_length = 6;
        self.cur_name[14] = 68;
        self.cur_name[15] = 69;
        self.cur_name[16] = 78;
        self.cur_name[17] = 79;
        self.cur_name[18] = 77;
        self.cur_name[19] = 50;
        self.enter_name(32);
        self.name_length = 4;
        self.cur_name[16] = 83;
        self.cur_name[17] = 85;
        self.cur_name[18] = 80;
        self.cur_name[19] = 49;
        self.enter_name(33);
        self.name_length = 4;
        self.cur_name[16] = 83;
        self.cur_name[17] = 85;
        self.cur_name[18] = 80;
        self.cur_name[19] = 50;
        self.enter_name(34);
        self.name_length = 4;
        self.cur_name[16] = 83;
        self.cur_name[17] = 85;
        self.cur_name[18] = 80;
        self.cur_name[19] = 51;
        self.enter_name(35);
        self.name_length = 4;
        self.cur_name[16] = 83;
        self.cur_name[17] = 85;
        self.cur_name[18] = 66;
        self.cur_name[19] = 49;
        self.enter_name(36);
        self.name_length = 4;
        self.cur_name[16] = 83;
        self.cur_name[17] = 85;
        self.cur_name[18] = 66;
        self.cur_name[19] = 50;
        self.enter_name(37);
        self.name_length = 7;
        self.cur_name[13] = 83;
        self.cur_name[14] = 85;
        self.cur_name[15] = 80;
        self.cur_name[16] = 68;
        self.cur_name[17] = 82;
        self.cur_name[18] = 79;
        self.cur_name[19] = 80;
        self.enter_name(38);
        self.name_length = 7;
        self.cur_name[13] = 83;
        self.cur_name[14] = 85;
        self.cur_name[15] = 66;
        self.cur_name[16] = 68;
        self.cur_name[17] = 82;
        self.cur_name[18] = 79;
        self.cur_name[19] = 80;
        self.enter_name(39);
        self.name_length = 6;
        self.cur_name[14] = 68;
        self.cur_name[15] = 69;
        self.cur_name[16] = 76;
        self.cur_name[17] = 73;
        self.cur_name[18] = 77;
        self.cur_name[19] = 49;
        self.enter_name(40);
        self.name_length = 6;
        self.cur_name[14] = 68;
        self.cur_name[15] = 69;
        self.cur_name[16] = 76;
        self.cur_name[17] = 73;
        self.cur_name[18] = 77;
        self.cur_name[19] = 50;
        self.enter_name(41);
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
        self.enter_name(42);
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
        self.enter_name(28);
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
        self.enter_name(29);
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
        self.enter_name(30);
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
        self.enter_name(31);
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
        self.enter_name(32);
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
        self.enter_name(33);
    }
    /// Enter all names and their equivalents.
    ///
    /// §146
    pub fn name_enter(&mut self) {
        self.equiv[0] = COMMENT_CODE as u8;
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
        self.enter_name(57);
        self.name_length = 3;
        self.cur_name[17] = 77;
        self.cur_name[18] = 73;
        self.cur_name[19] = 68;
        self.enter_name(58);
        self.name_length = 3;
        self.cur_name[17] = 66;
        self.cur_name[18] = 79;
        self.cur_name[19] = 84;
        self.enter_name(59);
        self.name_length = 3;
        self.cur_name[17] = 82;
        self.cur_name[18] = 69;
        self.cur_name[19] = 80;
        self.enter_name(60);
        self.name_length = 3;
        self.cur_name[17] = 69;
        self.cur_name[18] = 88;
        self.cur_name[19] = 84;
        self.enter_name(60);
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
        self.enter_name(76);
        self.name_length = 5;
        self.cur_name[15] = 47;
        self.cur_name[16] = 76;
        self.cur_name[17] = 73;
        self.cur_name[18] = 71;
        self.cur_name[19] = 62;
        self.enter_name(80);
        self.name_length = 4;
        self.cur_name[16] = 76;
        self.cur_name[17] = 73;
        self.cur_name[18] = 71;
        self.cur_name[19] = 47;
        self.enter_name(75);
        self.name_length = 5;
        self.cur_name[15] = 76;
        self.cur_name[16] = 73;
        self.cur_name[17] = 71;
        self.cur_name[18] = 47;
        self.cur_name[19] = 62;
        self.enter_name(79);
        self.name_length = 5;
        self.cur_name[15] = 47;
        self.cur_name[16] = 76;
        self.cur_name[17] = 73;
        self.cur_name[18] = 71;
        self.cur_name[19] = 47;
        self.enter_name(77);
        self.name_length = 6;
        self.cur_name[14] = 47;
        self.cur_name[15] = 76;
        self.cur_name[16] = 73;
        self.cur_name[17] = 71;
        self.cur_name[18] = 47;
        self.cur_name[19] = 62;
        self.enter_name(81);
        self.name_length = 7;
        self.cur_name[13] = 47;
        self.cur_name[14] = 76;
        self.cur_name[15] = 73;
        self.cur_name[16] = 71;
        self.cur_name[17] = 47;
        self.cur_name[18] = 62;
        self.cur_name[19] = 62;
        self.enter_name(85);
        self.param_enter();
    }
    /// §146
    pub fn read_lig_kern(&mut self) {
        let mut krn_ptr: i32 = 0;
        let mut c: i32 = 0;
        self.lk_step_ended = false;
        while self.level == 1 {
            while self.cur_char == 32 {
                self.get_next();
            }
            if self.cur_char == 40 {
                self.get_name();
                if self.cur_code == COMMENT_CODE {
                    self.skip_to_end_of_item();
                } else if self.cur_code < LABEL_CODE {
                    if self.chars_on_line > 0 {
                        self.output.write_char(b' ');
                        self.output.write_ln();
                    }
                    self.output
                        .write_text(
                            b"This property name doesn't belong in a LIGTABLE list",
                        );
                    self.show_error_context();
                    self.skip_to_end_of_item();
                } else {
                    match self.cur_code {
                        LABEL_CODE => {
                            while self.cur_char == 32 {
                                self.get_next();
                            }
                            if self.cur_char == 66 {
                                self.set_bchar_label(self.nl);
                                loop {
                                    self.get_next();
                                    if self.cur_char == 40 || self.cur_char == 41 {
                                        break;
                                    }
                                };
                            } else {
                                if self.cur_char > 41 || self.cur_char < 40 {
                                    self.loc -= 1;
                                }
                                c = self.get_byte();
                                self.check_tag(c);
                                self.char_tag[c as usize] = LIG_TAG as u8;
                                self.char_remainder[c as usize] = self.nl as u16;
                            };
                            if self.min_nl <= self.nl {
                                self.min_nl = self.nl + 1;
                            }
                            self.lk_step_ended = false;
                        }
                        STOP_CODE => {
                            if !self.lk_step_ended {
                                if self.chars_on_line > 0 {
                                    self.output.write_char(b' ');
                                    self.output.write_ln();
                                }
                                self.output.write_text(b"STOP must follow LIG or KRN");
                                self.show_error_context();
                            } else {
                                self.lig_kern[(self.nl - 1) as usize].b0 = STOP_FLAG;
                                self.lk_step_ended = false;
                            };
                        }
                        SKIP_CODE => {
                            if !self.lk_step_ended {
                                if self.chars_on_line > 0 {
                                    self.output.write_char(b' ');
                                    self.output.write_ln();
                                }
                                self.output.write_text(b"SKIP must follow LIG or KRN");
                                self.show_error_context();
                            } else {
                                c = self.get_byte();
                                if c >= 128 {
                                    if self.chars_on_line > 0 {
                                        self.output.write_char(b' ');
                                        self.output.write_ln();
                                    }
                                    self.output.write_text(b"Maximum SKIP amount is 127");
                                    self.show_error_context();
                                } else if self.nl + c >= MAX_LIG_STEPS {
                                    if self.chars_on_line > 0 {
                                        self.output.write_char(b' ');
                                        self.output.write_ln();
                                    }
                                    self.output
                                        .write_text(b"Sorry, LIGTABLE too long for me to handle");
                                    self.show_error_context();
                                } else {
                                    self.lig_kern[(self.nl - 1) as usize].b0 = c;
                                    if self.min_nl <= self.nl + c {
                                        self.min_nl = self.nl + c + 1;
                                    }
                                };
                                self.lk_step_ended = false;
                            };
                        }
                        KRN_CODE => {
                            self.lig_kern[self.nl as usize].b0 = 0;
                            self.lig_kern[self.nl as usize].b1 = self.get_byte();
                            self.kern[self.nk as usize] = self.get_fix();
                            krn_ptr = 0;
                            while self.kern[krn_ptr as usize]
                                != self.kern[self.nk as usize]
                            {
                                krn_ptr += 1;
                            }
                            if krn_ptr == self.nk {
                                if self.nk < MAX_KERNS {
                                    self.nk += 1;
                                } else {
                                    if self.chars_on_line > 0 {
                                        self.output.write_char(b' ');
                                        self.output.write_ln();
                                    }
                                    self.output
                                        .write_text(
                                            b"Sorry, too many different kerns for me to handle",
                                        );
                                    self.show_error_context();
                                    krn_ptr -= 1;
                                };
                            }
                            self.lig_kern[self.nl as usize].b2 = KERN_FLAG
                                + krn_ptr / 256;
                            self.lig_kern[self.nl as usize].b3 = krn_ptr % 256;
                            if self.nl >= MAX_LIG_STEPS - 1 {
                                if self.chars_on_line > 0 {
                                    self.output.write_char(b' ');
                                    self.output.write_ln();
                                }
                                self.output
                                    .write_text(b"Sorry, LIGTABLE too long for me to handle");
                                self.show_error_context();
                            } else {
                                self.nl += 1;
                            };
                            self.lk_step_ended = true;
                        }
                        LIG_CODE | 75 | 76 | 77 | 79 | 80 | 81 | 85 => {
                            self.lig_kern[self.nl as usize].b0 = 0;
                            self.lig_kern[self.nl as usize].b2 = self.cur_code
                                - LIG_CODE;
                            self.lig_kern[self.nl as usize].b1 = self.get_byte();
                            self.lig_kern[self.nl as usize].b3 = self.get_byte();
                            if self.nl >= MAX_LIG_STEPS - 1 {
                                if self.chars_on_line > 0 {
                                    self.output.write_char(b' ');
                                    self.output.write_ln();
                                }
                                self.output
                                    .write_text(b"Sorry, LIGTABLE too long for me to handle");
                                self.show_error_context();
                            } else {
                                self.nl += 1;
                            };
                            self.lk_step_ended = true;
                        }
                        _ => {}
                    };
                    self.finish_the_property();
                };
            } else if self.cur_char == 41 {
                self.skip_to_end_of_item();
            } else {
                self.junk_error();
            };
        }
        self.loc -= 1;
        self.level += 1;
        self.cur_char = 41;
    }
    /// §146
    pub fn read_char_info(&mut self) {
        let mut c: i32 = 0;
        c = self.get_byte();
        if self.chars_on_line == 8 {
            self.output.write_char(b' ');
            self.output.write_ln();
            self.chars_on_line = 1;
        } else {
            if self.chars_on_line > 0 {
                self.output.write_char(b' ');
            }
            self.chars_on_line += 1;
        };
        self.print_octal(c);
        while self.level == 1 {
            while self.cur_char == 32 {
                self.get_next();
            }
            if self.cur_char == 40 {
                self.get_name();
                if self.cur_code == COMMENT_CODE {
                    self.skip_to_end_of_item();
                } else if self.cur_code < CHAR_WD_CODE
                    || self.cur_code > VAR_CHAR_CODE
                {
                    if self.chars_on_line > 0 {
                        self.output.write_char(b' ');
                        self.output.write_ln();
                    }
                    self.output
                        .write_text(
                            b"This property name doesn't belong in a CHARACTER list",
                        );
                    self.show_error_context();
                    self.skip_to_end_of_item();
                } else {
                    match self.cur_code {
                        CHAR_WD_CODE => {
                            self.char_wd[c as usize] = {
                                let t0 = self.get_fix();
                                self.sort_in(WIDTH, t0)
                            } as u16;
                        }
                        CHAR_HT_CODE => {
                            self.char_ht[c as usize] = {
                                let t1 = self.get_fix();
                                self.sort_in(HEIGHT, t1)
                            } as u16;
                        }
                        CHAR_DP_CODE => {
                            self.char_dp[c as usize] = {
                                let t2 = self.get_fix();
                                self.sort_in(DEPTH, t2)
                            } as u16;
                        }
                        CHAR_IC_CODE => {
                            self.char_ic[c as usize] = {
                                let t3 = self.get_fix();
                                self.sort_in(ITALIC, t3)
                            } as u16;
                        }
                        NEXT_LARGER_CODE => {
                            self.check_tag(c);
                            self.char_tag[c as usize] = LIST_TAG as u8;
                            self.char_remainder[c as usize] = self.get_byte() as u16;
                        }
                        VAR_CHAR_CODE => {
                            if self.ne == 256 {
                                if self.chars_on_line > 0 {
                                    self.output.write_char(b' ');
                                    self.output.write_ln();
                                }
                                self.output
                                    .write_text(b"At most 256 VARCHAR specs are allowed");
                                self.show_error_context();
                            } else {
                                self.check_tag(c);
                                self.char_tag[c as usize] = EXT_TAG as u8;
                                self.char_remainder[c as usize] = self.ne as u16;
                                self.exten[self.ne as usize].b0 = 0;
                                self.exten[self.ne as usize].b1 = 0;
                                self.exten[self.ne as usize].b2 = 0;
                                self.exten[self.ne as usize].b3 = 0;
                                while self.level == 2 {
                                    while self.cur_char == 32 {
                                        self.get_next();
                                    }
                                    if self.cur_char == 40 {
                                        self.get_name();
                                        if self.cur_code == COMMENT_CODE {
                                            self.skip_to_end_of_item();
                                        } else if self.cur_code < 57 || self.cur_code > 60 {
                                            if self.chars_on_line > 0 {
                                                self.output.write_char(b' ');
                                                self.output.write_ln();
                                            }
                                            self.output
                                                .write_text(
                                                    b"This property name doesn't belong in a VARCHAR list",
                                                );
                                            self.show_error_context();
                                            self.skip_to_end_of_item();
                                        } else {
                                            match self.cur_code - 57 {
                                                0 => {
                                                    self.exten[self.ne as usize].b0 = self.get_byte();
                                                }
                                                1 => {
                                                    self.exten[self.ne as usize].b1 = self.get_byte();
                                                }
                                                2 => {
                                                    self.exten[self.ne as usize].b2 = self.get_byte();
                                                }
                                                3 => {
                                                    self.exten[self.ne as usize].b3 = self.get_byte();
                                                }
                                                _ => {}
                                            };
                                            self.finish_the_property();
                                        };
                                    } else if self.cur_char == 41 {
                                        self.skip_to_end_of_item();
                                    } else {
                                        self.junk_error();
                                    };
                                }
                                self.ne += 1;
                                self.loc -= 1;
                                self.level += 1;
                                self.cur_char = 41;
                            };
                        }
                        _ => {}
                    };
                    self.finish_the_property();
                };
            } else if self.cur_char == 41 {
                self.skip_to_end_of_item();
            } else {
                self.junk_error();
            };
        }
        if self.char_wd[c as usize] as i32 == 0 {
            self.char_wd[c as usize] = self.sort_in(WIDTH, 0) as u16;
        }
        self.loc -= 1;
        self.level += 1;
        self.cur_char = 41;
    }
    /// §146
    pub fn read_input(&mut self) {
        let mut c: i32 = 0;
        self.cur_char = 32;
        loop {
            while self.cur_char == 32 {
                self.get_next();
            }
            if self.cur_char == 40 {
                self.get_name();
                if self.cur_code == COMMENT_CODE {
                    self.skip_to_end_of_item();
                } else if self.cur_code > CHARACTER_CODE {
                    if self.chars_on_line > 0 {
                        self.output.write_char(b' ');
                        self.output.write_ln();
                    }
                    self.output
                        .write_text(
                            b"This property name doesn't belong on the outer level",
                        );
                    self.show_error_context();
                    self.skip_to_end_of_item();
                } else {
                    match self.cur_code {
                        CHECK_SUM_CODE => {
                            self.check_sum_specified = true;
                            self.read_four_bytes(CHECK_SUM_LOC);
                        }
                        DESIGN_SIZE_CODE => {
                            self.next_d = self.get_fix();
                            if self.next_d < 1048576 {
                                if self.chars_on_line > 0 {
                                    self.output.write_char(b' ');
                                    self.output.write_ln();
                                }
                                self.output
                                    .write_text(b"The design size must be at least 1");
                                self.show_error_context();
                            } else {
                                self.design_size = self.next_d;
                            };
                        }
                        DESIGN_UNITS_CODE => {
                            self.next_d = self.get_fix();
                            if self.next_d <= 0 {
                                if self.chars_on_line > 0 {
                                    self.output.write_char(b' ');
                                    self.output.write_ln();
                                }
                                self.output
                                    .write_text(
                                        b"The number of units per design size must be positive",
                                    );
                                self.show_error_context();
                            } else {
                                self.design_units = self.next_d;
                            };
                        }
                        CODING_SCHEME_CODE => {
                            self.read_bcpl(CODING_SCHEME_LOC, 40);
                        }
                        FAMILY_CODE => {
                            self.read_bcpl(FAMILY_LOC, 20);
                        }
                        FACE_CODE => {
                            self.header_bytes[71] = self.get_byte() as u8;
                        }
                        SEVEN_BIT_SAFE_FLAG_CODE => {
                            while self.cur_char == 32 {
                                self.get_next();
                            }
                            if self.cur_char == 84 {
                                self.seven_bit_safe_flag = true;
                            } else if self.cur_char == 70 {
                                self.seven_bit_safe_flag = false;
                            } else {
                                if self.chars_on_line > 0 {
                                    self.output.write_char(b' ');
                                    self.output.write_ln();
                                }
                                self.output
                                    .write_text(
                                        b"The flag value should be \"TRUE\" or \"FALSE\"",
                                    );
                                self.show_error_context();
                            };
                            loop {
                                self.get_next();
                                if self.cur_char == 40 || self.cur_char == 41 {
                                    break;
                                }
                            };
                        }
                        HEADER_CODE => {
                            c = self.get_byte();
                            if c < 18 {
                                if self.chars_on_line > 0 {
                                    self.output.write_char(b' ');
                                    self.output.write_ln();
                                }
                                self.output
                                    .write_text(b"HEADER indices should be 18 or more");
                                self.show_error_context();
                                loop {
                                    self.get_next();
                                    if self.cur_char == 40 || self.cur_char == 41 {
                                        break;
                                    }
                                };
                            } else if 4 * c + 4 > MAX_HEADER_BYTES {
                                if self.chars_on_line > 0 {
                                    self.output.write_char(b' ');
                                    self.output.write_ln();
                                }
                                self.output
                                    .write_text(
                                        b"This HEADER index is too big for my present table size",
                                    );
                                self.show_error_context();
                                loop {
                                    self.get_next();
                                    if self.cur_char == 40 || self.cur_char == 41 {
                                        break;
                                    }
                                };
                            } else {
                                while self.header_ptr < 4 * c + 4 {
                                    self.header_bytes[self.header_ptr as usize] = 0;
                                    self.header_ptr += 1;
                                }
                                self.read_four_bytes(4 * c);
                            };
                        }
                        FONT_DIMEN_CODE => {
                            while self.level == 1 {
                                while self.cur_char == 32 {
                                    self.get_next();
                                }
                                if self.cur_char == 40 {
                                    self.get_name();
                                    if self.cur_code == COMMENT_CODE {
                                        self.skip_to_end_of_item();
                                    } else if self.cur_code < PARAMETER_CODE
                                        || self.cur_code >= CHAR_WD_CODE
                                    {
                                        if self.chars_on_line > 0 {
                                            self.output.write_char(b' ');
                                            self.output.write_ln();
                                        }
                                        self.output
                                            .write_text(
                                                b"This property name doesn't belong in a FONTDIMEN list",
                                            );
                                        self.show_error_context();
                                        self.skip_to_end_of_item();
                                    } else {
                                        if self.cur_code == PARAMETER_CODE {
                                            c = self.get_byte();
                                        } else {
                                            c = self.cur_code - PARAMETER_CODE;
                                        };
                                        if c == 0 {
                                            if self.chars_on_line > 0 {
                                                self.output.write_char(b' ');
                                                self.output.write_ln();
                                            }
                                            self.output.write_text(b"PARAMETER index must not be zero");
                                            self.show_error_context();
                                            self.skip_to_end_of_item();
                                        } else if c > MAX_PARAM_WORDS {
                                            if self.chars_on_line > 0 {
                                                self.output.write_char(b' ');
                                                self.output.write_ln();
                                            }
                                            self.output
                                                .write_text(
                                                    b"This PARAMETER index is too big for my present table size",
                                                );
                                            self.show_error_context();
                                            self.skip_to_end_of_item();
                                        } else {
                                            while self.np < c {
                                                self.np += 1;
                                                self.param[(self.np - 1) as usize] = 0;
                                            }
                                            self.param[(c - 1) as usize] = self.get_fix();
                                            self.finish_the_property();
                                        };
                                    };
                                } else if self.cur_char == 41 {
                                    self.skip_to_end_of_item();
                                } else {
                                    self.junk_error();
                                };
                            }
                            self.loc -= 1;
                            self.level += 1;
                            self.cur_char = 41;
                        }
                        LIG_TABLE_CODE => {
                            self.read_lig_kern();
                        }
                        BOUNDARY_CHAR_CODE => {
                            self.bchar = self.get_byte();
                        }
                        CHARACTER_CODE => {
                            self.read_char_info();
                        }
                        _ => {}
                    };
                    self.finish_the_property();
                };
            } else if self.cur_char == 41 && !self.input_has_ended {
                if self.chars_on_line > 0 {
                    self.output.write_char(b' ');
                    self.output.write_ln();
                }
                self.output.write_text(b"Extra right parenthesis");
                self.show_error_context();
                self.loc += 1;
                self.cur_char = 32;
            } else if !self.input_has_ended {
                self.junk_error();
            }
            if self.input_has_ended {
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
        if self.nl > 0 {
            if self.bchar_label() < 32767 {
                self.lig_kern[self.nl as usize].b0 = 255;
                self.lig_kern[self.nl as usize].b1 = 0;
                self.lig_kern[self.nl as usize].b2 = 0;
                self.lig_kern[self.nl as usize].b3 = 0;
                self.nl += 1;
            }
            while self.min_nl > self.nl {
                self.lig_kern[self.nl as usize].b0 = 255;
                self.lig_kern[self.nl as usize].b1 = 0;
                self.lig_kern[self.nl as usize].b2 = 0;
                self.lig_kern[self.nl as usize].b3 = 0;
                self.nl += 1;
            }
            if self.lig_kern[(self.nl - 1) as usize].b0 == 0 {
                self.lig_kern[(self.nl - 1) as usize].b0 = STOP_FLAG;
            }
        }
        self.seven_unsafe = false;
        for i0 in 0..=255 {
            c = i0;
            if self.char_wd[c as usize] as i32 != 0 {
                match self.char_tag[c as usize] as i32 {
                    NO_TAG => {}
                    LIG_TAG => {
                        lig_ptr = self.char_remainder[c as usize] as i32;
                        loop {
                            if self.hash_input(lig_ptr, c) {
                                if self.lig_kern[lig_ptr as usize].b2 < KERN_FLAG {
                                    if self.lig_kern[lig_ptr as usize].b1 != self.bchar {
                                        g = self.lig_kern[lig_ptr as usize].b1;
                                        if self.char_wd[g as usize] as i32 == 0 {
                                            self.char_wd[g as usize] = self.sort_in(WIDTH, 0) as u16;
                                            self.output.write_text(b"LIG character examined by");
                                            self.output.write_char(b' ');
                                            self.print_octal(c);
                                            self.output.write_text(b" had no CHARACTER spec.");
                                            self.output.write_ln();
                                        }
                                    }
                                    g = self.lig_kern[lig_ptr as usize].b3;
                                    if self.char_wd[g as usize] as i32 == 0 {
                                        self.char_wd[g as usize] = self.sort_in(WIDTH, 0) as u16;
                                        self.output.write_text(b"LIG character generated by");
                                        self.output.write_char(b' ');
                                        self.print_octal(c);
                                        self.output.write_text(b" had no CHARACTER spec.");
                                        self.output.write_ln();
                                    }
                                    if self.lig_kern[lig_ptr as usize].b3 >= 128 {
                                        if c < 128 || c == 256 {
                                            if self.lig_kern[lig_ptr as usize].b1 < 128
                                                || self.lig_kern[lig_ptr as usize].b1 == self.bchar
                                            {
                                                self.seven_unsafe = true;
                                            }
                                        }
                                    }
                                } else if self.lig_kern[lig_ptr as usize].b1 != self.bchar {
                                    g = self.lig_kern[lig_ptr as usize].b1;
                                    if self.char_wd[g as usize] as i32 == 0 {
                                        self.char_wd[g as usize] = self.sort_in(WIDTH, 0) as u16;
                                        self.output.write_text(b"KRN character examined by");
                                        self.output.write_char(b' ');
                                        self.print_octal(c);
                                        self.output.write_text(b" had no CHARACTER spec.");
                                        self.output.write_ln();
                                    }
                                }
                            }
                            if self.lig_kern[lig_ptr as usize].b0 >= STOP_FLAG {
                                lig_ptr = self.nl;
                            } else {
                                lig_ptr = lig_ptr + 1 + self.lig_kern[lig_ptr as usize].b0;
                            };
                            if lig_ptr >= self.nl {
                                break;
                            }
                        };
                    }
                    LIST_TAG => {
                        g = self.char_remainder[c as usize] as i32;
                        if g >= 128 && c < 128 {
                            self.seven_unsafe = true;
                        }
                        if self.char_wd[g as usize] as i32 == 0 {
                            self.char_wd[g as usize] = self.sort_in(WIDTH, 0) as u16;
                            self.output.write_text(b"The character NEXTLARGER than");
                            self.output.write_char(b' ');
                            self.print_octal(c);
                            self.output.write_text(b" had no CHARACTER spec.");
                            self.output.write_ln();
                        }
                    }
                    EXT_TAG => {
                        if self
                            .exten[self.char_remainder[c as usize] as i32 as usize]
                            .b0 > 0
                        {
                            g = self
                                .exten[self.char_remainder[c as usize] as i32 as usize]
                                .b0;
                            if g >= 128 && c < 128 {
                                self.seven_unsafe = true;
                            }
                            if self.char_wd[g as usize] as i32 == 0 {
                                self.char_wd[g as usize] = self.sort_in(WIDTH, 0) as u16;
                                self.output.write_text(b"TOP piece of character");
                                self.output.write_char(b' ');
                                self.print_octal(c);
                                self.output.write_text(b" had no CHARACTER spec.");
                                self.output.write_ln();
                            }
                        }
                        if self
                            .exten[self.char_remainder[c as usize] as i32 as usize]
                            .b1 > 0
                        {
                            g = self
                                .exten[self.char_remainder[c as usize] as i32 as usize]
                                .b1;
                            if g >= 128 && c < 128 {
                                self.seven_unsafe = true;
                            }
                            if self.char_wd[g as usize] as i32 == 0 {
                                self.char_wd[g as usize] = self.sort_in(WIDTH, 0) as u16;
                                self.output.write_text(b"MID piece of character");
                                self.output.write_char(b' ');
                                self.print_octal(c);
                                self.output.write_text(b" had no CHARACTER spec.");
                                self.output.write_ln();
                            }
                        }
                        if self
                            .exten[self.char_remainder[c as usize] as i32 as usize]
                            .b2 > 0
                        {
                            g = self
                                .exten[self.char_remainder[c as usize] as i32 as usize]
                                .b2;
                            if g >= 128 && c < 128 {
                                self.seven_unsafe = true;
                            }
                            if self.char_wd[g as usize] as i32 == 0 {
                                self.char_wd[g as usize] = self.sort_in(WIDTH, 0) as u16;
                                self.output.write_text(b"BOT piece of character");
                                self.output.write_char(b' ');
                                self.print_octal(c);
                                self.output.write_text(b" had no CHARACTER spec.");
                                self.output.write_ln();
                            }
                        }
                        g = self
                            .exten[self.char_remainder[c as usize] as i32 as usize]
                            .b3;
                        if g >= 128 && c < 128 {
                            self.seven_unsafe = true;
                        }
                        if self.char_wd[g as usize] as i32 == 0 {
                            self.char_wd[g as usize] = self.sort_in(WIDTH, 0) as u16;
                            self.output.write_text(b"REP piece of character");
                            self.output.write_char(b' ');
                            self.print_octal(c);
                            self.output.write_text(b" had no CHARACTER spec.");
                            self.output.write_ln();
                        }
                    }
                    _ => {}
                };
            }
        }
        if self.bchar_label() < 32767 {
            c = 256;
            lig_ptr = self.char_remainder[c as usize] as i32;
            loop {
                if self.hash_input(lig_ptr, c) {
                    if self.lig_kern[lig_ptr as usize].b2 < KERN_FLAG {
                        if self.lig_kern[lig_ptr as usize].b1 != self.bchar {
                            g = self.lig_kern[lig_ptr as usize].b1;
                            if self.char_wd[g as usize] as i32 == 0 {
                                self.char_wd[g as usize] = self.sort_in(WIDTH, 0) as u16;
                                self.output.write_text(b"LIG character examined by");
                                self.output.write_char(b' ');
                                self.print_octal(c);
                                self.output.write_text(b" had no CHARACTER spec.");
                                self.output.write_ln();
                            }
                        }
                        g = self.lig_kern[lig_ptr as usize].b3;
                        if self.char_wd[g as usize] as i32 == 0 {
                            self.char_wd[g as usize] = self.sort_in(WIDTH, 0) as u16;
                            self.output.write_text(b"LIG character generated by");
                            self.output.write_char(b' ');
                            self.print_octal(c);
                            self.output.write_text(b" had no CHARACTER spec.");
                            self.output.write_ln();
                        }
                        if self.lig_kern[lig_ptr as usize].b3 >= 128 {
                            if c < 128 || c == 256 {
                                if self.lig_kern[lig_ptr as usize].b1 < 128
                                    || self.lig_kern[lig_ptr as usize].b1 == self.bchar
                                {
                                    self.seven_unsafe = true;
                                }
                            }
                        }
                    } else if self.lig_kern[lig_ptr as usize].b1 != self.bchar {
                        g = self.lig_kern[lig_ptr as usize].b1;
                        if self.char_wd[g as usize] as i32 == 0 {
                            self.char_wd[g as usize] = self.sort_in(WIDTH, 0) as u16;
                            self.output.write_text(b"KRN character examined by");
                            self.output.write_char(b' ');
                            self.print_octal(c);
                            self.output.write_text(b" had no CHARACTER spec.");
                            self.output.write_ln();
                        }
                    }
                }
                if self.lig_kern[lig_ptr as usize].b0 >= STOP_FLAG {
                    lig_ptr = self.nl;
                } else {
                    lig_ptr = lig_ptr + 1 + self.lig_kern[lig_ptr as usize].b0;
                };
                if lig_ptr >= self.nl {
                    break;
                }
            };
        }
        if self.seven_bit_safe_flag && self.seven_unsafe {
            self.output.write_text(b"The font is not really seven-bit-safe!");
            self.output.write_ln();
        }
        if self.hash_ptr < HASH_SIZE {
            for i1 in 1..=self.hash_ptr {
                hh = i1;
                self.tt = self.hash_list[hh as usize] as i32;
                if self.class[self.tt as usize] as i32 > SIMPLE {
                    self.tt = self
                        .f(
                            self.tt,
                            (self.hash[self.tt as usize] - 1) / 256,
                            (self.hash[self.tt as usize] - 1) % 256,
                        );
                }
            }
        }
        if self.hash_ptr == HASH_SIZE || self.y_lig_cycle < 256 {
            if self.hash_ptr < HASH_SIZE {
                self.output.write_text(b"Infinite ligature loop starting with ");
                if self.x_lig_cycle == 256 {
                    self.output.write_text(b"boundary");
                } else {
                    self.print_octal(self.x_lig_cycle);
                };
                self.output.write_text(b" and ");
                self.print_octal(self.y_lig_cycle);
                self.output.write_char(b'!');
                self.output.write_ln();
            } else {
                self.output
                    .write_text(
                        b"Sorry, I haven't room for so many ligature/kern pairs!",
                    );
                self.output.write_ln();
            };
            self.output.write_text(b"All ligatures will be cleared.");
            self.output.write_ln();
            for i2 in 0..=255 {
                c = i2;
                if self.char_tag[c as usize] as i32 == LIG_TAG {
                    self.char_tag[c as usize] = NO_TAG as u8;
                    self.char_remainder[c as usize] = 0;
                }
            }
            self.nl = 0;
            self.bchar = 256;
            self.set_bchar_label(32767);
        }
        if self.nl > 0 {
            for i3 in 0..=self.nl - 1 {
                lig_ptr = i3;
                if self.lig_kern[lig_ptr as usize].b2 < KERN_FLAG {
                    if self.lig_kern[lig_ptr as usize].b0 < 255 {
                        c = self.lig_kern[lig_ptr as usize].b1;
                        if self.char_wd[c as usize] as i32 == 0 {
                            if c != self.bchar {
                                self.lig_kern[lig_ptr as usize].b1 = 0;
                                if self.char_wd[0] as i32 == 0 {
                                    self.char_wd[0] = self.sort_in(WIDTH, 0) as u16;
                                }
                                self.output.write_text(b"Unused ");
                                self.output.write_text(b"LIG step");
                                self.output
                                    .write_text(b" refers to nonexistent character ");
                                self.print_octal(c);
                                self.output.write_char(b'!');
                                self.output.write_ln();
                            }
                        }
                        c = self.lig_kern[lig_ptr as usize].b3;
                        if self.char_wd[c as usize] as i32 == 0 {
                            if c != self.bchar {
                                self.lig_kern[lig_ptr as usize].b3 = 0;
                                if self.char_wd[0] as i32 == 0 {
                                    self.char_wd[0] = self.sort_in(WIDTH, 0) as u16;
                                }
                                self.output.write_text(b"Unused ");
                                self.output.write_text(b"LIG step");
                                self.output
                                    .write_text(b" refers to nonexistent character ");
                                self.print_octal(c);
                                self.output.write_char(b'!');
                                self.output.write_ln();
                            }
                        }
                    }
                } else {
                    c = self.lig_kern[lig_ptr as usize].b1;
                    if self.char_wd[c as usize] as i32 == 0 {
                        if c != self.bchar {
                            self.lig_kern[lig_ptr as usize].b1 = 0;
                            if self.char_wd[0] as i32 == 0 {
                                self.char_wd[0] = self.sort_in(WIDTH, 0) as u16;
                            }
                            self.output.write_text(b"Unused ");
                            self.output.write_text(b"KRN step");
                            self.output
                                .write_text(b" refers to nonexistent character ");
                            self.print_octal(c);
                            self.output.write_char(b'!');
                            self.output.write_ln();
                        }
                    }
                };
            }
        }
        if self.ne > 0 {
            for i4 in 0..=self.ne - 1 {
                g = i4;
                c = self.exten[g as usize].b0;
                if c > 0 {
                    if self.char_wd[c as usize] as i32 == 0 {
                        self.exten[g as usize].b0 = 0;
                        if self.char_wd[0] as i32 == 0 {
                            self.char_wd[0] = self.sort_in(WIDTH, 0) as u16;
                        }
                        self.output.write_text(b"Unused ");
                        self.output.write_text(b"VARCHAR TOP");
                        self.output.write_text(b" refers to nonexistent character ");
                        self.print_octal(c);
                        self.output.write_char(b'!');
                        self.output.write_ln();
                    }
                }
                c = self.exten[g as usize].b1;
                if c > 0 {
                    if self.char_wd[c as usize] as i32 == 0 {
                        self.exten[g as usize].b1 = 0;
                        if self.char_wd[0] as i32 == 0 {
                            self.char_wd[0] = self.sort_in(WIDTH, 0) as u16;
                        }
                        self.output.write_text(b"Unused ");
                        self.output.write_text(b"VARCHAR MID");
                        self.output.write_text(b" refers to nonexistent character ");
                        self.print_octal(c);
                        self.output.write_char(b'!');
                        self.output.write_ln();
                    }
                }
                c = self.exten[g as usize].b2;
                if c > 0 {
                    if self.char_wd[c as usize] as i32 == 0 {
                        self.exten[g as usize].b2 = 0;
                        if self.char_wd[0] as i32 == 0 {
                            self.char_wd[0] = self.sort_in(WIDTH, 0) as u16;
                        }
                        self.output.write_text(b"Unused ");
                        self.output.write_text(b"VARCHAR BOT");
                        self.output.write_text(b" refers to nonexistent character ");
                        self.print_octal(c);
                        self.output.write_char(b'!');
                        self.output.write_ln();
                    }
                }
                c = self.exten[g as usize].b3;
                if self.char_wd[c as usize] as i32 == 0 {
                    self.exten[g as usize].b3 = 0;
                    if self.char_wd[0] as i32 == 0 {
                        self.char_wd[0] = self.sort_in(WIDTH, 0) as u16;
                    }
                    self.output.write_text(b"Unused ");
                    self.output.write_text(b"VARCHAR REP");
                    self.output.write_text(b" refers to nonexistent character ");
                    self.print_octal(c);
                    self.output.write_char(b'!');
                    self.output.write_ln();
                }
            }
        }
        for i5 in 0..=255 {
            c = i5;
            if self.char_tag[c as usize] as i32 == LIST_TAG {
                g = self.char_remainder[c as usize] as i32;
                while g < c && self.char_tag[g as usize] as i32 == LIST_TAG {
                    g = self.char_remainder[g as usize] as i32;
                }
                if g == c {
                    self.char_tag[c as usize] = NO_TAG as u8;
                    self.output
                        .write_text(
                            b"A cycle of NEXTLARGER characters has been broken at ",
                        );
                    self.print_octal(c);
                    self.output.write_char(b'.');
                    self.output.write_ln();
                }
            }
        }
        self.delta = self.shorten(WIDTH, 255);
        self.set_indices(WIDTH, self.delta);
        if self.delta > 0 {
            self.output.write_text(b"I had to round some ");
            self.output.write_text(b"width");
            self.output.write_text(b"s by ");
            self.output.write_real(((self.delta + 1) / 2) as f64 / 1048576.0, 1, 7);
            self.output.write_text(b" units.");
            self.output.write_ln();
        }
        self.delta = self.shorten(HEIGHT, 15);
        self.set_indices(HEIGHT, self.delta);
        if self.delta > 0 {
            self.output.write_text(b"I had to round some ");
            self.output.write_text(b"height");
            self.output.write_text(b"s by ");
            self.output.write_real(((self.delta + 1) / 2) as f64 / 1048576.0, 1, 7);
            self.output.write_text(b" units.");
            self.output.write_ln();
        }
        self.delta = self.shorten(DEPTH, 15);
        self.set_indices(DEPTH, self.delta);
        if self.delta > 0 {
            self.output.write_text(b"I had to round some ");
            self.output.write_text(b"depth");
            self.output.write_text(b"s by ");
            self.output.write_real(((self.delta + 1) / 2) as f64 / 1048576.0, 1, 7);
            self.output.write_text(b" units.");
            self.output.write_ln();
        }
        self.delta = self.shorten(ITALIC, 63);
        self.set_indices(ITALIC, self.delta);
        if self.delta > 0 {
            self.output.write_text(b"I had to round some ");
            self.output.write_text(b"italic correction");
            self.output.write_text(b"s by ");
            self.output.write_real(((self.delta + 1) / 2) as f64 / 1048576.0, 1, 7);
            self.output.write_text(b" units.");
            self.output.write_ln();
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
                    self.name_enter();
                    self.read_input();
                    self.output.write_char(b'.');
                    self.output.write_ln();
                    self.corr_and_check();
                    self.lh = self.header_ptr / 4;
                    self.not_found = true;
                    self.bc = 0;
                    while self.not_found {
                        if self.char_wd[self.bc as usize] as i32 > 0
                            || self.bc == 255
                        {
                            self.not_found = false;
                        } else {
                            self.bc += 1;
                        };
                    }
                    self.not_found = true;
                    self.ec = 255;
                    while self.not_found {
                        if self.char_wd[self.ec as usize] as i32 > 0 || self.ec == 0
                        {
                            self.not_found = false;
                        } else {
                            self.ec -= 1;
                        };
                    }
                    if self.bc > self.ec {
                        self.bc = 1;
                    }
                    self.memory[1] = self.memory[1] + 1;
                    self.memory[2] = self.memory[2] + 1;
                    self.memory[3] = self.memory[3] + 1;
                    self.memory[4] = self.memory[4] + 1;
                    self.label_ptr = 0;
                    self.label_table[0].rr = -1;
                    for i1 in self.bc..=self.ec {
                        self.c = i1;
                        if self.char_tag[self.c as usize] as i32 == LIG_TAG {
                            self.sort_ptr = self.label_ptr;
                            while self.label_table[self.sort_ptr as usize].rr
                                > self.char_remainder[self.c as usize] as i32
                            {
                                self.label_table[(self.sort_ptr + 1) as usize] = self
                                    .label_table[self.sort_ptr as usize];
                                self.sort_ptr -= 1;
                            }
                            self.label_table[(self.sort_ptr + 1) as usize].cc = self.c;
                            self.label_table[(self.sort_ptr + 1) as usize].rr = self
                                .char_remainder[self.c as usize] as i32;
                            self.label_ptr += 1;
                        }
                    }
                    if self.bchar < 256 {
                        self.extra_loc_needed = true;
                        self.lk_offset = 1;
                    } else {
                        self.extra_loc_needed = false;
                        self.lk_offset = 0;
                    };
                    self.sort_ptr = self.label_ptr;
                    if self.label_table[self.sort_ptr as usize].rr + self.lk_offset
                        > 255
                    {
                        self.lk_offset = 0;
                        self.extra_loc_needed = false;
                        loop {
                            self
                                .char_remainder[self.label_table[self.sort_ptr as usize].cc
                                as usize] = self.lk_offset as u16;
                            while self.label_table[(self.sort_ptr - 1) as usize].rr
                                == self.label_table[self.sort_ptr as usize].rr
                            {
                                self.sort_ptr -= 1;
                                self
                                    .char_remainder[self.label_table[self.sort_ptr as usize].cc
                                    as usize] = self.lk_offset as u16;
                            }
                            self.lk_offset += 1;
                            self.sort_ptr -= 1;
                            if self.lk_offset
                                + self.label_table[self.sort_ptr as usize].rr < 256
                            {
                                break;
                            }
                        };
                    }
                    if self.lk_offset > 0 {
                        while self.sort_ptr > 0 {
                            self
                                .char_remainder[self.label_table[self.sort_ptr as usize].cc
                                as usize] = (self
                                .char_remainder[self.label_table[self.sort_ptr as usize].cc
                                as usize] as i32 + self.lk_offset) as u16;
                            self.sort_ptr -= 1;
                        }
                    }
                    if self.bchar_label() < 32767 {
                        self.lig_kern[(self.nl - 1) as usize].b2 = (self
                            .bchar_label() + self.lk_offset) / 256;
                        self.lig_kern[(self.nl - 1) as usize].b3 = (self
                            .bchar_label() + self.lk_offset) % 256;
                    }
                    self.lf = 6 + self.lh + (self.ec - self.bc + 1) + self.memory[1]
                        + self.memory[2] + self.memory[3] + self.memory[4] + self.nl
                        + self.lk_offset + self.nk + self.ne + self.np;
                    self.tfm_file.write_item((self.lf / 256) as u8);
                    self.tfm_file.write_item((self.lf % 256) as u8);
                    self.tfm_file.write_item((self.lh / 256) as u8);
                    self.tfm_file.write_item((self.lh % 256) as u8);
                    self.tfm_file.write_item((self.bc / 256) as u8);
                    self.tfm_file.write_item((self.bc % 256) as u8);
                    self.tfm_file.write_item((self.ec / 256) as u8);
                    self.tfm_file.write_item((self.ec % 256) as u8);
                    self.tfm_file.write_item((self.memory[1] / 256) as u8);
                    self.tfm_file.write_item((self.memory[1] % 256) as u8);
                    self.tfm_file.write_item((self.memory[2] / 256) as u8);
                    self.tfm_file.write_item((self.memory[2] % 256) as u8);
                    self.tfm_file.write_item((self.memory[3] / 256) as u8);
                    self.tfm_file.write_item((self.memory[3] % 256) as u8);
                    self.tfm_file.write_item((self.memory[4] / 256) as u8);
                    self.tfm_file.write_item((self.memory[4] % 256) as u8);
                    self.tfm_file
                        .write_item(((self.nl + self.lk_offset) / 256) as u8);
                    self.tfm_file
                        .write_item(((self.nl + self.lk_offset) % 256) as u8);
                    self.tfm_file.write_item((self.nk / 256) as u8);
                    self.tfm_file.write_item((self.nk % 256) as u8);
                    self.tfm_file.write_item((self.ne / 256) as u8);
                    self.tfm_file.write_item((self.ne % 256) as u8);
                    self.tfm_file.write_item((self.np / 256) as u8);
                    self.tfm_file.write_item((self.np % 256) as u8);
                    if !self.check_sum_specified {
                        self.set_c0(self.bc);
                        self.set_c1(self.ec);
                        self.set_c2(self.bc);
                        self.set_c3(self.ec);
                        for i2 in self.bc..=self.ec {
                            self.c = i2;
                            if self.char_wd[self.c as usize] as i32 > 0 {
                                self.temp_width = self
                                    .memory[self.char_wd[self.c as usize] as i32 as usize];
                                if self.design_units != 1048576 {
                                    self.temp_width = round(
                                        self.temp_width as f64 / self.design_units as f64
                                            * 1048576.0,
                                    );
                                }
                                self.temp_width += (self.c + 4) * 4194304;
                                self.set_c0(
                                    (self.c0() + self.c0() + self.temp_width) % 255,
                                );
                                self.set_c1(
                                    (self.c1() + self.c1() + self.temp_width) % 253,
                                );
                                self.set_c2(
                                    (self.c2() + self.c2() + self.temp_width) % 251,
                                );
                                self.set_c3(
                                    (self.c3() + self.c3() + self.temp_width) % 247,
                                );
                            }
                        }
                        self.header_bytes[0] = self.c0() as u8;
                        self.header_bytes[1] = self.c1() as u8;
                        self.header_bytes[2] = self.c2() as u8;
                        self.header_bytes[3] = self.c3() as u8;
                    }
                    self.header_bytes[4] = (self.design_size / 16777216) as u8;
                    self.header_bytes[5] = (self.design_size / 65536 % 256) as u8;
                    self.header_bytes[6] = (self.design_size / 256 % 256) as u8;
                    self.header_bytes[7] = (self.design_size % 256) as u8;
                    if !self.seven_unsafe {
                        self.header_bytes[68] = 128;
                    }
                    for i3 in 0..=self.header_ptr - 1 {
                        self.j = i3;
                        self.tfm_file
                            .write_item(
                                self.header_bytes[self.j as usize] as i32 as u8,
                            );
                    }
                    self.index[0] = 0;
                    for i4 in self.bc..=self.ec {
                        self.c = i4;
                        self.tfm_file
                            .write_item(
                                self.index[self.char_wd[self.c as usize] as i32 as usize]
                                    as i32 as u8,
                            );
                        self.tfm_file
                            .write_item(
                                (self.index[self.char_ht[self.c as usize] as i32 as usize]
                                    as i32 * 16
                                    + self.index[self.char_dp[self.c as usize] as i32 as usize]
                                        as i32) as u8,
                            );
                        self.tfm_file
                            .write_item(
                                (self.index[self.char_ic[self.c as usize] as i32 as usize]
                                    as i32 * 4 + self.char_tag[self.c as usize] as i32) as u8,
                            );
                        self.tfm_file
                            .write_item(
                                self.char_remainder[self.c as usize] as i32 as u8,
                            );
                    }
                    for i5 in WIDTH..=ITALIC {
                        self.q = i5;
                        self.tfm_file.write_item(0);
                        self.tfm_file.write_item(0);
                        self.tfm_file.write_item(0);
                        self.tfm_file.write_item(0);
                        self.p = self.link[self.q as usize] as i32;
                        while self.p > 0 {
                            self.out_scaled(self.memory[self.p as usize]);
                            self.p = self.link[self.p as usize] as i32;
                        }
                    }
                    if self.extra_loc_needed {
                        self.tfm_file.write_item(255);
                        self.tfm_file.write_item(self.bchar as u8);
                        self.tfm_file.write_item(0);
                        self.tfm_file.write_item(0);
                    } else {
                        for i6 in 1..=self.lk_offset {
                            self.sort_ptr = i6;
                            self.t = self.label_table[self.label_ptr as usize].rr;
                            if self.bchar < 256 {
                                self.tfm_file.write_item(255);
                                self.tfm_file.write_item(self.bchar as u8);
                            } else {
                                self.tfm_file.write_item(254);
                                self.tfm_file.write_item(0);
                            };
                            self.tfm_file
                                .write_item(((self.t + self.lk_offset) / 256) as u8);
                            self.tfm_file
                                .write_item(((self.t + self.lk_offset) % 256) as u8);
                            loop {
                                self.label_ptr -= 1;
                                if self.label_table[self.label_ptr as usize].rr < self.t {
                                    break;
                                }
                            };
                        }
                    };
                    if self.nl > 0 {
                        for i7 in 0..=self.nl - 1 {
                            self.lig_ptr = i7;
                            self.tfm_file
                                .write_item(self.lig_kern[self.lig_ptr as usize].b0 as u8);
                            self.tfm_file
                                .write_item(self.lig_kern[self.lig_ptr as usize].b1 as u8);
                            self.tfm_file
                                .write_item(self.lig_kern[self.lig_ptr as usize].b2 as u8);
                            self.tfm_file
                                .write_item(self.lig_kern[self.lig_ptr as usize].b3 as u8);
                        }
                    }
                    if self.nk > 0 {
                        for i8 in 0..=self.nk - 1 {
                            self.krn_ptr = i8;
                            self.out_scaled(self.kern[self.krn_ptr as usize]);
                        }
                    }
                    if self.ne > 0 {
                        for i9 in 0..=self.ne - 1 {
                            self.c = i9;
                            self.tfm_file
                                .write_item(self.exten[self.c as usize].b0 as u8);
                            self.tfm_file
                                .write_item(self.exten[self.c as usize].b1 as u8);
                            self.tfm_file
                                .write_item(self.exten[self.c as usize].b2 as u8);
                            self.tfm_file
                                .write_item(self.exten[self.c as usize].b3 as u8);
                        }
                    }
                    for i10 in 1..=self.np {
                        self.par_ptr = i10;
                        if self.par_ptr == 1 {
                            if self.param[0] < 0 {
                                self.param[0] = self.param[0] + 1073741824;
                                self.tfm_file
                                    .write_item((self.param[0] / 16777216 + 192) as u8);
                            } else {
                                self.tfm_file.write_item((self.param[0] / 16777216) as u8);
                            };
                            self.tfm_file
                                .write_item((self.param[0] / 65536 % 256) as u8);
                            self.tfm_file.write_item((self.param[0] / 256 % 256) as u8);
                            self.tfm_file.write_item((self.param[0] % 256) as u8);
                        } else {
                            self.out_scaled(self.param[(self.par_ptr - 1) as usize]);
                        };
                    }
                    break 'machine0;
                }
            };
        };
    }
}
