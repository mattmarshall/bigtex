//! The font information.
//!
//! Methods of [`Dvitype`]:
//!
//! - [`print_font`](crate::Dvitype::print_font): `f` is an internal font number.
//! - [`in_tfm`](crate::Dvitype::in_tfm): Input `TFM` data or return `false`.
//!
//! # Reading the font information
//!
//! Part 5 of the book, §29 to §40.
//!
//! ## §29
//!
//! `DVI` file format does not include information about character widths, since
//! that would tend to make the files a lot longer. But a program that reads
//! a `DVI` file is supposed to know the widths of the characters that appear
//! in `set_char` commands. Therefore `DVItype` looks at the font metric
//! (`TFM`) files for the fonts that are involved.
//!
//! The character-width data appears also in other files (e.g., in `GF` files
//! that specify bit patterns for digitized characters);
//! thus, it is usually possible for `DVI` reading programs to get by with
//! accessing only one file per font. `DVItype` has a comparatively easy
//! task in this regard, since it needs only a few words of information from
//! each font; other `DVI`-to-printer programs may have to go to some pains to
//! deal with complications that arise when a large number of large font files
//! all need to be accessed simultaneously.
//!
//! ## §30
//!
//! For purposes of this program, we need to know only two things about a
//! given character `c` in a given font `f`: (1) Is `c` a legal character
//! in `f`? (2) If so, what is the width of `c`? We also need to know the
//! symbolic name of each font, so it can be printed out, and we need to know
//! the approximate size of inter-word spaces in each font.
//!
//! The answers to these questions appear implicitly in the following data
//! structures. The current number of known fonts is `nf`. Each known font has
//! an internal number `f`, where `0<=f<nf`; the external number of this font,
//! i.e., its font identification number in the `DVI` file, is
//! `font_num[f]`, and the external name of this font is the string that
//! occupies positions `font_name[f]` through `font_name[f+1]-1` of the array
//! [`names`]. The latter array consists of `ASCII_code` characters, and
//! `font_name[nf]` is its first unoccupied position.  A horizontal motion
//! in the range `-4*font_space[f]<h<font_space[f]`
//! will be treated as a ‘kern’ that is not
//! indicated in the printouts that `DVItype` produces between brackets. The
//! legal characters run from `font_bc[f]` to `font_ec[f]`, inclusive; more
//! precisely, a given character `c` is valid in font `f` if and only if
//! `font_bc[f]<=c<=font_ec[f]` and `char_width(f)(c)<>invalid_width`.
//! Finally, `char_width(f)(c)=width[width_base[f]+c]`, and [`width_ptr`] is the
//! first unused position of the [`width`] array.
//!
//! ## §33
//!
//! An auxiliary array [`in_width`] is used to hold the widths as they are
//! input. The global variables [`tfm_check_sum`] and [`tfm_design_size`] are
//! set to the check sum and design size that
//! appear in the current `TFM` file.
//!
//! ## §37
//!
//! The most important part of `in_TFM` is the width computation, which
//! involves multiplying the relative widths in the `TFM` file by the
//! scaling factor in the `DVI` file. This fixed-point multiplication
//! must be done with precisely the same accuracy by all `DVI`-reading programs,
//! in order to validate the assumptions made by `DVI`-writing programs
//! like TeX82.
//!
//! Let us therefore summarize what needs to be done. Each width in a `TFM`
//! file appears as a four-byte quantity called a `fix_word`.  A `fix_word`
//! whose respective bytes are `(a,b,c,d)` represents the number
//!
//! ~~~text
//! x=\left\{\vcenter{\halign{$#$,\hfil\qquad&if $#$\hfil\cr
//! b\cdot2^{-4}+c\cdot2^{-12}+d\cdot2^{-20}&a=0;\cr
//! -16+b\cdot2^{-4}+c\cdot2^{-12}+d\cdot2^{-20}&a=255.\cr}}\right.
//! ~~~
//!
//! (No other choices of `a` are allowed, since the magnitude of a `TFM`
//! dimension must be less than 16.)  We want to multiply this quantity by the
//! integer `z`, which is known to be less than `2^27`.
//! If `z<2^23`, the individual multiplications `b·z`, `c·z`,
//! `d·z` cannot overflow; otherwise we will divide `z` by 2, 4, 8, or
//! 16, to obtain a multiplier less than `2^23`, and we can compensate for
//! this later. If `z` has thereby been replaced by `z^′=z/2^e`, let
//! `β=2^(4-e)`; we shall compute
//!
//! ~~~text
//! ⌊(b+c·2^(-8)+d·2^(-16)) z^′/β⌋
//! ~~~
//!
//! if `a=0`,
//! or the same quantity minus `α=2^(4+e)z^′` if `a=255`.
//! This calculation must be
//! done exactly, for the reasons stated above; the following program does the
//! job in a system-independent way, assuming that arithmetic is exact on
//! numbers less than `2^31` in magnitude.
//!
//! ## §39
//!
//! A `DVI`-reading program usually works with font files instead of
//! `TFM` files, so `DVItype` is atypical in that respect. Font files
//! should, however, contain exactly the same character width data that is
//! found in the corresponding `TFM`s; check sums are used to help
//! ensure this. In addition, font files usually also contain the widths of
//! characters in pixels, since the device-independent character widths of
//! `TFM` files are generally not perfect multiples of pixels.
//!
//! The [`pixel_width`] array contains this information; when `width[k]` is the
//! device-independent width of some character in `DVI` units, `pixel_width[k]`
//! is the corresponding width of that character in an actual font.
//! The macro `char_pixel_width` is set up to be analogous to `char_width`.
//!
//! ## §40
//!
//! The following code computes pixel widths by simply rounding the `TFM`
//! widths to the nearest integer number of pixels, based on the conversion factor
//! [`conv`] that converts `DVI` units to pixels. However, such a simple
//! formula will not be valid for all fonts, and it will often give results that
//! are off by `±1` when a low-resolution font has been carefully
//! hand-fitted. For example, a font designer often wants to make the letter ‘m’
//! a pixel wider or narrower in order to make the font appear more consistent.
//! `DVI`-to-printer programs should therefore input the correct pixel width
//! information from font files whenever there is a chance that it may differ.
//! A warning message may also be desirable in the case that at least one character
//! is found whose pixel width differs from `conv*width` by more than a full pixel.
//!
//! [`conv`]: field@crate::fonts::Fonts::conv
//! [`in_width`]: field@crate::fonts::Fonts::in_width
//! [`names`]: field@crate::fonts::Fonts::names
//! [`pixel_width`]: field@crate::fonts::Fonts::pixel_width
//! [`tfm_check_sum`]: field@crate::fonts::Fonts::tfm_check_sum
//! [`tfm_design_size`]: field@crate::fonts::Fonts::tfm_design_size
//! [`width`]: field@crate::fonts::Fonts::width
//! [`width_ptr`]: field@crate::fonts::Fonts::width_ptr

