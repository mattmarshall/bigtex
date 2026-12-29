//! Part 4: String handling
//!
//! # §44
//!
//! Control sequence names and diagnostic messages are variable-length strings
//! of eight-bit characters. Since Pascal does not have a well-developed string
//! mechanism, TeX does all of its string processing by homegrown methods.
//!
//! Elaborate facilities for dynamic strings are not needed, so all of the
//! necessary operations can be handled with a simple data structure.
//! The array `str_pool` contains all of the (eight-bit) ASCII codes in all
//! of the strings, and the array `str_start` contains indices of the starting
//! points of each string. Strings are referred to by integer numbers, so that
//! string number `s` comprises the characters `str_pool[j]` for
//! `str_start[s]<=j<str_start[s+1]`. Additional integer variables
//! `pool_ptr` and `str_ptr` indicate the number of entries used so far
//! in `str_pool` and `str_start`, respectively; locations
//! `str_pool[pool_ptr]` and `str_start[str_ptr]` are
//! ready for the next string to be allocated.
//!
//! String numbers 0 to 255 are reserved for strings that correspond to single
//! ASCII characters. This is in accordance with the conventions of `WEB`,
//! which converts single-character strings into the ASCII code number of the
//! single character involved, while it converts other strings into integers
//! and builds a string pool file. Thus, when the string constant `"."` appears
//! in the program below, `WEB` converts it into the integer 46, which is the
//! ASCII code for a period, while `WEB` will convert a string like `"hello"`
//! into some integer greater than 255. String number 46 will presumably be the
//! single character ‘`.`’; but some ASCII codes have no standard visible
//! representation, and TeX sometimes needs to be able to print an arbitrary
//! ASCII character, so the first 256 strings are used to specify exactly what
//! should be printed for each of the 256 possibilities.
//!
//! Elements of the `str_pool` array must be ASCII codes that can actually
//! be printed; i.e., they must have an `xchr` equivalent in the local
//! character set. (This restriction applies only to preloaded strings,
//! not to those generated dynamically by the user.)
//!
//! Some Pascal compilers won’t pack integers into a single byte unless the
//! integers lie in the range `-128..127`. To accommodate such systems
//! we access the string pool only via macros that can easily be redefined.
//!
//! # §46
//!
//! Several of the elementary string operations are performed using `WEB`
//! macros instead of Pascal procedures, because many of the
//! operations are done quite frequently and we want to avoid the
//! overhead of procedure calls. For example, here is
//! a simple macro that computes the length of a string.
//!
//! # §47
//!
//! The length of the current string is called `cur_length`:
//!
//! # §48
//!
//! Strings are created by appending character codes to `str_pool`.
//! The `append_char` macro, defined here, does not check to see if the
//! value of `pool_ptr` has gotten too high; this test is supposed to be
//! made before `append_char` is used. There is also a `flush_char`
//! macro, which erases the last character appended.
//!
//! To test if there is room to append `l` more characters to `str_pool`,
//! we shall write `str_room(l)`, which aborts TeX and gives an
//! apologetic error message if there isn’t enough room.
//!
//! # §50
//!
//! To destroy the most recently made string, we say `flush_string`.
//!
//! # §55
//!
//! The first 128 strings will contain 95 standard ASCII characters, and the
//! other 33 characters will be printed in three-symbol form like ‘`^^A`’
//! unless a system-dependent change is made here. Installations that have
//! an extended character set, where for example `xchr[0o32]=`,
//! would like string 0o32 to be the single character 0o32 instead of the
//! three characters 0o136, 0o136, 0o132 (`^^Z`). On the other hand,
//! even people with an extended character set will want to represent string
//! 0o15 by `^^M`, since 0o15 is `carriage_return`; the idea is to
//! produce visible strings instead of tabs or line-feeds or carriage-returns
//! or bell-rings or characters that are treated anomalously in text files.
//!
//! Unprintable characters of codes 128–255 are, similarly, rendered
//! `^^80`–`^^ff`.
//!
//! The boolean expression defined here should be `true` unless TeX internal code number `k` corresponds to a non-troublesome visible
//! symbol in the local character set.  An appropriate formula for the
//! extended character set recommended in *The TeXbook* would, for
//! example, be ‘`k in [0,0o10..0o12,0o14,0o15,0o33,0o177..0o377]`’.
//! If character `k` cannot be printed, and `k<0o200`, then character `k+0o100` or
//! `k-0o100` must be printable; moreover, ASCII codes `[0o41..0o46, 0o60..0o71, 0o136, 0o141..0o146, 0o160..0o171]` must be printable.
//! Thus, at least 80 printable characters are needed.
//!
//! # §56
//!
//! When the `WEB` system program called `TANGLE` processes the `TEX.WEB`
//! description that you are now reading, it outputs the Pascal program
//! `TEX.PAS` and also a string pool file called `TEX.POOL`. The `INITEX`
//! program reads the latter file, where each string appears as a two-digit decimal
//! length followed by the string itself, and the information is recorded in
//! TeX’s string memory.
//!
//! # §59
//!
//! The `WEB` operation `@$` denotes the value that should be at the
//! end of this `TEX.POOL` file; any other value means that the wrong pool
//! file has been loaded.
use super::*;
impl Tex {
    /// The number of characters in string number \#.
    ///
    /// §46
    pub fn length(&self, p: i32) -> i32 {
        self.str_start[(p + 1) as usize] - self.str_start[p as usize]
    }
    /// §47
    pub fn cur_length(&self) -> i32 {
        self.pool_ptr - self.str_start[self.str_ptr as usize]
    }
    /// Current string enters the pool.
    ///
    /// Once a sequence of characters has been appended to `str_pool`, it
    /// officially becomes a string when the function `make_string` is called.
    /// This function returns the identification number of the new string as its
    /// value.
    ///
    /// §49
    pub fn make_string(&mut self) -> i32 {
        let mut ret: i32 = 0;
        if self.str_ptr == MAX_STRINGS {
            self.overflow(260, MAX_STRINGS - self.init_str_ptr);
        }
        self.str_ptr += 1;
        self.str_start[self.str_ptr as usize] = self.pool_ptr;
        ret = self.str_ptr - 1;
        ret
    }
    /// Test equality of strings.
    ///
    /// The following subroutine compares string `s` with another string of the
    /// same length that appears in `buffer` starting at position `k`;
    /// the result is `true` if and only if the strings are equal.
    /// Empirical tests indicate that `str_eq_buf` is used in such a way that
    /// it tends to return `true` about 80 percent of the time.
    ///
    /// §51
    pub fn str_eq_buf(&mut self, mut s: i32, mut k: i32) -> bool {
        let mut ret: bool = false;
        let mut j: i32 = 0;
        let mut result: bool = false;
        'l45: {
            j = self.str_start[s as usize];
            while j < self.str_start[(s + 1) as usize] {
                if self.str_pool[j as usize] as i32 != self.buffer[k as usize] as i32
                {
                    result = false;
                    break 'l45;
                }
                j += 1;
                k += 1;
            }
            result = true;
        };
        ret = result;
        ret
    }
    /// Test equality of strings.
    ///
    /// Here is a similar routine, but it compares two strings in the string pool,
    /// and it does not assume that they have the same length.
    ///
    /// §52
    pub fn str_eq_str(&mut self, mut s: i32, mut t: i32) -> bool {
        let mut ret: bool = false;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut result: bool = false;
        'l45: {
            result = false;
            if self.length(s) != self.length(t) {
                break 'l45;
            }
            j = self.str_start[s as usize];
            k = self.str_start[t as usize];
            while j < self.str_start[(s + 1) as usize] {
                if self.str_pool[j as usize] as i32
                    != self.str_pool[k as usize] as i32
                {
                    break 'l45;
                }
                j += 1;
                k += 1;
            }
            result = true;
        };
        ret = result;
        ret
    }
    /// Initializes the string pool, but returns `false` if something goes wrong.
    ///
    /// The initial values of `str_pool`, `str_start`, `pool_ptr`,
    /// and `str_ptr` are computed by the `INITEX` program, based in part
    /// on the information that `WEB` has output while processing TeX.
    ///
    /// §53
    pub fn get_strings_started(&mut self) -> bool {
        let mut ret: bool = false;
        let mut k: i32 = 0;
        let mut l: i32 = 0;
        let mut m: u8 = 0;
        let mut n: u8 = 0;
        let mut g: i32 = 0;
        let mut a: i32 = 0;
        let mut c: bool = false;
        self.pool_ptr = 0;
        self.str_ptr = 0;
        self.str_start[0] = 0;
        for i0 in 0..=255 {
            k = i0;
            if k < 32 && (k < 9 || k > 11) || k == INVALID_CODE {
                self.str_pool[self.pool_ptr as usize] = 94;
                self.pool_ptr += 1;
                self.str_pool[self.pool_ptr as usize] = 94;
                self.pool_ptr += 1;
                if k < 64 {
                    self.str_pool[self.pool_ptr as usize] = (k + 64) as u8;
                    self.pool_ptr += 1;
                } else if k < 128 {
                    self.str_pool[self.pool_ptr as usize] = (k - 64) as u8;
                    self.pool_ptr += 1;
                } else {
                    l = k / 16;
                    if l < 10 {
                        self.str_pool[self.pool_ptr as usize] = (l + 48) as u8;
                        self.pool_ptr += 1;
                    } else {
                        self.str_pool[self.pool_ptr as usize] = (l + 87) as u8;
                        self.pool_ptr += 1;
                    };
                    l = k % 16;
                    if l < 10 {
                        self.str_pool[self.pool_ptr as usize] = (l + 48) as u8;
                        self.pool_ptr += 1;
                    } else {
                        self.str_pool[self.pool_ptr as usize] = (l + 87) as u8;
                        self.pool_ptr += 1;
                    };
                };
            } else {
                self.str_pool[self.pool_ptr as usize] = k as u8;
                self.pool_ptr += 1;
            };
            g = self.make_string();
        }
        set_text(&mut self.name_of_file, &POOL_NAME);
        if {
            let mut t1 = take(&mut self.pool_file);
            let r2 = self.a_open_in(&mut t1);
            self.pool_file = t1;
            r2
        } {
            c = false;
            loop {
                if self.pool_file.eof() {
                    self.term_out.write_text(b"! TEX.POOL has no check sum.");
                    self.term_out.write_ln();
                    let mut t3 = take(&mut self.pool_file);
                    let r4 = self.a_close(&mut t3);
                    self.pool_file = t3;
                    r4;
                    ret = false;
                    return ret;
                }
                m = self.pool_file.cur;
                self.pool_file.get();
                n = self.pool_file.cur;
                self.pool_file.get();
                if m == b'*' {
                    a = 0;
                    k = 1;
                    'l30: loop {
                        if (self.xord[n as usize] as i32) < 48
                            || self.xord[n as usize] as i32 > 57
                        {
                            self.term_out
                                .write_text(
                                    b"! TEX.POOL check sum doesn't have nine digits.",
                                );
                            self.term_out.write_ln();
                            let mut t7 = take(&mut self.pool_file);
                            let r8 = self.a_close(&mut t7);
                            self.pool_file = t7;
                            r8;
                            ret = false;
                            return ret;
                        }
                        a = 10 * a + self.xord[n as usize] as i32 - 48;
                        if k == 9 {
                            break 'l30;
                        }
                        k += 1;
                        n = self.pool_file.cur;
                        self.pool_file.get();
                    };
                    if a != 245263748 {
                        self.term_out
                            .write_text(b"! TEX.POOL doesn't match; TANGLE me again.");
                        self.term_out.write_ln();
                        let mut t5 = take(&mut self.pool_file);
                        let r6 = self.a_close(&mut t5);
                        self.pool_file = t5;
                        r6;
                        ret = false;
                        return ret;
                    }
                    c = true;
                } else {
                    if (self.xord[m as usize] as i32) < 48
                        || self.xord[m as usize] as i32 > 57
                        || (self.xord[n as usize] as i32) < 48
                        || self.xord[n as usize] as i32 > 57
                    {
                        self.term_out
                            .write_text(
                                b"! TEX.POOL line doesn't begin with two digits.",
                            );
                        self.term_out.write_ln();
                        let mut t9 = take(&mut self.pool_file);
                        let r10 = self.a_close(&mut t9);
                        self.pool_file = t9;
                        r10;
                        ret = false;
                        return ret;
                    }
                    l = self.xord[m as usize] as i32 * 10
                        + self.xord[n as usize] as i32 - 528;
                    if self.pool_ptr + l + STRING_VACANCIES > POOL_SIZE {
                        self.term_out
                            .write_text(b"! You have to increase POOLSIZE.");
                        self.term_out.write_ln();
                        let mut t11 = take(&mut self.pool_file);
                        let r12 = self.a_close(&mut t11);
                        self.pool_file = t11;
                        r12;
                        ret = false;
                        return ret;
                    }
                    for i13 in 1..=l {
                        k = i13;
                        if self.pool_file.eoln() {
                            m = b' ';
                        } else {
                            m = self.pool_file.cur;
                            self.pool_file.get();
                        };
                        self.str_pool[self.pool_ptr as usize] = self.xord[m as usize]
                            as i32 as u8;
                        self.pool_ptr += 1;
                    }
                    self.pool_file.read_ln();
                    g = self.make_string();
                };
                if c {
                    break;
                }
            };
            let mut t14 = take(&mut self.pool_file);
            let r15 = self.a_close(&mut t14);
            self.pool_file = t14;
            r15;
            ret = true;
        } else {
            self.term_out.write_text(b"! I can't read TEX.POOL.");
            self.term_out.write_ln();
            let mut t16 = take(&mut self.pool_file);
            let r17 = self.a_close(&mut t16);
            self.pool_file = t16;
            r17;
            ret = false;
            return ret;
        };
        ret
    }
}
