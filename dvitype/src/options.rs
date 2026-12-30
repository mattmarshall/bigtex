//! The questions about the output.
//!
//! Methods of [`Dvitype`]:
//!
//! - [`input_ln`](crate::Dvitype::input_ln): Inputs a line from the terminal.
//! - [`dialog`](crate::Dvitype::dialog): The selected options are put into global variables by the `dialog` procedure, which is called just as `DVItype` begins.
//!
//! # Optional modes of output
//!
//! Part 6 of the book, §41 to §56.
//!
//! ## §41
//!
//! `DVItype` will print different quantities of information based on some
//! options that the user must specify: The [`out_mode`] level is set to one of
//! five values ([`errors_only`], [`terse`], [`mnemonics_only`],
//! [`verbose`], [`the_works`]), giving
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
//! and `\count2=-5`. (Recall that [`bop`] commands in a `DVI` file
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
//! ## §42
//!
//! The starting page specification is recorded in two global arrays called
//! [`start_count`] and [`start_there`]. For example, ‘`1.*.-5`’ is represented
//! by `start_there[0]=true`, `start_count[0]=1`, `start_there[1]=false`,
//! `start_there[2]=true`, `start_count[2]=-5`.
//! We also set `start_vals=2`, to indicate that count 2 was the last one
//! mentioned. The other values of [`start_count`] and [`start_there`] are not
//! important, in this example.
//!
//! ## §45
//!
//! The [`input_ln`] routine waits for the user to type a line at his or her
//! terminal; then it puts ASCII-code equivalents for the characters on that line
//! into the [`buffer`] array. The [`term_in`] file is used for terminal input,
//! and [`term_out`] for terminal output.
//!
//! ## §46
//!
//! Since the terminal is being used for both input and output, some systems
//! need a special routine to make sure that the user can see a prompt message
//! before waiting for input based on that message. (Otherwise the message
//! may just be sitting in a hidden buffer somewhere, and the user will have
//! no idea what the program is waiting for.) We shall invoke a system-dependent
//! subroutine `update_terminal` in order to avoid this problem.
//!
//! ## §48
//!
//! The global variable [`buf_ptr`] is used while scanning each line of input;
//! it points to the first unread character in [`buffer`].
//!
//! ## §56
//!
//! After the dialog is over, we print the options so that the user
//! can see what `DVItype` thought was specified.
//!
//! [`bop`]: crate::dvi::BOP
//! [`buf_ptr`]: field@crate::options::Options::buf_ptr
//! [`buffer`]: field@crate::options::Options::buffer
//! [`errors_only`]: crate::options::ERRORS_ONLY
//! [`input_ln`]: crate::Dvitype::input_ln
//! [`mnemonics_only`]: crate::options::MNEMONICS_ONLY
//! [`out_mode`]: field@crate::options::Options::out_mode
//! [`start_count`]: field@crate::options::Options::start_count
//! [`start_there`]: field@crate::options::Options::start_there
//! [`term_in`]: field@crate::options::Options::term_in
//! [`term_out`]: field@crate::options::Options::term_out
//! [`terse`]: crate::options::TERSE
//! [`the_works`]: crate::options::THE_WORKS
//! [`verbose`]: crate::options::VERBOSE

use crate::Dvitype;
use crate::config::TERMINAL_LINE_LENGTH;
use pascal_rt::{TextFile, boxed, code, zero};

/// Value of [`out_mode`] when minimal printing occurs.
///
/// §41
///
/// [`out_mode`]: field@crate::options::Options::out_mode
pub const ERRORS_ONLY: OutMode = OutMode(0);

/// Value of [`out_mode`] for medium-quantity output.
///
/// §41
///
/// [`out_mode`]: field@crate::options::Options::out_mode
pub const MNEMONICS_ONLY: OutMode = OutMode(2);

/// Value of [`out_mode`] for abbreviated output.
///
/// §41
///
/// [`out_mode`]: field@crate::options::Options::out_mode
pub const TERSE: OutMode = OutMode(1);

/// [`verbose`], plus check of postamble if `random_reading`.
///
/// §41
///
/// [`verbose`]: crate::options::VERBOSE
pub const THE_WORKS: OutMode = OutMode(4);

/// Value of [`out_mode`] for detailed tracing.
///
/// §41
///
/// [`out_mode`]: field@crate::options::Options::out_mode
pub const VERBOSE: OutMode = OutMode(3);

/// Controls the amount of output.
///
/// §41
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OutMode(pub i32);

code!(OutMode);

