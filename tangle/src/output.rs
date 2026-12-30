//! Producing the Pascal program.
//!
//! Methods of [`Tangle`]:
//!
//! - [`flush_buffer`](crate::Tangle::flush_buffer): Writes one line to output file.
//! - [`send_out`](crate::Tangle::send_out): Outputs `v` of type `t`.
//! - [`send_val`](crate::Tangle::send_val): Output the (signed) value `v`.
//! - [`send_the_output`](crate::Tangle::send_the_output): A many-way switch is used to send the output:
//!
//! # Producing the output
//!
//! Part 10 of the book, §94 to §111.
//!
//! ## §94
//!
//! The [`get_output`] routine above handles most of the complexity of output
//! generation, but there are two further considerations that have a nontrivial
//! effect on `TANGLE`’s algorithms.
//!
//! First, we want to make sure that the output is broken into lines not
//! exceeding [`line_length`] characters per line, where these breaks occur at
//! valid places (e.g., not in the middle of a string or a constant or an
//! identifier, not between ‘`<`’ and ‘`>`’, not at a ‘`@&`’ position
//! where quantities are being joined together). Therefore we assemble the
//! output into a buffer before deciding where the line breaks will appear.
//! However, we make very little attempt to make “logical” line breaks that
//! would enhance the readability of the output; people are supposed to read
//! the input of `TANGLE` or the TeXed output of `WEAVE`, but not the
//! tangled-up output. The only concession to readability is that a break after
//! a semicolon will be made if possible, since commonly used “pretty
//! printing” routines give better results in such cases.
//!
//! Second, we want to decimalize non-decimal constants, and to combine integer
//! quantities that are added or subtracted, because Pascal doesn’t allow
//! constant expressions in subrange types or in case labels. This means we
//! want to have a procedure that treats a construction like `(E-15+17)`
//! as equivalent to ‘`(E+2)`’, while also leaving ‘`(1E-15+17)`’ and
//! ‘`(E-15+17*y)`’ untouched. Consider also ‘`-15+17.5`’ versus
//! ‘`-15+17..5`’. We shall not combine integers preceding or following
//! `*`, `/`, `div`, `mod`, or `@&`. Note that if `y` has been defined
//! to equal `-2`, we must expand ‘`x*y`’ into ‘`x*(-2)`’; but ‘`x-y`’
//! can expand into ‘`x+2`’ and we can even change ‘`x - y mod z`’ to
//! ‘`x + 2 mod z`’ because Pascal has a nonstandard `mod` operation!
//!
//! The following solution to these problems has been adopted: An array
//! [`out_buf`] contains characters that have been generated but not yet output,
//! and there are three pointers into this array. One of these, [`out_ptr`], is
//! the number of characters currently in the buffer, and we will have
//! `1<=out_ptr<=line_length` most of the time. The second is [`break_ptr`],
//! which is the largest value `<=out_ptr` such that we are definitely entitled
//! to end a line by outputting the characters `out_buf[1..(break_ptr-1)]`;
//! we will always have `break_ptr<=line_length`. Finally, [`semi_ptr`] is either
//! zero or the largest known value of a legal break after a semicolon or comment
//! on the current line; we will always have `semi_ptr<=break_ptr`.
//!
//! ## §95
//!
//! Besides having those three pointers,
//! the output process is in one of several states:
//!
//! - [`num_or_id`] means that the last item in the buffer is a number or
//! identifier, hence a blank space or line break must be inserted if the next
//! item is also a number or identifier.
//!
//! - [`unbreakable`] means that the last item in the buffer was followed
//! by the `@&` operation that inhibits spaces between it and the next item.
//!
//! - [`sign`] means that the last item in the buffer is to be followed
//! by `+` or `-`, depending on whether [`out_app`] is positive or negative.
//!
//! - [`sign_val`] means that the decimal equivalent of
//! `|out_val|` should be appended to the buffer. If `out_val<0`,
//! or if `out_val=0` and `last_sign<0`, the number should be preceded by a minus
//! sign. Otherwise it should be preceded by the character [`out_sign`] unless
//! `out_sign=0`; the [`out_sign`] variable is either 0 or `" "` or `"+"`.
//!
//! - [`sign_val_sign`] is like [`sign_val`], but also append `+` or `-`
//! afterwards, depending on whether [`out_app`] is positive or negative.
//!
//! - [`sign_val_val`] is like [`sign_val`], but also append the decimal
//! equivalent of [`out_app`] including its sign, using [`last_sign`] in case
//! `out_app=0`.
//!
//! - [`misc`] means none of the above.
//!
//! For example, the output buffer and output state run through the following
//! sequence as we generate characters from ‘`(x-15+19-2)`’:
//!
//! ~~~text
//! \vbox{\halign{$\hfil#\hfil$\quad&#\hfil&\quad\hfil#\hfil&\quad
//! \hfil#\hfil&\quad\hfil#\hfil&\quad\hfil#\hfil\quad&\hfil#\hfil\cr
//! output&|out_buf|&|out_state|&|out_sign|&|out_val|&|out_app|&|last_sign|\cr
//! \noalign{\vskip 3pt}
//! (&\.(&|misc|\cr
//! x&\.{(x}&|num_or_id|\cr
//! -&\.{(x}&|sign|&&&$-1$&$-1$\cr
//! 15&\.{(x}&|sign_val|&\.{"+"}&$-15$&&$-1$\cr
//! +&\.{(x}&|sign_val_sign|&\.{"+"}&$-15$&$+1$&$+1$\cr
//! 19&\.{(x}&|sign_val_val|&\.{"+"}&$-15$&$+19$&$+1$\cr
//! -&\.{(x}&|sign_val_sign|&\.{"+"}&$+4$&$-1$&$-1$\cr
//! 2&\.{(x}&|sign_val_val|&\.{"+"}&$+4$&$-2$&$-1$\cr
//! )&\.{(x+2)}&|misc|\cr}}
//! ~~~
//!
//! At each stage we have put as much into the buffer as possible without
//! knowing what is coming next. Examples like ‘`x-0.1`’ indicate why
//! [`last_sign`] is needed to associate the proper sign with an output of zero.
//!
//! In states [`num_or_id`], [`unbreakable`], and [`misc`] the last item in the buffer
//! lies between [`break_ptr`] and `out_ptr-1`, inclusive; in the other states we
//! have `break_ptr=out_ptr`.
//!
//! The numeric values assigned to [`num_or_id`], etc., have been chosen to
//! shorten some of the program logic; for example, the program makes use of
//! the fact that `sign+2=sign_val_sign`.
//!
//! ## §96
//!
//! During the output process, [`line`] will equal the number of the next line
//! to be output.
//!
//! ## §100
//!
//! The output states are kept up to date by the output routines, which are
//! called [`send_out`], [`send_val`], and [`send_sign`]. The [`send_out`] procedure
//! has two parameters: `t` tells the type of information being sent and
//! `v` contains the information proper. Some information may also be passed
//! in the array [`out_contrib`].
//!
//! - If `t=misc` then `v` is a character to be output.
//!
//! - If `t=str` then `v` is the length of a string or something like ‘`<>`’
//! in [`out_contrib`].
//!
//! - If `t=ident` then `v` is the length of an identifier in [`out_contrib`].
//!
//! - If `t=frac` then `v` is the length of a fraction and/or exponent in
//! [`out_contrib`].
//!
//! ## §102
//!
//! Here is where the buffer states for signs and values collapse into simpler
//! states, because we are about to append something that doesn’t combine with
//! the previous integer constants.
//!
//! We use an ASCII-code trick: Since `","-1="+"` and `","+1="-"`, we have
//! `","-c=`, when `|c|=1`.
//!
//! # The big output switch
//!
//! Part 11 of the book, §112 to §122.
//!
//! ## §112
//!
//! To complete the output process, we need a routine that takes the results
//! of [`get_output`] and feeds them to [`send_out`], [`send_val`], or [`send_sign`].
//! This procedure ‘[`send_the_output`]’ will be invoked just once, as follows:
//!
//! ## §115
//!
//! Please don’t ask how all of the following characters can actually get
//! through `TANGLE` outside of strings. It seems that `""""` and `"{"`
//! cannot actually occur at this point of the program, but they have
//! been included just in case `TANGLE` changes.
//!
//! If `TANGLE` is producing code for a Pascal compiler that uses ‘`(.`’
//! and ‘`.)`’ instead of square brackets (e.g., on machines with EBCDIC
//! code), one should remove `"["` and `"]"` from this list and put them into
//! the preceding module in the appropriate way. Similarly, some compilers
//! want ‘`^`’ to be converted to ‘`@`’.
//!
//! ## §116
//!
//! Single-character identifiers represent themselves, while longer ones
//! appear in [`byte_mem`]. All must be converted to uppercase,
//! with underlines removed. Extremely long identifiers must be chopped.
//!
//! (Some Pascal compilers work with lowercase letters instead of
//! uppercase. If this module of `TANGLE` is changed, it’s also necessary
//! to change from uppercase to lowercase in the modules that are
//! listed in the index under “uppercase”.)
//!
//! ## §117
//!
//! After sending a string, we need to look ahead at the next character, in order
//! to see if there were two consecutive single-quote marks. Afterwards we go to
//! `reswitch` to process the next character.
//!
//! ## §118
//!
//! Sending a verbatim string is similar, but we don’t have to look ahead.
//!
//! ## §119
//!
//! In order to encourage portable software, `TANGLE` complains
//! if the constants get dangerously close to the largest value representable
//! on a 32-bit computer (`2^31-1`).
//!
//! ## §120
//!
//! The following code appears at label ‘`get_fraction`’, when we want to
//! scan to the end of a real constant. The first `k` characters of a fraction
//! have already been placed in [`out_contrib`], and `cur_char` is the next character.
//!
//! ## §121
//!
//! Some Pascal compilers do not recognize comments in braces, so the
//! comments must be delimited by ‘`(*`’ and ‘`*)`’.
//! In such cases the statement ‘`out_contrib[1]:="{"`’ that appears here should
//! be replaced by ‘`begin out_contrib[1]:="("; out_contrib[2]:="*"; incr(k); end`’, and a similar change should be made to
//! ‘`out_contrib[k]:="}"`’.
//!
//! [`break_ptr`]: field@crate::output::Output::break_ptr
//! [`byte_mem`]: field@crate::names::Names::byte_mem
//! [`get_output`]: crate::Tangle::get_output
//! [`last_sign`]: field@crate::output::Output::last_sign
//! [`line`]: field@crate::input::Input::line
//! [`line_length`]: crate::config::LINE_LENGTH
//! [`misc`]: crate::output::MISC
//! [`num_or_id`]: crate::output::NUM_OR_ID
//! [`out_app`]: field@crate::output::Output::out_app
//! [`out_buf`]: field@crate::output::Output::out_buf
//! [`out_contrib`]: field@crate::output::Output::out_contrib
//! [`out_ptr`]: field@crate::output::Output::out_ptr
//! [`out_sign`]: field@crate::output::Output::out_sign
//! [`semi_ptr`]: field@crate::output::Output::semi_ptr
//! [`send_out`]: crate::Tangle::send_out
//! [`send_sign`]: crate::output::Output::send_sign
//! [`send_the_output`]: crate::Tangle::send_the_output
//! [`send_val`]: crate::Tangle::send_val
//! [`sign`]: crate::output::SIGN
//! [`sign_val`]: crate::output::SIGN_VAL
//! [`sign_val_sign`]: crate::output::SIGN_VAL_SIGN
//! [`sign_val_val`]: crate::output::SIGN_VAL_VAL
//! [`unbreakable`]: crate::output::UNBREAKABLE

