//! Part 8: Searching for module names
//!
//! # §65
//!
//! The `mod_lookup` procedure finds the module name `mod_text[1..l]` in the
//! search tree, after inserting it if necessary, and returns a pointer to
//! where it was found.
use super::*;
/// The first name is equal to the second.
///
/// §66
pub const EQUAL: i32 = 1;
/// The first name is a proper extension of the second.
///
/// §66
pub const EXTENSION: i32 = 4;
/// The first name is lexicographically greater than the second.
///
/// §66
pub const GREATER: i32 = 2;
/// The first name is lexicographically less than the second.
///
/// §66
pub const LESS: i32 = 0;
/// The first name is a proper prefix of the second.
///
/// §66
pub const PREFIX: i32 = 3;
impl Weave {
    /// Finds module name.
    ///
    /// According to the rules of `WEB`, no module name
    /// should be a proper prefix of another, so a “clean” comparison should
    /// occur between any two names. The result of `mod_lookup` is 0 if this
    /// prefix condition is violated. An error message is printed when such violations
    /// are detected during phase two of `WEAVE`.
    ///
    /// §66
    pub fn mod_lookup(&mut self, mut l: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut c: i32 = 0;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut w: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        'l31: {
            c = GREATER;
            q = 0;
            p = self.root();
            while p != 0 {
                k = self.byte_start[p as usize] as i32;
                w = p % WW;
                c = EQUAL;
                j = 1;
                while k < self.byte_start[(p + WW) as usize] as i32 && j <= l
                    && self.mod_text[j as usize] as i32
                        == self.byte_mem[w as usize][k as usize] as i32
                {
                    k += 1;
                    j += 1;
                }
                if k == self.byte_start[(p + WW) as usize] as i32 {
                    if j > l {
                        c = EQUAL;
                    } else {
                        c = EXTENSION;
                    };
                } else if j > l {
                    c = PREFIX;
                } else if (self.mod_text[j as usize] as i32)
                    < self.byte_mem[w as usize][k as usize] as i32
                {
                    c = LESS;
                } else {
                    c = GREATER;
                };
                q = p;
                if c == LESS {
                    p = self.link[q as usize] as i32;
                } else if c == GREATER {
                    p = self.ilk[q as usize] as i32;
                } else {
                    break 'l31;
                };
            }
            w = self.name_ptr % WW;
            k = self.byte_ptr[w as usize] as i32;
            if k + l > MAX_BYTES {
                self.term_out.write_ln();
                self.term_out.write_text(b"! Sorry, ");
                self.term_out.write_text(b"byte memory");
                self.term_out.write_text(b" capacity exceeded");
                self.error();
                self.history = FATAL_MESSAGE;
                self.jump_out();
            }
            if self.name_ptr > MAX_NAMES - WW {
                self.term_out.write_ln();
                self.term_out.write_text(b"! Sorry, ");
                self.term_out.write_text(b"name");
                self.term_out.write_text(b" capacity exceeded");
                self.error();
                self.history = FATAL_MESSAGE;
                self.jump_out();
            }
            p = self.name_ptr;
            if c == LESS {
                self.link[q as usize] = p as u16;
            } else {
                self.ilk[q as usize] = p as u16;
            };
            self.link[p as usize] = 0;
            self.ilk[p as usize] = 0;
            self.xref[p as usize] = 0;
            c = EQUAL;
            for i0 in 1..=l {
                j = i0;
                self.byte_mem[w as usize][(k + j - 1) as usize] = self
                    .mod_text[j as usize] as i32 as u8;
            }
            self.byte_ptr[w as usize] = (k + l) as u16;
            self.byte_start[(self.name_ptr + WW) as usize] = (k + l) as u16;
            self.name_ptr += 1;
        };
        if c != EQUAL {
            if !self.phase_one {
                self.term_out.write_ln();
                self.term_out.write_text(b"! Incompatible section names");
                self.error();
            }
            p = 0;
        }
        ret = p;
        ret
    }
    /// Finds name extension.
    ///
    /// The `prefix_lookup` procedure is supposed to find exactly one module
    /// name that has `mod_text[1..l]` as a prefix. Actually the algorithm
    /// silently accepts also the situation that some module name is a prefix of
    /// `mod_text[1..l]`, because the user who painstakingly typed in more than
    /// necessary probably doesn’t want to be told about the wasted effort.
    ///
    /// Recall that error messages are not printed during phase one. It is
    /// possible that the `prefix_lookup` procedure will fail on the first pass,
    /// because there is no match, yet the second pass might detect no error if a
    /// matching module name has occurred after the offending prefix. In such a
    /// case the cross-reference information will be incorrect and `WEAVE` will
    /// report no error. However, such a mistake will be detected by the
    /// `TANGLE` processor.
    ///
    /// §69
    pub fn prefix_lookup(&mut self, mut l: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut c: i32 = 0;
        let mut count: i32 = 0;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut w: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        q = 0;
        p = self.root();
        count = 0;
        r = 0;
        while p != 0 {
            k = self.byte_start[p as usize] as i32;
            w = p % WW;
            c = EQUAL;
            j = 1;
            while k < self.byte_start[(p + WW) as usize] as i32 && j <= l
                && self.mod_text[j as usize] as i32
                    == self.byte_mem[w as usize][k as usize] as i32
            {
                k += 1;
                j += 1;
            }
            if k == self.byte_start[(p + WW) as usize] as i32 {
                if j > l {
                    c = EQUAL;
                } else {
                    c = EXTENSION;
                };
            } else if j > l {
                c = PREFIX;
            } else if (self.mod_text[j as usize] as i32)
                < self.byte_mem[w as usize][k as usize] as i32
            {
                c = LESS;
            } else {
                c = GREATER;
            };
            if c == LESS {
                p = self.link[p as usize] as i32;
            } else if c == GREATER {
                p = self.ilk[p as usize] as i32;
            } else {
                r = p;
                count += 1;
                q = self.ilk[p as usize] as i32;
                p = self.link[p as usize] as i32;
            };
            if p == 0 {
                p = q;
                q = 0;
            }
        }
        if count != 1 {
            if count == 0 {
                if !self.phase_one {
                    self.term_out.write_ln();
                    self.term_out.write_text(b"! Name does not match");
                    self.error();
                }
            } else if !self.phase_one {
                self.term_out.write_ln();
                self.term_out.write_text(b"! Ambiguous prefix");
                self.error();
            }
        }
        ret = r;
        ret
    }
}
