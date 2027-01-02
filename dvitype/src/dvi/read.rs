//! Reading bytes from the DVI and TFM files.
//!
//! # Input from binary files
//!
//! Part 4 of the book, §21 to §28.
//!
//! ## §21
//!
//! We have seen that a `DVI` file is a sequence of 8-bit bytes. The bytes
//! appear physically in what is called a ‘`packed file of 0..255`’
//! in Pascal lingo.
//!
//! Packing is system dependent, and many Pascal systems fail to implement
//! such files in a sensible way (at least, from the viewpoint of producing
//! good production software).  For example, some systems treat all
//! byte-oriented files as text, looking for end-of-line marks and such
//! things. Therefore some system-dependent code is often needed to deal with
//! binary files, even though most of the program in this section of
//! `DVItype` is written in standard Pascal.
//!
//! One common way to solve the problem is to consider files of `integer`
//! numbers, and to convert an integer in the range `-2^31≤x<2^31` to
//! a sequence of four bytes `(a,b,c,d)` using the following code, which
//! avoids the controversial integer division of negative numbers:
//!
//! ~~~text
//! \vbox{\halign{#\hfil\cr
//! |if x>=0 then a:=x div 0o100000000|\cr
//! |else begin x:=(x+0o10000000000)+0o10000000000; a:=x div 0o100000000+128;|\cr
//! \quad|end|\cr
//! |x:=x mod 0o100000000;|\cr
//! |b:=x div 0o200000; x:=x mod 0o200000;|\cr
//! |c:=x div 0o400; d:=x mod 0o400;|\cr}}
//! ~~~
//!
//! The four bytes are then kept in a buffer and output one by one. (On 36-bit
//! computers, an additional division by 16 is necessary at the beginning.
//! Another way to separate an integer into four bytes is to use/abuse
//! Pascal’s variant records, storing an integer and retrieving bytes that are
//! packed in the same place; *caveat implementor!*) It is also desirable
//! in some cases to read a hundred or so integers at a time, maintaining a
//! larger buffer.
//!
//! We shall stick to simple Pascal in this program, for reasons of clarity,
//! even if such simplicity is sometimes unrealistic.
//!
//! ## §22
//!
//! The program deals with two binary file variables: [`dvi_file`] is the main
//! input file that we are translating into symbolic form, and [`tfm_file`] is
//! the current font metric file from which character-width information is
//! being read.
//!
//! ## §24
//!
//! If you looked carefully at the preceding code, you probably asked,
//! “What are [`cur_loc`] and [`cur_name`]?” Good question. They’re global
//! variables: [`cur_loc`] is the number of the byte about to be read next from
//! [`dvi_file`], and [`cur_name`] is a string variable that will be set to the
//! current font metric file name before [`open_tfm_file`] is called.
//!
//! ## §25
//!
//! It turns out to be convenient to read four bytes at a time, when we are
//! inputting from `TFM` files. The input goes into global variables
//! `b0`, `b1`, `b2`, and `b3`, with `b0` getting the first byte and `b3`
//! the fourth.
//!
//! [`cur_loc`]: field@crate::dvi::read::Files::cur_loc
//! [`cur_name`]: field@crate::dvi::read::Files::cur_name
//! [`dvi_file`]: field@crate::dvi::read::Files::dvi_file
//! [`open_tfm_file`]: crate::dvi::read::Files::open_tfm_file
//! [`tfm_file`]: field@crate::dvi::read::Files::tfm_file

use pascal_rt::{PascalFile, boxed, zero};

/// Reading bytes from the DVI and TFM files.
pub struct Files {
    /// The stuff we are `DVI`typing.
    ///
    /// §22
    pub dvi_file: PascalFile<u8>,
    /// A font metric file.
    ///
    /// §22
    pub tfm_file: PascalFile<u8>,
    /// Where we are about to look, in [`dvi_file`].
    ///
    /// §24
    ///
    /// [`dvi_file`]: field@crate::dvi::read::Files::dvi_file
    pub cur_loc: i32,
    /// External name, with no lower case letters.
    ///
    /// §24
    pub cur_name: Box<[u8]>,
    /// Four bytes input at once.
    ///
    /// §25
    pub b0: i32,
    /// Four bytes input at once.
    ///
    /// §25
    pub b1: i32,
    /// Four bytes input at once.
    ///
    /// §25
    pub b2: i32,
    /// Four bytes input at once.
    ///
    /// §25
    pub b3: i32,
}