use crate::Tangle;
use crate::config::{LINE_LENGTH, MAX_ID_LENGTH, OUT_BUF_SIZE};
use crate::chars::{
    AND_SIGN, EQUIVALENCE_SIGN, GREATER_OR_EQUAL, LEFT_ARROW, LESS_OR_EQUAL, NOT_EQUAL, NOT_SIGN,
    OR_SIGN, SET_ELEMENT_SIGN,
};
use crate::errors::Exit;
use crate::names::WW;
use crate::tokens::{
    BEGIN_COMMENT, CHECK_SUM, DOUBLE_DOT, END_COMMENT, FORCE_LINE, HEX, JOIN, OCTAL, VERBATIM,
};
use crate::output::stack::{IDENTIFIER, MODULE_NUMBER, NUMBER};
use pascal_rt::{boxed, code};

pub mod stack;

/// [`send_out`] code for a fraction.
///
/// §100
///
/// [`send_out`]: crate::Tangle::send_out
pub const FRAC: i32 = 3;

/// [`send_out`] code for an identifier.
///
/// §100
///
/// [`send_out`]: crate::Tangle::send_out
pub const IDENT: i32 = 2;

/// State associated with special characters.
///
/// §95
pub const MISC: i32 = 0;

/// State associated with numbers and identifiers.
///
/// §95
pub const NUM_OR_ID: OutState = OutState(1);

