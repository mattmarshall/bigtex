//! Reading the WEB file and the change file.
//!
//! Methods of [`Weave`]:
//!
//! - [`lines_dont_match`](crate::Weave::lines_dont_match): Here’s a simple function that checks if the two buffers are different.
//! - [`prime_the_change_buffer`](crate::Weave::prime_the_change_buffer): Procedure `prime_the_change_buffer` sets `change_buffer` in preparation for the next matching operation.
//! - [`check_change`](crate::Weave::check_change): Switches to `change_file` if the buffers match.
//! - [`reset_input`](crate::Weave::reset_input): The `reset_input` procedure, which gets `WEAVE` ready to read the user’s `WEB` input, is used at the beginning of phases one and two.
//! - [`get_line`](crate::Weave::get_line): Inputs the next line.
//! - [`control_code`](crate::Weave::control_code): Convert `c` after `@`.
//! - [`skip_limbo`](crate::Weave::skip_limbo): Skip to next module.
//! - [`skip_tex`](crate::Weave::skip_tex): Skip past pure TeX code.
//! - [`skip_comment`](crate::Weave::skip_comment): Skips TeX code in comments.
//!
//! # Lexical scanning
//!
//! Part 9 of the book, §70 to §92.
//!
//! ## §70
//!
//! Let us now consider the subroutines that read the `WEB` source file
//! and break it into meaningful units. There are four such procedures:
//! One simply skips to the next ‘`@`’ or ‘`@*`’ that begins a
//! module; another passes over the TeX text at the beginning of a
//! module; the third passes over the TeX text in a Pascal comment;
//! and the last, which is the most interesting, gets the next token of
//! a Pascal text.
//!
//! ## §71
//!
//! But first we need to consider the low-level routine [`get_line`]
//! that takes care of merging [`change_file`] into [`web_file`]. The [`get_line`]
//! procedure also updates the line numbers for error messages.
//!
//! ## §72
//!
//! As we change [`changing`] from `true` to `false` and back again, we must
//! remember to swap the values of [`line`] and [`other_line`] so that the `err_print`
//! routine will be sure to report the correct line number.
//!
//! ## §73
//!
//! When [`changing`] is `false`, the next line of [`change_file`] is kept in
//! `change_buffer[0..change_limit]`, for purposes of comparison with the next
//! line of [`web_file`]. After the change file has been completely input, we
//! set `change_limit:=0`, so that no further matches will be made.
//!
//! ## §76
//!
//! While looking for a line that begins with `@x` in the change file,
//! we allow lines that begin with `@`, as long as they don’t begin with
//! `@y` or `@z` (which would probably indicate that the change file is
//! fouled up).
//!
//! ## §77
//!
//! Here we are looking at lines following the `@x`.
//!
//! ## §85
//!
//! At the end of the program, we will tell the user if the change file
//! had a line that didn’t match any relevant line in [`web_file`].
//!
//! ## §86
//!
//! Control codes in `WEB`, which begin with ‘`@`’, are converted
//! into a numeric code designed to simplify `WEAVE`’s logic; for example,
//! larger numbers are given to the control codes that denote more significant
//! milestones, and the code of [`new_module`] should be the largest of
//! all. Some of these numeric control codes take the place of ASCII
//! control codes that will not otherwise appear in the output of the
//! scanning routines.
//!
//! ## §88
//!
//! If `WEAVE` is compiled with debugging commands, one can write
//! `@2`, `@1`, and `@0` to turn tracing fully on, partly on,
//! and off, respectively.
//!
//! [`change_file`]: field@crate::files::Files::change_file
//! [`changing`]: field@crate::input::Input::changing
//! [`get_line`]: crate::Weave::get_line
//! [`line`]: field@crate::input::Input::line
//! [`new_module`]: crate::input::NEW_MODULE
//! [`other_line`]: field@crate::input::Input::other_line
//! [`web_file`]: field@crate::files::Files::web_file

use crate::Weave;
use crate::chars::TAB_MARK;
use crate::phases::one::NextControl;
use pascal_rt::{boxed, take};

