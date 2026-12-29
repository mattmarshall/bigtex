//! Part 4: String handling
//!
//! # §37
//!
//! Symbolic token names and diagnostic messages are variable-length strings
//! of eight-bit characters. Since Pascal does not have a well-developed string
//! mechanism, METAFONT does all of its string processing by homegrown methods.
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
//! single character ‘`.`’ ; but some ASCII codes have no standard visible
//! representation, and METAFONT may need to be able to print an arbitrary
//! ASCII character, so the first 256 strings are used to specify exactly what
//! should be printed for each of the 256 possibilities.
//!
//! Elements of the `str_pool` array must be ASCII codes that can actually be
//! printed; i.e., they must have an `xchr` equivalent in the local
//! character set. (This restriction applies only to preloaded strings,
//! not to those generated dynamically by the user.)
//!
//! Some Pascal compilers won’t pack integers into a single byte unless the
//! integers lie in the range `-128..127`. To accommodate such systems
//! we access the string pool only via macros that can easily be redefined.
//!
//! # §39
//!
//! Several of the elementary string operations are performed using `WEB`
//! macros instead of Pascal procedures, because many of the
//! operations are done quite frequently and we want to avoid the
//! overhead of procedure calls. For example, here is
//! a simple macro that computes the length of a string.
//!
//! # §40
//!
//! The length of the current string is called `cur_length`:
//!
//! # §41
//!
//! Strings are created by appending character codes to `str_pool`.
//! The `append_char` macro, defined here, does not check to see if the
//! value of `pool_ptr` has gotten too high; this test is supposed to be
//! made before `append_char` is used.
//!
//! To test if there is room to append `l` more characters to `str_pool`,
//! we shall write `str_room(l)`, which aborts METAFONT and gives an
//! apologetic error message if there isn’t enough room.
//!
//! # §42
//!
//! METAFONT’s string expressions are implemented in a brute-force way: Every
//! new string or substring that is needed is simply copied into the string pool.
//!
//! Such a scheme can be justified because string expressions aren’t a big
//! deal in METAFONT applications; strings rarely need to be saved from one
//! statement to the next. But it would waste space needlessly if we didn’t
//! try to reclaim the space of strings that are going to be used only once.
//!
//! Therefore a simple reference count mechanism is provided: If there are
//! no references to a certain string from elsewhere in the program, and
//! if there are no references to any strings created subsequent to it,
//! then the string space will be reclaimed.
//!
//! The number of references to string number `s` will be `str_ref[s]`. The
//! special value `str_ref[s]=max_str_ref=127` is used to denote an unknown
//! positive number of references; such strings will never be recycled. If
//! a string is ever referred to more than 126 times, simultaneously, we
//! put it in this category. Hence a single byte suffices to store each `str_ref`.
//!
//! # §49
//!
//! The first 128 strings will contain 95 standard ASCII characters, and the
//! other 33 characters will be printed in three-symbol form like ‘`^^A`’
//! unless a system-dependent change is made here. Installations that have
//! an extended character set, where for example `xchr[0o32]=`,
//! would like string 0o32 to be the single character 0o32 instead of the
//! three characters 0o136, 0o136, 0o132 (`^^Z`). On the other hand,
//! even people with an extended character set will want to represent string
//! 0o15 by `^^M`, since 0o15 is ASCII’s “carriage return” code; the idea is
//! to produce visible strings instead of tabs or line-feeds or carriage-returns
//! or bell-rings or characters that are treated anomalously in text files.
//!
//! Unprintable characters of codes 128–255 are, similarly, rendered
//! `^^80`–`^^ff`.
//!
//! The boolean expression defined here should be `true` unless METAFONT internal
//! code number `k` corresponds to a non-troublesome visible symbol in the
//! local character set.
//! If character `k` cannot be printed, and `k<0o200`, then character `k+0o100` or
//! `k-0o100` must be printable; moreover, ASCII codes
//! `[0o60..0o71, 0o136, 0o141..0o146]`
//! must be printable.
//!
//! # §50
//!
//! When the `WEB` system program called `TANGLE` processes the `MF.WEB`
//! description that you are now reading, it outputs the Pascal program
//! `MF.PAS` and also a string pool file called `MF.POOL`. The `INIMF`
//! program reads the latter file, where each string appears as a two-digit decimal
//! length followed by the string itself, and the information is recorded in
//! METAFONT’s string memory.
//!
//! # §53
//!
//! The `WEB` operation `@$` denotes the value that should be at the
//! end of this `MF.POOL` file; any other value means that the wrong pool
//! file has been loaded.
use super::*;
/// “infinite” number of references.
///
/// §42
pub const MAX_STR_REF: i32 = 127;
impl Mf {
    /// The number of characters in string number \#.
    ///
    /// §39
    pub fn length(&self, p: i32) -> i32 {
        self.str_start[(p + 1) as usize] as i32 - self.str_start[p as usize] as i32
    }
    /// §40
    pub fn cur_length(&self) -> i32 {
        self.pool_ptr - self.str_start[self.str_ptr as usize] as i32
    }
    /// Here’s what we do when a string reference disappears:
    ///
    /// §43
    pub fn flush_string(&mut self, mut s: i32) {
        if s < self.str_ptr - 1 {
            self.str_ref[s as usize] = 0;
        } else {
            loop {
                self.str_ptr -= 1;
                if self.str_ref[(self.str_ptr - 1) as usize] as i32 != 0 {
                    break;
                }
            };
        };
        self.pool_ptr = self.str_start[self.str_ptr as usize] as i32;
    }
    /// Current string enters the pool.
    ///
    /// Once a sequence of characters has been appended to `str_pool`, it
    /// officially becomes a string when the function `make_string` is called.
    /// This function returns the identification number of the new string as its
    /// value.
    ///
    /// §44
    pub fn make_string(&mut self) -> i32 {
        let mut ret: i32 = 0;
        if self.str_ptr == self.max_str_ptr {
            if self.str_ptr == MAX_STRINGS {
                self.overflow(258, MAX_STRINGS - self.init_str_ptr);
            }
            self.max_str_ptr += 1;
        }
        self.str_ref[self.str_ptr as usize] = 1;
        self.str_ptr += 1;
        self.str_start[self.str_ptr as usize] = self.pool_ptr as u16;
        ret = self.str_ptr - 1;
        ret
    }
    /// Test equality of strings.
    ///
    /// The following subroutine compares string `s` with another string of the
    /// same length that appears in `buffer` starting at position `k`;
    /// the result is `true` if and only if the strings are equal.
    ///
    /// §45
    pub fn str_eq_buf(&mut self, mut s: i32, mut k: i32) -> bool {
        let mut ret: bool = false;
        let mut j: i32 = 0;
        let mut result: bool = false;
        'l45: {
            j = self.str_start[s as usize] as i32;
            while j < self.str_start[(s + 1) as usize] as i32 {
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
    /// and it does not assume that they have the same length. If the first string
    /// is lexicographically greater than, less than, or equal to the second,
    /// the result is respectively positive, negative, or zero.
    ///
    /// §46
    pub fn str_vs_str(&mut self, mut s: i32, mut t: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut ls: i32 = 0;
        let mut lt: i32 = 0;
        let mut l: i32 = 0;
        ls = self.length(s);
        lt = self.length(t);
        if ls <= lt {
            l = ls;
        } else {
            l = lt;
        };
        j = self.str_start[s as usize] as i32;
        k = self.str_start[t as usize] as i32;
        while l > 0 {
            if self.str_pool[j as usize] as i32 != self.str_pool[k as usize] as i32 {
                ret = self.str_pool[j as usize] as i32
                    - self.str_pool[k as usize] as i32;
                return ret;
            }
            j += 1;
            k += 1;
            l -= 1;
        }
        ret = ls - lt;
        ret
    }
    /// Initializes the string pool, but returns `false` if something goes wrong.
    ///
    /// The initial values of `str_pool`, `str_start`, `pool_ptr`,
    /// and `str_ptr` are computed by the `INIMF` program, based in part
    /// on the information that `WEB` has output while processing METAFONT.
    ///
    /// §47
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
        self.max_pool_ptr = 0;
        self.max_str_ptr = 0;
        self.str_start[0] = 0;
        for i0 in 0..=255 {
            k = i0;
            if k < 32 || k > 126 {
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
            self.str_ref[g as usize] = MAX_STR_REF as u8;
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
                    self.term_out.write_text(b"! MF.POOL has no check sum.");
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
                                    b"! MF.POOL check sum doesn't have nine digits.",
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
                    if a != 461259239 {
                        self.term_out
                            .write_text(b"! MF.POOL doesn't match; TANGLE me again.");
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
                                b"! MF.POOL line doesn't begin with two digits.",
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
                    self.str_ref[g as usize] = MAX_STR_REF as u8;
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
            self.term_out.write_text(b"! I can't read MF.POOL.");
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