/// State associated with pending `+` or `-`.
///
/// §95
pub const SIGN: OutState = OutState(2);

/// State associated with pending sign and value.
///
/// §95
pub const SIGN_VAL: OutState = OutState(3);

/// [`sign_val`] followed by another pending sign.
///
/// §95
///
/// [`sign_val`]: crate::output::SIGN_VAL
pub const SIGN_VAL_SIGN: OutState = OutState(4);

/// [`sign_val`] followed by another pending value.
///
/// §95
///
/// [`sign_val`]: crate::output::SIGN_VAL
pub const SIGN_VAL_VAL: OutState = OutState(5);

/// [`send_out`] code for a string.
///
/// §100
///
/// [`send_out`]: crate::Tangle::send_out
pub const STR: i32 = 1;

/// State associated with `@&`.
///
/// §95
pub const UNBREAKABLE: OutState = OutState(6);

/// Current status of partial output.
///
/// §95
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OutState(pub i32);

code!(OutState);

/// Producing the Pascal program.
pub struct Output {
    /// Assembled characters.
    ///
    /// §94
    pub out_buf: Box<[u8]>,
    /// First available place in [`out_buf`].
    ///
    /// §94
    ///
    /// [`out_buf`]: field@crate::output::Output::out_buf
    pub out_ptr: i32,
    /// Last breaking place in [`out_buf`].
    ///
    /// §94
    ///
    /// [`out_buf`]: field@crate::output::Output::out_buf
    pub break_ptr: i32,
    /// Last semicolon breaking place in [`out_buf`].
    ///
    /// §94
    ///
    /// [`out_buf`]: field@crate::output::Output::out_buf
    pub semi_ptr: i32,
    /// Current status of partial output.
    ///
    /// §95
    pub out_state: OutState,
    /// Pending values.
    ///
    /// §95
    pub out_val: i32,
    /// Pending values.
    ///
    /// §95
    pub out_app: i32,
    /// Sign to use if appending `out_val>=0`.
    ///
    /// §95
    pub out_sign: i32,
    /// Sign to use if appending a zero.
    ///
    /// §95
    pub last_sign: i32,
    /// A contribution to [`out_buf`].
    ///
    /// §100
    ///
    /// [`out_buf`]: field@crate::output::Output::out_buf
    pub out_contrib: Box<[u8]>,
}