pub mod lexer;

/// ASCII tab mark will not appear.
///
/// §86
pub const BEGIN_COMMENT: NextControl = NextControl(9);

/// Control code for ‘`@p`’.
///
/// §86
pub const BEGIN_PASCAL: NextControl = NextControl(145);

/// Control code for ‘`@#`’.
///
/// §86
pub const BIG_LINE_BREAK: NextControl = NextControl(140);

/// Control code for ‘`@$`’.
///
/// §86
pub const CHECK_SUM: NextControl = NextControl(135);

/// Control code for ‘`@d`’.
///
/// §86
pub const DEFINITION: NextControl = NextControl(144);

/// ASCII space will not appear except in strings.
///
/// §86
pub const DOUBLE_DOT: NextControl = NextControl(32);

/// ASCII line feed will not appear.
///
/// §86
pub const END_COMMENT: NextControl = NextControl(10);

/// Extended ASCII beta will not appear.
///
/// §86
pub const FORCE_LINE: NextControl = NextControl(3);

/// Control code for ‘`@f`’.
///
/// §86
pub const FORMAT: NextControl = NextControl(143);

/// ASCII carriage return will not appear.
///
/// §86
pub const HEX: NextControl = NextControl(13);

/// Control code of no interest to `WEAVE`.
///
/// §86
pub const IGNORE: NextControl = NextControl(0);

/// Control code for ‘`@&`’.
///
/// §86
pub const JOIN: NextControl = NextControl(136);

/// Control code for ‘`@/`’.
///
/// §86
pub const LINE_BREAK: NextControl = NextControl(139);

/// Control code for ‘`@|`’.
///
/// §86
pub const MATH_BREAK: NextControl = NextControl(138);

/// Control code for ‘`@<`’.
///
/// §86
pub const MODULE_NAME: NextControl = NextControl(146);

/// Control code for ‘`@`’ and ‘`@*`’.
///
/// §86
pub const NEW_MODULE: i32 = 147;

/// Control code for ‘`@+`’.
///
/// §86
pub const NO_LINE_BREAK: NextControl = NextControl(141);

/// This code will be intercepted without confusion.
///
/// §86
pub const NO_UNDERLINE: NextControl = NextControl(125);

/// ASCII form feed will not appear.
///
/// §86
pub const OCTAL: NextControl = NextControl(12);

/// Control code for ‘`@;`’.
///
/// §86
pub const PSEUDO_SEMI: NextControl = NextControl(142);

/// Control code for ‘`@t`’.
///
/// §86
pub const TEX_STRING: NextControl = NextControl(134);

/// Control code for ‘`@,`’.
///
/// §86
pub const THIN_SPACE: NextControl = NextControl(137);

/// This code will be intercepted without confusion.
///
/// §86
pub const UNDERLINE: NextControl = NextControl(126);

/// Extended ASCII alpha will not appear.
///
/// §86
pub const VERBATIM: NextControl = NextControl(2);

/// Control code for ‘`@^`’.
///
/// §86
pub const XREF_ROMAN: NextControl = NextControl(131);

/// Control code for ‘`@.`’.
///
/// §86
pub const XREF_TYPEWRITER: NextControl = NextControl(133);

/// Control code for ‘`@:`’.
///
/// §86
pub const XREF_WILDCARD: NextControl = NextControl(132);