use crate::Dvitype;
use crate::config::{MAX_FONTS, MAX_WIDTHS};
use pascal_rt::{boxed, round};

pub mod define;

/// The font information.
pub struct Fonts {
    /// External font numbers.
    ///
    /// §30
    pub font_num: Box<[i32]>,
    /// Starting positions of external font names.
    ///
    /// §30
    pub font_name: Box<[u16]>,
    /// Characters of names.
    ///
    /// §30
    pub names: Box<[u8]>,
    /// Check sums.
    ///
    /// §30
    pub font_check_sum: Box<[i32]>,
    /// Scale factors.
    ///
    /// §30
    pub font_scaled_size: Box<[i32]>,
    /// Design sizes.
    ///
    /// §30
    pub font_design_size: Box<[i32]>,
    /// Boundary between “small” and “large” spaces.
    ///
    /// §30
    pub font_space: Box<[i32]>,
    /// Beginning characters in fonts.
    ///
    /// §30
    pub font_bc: Box<[i32]>,
    /// Ending characters in fonts.
    ///
    /// §30
    pub font_ec: Box<[i32]>,
    /// Index into [`width`] table.
    ///
    /// §30
    ///
    /// [`width`]: field@crate::fonts::Fonts::width
    pub width_base: Box<[i32]>,
    /// Character widths, in `DVI` units.
    ///
    /// §30
    pub width: Box<[i32]>,
    /// The number of known fonts.
    ///
    /// §30
    pub nf: i32,
    /// The number of known character widths.
    ///
    /// §30
    pub width_ptr: i32,
    /// `TFM` width data in `DVI` units.
    ///
    /// §33
    pub in_width: Box<[i32]>,
    /// Check sum found in [`tfm_file`].
    ///
    /// §33
    ///
    /// [`tfm_file`]: field@crate::dvi::read::Files::tfm_file
    pub tfm_check_sum: i32,
    /// Design size found in [`tfm_file`], in `DVI` units.
    ///
    /// §33
    ///
    /// [`tfm_file`]: field@crate::dvi::read::Files::tfm_file
    pub tfm_design_size: i32,
    /// `DVI` units per absolute `TFM` unit.
    ///
    /// §33
    pub tfm_conv: f64,
    /// Actual character widths, in pixels.
    ///
    /// §39
    pub pixel_width: Box<[i32]>,
    /// Converts `DVI` units to pixels.
    ///
    /// §39
    pub conv: f64,
    /// Converts unmagnified `DVI` units to pixels.
    ///
    /// §39
    pub true_conv: f64,
    /// Stated conversion ratio.
    ///
    /// §39
    pub numerator: i32,
    /// Stated conversion ratio.
    ///
    /// §39
    pub denominator: i32,
    /// Magnification factor times 1000.
    ///
    /// §39
    pub mag: i32,
}