impl Default for Files {
    fn default() -> Self {
        Files {
            dvi_file: zero(),
            tfm_file: zero(),
            cur_loc: 0,
            cur_name: boxed(50),
            b0: 0,
            b1: 0,
            b2: 0,
            b3: 0,
        }
    }
}

impl Files {
    /// Prepares to read packed bytes in [`dvi_file`].
    ///
    /// To prepare these files for input, we `reset` them. An extension of
    /// Pascal is needed in the case of [`tfm_file`], since we want to associate
    /// it with external files whose names are specified dynamically (i.e., not
    /// known at compile time). The following code assumes that ‘`reset(f,s)`’
    /// does this, when `f` is a file variable and `s` is a string variable that
    /// specifies the file name. If `eof(f)` is true immediately after
    /// `reset(f,s)` has acted, we assume that no file named `s` is accessible.
    ///
    /// §23
    ///
    /// [`dvi_file`]: field@crate::dvi::read::Files::dvi_file
    /// [`tfm_file`]: field@crate::dvi::read::Files::tfm_file
    pub fn open_dvi_file(&mut self) {
        self.dvi_file.reset(b"dvi_file", false);
        self.cur_loc = 0;
    }

    /// Prepares to read packed bytes in [`tfm_file`].
    ///
    /// §23
    ///
    /// [`tfm_file`]: field@crate::dvi::read::Files::tfm_file
    pub fn open_tfm_file(&mut self) {
        self.tfm_file.reset(&self.cur_name, false);
    }

    /// The `read_tfm_word` procedure sets `b0` through `b3` to the next
    /// four bytes in the current `TFM` file.
    ///
    /// §26
    pub fn read_tfm_word(&mut self) {
        self.b0 = self.tfm_file.cur as i32;
        self.tfm_file.get();
        self.b1 = self.tfm_file.cur as i32;
        self.tfm_file.get();
        self.b2 = self.tfm_file.cur as i32;
        self.tfm_file.get();
        self.b3 = self.tfm_file.cur as i32;
        self.tfm_file.get();
    }

    /// Returns the next byte, unsigned.
    ///
    /// We shall use another set of simple functions to read the next byte or
    /// bytes from [`dvi_file`]. There are seven possibilities, each of which is
    /// treated as a separate function in order to minimize the overhead for
    /// subroutine calls.
    ///
    /// §27
    ///
    /// [`dvi_file`]: field@crate::dvi::read::Files::dvi_file
    pub fn get_byte(&mut self) -> i32 {
        let mut ret: i32 = 0;
        let mut b: i32 = 0;
        if self.dvi_file.eof() {
            ret = 0;
        } else {
            b = self.dvi_file.cur as i32;
            self.dvi_file.get();
            self.cur_loc += 1;
            ret = b;
        };
        ret
    }

    /// Returns the next byte, signed.
    ///
    /// §27
    pub fn signed_byte(&mut self) -> i32 {
        let mut ret: i32 = 0;
        let mut b: i32 = 0;
        b = self.dvi_file.cur as i32;
        self.dvi_file.get();
        self.cur_loc += 1;
        if b < 128 {
            ret = b;
        } else {
            ret = b - 256;
        };
        ret
    }

    /// Returns the next two bytes, unsigned.
    ///
    /// §27
    pub fn get_two_bytes(&mut self) -> i32 {
        let mut ret: i32 = 0;
        let mut a: i32 = 0;
        let mut b: i32 = 0;
        a = self.dvi_file.cur as i32;
        self.dvi_file.get();
        b = self.dvi_file.cur as i32;
        self.dvi_file.get();
        self.cur_loc += 2;
        ret = a * 256 + b;
        ret
    }

