//! The main program.
//!
//! Methods of [`Tftopl`]:
//!
//! - [`do_simple_things`](crate::Tftopl::do_simple_things): Next we do the simple things.
//! - [`do_characters`](crate::Tftopl::do_characters): And then there’s a routine for individual characters.
//! - [`main_program`](crate::Tftopl::main_program): Here is where `TFtoPL` begins and ends.
//!
//! # The main program
//!
//! Part 7 of the book, §96 to §99.
//!
//! # System-dependent changes
//!
//! Part 8 of the book, §100 to §100.
//!
//! ## §100
//!
//! This section should be replaced, if necessary, by changes to the program
//! that are necessary to make `TFtoPL` work at a particular installation.
//! It is usually best to design your change file so that all changes to
//! previous sections preserve the section numbering; then everybody’s version
//! will be consistent with the printed program. More extensive changes,
//! which introduce new sections, can be inserted here; then only the index
//! itself will get a new section number.
//!
//! # Index
//!
//! Part 9 of the book, §101.
//!
//! ## §101
//!
//! Pointers to error messages appear here together with the section numbers
//! where each identifier is used.

use crate::Tftopl;
use crate::config::{HASH_SIZE, LIG_SIZE, TFM_SIZE};
use crate::format::{EXT_TAG, Files, KERN_FLAG, LIG_TAG, LIST_TAG, NO_TAG, STOP_FLAG};
use crate::metrics::{
    CHECK_SUM, DESIGN_SIZE, FAMILY, Index, MATHEX, MATHSY, Metrics, SCHEME, VANILLA,
};
use crate::characters::{ACCESSIBLE, PASS_THROUGH, UNREACHABLE};
use crate::characters::loops::SIMPLE;
use pascal_rt::odd;

impl Files {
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
    pub fn organize(&mut self, metrics: &mut Metrics) -> bool {
        let mut ret: bool = false;
        let mut tfm_ptr: Index = Index(0);
        'l9999: {
            metrics.tfm[1000] = self.tfm_file.cur as i32 as u8;
            self.tfm_file.get();
            if metrics.tfm[1000] as i32 > 127 {
                self.output.write_text(b"The first byte of the input file exceeds 127!");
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
            metrics.tfm[1001] = self.tfm_file.cur as i32 as u8;
            self.tfm_file.get();
            self.lf = metrics.tfm[1000] as i32 * 256 + metrics.tfm[1001] as i32;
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
                tfm_ptr = Index(i0);
                if self.tfm_file.eof() {
                    self.output.write_text(b"The file has fewer bytes than it claims!");
                    self.output.write_ln();
                    self.output
                        .write_text(
                            b"Sorry, but I can't go on; are you sure this is a TFM?",
                        );
                    self.output.write_ln();
                    break 'l9999;
                }
                metrics.tfm[(tfm_ptr.0 + 1000) as usize] = self.tfm_file.cur as i32
                    as u8;
                self.tfm_file.get();
            }
            if !self.tfm_file.eof() {
                self.output
                    .write_text(b"There's some extra junk at the end of the TFM file,");
                self.output.write_ln();
                self.output.write_text(b"but I'll proceed as if it weren't there.");
                self.output.write_ln();
            }
            tfm_ptr = Index(2);
            if metrics.tfm[(tfm_ptr.0 + 1000) as usize] as i32 > 127 {
                self.output.write_text(b"One of the subfile sizes is negative!");
                self.output.write_ln();
                self.output
                    .write_text(
                        b"Sorry, but I can't go on; are you sure this is a TFM?",
                    );
                self.output.write_ln();
                break 'l9999;
            }
            self.lh = metrics.tfm[(tfm_ptr.0 + 1000) as usize] as i32 * 256
                + metrics.tfm[((tfm_ptr + 1).0 + 1000) as usize] as i32;
            tfm_ptr += 2;
            if metrics.tfm[(tfm_ptr.0 + 1000) as usize] as i32 > 127 {
                self.output.write_text(b"One of the subfile sizes is negative!");
                self.output.write_ln();
                self.output
                    .write_text(
                        b"Sorry, but I can't go on; are you sure this is a TFM?",
                    );
                self.output.write_ln();
                break 'l9999;
            }
            self.bc = metrics.tfm[(tfm_ptr.0 + 1000) as usize] as i32 * 256
                + metrics.tfm[((tfm_ptr + 1).0 + 1000) as usize] as i32;
            tfm_ptr += 2;
            if metrics.tfm[(tfm_ptr.0 + 1000) as usize] as i32 > 127 {
                self.output.write_text(b"One of the subfile sizes is negative!");
                self.output.write_ln();
                self.output
                    .write_text(
                        b"Sorry, but I can't go on; are you sure this is a TFM?",
                    );
                self.output.write_ln();
                break 'l9999;
            }
            self.ec = metrics.tfm[(tfm_ptr.0 + 1000) as usize] as i32 * 256
                + metrics.tfm[((tfm_ptr + 1).0 + 1000) as usize] as i32;
            tfm_ptr += 2;
            if metrics.tfm[(tfm_ptr.0 + 1000) as usize] as i32 > 127 {
                self.output.write_text(b"One of the subfile sizes is negative!");
                self.output.write_ln();
                self.output
                    .write_text(
                        b"Sorry, but I can't go on; are you sure this is a TFM?",
                    );
                self.output.write_ln();
                break 'l9999;
            }
            self.nw = metrics.tfm[(tfm_ptr.0 + 1000) as usize] as i32 * 256
                + metrics.tfm[((tfm_ptr + 1).0 + 1000) as usize] as i32;
            tfm_ptr += 2;
            if metrics.tfm[(tfm_ptr.0 + 1000) as usize] as i32 > 127 {
                self.output.write_text(b"One of the subfile sizes is negative!");
                self.output.write_ln();
                self.output
                    .write_text(
                        b"Sorry, but I can't go on; are you sure this is a TFM?",
                    );
                self.output.write_ln();
                break 'l9999;
            }
            self.nh = metrics.tfm[(tfm_ptr.0 + 1000) as usize] as i32 * 256
                + metrics.tfm[((tfm_ptr + 1).0 + 1000) as usize] as i32;
            tfm_ptr += 2;
            if metrics.tfm[(tfm_ptr.0 + 1000) as usize] as i32 > 127 {
                self.output.write_text(b"One of the subfile sizes is negative!");
                self.output.write_ln();
                self.output
                    .write_text(
                        b"Sorry, but I can't go on; are you sure this is a TFM?",
                    );
                self.output.write_ln();
                break 'l9999;
            }
            self.nd = metrics.tfm[(tfm_ptr.0 + 1000) as usize] as i32 * 256
                + metrics.tfm[((tfm_ptr + 1).0 + 1000) as usize] as i32;
            tfm_ptr += 2;
            if metrics.tfm[(tfm_ptr.0 + 1000) as usize] as i32 > 127 {
                self.output.write_text(b"One of the subfile sizes is negative!");
                self.output.write_ln();
                self.output
                    .write_text(
                        b"Sorry, but I can't go on; are you sure this is a TFM?",
                    );
                self.output.write_ln();
                break 'l9999;
            }
            self.ni = metrics.tfm[(tfm_ptr.0 + 1000) as usize] as i32 * 256
                + metrics.tfm[((tfm_ptr + 1).0 + 1000) as usize] as i32;
            tfm_ptr += 2;
            if metrics.tfm[(tfm_ptr.0 + 1000) as usize] as i32 > 127 {
                self.output.write_text(b"One of the subfile sizes is negative!");
                self.output.write_ln();
                self.output
                    .write_text(
                        b"Sorry, but I can't go on; are you sure this is a TFM?",
                    );
                self.output.write_ln();
                break 'l9999;
            }
            self.nl = metrics.tfm[(tfm_ptr.0 + 1000) as usize] as i32 * 256
                + metrics.tfm[((tfm_ptr + 1).0 + 1000) as usize] as i32;
            tfm_ptr += 2;
            if metrics.tfm[(tfm_ptr.0 + 1000) as usize] as i32 > 127 {
                self.output.write_text(b"One of the subfile sizes is negative!");
                self.output.write_ln();
                self.output
                    .write_text(
                        b"Sorry, but I can't go on; are you sure this is a TFM?",
                    );
                self.output.write_ln();
                break 'l9999;
            }
            self.nk = metrics.tfm[(tfm_ptr.0 + 1000) as usize] as i32 * 256
                + metrics.tfm[((tfm_ptr + 1).0 + 1000) as usize] as i32;
            tfm_ptr += 2;
            if metrics.tfm[(tfm_ptr.0 + 1000) as usize] as i32 > 127 {
                self.output.write_text(b"One of the subfile sizes is negative!");
                self.output.write_ln();
                self.output
                    .write_text(
                        b"Sorry, but I can't go on; are you sure this is a TFM?",
                    );
                self.output.write_ln();
                break 'l9999;
            }
            self.ne = metrics.tfm[(tfm_ptr.0 + 1000) as usize] as i32 * 256
                + metrics.tfm[((tfm_ptr + 1).0 + 1000) as usize] as i32;
            tfm_ptr += 2;
            if metrics.tfm[(tfm_ptr.0 + 1000) as usize] as i32 > 127 {
                self.output.write_text(b"One of the subfile sizes is negative!");
                self.output.write_ln();
                self.output
                    .write_text(
                        b"Sorry, but I can't go on; are you sure this is a TFM?",
                    );
                self.output.write_ln();
                break 'l9999;
            }
            self.np = metrics.tfm[(tfm_ptr.0 + 1000) as usize] as i32 * 256
                + metrics.tfm[((tfm_ptr + 1).0 + 1000) as usize] as i32;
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
                    .write_text(b"The lig/kern program is longer than I can handle!");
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
                self.output.write_text(b"Incomplete subfiles for character dimensions!");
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
                != 6 + self.lh + (self.ec - self.bc + 1) + self.nw + self.nh + self.nd
                    + self.ni + self.nl + self.nk + self.ne + self.np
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
            metrics.char_base = 6 + self.lh - self.bc;
            metrics.width_base = metrics.char_base + self.ec + 1;
            metrics.height_base = metrics.width_base + self.nw;
            metrics.depth_base = metrics.height_base + self.nh;
            metrics.italic_base = metrics.depth_base + self.nd;
            metrics.lig_kern_base = metrics.italic_base + self.ni;
            metrics.kern_base = metrics.lig_kern_base + self.nl;
            metrics.exten_base = metrics.kern_base + self.nk;
            metrics.param_base = metrics.exten_base + self.ne - 1;
            ret = true;
            return ret;
        };
        ret = false;
        ret
    }
}