impl Default for Output {
    fn default() -> Self {
        Output {
            out_buf: boxed(145),
            out_ptr: 0,
            break_ptr: 0,
            semi_ptr: 0,
            out_state: OutState(0),
            out_val: 0,
            out_app: 0,
            out_sign: 0,
            last_sign: 0,
            out_contrib: boxed(72),
        }
    }
}

impl Output {
    /// Puts `v` into buffer, assumes `v>=0`.
    ///
    /// Another simple and useful routine appends the decimal equivalent of
    /// a nonnegative integer to the output buffer.
    ///
    /// §99
    pub fn app_val(&mut self, mut v: i32) {
        let mut k: i32 = 0;
        k = OUT_BUF_SIZE;
        loop {
            self.out_buf[k as usize] = (v % 10) as u8;
            v = v / 10;
            k -= 1;
            if v == 0 {
                break;
            }
        };
        loop {
            k += 1;
            self.out_buf[self.out_ptr as usize] = (self.out_buf[k as usize] as i32 + 48)
                as u8;
            self.out_ptr += 1;
            if k == OUT_BUF_SIZE {
                break;
            }
        };
    }

    /// The following routine is called with `v=±1` when a plus or minus sign is
    /// appended to the output. It extends Pascal to allow repeated signs
    /// (e.g., ‘`--`’ is equivalent to ‘`+`’), rather than to give an error message.
    /// The signs following ‘`E`’ in real constants are treated as part of a fraction,
    /// so they are not seen by this routine.
    ///
    /// §106
    pub fn send_sign(&mut self, mut v: i32) {
        match self.out_state {
            SIGN | SIGN_VAL_SIGN => {
                self.out_app *= v;
            }
            SIGN_VAL => {
                self.out_app = v;
                self.out_state = SIGN_VAL_SIGN;
            }
            SIGN_VAL_VAL => {
                self.out_val += self.out_app;
                self.out_app = v;
                self.out_state = SIGN_VAL_SIGN;
            }
            _ => {
                self.break_ptr = self.out_ptr;
                self.out_app = v;
                self.out_state = SIGN;
            }
        };
        self.last_sign = self.out_app;
    }
}

/// # Producing the Pascal program
///
/// See [`output`](crate::output).
impl Tangle {
    /// Writes one line to output file.
    ///
    /// Here is a routine that is invoked when `out_ptr>line_length`
    /// or when it is time to flush out the final line. The `flush_buffer` procedure
    /// often writes out the line up to the current [`break_ptr`] position, then moves the
    /// remaining information to the front of [`out_buf`]. However, it prefers to
    /// write only up to [`semi_ptr`], if the residual line won’t be too long.
    ///
    /// §97
    ///
    /// [`break_ptr`]: field@crate::output::Output::break_ptr
    /// [`out_buf`]: field@crate::output::Output::out_buf
    /// [`semi_ptr`]: field@crate::output::Output::semi_ptr
    pub fn flush_buffer(&mut self) {
        let mut k: i32 = 0;
        let mut b: i32 = 0;
        b = self.output.break_ptr;
        if self.output.semi_ptr != 0
            && self.output.out_ptr - self.output.semi_ptr <= LINE_LENGTH
        {
            self.output.break_ptr = self.output.semi_ptr;
        }
        for i0 in 1..=self.output.break_ptr {
            k = i0;
            self.files
                .pascal_file
                .write_char(
                    self
                        .chars
                        .xchr[self.output.out_buf[(k - 1) as usize] as i32 as usize],
                );
        }
        self.files.pascal_file.write_ln();
        self.input.line += 1;
        if self.input.line % 100 == 0 {
            self.files.term_out.write_char(b'.');
            if self.input.line % 500 == 0 {
                self.files.term_out.write_int(self.input.line, 1);
            }
            self.files.term_out.flush();
        }
        if self.output.break_ptr < self.output.out_ptr {
            if self.output.out_buf[self.output.break_ptr as usize] as i32 == 32 {
                self.output.break_ptr += 1;
                if self.output.break_ptr > b {
                    b = self.output.break_ptr;
                }
            }
            for i1 in self.output.break_ptr..=self.output.out_ptr - 1 {
                k = i1;
                self.output.out_buf[(k - self.output.break_ptr) as usize] = self
                    .output
                    .out_buf[k as usize] as i32 as u8;
            }
        }
        self.output.out_ptr -= self.output.break_ptr;
        self.output.break_ptr = b - self.output.break_ptr;
        self.output.semi_ptr = 0;
        if self.output.out_ptr > LINE_LENGTH {
            self.files.term_out.write_ln();
            self.files.term_out.write_text(b"! Long line must be truncated");
            self.error();
            self.output.out_ptr = LINE_LENGTH;
        }
    }