/// The questions about the output.
pub struct Options {
    /// Controls the amount of output.
    ///
    /// §41
    pub out_mode: OutMode,
    /// At most this many `bop..eop` pages will be printed.
    ///
    /// §41
    pub max_pages: i32,
    /// Pixels per inch.
    ///
    /// §41
    pub resolution: f64,
    /// If positive, overrides the postamble’s magnification.
    ///
    /// §41
    pub new_mag: i32,
    /// Count values to select starting page.
    ///
    /// §42
    pub start_count: Box<[i32]>,
    /// Is the [`start_count`] value relevant?
    ///
    /// §42
    ///
    /// [`start_count`]: field@crate::options::Options::start_count
    pub start_there: Box<[bool]>,
    /// The last count considered significant.
    ///
    /// §42
    pub start_vals: i32,
    /// The count values on the current page.
    ///
    /// §42
    pub count: Box<[i32]>,
    /// §45
    pub buffer: Box<[u8]>,
    /// The terminal, considered as an input file.
    ///
    /// §45
    pub term_in: TextFile,
    /// The terminal, considered as an output file.
    ///
    /// §45
    pub term_out: TextFile,
    /// The number of characters read.
    ///
    /// §48
    pub buf_ptr: i32,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            out_mode: OutMode(0),
            max_pages: 0,
            resolution: 0.0,
            new_mag: 0,
            start_count: boxed(10),
            start_there: boxed(10),
            start_vals: 0,
            count: boxed(10),
            buffer: boxed(151),
            term_in: zero(),
            term_out: zero(),
            buf_ptr: 0,
        }
    }
}

impl Options {
    /// Does [`count`] match the starting spec?
    ///
    /// Here is a simple subroutine that tests if the current page might be the
    /// starting page.
    ///
    /// §44
    ///
    /// [`count`]: field@crate::options::Options::count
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

    /// Here is a routine that scans a (possibly signed) integer and computes
    /// the decimal value. If no decimal integer starts at [`buf_ptr`], the
    /// value 0 is returned. The integer should be less than `2^31` in
    /// absolute value.
    ///
    /// §49
    ///
    /// [`buf_ptr`]: field@crate::options::Options::buf_ptr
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
}

/// # The questions about the output
///
/// See [`options`](crate::options).
impl Dvitype {
    /// Inputs a line from the terminal.
    ///
    /// During the dialog, `DVItype` will treat the first blank space in a
    /// line as the end of that line. Therefore `input_ln` makes sure that there
    /// is always at least one blank space in [`buffer`].
    ///
    /// §47
    ///
    /// [`buffer`]: field@crate::options::Options::buffer
    pub fn input_ln(&mut self) {
        let mut k: i32 = 0;
        self.options.term_out.flush();
        self.options.term_in.reset(b"term_in", false);
        if self.options.term_in.eoln() {
            self.options.term_in.read_ln();
        }
        k = 0;
        while k < TERMINAL_LINE_LENGTH && !self.options.term_in.eoln() {
            self.options.buffer[k as usize] = self
                .chars
                .xord[self.options.term_in.cur as usize] as i32 as u8;
            k += 1;
            self.options.term_in.get();
        }
        self.options.buffer[k as usize] = 32;
    }