impl Default for Fonts {
    fn default() -> Self {
        Fonts {
            font_num: boxed(101),
            font_name: boxed(101),
            names: boxed(1000),
            font_check_sum: boxed(101),
            font_scaled_size: boxed(101),
            font_design_size: boxed(101),
            font_space: boxed(101),
            font_bc: boxed(101),
            font_ec: boxed(101),
            width_base: boxed(101),
            width: boxed(10001),
            nf: 0,
            width_ptr: 0,
            in_width: boxed(256),
            tfm_check_sum: 0,
            tfm_design_size: 0,
            tfm_conv: 0.0,
            pixel_width: boxed(10001),
            conv: 0.0,
            true_conv: 0.0,
            numerator: 0,
            denominator: 0,
            mag: 0,
        }
    }
}

/// # The font information
///
/// See [`fonts`](crate::fonts).
impl Dvitype {
    /// `f` is an internal font number.
    ///
    /// It is, of course, a simple matter to print the name of a given font.
    ///
    /// §32
    pub fn print_font(&mut self, mut f: i32) {
        let mut k: i32 = 0;
        if f == MAX_FONTS {
            self.text.output.write_text(b"UNDEFINED!");
        } else {
            for i0 in self.fonts.font_name[f as usize]
                as i32..=self.fonts.font_name[(f + 1) as usize] as i32 - 1
            {
                k = i0;
                self.text
                    .output
                    .write_char(
                        self
                            .chars
                            .xchr[self.fonts.names[(k - 1) as usize] as i32 as usize],
                    );
            }
        };
    }

