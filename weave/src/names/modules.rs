//! Searching for module names.
//!
//! Methods of [`Weave`]:
//!
//! - [`mod_lookup`](crate::Weave::mod_lookup): Finds module name.
//! - [`prefix_lookup`](crate::Weave::prefix_lookup): Finds name extension.
//!
//! # Searching for module names
//!
//! Part 8 of the book, §65 to §69.
//!
//! ## §65
//!
//! The [`mod_lookup`] procedure finds the module name `mod_text[1..l]` in the
//! search tree, after inserting it if necessary, and returns a pointer to
//! where it was found.
//!
//! [`mod_lookup`]: crate::Weave::mod_lookup

use crate::Weave;
use crate::config::{FATAL_MESSAGE, MAX_BYTES, MAX_NAMES};
use crate::errors::jump_out;
use crate::names::{NamePointer, WW};
use crate::parser::scraps::Exit;
use pascal_rt::boxed;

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

/// Searching for module names.
pub struct ModuleNames {
    /// Name being sought for.
    ///
    /// §65
    pub mod_text: Box<[u8]>,
}

impl Default for ModuleNames {
    fn default() -> Self {
        ModuleNames {
            mod_text: boxed(10001),
        }
    }
}

/// # Searching for module names
///
/// See [`names::modules`](crate::names::modules).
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
    pub fn mod_lookup(&mut self, mut l: i32) -> Result<NamePointer, Exit> {
        let mut ret: NamePointer = NamePointer(0);
        let mut c: i32 = 0;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut w: i32 = 0;
        let mut p: NamePointer = NamePointer(0);
        let mut q: NamePointer = NamePointer(0);
        'l31: {
            c = GREATER;
            q = NamePointer(0);
            p = self.names.root();
            while p != 0 {
                k = self.names.byte_start[p.index()] as i32;
                w = p.0 % WW;
                c = EQUAL;
                j = 1;
                while k < self.names.byte_start[(p + WW).index()] as i32 && j <= l
                    && self.module_names.mod_text[j as usize] as i32
                        == self.names.byte_mem[w as usize][k as usize] as i32
                {
                    k += 1;
                    j += 1;
                }
                if k == self.names.byte_start[(p + WW).index()] as i32 {
                    if j > l {
                        c = EQUAL;
                    } else {
                        c = EXTENSION;
                    };
                } else if j > l {
                    c = PREFIX;
                } else if (self.module_names.mod_text[j as usize] as i32)
                    < self.names.byte_mem[w as usize][k as usize] as i32
                {
                    c = LESS;
                } else {
                    c = GREATER;
                };
                q = p;
                if c == LESS {
                    p = NamePointer(self.names.link[q.index()] as i32);
                } else if c == GREATER {
                    p = NamePointer(self.names.ilk[q.index()] as i32);
                } else {
                    break 'l31;
                };
            }
            w = self.names.name_ptr.0 % WW;
            k = self.names.byte_ptr[w as usize] as i32;
            if k + l > MAX_BYTES {
                self.files.term_out.write_ln();
                self.files.term_out.write_text(b"! Sorry, ");
                self.files.term_out.write_text(b"byte memory");
                self.files.term_out.write_text(b" capacity exceeded");
                self.error();
                self.errors.history = FATAL_MESSAGE;
                jump_out()?;
            }
            if self.names.name_ptr.0 > MAX_NAMES - WW {
                self.files.term_out.write_ln();
                self.files.term_out.write_text(b"! Sorry, ");
                self.files.term_out.write_text(b"name");
                self.files.term_out.write_text(b" capacity exceeded");
                self.error();
                self.errors.history = FATAL_MESSAGE;
                jump_out()?;
            }
            p = self.names.name_ptr;
            if c == LESS {
                self.names.link[q.index()] = p.0 as u16;
            } else {
                self.names.ilk[q.index()] = p.0 as u16;
            };
            self.names.link[p.index()] = 0;
            self.names.ilk[p.index()] = 0;
            self.names.xref[p.index()] = 0;
            c = EQUAL;
            for i0 in 1..=l {
                j = i0;
                self.names.byte_mem[w as usize][(k + j - 1) as usize] = self
                    .module_names
                    .mod_text[j as usize] as i32 as u8;
            }
            self.names.byte_ptr[w as usize] = (k + l) as u16;
            self.names.byte_start[(self.names.name_ptr + WW).index()] = (k + l) as u16;
            self.names.name_ptr += 1;
        };
        if c != EQUAL {
            if !self.errors.phase_one {
                self.files.term_out.write_ln();
                self.files.term_out.write_text(b"! Incompatible section names");
                self.error();
            }
            p = NamePointer(0);
        }
        ret = p;
        Ok(ret)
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
    pub fn prefix_lookup(&mut self, mut l: i32) -> NamePointer {
        let mut ret: NamePointer = NamePointer(0);
        let mut c: i32 = 0;
        let mut count: i32 = 0;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut w: i32 = 0;
        let mut p: NamePointer = NamePointer(0);
        let mut q: NamePointer = NamePointer(0);
        let mut r: NamePointer = NamePointer(0);
        q = NamePointer(0);
        p = self.names.root();
        count = 0;
        r = NamePointer(0);
        while p != 0 {
            k = self.names.byte_start[p.index()] as i32;
            w = p.0 % WW;
            c = EQUAL;
            j = 1;
            while k < self.names.byte_start[(p + WW).index()] as i32 && j <= l
                && self.module_names.mod_text[j as usize] as i32
                    == self.names.byte_mem[w as usize][k as usize] as i32
            {
                k += 1;
                j += 1;
            }
            if k == self.names.byte_start[(p + WW).index()] as i32 {
                if j > l {
                    c = EQUAL;
                } else {
                    c = EXTENSION;
                };
            } else if j > l {
                c = PREFIX;
            } else if (self.module_names.mod_text[j as usize] as i32)
                < self.names.byte_mem[w as usize][k as usize] as i32
            {
                c = LESS;
            } else {
                c = GREATER;
            };
            if c == LESS {
                p = NamePointer(self.names.link[p.index()] as i32);
            } else if c == GREATER {
                p = NamePointer(self.names.ilk[p.index()] as i32);
            } else {
                r = p;
                count += 1;
                q = NamePointer(self.names.ilk[p.index()] as i32);
                p = NamePointer(self.names.link[p.index()] as i32);
            };
            if p == 0 {
                p = q;
                q = NamePointer(0);
            }
        }
        if count != 1 {
            if count == 0 {
                if !self.errors.phase_one {
                    self.files.term_out.write_ln();
                    self.files.term_out.write_text(b"! Name does not match");
                    self.error();
                }
            } else if !self.errors.phase_one {
                self.files.term_out.write_ln();
                self.files.term_out.write_text(b"! Ambiguous prefix");
                self.error();
            }
        }
        ret = r;
        ret
    }
}
