//! Part 6: Optional modes of output
//!
//! # §41
//!
//! `DVItype` will print different quantities of information based on some
//! options that the user must specify: The `out_mode` level is set to one of
//! five values (`errors_only`, `terse`, `mnemonics_only`,
//! `verbose`, `the_works`), giving
//! different degrees of output; and the listing can be confined to a
//! restricted subset of the pages by specifying the desired starting page and
//! the maximum number of pages. Furthermore there is an option to specify the
//! resolution of an assumed discrete output device, so that pixel-oriented
//! calculations will be shown; and there is an option to override the
//! magnification factor that is stated in the `DVI` file.
//!
//! The starting page is specified by giving a sequence of 1 to 10 numbers or
//! asterisks separated by dots. For example, the specification ‘`1.*.-5`’
//! can be used to refer to a page output by TeX when `\count0=1`
//! and `\count2=-5`. (Recall that `bop` commands in a `DVI` file
//! are followed by ten ‘count’ values.) An asterisk matches any number,
//! so the ‘`*`’ in ‘`1.*.-5`’ means that `\count1` is ignored when
//! specifying the first page. If several pages match the given specification,
//! `DVItype` will begin with the earliest such page in the file. The
//! default specification ‘`*`’ (which matches all pages) therefore denotes
//! the page at the beginning of the file.
//!
//! When `DVItype` begins, it engages the user in a brief dialog so that the
//! options will be specified. This part of `DVItype` requires nonstandard
//! Pascal constructions to handle the online interaction; so it may be
//! preferable in some cases to omit the dialog and simply to stick to the
//! default options (`out_mode=the_works`, starting page ‘`*`’,
//! `max_pages=1000000`, `resolution=300.0`, `new_mag=0`).  On other hand, the
//! system-dependent routines that are needed are not complicated, so it will
//! not be terribly difficult to introduce them.
//!
//! # §42
//!
//! The starting page specification is recorded in two global arrays called
//! `start_count` and `start_there`. For example, ‘`1.*.-5`’ is represented
//! by `start_there[0]=true`, `start_count[0]=1`, `start_there[1]=false`,
//! `start_there[2]=true`, `start_count[2]=-5`.
//! We also set `start_vals=2`, to indicate that count 2 was the last one
//! mentioned. The other values of `start_count` and `start_there` are not
//! important, in this example.
//!
//! # §45
//!
//! The `input_ln` routine waits for the user to type a line at his or her
//! terminal; then it puts ASCII-code equivalents for the characters on that line
//! into the `buffer` array. The `term_in` file is used for terminal input,
//! and `term_out` for terminal output.
//!
//! # §46
//!
//! Since the terminal is being used for both input and output, some systems
//! need a special routine to make sure that the user can see a prompt message
//! before waiting for input based on that message. (Otherwise the message
//! may just be sitting in a hidden buffer somewhere, and the user will have
//! no idea what the program is waiting for.) We shall invoke a system-dependent
//! subroutine `update_terminal` in order to avoid this problem.
//!
//! # §48
//!
//! The global variable `buf_ptr` is used while scanning each line of input;
//! it points to the first unread character in `buffer`.
//!
//! # §56
//!
//! After the dialog is over, we print the options so that the user
//! can see what `DVItype` thought was specified.
use super::*;
/// Value of `out_mode` when minimal printing occurs.
///
/// §41
pub const ERRORS_ONLY: i32 = 0;
/// Value of `out_mode` for medium-quantity output.
///
/// §41
pub const MNEMONICS_ONLY: i32 = 2;
/// Value of `out_mode` for abbreviated output.
///
/// §41
pub const TERSE: i32 = 1;
/// `verbose`, plus check of postamble if `random_reading`.
///
/// §41
pub const THE_WORKS: i32 = 4;
/// Value of `out_mode` for detailed tracing.
///
/// §41
pub const VERBOSE: i32 = 3;
impl Dvitype {
    /// Does `count` match the starting spec?
    ///
    /// Here is a simple subroutine that tests if the current page might be the
    /// starting page.
    ///
    /// §44
    pub fn start_match(&mut self) -> bool {
        let mut ret: bool = false;
        let mut k: i32 = 0;
        let mut match_: bool = false;
        match_ = true;
        for i0 in 0..=self.start_vals {
            k = i0;
            if self.start_there[k as usize]
                && self.start_count[k as usize] != self.count[k as usize]
            {
                match_ = false;
            }
        }
        ret = match_;
        ret
    }
    /// Inputs a line from the terminal.
    ///
    /// During the dialog, `DVItype` will treat the first blank space in a
    /// line as the end of that line. Therefore `input_ln` makes sure that there
    /// is always at least one blank space in `buffer`.
    ///
    /// §47
    pub fn input_ln(&mut self) {
        let mut k: i32 = 0;
        self.term_out.flush();
        self.term_in.reset(b"term_in", false);
        if self.term_in.eoln() {
            self.term_in.read_ln();
        }
        k = 0;
        while k < TERMINAL_LINE_LENGTH && !self.term_in.eoln() {
            self.buffer[k as usize] = self.xord[self.term_in.cur as usize] as i32
                as u8;
            k += 1;
            self.term_in.get();
        }
        self.buffer[k as usize] = 32;
    }
    /// Here is a routine that scans a (possibly signed) integer and computes
    /// the decimal value. If no decimal integer starts at `buf_ptr`, the
    /// value 0 is returned. The integer should be less than `2^31` in
    /// absolute value.
    ///
    /// §49
    pub fn get_integer(&mut self) -> i32 {
        let mut ret: i32 = 0;
        let mut x: i32 = 0;
        let mut negative: bool = false;
        if self.buffer[self.buf_ptr as usize] as i32 == 45 {
            negative = true;
            self.buf_ptr += 1;
        } else {
            negative = false;
        };
        x = 0;
        while self.buffer[self.buf_ptr as usize] as i32 >= 48
            && self.buffer[self.buf_ptr as usize] as i32 <= 57
        {
            x = 10 * x + self.buffer[self.buf_ptr as usize] as i32 - 48;
            self.buf_ptr += 1;
        }
        if negative {
            ret = -x;
        } else {
            ret = x;
        };
        ret
    }
    /// The selected options are put into global variables by the `dialog`
    /// procedure, which is called just as `DVItype` begins.
    ///
    /// §50
    pub fn dialog(&mut self) {
        let mut k: i32 = 0;
        self.term_out.rewrite(b"term_out");
        self.term_out.write_text(b"This is DVItype, Version 3.6");
        self.term_out.write_ln();
        'l1_loop: loop {
            self.term_out.write_text(b"Output level (default=4, ? for help): ");
            self.out_mode = THE_WORKS;
            self.input_ln();
            if self.buffer[0] as i32 != 32 {
                if self.buffer[0] as i32 >= 48 && self.buffer[0] as i32 <= 52 {
                    self.out_mode = self.buffer[0] as i32 - 48;
                } else {
                    self.term_out.write_text(b"Type 4 for complete listing,");
                    self.term_out.write_text(b" 0 for errors and fonts only,");
                    self.term_out
                        .write_text(b" 1 or 2 or 3 for something in between.");
                    self.term_out.write_ln();
                    continue 'l1_loop;
                };
            }
            break 'l1_loop;
        };
        'l2_loop: loop {
            self.term_out.write_text(b"Starting page (default=*): ");
            self.start_vals = 0;
            self.start_there[0] = false;
            self.input_ln();
            self.buf_ptr = 0;
            k = 0;
            if self.buffer[0] as i32 != 32 {
                loop {
                    if self.buffer[self.buf_ptr as usize] as i32 == 42 {
                        self.start_there[k as usize] = false;
                        self.buf_ptr += 1;
                    } else {
                        self.start_there[k as usize] = true;
                        self.start_count[k as usize] = self.get_integer();
                    };
                    if k < 9 && self.buffer[self.buf_ptr as usize] as i32 == 46 {
                        k += 1;
                        self.buf_ptr += 1;
                    } else if self.buffer[self.buf_ptr as usize] as i32 == 32 {
                        self.start_vals = k;
                    } else {
                        self.term_out
                            .write_text(b"Type, e.g., 1.*.-5 to specify the ");
                        self.term_out
                            .write_text(b"first page with \\count0=1, \\count2=-5.");
                        self.term_out.write_ln();
                        continue 'l2_loop;
                    };
                    if self.start_vals == k {
                        break;
                    }
                };
            }
            break 'l2_loop;
        };
        'l3_loop: loop {
            self.term_out.write_text(b"Maximum number of pages (default=1000000): ");
            self.max_pages = 1000000;
            self.input_ln();
            self.buf_ptr = 0;
            if self.buffer[0] as i32 != 32 {
                self.max_pages = self.get_integer();
                if self.max_pages <= 0 {
                    self.term_out.write_text(b"Please type a positive number.");
                    self.term_out.write_ln();
                    continue 'l3_loop;
                }
            }
            break 'l3_loop;
        };
        'l4_loop: loop {
            self.term_out.write_text(b"Assumed device resolution");
            self.term_out.write_text(b" in pixels per inch (default=300/1): ");
            self.resolution = 300.0;
            self.input_ln();
            self.buf_ptr = 0;
            if self.buffer[0] as i32 != 32 {
                k = self.get_integer();
                if k > 0 && self.buffer[self.buf_ptr as usize] as i32 == 47
                    && self.buffer[(self.buf_ptr + 1) as usize] as i32 > 48
                    && self.buffer[(self.buf_ptr + 1) as usize] as i32 <= 57
                {
                    self.buf_ptr += 1;
                    self.resolution = k as f64 / self.get_integer() as f64;
                } else {
                    self.term_out.write_text(b"Type a ratio of positive integers;");
                    self.term_out.write_text(b" (1 pixel per mm would be 254/10).");
                    self.term_out.write_ln();
                    continue 'l4_loop;
                };
            }
            break 'l4_loop;
        };
        'l5_loop: loop {
            self.term_out
                .write_text(b"New magnification (default=0 to keep the old one): ");
            self.new_mag = 0;
            self.input_ln();
            self.buf_ptr = 0;
            if self.buffer[0] as i32 != 32 {
                if self.buffer[0] as i32 >= 48 && self.buffer[0] as i32 <= 57 {
                    self.new_mag = self.get_integer();
                } else {
                    self.term_out
                        .write_text(b"Type a positive integer to override ");
                    self.term_out.write_text(b"the magnification in the DVI file.");
                    self.term_out.write_ln();
                    continue 'l5_loop;
                };
            }
            self.output.write_text(b"Options selected:");
            self.output.write_ln();
            self.output.write_text(b"  Starting page = ");
            for i0 in 0..=self.start_vals {
                k = i0;
                if self.start_there[k as usize] {
                    self.output.write_int(self.start_count[k as usize], 1);
                } else {
                    self.output.write_char(b'*');
                };
                if k < self.start_vals {
                    self.output.write_char(b'.');
                } else {
                    self.output.write_char(b' ');
                    self.output.write_ln();
                };
            }
            self.output.write_text(b"  Maximum number of pages = ");
            self.output.write_int(self.max_pages, 1);
            self.output.write_ln();
            self.output.write_text(b"  Output level = ");
            self.output.write_int(self.out_mode, 1);
            match self.out_mode {
                ERRORS_ONLY => {
                    self.output
                        .write_text(
                            b" (showing bops, fonts, and error messages only)",
                        );
                    self.output.write_ln();
                }
                TERSE => {
                    self.output.write_text(b" (terse)");
                    self.output.write_ln();
                }
                MNEMONICS_ONLY => {
                    self.output.write_text(b" (mnemonics)");
                    self.output.write_ln();
                }
                VERBOSE => {
                    self.output.write_text(b" (verbose)");
                    self.output.write_ln();
                }
                THE_WORKS => {
                    if true {
                        self.output.write_text(b" (the works)");
                        self.output.write_ln();
                    } else {
                        self.out_mode = VERBOSE;
                        self.output
                            .write_text(
                                b" (the works: same as level 3 in this DVItype)",
                            );
                        self.output.write_ln();
                    };
                }
                _ => {}
            };
            self.output.write_text(b"  Resolution = ");
            self.output.write_real(self.resolution, 12, 8);
            self.output.write_text(b" pixels per inch");
            self.output.write_ln();
            if self.new_mag > 0 {
                self.output.write_text(b"  New magnification factor = ");
                self.output.write_real(self.new_mag as f64 / 1000.0, 8, 3);
                self.output.write_ln();
            }
            break 'l5_loop;
        };
    }
}