    /// Input `TFM` data or return `false`.
    ///
    /// Here is a procedure that absorbs the necessary information from a
    /// `TFM` file, assuming that the file has just been successfully reset
    /// so that we are ready to read its first byte. (A complete description of
    /// `TFM` file format appears in the documentation of `TFtoPL` and will
    /// not be repeated here.) The procedure does not check the `TFM` file
    /// for validity, nor does it give explicit information about what is
    /// wrong with a `TFM` file that proves to be invalid; `DVI`-reading
    /// programs need not do this, since `TFM` files are almost always valid,
    /// and since the `TFtoPL` utility program has been specifically designed
    /// to diagnose `TFM` errors. The procedure simply returns `false` if it
    /// detects anything amiss in the `TFM` data.
    ///
    /// There is a parameter, `z`, which represents the scaling factor being
    /// used to compute the font dimensions; it must be in the range `0<z<2^27`.
    ///
    /// §34
    pub fn in_tfm(&mut self, mut z: i32) -> bool {
        let mut ret: bool = false;
        let mut k: i32 = 0;
        let mut lh: i32 = 0;
        let mut nw: i32 = 0;
        let mut wp: i32 = 0;
        let mut alpha: i32 = 0;
        let mut beta: i32 = 0;
        'l9998: {
            'l9997: {
                self.files.read_tfm_word();
                lh = self.files.b2 * 256 + self.files.b3;
                self.files.read_tfm_word();
                self.fonts.font_bc[self.fonts.nf as usize] = self.files.b0 * 256
                    + self.files.b1;
                self.fonts.font_ec[self.fonts.nf as usize] = self.files.b2 * 256
                    + self.files.b3;
                if self.fonts.font_ec[self.fonts.nf as usize]
                    < self.fonts.font_bc[self.fonts.nf as usize]
                {
                    self.fonts.font_bc[self.fonts.nf as usize] = self
                        .fonts
                        .font_ec[self.fonts.nf as usize] + 1;
                }
                if self.fonts.width_ptr + self.fonts.font_ec[self.fonts.nf as usize]
                    - self.fonts.font_bc[self.fonts.nf as usize] + 1 > MAX_WIDTHS
                {
                    self.text
                        .output
                        .write_text(b"---not loaded, DVItype needs larger width table");
                    self.text.output.write_ln();
                    break 'l9998;
                }
                wp = self.fonts.width_ptr + self.fonts.font_ec[self.fonts.nf as usize]
                    - self.fonts.font_bc[self.fonts.nf as usize] + 1;
                self.files.read_tfm_word();
                nw = self.files.b0 * 256 + self.files.b1;
                if nw == 0 || nw > 256 {
                    break 'l9997;
                }
                for i0 in 1..=3 + lh {
                    k = i0;
                    if self.files.tfm_file.eof() {
                        break 'l9997;
                    }
                    self.files.read_tfm_word();
                    if k == 4 {
                        if self.files.b0 < 128 {
                            self.fonts.tfm_check_sum = ((self.files.b0 * 256
                                + self.files.b1) * 256 + self.files.b2) * 256
                                + self.files.b3;
                        } else {
                            self.fonts.tfm_check_sum = (((self.files.b0 - 256) * 256
                                + self.files.b1) * 256 + self.files.b2) * 256
                                + self.files.b3;
                        };
                    } else if k == 5 {
                        if self.files.b0 < 128 {
                            self.fonts.tfm_design_size = round(
                                self.fonts.tfm_conv
                                    * (((self.files.b0 * 256 + self.files.b1) * 256
                                        + self.files.b2) * 256 + self.files.b3) as f64,
                            );
                        } else {
                            break 'l9997;
                        };
                    }
                }
                if wp > 0 {
                    for i1 in self.fonts.width_ptr..=wp - 1 {
                        k = i1;
                        self.files.read_tfm_word();
                        if self.files.b0 > nw {
                            break 'l9997;
                        }
                        self.fonts.width[k as usize] = self.files.b0;
                    }
                }
                alpha = 16;
                while z >= 8388608 {
                    z = z / 2;
                    alpha += alpha;
                }
                beta = 256 / alpha;
                alpha *= z;
                for i2 in 0..=nw - 1 {
                    k = i2;
                    self.files.read_tfm_word();
                    self.fonts.in_width[k as usize] = ((self.files.b3 * z / 256
                        + self.files.b2 * z) / 256 + self.files.b1 * z) / beta;
                    if self.files.b0 > 0 {
                        if self.files.b0 < 255 {
                            break 'l9997;
                        } else {
                            self.fonts.in_width[k as usize] = self
                                .fonts
                                .in_width[k as usize] - alpha;
                        };
                    }
                }
                if self.fonts.in_width[0] != 0 {
                    break 'l9997;
                }
                self.fonts.width_base[self.fonts.nf as usize] = self.fonts.width_ptr
                    - self.fonts.font_bc[self.fonts.nf as usize];
                if wp > 0 {
                    for i3 in self.fonts.width_ptr..=wp - 1 {
                        k = i3;
                        if self.fonts.width[k as usize] == 0 {
                            self.fonts.width[k as usize] = 2147483647;
                            self.fonts.pixel_width[k as usize] = 0;
                        } else {
                            self.fonts.width[k as usize] = self
                                .fonts
                                .in_width[self.fonts.width[k as usize] as usize];
                            self.fonts.pixel_width[k as usize] = round(
                                self.fonts.conv * self.fonts.width[k as usize] as f64,
                            );
                        };
                    }
                }
                self.fonts.width_ptr = wp;
                ret = true;
                return ret;
            };
            self.text.output.write_text(b"---not loaded, TFM file is bad");
            self.text.output.write_ln();
        };
        ret = false;
        ret
    }
}