/// # The main program
///
/// See [`job`](crate::job).
impl Tftopl {
    /// Next we do the simple things.
    ///
    /// §97
    pub fn do_simple_things(&mut self) {
        let mut i: Index = Index(0);
        self.metrics.font_type = VANILLA;
        if self.files.lh >= 12 {
            self.characters
                .check_bcpl(
                    Index(SCHEME),
                    Index(40),
                    &mut self.files,
                    &mut self.metrics,
                );
            if self.metrics.tfm[1032] as i32 >= 11 && self.metrics.tfm[1033] as i32 == 84
                && self.metrics.tfm[1034] as i32 == 69
                && self.metrics.tfm[1035] as i32 == 88
                && self.metrics.tfm[1036] as i32 == 32
                && self.metrics.tfm[1037] as i32 == 77
                && self.metrics.tfm[1038] as i32 == 65
                && self.metrics.tfm[1039] as i32 == 84
                && self.metrics.tfm[1040] as i32 == 72
                && self.metrics.tfm[1041] as i32 == 32
            {
                if self.metrics.tfm[1042] as i32 == 83
                    && self.metrics.tfm[1043] as i32 == 89
                {
                    self.metrics.font_type = MATHSY;
                } else if self.metrics.tfm[1042] as i32 == 69
                    && self.metrics.tfm[1043] as i32 == 88
                {
                    self.metrics.font_type = MATHEX;
                }
            }
            if self.files.lh >= 17 {
                self.writer.left(&mut self.files);
                self.files.pl_file.write_text(b"FAMILY");
                self.characters
                    .check_bcpl(
                        Index(FAMILY),
                        Index(20),
                        &mut self.files,
                        &mut self.metrics,
                    );
                self.writer.out_bcpl(Index(FAMILY), &mut self.files, &mut self.metrics);
                self.writer.right(&mut self.files);
                if self.files.lh >= 18 {
                    self.writer.left(&mut self.files);
                    self.files.pl_file.write_text(b"FACE");
                    self.writer.out_face(Index(95), &mut self.files, &mut self.metrics);
                    self.writer.right(&mut self.files);
                    for i0 in 18..=self.files.lh - 1 {
                        i = Index(i0);
                        self.writer.left(&mut self.files);
                        self.files.pl_file.write_text(b"HEADER D ");
                        self.files.pl_file.write_int(i.0, 1);
                        self.writer
                            .out_octal(
                                Index(CHECK_SUM + 4 * i.0),
                                Index(4),
                                &mut self.files,
                                &mut self.metrics,
                            );
                        self.writer.right(&mut self.files);
                    }
                }
            }
            self.writer.left(&mut self.files);
            self.files.pl_file.write_text(b"CODINGSCHEME");
            self.writer.out_bcpl(Index(SCHEME), &mut self.files, &mut self.metrics);
            self.writer.right(&mut self.files);
        }
        self.writer.left(&mut self.files);
        self.files.pl_file.write_text(b"DESIGNSIZE");
        if self.metrics.tfm[1028] as i32 > 127 {
            self.characters.perfect = false;
            if self.characters.chars_on_line > 0 {
                self.files.output.write_char(b' ');
                self.files.output.write_ln();
            }
            self.characters.chars_on_line = 0;
            self.files.output.write_text(b"Bad TFM file: ");
            self.files.output.write_text(b"Design size ");
            self.files.output.write_text(b"negative");
            self.files.output.write_char(b'!');
            self.files.output.write_ln();
            self.files.output.write_text(b"I've set it to 10 points.");
            self.files.output.write_ln();
            self.files.pl_file.write_text(b" D 10");
        } else if self.metrics.tfm[1028] as i32 == 0
            && (self.metrics.tfm[1029] as i32) < 16
        {
            self.characters.perfect = false;
            if self.characters.chars_on_line > 0 {
                self.files.output.write_char(b' ');
                self.files.output.write_ln();
            }
            self.characters.chars_on_line = 0;
            self.files.output.write_text(b"Bad TFM file: ");
            self.files.output.write_text(b"Design size ");
            self.files.output.write_text(b"too small");
            self.files.output.write_char(b'!');
            self.files.output.write_ln();
            self.files.output.write_text(b"I've set it to 10 points.");
            self.files.output.write_ln();
            self.files.pl_file.write_text(b" D 10");
        } else {
            self.writer.out_fix(Index(DESIGN_SIZE), &mut self.files, &mut self.metrics);
        };
        self.writer.right(&mut self.files);
        self.files.pl_file.write_text(b"(COMMENT DESIGNSIZE IS IN POINTS)");
        self.writer.out_ln(&mut self.files);
        self.files
            .pl_file
            .write_text(b"(COMMENT OTHER SIZES ARE MULTIPLES OF DESIGNSIZE)");
        self.writer.out_ln(&mut self.files);
        self.writer.left(&mut self.files);
        self.files.pl_file.write_text(b"CHECKSUM");
        self.writer
            .out_octal(Index(CHECK_SUM), Index(4), &mut self.files, &mut self.metrics);
        self.writer.right(&mut self.files);
        if self.files.lh > 17 && self.metrics.tfm[1092] as i32 > 127 {
            self.writer.left(&mut self.files);
            self.files.pl_file.write_text(b"SEVENBITSAFEFLAG TRUE");
            self.writer.right(&mut self.files);
        }
        if self.files.np > 0 {
            self.writer.left(&mut self.files);
            self.files.pl_file.write_text(b"FONTDIMEN");
            self.writer.out_ln(&mut self.files);
            for i1 in 1..=self.files.np {
                i = Index(i1);
                self.writer.left(&mut self.files);
                if i == 1 {
                    self.files.pl_file.write_text(b"SLANT");
                } else {
                    if self
                        .metrics
                        .tfm[(4 * (self.metrics.param_base + i).0 + 1000) as usize]
                        as i32 > 0
                        && (self
                            .metrics
                            .tfm[(4 * (self.metrics.param_base + i).0 + 1000) as usize]
                            as i32) < 255
                    {
                        self
                            .metrics
                            .tfm[(4 * (self.metrics.param_base + i).0 + 1000)
                            as usize] = 0;
                        self
                            .metrics
                            .tfm[(4 * (self.metrics.param_base + i).0 + 1 + 1000)
                            as usize] = 0;
                        self
                            .metrics
                            .tfm[(4 * (self.metrics.param_base + i).0 + 2 + 1000)
                            as usize] = 0;
                        self
                            .metrics
                            .tfm[(4 * (self.metrics.param_base + i).0 + 3 + 1000)
                            as usize] = 0;
                        self.characters.perfect = false;
                        if self.characters.chars_on_line > 0 {
                            self.files.output.write_char(b' ');
                            self.files.output.write_ln();
                        }
                        self.characters.chars_on_line = 0;
                        self.files.output.write_text(b"Bad TFM file: ");
                        self.files.output.write_text(b"Parameter");
                        self.files.output.write_char(b' ');
                        self.files.output.write_int(i.0, 1);
                        self.files.output.write_text(b" is too big;");
                        self.files.output.write_ln();
                        self.files.output.write_text(b"I have set it to zero.");
                        self.files.output.write_ln();
                    }
                    if i <= 7 {
                        match i {
                            Index(2) => {
                                self.files.pl_file.write_text(b"SPACE");
                            }
                            Index(3) => {
                                self.files.pl_file.write_text(b"STRETCH");
                            }
                            Index(4) => {
                                self.files.pl_file.write_text(b"SHRINK");
                            }
                            Index(5) => {
                                self.files.pl_file.write_text(b"XHEIGHT");
                            }
                            Index(6) => {
                                self.files.pl_file.write_text(b"QUAD");
                            }
                            Index(7) => {
                                self.files.pl_file.write_text(b"EXTRASPACE");
                            }
                            _ => {}
                        };
                    } else if i <= 22 && self.metrics.font_type == MATHSY {
                        match i {
                            Index(8) => {
                                self.files.pl_file.write_text(b"NUM1");
                            }
                            Index(9) => {
                                self.files.pl_file.write_text(b"NUM2");
                            }
                            Index(10) => {
                                self.files.pl_file.write_text(b"NUM3");
                            }
                            Index(11) => {
                                self.files.pl_file.write_text(b"DENOM1");
                            }
                            Index(12) => {
                                self.files.pl_file.write_text(b"DENOM2");
                            }
                            Index(13) => {
                                self.files.pl_file.write_text(b"SUP1");
                            }
                            Index(14) => {
                                self.files.pl_file.write_text(b"SUP2");
                            }
                            Index(15) => {
                                self.files.pl_file.write_text(b"SUP3");
                            }
                            Index(16) => {
                                self.files.pl_file.write_text(b"SUB1");
                            }
                            Index(17) => {
                                self.files.pl_file.write_text(b"SUB2");
                            }
                            Index(18) => {
                                self.files.pl_file.write_text(b"SUPDROP");
                            }
                            Index(19) => {
                                self.files.pl_file.write_text(b"SUBDROP");
                            }
                            Index(20) => {
                                self.files.pl_file.write_text(b"DELIM1");
                            }
                            Index(21) => {
                                self.files.pl_file.write_text(b"DELIM2");
                            }
                            Index(22) => {
                                self.files.pl_file.write_text(b"AXISHEIGHT");
                            }
                            _ => {}
                        };
                    } else if i <= 13 && self.metrics.font_type == MATHEX {
                        if i == 8 {
                            self.files.pl_file.write_text(b"DEFAULTRULETHICKNESS");
                        } else {
                            self.files.pl_file.write_text(b"BIGOPSPACING");
                            self.files.pl_file.write_int((i - 8).0, 1);
                        };
                    } else {
                        self.files.pl_file.write_text(b"PARAMETER D ");
                        self.files.pl_file.write_int(i.0, 1);
                    };
                };
                self.writer
                    .out_fix(
                        Index(4 * (self.metrics.param_base + i).0),
                        &mut self.files,
                        &mut self.metrics,
                    );
                self.writer.right(&mut self.files);
            }
            self.writer.right(&mut self.files);
        }
        if self.metrics.font_type == MATHSY && self.files.np != 22 {
            self.files
                .output
                .write_text(
                    b"Unusual number of fontdimen parameters for a math symbols font (",
                );
            self.files.output.write_int(self.files.np, 1);
            self.files.output.write_text(b" not 22).");
            self.files.output.write_ln();
        } else if self.metrics.font_type == MATHEX && self.files.np != 13 {
            self.files
                .output
                .write_text(
                    b"Unusual number of fontdimen parameters for an extension font (",
                );
            self.files.output.write_int(self.files.np, 1);
            self.files.output.write_text(b" not 13).");
            self.files.output.write_ln();
        }
        if self.metrics.tfm[(4 * self.metrics.width_base + 1000) as usize] as i32 > 0
            || self.metrics.tfm[(4 * self.metrics.width_base + 1 + 1000) as usize] as i32
                > 0
            || self.metrics.tfm[(4 * self.metrics.width_base + 2 + 1000) as usize] as i32
                > 0
            || self.metrics.tfm[(4 * self.metrics.width_base + 3 + 1000) as usize] as i32
                > 0
        {
            self.characters.perfect = false;
            if self.characters.chars_on_line > 0 {
                self.files.output.write_char(b' ');
                self.files.output.write_ln();
            }
            self.characters.chars_on_line = 0;
            self.files.output.write_text(b"Bad TFM file: ");
            self.files.output.write_text(b"width[0] should be zero.");
            self.files.output.write_ln();
        }
        if self.metrics.tfm[(4 * self.metrics.height_base + 1000) as usize] as i32 > 0
            || self.metrics.tfm[(4 * self.metrics.height_base + 1 + 1000) as usize]
                as i32 > 0
            || self.metrics.tfm[(4 * self.metrics.height_base + 2 + 1000) as usize]
                as i32 > 0
            || self.metrics.tfm[(4 * self.metrics.height_base + 3 + 1000) as usize]
                as i32 > 0
        {
            self.characters.perfect = false;
            if self.characters.chars_on_line > 0 {
                self.files.output.write_char(b' ');
                self.files.output.write_ln();
            }
            self.characters.chars_on_line = 0;
            self.files.output.write_text(b"Bad TFM file: ");
            self.files.output.write_text(b"height[0] should be zero.");
            self.files.output.write_ln();
        }
        if self.metrics.tfm[(4 * self.metrics.depth_base + 1000) as usize] as i32 > 0
            || self.metrics.tfm[(4 * self.metrics.depth_base + 1 + 1000) as usize] as i32
                > 0
            || self.metrics.tfm[(4 * self.metrics.depth_base + 2 + 1000) as usize] as i32
                > 0
            || self.metrics.tfm[(4 * self.metrics.depth_base + 3 + 1000) as usize] as i32
                > 0
        {
            self.characters.perfect = false;
            if self.characters.chars_on_line > 0 {
                self.files.output.write_char(b' ');
                self.files.output.write_ln();
            }
            self.characters.chars_on_line = 0;
            self.files.output.write_text(b"Bad TFM file: ");
            self.files.output.write_text(b"depth[0] should be zero.");
            self.files.output.write_ln();
        }
        if self.metrics.tfm[(4 * self.metrics.italic_base + 1000) as usize] as i32 > 0
            || self.metrics.tfm[(4 * self.metrics.italic_base + 1 + 1000) as usize]
                as i32 > 0
            || self.metrics.tfm[(4 * self.metrics.italic_base + 2 + 1000) as usize]
                as i32 > 0
            || self.metrics.tfm[(4 * self.metrics.italic_base + 3 + 1000) as usize]
                as i32 > 0
        {
            self.characters.perfect = false;
            if self.characters.chars_on_line > 0 {
                self.files.output.write_char(b' ');
                self.files.output.write_ln();
            }
            self.characters.chars_on_line = 0;
            self.files.output.write_text(b"Bad TFM file: ");
            self.files.output.write_text(b"italic[0] should be zero.");
            self.files.output.write_ln();
        }
        for i2 in 0..=self.files.nw - 1 {
            i = Index(i2);
            if self.metrics.tfm[(4 * (self.metrics.width_base + i).0 + 1000) as usize]
                as i32 > 0
                && (self
                    .metrics
                    .tfm[(4 * (self.metrics.width_base + i).0 + 1000) as usize] as i32)
                    < 255
            {
                self
                    .metrics
                    .tfm[(4 * (self.metrics.width_base + i).0 + 1000) as usize] = 0;
                self
                    .metrics
                    .tfm[(4 * (self.metrics.width_base + i).0 + 1 + 1000) as usize] = 0;
                self
                    .metrics
                    .tfm[(4 * (self.metrics.width_base + i).0 + 2 + 1000) as usize] = 0;
                self
                    .metrics
                    .tfm[(4 * (self.metrics.width_base + i).0 + 3 + 1000) as usize] = 0;
                self.characters.perfect = false;
                if self.characters.chars_on_line > 0 {
                    self.files.output.write_char(b' ');
                    self.files.output.write_ln();
                }
                self.characters.chars_on_line = 0;
                self.files.output.write_text(b"Bad TFM file: ");
                self.files.output.write_text(b"Width");
                self.files.output.write_char(b' ');
                self.files.output.write_int(i.0, 1);
                self.files.output.write_text(b" is too big;");
                self.files.output.write_ln();
                self.files.output.write_text(b"I have set it to zero.");
                self.files.output.write_ln();
            }
        }
        for i3 in 0..=self.files.nh - 1 {
            i = Index(i3);
            if self.metrics.tfm[(4 * (self.metrics.height_base + i).0 + 1000) as usize]
                as i32 > 0
                && (self
                    .metrics
                    .tfm[(4 * (self.metrics.height_base + i).0 + 1000) as usize] as i32)
                    < 255
            {
                self
                    .metrics
                    .tfm[(4 * (self.metrics.height_base + i).0 + 1000) as usize] = 0;
                self
                    .metrics
                    .tfm[(4 * (self.metrics.height_base + i).0 + 1 + 1000) as usize] = 0;
                self
                    .metrics
                    .tfm[(4 * (self.metrics.height_base + i).0 + 2 + 1000) as usize] = 0;
                self
                    .metrics
                    .tfm[(4 * (self.metrics.height_base + i).0 + 3 + 1000) as usize] = 0;
                self.characters.perfect = false;
                if self.characters.chars_on_line > 0 {
                    self.files.output.write_char(b' ');
                    self.files.output.write_ln();
                }
                self.characters.chars_on_line = 0;
                self.files.output.write_text(b"Bad TFM file: ");
                self.files.output.write_text(b"Height");
                self.files.output.write_char(b' ');
                self.files.output.write_int(i.0, 1);
                self.files.output.write_text(b" is too big;");
                self.files.output.write_ln();
                self.files.output.write_text(b"I have set it to zero.");
                self.files.output.write_ln();
            }
        }
        for i4 in 0..=self.files.nd - 1 {
            i = Index(i4);
            if self.metrics.tfm[(4 * (self.metrics.depth_base + i).0 + 1000) as usize]
                as i32 > 0
                && (self
                    .metrics
                    .tfm[(4 * (self.metrics.depth_base + i).0 + 1000) as usize] as i32)
                    < 255
            {
                self
                    .metrics
                    .tfm[(4 * (self.metrics.depth_base + i).0 + 1000) as usize] = 0;
                self
                    .metrics
                    .tfm[(4 * (self.metrics.depth_base + i).0 + 1 + 1000) as usize] = 0;
                self
                    .metrics
                    .tfm[(4 * (self.metrics.depth_base + i).0 + 2 + 1000) as usize] = 0;
                self
                    .metrics
                    .tfm[(4 * (self.metrics.depth_base + i).0 + 3 + 1000) as usize] = 0;
                self.characters.perfect = false;
                if self.characters.chars_on_line > 0 {
                    self.files.output.write_char(b' ');
                    self.files.output.write_ln();
                }
                self.characters.chars_on_line = 0;
                self.files.output.write_text(b"Bad TFM file: ");
                self.files.output.write_text(b"Depth");
                self.files.output.write_char(b' ');
                self.files.output.write_int(i.0, 1);
                self.files.output.write_text(b" is too big;");
                self.files.output.write_ln();
                self.files.output.write_text(b"I have set it to zero.");
                self.files.output.write_ln();
            }
        }
        for i5 in 0..=self.files.ni - 1 {
            i = Index(i5);
            if self.metrics.tfm[(4 * (self.metrics.italic_base + i).0 + 1000) as usize]
                as i32 > 0
                && (self
                    .metrics
                    .tfm[(4 * (self.metrics.italic_base + i).0 + 1000) as usize] as i32)
                    < 255
            {
                self
                    .metrics
                    .tfm[(4 * (self.metrics.italic_base + i).0 + 1000) as usize] = 0;
                self
                    .metrics
                    .tfm[(4 * (self.metrics.italic_base + i).0 + 1 + 1000) as usize] = 0;
                self
                    .metrics
                    .tfm[(4 * (self.metrics.italic_base + i).0 + 2 + 1000) as usize] = 0;
                self
                    .metrics
                    .tfm[(4 * (self.metrics.italic_base + i).0 + 3 + 1000) as usize] = 0;
                self.characters.perfect = false;
                if self.characters.chars_on_line > 0 {
                    self.files.output.write_char(b' ');
                    self.files.output.write_ln();
                }
                self.characters.chars_on_line = 0;
                self.files.output.write_text(b"Bad TFM file: ");
                self.files.output.write_text(b"Italic correction");
                self.files.output.write_char(b' ');
                self.files.output.write_int(i.0, 1);
                self.files.output.write_text(b" is too big;");
                self.files.output.write_ln();
                self.files.output.write_text(b"I have set it to zero.");
                self.files.output.write_ln();
            }
        }
        if self.files.nk > 0 {
            for i6 in 0..=self.files.nk - 1 {
                i = Index(i6);
                if self.metrics.tfm[(4 * (self.metrics.kern_base + i).0 + 1000) as usize]
                    as i32 > 0
                    && (self
                        .metrics
                        .tfm[(4 * (self.metrics.kern_base + i).0 + 1000) as usize]
                        as i32) < 255
                {
                    self
                        .metrics
                        .tfm[(4 * (self.metrics.kern_base + i).0 + 1000) as usize] = 0;
                    self
                        .metrics
                        .tfm[(4 * (self.metrics.kern_base + i).0 + 1 + 1000) as usize] = 0;
                    self
                        .metrics
                        .tfm[(4 * (self.metrics.kern_base + i).0 + 2 + 1000) as usize] = 0;
                    self
                        .metrics
                        .tfm[(4 * (self.metrics.kern_base + i).0 + 3 + 1000) as usize] = 0;
                    self.characters.perfect = false;
                    if self.characters.chars_on_line > 0 {
                        self.files.output.write_char(b' ');
                        self.files.output.write_ln();
                    }
                    self.characters.chars_on_line = 0;
                    self.files.output.write_text(b"Bad TFM file: ");
                    self.files.output.write_text(b"Kern");
                    self.files.output.write_char(b' ');
                    self.files.output.write_int(i.0, 1);
                    self.files.output.write_text(b" is too big;");
                    self.files.output.write_ln();
                    self.files.output.write_text(b"I have set it to zero.");
                    self.files.output.write_ln();
                }
            }
        }
    }