    /// Returns the next two bytes, signed.
    ///
    /// §27
    pub fn signed_pair(&mut self) -> i32 {
        let mut ret: i32 = 0;
        let mut a: i32 = 0;
        let mut b: i32 = 0;
        a = self.dvi_file.cur as i32;
        self.dvi_file.get();
        b = self.dvi_file.cur as i32;
        self.dvi_file.get();
        self.cur_loc += 2;
        if a < 128 {
            ret = a * 256 + b;
        } else {
            ret = (a - 256) * 256 + b;
        };
        ret
    }

    /// Returns the next three bytes, unsigned.
    ///
    /// §27
    pub fn get_three_bytes(&mut self) -> i32 {
        let mut ret: i32 = 0;
        let mut a: i32 = 0;
        let mut b: i32 = 0;
        let mut c: i32 = 0;
        a = self.dvi_file.cur as i32;
        self.dvi_file.get();
        b = self.dvi_file.cur as i32;
        self.dvi_file.get();
        c = self.dvi_file.cur as i32;
        self.dvi_file.get();
        self.cur_loc += 3;
        ret = (a * 256 + b) * 256 + c;
        ret
    }

    /// Returns the next three bytes, signed.
    ///
    /// §27
    pub fn signed_trio(&mut self) -> i32 {
        let mut ret: i32 = 0;
        let mut a: i32 = 0;
        let mut b: i32 = 0;
        let mut c: i32 = 0;
        a = self.dvi_file.cur as i32;
        self.dvi_file.get();
        b = self.dvi_file.cur as i32;
        self.dvi_file.get();
        c = self.dvi_file.cur as i32;
        self.dvi_file.get();
        self.cur_loc += 3;
        if a < 128 {
            ret = (a * 256 + b) * 256 + c;
        } else {
            ret = ((a - 256) * 256 + b) * 256 + c;
        };
        ret
    }

    /// Returns the next four bytes, signed.
    ///
    /// §27
    pub fn signed_quad(&mut self) -> i32 {
        let mut ret: i32 = 0;
        let mut a: i32 = 0;
        let mut b: i32 = 0;
        let mut c: i32 = 0;
        let mut d: i32 = 0;
        a = self.dvi_file.cur as i32;
        self.dvi_file.get();
        b = self.dvi_file.cur as i32;
        self.dvi_file.get();
        c = self.dvi_file.cur as i32;
        self.dvi_file.get();
        d = self.dvi_file.cur as i32;
        self.dvi_file.get();
        self.cur_loc += 4;
        if a < 128 {
            ret = ((a * 256 + b) * 256 + c) * 256 + d;
        } else {
            ret = (((a - 256) * 256 + b) * 256 + c) * 256 + d;
        };
        ret
    }

    /// Finally we come to the routines that are used only if `random_reading` is
    /// `true`. The driver program below needs two such routines: `dvi_length` should
    /// compute the total number of bytes in [`dvi_file`], possibly also
    /// causing `eof(dvi_file)` to be true; and [`move_to_byte(n)`]
    /// should position [`dvi_file`] so that the next [`get_byte`] will read byte `n`,
    /// starting with `n=0` for the first byte in the file.
    ///
    /// Such routines are, of course, highly system dependent. They are implemented
    /// here in terms of two assumed system routines called `set_pos` and `cur_pos`.
    /// The call `set_pos(f,n)` moves to item `n` in file `f`, unless `n` is
    /// negative or larger than the total number of items in `f`; in the latter
    /// case, `set_pos(f,n)` moves to the end of file `f`.
    /// The call `cur_pos(f)` gives the total number of items in `f`, if
    /// `eof(f)` is true; we use `cur_pos` only in such a situation.
    ///
    /// §28
    ///
    /// [`dvi_file`]: field@crate::dvi::read::Files::dvi_file
    /// [`get_byte`]: crate::dvi::read::Files::get_byte
    /// [`move_to_byte(n)`]: crate::dvi::read::Files::move_to_byte
    pub fn dvi_length(&mut self) -> i32 {
        let mut ret: i32 = 0;
        self.dvi_file.set_pos(-1);
        ret = self.dvi_file.cur_pos();
        ret
    }

    /// §28
    pub fn move_to_byte(&mut self, mut n: i32) {
        self.dvi_file.set_pos(n);
        self.cur_loc = n;
    }
}
