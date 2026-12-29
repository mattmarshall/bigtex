//! Part 7: The main program
use super::*;
impl Tftopl {
    /// The routines sketched out so far need to be packaged into separate procedures,
    /// on some systems, since some Pascal compilers place a strict limit on the
    /// size of a routine. The packaging is done here in an attempt to avoid some
    /// system-dependent changes.
    ///
    /// First comes the `organize` procedure, which reads the input data and
    /// gets ready for subsequent events. If something goes wrong, the routine
    /// returns `false`.
    ///
    /// §96
    pub fn organize(&mut self) -> bool {
        let mut ret: bool = false;
        let mut tfm_ptr: i32 = 0;
        'l9999: {
            self.tfm[1000] = self.tfm_file.cur as i32 as u8;
            self.tfm_file.get();
            if self.tfm[1000] as i32 > 127 {
                self.output
                    .write_text(b"The first byte of the input file exceeds 127!");
                self.output.write_ln();
                self.output
                    .write_text(
                        b"Sorry, but I can't go on; are you sure this is a TFM?",
                    );
                self.output.write_ln();
                break 'l9999;
            }
            if self.tfm_file.eof() {
                self.output.write_text(b"The input file is only one byte long!");
                self.output.write_ln();
                self.output
                    .write_text(
                        b"Sorry, but I can't go on; are you sure this is a TFM?",
                    );
                self.output.write_ln();
                break 'l9999;
            }
            self.tfm[1001] = self.tfm_file.cur as i32 as u8;
            self.tfm_file.get();
            self.lf = self.tfm[1000] as i32 * 256 + self.tfm[1001] as i32;
            if self.lf == 0 {
                self.output
                    .write_text(
                        b"The file claims to have length zero, but that's impossible!",
                    );
                self.output.write_ln();
                self.output
                    .write_text(
                        b"Sorry, but I can't go on; are you sure this is a TFM?",
                    );
                self.output.write_ln();
                break 'l9999;
            }
            if 4 * self.lf - 1 > TFM_SIZE {
                self.output.write_text(b"The file is bigger than I can handle!");
                self.output.write_ln();
                self.output
                    .write_text(
                        b"Sorry, but I can't go on; are you sure this is a TFM?",
                    );
                self.output.write_ln();
                break 'l9999;
            }
            for i0 in 2..=4 * self.lf - 1 {
                tfm_ptr = i0;
                if self.tfm_file.eof() {
                    self.output
                        .write_text(b"The file has fewer bytes than it claims!");
                    self.output.write_ln();
                    self.output
                        .write_text(
                            b"Sorry, but I can't go on; are you sure this is a TFM?",
                        );
                    self.output.write_ln();
                    break 'l9999;
                }
                self.tfm[(tfm_ptr + 1000) as usize] = self.tfm_file.cur as i32 as u8;
                self.tfm_file.get();
            }
            if !self.tfm_file.eof() {
                self.output
                    .write_text(
                        b"There's some extra junk at the end of the TFM file,",
                    );
                self.output.write_ln();
                self.output.write_text(b"but I'll proceed as if it weren't there.");
                self.output.write_ln();
            }
            tfm_ptr = 2;
            if self.tfm[(tfm_ptr + 1000) as usize] as i32 > 127 {
                self.output.write_text(b"One of the subfile sizes is negative!");
                self.output.write_ln();
                self.output
                    .write_text(
                        b"Sorry, but I can't go on; are you sure this is a TFM?",
                    );
                self.output.write_ln();
                break 'l9999;
            }
            self.lh = self.tfm[(tfm_ptr + 1000) as usize] as i32 * 256
                + self.tfm[(tfm_ptr + 1 + 1000) as usize] as i32;
            tfm_ptr += 2;
            if self.tfm[(tfm_ptr + 1000) as usize] as i32 > 127 {
                self.output.write_text(b"One of the subfile sizes is negative!");
                self.output.write_ln();
                self.output
                    .write_text(
                        b"Sorry, but I can't go on; are you sure this is a TFM?",
                    );
                self.output.write_ln();
                break 'l9999;
            }
            self.bc = self.tfm[(tfm_ptr + 1000) as usize] as i32 * 256
                + self.tfm[(tfm_ptr + 1 + 1000) as usize] as i32;
            tfm_ptr += 2;
            if self.tfm[(tfm_ptr + 1000) as usize] as i32 > 127 {
                self.output.write_text(b"One of the subfile sizes is negative!");
                self.output.write_ln();
                self.output
                    .write_text(
                        b"Sorry, but I can't go on; are you sure this is a TFM?",
                    );
                self.output.write_ln();
                break 'l9999;
            }
            self.ec = self.tfm[(tfm_ptr + 1000) as usize] as i32 * 256
                + self.tfm[(tfm_ptr + 1 + 1000) as usize] as i32;
            tfm_ptr += 2;
            if self.tfm[(tfm_ptr + 1000) as usize] as i32 > 127 {
                self.output.write_text(b"One of the subfile sizes is negative!");
                self.output.write_ln();
                self.output
                    .write_text(
                        b"Sorry, but I can't go on; are you sure this is a TFM?",
                    );
                self.output.write_ln();
                break 'l9999;
            }
            self.nw = self.tfm[(tfm_ptr + 1000) as usize] as i32 * 256
                + self.tfm[(tfm_ptr + 1 + 1000) as usize] as i32;
            tfm_ptr += 2;
            if self.tfm[(tfm_ptr + 1000) as usize] as i32 > 127 {
                self.output.write_text(b"One of the subfile sizes is negative!");
                self.output.write_ln();
                self.output
                    .write_text(
                        b"Sorry, but I can't go on; are you sure this is a TFM?",
                    );
                self.output.write_ln();
                break 'l9999;
            }
            self.nh = self.tfm[(tfm_ptr + 1000) as usize] as i32 * 256
                + self.tfm[(tfm_ptr + 1 + 1000) as usize] as i32;
            tfm_ptr += 2;
            if self.tfm[(tfm_ptr + 1000) as usize] as i32 > 127 {
                self.output.write_text(b"One of the subfile sizes is negative!");
                self.output.write_ln();
                self.output
                    .write_text(
                        b"Sorry, but I can't go on; are you sure this is a TFM?",
                    );
                self.output.write_ln();
                break 'l9999;
            }
            self.nd = self.tfm[(tfm_ptr + 1000) as usize] as i32 * 256
                + self.tfm[(tfm_ptr + 1 + 1000) as usize] as i32;
            tfm_ptr += 2;
            if self.tfm[(tfm_ptr + 1000) as usize] as i32 > 127 {
                self.output.write_text(b"One of the subfile sizes is negative!");
                self.output.write_ln();
                self.output
                    .write_text(
                        b"Sorry, but I can't go on; are you sure this is a TFM?",
                    );
                self.output.write_ln();
                break 'l9999;
            }
            self.ni = self.tfm[(tfm_ptr + 1000) as usize] as i32 * 256
                + self.tfm[(tfm_ptr + 1 + 1000) as usize] as i32;
            tfm_ptr += 2;
            if self.tfm[(tfm_ptr + 1000) as usize] as i32 > 127 {
                self.output.write_text(b"One of the subfile sizes is negative!");
                self.output.write_ln();
                self.output
                    .write_text(
                        b"Sorry, but I can't go on; are you sure this is a TFM?",
                    );
                self.output.write_ln();
                break 'l9999;
            }
            self.nl = self.tfm[(tfm_ptr + 1000) as usize] as i32 * 256
                + self.tfm[(tfm_ptr + 1 + 1000) as usize] as i32;
            tfm_ptr += 2;
            if self.tfm[(tfm_ptr + 1000) as usize] as i32 > 127 {
                self.output.write_text(b"One of the subfile sizes is negative!");
                self.output.write_ln();
                self.output
                    .write_text(
                        b"Sorry, but I can't go on; are you sure this is a TFM?",
                    );
                self.output.write_ln();
                break 'l9999;
            }
            self.nk = self.tfm[(tfm_ptr + 1000) as usize] as i32 * 256
                + self.tfm[(tfm_ptr + 1 + 1000) as usize] as i32;
            tfm_ptr += 2;
            if self.tfm[(tfm_ptr + 1000) as usize] as i32 > 127 {
                self.output.write_text(b"One of the subfile sizes is negative!");
                self.output.write_ln();
                self.output
                    .write_text(
                        b"Sorry, but I can't go on; are you sure this is a TFM?",
                    );
                self.output.write_ln();
                break 'l9999;
            }
            self.ne = self.tfm[(tfm_ptr + 1000) as usize] as i32 * 256
                + self.tfm[(tfm_ptr + 1 + 1000) as usize] as i32;
            tfm_ptr += 2;
            if self.tfm[(tfm_ptr + 1000) as usize] as i32 > 127 {
                self.output.write_text(b"One of the subfile sizes is negative!");
                self.output.write_ln();
                self.output
                    .write_text(
                        b"Sorry, but I can't go on; are you sure this is a TFM?",
                    );
                self.output.write_ln();
                break 'l9999;
            }
            self.np = self.tfm[(tfm_ptr + 1000) as usize] as i32 * 256
                + self.tfm[(tfm_ptr + 1 + 1000) as usize] as i32;
            tfm_ptr += 2;
            if self.lh < 2 {
                self.output.write_text(b"The header length is only ");
                self.output.write_int(self.lh, 1);
                self.output.write_char(b'!');
                self.output.write_ln();
                self.output
                    .write_text(
                        b"Sorry, but I can't go on; are you sure this is a TFM?",
                    );
                self.output.write_ln();
                break 'l9999;
            }
            if self.nl > LIG_SIZE {
                self.output
                    .write_text(
                        b"The lig/kern program is longer than I can handle!",
                    );
                self.output.write_ln();
                self.output
                    .write_text(
                        b"Sorry, but I can't go on; are you sure this is a TFM?",
                    );
                self.output.write_ln();
                break 'l9999;
            }
            if self.bc > self.ec + 1 || self.ec > 255 {
                self.output.write_text(b"The character code range ");
                self.output.write_int(self.bc, 1);
                self.output.write_text(b"..");
                self.output.write_int(self.ec, 1);
                self.output.write_text(b" is illegal!");
                self.output.write_ln();
                self.output
                    .write_text(
                        b"Sorry, but I can't go on; are you sure this is a TFM?",
                    );
                self.output.write_ln();
                break 'l9999;
            }
            if self.nw == 0 || self.nh == 0 || self.nd == 0 || self.ni == 0 {
                self.output
                    .write_text(b"Incomplete subfiles for character dimensions!");
                self.output.write_ln();
                self.output
                    .write_text(
                        b"Sorry, but I can't go on; are you sure this is a TFM?",
                    );
                self.output.write_ln();
                break 'l9999;
            }
            if self.ne > 256 {
                self.output.write_text(b"There are ");
                self.output.write_int(self.ne, 1);
                self.output.write_text(b" extensible recipes!");
                self.output.write_ln();
                self.output
                    .write_text(
                        b"Sorry, but I can't go on; are you sure this is a TFM?",
                    );
                self.output.write_ln();
                break 'l9999;
            }
            if self.lf
                != 6 + self.lh + (self.ec - self.bc + 1) + self.nw + self.nh
                    + self.nd + self.ni + self.nl + self.nk + self.ne + self.np
            {
                self.output
                    .write_text(b"Subfile sizes don't add up to the stated total!");
                self.output.write_ln();
                self.output
                    .write_text(
                        b"Sorry, but I can't go on; are you sure this is a TFM?",
                    );
                self.output.write_ln();
                break 'l9999;
            }
            self.char_base = 6 + self.lh - self.bc;
            self.width_base = self.char_base + self.ec + 1;
            self.height_base = self.width_base + self.nw;
            self.depth_base = self.height_base + self.nh;
            self.italic_base = self.depth_base + self.nd;
            self.lig_kern_base = self.italic_base + self.ni;
            self.kern_base = self.lig_kern_base + self.nl;
            self.exten_base = self.kern_base + self.nk;
            self.param_base = self.exten_base + self.ne - 1;
            ret = true;
            return ret;
        };
        ret = false;
        ret
    }
    /// Next we do the simple things.
    ///
    /// §97
    pub fn do_simple_things(&mut self) {
        let mut i: i32 = 0;
        self.font_type = VANILLA;
        if self.lh >= 12 {
            self.check_bcpl(SCHEME, 40);
            if self.tfm[1032] as i32 >= 11 && self.tfm[1033] as i32 == 84
                && self.tfm[1034] as i32 == 69 && self.tfm[1035] as i32 == 88
                && self.tfm[1036] as i32 == 32 && self.tfm[1037] as i32 == 77
                && self.tfm[1038] as i32 == 65 && self.tfm[1039] as i32 == 84
                && self.tfm[1040] as i32 == 72 && self.tfm[1041] as i32 == 32
            {
                if self.tfm[1042] as i32 == 83 && self.tfm[1043] as i32 == 89 {
                    self.font_type = MATHSY;
                } else if self.tfm[1042] as i32 == 69 && self.tfm[1043] as i32 == 88
                {
                    self.font_type = MATHEX;
                }
            }
            if self.lh >= 17 {
                self.left();
                self.pl_file.write_text(b"FAMILY");
                self.check_bcpl(FAMILY, 20);
                self.out_bcpl(FAMILY);
                self.right();
                if self.lh >= 18 {
                    self.left();
                    self.pl_file.write_text(b"FACE");
                    self.out_face(95);
                    self.right();
                    for i0 in 18..=self.lh - 1 {
                        i = i0;
                        self.left();
                        self.pl_file.write_text(b"HEADER D ");
                        self.pl_file.write_int(i, 1);
                        self.out_octal(CHECK_SUM + 4 * i, 4);
                        self.right();
                    }
                }
            }
            self.left();
            self.pl_file.write_text(b"CODINGSCHEME");
            self.out_bcpl(SCHEME);
            self.right();
        }
        self.left();
        self.pl_file.write_text(b"DESIGNSIZE");
        if self.tfm[1028] as i32 > 127 {
            self.perfect = false;
            if self.chars_on_line > 0 {
                self.output.write_char(b' ');
                self.output.write_ln();
            }
            self.chars_on_line = 0;
            self.output.write_text(b"Bad TFM file: ");
            self.output.write_text(b"Design size ");
            self.output.write_text(b"negative");
            self.output.write_char(b'!');
            self.output.write_ln();
            self.output.write_text(b"I've set it to 10 points.");
            self.output.write_ln();
            self.pl_file.write_text(b" D 10");
        } else if self.tfm[1028] as i32 == 0 && (self.tfm[1029] as i32) < 16 {
            self.perfect = false;
            if self.chars_on_line > 0 {
                self.output.write_char(b' ');
                self.output.write_ln();
            }
            self.chars_on_line = 0;
            self.output.write_text(b"Bad TFM file: ");
            self.output.write_text(b"Design size ");
            self.output.write_text(b"too small");
            self.output.write_char(b'!');
            self.output.write_ln();
            self.output.write_text(b"I've set it to 10 points.");
            self.output.write_ln();
            self.pl_file.write_text(b" D 10");
        } else {
            self.out_fix(DESIGN_SIZE);
        };
        self.right();
        self.pl_file.write_text(b"(COMMENT DESIGNSIZE IS IN POINTS)");
        self.out_ln();
        self.pl_file
            .write_text(b"(COMMENT OTHER SIZES ARE MULTIPLES OF DESIGNSIZE)");
        self.out_ln();
        self.left();
        self.pl_file.write_text(b"CHECKSUM");
        self.out_octal(CHECK_SUM, 4);
        self.right();
        if self.lh > 17 && self.tfm[1092] as i32 > 127 {
            self.left();
            self.pl_file.write_text(b"SEVENBITSAFEFLAG TRUE");
            self.right();
        }
        if self.np > 0 {
            self.left();
            self.pl_file.write_text(b"FONTDIMEN");
            self.out_ln();
            for i1 in 1..=self.np {
                i = i1;
                self.left();
                if i == 1 {
                    self.pl_file.write_text(b"SLANT");
                } else {
                    if self.tfm[(4 * (self.param_base + i) + 1000) as usize] as i32
                        > 0
                        && (self.tfm[(4 * (self.param_base + i) + 1000) as usize]
                            as i32) < 255
                    {
                        self.tfm[(4 * (self.param_base + i) + 1000) as usize] = 0;
                        self.tfm[(4 * (self.param_base + i) + 1 + 1000) as usize] = 0;
                        self.tfm[(4 * (self.param_base + i) + 2 + 1000) as usize] = 0;
                        self.tfm[(4 * (self.param_base + i) + 3 + 1000) as usize] = 0;
                        self.perfect = false;
                        if self.chars_on_line > 0 {
                            self.output.write_char(b' ');
                            self.output.write_ln();
                        }
                        self.chars_on_line = 0;
                        self.output.write_text(b"Bad TFM file: ");
                        self.output.write_text(b"Parameter");
                        self.output.write_char(b' ');
                        self.output.write_int(i, 1);
                        self.output.write_text(b" is too big;");
                        self.output.write_ln();
                        self.output.write_text(b"I have set it to zero.");
                        self.output.write_ln();
                    }
                    if i <= 7 {
                        match i {
                            2 => {
                                self.pl_file.write_text(b"SPACE");
                            }
                            3 => {
                                self.pl_file.write_text(b"STRETCH");
                            }
                            4 => {
                                self.pl_file.write_text(b"SHRINK");
                            }
                            5 => {
                                self.pl_file.write_text(b"XHEIGHT");
                            }
                            6 => {
                                self.pl_file.write_text(b"QUAD");
                            }
                            7 => {
                                self.pl_file.write_text(b"EXTRASPACE");
                            }
                            _ => {}
                        };
                    } else if i <= 22 && self.font_type == MATHSY {
                        match i {
                            8 => {
                                self.pl_file.write_text(b"NUM1");
                            }
                            9 => {
                                self.pl_file.write_text(b"NUM2");
                            }
                            10 => {
                                self.pl_file.write_text(b"NUM3");
                            }
                            11 => {
                                self.pl_file.write_text(b"DENOM1");
                            }
                            12 => {
                                self.pl_file.write_text(b"DENOM2");
                            }
                            13 => {
                                self.pl_file.write_text(b"SUP1");
                            }
                            14 => {
                                self.pl_file.write_text(b"SUP2");
                            }
                            15 => {
                                self.pl_file.write_text(b"SUP3");
                            }
                            16 => {
                                self.pl_file.write_text(b"SUB1");
                            }
                            17 => {
                                self.pl_file.write_text(b"SUB2");
                            }
                            18 => {
                                self.pl_file.write_text(b"SUPDROP");
                            }
                            19 => {
                                self.pl_file.write_text(b"SUBDROP");
                            }
                            20 => {
                                self.pl_file.write_text(b"DELIM1");
                            }
                            21 => {
                                self.pl_file.write_text(b"DELIM2");
                            }
                            22 => {
                                self.pl_file.write_text(b"AXISHEIGHT");
                            }
                            _ => {}
                        };
                    } else if i <= 13 && self.font_type == MATHEX {
                        if i == 8 {
                            self.pl_file.write_text(b"DEFAULTRULETHICKNESS");
                        } else {
                            self.pl_file.write_text(b"BIGOPSPACING");
                            self.pl_file.write_int(i - 8, 1);
                        };
                    } else {
                        self.pl_file.write_text(b"PARAMETER D ");
                        self.pl_file.write_int(i, 1);
                    };
                };
                self.out_fix(4 * (self.param_base + i));
                self.right();
            }
            self.right();
        }
        if self.font_type == MATHSY && self.np != 22 {
            self.output
                .write_text(
                    b"Unusual number of fontdimen parameters for a math symbols font (",
                );
            self.output.write_int(self.np, 1);
            self.output.write_text(b" not 22).");
            self.output.write_ln();
        } else if self.font_type == MATHEX && self.np != 13 {
            self.output
                .write_text(
                    b"Unusual number of fontdimen parameters for an extension font (",
                );
            self.output.write_int(self.np, 1);
            self.output.write_text(b" not 13).");
            self.output.write_ln();
        }
        if self.tfm[(4 * self.width_base + 1000) as usize] as i32 > 0
            || self.tfm[(4 * self.width_base + 1 + 1000) as usize] as i32 > 0
            || self.tfm[(4 * self.width_base + 2 + 1000) as usize] as i32 > 0
            || self.tfm[(4 * self.width_base + 3 + 1000) as usize] as i32 > 0
        {
            self.perfect = false;
            if self.chars_on_line > 0 {
                self.output.write_char(b' ');
                self.output.write_ln();
            }
            self.chars_on_line = 0;
            self.output.write_text(b"Bad TFM file: ");
            self.output.write_text(b"width[0] should be zero.");
            self.output.write_ln();
        }
        if self.tfm[(4 * self.height_base + 1000) as usize] as i32 > 0
            || self.tfm[(4 * self.height_base + 1 + 1000) as usize] as i32 > 0
            || self.tfm[(4 * self.height_base + 2 + 1000) as usize] as i32 > 0
            || self.tfm[(4 * self.height_base + 3 + 1000) as usize] as i32 > 0
        {
            self.perfect = false;
            if self.chars_on_line > 0 {
                self.output.write_char(b' ');
                self.output.write_ln();
            }
            self.chars_on_line = 0;
            self.output.write_text(b"Bad TFM file: ");
            self.output.write_text(b"height[0] should be zero.");
            self.output.write_ln();
        }
        if self.tfm[(4 * self.depth_base + 1000) as usize] as i32 > 0
            || self.tfm[(4 * self.depth_base + 1 + 1000) as usize] as i32 > 0
            || self.tfm[(4 * self.depth_base + 2 + 1000) as usize] as i32 > 0
            || self.tfm[(4 * self.depth_base + 3 + 1000) as usize] as i32 > 0
        {
            self.perfect = false;
            if self.chars_on_line > 0 {
                self.output.write_char(b' ');
                self.output.write_ln();
            }
            self.chars_on_line = 0;
            self.output.write_text(b"Bad TFM file: ");
            self.output.write_text(b"depth[0] should be zero.");
            self.output.write_ln();
        }
        if self.tfm[(4 * self.italic_base + 1000) as usize] as i32 > 0
            || self.tfm[(4 * self.italic_base + 1 + 1000) as usize] as i32 > 0
            || self.tfm[(4 * self.italic_base + 2 + 1000) as usize] as i32 > 0
            || self.tfm[(4 * self.italic_base + 3 + 1000) as usize] as i32 > 0
        {
            self.perfect = false;
            if self.chars_on_line > 0 {
                self.output.write_char(b' ');
                self.output.write_ln();
            }
            self.chars_on_line = 0;
            self.output.write_text(b"Bad TFM file: ");
            self.output.write_text(b"italic[0] should be zero.");
            self.output.write_ln();
        }
        for i2 in 0..=self.nw - 1 {
            i = i2;
            if self.tfm[(4 * (self.width_base + i) + 1000) as usize] as i32 > 0
                && (self.tfm[(4 * (self.width_base + i) + 1000) as usize] as i32)
                    < 255
            {
                self.tfm[(4 * (self.width_base + i) + 1000) as usize] = 0;
                self.tfm[(4 * (self.width_base + i) + 1 + 1000) as usize] = 0;
                self.tfm[(4 * (self.width_base + i) + 2 + 1000) as usize] = 0;
                self.tfm[(4 * (self.width_base + i) + 3 + 1000) as usize] = 0;
                self.perfect = false;
                if self.chars_on_line > 0 {
                    self.output.write_char(b' ');
                    self.output.write_ln();
                }
                self.chars_on_line = 0;
                self.output.write_text(b"Bad TFM file: ");
                self.output.write_text(b"Width");
                self.output.write_char(b' ');
                self.output.write_int(i, 1);
                self.output.write_text(b" is too big;");
                self.output.write_ln();
                self.output.write_text(b"I have set it to zero.");
                self.output.write_ln();
            }
        }
        for i3 in 0..=self.nh - 1 {
            i = i3;
            if self.tfm[(4 * (self.height_base + i) + 1000) as usize] as i32 > 0
                && (self.tfm[(4 * (self.height_base + i) + 1000) as usize] as i32)
                    < 255
            {
                self.tfm[(4 * (self.height_base + i) + 1000) as usize] = 0;
                self.tfm[(4 * (self.height_base + i) + 1 + 1000) as usize] = 0;
                self.tfm[(4 * (self.height_base + i) + 2 + 1000) as usize] = 0;
                self.tfm[(4 * (self.height_base + i) + 3 + 1000) as usize] = 0;
                self.perfect = false;
                if self.chars_on_line > 0 {
                    self.output.write_char(b' ');
                    self.output.write_ln();
                }
                self.chars_on_line = 0;
                self.output.write_text(b"Bad TFM file: ");
                self.output.write_text(b"Height");
                self.output.write_char(b' ');
                self.output.write_int(i, 1);
                self.output.write_text(b" is too big;");
                self.output.write_ln();
                self.output.write_text(b"I have set it to zero.");
                self.output.write_ln();
            }
        }
        for i4 in 0..=self.nd - 1 {
            i = i4;
            if self.tfm[(4 * (self.depth_base + i) + 1000) as usize] as i32 > 0
                && (self.tfm[(4 * (self.depth_base + i) + 1000) as usize] as i32)
                    < 255
            {
                self.tfm[(4 * (self.depth_base + i) + 1000) as usize] = 0;
                self.tfm[(4 * (self.depth_base + i) + 1 + 1000) as usize] = 0;
                self.tfm[(4 * (self.depth_base + i) + 2 + 1000) as usize] = 0;
                self.tfm[(4 * (self.depth_base + i) + 3 + 1000) as usize] = 0;
                self.perfect = false;
                if self.chars_on_line > 0 {
                    self.output.write_char(b' ');
                    self.output.write_ln();
                }
                self.chars_on_line = 0;
                self.output.write_text(b"Bad TFM file: ");
                self.output.write_text(b"Depth");
                self.output.write_char(b' ');
                self.output.write_int(i, 1);
                self.output.write_text(b" is too big;");
                self.output.write_ln();
                self.output.write_text(b"I have set it to zero.");
                self.output.write_ln();
            }
        }
        for i5 in 0..=self.ni - 1 {
            i = i5;
            if self.tfm[(4 * (self.italic_base + i) + 1000) as usize] as i32 > 0
                && (self.tfm[(4 * (self.italic_base + i) + 1000) as usize] as i32)
                    < 255
            {
                self.tfm[(4 * (self.italic_base + i) + 1000) as usize] = 0;
                self.tfm[(4 * (self.italic_base + i) + 1 + 1000) as usize] = 0;
                self.tfm[(4 * (self.italic_base + i) + 2 + 1000) as usize] = 0;
                self.tfm[(4 * (self.italic_base + i) + 3 + 1000) as usize] = 0;
                self.perfect = false;
                if self.chars_on_line > 0 {
                    self.output.write_char(b' ');
                    self.output.write_ln();
                }
                self.chars_on_line = 0;
                self.output.write_text(b"Bad TFM file: ");
                self.output.write_text(b"Italic correction");
                self.output.write_char(b' ');
                self.output.write_int(i, 1);
                self.output.write_text(b" is too big;");
                self.output.write_ln();
                self.output.write_text(b"I have set it to zero.");
                self.output.write_ln();
            }
        }
        if self.nk > 0 {
            for i6 in 0..=self.nk - 1 {
                i = i6;
                if self.tfm[(4 * (self.kern_base + i) + 1000) as usize] as i32 > 0
                    && (self.tfm[(4 * (self.kern_base + i) + 1000) as usize] as i32)
                        < 255
                {
                    self.tfm[(4 * (self.kern_base + i) + 1000) as usize] = 0;
                    self.tfm[(4 * (self.kern_base + i) + 1 + 1000) as usize] = 0;
                    self.tfm[(4 * (self.kern_base + i) + 2 + 1000) as usize] = 0;
                    self.tfm[(4 * (self.kern_base + i) + 3 + 1000) as usize] = 0;
                    self.perfect = false;
                    if self.chars_on_line > 0 {
                        self.output.write_char(b' ');
                        self.output.write_ln();
                    }
                    self.chars_on_line = 0;
                    self.output.write_text(b"Bad TFM file: ");
                    self.output.write_text(b"Kern");
                    self.output.write_char(b' ');
                    self.output.write_int(i, 1);
                    self.output.write_text(b" is too big;");
                    self.output.write_ln();
                    self.output.write_text(b"I have set it to zero.");
                    self.output.write_ln();
                }
            }
        }
    }
    /// And then there’s a routine for individual characters.
    ///
    /// §98
    pub fn do_characters(&mut self) {
        let mut c: i32 = 0;
        let mut k: i32 = 0;
        let mut ai: i32 = 0;
        self.sort_ptr = 0;
        for i0 in self.bc..=self.ec {
            c = i0;
            if self.width_index(c) > 0 {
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
                self.left();
                self.pl_file.write_text(b"CHARACTER");
                self.out_char(c);
                self.out_ln();
                self.left();
                self.pl_file.write_text(b"CHARWD");
                if self.width_index(c) >= self.nw {
                    self.perfect = false;
                    self.output.write_char(b' ');
                    self.output.write_ln();
                    self.output.write_text(b"Width");
                    self.output.write_text(b" index for character ");
                    self.print_octal(c);
                    self.output.write_text(b" is too large;");
                    self.output.write_ln();
                    self.output.write_text(b"so I reset it to zero.");
                    self.output.write_ln();
                } else {
                    self.out_fix(4 * (self.width_base + self.width_index(c)));
                };
                self.right();
                if self.height_index(c) > 0 {
                    if self.height_index(c) >= self.nh {
                        self.perfect = false;
                        self.output.write_char(b' ');
                        self.output.write_ln();
                        self.output.write_text(b"Height");
                        self.output.write_text(b" index for character ");
                        self.print_octal(c);
                        self.output.write_text(b" is too large;");
                        self.output.write_ln();
                        self.output.write_text(b"so I reset it to zero.");
                        self.output.write_ln();
                    } else {
                        self.left();
                        self.pl_file.write_text(b"CHARHT");
                        self.out_fix(4 * (self.height_base + self.height_index(c)));
                        self.right();
                    };
                }
                if self.depth_index(c) > 0 {
                    if self.depth_index(c) >= self.nd {
                        self.perfect = false;
                        self.output.write_char(b' ');
                        self.output.write_ln();
                        self.output.write_text(b"Depth");
                        self.output.write_text(b" index for character ");
                        self.print_octal(c);
                        self.output.write_text(b" is too large;");
                        self.output.write_ln();
                        self.output.write_text(b"so I reset it to zero.");
                        self.output.write_ln();
                    } else {
                        self.left();
                        self.pl_file.write_text(b"CHARDP");
                        self.out_fix(4 * (self.depth_base + self.depth_index(c)));
                        self.right();
                    };
                }
                if self.italic_index(c) > 0 {
                    if self.italic_index(c) >= self.ni {
                        self.perfect = false;
                        self.output.write_char(b' ');
                        self.output.write_ln();
                        self.output.write_text(b"Italic correction");
                        self.output.write_text(b" index for character ");
                        self.print_octal(c);
                        self.output.write_text(b" is too large;");
                        self.output.write_ln();
                        self.output.write_text(b"so I reset it to zero.");
                        self.output.write_ln();
                    } else {
                        self.left();
                        self.pl_file.write_text(b"CHARIC");
                        self.out_fix(4 * (self.italic_base + self.italic_index(c)));
                        self.right();
                    };
                }
                match self.tag(c) {
                    NO_TAG => {}
                    LIG_TAG => {
                        self.left();
                        self.pl_file.write_text(b"COMMENT");
                        self.out_ln();
                        self.i = self.remainder(c);
                        self.r = 4 * (self.lig_kern_base + self.i);
                        if self.tfm[(self.r + 1000) as usize] as i32 > STOP_FLAG {
                            self.i = 256 * self.tfm[(self.r + 2 + 1000) as usize] as i32
                                + self.tfm[(self.r + 3 + 1000) as usize] as i32;
                        }
                        loop {
                            k = 4 * (self.lig_kern_base + self.i);
                            if self.tfm[(k + 1000) as usize] as i32 > STOP_FLAG {
                                if 256 * self.tfm[(k + 2 + 1000) as usize] as i32
                                    + self.tfm[(k + 3 + 1000) as usize] as i32 >= self.nl
                                {
                                    self.perfect = false;
                                    if self.chars_on_line > 0 {
                                        self.output.write_char(b' ');
                                        self.output.write_ln();
                                    }
                                    self.chars_on_line = 0;
                                    self.output.write_text(b"Bad TFM file: ");
                                    self.output
                                        .write_text(
                                            b"Ligature unconditional stop command address is too big.",
                                        );
                                    self.output.write_ln();
                                }
                            } else if self.tfm[(k + 2 + 1000) as usize] as i32
                                >= KERN_FLAG
                            {
                                if self
                                    .nonexistent(self.tfm[(k + 1 + 1000) as usize] as i32)
                                {
                                    if self.tfm[(k + 1 + 1000) as usize] as i32
                                        != self.boundary_char
                                    {
                                        self.perfect = false;
                                        if self.chars_on_line > 0 {
                                            self.output.write_char(b' ');
                                            self.output.write_ln();
                                        }
                                        self.chars_on_line = 0;
                                        self.output.write_text(b"Bad TFM file: ");
                                        self.output.write_text(b"Kern step for");
                                        self.output.write_text(b" nonexistent character ");
                                        self.print_octal(self.tfm[(k + 1 + 1000) as usize] as i32);
                                        self.output.write_char(b'.');
                                        self.output.write_ln();
                                        self.tfm[(k + 1 + 1000) as usize] = self.bc as u8;
                                    }
                                }
                                self.left();
                                self.pl_file.write_text(b"KRN");
                                self.out_char(self.tfm[(k + 1 + 1000) as usize] as i32);
                                self.r = 256
                                    * (self.tfm[(k + 2 + 1000) as usize] as i32 - KERN_FLAG)
                                    + self.tfm[(k + 3 + 1000) as usize] as i32;
                                if self.r >= self.nk {
                                    self.perfect = false;
                                    if self.chars_on_line > 0 {
                                        self.output.write_char(b' ');
                                        self.output.write_ln();
                                    }
                                    self.chars_on_line = 0;
                                    self.output.write_text(b"Bad TFM file: ");
                                    self.output.write_text(b"Kern index too large.");
                                    self.output.write_ln();
                                    self.pl_file.write_text(b" R 0.0");
                                } else {
                                    self.out_fix(4 * (self.kern_base + self.r));
                                };
                                self.right();
                            } else {
                                if self
                                    .nonexistent(self.tfm[(k + 1 + 1000) as usize] as i32)
                                {
                                    if self.tfm[(k + 1 + 1000) as usize] as i32
                                        != self.boundary_char
                                    {
                                        self.perfect = false;
                                        if self.chars_on_line > 0 {
                                            self.output.write_char(b' ');
                                            self.output.write_ln();
                                        }
                                        self.chars_on_line = 0;
                                        self.output.write_text(b"Bad TFM file: ");
                                        self.output.write_text(b"Ligature step for");
                                        self.output.write_text(b" nonexistent character ");
                                        self.print_octal(self.tfm[(k + 1 + 1000) as usize] as i32);
                                        self.output.write_char(b'.');
                                        self.output.write_ln();
                                        self.tfm[(k + 1 + 1000) as usize] = self.bc as u8;
                                    }
                                }
                                if self
                                    .nonexistent(self.tfm[(k + 3 + 1000) as usize] as i32)
                                {
                                    self.perfect = false;
                                    if self.chars_on_line > 0 {
                                        self.output.write_char(b' ');
                                        self.output.write_ln();
                                    }
                                    self.chars_on_line = 0;
                                    self.output.write_text(b"Bad TFM file: ");
                                    self.output.write_text(b"Ligature step produces the");
                                    self.output.write_text(b" nonexistent character ");
                                    self.print_octal(self.tfm[(k + 3 + 1000) as usize] as i32);
                                    self.output.write_char(b'.');
                                    self.output.write_ln();
                                    self.tfm[(k + 3 + 1000) as usize] = self.bc as u8;
                                }
                                self.left();
                                self.r = self.tfm[(k + 2 + 1000) as usize] as i32;
                                if self.r == 4 || self.r > 7 && self.r != 11 {
                                    self.output
                                        .write_text(
                                            b"Ligature step with nonstandard code changed to LIG",
                                        );
                                    self.output.write_ln();
                                    self.r = 0;
                                    self.tfm[(k + 2 + 1000) as usize] = 0;
                                }
                                if self.r % 4 > 1 {
                                    self.pl_file.write_char(b'/');
                                }
                                self.pl_file.write_text(b"LIG");
                                if odd(self.r) {
                                    self.pl_file.write_char(b'/');
                                }
                                while self.r > 3 {
                                    self.pl_file.write_char(b'>');
                                    self.r -= 4;
                                }
                                self.out_char(self.tfm[(k + 1 + 1000) as usize] as i32);
                                self.out_char(self.tfm[(k + 3 + 1000) as usize] as i32);
                                self.right();
                            };
                            if self.tfm[(k + 1000) as usize] as i32 > 0 {
                                if self.level == 1 {
                                    if self.tfm[(k + 1000) as usize] as i32 >= STOP_FLAG {
                                        self.pl_file.write_text(b"(STOP)");
                                    } else {
                                        self.count = 0;
                                        for i1 in self.i
                                            + 1..=self.i + self.tfm[(k + 1000) as usize] as i32
                                        {
                                            ai = i1;
                                            if self.activity[ai as usize] as i32 == ACCESSIBLE {
                                                self.count += 1;
                                            }
                                        }
                                        self.pl_file.write_text(b"(SKIP D ");
                                        self.pl_file.write_int(self.count, 1);
                                        self.pl_file.write_char(b')');
                                    };
                                    self.out_ln();
                                }
                            }
                            if self.tfm[(k + 1000) as usize] as i32 >= STOP_FLAG {
                                self.i = self.nl;
                            } else {
                                self.i = self.i + 1 + self.tfm[(k + 1000) as usize] as i32;
                            };
                            if self.i >= self.nl {
                                break;
                            }
                        };
                        self.right();
                    }
                    LIST_TAG => {
                        self.r = self.remainder(c);
                        if self.nonexistent(self.r) {
                            self.perfect = false;
                            if self.chars_on_line > 0 {
                                self.output.write_char(b' ');
                                self.output.write_ln();
                            }
                            self.chars_on_line = 0;
                            self.output.write_text(b"Bad TFM file: ");
                            self.output.write_text(b"Character list link to");
                            self.output.write_text(b" nonexistent character ");
                            self.print_octal(self.r);
                            self.output.write_char(b'.');
                            self.output.write_ln();
                            self.tfm[(4 * (self.char_base + c) + 2 + 1000) as usize] = (4
                                * self.italic_index(c)) as u8;
                        } else {
                            while self.r < c && self.tag(self.r) == LIST_TAG {
                                self.r = self.remainder(self.r);
                            }
                            if self.r == c {
                                self.perfect = false;
                                if self.chars_on_line > 0 {
                                    self.output.write_char(b' ');
                                    self.output.write_ln();
                                }
                                self.chars_on_line = 0;
                                self.output.write_text(b"Bad TFM file: ");
                                self.output.write_text(b"Cycle in a character list!");
                                self.output.write_ln();
                                self.output.write_text(b"Character ");
                                self.print_octal(c);
                                self.output.write_text(b" now ends the list.");
                                self.output.write_ln();
                                self.tfm[(4 * (self.char_base + c) + 2 + 1000) as usize] = (4
                                    * self.italic_index(c)) as u8;
                            } else {
                                self.left();
                                self.pl_file.write_text(b"NEXTLARGER");
                                self.out_char(self.remainder(c));
                                self.right();
                            };
                        };
                    }
                    EXT_TAG => {
                        if self.remainder(c) >= self.ne {
                            self.perfect = false;
                            self.output.write_char(b' ');
                            self.output.write_ln();
                            self.output.write_text(b"Extensible");
                            self.output.write_text(b" index for character ");
                            self.print_octal(c);
                            self.output.write_text(b" is too large;");
                            self.output.write_ln();
                            self.output.write_text(b"so I reset it to zero.");
                            self.output.write_ln();
                            self.tfm[(4 * (self.char_base + c) + 2 + 1000) as usize] = (4
                                * self.italic_index(c)) as u8;
                        } else {
                            self.left();
                            self.pl_file.write_text(b"VARCHAR");
                            self.out_ln();
                            for i2 in 0..=3 {
                                k = i2;
                                if k == 3
                                    || self
                                        .tfm[(4 * (self.exten_base + self.remainder(c)) + k + 1000)
                                        as usize] as i32 > 0
                                {
                                    self.left();
                                    match k {
                                        0 => {
                                            self.pl_file.write_text(b"TOP");
                                        }
                                        1 => {
                                            self.pl_file.write_text(b"MID");
                                        }
                                        2 => {
                                            self.pl_file.write_text(b"BOT");
                                        }
                                        3 => {
                                            self.pl_file.write_text(b"REP");
                                        }
                                        _ => {}
                                    };
                                    if self
                                        .nonexistent(
                                            self
                                                .tfm[(4 * (self.exten_base + self.remainder(c)) + k + 1000)
                                                as usize] as i32,
                                        )
                                    {
                                        self.out_char(c);
                                    } else {
                                        self.out_char(
                                            self
                                                .tfm[(4 * (self.exten_base + self.remainder(c)) + k + 1000)
                                                as usize] as i32,
                                        );
                                    };
                                    self.right();
                                }
                            }
                            self.right();
                        };
                    }
                    _ => {}
                };
                self.right();
            }
        }
    }
    /// Here is where `TFtoPL` begins and ends.
    ///
    /// §99
    pub fn main_program(&mut self, mut state: usize) {
        'machine0: loop {
            match state {
                0 => {
                    self.initialize();
                    if !self.organize() {
                        state = 1;
                        continue 'machine0;
                    }
                    self.do_simple_things();
                    if self.nl > 0 {
                        for i1 in 0..=self.nl - 1 {
                            self.ai = i1;
                            self.activity[self.ai as usize] = UNREACHABLE as u8;
                        }
                        if self.tfm[(4 * self.lig_kern_base + 1000) as usize] as i32
                            == 255
                        {
                            self.left();
                            self.pl_file.write_text(b"BOUNDARYCHAR");
                            self.boundary_char = self
                                .tfm[(4 * self.lig_kern_base + 1 + 1000) as usize] as i32;
                            self.out_char(self.boundary_char);
                            self.right();
                            self.activity[0] = PASS_THROUGH as u8;
                        }
                        if self
                            .tfm[(4 * (self.lig_kern_base + (self.nl - 1)) + 1000)
                            as usize] as i32 == 255
                        {
                            self.r = 256
                                * self
                                    .tfm[(4 * (self.lig_kern_base + (self.nl - 1)) + 2 + 1000)
                                    as usize] as i32
                                + self
                                    .tfm[(4 * (self.lig_kern_base + (self.nl - 1)) + 3 + 1000)
                                    as usize] as i32;
                            if self.r >= self.nl {
                                self.perfect = false;
                                self.output.write_char(b' ');
                                self.output.write_ln();
                                self.output
                                    .write_text(
                                        b"Ligature/kern starting index for boundarychar is too large;",
                                    );
                                self.output.write_text(b"so I removed it.");
                                self.output.write_ln();
                            } else {
                                self.label_ptr = 1;
                                self.label_table[1].cc = 256;
                                self.label_table[1].rr = self.r;
                                self.bchar_label = self.r;
                                self.activity[self.r as usize] = ACCESSIBLE as u8;
                            };
                            self.activity[(self.nl - 1) as usize] = PASS_THROUGH as u8;
                        }
                    }
                    for i2 in self.bc..=self.ec {
                        self.c = i2;
                        if self.tag(self.c) == LIG_TAG {
                            self.r = self.remainder(self.c);
                            if self.r < self.nl {
                                if self
                                    .tfm[(4 * (self.lig_kern_base + self.r) + 1000) as usize]
                                    as i32 > STOP_FLAG
                                {
                                    self.r = 256
                                        * self
                                            .tfm[(4 * (self.lig_kern_base + self.r) + 2 + 1000)
                                            as usize] as i32
                                        + self
                                            .tfm[(4 * (self.lig_kern_base + self.r) + 3 + 1000)
                                            as usize] as i32;
                                    if self.r < self.nl {
                                        if self.activity[self.remainder(self.c) as usize] as i32
                                            == UNREACHABLE
                                        {
                                            self.activity[self.remainder(self.c) as usize] = PASS_THROUGH
                                                as u8;
                                        }
                                    }
                                }
                            }
                            if self.r >= self.nl {
                                self.perfect = false;
                                self.output.write_char(b' ');
                                self.output.write_ln();
                                self.output
                                    .write_text(b"Ligature/kern starting index for character ");
                                self.print_octal(self.c);
                                self.output.write_text(b" is too large;");
                                self.output.write_ln();
                                self.output.write_text(b"so I removed it.");
                                self.output.write_ln();
                                self
                                    .tfm[(4 * (self.char_base + self.c) + 2 + 1000) as usize] = (4
                                    * self.italic_index(self.c)) as u8;
                            } else {
                                self.sort_ptr = self.label_ptr;
                                while self.label_table[self.sort_ptr as usize].rr > self.r {
                                    self.label_table[(self.sort_ptr + 1) as usize] = self
                                        .label_table[self.sort_ptr as usize];
                                    self.sort_ptr -= 1;
                                }
                                self.label_table[(self.sort_ptr + 1) as usize].cc = self.c;
                                self.label_table[(self.sort_ptr + 1) as usize].rr = self.r;
                                self.label_ptr += 1;
                                self.activity[self.r as usize] = ACCESSIBLE as u8;
                            };
                        }
                    }
                    self.label_table[(self.label_ptr + 1) as usize].rr = LIG_SIZE;
                    if self.nl > 0 {
                        self.left();
                        self.pl_file.write_text(b"LIGTABLE");
                        self.out_ln();
                        for i3 in 0..=self.nl - 1 {
                            self.ai = i3;
                            if self.activity[self.ai as usize] as i32 == ACCESSIBLE {
                                self.r = self
                                    .tfm[(4 * (self.lig_kern_base + self.ai) + 1000) as usize]
                                    as i32;
                                if self.r < STOP_FLAG {
                                    self.r = self.r + self.ai + 1;
                                    if self.r >= self.nl {
                                        self.perfect = false;
                                        if self.chars_on_line > 0 {
                                            self.output.write_char(b' ');
                                            self.output.write_ln();
                                        }
                                        self.chars_on_line = 0;
                                        self.output.write_text(b"Bad TFM file: ");
                                        self.output.write_text(b"Ligature/kern step ");
                                        self.output.write_int(self.ai, 1);
                                        self.output.write_text(b" skips too far;");
                                        self.output.write_ln();
                                        self.output.write_text(b"I made it stop.");
                                        self.output.write_ln();
                                        self
                                            .tfm[(4 * (self.lig_kern_base + self.ai) + 1000)
                                            as usize] = STOP_FLAG as u8;
                                    } else {
                                        self.activity[self.r as usize] = ACCESSIBLE as u8;
                                    };
                                }
                            }
                        }
                        self.sort_ptr = 1;
                        for i4 in 0..=self.nl - 1 {
                            self.acti = i4;
                            if self.activity[self.acti as usize] as i32 != PASS_THROUGH
                            {
                                self.i = self.acti;
                                if self.activity[self.i as usize] as i32 == UNREACHABLE {
                                    if self.level == 1 {
                                        self.left();
                                        self.pl_file
                                            .write_text(
                                                b"COMMENT THIS PART OF THE PROGRAM IS NEVER USED!",
                                            );
                                        self.out_ln();
                                    }
                                } else if self.level == 2 {
                                    self.right();
                                }
                                while self.i == self.label_table[self.sort_ptr as usize].rr
                                {
                                    self.left();
                                    self.pl_file.write_text(b"LABEL");
                                    if self.label_table[self.sort_ptr as usize].cc == 256 {
                                        self.pl_file.write_text(b" BOUNDARYCHAR");
                                    } else {
                                        self.out_char(self.label_table[self.sort_ptr as usize].cc);
                                    };
                                    self.right();
                                    self.sort_ptr += 1;
                                }
                                self.k = 4 * (self.lig_kern_base + self.i);
                                if self.tfm[(self.k + 1000) as usize] as i32 > STOP_FLAG {
                                    if 256 * self.tfm[(self.k + 2 + 1000) as usize] as i32
                                        + self.tfm[(self.k + 3 + 1000) as usize] as i32 >= self.nl
                                    {
                                        self.perfect = false;
                                        if self.chars_on_line > 0 {
                                            self.output.write_char(b' ');
                                            self.output.write_ln();
                                        }
                                        self.chars_on_line = 0;
                                        self.output.write_text(b"Bad TFM file: ");
                                        self.output
                                            .write_text(
                                                b"Ligature unconditional stop command address is too big.",
                                            );
                                        self.output.write_ln();
                                    }
                                } else if self.tfm[(self.k + 2 + 1000) as usize] as i32
                                    >= KERN_FLAG
                                {
                                    if self
                                        .nonexistent(self.tfm[(self.k + 1 + 1000) as usize] as i32)
                                    {
                                        if self.tfm[(self.k + 1 + 1000) as usize] as i32
                                            != self.boundary_char
                                        {
                                            self.perfect = false;
                                            if self.chars_on_line > 0 {
                                                self.output.write_char(b' ');
                                                self.output.write_ln();
                                            }
                                            self.chars_on_line = 0;
                                            self.output.write_text(b"Bad TFM file: ");
                                            self.output.write_text(b"Kern step for");
                                            self.output.write_text(b" nonexistent character ");
                                            self.print_octal(
                                                self.tfm[(self.k + 1 + 1000) as usize] as i32,
                                            );
                                            self.output.write_char(b'.');
                                            self.output.write_ln();
                                            self.tfm[(self.k + 1 + 1000) as usize] = self.bc as u8;
                                        }
                                    }
                                    self.left();
                                    self.pl_file.write_text(b"KRN");
                                    self.out_char(
                                        self.tfm[(self.k + 1 + 1000) as usize] as i32,
                                    );
                                    self.r = 256
                                        * (self.tfm[(self.k + 2 + 1000) as usize] as i32
                                            - KERN_FLAG)
                                        + self.tfm[(self.k + 3 + 1000) as usize] as i32;
                                    if self.r >= self.nk {
                                        self.perfect = false;
                                        if self.chars_on_line > 0 {
                                            self.output.write_char(b' ');
                                            self.output.write_ln();
                                        }
                                        self.chars_on_line = 0;
                                        self.output.write_text(b"Bad TFM file: ");
                                        self.output.write_text(b"Kern index too large.");
                                        self.output.write_ln();
                                        self.pl_file.write_text(b" R 0.0");
                                    } else {
                                        self.out_fix(4 * (self.kern_base + self.r));
                                    };
                                    self.right();
                                } else {
                                    if self
                                        .nonexistent(self.tfm[(self.k + 1 + 1000) as usize] as i32)
                                    {
                                        if self.tfm[(self.k + 1 + 1000) as usize] as i32
                                            != self.boundary_char
                                        {
                                            self.perfect = false;
                                            if self.chars_on_line > 0 {
                                                self.output.write_char(b' ');
                                                self.output.write_ln();
                                            }
                                            self.chars_on_line = 0;
                                            self.output.write_text(b"Bad TFM file: ");
                                            self.output.write_text(b"Ligature step for");
                                            self.output.write_text(b" nonexistent character ");
                                            self.print_octal(
                                                self.tfm[(self.k + 1 + 1000) as usize] as i32,
                                            );
                                            self.output.write_char(b'.');
                                            self.output.write_ln();
                                            self.tfm[(self.k + 1 + 1000) as usize] = self.bc as u8;
                                        }
                                    }
                                    if self
                                        .nonexistent(self.tfm[(self.k + 3 + 1000) as usize] as i32)
                                    {
                                        self.perfect = false;
                                        if self.chars_on_line > 0 {
                                            self.output.write_char(b' ');
                                            self.output.write_ln();
                                        }
                                        self.chars_on_line = 0;
                                        self.output.write_text(b"Bad TFM file: ");
                                        self.output.write_text(b"Ligature step produces the");
                                        self.output.write_text(b" nonexistent character ");
                                        self.print_octal(
                                            self.tfm[(self.k + 3 + 1000) as usize] as i32,
                                        );
                                        self.output.write_char(b'.');
                                        self.output.write_ln();
                                        self.tfm[(self.k + 3 + 1000) as usize] = self.bc as u8;
                                    }
                                    self.left();
                                    self.r = self.tfm[(self.k + 2 + 1000) as usize] as i32;
                                    if self.r == 4 || self.r > 7 && self.r != 11 {
                                        self.output
                                            .write_text(
                                                b"Ligature step with nonstandard code changed to LIG",
                                            );
                                        self.output.write_ln();
                                        self.r = 0;
                                        self.tfm[(self.k + 2 + 1000) as usize] = 0;
                                    }
                                    if self.r % 4 > 1 {
                                        self.pl_file.write_char(b'/');
                                    }
                                    self.pl_file.write_text(b"LIG");
                                    if odd(self.r) {
                                        self.pl_file.write_char(b'/');
                                    }
                                    while self.r > 3 {
                                        self.pl_file.write_char(b'>');
                                        self.r -= 4;
                                    }
                                    self.out_char(
                                        self.tfm[(self.k + 1 + 1000) as usize] as i32,
                                    );
                                    self.out_char(
                                        self.tfm[(self.k + 3 + 1000) as usize] as i32,
                                    );
                                    self.right();
                                };
                                if self.tfm[(self.k + 1000) as usize] as i32 > 0 {
                                    if self.level == 1 {
                                        if self.tfm[(self.k + 1000) as usize] as i32 >= STOP_FLAG {
                                            self.pl_file.write_text(b"(STOP)");
                                        } else {
                                            self.count = 0;
                                            for i5 in self.i
                                                + 1..=self.i + self.tfm[(self.k + 1000) as usize] as i32
                                            {
                                                self.ai = i5;
                                                if self.activity[self.ai as usize] as i32 == ACCESSIBLE {
                                                    self.count += 1;
                                                }
                                            }
                                            self.pl_file.write_text(b"(SKIP D ");
                                            self.pl_file.write_int(self.count, 1);
                                            self.pl_file.write_char(b')');
                                        };
                                        self.out_ln();
                                    }
                                }
                            }
                        }
                        if self.level == 2 {
                            self.right();
                        }
                        self.right();
                        self.hash_ptr = 0;
                        self.y_lig_cycle = 256;
                        for i6 in 0..=HASH_SIZE {
                            self.hh = i6;
                            self.hash[self.hh as usize] = 0;
                        }
                        for i7 in self.bc..=self.ec {
                            self.c = i7;
                            if self.tag(self.c) == LIG_TAG {
                                self.i = self.remainder(self.c);
                                if self
                                    .tfm[(4 * (self.lig_kern_base + self.i) + 1000) as usize]
                                    as i32 > STOP_FLAG
                                {
                                    self.i = 256
                                        * self
                                            .tfm[(4 * (self.lig_kern_base + self.i) + 2 + 1000)
                                            as usize] as i32
                                        + self
                                            .tfm[(4 * (self.lig_kern_base + self.i) + 3 + 1000)
                                            as usize] as i32;
                                }
                                loop {
                                    self.hash_input();
                                    self.k = self
                                        .tfm[(4 * (self.lig_kern_base + self.i) + 1000) as usize]
                                        as i32;
                                    if self.k >= STOP_FLAG {
                                        self.i = self.nl;
                                    } else {
                                        self.i = self.i + 1 + self.k;
                                    };
                                    if self.i >= self.nl {
                                        break;
                                    }
                                };
                            }
                        }
                        if self.bchar_label < self.nl {
                            self.c = 256;
                            self.i = self.bchar_label;
                            loop {
                                self.hash_input();
                                self.k = self
                                    .tfm[(4 * (self.lig_kern_base + self.i) + 1000) as usize]
                                    as i32;
                                if self.k >= STOP_FLAG {
                                    self.i = self.nl;
                                } else {
                                    self.i = self.i + 1 + self.k;
                                };
                                if self.i >= self.nl {
                                    break;
                                }
                            };
                        }
                        if self.hash_ptr == HASH_SIZE {
                            self.output
                                .write_text(
                                    b"Sorry, I haven't room for so many ligature/kern pairs!",
                                );
                            self.output.write_ln();
                            state = 1;
                            continue 'machine0;
                        }
                        for i8 in 1..=self.hash_ptr {
                            self.hh = i8;
                            self.r = self.hash_list[self.hh as usize] as i32;
                            if self.class[self.r as usize] as i32 > SIMPLE {
                                self.r = self
                                    .f(
                                        self.r,
                                        (self.hash[self.r as usize] - 1) / 256,
                                        (self.hash[self.r as usize] - 1) % 256,
                                    );
                            }
                        }
                        if self.y_lig_cycle < 256 {
                            self.output
                                .write_text(b"Infinite ligature loop starting with ");
                            if self.x_lig_cycle == 256 {
                                self.output.write_text(b"boundary");
                            } else {
                                self.print_octal(self.x_lig_cycle);
                            };
                            self.output.write_text(b" and ");
                            self.print_octal(self.y_lig_cycle);
                            self.output.write_char(b'!');
                            self.output.write_ln();
                            self.pl_file
                                .write_text(b"(INFINITE LIGATURE LOOP MUST BE BROKEN!)");
                            state = 1;
                            continue 'machine0;
                        }
                    }
                    if self.ne > 0 {
                        for i9 in 0..=self.ne - 1 {
                            self.c = i9;
                            for i10 in 0..=3 {
                                self.d = i10;
                                self.k = 4 * (self.exten_base + self.c) + self.d;
                                if self.tfm[(self.k + 1000) as usize] as i32 > 0
                                    || self.d == 3
                                {
                                    if self
                                        .nonexistent(self.tfm[(self.k + 1000) as usize] as i32)
                                    {
                                        self.perfect = false;
                                        if self.chars_on_line > 0 {
                                            self.output.write_char(b' ');
                                            self.output.write_ln();
                                        }
                                        self.chars_on_line = 0;
                                        self.output.write_text(b"Bad TFM file: ");
                                        self.output.write_text(b"Extensible recipe involves the");
                                        self.output.write_text(b" nonexistent character ");
                                        self.print_octal(self.tfm[(self.k + 1000) as usize] as i32);
                                        self.output.write_char(b'.');
                                        self.output.write_ln();
                                        if self.d < 3 {
                                            self.tfm[(self.k + 1000) as usize] = 0;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    self.do_characters();
                    self.output.write_char(b'.');
                    self.output.write_ln();
                    if self.level != 0 {
                        self.output.write_text(b"This program isn't working!");
                        self.output.write_ln();
                    }
                    if !self.perfect {
                        self.pl_file
                            .write_text(
                                b"(COMMENT THE TFM FILE WAS BAD, SO THE DATA HAS BEEN CHANGED!)",
                            );
                        self.pl_file.write_ln();
                    }
                    state = 1;
                }
                _ => {
                    break 'machine0;
                }
            };
        };
    }
}
