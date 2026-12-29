//! Part 10: Producing the output
//!
//! # §94
//!
//! The `get_output` routine above handles most of the complexity of output
//! generation, but there are two further considerations that have a nontrivial
//! effect on `TANGLE`’s algorithms.
//!
//! First, we want to make sure that the output is broken into lines not
//! exceeding `line_length` characters per line, where these breaks occur at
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
//! `out_buf` contains characters that have been generated but not yet output,
//! and there are three pointers into this array. One of these, `out_ptr`, is
//! the number of characters currently in the buffer, and we will have
//! `1<=out_ptr<=line_length` most of the time. The second is `break_ptr`,
//! which is the largest value `<=out_ptr` such that we are definitely entitled
//! to end a line by outputting the characters `out_buf[1..(break_ptr-1)]`;
//! we will always have `break_ptr<=line_length`. Finally, `semi_ptr` is either
//! zero or the largest known value of a legal break after a semicolon or comment
//! on the current line; we will always have `semi_ptr<=break_ptr`.
//!
//! # §95
//!
//! Besides having those three pointers,
//! the output process is in one of several states:
//!
//! - `num_or_id` means that the last item in the buffer is a number or
//! identifier, hence a blank space or line break must be inserted if the next
//! item is also a number or identifier.
//!
//! - `unbreakable` means that the last item in the buffer was followed
//! by the `@&` operation that inhibits spaces between it and the next item.
//!
//! - `sign` means that the last item in the buffer is to be followed
//! by `+` or `-`, depending on whether `out_app` is positive or negative.
//!
//! - `sign_val` means that the decimal equivalent of
//! `|out_val|` should be appended to the buffer. If `out_val<0`,
//! or if `out_val=0` and `last_sign<0`, the number should be preceded by a minus
//! sign. Otherwise it should be preceded by the character `out_sign` unless
//! `out_sign=0`; the `out_sign` variable is either 0 or `" "` or `"+"`.
//!
//! - `sign_val_sign` is like `sign_val`, but also append `+` or `-`
//! afterwards, depending on whether `out_app` is positive or negative.
//!
//! - `sign_val_val` is like `sign_val`, but also append the decimal
//! equivalent of `out_app` including its sign, using `last_sign` in case
//! `out_app=0`.
//!
//! - `misc` means none of the above.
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
//! `last_sign` is needed to associate the proper sign with an output of zero.
//!
//! In states `num_or_id`, `unbreakable`, and `misc` the last item in the buffer
//! lies between `break_ptr` and `out_ptr-1`, inclusive; in the other states we
//! have `break_ptr=out_ptr`.
//!
//! The numeric values assigned to `num_or_id`, etc., have been chosen to
//! shorten some of the program logic; for example, the program makes use of
//! the fact that `sign+2=sign_val_sign`.
//!
//! # §96
//!
//! During the output process, `line` will equal the number of the next line
//! to be output.
//!
//! # §100
//!
//! The output states are kept up to date by the output routines, which are
//! called `send_out`, `send_val`, and `send_sign`. The `send_out` procedure
//! has two parameters: `t` tells the type of information being sent and
//! `v` contains the information proper. Some information may also be passed
//! in the array `out_contrib`.
//!
//! - If `t=misc` then `v` is a character to be output.
//!
//! - If `t=str` then `v` is the length of a string or something like ‘`<>`’
//! in `out_contrib`.
//!
//! - If `t=ident` then `v` is the length of an identifier in `out_contrib`.
//!
//! - If `t=frac` then `v` is the length of a fraction and/or exponent in
//! `out_contrib`.
//!
//! # §102
//!
//! Here is where the buffer states for signs and values collapse into simpler
//! states, because we are about to append something that doesn’t combine with
//! the previous integer constants.
//!
//! We use an ASCII-code trick: Since `","-1="+"` and `","+1="-"`, we have
//! `","-c=`, when `|c|=1`.
use super::*;
/// `send_out` code for a fraction.
///
/// §100
pub const FRAC: i32 = 3;
/// `send_out` code for an identifier.
///
/// §100
pub const IDENT: i32 = 2;
/// State associated with special characters.
///
/// §95
pub const MISC: i32 = 0;
/// State associated with numbers and identifiers.
///
/// §95
pub const NUM_OR_ID: i32 = 1;
/// State associated with pending `+` or `-`.
///
/// §95
pub const SIGN: i32 = 2;
/// State associated with pending sign and value.
///
/// §95
pub const SIGN_VAL: i32 = 3;
/// `sign_val` followed by another pending sign.
///
/// §95
pub const SIGN_VAL_SIGN: i32 = 4;
/// `sign_val` followed by another pending value.
///
/// §95
pub const SIGN_VAL_VAL: i32 = 5;
/// `send_out` code for a string.
///
/// §100
pub const STR: i32 = 1;
/// State associated with `@&`.
///
/// §95
pub const UNBREAKABLE: i32 = 6;
impl Tangle {
    /// Writes one line to output file.
    ///
    /// Here is a routine that is invoked when `out_ptr>line_length`
    /// or when it is time to flush out the final line. The `flush_buffer` procedure
    /// often writes out the line up to the current `break_ptr` position, then moves the
    /// remaining information to the front of `out_buf`. However, it prefers to
    /// write only up to `semi_ptr`, if the residual line won’t be too long.
    ///
    /// §97
    pub fn flush_buffer(&mut self) {
        let mut k: i32 = 0;
        let mut b: i32 = 0;
        b = self.break_ptr;
        if self.semi_ptr != 0 && self.out_ptr - self.semi_ptr <= LINE_LENGTH {
            self.break_ptr = self.semi_ptr;
        }
        for i0 in 1..=self.break_ptr {
            k = i0;
            self.pascal_file
                .write_char(
                    self.xchr[self.out_buf[(k - 1) as usize] as i32 as usize],
                );
        }
        self.pascal_file.write_ln();
        self.line += 1;
        if self.line % 100 == 0 {
            self.term_out.write_char(b'.');
            if self.line % 500 == 0 {
                self.term_out.write_int(self.line, 1);
            }
            self.term_out.flush();
        }
        if self.break_ptr < self.out_ptr {
            if self.out_buf[self.break_ptr as usize] as i32 == 32 {
                self.break_ptr += 1;
                if self.break_ptr > b {
                    b = self.break_ptr;
                }
            }
            for i1 in self.break_ptr..=self.out_ptr - 1 {
                k = i1;
                self.out_buf[(k - self.break_ptr) as usize] = self
                    .out_buf[k as usize] as i32 as u8;
            }
        }
        self.out_ptr -= self.break_ptr;
        self.break_ptr = b - self.break_ptr;
        self.semi_ptr = 0;
        if self.out_ptr > LINE_LENGTH {
            self.term_out.write_ln();
            self.term_out.write_text(b"! Long line must be truncated");
            self.error();
            self.out_ptr = LINE_LENGTH;
        }
    }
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
            self.out_buf[self.out_ptr as usize] = (self.out_buf[k as usize] as i32
                + 48) as u8;
            self.out_ptr += 1;
            if k == OUT_BUF_SIZE {
                break;
            }
        };
    }
    /// Outputs `v` of type `t`.
    ///
    /// A slightly subtle point in the following code is that the user may ask
    /// for a `join` operation (i.e., `@&`) following whatever is being sent
    /// out.  We will see later that `join` is implemented in part by calling
    /// `send_out(frac,0)`.
    ///
    /// §101
    pub fn send_out(&mut self, mut t: i32, mut v: i32) {
        let mut k: i32 = 0;
        'l20_loop: loop {
            match self.out_state {
                NUM_OR_ID => {
                    if t != FRAC {
                        self.break_ptr = self.out_ptr;
                        if t == IDENT {
                            self.out_buf[self.out_ptr as usize] = 32;
                            self.out_ptr += 1;
                        }
                    }
                }
                SIGN => {
                    self.out_buf[self.out_ptr as usize] = (44 - self.out_app) as u8;
                    self.out_ptr += 1;
                    if self.out_ptr > LINE_LENGTH {
                        self.flush_buffer();
                    }
                    self.break_ptr = self.out_ptr;
                }
                SIGN_VAL | SIGN_VAL_SIGN => {
                    if self.out_val < 0 || self.out_val == 0 && self.last_sign < 0 {
                        self.out_buf[self.out_ptr as usize] = 45;
                        self.out_ptr += 1;
                    } else if self.out_sign > 0 {
                        self.out_buf[self.out_ptr as usize] = self.out_sign as u8;
                        self.out_ptr += 1;
                    }
                    self.app_val((self.out_val).abs());
                    if self.out_ptr > LINE_LENGTH {
                        self.flush_buffer();
                    }
                    self.out_state -= 2;
                    continue 'l20_loop;
                }
                SIGN_VAL_VAL => {
                    if t == FRAC
                        || (t == IDENT && v == 3
                            && (self.out_contrib[0] as i32 == 68
                                && self.out_contrib[1] as i32 == 73
                                && self.out_contrib[2] as i32 == 86
                                || self.out_contrib[0] as i32 == 77
                                    && self.out_contrib[1] as i32 == 79
                                    && self.out_contrib[2] as i32 == 68)
                            || t == MISC && (v == 42 || v == 47))
                    {
                        if self.out_val < 0
                            || self.out_val == 0 && self.last_sign < 0
                        {
                            self.out_buf[self.out_ptr as usize] = 45;
                            self.out_ptr += 1;
                        } else if self.out_sign > 0 {
                            self.out_buf[self.out_ptr as usize] = self.out_sign as u8;
                            self.out_ptr += 1;
                        }
                        self.app_val((self.out_val).abs());
                        if self.out_ptr > LINE_LENGTH {
                            self.flush_buffer();
                        }
                        self.out_sign = 43;
                        self.out_val = self.out_app;
                    } else {
                        self.out_val += self.out_app;
                    };
                    self.out_state = SIGN_VAL;
                    continue 'l20_loop;
                }
                MISC => {
                    if t != FRAC {
                        self.break_ptr = self.out_ptr;
                    }
                }
                _ => {}
            };
            if t != MISC {
                for i0 in 1..=v {
                    k = i0;
                    self.out_buf[self.out_ptr as usize] = self
                        .out_contrib[(k - 1) as usize] as i32 as u8;
                    self.out_ptr += 1;
                }
            } else {
                self.out_buf[self.out_ptr as usize] = v as u8;
                self.out_ptr += 1;
            };
            if self.out_ptr > LINE_LENGTH {
                self.flush_buffer();
            }
            if t == MISC && (v == 59 || v == 125) {
                self.semi_ptr = self.out_ptr;
                self.break_ptr = self.out_ptr;
            }
            if t >= IDENT {
                self.out_state = NUM_OR_ID;
            } else {
                self.out_state = MISC;
            };
            break 'l20_loop;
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
    /// Output the (signed) value `v`.
    ///
    /// When a (signed) integer value is to be output, we call `send_val`.
    ///
    /// §107
    pub fn send_val(&mut self, mut v: i32) {
        'l666: {
            match self.out_state {
                NUM_OR_ID => {
                    if self.out_ptr == self.break_ptr + 3
                        || self.out_ptr == self.break_ptr + 4
                            && self.out_buf[self.break_ptr as usize] as i32 == 32
                    {
                        if self.out_buf[(self.out_ptr - 3) as usize] as i32 == 68
                            && self.out_buf[(self.out_ptr - 2) as usize] as i32 == 73
                            && self.out_buf[(self.out_ptr - 1) as usize] as i32 == 86
                            || self.out_buf[(self.out_ptr - 3) as usize] as i32 == 77
                                && self.out_buf[(self.out_ptr - 2) as usize] as i32 == 79
                                && self.out_buf[(self.out_ptr - 1) as usize] as i32 == 68
                        {
                            break 'l666;
                        }
                    }
                    self.out_sign = 32;
                    self.out_state = SIGN_VAL;
                    self.out_val = v;
                    self.break_ptr = self.out_ptr;
                    self.last_sign = 1;
                }
                MISC => {
                    if self.out_ptr == self.break_ptr + 1
                        && (self.out_buf[self.break_ptr as usize] as i32 == 42
                            || self.out_buf[self.break_ptr as usize] as i32 == 47)
                    {
                        break 'l666;
                    }
                    self.out_sign = 0;
                    self.out_state = SIGN_VAL;
                    self.out_val = v;
                    self.break_ptr = self.out_ptr;
                    self.last_sign = 1;
                }
                SIGN => {
                    self.out_sign = 43;
                    self.out_state = SIGN_VAL;
                    self.out_val = self.out_app * v;
                }
                SIGN_VAL => {
                    self.out_state = SIGN_VAL_VAL;
                    self.out_app = v;
                    self.term_out.write_ln();
                    self.term_out
                        .write_text(
                            b"! Two numbers occurred without a sign between them",
                        );
                    self.error();
                }
                SIGN_VAL_SIGN => {
                    self.out_state = SIGN_VAL_VAL;
                    self.out_app *= v;
                }
                SIGN_VAL_VAL => {
                    self.out_val += self.out_app;
                    self.out_app = v;
                    self.term_out.write_ln();
                    self.term_out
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
            if self.out_state == NUM_OR_ID {
                self.break_ptr = self.out_ptr;
                self.out_buf[self.out_ptr as usize] = 32;
                self.out_ptr += 1;
            }
            self.app_val(v);
            if self.out_ptr > LINE_LENGTH {
                self.flush_buffer();
            }
            self.out_state = NUM_OR_ID;
        } else {
            self.out_buf[self.out_ptr as usize] = 40;
            self.out_ptr += 1;
            self.out_buf[self.out_ptr as usize] = 45;
            self.out_ptr += 1;
            self.app_val(-v);
            self.out_buf[self.out_ptr as usize] = 41;
            self.out_ptr += 1;
            if self.out_ptr > LINE_LENGTH {
                self.flush_buffer();
            }
            self.out_state = MISC;
        };
    }
}