    /// Outputs `v` of type `t`.
    ///
    /// A slightly subtle point in the following code is that the user may ask
    /// for a [`join`] operation (i.e., `@&`) following whatever is being sent
    /// out.  We will see later that [`join`] is implemented in part by calling
    /// `send_out(frac,0)`.
    ///
    /// §101
    ///
    /// [`join`]: crate::tokens::JOIN
    pub fn send_out(&mut self, mut t: i32, mut v: i32) {
        let mut k: i32 = 0;
        'l20_loop: loop {
            match self.output.out_state {
                NUM_OR_ID => {
                    if t != FRAC {
                        self.output.break_ptr = self.output.out_ptr;
                        if t == IDENT {
                            self.output.out_buf[self.output.out_ptr as usize] = 32;
                            self.output.out_ptr += 1;
                        }
                    }
                }
                SIGN => {
                    self.output.out_buf[self.output.out_ptr as usize] = (44
                        - self.output.out_app) as u8;
                    self.output.out_ptr += 1;
                    if self.output.out_ptr > LINE_LENGTH {
                        self.flush_buffer();
                    }
                    self.output.break_ptr = self.output.out_ptr;
                }
                SIGN_VAL | SIGN_VAL_SIGN => {
                    if self.output.out_val < 0
                        || self.output.out_val == 0 && self.output.last_sign < 0
                    {
                        self.output.out_buf[self.output.out_ptr as usize] = 45;
                        self.output.out_ptr += 1;
                    } else if self.output.out_sign > 0 {
                        self.output.out_buf[self.output.out_ptr as usize] = self
                            .output
                            .out_sign as u8;
                        self.output.out_ptr += 1;
                    }
                    self.output.app_val((self.output.out_val).abs());
                    if self.output.out_ptr > LINE_LENGTH {
                        self.flush_buffer();
                    }
                    self.output.out_state = OutState(self.output.out_state.0 - 2);
                    continue 'l20_loop;
                }
                SIGN_VAL_VAL => {
                    if t == FRAC
                        || (t == IDENT && v == 3
                            && (self.output.out_contrib[0] as i32 == 68
                                && self.output.out_contrib[1] as i32 == 73
                                && self.output.out_contrib[2] as i32 == 86
                                || self.output.out_contrib[0] as i32 == 77
                                    && self.output.out_contrib[1] as i32 == 79
                                    && self.output.out_contrib[2] as i32 == 68)
                            || t == MISC && (v == 42 || v == 47))
                    {
                        if self.output.out_val < 0
                            || self.output.out_val == 0 && self.output.last_sign < 0
                        {
                            self.output.out_buf[self.output.out_ptr as usize] = 45;
                            self.output.out_ptr += 1;
                        } else if self.output.out_sign > 0 {
                            self.output.out_buf[self.output.out_ptr as usize] = self
                                .output
                                .out_sign as u8;
                            self.output.out_ptr += 1;
                        }
                        self.output.app_val((self.output.out_val).abs());
                        if self.output.out_ptr > LINE_LENGTH {
                            self.flush_buffer();
                        }
                        self.output.out_sign = 43;
                        self.output.out_val = self.output.out_app;
                    } else {
                        self.output.out_val += self.output.out_app;
                    };
                    self.output.out_state = SIGN_VAL;
                    continue 'l20_loop;
                }
                OutState(MISC) => {
                    if t != FRAC {
                        self.output.break_ptr = self.output.out_ptr;
                    }
                }
                _ => {}
            };
            if t != MISC {
                for i0 in 1..=v {
                    k = i0;
                    self.output.out_buf[self.output.out_ptr as usize] = self
                        .output
                        .out_contrib[(k - 1) as usize] as i32 as u8;
                    self.output.out_ptr += 1;
                }
            } else {
                self.output.out_buf[self.output.out_ptr as usize] = v as u8;
                self.output.out_ptr += 1;
            };
            if self.output.out_ptr > LINE_LENGTH {
                self.flush_buffer();
            }
            if t == MISC && (v == 59 || v == 125) {
                self.output.semi_ptr = self.output.out_ptr;
                self.output.break_ptr = self.output.out_ptr;
            }
            if t >= IDENT {
                self.output.out_state = NUM_OR_ID;
            } else {
                self.output.out_state = OutState(MISC);
            };
            break 'l20_loop;
        };
    }

    /// Output the (signed) value `v`.
    ///
    /// When a (signed) integer value is to be output, we call `send_val`.
    ///
    /// §107
    pub fn send_val(&mut self, mut v: i32) {
        'l666: {
            match self.output.out_state {
                NUM_OR_ID => {
                    if self.output.out_ptr == self.output.break_ptr + 3
                        || self.output.out_ptr == self.output.break_ptr + 4
                            && self.output.out_buf[self.output.break_ptr as usize] as i32
                                == 32
                    {
                        if self.output.out_buf[(self.output.out_ptr - 3) as usize] as i32
                            == 68
                            && self.output.out_buf[(self.output.out_ptr - 2) as usize]
                                as i32 == 73
                            && self.output.out_buf[(self.output.out_ptr - 1) as usize]
                                as i32 == 86
                            || self.output.out_buf[(self.output.out_ptr - 3) as usize]
                                as i32 == 77
                                && self.output.out_buf[(self.output.out_ptr - 2) as usize]
                                    as i32 == 79
                                && self.output.out_buf[(self.output.out_ptr - 1) as usize]
                                    as i32 == 68
                        {
                            break 'l666;
                        }
                    }
                    self.output.out_sign = 32;
                    self.output.out_state = SIGN_VAL;
                    self.output.out_val = v;
                    self.output.break_ptr = self.output.out_ptr;
                    self.output.last_sign = 1;
                }
                OutState(MISC) => {
                    if self.output.out_ptr == self.output.break_ptr + 1
                        && (self.output.out_buf[self.output.break_ptr as usize] as i32
                            == 42
                            || self.output.out_buf[self.output.break_ptr as usize] as i32
                                == 47)
                    {
                        break 'l666;
                    }
                    self.output.out_sign = 0;
                    self.output.out_state = SIGN_VAL;
                    self.output.out_val = v;
                    self.output.break_ptr = self.output.out_ptr;
                    self.output.last_sign = 1;
                }
                SIGN => {
                    self.output.out_sign = 43;
                    self.output.out_state = SIGN_VAL;
                    self.output.out_val = self.output.out_app * v;
                }
                SIGN_VAL => {
                    self.output.out_state = SIGN_VAL_VAL;
                    self.output.out_app = v;
                    self.files.term_out.write_ln();
                    self.files
                        .term_out
                        .write_text(
                            b"! Two numbers occurred without a sign between them",
                        );
                    self.error();
                }
                SIGN_VAL_SIGN => {
                    self.output.out_state = SIGN_VAL_VAL;
                    self.output.out_app *= v;
                }
                SIGN_VAL_VAL => {
                    self.output.out_val += self.output.out_app;
                    self.output.out_app = v;
                    self.files.term_out.write_ln();
                    self.files
                        .term_out
                        .write_text(
                            b"! Two numbers occurred without a sign between them",
                        );
                    self.error();
                }
                _ => {
                    break 'l666;
                }
            };
            return;
        };
        if v >= 0 {
            if self.output.out_state == NUM_OR_ID {
                self.output.break_ptr = self.output.out_ptr;
                self.output.out_buf[self.output.out_ptr as usize] = 32;
                self.output.out_ptr += 1;
            }
            self.output.app_val(v);
            if self.output.out_ptr > LINE_LENGTH {
                self.flush_buffer();
            }
            self.output.out_state = NUM_OR_ID;
        } else {
            self.output.out_buf[self.output.out_ptr as usize] = 40;
            self.output.out_ptr += 1;
            self.output.out_buf[self.output.out_ptr as usize] = 45;
            self.output.out_ptr += 1;
            self.output.app_val(-v);
            self.output.out_buf[self.output.out_ptr as usize] = 41;
            self.output.out_ptr += 1;
            if self.output.out_ptr > LINE_LENGTH {
                self.flush_buffer();
            }
            self.output.out_state = OutState(MISC);
        };
    }

    /// A many-way switch is used to send the output:
    ///
    /// §113
    pub fn send_the_output(&mut self) -> Result<(), Exit> {
        let mut cur_char: i32 = 0;
        let mut k: i32 = 0;
        let mut j: i32 = 0;
        let mut w: i32 = 0;
        let mut n: i32 = 0;
        while self.stacks.stack_ptr > 0 {
            'l22: {
                cur_char = self.get_output()?;
                'l21_loop: loop {
                    'l2: {
                        match cur_char {
                            0 => {}
                            65 | 66 | 67 | 68 | 69 | 70 | 71 | 72 | 73 | 74 | 75 | 76
                            | 77 | 78 | 79 | 80 | 81 | 82 | 83 | 84 | 85 | 86 | 87 | 88
                            | 89 | 90 => {
                                self.output.out_contrib[0] = cur_char as u8;
                                self.send_out(IDENT, 1);
                            }
                            97 | 98 | 99 | 100 | 101 | 102 | 103 | 104 | 105 | 106 | 107
                            | 108 | 109 | 110 | 111 | 112 | 113 | 114 | 115 | 116 | 117
                            | 118 | 119 | 120 | 121 | 122 => {
                                self.output.out_contrib[0] = (cur_char - 32) as u8;
                                self.send_out(IDENT, 1);
                            }
                            IDENTIFIER => {
                                k = 0;
                                j = self.names.byte_start[self.stacks.cur_val as usize]
                                    as i32;
                                w = self.stacks.cur_val % WW;
                                while k < MAX_ID_LENGTH
                                    && j
                                        < self.names.byte_start[(self.stacks.cur_val + WW) as usize]
                                            as i32
                                {
                                    k += 1;
                                    self.output.out_contrib[(k - 1) as usize] = self
                                        .names
                                        .byte_mem[w as usize][j as usize] as i32 as u8;
                                    j += 1;
                                    if self.output.out_contrib[(k - 1) as usize] as i32 >= 97 {
                                        self.output.out_contrib[(k - 1) as usize] = (self
                                            .output
                                            .out_contrib[(k - 1) as usize] as i32 - 32) as u8;
                                    } else if self.output.out_contrib[(k - 1) as usize] as i32
                                        == 95
                                    {
                                        k -= 1;
                                    }
                                }
                                self.send_out(IDENT, k);
                            }
                            48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 => {
                                n = 0;
                                loop {
                                    cur_char -= 48;
                                    if n >= 214748364 {
                                        self.files.term_out.write_ln();
                                        self.files.term_out.write_text(b"! Constant too big");
                                        self.error();
                                    } else {
                                        n = 10 * n + cur_char;
                                    };
                                    cur_char = self.get_output()?;
                                    if cur_char > 57 || cur_char < 48 {
                                        break;
                                    }
                                };
                                self.send_val(n);
                                k = 0;
                                if cur_char == 101 {
                                    cur_char = 69;
                                }
                                if cur_char == 69 {
                                    break 'l2;
                                } else {
                                    continue 'l21_loop;
                                };
                            }
                            CHECK_SUM => {
                                self.send_val(self.names.pool_check_sum);
                            }
                            OCTAL => {
                                n = 0;
                                cur_char = 48;
                                loop {
                                    cur_char -= 48;
                                    if n >= 268435456 {
                                        self.files.term_out.write_ln();
                                        self.files.term_out.write_text(b"! Constant too big");
                                        self.error();
                                    } else {
                                        n = 8 * n + cur_char;
                                    };
                                    cur_char = self.get_output()?;
                                    if cur_char > 55 || cur_char < 48 {
                                        break;
                                    }
                                };
                                self.send_val(n);
                                continue 'l21_loop;
                            }
                            HEX => {
                                n = 0;
                                cur_char = 48;
                                loop {
                                    if cur_char >= 65 {
                                        cur_char -= 55;
                                    } else {
                                        cur_char -= 48;
                                    };
                                    if n >= 134217728 {
                                        self.files.term_out.write_ln();
                                        self.files.term_out.write_text(b"! Constant too big");
                                        self.error();
                                    } else {
                                        n = 16 * n + cur_char;
                                    };
                                    cur_char = self.get_output()?;
                                    if cur_char > 70 || cur_char < 48
                                        || cur_char > 57 && cur_char < 65
                                    {
                                        break;
                                    }
                                };
                                self.send_val(n);
                                continue 'l21_loop;
                            }
                            NUMBER => {
                                self.send_val(self.stacks.cur_val);
                            }
                            46 => {
                                k = 1;
                                self.output.out_contrib[0] = 46;
                                cur_char = self.get_output()?;
                                if cur_char == 46 {
                                    self.output.out_contrib[1] = 46;
                                    self.send_out(STR, 2);
                                } else if cur_char >= 48 && cur_char <= 57 {
                                    break 'l2;
                                } else {
                                    self.send_out(MISC, 46);
                                    continue 'l21_loop;
                                };
                            }
                            43 | 45 => {
                                self.output.send_sign(44 - cur_char);
                            }
                            AND_SIGN => {
                                self.output.out_contrib[0] = 65;
                                self.output.out_contrib[1] = 78;
                                self.output.out_contrib[2] = 68;
                                self.send_out(IDENT, 3);
                            }
                            NOT_SIGN => {
                                self.output.out_contrib[0] = 78;
                                self.output.out_contrib[1] = 79;
                                self.output.out_contrib[2] = 84;
                                self.send_out(IDENT, 3);
                            }
                            SET_ELEMENT_SIGN => {
                                self.output.out_contrib[0] = 73;
                                self.output.out_contrib[1] = 78;
                                self.send_out(IDENT, 2);
                            }
                            OR_SIGN => {
                                self.output.out_contrib[0] = 79;
                                self.output.out_contrib[1] = 82;
                                self.send_out(IDENT, 2);
                            }
                            LEFT_ARROW => {
                                self.output.out_contrib[0] = 58;
                                self.output.out_contrib[1] = 61;
                                self.send_out(STR, 2);
                            }
                            NOT_EQUAL => {
                                self.output.out_contrib[0] = 60;
                                self.output.out_contrib[1] = 62;
                                self.send_out(STR, 2);
                            }
                            LESS_OR_EQUAL => {
                                self.output.out_contrib[0] = 60;
                                self.output.out_contrib[1] = 61;
                                self.send_out(STR, 2);
                            }
                            GREATER_OR_EQUAL => {
                                self.output.out_contrib[0] = 62;
                                self.output.out_contrib[1] = 61;
                                self.send_out(STR, 2);
                            }
                            EQUIVALENCE_SIGN => {
                                self.output.out_contrib[0] = 61;
                                self.output.out_contrib[1] = 61;
                                self.send_out(STR, 2);
                            }
                            DOUBLE_DOT => {
                                self.output.out_contrib[0] = 46;
                                self.output.out_contrib[1] = 46;
                                self.send_out(STR, 2);
                            }
                            39 => {
                                k = 1;
                                self.output.out_contrib[0] = 39;
                                loop {
                                    if k < LINE_LENGTH {
                                        k += 1;
                                    }
                                    self.output.out_contrib[(k - 1) as usize] = self
                                        .get_output()? as u8;
                                    if self.output.out_contrib[(k - 1) as usize] as i32 == 39
                                        || self.stacks.stack_ptr == 0
                                    {
                                        break;
                                    }
                                };
                                if k == LINE_LENGTH {
                                    self.files.term_out.write_ln();
                                    self.files.term_out.write_text(b"! String too long");
                                    self.error();
                                }
                                self.send_out(STR, k);
                                cur_char = self.get_output()?;
                                if cur_char == 39 {
                                    self.output.out_state = UNBREAKABLE;
                                }
                                continue 'l21_loop;
                            }
                            33 | 34 | 35 | 36 | 37 | 38 | 40 | 41 | 42 | 44 | 47 | 58
                            | 59 | 60 | 61 | 62 | 63 | 64 | 91 | 92 | 93 | 94 | 95 | 96
                            | 123 | 124 => {
                                self.send_out(MISC, cur_char);
                            }
                            BEGIN_COMMENT => {
                                if self.stacks.brace_level == 0 {
                                    self.send_out(MISC, 123);
                                } else {
                                    self.send_out(MISC, 91);
                                };
                                self.stacks.brace_level += 1;
                            }
                            END_COMMENT => {
                                if self.stacks.brace_level > 0 {
                                    self.stacks.brace_level -= 1;
                                    if self.stacks.brace_level == 0 {
                                        self.send_out(MISC, 125);
                                    } else {
                                        self.send_out(MISC, 93);
                                    };
                                } else {
                                    self.files.term_out.write_ln();
                                    self.files.term_out.write_text(b"! Extra @}");
                                    self.error();
                                };
                            }
                            MODULE_NUMBER => {
                                k = 2;
                                if self.stacks.brace_level == 0 {
                                    self.output.out_contrib[0] = 123;
                                } else {
                                    self.output.out_contrib[0] = 91;
                                };
                                if self.stacks.cur_val < 0 {
                                    self.output.out_contrib[(k - 1) as usize] = 58;
                                    self.stacks.cur_val = -self.stacks.cur_val;
                                    k += 1;
                                }
                                n = 10;
                                while self.stacks.cur_val >= n {
                                    n = 10 * n;
                                }
                                loop {
                                    n = n / 10;
                                    self.output.out_contrib[(k - 1) as usize] = (48
                                        + self.stacks.cur_val / n) as u8;
                                    self.stacks.cur_val = self.stacks.cur_val % n;
                                    k += 1;
                                    if n == 1 {
                                        break;
                                    }
                                };
                                if self.output.out_contrib[1] as i32 != 58 {
                                    self.output.out_contrib[(k - 1) as usize] = 58;
                                    k += 1;
                                }
                                if self.stacks.brace_level == 0 {
                                    self.output.out_contrib[(k - 1) as usize] = 125;
                                } else {
                                    self.output.out_contrib[(k - 1) as usize] = 93;
                                };
                                self.send_out(STR, k);
                            }
                            JOIN => {
                                self.send_out(FRAC, 0);
                                self.output.out_state = UNBREAKABLE;
                            }
                            VERBATIM => {
                                k = 0;
                                loop {
                                    if k < LINE_LENGTH {
                                        k += 1;
                                    }
                                    self.output.out_contrib[(k - 1) as usize] = self
                                        .get_output()? as u8;
                                    if self.output.out_contrib[(k - 1) as usize] as i32
                                        == VERBATIM || self.stacks.stack_ptr == 0
                                    {
                                        break;
                                    }
                                };
                                if k == LINE_LENGTH {
                                    self.files.term_out.write_ln();
                                    self.files
                                        .term_out
                                        .write_text(b"! Verbatim string too long");
                                    self.error();
                                }
                                self.send_out(STR, k - 1);
                            }
                            FORCE_LINE => {
                                self.send_out(STR, 0);
                                while self.output.out_ptr > 0 {
                                    if self.output.out_ptr <= LINE_LENGTH {
                                        self.output.break_ptr = self.output.out_ptr;
                                    }
                                    self.flush_buffer();
                                }
                                self.output.out_state = OutState(MISC);
                            }
                            _ => {
                                self.files.term_out.write_ln();
                                self.files
                                    .term_out
                                    .write_text(b"! Can't output ASCII code ");
                                self.files.term_out.write_int(cur_char, 1);
                                self.error();
                            }
                        };
                        break 'l22;
                    };
                    loop {
                        if k < LINE_LENGTH {
                            k += 1;
                        }
                        self.output.out_contrib[(k - 1) as usize] = cur_char as u8;
                        cur_char = self.get_output()?;
                        if self.output.out_contrib[(k - 1) as usize] as i32 == 69
                            && (cur_char == 43 || cur_char == 45)
                        {
                            if k < LINE_LENGTH {
                                k += 1;
                            }
                            self.output.out_contrib[(k - 1) as usize] = cur_char as u8;
                            cur_char = self.get_output()?;
                        } else if cur_char == 101 {
                            cur_char = 69;
                        }
                        if cur_char != 69 && (cur_char < 48 || cur_char > 57) {
                            break;
                        }
                    };
                    if k == LINE_LENGTH {
                        self.files.term_out.write_ln();
                        self.files.term_out.write_text(b"! Fraction too long");
                        self.error();
                    }
                    self.send_out(FRAC, k);
                    continue 'l21_loop;
                };
            };
        }
        Ok(())
    }
}