/// Reading the WEB file and the change file.
pub struct Input {
    /// General purpose `for` loop variable in the outer block.
    ///
    /// §71
    pub ii: i32,
    /// The number of the current line in the current file.
    ///
    /// §71
    pub line: i32,
    /// The number of the current line in the input file that is not currently being read.
    ///
    /// §71
    pub other_line: i32,
    /// Used when interchanging [`line`] with [`other_line`].
    ///
    /// §71
    ///
    /// [`line`]: field@crate::input::Input::line
    /// [`other_line`]: field@crate::input::Input::other_line
    pub temp_line: i32,
    /// The last character position occupied in the buffer.
    ///
    /// §71
    pub limit: i32,
    /// The next character position to be read from the buffer.
    ///
    /// §71
    pub loc: i32,
    /// If `true`, there is no more input.
    ///
    /// §71
    pub input_has_ended: bool,
    /// If `true`, the current line is from [`change_file`].
    ///
    /// §71
    ///
    /// [`change_file`]: field@crate::files::Files::change_file
    pub changing: bool,
    /// If `true`, the current change is not yet recorded in `changed_module[module_count]`.
    ///
    /// §71
    pub change_pending: bool,
    /// §73
    pub change_buffer: Box<[u8]>,
    /// The last position occupied in [`change_buffer`].
    ///
    /// §73
    ///
    /// [`change_buffer`]: field@crate::input::Input::change_buffer
    pub change_limit: i32,
}

impl Default for Input {
    fn default() -> Self {
        Input {
            ii: 0,
            line: 0,
            other_line: 0,
            temp_line: 0,
            limit: 0,
            loc: 0,
            input_has_ended: false,
            changing: false,
            change_pending: false,
            change_buffer: boxed(1001),
            change_limit: 0,
        }
    }
}

/// # Reading the WEB file and the change file
///
/// See [`input`](crate::input).
impl Weave {
    /// Here’s a simple function that checks if the two buffers are different.
    ///
    /// §74
    pub fn lines_dont_match(&mut self) -> bool {
        let mut ret: bool = false;
        let mut k: i32 = 0;
        ret = true;
        if self.input.change_limit != self.input.limit {
            return ret;
        }
        if self.input.limit > 0 {
            for i0 in 0..=self.input.limit - 1 {
                k = i0;
                if self.input.change_buffer[k as usize] as i32
                    != self.files.buffer[k as usize] as i32
                {
                    return ret;
                }
            }
        }
        ret = false;
        ret
    }

