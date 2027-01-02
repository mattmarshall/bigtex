//! Searching for identifiers.
//!
//! Methods of [`Weave`]:
//!
//! - [`id_lookup`](crate::Weave::id_lookup): Finds current identifier.
//!
//! # Searching for identifiers
//!
//! Part 6 of the book, §55 to §62.
//!
//! ## §55
//!
//! The hash table described above is updated by the [`id_lookup`] procedure,
//! which finds a given identifier and returns a pointer to its index in
//! [`byte_start`]. The identifier is supposed to match character by character
//! and it is also supposed to have a given [`ilk`] code; the same name may be
//! present more than once if it is supposed to appear in the index with
//! different typesetting conventions.
//! If the identifier was not already present, it is inserted into the table.
//!
//! Because of the way `WEAVE`’s scanning mechanism works, it is most convenient
//! to let [`id_lookup`] search for an identifier that is present in the [`buffer`]
//! array. Two other global variables specify its position in the buffer: the
//! first character is `buffer[id_first]`, and the last is `buffer[id_loc-1]`.
//!
//! ## §56
//!
//! Initially all the hash lists are empty.
//!
//! ## §59
//!
//! A simple hash code is used: If the sequence of
//! ASCII codes is `c_1c_2…c_n`, its hash value will be
//!
//! ~~~text
//! (2^(n-1)c_1+2^(n-2)c_2+⋯+c_n)  mod  hash_size.
//! ~~~
//!
//! ## §60
//!
//! If the identifier is new, it will be placed in position `p=name_ptr`,
//! otherwise `p` will point to its existing location.
//!
//! ## §62
//!
//! When we begin the following segment of the program, `p=name_ptr`.
//!
//! [`buffer`]: field@crate::files::Files::buffer
//! [`byte_start`]: field@crate::names::Names::byte_start
//! [`id_lookup`]: crate::Weave::id_lookup
//! [`ilk`]: field@crate::names::Names::ilk

use crate::Weave;
use crate::config::{FATAL_MESSAGE, HASH_SIZE, MAX_BYTES, MAX_NAMES};
use crate::errors::jump_out;
use crate::names::{NORMAL, NamePointer, WW};
use crate::parser::scraps::Exit;
use pascal_rt::boxed;

/// Searching for identifiers.
pub struct Identifiers {
    /// Where the current identifier begins in the buffer.
    ///
    /// §55
    pub id_first: i32,
    /// Just after the current identifier in the buffer.
    ///
    /// §55
    pub id_loc: i32,
    /// Heads of hash lists.
    ///
    /// §55
    pub hash: Box<[u16]>,
}

impl Default for Identifiers {
    fn default() -> Self {
        Identifiers {
            id_first: 0,
            id_loc: 0,
            hash: boxed(8502),
        }
    }
}

/// # Searching for identifiers
///
/// See [`names::identifiers`](crate::names::identifiers).
impl Weave {
    /// Finds current identifier.
    ///
    /// Here now is the main procedure for finding identifiers (and index
    /// entries).  The parameter `t` is set to the desired [`ilk`] code. The
    /// identifier must either have `ilk=t`, or we must have
    /// `t=normal` and the identifier must be a reserved word.
    ///
    /// §58
    ///
    /// [`ilk`]: field@crate::names::Names::ilk
    pub fn id_lookup(&mut self, mut t: i32) -> Result<NamePointer, Exit> {
        let mut ret: NamePointer = NamePointer(0);
        let mut i: i32 = 0;
        let mut h: i32 = 0;
        let mut k: i32 = 0;
        let mut w: i32 = 0;
        let mut l: i32 = 0;
        let mut p: NamePointer = NamePointer(0);
        'l31: {
            l = self.identifiers.id_loc - self.identifiers.id_first;
            h = self.files.buffer[self.identifiers.id_first as usize] as i32;
            i = self.identifiers.id_first + 1;
            while i < self.identifiers.id_loc {
                h = (h + h + self.files.buffer[i as usize] as i32) % HASH_SIZE;
                i += 1;
            }
            p = NamePointer(self.identifiers.hash[h as usize] as i32);
            while p != 0 {
                if self.names.byte_start[(p + WW).index()] as i32
                    - self.names.byte_start[p.index()] as i32 == l
                    && (self.names.ilk[p.index()] as i32 == t
                        || t == NORMAL && self.names.reserved(p))
                {
                    i = self.identifiers.id_first;
                    k = self.names.byte_start[p.index()] as i32;
                    w = p.0 % WW;
                    while i < self.identifiers.id_loc
                        && self.files.buffer[i as usize] as i32
                            == self.names.byte_mem[w as usize][k as usize] as i32
                    {
                        i += 1;
                        k += 1;
                    }
                    if i == self.identifiers.id_loc {
                        break 'l31;
                    }
                }
                p = NamePointer(self.names.link[p.index()] as i32);
            }
            p = self.names.name_ptr;
            self.names.link[p.index()] = NamePointer(
                    self.identifiers.hash[h as usize] as i32,
                )
                .0 as u16;
            self.identifiers.hash[h as usize] = p.0 as u16;
        };
        if p == self.names.name_ptr {
            w = self.names.name_ptr.0 % WW;
            if self.names.byte_ptr[w as usize] as i32 + l > MAX_BYTES {
                self.files.term_out.write_ln();
                self.files.term_out.write_text(b"! Sorry, ");
                self.files.term_out.write_text(b"byte memory");
                self.files.term_out.write_text(b" capacity exceeded");
                self.error();
                self.errors.history = FATAL_MESSAGE;
                jump_out()?;
            }
            if self.names.name_ptr + WW > MAX_NAMES {
                self.files.term_out.write_ln();
                self.files.term_out.write_text(b"! Sorry, ");
                self.files.term_out.write_text(b"name");
                self.files.term_out.write_text(b" capacity exceeded");
                self.error();
                self.errors.history = FATAL_MESSAGE;
                jump_out()?;
            }
            i = self.identifiers.id_first;
            k = self.names.byte_ptr[w as usize] as i32;
            while i < self.identifiers.id_loc {
                self.names.byte_mem[w as usize][k as usize] = self
                    .files
                    .buffer[i as usize] as i32 as u8;
                k += 1;
                i += 1;
            }
            self.names.byte_ptr[w as usize] = k as u16;
            self.names.byte_start[(self.names.name_ptr + WW).index()] = k as u16;
            self.names.name_ptr += 1;
            self.names.ilk[p.index()] = t as u16;
            self.names.xref[p.index()] = 0;
        }
        ret = p;
        Ok(ret)
    }
}