    /// The selected options are put into global variables by the `dialog`
    /// procedure, which is called just as `DVItype` begins.
    ///
    /// §50
    pub fn dialog(&mut self) {
        let mut k: i32 = 0;
        self.options.term_out.rewrite(b"term_out");
        self.options.term_out.write_text(b"This is DVItype, Version 3.6");
        self.options.term_out.write_ln();
        'l1_loop: loop {
            self.options.term_out.write_text(b"Output level (default=4, ? for help): ");
            self.options.out_mode = THE_WORKS;
            self.input_ln();
            if self.options.buffer[0] as i32 != 32 {
                if self.options.buffer[0] as i32 >= 48
                    && self.options.buffer[0] as i32 <= 52
                {
                    self.options.out_mode = OutMode(self.options.buffer[0] as i32 - 48);
                } else {
                    self.options.term_out.write_text(b"Type 4 for complete listing,");
                    self.options.term_out.write_text(b" 0 for errors and fonts only,");
                    self.options
                        .term_out
                        .write_text(b" 1 or 2 or 3 for something in between.");
                    self.options.term_out.write_ln();
                    continue 'l1_loop;
                };
            }
            break 'l1_loop;
        };
        'l2_loop: loop {
            self.options.term_out.write_text(b"Starting page (default=*): ");
            self.options.start_vals = 0;
            self.options.start_there[0] = false;
            self.input_ln();
            self.options.buf_ptr = 0;
            k = 0;
            if self.options.buffer[0] as i32 != 32 {
                loop {
                    if self.options.buffer[self.options.buf_ptr as usize] as i32 == 42 {
                        self.options.start_there[k as usize] = false;
                        self.options.buf_ptr += 1;
                    } else {
                        self.options.start_there[k as usize] = true;
                        self.options.start_count[k as usize] = self
                            .options
                            .get_integer();
                    };
                    if k < 9
                        && self.options.buffer[self.options.buf_ptr as usize] as i32
                            == 46
                    {
                        k += 1;
                        self.options.buf_ptr += 1;
                    } else if self.options.buffer[self.options.buf_ptr as usize] as i32
                        == 32
                    {
                        self.options.start_vals = k;
                    } else {
                        self.options
                            .term_out
                            .write_text(b"Type, e.g., 1.*.-5 to specify the ");
                        self.options
                            .term_out
                            .write_text(b"first page with \\count0=1, \\count2=-5.");
                        self.options.term_out.write_ln();
                        continue 'l2_loop;
                    };
                    if self.options.start_vals == k {
                        break;
                    }
                };
            }
            break 'l2_loop;
        };
        'l3_loop: loop {
            self.options
                .term_out
                .write_text(b"Maximum number of pages (default=1000000): ");
            self.options.max_pages = 1000000;
            self.input_ln();
            self.options.buf_ptr = 0;
            if self.options.buffer[0] as i32 != 32 {
                self.options.max_pages = self.options.get_integer();
                if self.options.max_pages <= 0 {
                    self.options.term_out.write_text(b"Please type a positive number.");
                    self.options.term_out.write_ln();
                    continue 'l3_loop;
                }
            }
            break 'l3_loop;
        };
        'l4_loop: loop {
            self.options.term_out.write_text(b"Assumed device resolution");
            self.options.term_out.write_text(b" in pixels per inch (default=300/1): ");
            self.options.resolution = 300.0;
            self.input_ln();
            self.options.buf_ptr = 0;
            if self.options.buffer[0] as i32 != 32 {
                k = self.options.get_integer();
                if k > 0
                    && self.options.buffer[self.options.buf_ptr as usize] as i32 == 47
                    && self.options.buffer[(self.options.buf_ptr + 1) as usize] as i32
                        > 48
                    && self.options.buffer[(self.options.buf_ptr + 1) as usize] as i32
                        <= 57
                {
                    self.options.buf_ptr += 1;
                    self.options.resolution = k as f64
                        / self.options.get_integer() as f64;
                } else {
                    self.options
                        .term_out
                        .write_text(b"Type a ratio of positive integers;");
                    self.options
                        .term_out
                        .write_text(b" (1 pixel per mm would be 254/10).");
                    self.options.term_out.write_ln();
                    continue 'l4_loop;
                };
            }
            break 'l4_loop;
        };
        'l5_loop: loop {
            self.options
                .term_out
                .write_text(b"New magnification (default=0 to keep the old one): ");
            self.options.new_mag = 0;
            self.input_ln();
            self.options.buf_ptr = 0;
            if self.options.buffer[0] as i32 != 32 {
                if self.options.buffer[0] as i32 >= 48
                    && self.options.buffer[0] as i32 <= 57
                {
                    self.options.new_mag = self.options.get_integer();
                } else {
                    self.options
                        .term_out
                        .write_text(b"Type a positive integer to override ");
                    self.options
                        .term_out
                        .write_text(b"the magnification in the DVI file.");
                    self.options.term_out.write_ln();
                    continue 'l5_loop;
                };
            }
            self.text.output.write_text(b"Options selected:");
            self.text.output.write_ln();
            self.text.output.write_text(b"  Starting page = ");
            for i0 in 0..=self.options.start_vals {
                k = i0;
                if self.options.start_there[k as usize] {
                    self.text.output.write_int(self.options.start_count[k as usize], 1);
                } else {
                    self.text.output.write_char(b'*');
                };
                if k < self.options.start_vals {
                    self.text.output.write_char(b'.');
                } else {
                    self.text.output.write_char(b' ');
                    self.text.output.write_ln();
                };
            }
            self.text.output.write_text(b"  Maximum number of pages = ");
            self.text.output.write_int(self.options.max_pages, 1);
            self.text.output.write_ln();
            self.text.output.write_text(b"  Output level = ");
            self.text.output.write_int(self.options.out_mode.0, 1);
            match self.options.out_mode {
                ERRORS_ONLY => {
                    self.text
                        .output
                        .write_text(b" (showing bops, fonts, and error messages only)");
                    self.text.output.write_ln();
                }
                TERSE => {
                    self.text.output.write_text(b" (terse)");
                    self.text.output.write_ln();
                }
                MNEMONICS_ONLY => {
                    self.text.output.write_text(b" (mnemonics)");
                    self.text.output.write_ln();
                }
                VERBOSE => {
                    self.text.output.write_text(b" (verbose)");
                    self.text.output.write_ln();
                }
                THE_WORKS => {
                    if true {
                        self.text.output.write_text(b" (the works)");
                        self.text.output.write_ln();
                    } else {
                        self.options.out_mode = VERBOSE;
                        self.text
                            .output
                            .write_text(
                                b" (the works: same as level 3 in this DVItype)",
                            );
                        self.text.output.write_ln();
                    };
                }
                _ => {}
            };
            self.text.output.write_text(b"  Resolution = ");
            self.text.output.write_real(self.options.resolution, 12, 8);
            self.text.output.write_text(b" pixels per inch");
            self.text.output.write_ln();
            if self.options.new_mag > 0 {
                self.text.output.write_text(b"  New magnification factor = ");
                self.text.output.write_real(self.options.new_mag as f64 / 1000.0, 8, 3);
                self.text.output.write_ln();
            }
            break 'l5_loop;
        };
    }
}