    /// Procedure `prime_the_change_buffer` sets [`change_buffer`] in preparation
    /// for the next matching operation. Since blank lines in the change file are
    /// not used for matching, we have `(change_limit=0)and not changing` if and
    /// only if the change file is exhausted. This procedure is called only
    /// when [`changing`] is true; hence error messages will be reported correctly.
    ///
    /// §75
    ///
    /// [`change_buffer`]: field@crate::input::Input::change_buffer
    /// [`changing`]: field@crate::input::Input::changing
    pub fn prime_the_change_buffer(&mut self) {
        let mut k: i32 = 0;
        self.input.change_limit = 0;
        'l30: loop {
            'l22: {
                self.input.line += 1;
                if !{
                    let mut t3 = take(&mut self.files.change_file);
                    let r4 = self.input_ln(&mut t3);
                    self.files.change_file = t3;
                    r4
                } {
                    return;
                }
                if self.input.limit < 2 {
                    break 'l22;
                }
                if self.files.buffer[0] as i32 != 64 {
                    break 'l22;
                }
                if self.files.buffer[1] as i32 >= 88 && self.files.buffer[1] as i32 <= 90
                {
                    self.files.buffer[1] = (self.files.buffer[1] as i32 + 32) as u8;
                }
                if self.files.buffer[1] as i32 == 120 {
                    break 'l30;
                }
                if self.files.buffer[1] as i32 == 121
                    || self.files.buffer[1] as i32 == 122
                {
                    self.input.loc = 2;
                    if !self.errors.phase_one {
                        self.files.term_out.write_ln();
                        self.files.term_out.write_text(b"! Where is the matching @x?");
                        self.error();
                    }
                }
            };
        };
        loop {
            self.input.line += 1;
            if !{
                let mut t0 = take(&mut self.files.change_file);
                let r1 = self.input_ln(&mut t0);
                self.files.change_file = t0;
                r1
            } {
                if !self.errors.phase_one {
                    self.files.term_out.write_ln();
                    self.files.term_out.write_text(b"! Change file ended after @x");
                    self.error();
                }
                return;
            }
            if self.input.limit > 0 {
                break;
            }
        };
        self.input.change_limit = self.input.limit;
        if self.input.limit > 0 {
            for i2 in 0..=self.input.limit - 1 {
                k = i2;
                self.input.change_buffer[k as usize] = self.files.buffer[k as usize]
                    as i32 as u8;
            }
        }
    }

    /// Switches to [`change_file`] if the buffers match.
    ///
    /// The following procedure is used to see if the next change entry should
    /// go into effect; it is called only when [`changing`] is false.
    /// The idea is to test whether or not the current
    /// contents of [`buffer`] matches the current contents of [`change_buffer`].
    /// If not, there’s nothing more to do; but if so, a change is called for:
    /// All of the text down to the `@y` is supposed to match. An error
    /// message is issued if any discrepancy is found. Then the procedure
    /// prepares to read the next line from [`change_file`].
    ///
    /// When a match is found, the current module is marked as changed unless
    /// the first line after the `@x` and after the `@y` both start with
    /// either `'@*'` or `'@ '` (possibly preceded by whitespace).
    ///
    /// §79
    ///
    /// [`buffer`]: field@crate::files::Files::buffer
    /// [`change_buffer`]: field@crate::input::Input::change_buffer
    /// [`change_file`]: field@crate::files::Files::change_file
    /// [`changing`]: field@crate::input::Input::changing
    pub fn check_change(&mut self) {
        let mut n: i32 = 0;
        let mut k: i32 = 0;
        if self.lines_dont_match() {
            return;
        }
        self.input.change_pending = false;
        if !self.names.changed_module[self.names.module_count as usize] {
            self.input.loc = 0;
            self.files.buffer[self.input.limit as usize] = 33;
            while self.files.buffer[self.input.loc as usize] as i32 == 32
                || self.files.buffer[self.input.loc as usize] as i32 == TAB_MARK
            {
                self.input.loc += 1;
            }
            self.files.buffer[self.input.limit as usize] = 32;
            if self.files.buffer[self.input.loc as usize] as i32 == 64 {
                if self.files.buffer[(self.input.loc + 1) as usize] as i32 == 42
                    || self.files.buffer[(self.input.loc + 1) as usize] as i32 == 32
                    || self.files.buffer[(self.input.loc + 1) as usize] as i32
                        == TAB_MARK
                {
                    self.input.change_pending = true;
                }
            }
            if !self.input.change_pending {
                self.names.changed_module[self.names.module_count as usize] = true;
            }
        }
        n = 0;
        loop {
            self.input.changing = !self.input.changing;
            self.input.temp_line = self.input.other_line;
            self.input.other_line = self.input.line;
            self.input.line = self.input.temp_line;
            self.input.line += 1;
            if !{
                let mut t0 = take(&mut self.files.change_file);
                let r1 = self.input_ln(&mut t0);
                self.files.change_file = t0;
                r1
            } {
                if !self.errors.phase_one {
                    self.files.term_out.write_ln();
                    self.files.term_out.write_text(b"! Change file ended before @y");
                    self.error();
                }
                self.input.change_limit = 0;
                self.input.changing = !self.input.changing;
                self.input.temp_line = self.input.other_line;
                self.input.other_line = self.input.line;
                self.input.line = self.input.temp_line;
                return;
            }
            if self.input.limit > 1 {
                if self.files.buffer[0] as i32 == 64 {
                    if self.files.buffer[1] as i32 >= 88
                        && self.files.buffer[1] as i32 <= 90
                    {
                        self.files.buffer[1] = (self.files.buffer[1] as i32 + 32) as u8;
                    }
                    if self.files.buffer[1] as i32 == 120
                        || self.files.buffer[1] as i32 == 122
                    {
                        self.input.loc = 2;
                        if !self.errors.phase_one {
                            self.files.term_out.write_ln();
                            self.files
                                .term_out
                                .write_text(b"! Where is the matching @y?");
                            self.error();
                        }
                    } else if self.files.buffer[1] as i32 == 121 {
                        if n > 0 {
                            self.input.loc = 2;
                            if !self.errors.phase_one {
                                self.files.term_out.write_ln();
                                self.files.term_out.write_text(b"! Hmm... ");
                                self.files.term_out.write_int(n, 1);
                                self.files
                                    .term_out
                                    .write_text(b" of the preceding lines failed to match");
                                self.error();
                            }
                        }
                        return;
                    }
                }
            }
            self.input.change_limit = self.input.limit;
            if self.input.limit > 0 {
                for i2 in 0..=self.input.limit - 1 {
                    k = i2;
                    self.input.change_buffer[k as usize] = self.files.buffer[k as usize]
                        as i32 as u8;
                }
            }
            self.input.changing = !self.input.changing;
            self.input.temp_line = self.input.other_line;
            self.input.other_line = self.input.line;
            self.input.line = self.input.temp_line;
            self.input.line += 1;
            if !{
                let mut t3 = take(&mut self.files.web_file);
                let r4 = self.input_ln(&mut t3);
                self.files.web_file = t3;
                r4
            } {
                if !self.errors.phase_one {
                    self.files.term_out.write_ln();
                    self.files.term_out.write_text(b"! WEB file ended during a change");
                    self.error();
                }
                self.input.input_has_ended = true;
                return;
            }
            if self.lines_dont_match() {
                n += 1;
            }
        };
    }

    /// The `reset_input` procedure, which gets `WEAVE` ready to read the
    /// user’s `WEB` input, is used at the beginning of phases one and two.
    ///
    /// §81
    pub fn reset_input(&mut self) {
        self.files.open_input();
        self.input.line = 0;
        self.input.other_line = 0;
        self.input.changing = true;
        self.prime_the_change_buffer();
        self.input.changing = !self.input.changing;
        self.input.temp_line = self.input.other_line;
        self.input.other_line = self.input.line;
        self.input.line = self.input.temp_line;
        self.input.limit = 0;
        self.input.loc = 1;
        self.files.buffer[0] = 32;
        self.input.input_has_ended = false;
    }

    /// Inputs the next line.
    ///
    /// The `get_line` procedure is called when `loc>limit`; it puts the next
    /// line of merged input into the buffer and updates the other variables
    /// appropriately. A space is placed at the right end of the line.
    ///
    /// §82
    pub fn get_line(&mut self) {
        'l20_loop: loop {
            if self.input.changing {
                self.input.line += 1;
                if !{
                    let mut t0 = take(&mut self.files.change_file);
                    let r1 = self.input_ln(&mut t0);
                    self.files.change_file = t0;
                    r1
                } {
                    if !self.errors.phase_one {
                        self.files.term_out.write_ln();
                        self.files
                            .term_out
                            .write_text(b"! Change file ended without @z");
                        self.error();
                    }
                    self.files.buffer[0] = 64;
                    self.files.buffer[1] = 122;
                    self.input.limit = 2;
                }
                if self.input.limit > 0 {
                    if self.input.change_pending {
                        self.input.loc = 0;
                        self.files.buffer[self.input.limit as usize] = 33;
                        while self.files.buffer[self.input.loc as usize] as i32 == 32
                            || self.files.buffer[self.input.loc as usize] as i32
                                == TAB_MARK
                        {
                            self.input.loc += 1;
                        }
                        self.files.buffer[self.input.limit as usize] = 32;
                        if self.files.buffer[self.input.loc as usize] as i32 == 64 {
                            if self.files.buffer[(self.input.loc + 1) as usize] as i32
                                == 42
                                || self.files.buffer[(self.input.loc + 1) as usize] as i32
                                    == 32
                                || self.files.buffer[(self.input.loc + 1) as usize] as i32
                                    == TAB_MARK
                            {
                                self.input.change_pending = false;
                            }
                        }
                        if self.input.change_pending {
                            self
                                .names
                                .changed_module[self.names.module_count as usize] = true;
                            self.input.change_pending = false;
                        }
                    }
                    self.files.buffer[self.input.limit as usize] = 32;
                    if self.files.buffer[0] as i32 == 64 {
                        if self.files.buffer[1] as i32 >= 88
                            && self.files.buffer[1] as i32 <= 90
                        {
                            self.files.buffer[1] = (self.files.buffer[1] as i32 + 32)
                                as u8;
                        }
                        if self.files.buffer[1] as i32 == 120
                            || self.files.buffer[1] as i32 == 121
                        {
                            self.input.loc = 2;
                            if !self.errors.phase_one {
                                self.files.term_out.write_ln();
                                self.files
                                    .term_out
                                    .write_text(b"! Where is the matching @z?");
                                self.error();
                            }
                        } else if self.files.buffer[1] as i32 == 122 {
                            self.prime_the_change_buffer();
                            self.input.changing = !self.input.changing;
                            self.input.temp_line = self.input.other_line;
                            self.input.other_line = self.input.line;
                            self.input.line = self.input.temp_line;
                        }
                    }
                }
            }
            if !self.input.changing {
                self.input.line += 1;
                if !{
                    let mut t2 = take(&mut self.files.web_file);
                    let r3 = self.input_ln(&mut t2);
                    self.files.web_file = t2;
                    r3
                } {
                    self.input.input_has_ended = true;
                } else if self.input.change_limit > 0 {
                    self.check_change();
                }
                if self.input.changing {
                    continue 'l20_loop;
                }
            }
            self.input.loc = 0;
            self.files.buffer[self.input.limit as usize] = 32;
            break 'l20_loop;
        };
    }

    /// Convert `c` after `@`.
    ///
    /// Control codes are converted from ASCII to `WEAVE`’s internal
    /// representation by the `control_code` routine.
    ///
    /// §87
    pub fn control_code(&mut self, mut c: i32) -> NextControl {
        let mut ret: NextControl = NextControl(0);
        match c {
            64 => {
                ret = NextControl(64);
            }
            39 => {
                ret = OCTAL;
            }
            34 => {
                ret = HEX;
            }
            36 => {
                ret = CHECK_SUM;
            }
            32 | TAB_MARK | 42 => {
                ret = NextControl(NEW_MODULE);
            }
            61 => {
                ret = VERBATIM;
            }
            92 => {
                ret = FORCE_LINE;
            }
            68 | 100 => {
                ret = DEFINITION;
            }
            70 | 102 => {
                ret = FORMAT;
            }
            123 => {
                ret = BEGIN_COMMENT;
            }
            125 => {
                ret = END_COMMENT;
            }
            80 | 112 => {
                ret = BEGIN_PASCAL;
            }
            38 => {
                ret = JOIN;
            }
            60 => {
                ret = MODULE_NAME;
            }
            62 => {
                if !self.errors.phase_one {
                    self.files.term_out.write_ln();
                    self.files.term_out.write_text(b"! Extra @>");
                    self.error();
                }
                ret = IGNORE;
            }
            84 | 116 => {
                ret = TEX_STRING;
            }
            33 => {
                ret = UNDERLINE;
            }
            63 => {
                ret = NO_UNDERLINE;
            }
            94 => {
                ret = XREF_ROMAN;
            }
            58 => {
                ret = XREF_WILDCARD;
            }
            46 => {
                ret = XREF_TYPEWRITER;
            }
            44 => {
                ret = THIN_SPACE;
            }
            124 => {
                ret = MATH_BREAK;
            }
            47 => {
                ret = LINE_BREAK;
            }
            35 => {
                ret = BIG_LINE_BREAK;
            }
            43 => {
                ret = NO_LINE_BREAK;
            }
            59 => {
                ret = PSEUDO_SEMI;
            }
            _ => {
                if !self.errors.phase_one {
                    self.files.term_out.write_ln();
                    self.files.term_out.write_text(b"! Unknown control code");
                    self.error();
                }
                ret = IGNORE;
            }
        };
        ret
    }

    /// Skip to next module.
    ///
    /// The `skip_limbo` routine is used on the first pass to skip through
    /// portions of the input that are not in any modules, i.e., that precede
    /// the first module. After this procedure has been called, the value of
    /// [`input_has_ended`] will tell whether or not a new module has
    /// actually been found.
    ///
    /// §89
    ///
    /// [`input_has_ended`]: field@crate::input::Input::input_has_ended
    pub fn skip_limbo(&mut self) {
        let mut c: i32 = 0;
        loop {
            if self.input.loc > self.input.limit {
                self.get_line();
                if self.input.input_has_ended {
                    return;
                }
            } else {
                self.files.buffer[(self.input.limit + 1) as usize] = 64;
                while self.files.buffer[self.input.loc as usize] as i32 != 64 {
                    self.input.loc += 1;
                }
                if self.input.loc <= self.input.limit {
                    self.input.loc += 2;
                    c = self.files.buffer[(self.input.loc - 1) as usize] as i32;
                    if c == 32 || c == TAB_MARK || c == 42 {
                        return;
                    }
                }
            };
        };
    }

    /// Skip past pure TeX code.
    ///
    /// The `skip_TeX` routine is used on the first pass to skip through
    /// the TeX code at the beginning of a module. It returns the next
    /// control code or ‘`|`’ found in the input. A [`new_module`] is
    /// assumed to exist at the very end of the file.
    ///
    /// §90
    ///
    /// [`new_module`]: crate::input::NEW_MODULE
    pub fn skip_tex(&mut self) -> i32 {
        let mut ret: i32 = 0;
        let mut c: i32 = 0;
        'l30: loop {
            if self.input.loc > self.input.limit {
                self.get_line();
                if self.input.input_has_ended {
                    c = NEW_MODULE;
                    break 'l30;
                }
            }
            self.files.buffer[(self.input.limit + 1) as usize] = 64;
            loop {
                c = self.files.buffer[self.input.loc as usize] as i32;
                self.input.loc += 1;
                if c == 124 {
                    break 'l30;
                }
                if c == 64 {
                    break;
                }
            };
            if self.input.loc <= self.input.limit {
                c = self
                    .control_code(self.files.buffer[self.input.loc as usize] as i32)
                    .0;
                self.input.loc += 1;
                break 'l30;
            }
        };
        ret = c;
        ret
    }

    /// Skips TeX code in comments.
    ///
    /// The `skip_comment` routine is used on the first pass to skip
    /// through TeX code in Pascal comments. The `bal` parameter
    /// tells how many left braces are assumed to have been scanned when
    /// this routine is called, and the procedure returns a corresponding
    /// value of `bal` at the point that scanning has stopped. Scanning
    /// stops either at a ‘`|`’ that introduces Pascal text,
    /// in which case the returned value is positive, or it stops at the
    /// end of the comment, in which case the returned value is zero.
    /// The scanning also stops in anomalous situations when the comment
    /// doesn’t end or when it contains an illegal use of `@`.
    /// One should call `skip_comment(1)` when beginning to scan a comment.
    ///
    /// §91
    pub fn skip_comment(&mut self, mut bal: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut c: i32 = 0;
        'l30: loop {
            if self.input.loc > self.input.limit {
                self.get_line();
                if self.input.input_has_ended {
                    bal = 0;
                    break 'l30;
                }
            }
            c = self.files.buffer[self.input.loc as usize] as i32;
            self.input.loc += 1;
            if c == 124 {
                break 'l30;
            }
            if c == 64 {
                c = self.files.buffer[self.input.loc as usize] as i32;
                if c != 32 && c != TAB_MARK && c != 42 {
                    self.input.loc += 1;
                } else {
                    self.input.loc -= 1;
                    bal = 0;
                    break 'l30;
                };
            } else if c == 92 && self.files.buffer[self.input.loc as usize] as i32 != 64
            {
                self.input.loc += 1;
            } else if c == 123 {
                bal += 1;
            } else if c == 125 {
                bal -= 1;
                if bal == 0 {
                    break 'l30;
                }
            }
        };
        ret = bal;
        ret
    }
}