    /// And then there’s a routine for individual characters.
    ///
    /// §98
    pub fn do_characters(&mut self) {
        let mut c: i32 = 0;
        let mut k: Index = Index(0);
        let mut ai: i32 = 0;
        self.characters.sort_ptr = 0;
        for i0 in self.files.bc..=self.files.ec {
            c = i0;
            if self.metrics.width_index(c) > 0 {
                if self.characters.chars_on_line == 8 {
                    self.files.output.write_char(b' ');
                    self.files.output.write_ln();
                    self.characters.chars_on_line = 1;
                } else {
                    if self.characters.chars_on_line > 0 {
                        self.files.output.write_char(b' ');
                    }
                    self.characters.chars_on_line += 1;
                };
                self.writer.print_octal(c, &mut self.files);
                self.writer.left(&mut self.files);
                self.files.pl_file.write_text(b"CHARACTER");
                self.writer.out_char(c, &mut self.files, &mut self.metrics);
                self.writer.out_ln(&mut self.files);
                self.writer.left(&mut self.files);
                self.files.pl_file.write_text(b"CHARWD");
                if self.metrics.width_index(c) >= self.files.nw {
                    self.characters.perfect = false;
                    self.files.output.write_char(b' ');
                    self.files.output.write_ln();
                    self.files.output.write_text(b"Width");
                    self.files.output.write_text(b" index for character ");
                    self.writer.print_octal(c, &mut self.files);
                    self.files.output.write_text(b" is too large;");
                    self.files.output.write_ln();
                    self.files.output.write_text(b"so I reset it to zero.");
                    self.files.output.write_ln();
                } else {
                    self.writer
                        .out_fix(
                            Index(
                                4 * (self.metrics.width_base + self.metrics.width_index(c)),
                            ),
                            &mut self.files,
                            &mut self.metrics,
                        );
                };
                self.writer.right(&mut self.files);
                if self.metrics.height_index(c) > 0 {
                    if self.metrics.height_index(c) >= self.files.nh {
                        self.characters.perfect = false;
                        self.files.output.write_char(b' ');
                        self.files.output.write_ln();
                        self.files.output.write_text(b"Height");
                        self.files.output.write_text(b" index for character ");
                        self.writer.print_octal(c, &mut self.files);
                        self.files.output.write_text(b" is too large;");
                        self.files.output.write_ln();
                        self.files.output.write_text(b"so I reset it to zero.");
                        self.files.output.write_ln();
                    } else {
                        self.writer.left(&mut self.files);
                        self.files.pl_file.write_text(b"CHARHT");
                        self.writer
                            .out_fix(
                                Index(
                                    4
                                        * (self.metrics.height_base + self.metrics.height_index(c)),
                                ),
                                &mut self.files,
                                &mut self.metrics,
                            );
                        self.writer.right(&mut self.files);
                    };
                }
                if self.metrics.depth_index(c) > 0 {
                    if self.metrics.depth_index(c) >= self.files.nd {
                        self.characters.perfect = false;
                        self.files.output.write_char(b' ');
                        self.files.output.write_ln();
                        self.files.output.write_text(b"Depth");
                        self.files.output.write_text(b" index for character ");
                        self.writer.print_octal(c, &mut self.files);
                        self.files.output.write_text(b" is too large;");
                        self.files.output.write_ln();
                        self.files.output.write_text(b"so I reset it to zero.");
                        self.files.output.write_ln();
                    } else {
                        self.writer.left(&mut self.files);
                        self.files.pl_file.write_text(b"CHARDP");
                        self.writer
                            .out_fix(
                                Index(
                                    4 * (self.metrics.depth_base + self.metrics.depth_index(c)),
                                ),
                                &mut self.files,
                                &mut self.metrics,
                            );
                        self.writer.right(&mut self.files);
                    };
                }
                if self.metrics.italic_index(c) > 0 {
                    if self.metrics.italic_index(c) >= self.files.ni {
                        self.characters.perfect = false;
                        self.files.output.write_char(b' ');
                        self.files.output.write_ln();
                        self.files.output.write_text(b"Italic correction");
                        self.files.output.write_text(b" index for character ");
                        self.writer.print_octal(c, &mut self.files);
                        self.files.output.write_text(b" is too large;");
                        self.files.output.write_ln();
                        self.files.output.write_text(b"so I reset it to zero.");
                        self.files.output.write_ln();
                    } else {
                        self.writer.left(&mut self.files);
                        self.files.pl_file.write_text(b"CHARIC");
                        self.writer
                            .out_fix(
                                Index(
                                    4
                                        * (self.metrics.italic_base + self.metrics.italic_index(c)),
                                ),
                                &mut self.files,
                                &mut self.metrics,
                            );
                        self.writer.right(&mut self.files);
                    };
                }
                match self.metrics.tag(c) {
                    NO_TAG => {}
                    LIG_TAG => {
                        self.writer.left(&mut self.files);
                        self.files.pl_file.write_text(b"COMMENT");
                        self.writer.out_ln(&mut self.files);
                        self.characters.i = self.metrics.remainder(c);
                        self.characters.r = 4
                            * (self.metrics.lig_kern_base + self.characters.i);
                        if self.metrics.tfm[(self.characters.r + 1000) as usize] as i32
                            > STOP_FLAG
                        {
                            self.characters.i = 256
                                * self.metrics.tfm[(self.characters.r + 2 + 1000) as usize]
                                    as i32
                                + self.metrics.tfm[(self.characters.r + 3 + 1000) as usize]
                                    as i32;
                        }
                        loop {
                            k = Index(
                                4 * (self.metrics.lig_kern_base + self.characters.i),
                            );
                            if self.metrics.tfm[(k.0 + 1000) as usize] as i32 > STOP_FLAG
                            {
                                if 256
                                    * self.metrics.tfm[((k + 2).0 + 1000) as usize] as i32
                                    + self.metrics.tfm[((k + 3).0 + 1000) as usize] as i32
                                    >= self.files.nl
                                {
                                    self.characters.perfect = false;
                                    if self.characters.chars_on_line > 0 {
                                        self.files.output.write_char(b' ');
                                        self.files.output.write_ln();
                                    }
                                    self.characters.chars_on_line = 0;
                                    self.files.output.write_text(b"Bad TFM file: ");
                                    self.files
                                        .output
                                        .write_text(
                                            b"Ligature unconditional stop command address is too big.",
                                        );
                                    self.files.output.write_ln();
                                }
                            } else if self.metrics.tfm[((k + 2).0 + 1000) as usize]
                                as i32 >= KERN_FLAG
                            {
                                if self
                                    .metrics
                                    .nonexistent(
                                        self.metrics.tfm[((k + 1).0 + 1000) as usize] as i32,
                                        &self.files,
                                    )
                                {
                                    if self.metrics.tfm[((k + 1).0 + 1000) as usize] as i32
                                        != self.characters.boundary_char
                                    {
                                        self.characters.perfect = false;
                                        if self.characters.chars_on_line > 0 {
                                            self.files.output.write_char(b' ');
                                            self.files.output.write_ln();
                                        }
                                        self.characters.chars_on_line = 0;
                                        self.files.output.write_text(b"Bad TFM file: ");
                                        self.files.output.write_text(b"Kern step for");
                                        self.files.output.write_text(b" nonexistent character ");
                                        self.writer
                                            .print_octal(
                                                self.metrics.tfm[((k + 1).0 + 1000) as usize] as i32,
                                                &mut self.files,
                                            );
                                        self.files.output.write_char(b'.');
                                        self.files.output.write_ln();
                                        self.metrics.tfm[((k + 1).0 + 1000) as usize] = self
                                            .files
                                            .bc as u8;
                                    }
                                }
                                self.writer.left(&mut self.files);
                                self.files.pl_file.write_text(b"KRN");
                                self.writer
                                    .out_char(
                                        self.metrics.tfm[((k + 1).0 + 1000) as usize] as i32,
                                        &mut self.files,
                                        &mut self.metrics,
                                    );
                                self.characters.r = 256
                                    * (self.metrics.tfm[((k + 2).0 + 1000) as usize] as i32
                                        - KERN_FLAG)
                                    + self.metrics.tfm[((k + 3).0 + 1000) as usize] as i32;
                                if self.characters.r >= self.files.nk {
                                    self.characters.perfect = false;
                                    if self.characters.chars_on_line > 0 {
                                        self.files.output.write_char(b' ');
                                        self.files.output.write_ln();
                                    }
                                    self.characters.chars_on_line = 0;
                                    self.files.output.write_text(b"Bad TFM file: ");
                                    self.files.output.write_text(b"Kern index too large.");
                                    self.files.output.write_ln();
                                    self.files.pl_file.write_text(b" R 0.0");
                                } else {
                                    self.writer
                                        .out_fix(
                                            Index(4 * (self.metrics.kern_base + self.characters.r)),
                                            &mut self.files,
                                            &mut self.metrics,
                                        );
                                };
                                self.writer.right(&mut self.files);
                            } else {
                                if self
                                    .metrics
                                    .nonexistent(
                                        self.metrics.tfm[((k + 1).0 + 1000) as usize] as i32,
                                        &self.files,
                                    )
                                {
                                    if self.metrics.tfm[((k + 1).0 + 1000) as usize] as i32
                                        != self.characters.boundary_char
                                    {
                                        self.characters.perfect = false;
                                        if self.characters.chars_on_line > 0 {
                                            self.files.output.write_char(b' ');
                                            self.files.output.write_ln();
                                        }
                                        self.characters.chars_on_line = 0;
                                        self.files.output.write_text(b"Bad TFM file: ");
                                        self.files.output.write_text(b"Ligature step for");
                                        self.files.output.write_text(b" nonexistent character ");
                                        self.writer
                                            .print_octal(
                                                self.metrics.tfm[((k + 1).0 + 1000) as usize] as i32,
                                                &mut self.files,
                                            );
                                        self.files.output.write_char(b'.');
                                        self.files.output.write_ln();
                                        self.metrics.tfm[((k + 1).0 + 1000) as usize] = self
                                            .files
                                            .bc as u8;
                                    }
                                }
                                if self
                                    .metrics
                                    .nonexistent(
                                        self.metrics.tfm[((k + 3).0 + 1000) as usize] as i32,
                                        &self.files,
                                    )
                                {
                                    self.characters.perfect = false;
                                    if self.characters.chars_on_line > 0 {
                                        self.files.output.write_char(b' ');
                                        self.files.output.write_ln();
                                    }
                                    self.characters.chars_on_line = 0;
                                    self.files.output.write_text(b"Bad TFM file: ");
                                    self.files.output.write_text(b"Ligature step produces the");
                                    self.files.output.write_text(b" nonexistent character ");
                                    self.writer
                                        .print_octal(
                                            self.metrics.tfm[((k + 3).0 + 1000) as usize] as i32,
                                            &mut self.files,
                                        );
                                    self.files.output.write_char(b'.');
                                    self.files.output.write_ln();
                                    self.metrics.tfm[((k + 3).0 + 1000) as usize] = self
                                        .files
                                        .bc as u8;
                                }
                                self.writer.left(&mut self.files);
                                self.characters.r = self
                                    .metrics
                                    .tfm[((k + 2).0 + 1000) as usize] as i32;
                                if self.characters.r == 4
                                    || self.characters.r > 7 && self.characters.r != 11
                                {
                                    self.files
                                        .output
                                        .write_text(
                                            b"Ligature step with nonstandard code changed to LIG",
                                        );
                                    self.files.output.write_ln();
                                    self.characters.r = 0;
                                    self.metrics.tfm[((k + 2).0 + 1000) as usize] = 0;
                                }
                                if self.characters.r % 4 > 1 {
                                    self.files.pl_file.write_char(b'/');
                                }
                                self.files.pl_file.write_text(b"LIG");
                                if odd(self.characters.r) {
                                    self.files.pl_file.write_char(b'/');
                                }
                                while self.characters.r > 3 {
                                    self.files.pl_file.write_char(b'>');
                                    self.characters.r -= 4;
                                }
                                self.writer
                                    .out_char(
                                        self.metrics.tfm[((k + 1).0 + 1000) as usize] as i32,
                                        &mut self.files,
                                        &mut self.metrics,
                                    );
                                self.writer
                                    .out_char(
                                        self.metrics.tfm[((k + 3).0 + 1000) as usize] as i32,
                                        &mut self.files,
                                        &mut self.metrics,
                                    );
                                self.writer.right(&mut self.files);
                            };
                            if self.metrics.tfm[(k.0 + 1000) as usize] as i32 > 0 {
                                if self.writer.level == 1 {
                                    if self.metrics.tfm[(k.0 + 1000) as usize] as i32
                                        >= STOP_FLAG
                                    {
                                        self.files.pl_file.write_text(b"(STOP)");
                                    } else {
                                        self.characters.count = 0;
                                        for i1 in self.characters.i
                                            + 1..=self.characters.i
                                            + self.metrics.tfm[(k.0 + 1000) as usize] as i32
                                        {
                                            ai = i1;
                                            if self.characters.activity[ai as usize] as i32
                                                == ACCESSIBLE
                                            {
                                                self.characters.count += 1;
                                            }
                                        }
                                        self.files.pl_file.write_text(b"(SKIP D ");
                                        self.files.pl_file.write_int(self.characters.count, 1);
                                        self.files.pl_file.write_char(b')');
                                    };
                                    self.writer.out_ln(&mut self.files);
                                }
                            }
                            if self.metrics.tfm[(k.0 + 1000) as usize] as i32
                                >= STOP_FLAG
                            {
                                self.characters.i = self.files.nl;
                            } else {
                                self.characters.i = self.characters.i + 1
                                    + self.metrics.tfm[(k.0 + 1000) as usize] as i32;
                            };
                            if self.characters.i >= self.files.nl {
                                break;
                            }
                        };
                        self.writer.right(&mut self.files);
                    }
                    LIST_TAG => {
                        self.characters.r = self.metrics.remainder(c);
                        if self.metrics.nonexistent(self.characters.r, &self.files) {
                            self.characters.perfect = false;
                            if self.characters.chars_on_line > 0 {
                                self.files.output.write_char(b' ');
                                self.files.output.write_ln();
                            }
                            self.characters.chars_on_line = 0;
                            self.files.output.write_text(b"Bad TFM file: ");
                            self.files.output.write_text(b"Character list link to");
                            self.files.output.write_text(b" nonexistent character ");
                            self.writer.print_octal(self.characters.r, &mut self.files);
                            self.files.output.write_char(b'.');
                            self.files.output.write_ln();
                            self
                                .metrics
                                .tfm[(4 * (self.metrics.char_base + c) + 2 + 1000)
                                as usize] = (4 * self.metrics.italic_index(c)) as u8;
                        } else {
                            while self.characters.r < c
                                && self.metrics.tag(self.characters.r) == LIST_TAG
                            {
                                self.characters.r = self
                                    .metrics
                                    .remainder(self.characters.r);
                            }
                            if self.characters.r == c {
                                self.characters.perfect = false;
                                if self.characters.chars_on_line > 0 {
                                    self.files.output.write_char(b' ');
                                    self.files.output.write_ln();
                                }
                                self.characters.chars_on_line = 0;
                                self.files.output.write_text(b"Bad TFM file: ");
                                self.files.output.write_text(b"Cycle in a character list!");
                                self.files.output.write_ln();
                                self.files.output.write_text(b"Character ");
                                self.writer.print_octal(c, &mut self.files);
                                self.files.output.write_text(b" now ends the list.");
                                self.files.output.write_ln();
                                self
                                    .metrics
                                    .tfm[(4 * (self.metrics.char_base + c) + 2 + 1000)
                                    as usize] = (4 * self.metrics.italic_index(c)) as u8;
                            } else {
                                self.writer.left(&mut self.files);
                                self.files.pl_file.write_text(b"NEXTLARGER");
                                self.writer
                                    .out_char(
                                        self.metrics.remainder(c),
                                        &mut self.files,
                                        &mut self.metrics,
                                    );
                                self.writer.right(&mut self.files);
                            };
                        };
                    }
                    EXT_TAG => {
                        if self.metrics.remainder(c) >= self.files.ne {
                            self.characters.perfect = false;
                            self.files.output.write_char(b' ');
                            self.files.output.write_ln();
                            self.files.output.write_text(b"Extensible");
                            self.files.output.write_text(b" index for character ");
                            self.writer.print_octal(c, &mut self.files);
                            self.files.output.write_text(b" is too large;");
                            self.files.output.write_ln();
                            self.files.output.write_text(b"so I reset it to zero.");
                            self.files.output.write_ln();
                            self
                                .metrics
                                .tfm[(4 * (self.metrics.char_base + c) + 2 + 1000)
                                as usize] = (4 * self.metrics.italic_index(c)) as u8;
                        } else {
                            self.writer.left(&mut self.files);
                            self.files.pl_file.write_text(b"VARCHAR");
                            self.writer.out_ln(&mut self.files);
                            for i2 in 0..=3 {
                                k = Index(i2);
                                if k == 3
                                    || self
                                        .metrics
                                        .tfm[((4
                                        * (self.metrics.exten_base + self.metrics.remainder(c)) + k)
                                        .0 + 1000) as usize] as i32 > 0
                                {
                                    self.writer.left(&mut self.files);
                                    match k {
                                        Index(0) => {
                                            self.files.pl_file.write_text(b"TOP");
                                        }
                                        Index(1) => {
                                            self.files.pl_file.write_text(b"MID");
                                        }
                                        Index(2) => {
                                            self.files.pl_file.write_text(b"BOT");
                                        }
                                        Index(3) => {
                                            self.files.pl_file.write_text(b"REP");
                                        }
                                        _ => {}
                                    };
                                    if self
                                        .metrics
                                        .nonexistent(
                                            self
                                                .metrics
                                                .tfm[((4
                                                * (self.metrics.exten_base + self.metrics.remainder(c)) + k)
                                                .0 + 1000) as usize] as i32,
                                            &self.files,
                                        )
                                    {
                                        self.writer.out_char(c, &mut self.files, &mut self.metrics);
                                    } else {
                                        self.writer
                                            .out_char(
                                                self
                                                    .metrics
                                                    .tfm[((4
                                                    * (self.metrics.exten_base + self.metrics.remainder(c)) + k)
                                                    .0 + 1000) as usize] as i32,
                                                &mut self.files,
                                                &mut self.metrics,
                                            );
                                    };
                                    self.writer.right(&mut self.files);
                                }
                            }
                            self.writer.right(&mut self.files);
                        };
                    }
                    _ => {}
                };
                self.writer.right(&mut self.files);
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
                    self.writer.initialize(&mut self.characters, &mut self.files);
                    if !self.files.organize(&mut self.metrics) {
                        state = 1;
                        continue 'machine0;
                    }
                    self.do_simple_things();
                    if self.files.nl > 0 {
                        for i1 in 0..=self.files.nl - 1 {
                            self.characters.ai = i1;
                            self.characters.activity[self.characters.ai as usize] = UNREACHABLE
                                as u8;
                        }
                        if self
                            .metrics
                            .tfm[(4 * self.metrics.lig_kern_base + 1000) as usize] as i32
                            == 255
                        {
                            self.writer.left(&mut self.files);
                            self.files.pl_file.write_text(b"BOUNDARYCHAR");
                            self.characters.boundary_char = self
                                .metrics
                                .tfm[(4 * self.metrics.lig_kern_base + 1 + 1000) as usize]
                                as i32;
                            self.writer
                                .out_char(
                                    self.characters.boundary_char,
                                    &mut self.files,
                                    &mut self.metrics,
                                );
                            self.writer.right(&mut self.files);
                            self.characters.activity[0] = PASS_THROUGH as u8;
                        }
                        if self
                            .metrics
                            .tfm[(4 * (self.metrics.lig_kern_base + (self.files.nl - 1))
                            + 1000) as usize] as i32 == 255
                        {
                            self.characters.r = 256
                                * self
                                    .metrics
                                    .tfm[(4 * (self.metrics.lig_kern_base + (self.files.nl - 1))
                                    + 2 + 1000) as usize] as i32
                                + self
                                    .metrics
                                    .tfm[(4 * (self.metrics.lig_kern_base + (self.files.nl - 1))
                                    + 3 + 1000) as usize] as i32;
                            if self.characters.r >= self.files.nl {
                                self.characters.perfect = false;
                                self.files.output.write_char(b' ');
                                self.files.output.write_ln();
                                self.files
                                    .output
                                    .write_text(
                                        b"Ligature/kern starting index for boundarychar is too large;",
                                    );
                                self.files.output.write_text(b"so I removed it.");
                                self.files.output.write_ln();
                            } else {
                                self.characters.label_ptr = 1;
                                self.characters.label_table[1].cc = 256;
                                self.characters.label_table[1].rr = self.characters.r;
                                self.characters.bchar_label = self.characters.r;
                                self.characters.activity[self.characters.r as usize] = ACCESSIBLE
                                    as u8;
                            };
                            self.characters.activity[(self.files.nl - 1) as usize] = PASS_THROUGH
                                as u8;
                        }
                    }
                    for i2 in self.files.bc..=self.files.ec {
                        self.characters.c = i2;
                        if self.metrics.tag(self.characters.c) == LIG_TAG {
                            self.characters.r = self
                                .metrics
                                .remainder(self.characters.c);
                            if self.characters.r < self.files.nl {
                                if self
                                    .metrics
                                    .tfm[(4 * (self.metrics.lig_kern_base + self.characters.r)
                                    + 1000) as usize] as i32 > STOP_FLAG
                                {
                                    self.characters.r = 256
                                        * self
                                            .metrics
                                            .tfm[(4 * (self.metrics.lig_kern_base + self.characters.r)
                                            + 2 + 1000) as usize] as i32
                                        + self
                                            .metrics
                                            .tfm[(4 * (self.metrics.lig_kern_base + self.characters.r)
                                            + 3 + 1000) as usize] as i32;
                                    if self.characters.r < self.files.nl {
                                        if self
                                            .characters
                                            .activity[self.metrics.remainder(self.characters.c)
                                            as usize] as i32 == UNREACHABLE
                                        {
                                            self
                                                .characters
                                                .activity[self.metrics.remainder(self.characters.c)
                                                as usize] = PASS_THROUGH as u8;
                                        }
                                    }
                                }
                            }
                            if self.characters.r >= self.files.nl {
                                self.characters.perfect = false;
                                self.files.output.write_char(b' ');
                                self.files.output.write_ln();
                                self.files
                                    .output
                                    .write_text(b"Ligature/kern starting index for character ");
                                self.writer.print_octal(self.characters.c, &mut self.files);
                                self.files.output.write_text(b" is too large;");
                                self.files.output.write_ln();
                                self.files.output.write_text(b"so I removed it.");
                                self.files.output.write_ln();
                                self
                                    .metrics
                                    .tfm[(4 * (self.metrics.char_base + self.characters.c) + 2
                                    + 1000) as usize] = (4
                                    * self.metrics.italic_index(self.characters.c)) as u8;
                            } else {
                                self.characters.sort_ptr = self.characters.label_ptr;
                                while self
                                    .characters
                                    .label_table[self.characters.sort_ptr as usize]
                                    .rr > self.characters.r
                                {
                                    self
                                        .characters
                                        .label_table[(self.characters.sort_ptr + 1) as usize] = self
                                        .characters
                                        .label_table[self.characters.sort_ptr as usize];
                                    self.characters.sort_ptr -= 1;
                                }
                                self
                                    .characters
                                    .label_table[(self.characters.sort_ptr + 1) as usize]
                                    .cc = self.characters.c;
                                self
                                    .characters
                                    .label_table[(self.characters.sort_ptr + 1) as usize]
                                    .rr = self.characters.r;
                                self.characters.label_ptr += 1;
                                self.characters.activity[self.characters.r as usize] = ACCESSIBLE
                                    as u8;
                            };
                        }
                    }
                    self
                        .characters
                        .label_table[(self.characters.label_ptr + 1) as usize]
                        .rr = LIG_SIZE;
                    if self.files.nl > 0 {
                        self.writer.left(&mut self.files);
                        self.files.pl_file.write_text(b"LIGTABLE");
                        self.writer.out_ln(&mut self.files);
                        for i3 in 0..=self.files.nl - 1 {
                            self.characters.ai = i3;
                            if self.characters.activity[self.characters.ai as usize]
                                as i32 == ACCESSIBLE
                            {
                                self.characters.r = self
                                    .metrics
                                    .tfm[(4 * (self.metrics.lig_kern_base + self.characters.ai)
                                    + 1000) as usize] as i32;
                                if self.characters.r < STOP_FLAG {
                                    self.characters.r = self.characters.r + self.characters.ai
                                        + 1;
                                    if self.characters.r >= self.files.nl {
                                        self.characters.perfect = false;
                                        if self.characters.chars_on_line > 0 {
                                            self.files.output.write_char(b' ');
                                            self.files.output.write_ln();
                                        }
                                        self.characters.chars_on_line = 0;
                                        self.files.output.write_text(b"Bad TFM file: ");
                                        self.files.output.write_text(b"Ligature/kern step ");
                                        self.files.output.write_int(self.characters.ai, 1);
                                        self.files.output.write_text(b" skips too far;");
                                        self.files.output.write_ln();
                                        self.files.output.write_text(b"I made it stop.");
                                        self.files.output.write_ln();
                                        self
                                            .metrics
                                            .tfm[(4 * (self.metrics.lig_kern_base + self.characters.ai)
                                            + 1000) as usize] = STOP_FLAG as u8;
                                    } else {
                                        self.characters.activity[self.characters.r as usize] = ACCESSIBLE
                                            as u8;
                                    };
                                }
                            }
                        }
                        self.characters.sort_ptr = 1;
                        for i4 in 0..=self.files.nl - 1 {
                            self.characters.acti = i4;
                            if self.characters.activity[self.characters.acti as usize]
                                as i32 != PASS_THROUGH
                            {
                                self.characters.i = self.characters.acti;
                                if self.characters.activity[self.characters.i as usize]
                                    as i32 == UNREACHABLE
                                {
                                    if self.writer.level == 1 {
                                        self.writer.left(&mut self.files);
                                        self.files
                                            .pl_file
                                            .write_text(
                                                b"COMMENT THIS PART OF THE PROGRAM IS NEVER USED!",
                                            );
                                        self.writer.out_ln(&mut self.files);
                                    }
                                } else if self.writer.level == 2 {
                                    self.writer.right(&mut self.files);
                                }
                                while self.characters.i
                                    == self
                                        .characters
                                        .label_table[self.characters.sort_ptr as usize]
                                        .rr
                                {
                                    self.writer.left(&mut self.files);
                                    self.files.pl_file.write_text(b"LABEL");
                                    if self
                                        .characters
                                        .label_table[self.characters.sort_ptr as usize]
                                        .cc == 256
                                    {
                                        self.files.pl_file.write_text(b" BOUNDARYCHAR");
                                    } else {
                                        self.writer
                                            .out_char(
                                                self
                                                    .characters
                                                    .label_table[self.characters.sort_ptr as usize]
                                                    .cc,
                                                &mut self.files,
                                                &mut self.metrics,
                                            );
                                    };
                                    self.writer.right(&mut self.files);
                                    self.characters.sort_ptr += 1;
                                }
                                self.characters.k = Index(
                                    4 * (self.metrics.lig_kern_base + self.characters.i),
                                );
                                if self.metrics.tfm[(self.characters.k.0 + 1000) as usize]
                                    as i32 > STOP_FLAG
                                {
                                    if 256
                                        * self
                                            .metrics
                                            .tfm[((self.characters.k + 2).0 + 1000) as usize] as i32
                                        + self
                                            .metrics
                                            .tfm[((self.characters.k + 3).0 + 1000) as usize] as i32
                                        >= self.files.nl
                                    {
                                        self.characters.perfect = false;
                                        if self.characters.chars_on_line > 0 {
                                            self.files.output.write_char(b' ');
                                            self.files.output.write_ln();
                                        }
                                        self.characters.chars_on_line = 0;
                                        self.files.output.write_text(b"Bad TFM file: ");
                                        self.files
                                            .output
                                            .write_text(
                                                b"Ligature unconditional stop command address is too big.",
                                            );
                                        self.files.output.write_ln();
                                    }
                                } else if self
                                    .metrics
                                    .tfm[((self.characters.k + 2).0 + 1000) as usize] as i32
                                    >= KERN_FLAG
                                {
                                    if self
                                        .metrics
                                        .nonexistent(
                                            self
                                                .metrics
                                                .tfm[((self.characters.k + 1).0 + 1000) as usize] as i32,
                                            &self.files,
                                        )
                                    {
                                        if self
                                            .metrics
                                            .tfm[((self.characters.k + 1).0 + 1000) as usize] as i32
                                            != self.characters.boundary_char
                                        {
                                            self.characters.perfect = false;
                                            if self.characters.chars_on_line > 0 {
                                                self.files.output.write_char(b' ');
                                                self.files.output.write_ln();
                                            }
                                            self.characters.chars_on_line = 0;
                                            self.files.output.write_text(b"Bad TFM file: ");
                                            self.files.output.write_text(b"Kern step for");
                                            self.files.output.write_text(b" nonexistent character ");
                                            self.writer
                                                .print_octal(
                                                    self
                                                        .metrics
                                                        .tfm[((self.characters.k + 1).0 + 1000) as usize] as i32,
                                                    &mut self.files,
                                                );
                                            self.files.output.write_char(b'.');
                                            self.files.output.write_ln();
                                            self
                                                .metrics
                                                .tfm[((self.characters.k + 1).0 + 1000) as usize] = self
                                                .files
                                                .bc as u8;
                                        }
                                    }
                                    self.writer.left(&mut self.files);
                                    self.files.pl_file.write_text(b"KRN");
                                    self.writer
                                        .out_char(
                                            self
                                                .metrics
                                                .tfm[((self.characters.k + 1).0 + 1000) as usize] as i32,
                                            &mut self.files,
                                            &mut self.metrics,
                                        );
                                    self.characters.r = 256
                                        * (self
                                            .metrics
                                            .tfm[((self.characters.k + 2).0 + 1000) as usize] as i32
                                            - KERN_FLAG)
                                        + self
                                            .metrics
                                            .tfm[((self.characters.k + 3).0 + 1000) as usize] as i32;
                                    if self.characters.r >= self.files.nk {
                                        self.characters.perfect = false;
                                        if self.characters.chars_on_line > 0 {
                                            self.files.output.write_char(b' ');
                                            self.files.output.write_ln();
                                        }
                                        self.characters.chars_on_line = 0;
                                        self.files.output.write_text(b"Bad TFM file: ");
                                        self.files.output.write_text(b"Kern index too large.");
                                        self.files.output.write_ln();
                                        self.files.pl_file.write_text(b" R 0.0");
                                    } else {
                                        self.writer
                                            .out_fix(
                                                Index(4 * (self.metrics.kern_base + self.characters.r)),
                                                &mut self.files,
                                                &mut self.metrics,
                                            );
                                    };
                                    self.writer.right(&mut self.files);
                                } else {
                                    if self
                                        .metrics
                                        .nonexistent(
                                            self
                                                .metrics
                                                .tfm[((self.characters.k + 1).0 + 1000) as usize] as i32,
                                            &self.files,
                                        )
                                    {
                                        if self
                                            .metrics
                                            .tfm[((self.characters.k + 1).0 + 1000) as usize] as i32
                                            != self.characters.boundary_char
                                        {
                                            self.characters.perfect = false;
                                            if self.characters.chars_on_line > 0 {
                                                self.files.output.write_char(b' ');
                                                self.files.output.write_ln();
                                            }
                                            self.characters.chars_on_line = 0;
                                            self.files.output.write_text(b"Bad TFM file: ");
                                            self.files.output.write_text(b"Ligature step for");
                                            self.files.output.write_text(b" nonexistent character ");
                                            self.writer
                                                .print_octal(
                                                    self
                                                        .metrics
                                                        .tfm[((self.characters.k + 1).0 + 1000) as usize] as i32,
                                                    &mut self.files,
                                                );
                                            self.files.output.write_char(b'.');
                                            self.files.output.write_ln();
                                            self
                                                .metrics
                                                .tfm[((self.characters.k + 1).0 + 1000) as usize] = self
                                                .files
                                                .bc as u8;
                                        }
                                    }
                                    if self
                                        .metrics
                                        .nonexistent(
                                            self
                                                .metrics
                                                .tfm[((self.characters.k + 3).0 + 1000) as usize] as i32,
                                            &self.files,
                                        )
                                    {
                                        self.characters.perfect = false;
                                        if self.characters.chars_on_line > 0 {
                                            self.files.output.write_char(b' ');
                                            self.files.output.write_ln();
                                        }
                                        self.characters.chars_on_line = 0;
                                        self.files.output.write_text(b"Bad TFM file: ");
                                        self.files.output.write_text(b"Ligature step produces the");
                                        self.files.output.write_text(b" nonexistent character ");
                                        self.writer
                                            .print_octal(
                                                self
                                                    .metrics
                                                    .tfm[((self.characters.k + 3).0 + 1000) as usize] as i32,
                                                &mut self.files,
                                            );
                                        self.files.output.write_char(b'.');
                                        self.files.output.write_ln();
                                        self
                                            .metrics
                                            .tfm[((self.characters.k + 3).0 + 1000) as usize] = self
                                            .files
                                            .bc as u8;
                                    }
                                    self.writer.left(&mut self.files);
                                    self.characters.r = self
                                        .metrics
                                        .tfm[((self.characters.k + 2).0 + 1000) as usize] as i32;
                                    if self.characters.r == 4
                                        || self.characters.r > 7 && self.characters.r != 11
                                    {
                                        self.files
                                            .output
                                            .write_text(
                                                b"Ligature step with nonstandard code changed to LIG",
                                            );
                                        self.files.output.write_ln();
                                        self.characters.r = 0;
                                        self
                                            .metrics
                                            .tfm[((self.characters.k + 2).0 + 1000) as usize] = 0;
                                    }
                                    if self.characters.r % 4 > 1 {
                                        self.files.pl_file.write_char(b'/');
                                    }
                                    self.files.pl_file.write_text(b"LIG");
                                    if odd(self.characters.r) {
                                        self.files.pl_file.write_char(b'/');
                                    }
                                    while self.characters.r > 3 {
                                        self.files.pl_file.write_char(b'>');
                                        self.characters.r -= 4;
                                    }
                                    self.writer
                                        .out_char(
                                            self
                                                .metrics
                                                .tfm[((self.characters.k + 1).0 + 1000) as usize] as i32,
                                            &mut self.files,
                                            &mut self.metrics,
                                        );
                                    self.writer
                                        .out_char(
                                            self
                                                .metrics
                                                .tfm[((self.characters.k + 3).0 + 1000) as usize] as i32,
                                            &mut self.files,
                                            &mut self.metrics,
                                        );
                                    self.writer.right(&mut self.files);
                                };
                                if self.metrics.tfm[(self.characters.k.0 + 1000) as usize]
                                    as i32 > 0
                                {
                                    if self.writer.level == 1 {
                                        if self.metrics.tfm[(self.characters.k.0 + 1000) as usize]
                                            as i32 >= STOP_FLAG
                                        {
                                            self.files.pl_file.write_text(b"(STOP)");
                                        } else {
                                            self.characters.count = 0;
                                            for i5 in self.characters.i
                                                + 1..=self.characters.i
                                                + self.metrics.tfm[(self.characters.k.0 + 1000) as usize]
                                                    as i32
                                            {
                                                self.characters.ai = i5;
                                                if self.characters.activity[self.characters.ai as usize]
                                                    as i32 == ACCESSIBLE
                                                {
                                                    self.characters.count += 1;
                                                }
                                            }
                                            self.files.pl_file.write_text(b"(SKIP D ");
                                            self.files.pl_file.write_int(self.characters.count, 1);
                                            self.files.pl_file.write_char(b')');
                                        };
                                        self.writer.out_ln(&mut self.files);
                                    }
                                }
                            }
                        }
                        if self.writer.level == 2 {
                            self.writer.right(&mut self.files);
                        }
                        self.writer.right(&mut self.files);
                        self.loops.hash_ptr = 0;
                        self.loops.y_lig_cycle = 256;
                        for i6 in 0..=HASH_SIZE {
                            self.loops.hh = i6;
                            self.loops.hash[self.loops.hh as usize] = 0;
                        }
                        for i7 in self.files.bc..=self.files.ec {
                            self.characters.c = i7;
                            if self.metrics.tag(self.characters.c) == LIG_TAG {
                                self.characters.i = self
                                    .metrics
                                    .remainder(self.characters.c);
                                if self
                                    .metrics
                                    .tfm[(4 * (self.metrics.lig_kern_base + self.characters.i)
                                    + 1000) as usize] as i32 > STOP_FLAG
                                {
                                    self.characters.i = 256
                                        * self
                                            .metrics
                                            .tfm[(4 * (self.metrics.lig_kern_base + self.characters.i)
                                            + 2 + 1000) as usize] as i32
                                        + self
                                            .metrics
                                            .tfm[(4 * (self.metrics.lig_kern_base + self.characters.i)
                                            + 3 + 1000) as usize] as i32;
                                }
                                loop {
                                    self.loops
                                        .hash_input(&mut self.characters, &mut self.metrics);
                                    self.characters.k = Index(
                                        self
                                            .metrics
                                            .tfm[(4 * (self.metrics.lig_kern_base + self.characters.i)
                                            + 1000) as usize] as i32,
                                    );
                                    if self.characters.k >= STOP_FLAG {
                                        self.characters.i = self.files.nl;
                                    } else {
                                        self.characters.i = (self.characters.i + 1
                                            + self.characters.k)
                                            .0;
                                    };
                                    if self.characters.i >= self.files.nl {
                                        break;
                                    }
                                };
                            }
                        }
                        if self.characters.bchar_label < self.files.nl {
                            self.characters.c = 256;
                            self.characters.i = self.characters.bchar_label;
                            loop {
                                self.loops
                                    .hash_input(&mut self.characters, &mut self.metrics);
                                self.characters.k = Index(
                                    self
                                        .metrics
                                        .tfm[(4 * (self.metrics.lig_kern_base + self.characters.i)
                                        + 1000) as usize] as i32,
                                );
                                if self.characters.k >= STOP_FLAG {
                                    self.characters.i = self.files.nl;
                                } else {
                                    self.characters.i = (self.characters.i + 1
                                        + self.characters.k)
                                        .0;
                                };
                                if self.characters.i >= self.files.nl {
                                    break;
                                }
                            };
                        }
                        if self.loops.hash_ptr == HASH_SIZE {
                            self.files
                                .output
                                .write_text(
                                    b"Sorry, I haven't room for so many ligature/kern pairs!",
                                );
                            self.files.output.write_ln();
                            state = 1;
                            continue 'machine0;
                        }
                        for i8 in 1..=self.loops.hash_ptr {
                            self.loops.hh = i8;
                            self.characters.r = self
                                .loops
                                .hash_list[self.loops.hh as usize] as i32;
                            if self.loops.class[self.characters.r as usize] as i32
                                > SIMPLE
                            {
                                self.characters.r = self
                                    .loops
                                    .f(
                                        Index(self.characters.r),
                                        Index(
                                            (self.loops.hash[self.characters.r as usize] - 1) / 256,
                                        ),
                                        Index(
                                            (self.loops.hash[self.characters.r as usize] - 1) % 256,
                                        ),
                                    )
                                    .0;
                            }
                        }
                        if self.loops.y_lig_cycle < 256 {
                            self.files
                                .output
                                .write_text(b"Infinite ligature loop starting with ");
                            if self.loops.x_lig_cycle == 256 {
                                self.files.output.write_text(b"boundary");
                            } else {
                                self.writer
                                    .print_octal(self.loops.x_lig_cycle, &mut self.files);
                            };
                            self.files.output.write_text(b" and ");
                            self.writer
                                .print_octal(self.loops.y_lig_cycle, &mut self.files);
                            self.files.output.write_char(b'!');
                            self.files.output.write_ln();
                            self.files
                                .pl_file
                                .write_text(b"(INFINITE LIGATURE LOOP MUST BE BROKEN!)");
                            state = 1;
                            continue 'machine0;
                        }
                    }
                    if self.files.ne > 0 {
                        for i9 in 0..=self.files.ne - 1 {
                            self.characters.c = i9;
                            for i10 in 0..=3 {
                                self.characters.d = i10;
                                self.characters.k = Index(
                                    4 * (self.metrics.exten_base + self.characters.c)
                                        + self.characters.d,
                                );
                                if self.metrics.tfm[(self.characters.k.0 + 1000) as usize]
                                    as i32 > 0 || self.characters.d == 3
                                {
                                    if self
                                        .metrics
                                        .nonexistent(
                                            self.metrics.tfm[(self.characters.k.0 + 1000) as usize]
                                                as i32,
                                            &self.files,
                                        )
                                    {
                                        self.characters.perfect = false;
                                        if self.characters.chars_on_line > 0 {
                                            self.files.output.write_char(b' ');
                                            self.files.output.write_ln();
                                        }
                                        self.characters.chars_on_line = 0;
                                        self.files.output.write_text(b"Bad TFM file: ");
                                        self.files
                                            .output
                                            .write_text(b"Extensible recipe involves the");
                                        self.files.output.write_text(b" nonexistent character ");
                                        self.writer
                                            .print_octal(
                                                self.metrics.tfm[(self.characters.k.0 + 1000) as usize]
                                                    as i32,
                                                &mut self.files,
                                            );
                                        self.files.output.write_char(b'.');
                                        self.files.output.write_ln();
                                        if self.characters.d < 3 {
                                            self.metrics.tfm[(self.characters.k.0 + 1000) as usize] = 0;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    self.do_characters();
                    self.files.output.write_char(b'.');
                    self.files.output.write_ln();
                    if self.writer.level != 0 {
                        self.files.output.write_text(b"This program isn't working!");
                        self.files.output.write_ln();
                    }
                    if !self.characters.perfect {
                        self.files
                            .pl_file
                            .write_text(
                                b"(COMMENT THE TFM FILE WAS BAD, SO THE DATA HAS BEEN CHANGED!)",
                            );
                        self.files.pl_file.write_ln();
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
