//! Searching for identifiers.
//!
//! Methods of [`Tangle`]:
//!
//! - [`id_lookup`](crate::Tangle::id_lookup): Finds current identifier.
//!
//! # Searching for identifiers
//!
//! Part 6 of the book, §50 to §64.
//!
//! ## §50
//!
//! The hash table described above is updated by the [`id_lookup`] procedure,
//! which finds a given identifier and returns a pointer to its index in
//! [`byte_start`]. If the identifier was not already present, it is inserted with
//! a given [`ilk`] code; and an error message is printed if the identifier is being
//! doubly defined.
//!
//! Because of the way `TANGLE`’s scanning mechanism works, it is most convenient
//! to let [`id_lookup`] search for an identifier that is present in the [`buffer`]
//! array. Two other global variables specify its position in the buffer: the
//! first character is `buffer[id_first]`, and the last is `buffer[id_loc-1]`.
//! Furthermore, if the identifier is really a string, the global variable
//! [`double_chars`] tells how many of the characters in the buffer appear
//! twice (namely `@@` and `""`), since this additional information makes
//! it easy to calculate the true length of the string. The final double-quote
//! of the string is not included in its “identifier,” but the first one is,
//! so the string length is `id_loc-id_first-double_chars-1`.
//!
//! We have mentioned that [`normal`] identifiers belong to two hash tables,
//! one for their true names as they appear in the `WEB` file and the other
//! when they have been reduced to their first [`unambig_length`] characters.
//! The hash tables are kept by the method of simple chaining, where the
//! heads of the individual lists appear in the [`hash`] and [`chop_hash`] arrays.
//! If `h` is a hash code, the primary hash table list starts at `hash[h]` and
//! proceeds through [`link`] pointers; the secondary hash table list starts at
//! `chop_hash[h]` and proceeds through [`equiv`] pointers. Of course, the same
//! identifier will probably have two different values of `h`.
//!
//! The [`id_lookup`] procedure uses an auxiliary array called [`chopped_id`] to
//! contain up to [`unambig_length`] characters of the current identifier, if
//! it is necessary to compute the secondary hash code. (This array could be
//! declared local to [`id_lookup`], but in general we are making all array
//! declarations global in this program, because some compilers and some machine
//! architectures make dynamic array allocation inefficient.)
//!
//! ## §51
//!
//! Initially all the hash lists are empty.
//!
//! ## §54
//!
//! A simple hash code is used: If the sequence of
//! ASCII codes is `c_1c_2…c_n`, its hash value will be
//!
//! ~~~text
//! (2^(n-1)c_1+2^(n-2)c_2+⋯+c_n)  mod  hash_size.
//! ~~~
//!
//! ## §55
//!
//! If the identifier is new, it will be placed in position `p=name_ptr`,
//! otherwise `p` will point to its existing location.
//!
//! ## §58
//!
//! The following routine, which is called into play when it is necessary to
//! look at the secondary hash table, computes the same hash function as before
//! (but on the chopped data), and places a zero after the chopped identifier
//! in [`chopped_id`] to serve as a convenient sentinel.
//!
//! ## §59
//!
//! If a nonnumeric macro has appeared before it was defined, `TANGLE`
//! will still work all right; after all, such behavior is typical of the
//! replacement texts for modules, which act very much like macros.
//! However, an undefined numeric macro may not be used on the right-hand
//! side of another numeric macro definition, so `TANGLE` finds it
//! simplest to make a blanket rule that numeric macros should be defined
//! before they are used. The following routine gives an error message and
//! also fixes up any damage that may have been caused.
//!
//! ## §60
//!
//! When we have to remove a secondary hash entry, because a [`normal`] identifier
//! is changing to another [`ilk`], the hash code `h` and chopped identifier have
//! already been computed.
//!
//! ## §61
//!
//! The following routine could make good use of a generalized `pack` procedure
//! that puts items into just part of a packed array instead of the whole thing.
//!
//! ## §64
//!
//! We compute the string pool check sum by working modulo a prime number
//! that is large but not so large that overflow might occur.
//!
//! [`buffer`]: field@crate::files::Files::buffer
//! [`byte_start`]: field@crate::names::Names::byte_start
//! [`chop_hash`]: field@crate::names::identifiers::Identifiers::chop_hash
//! [`chopped_id`]: field@crate::names::identifiers::Identifiers::chopped_id
//! [`double_chars`]: field@crate::names::identifiers::Identifiers::double_chars
//! [`equiv`]: field@crate::names::Names::equiv
//! [`hash`]: field@crate::names::identifiers::Identifiers::hash
//! [`id_lookup`]: crate::Tangle::id_lookup
//! [`ilk`]: field@crate::names::Names::ilk
//! [`link`]: field@crate::names::Names::link
//! [`normal`]: crate::names::NORMAL
//! [`unambig_length`]: crate::config::UNAMBIG_LENGTH

use crate::Tangle;
use crate::config::{FATAL_MESSAGE, HASH_SIZE, MAX_BYTES, MAX_NAMES, UNAMBIG_LENGTH};
use crate::errors::{Exit, jump_out};
use crate::names::{NORMAL, NUMERIC, NamePointer, WW};
use pascal_rt::boxed;

/// Searching for identifiers.
pub struct Identifiers {
    /// Where the current identifier begins in the buffer.
    ///
    /// §50
    pub id_first: i32,
    /// Just after the current identifier in the buffer.
    ///
    /// §50
    pub id_loc: i32,
    /// Correction to length in case of strings.
    ///
    /// §50
    pub double_chars: i32,
    /// Heads of hash lists.
    ///
    /// §50
    pub hash: Box<[u16]>,
    /// Heads of hash lists.
    ///
    /// §50
    pub chop_hash: Box<[u16]>,
    /// Chopped identifier.
    ///
    /// §50
    pub chopped_id: Box<[u8]>,
}

impl Default for Identifiers {
    fn default() -> Self {
        Identifiers {
            id_first: 0,
            id_loc: 0,
            double_chars: 0,
            hash: boxed(354),
            chop_hash: boxed(354),
            chopped_id: boxed(8),
        }
    }
}

/// # Searching for identifiers
///
/// See [`names::identifiers`](crate::names::identifiers).
impl Tangle {
    /// Finds current identifier.
    ///
    /// Here now is the main procedure for finding identifiers (and strings).
    /// The parameter `t` is set to [`normal`] except when the identifier is
    /// a macro name that is just being defined; in the latter case, `t` will be
    /// [`numeric`], [`simple`], or [`parametric`].
    ///
    /// §53
    ///
    /// [`normal`]: crate::names::NORMAL
    /// [`numeric`]: crate::input::numeric::Numeric
    /// [`parametric`]: crate::names::PARAMETRIC
    /// [`simple`]: crate::names::SIMPLE
    pub fn id_lookup(&mut self, mut t: i32) -> Result<NamePointer, Exit> {
        let mut ret: NamePointer = NamePointer(0);
        let mut c: i32 = 0;
        let mut i: i32 = 0;
        let mut h: i32 = 0;
        let mut k: i32 = 0;
        let mut w: i32 = 0;
        let mut l: i32 = 0;
        let mut p: NamePointer = NamePointer(0);
        let mut q: NamePointer = NamePointer(0);
        let mut s: i32 = 0;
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
        if p == self.names.name_ptr || t != NORMAL {
            if p != self.names.name_ptr && t != NORMAL
                && self.names.ilk[p.index()] as i32 == NORMAL
                || p == self.names.name_ptr && t == NORMAL
                    && self.files.buffer[self.identifiers.id_first as usize] as i32 != 34
            {
                i = self.identifiers.id_first;
                s = 0;
                h = 0;
                while i < self.identifiers.id_loc && s < UNAMBIG_LENGTH {
                    if self.files.buffer[i as usize] as i32 != 95 {
                        if self.files.buffer[i as usize] as i32 >= 97 {
                            self.identifiers.chopped_id[s as usize] = (self
                                .files
                                .buffer[i as usize] as i32 - 32) as u8;
                        } else {
                            self.identifiers.chopped_id[s as usize] = self
                                .files
                                .buffer[i as usize] as i32 as u8;
                        };
                        h = (h + h + self.identifiers.chopped_id[s as usize] as i32)
                            % HASH_SIZE;
                        s += 1;
                    }
                    i += 1;
                }
                self.identifiers.chopped_id[s as usize] = 0;
            }
            if p != self.names.name_ptr {
                if self.names.ilk[p.index()] as i32 == NORMAL {
                    if t == NUMERIC {
                        self.files.term_out.write_ln();
                        self.files
                            .term_out
                            .write_text(b"! This identifier has already appeared");
                        self.error();
                    }
                    q = NamePointer(self.identifiers.chop_hash[h as usize] as i32);
                    if q == p {
                        self.identifiers.chop_hash[h as usize] = self
                            .names
                            .equiv[p.index()] as i32 as u16;
                    } else {
                        while self.names.equiv[q.index()] as i32 != p.0 {
                            q = NamePointer(self.names.equiv[q.index()] as i32);
                        }
                        self.names.equiv[q.index()] = self.names.equiv[p.index()] as i32
                            as u16;
                    };
                } else {
                    self.files.term_out.write_ln();
                    self.files
                        .term_out
                        .write_text(b"! This identifier was defined before");
                    self.error();
                };
                self.names.ilk[p.index()] = t as u16;
            } else {
                if t == NORMAL
                    && self.files.buffer[self.identifiers.id_first as usize] as i32 != 34
                {
                    q = NamePointer(self.identifiers.chop_hash[h as usize] as i32);
                    while q != 0 {
                        'l32: {
                            k = self.names.byte_start[q.index()] as i32;
                            s = 0;
                            w = q.0 % WW;
                            while k < self.names.byte_start[(q + WW).index()] as i32
                                && s < UNAMBIG_LENGTH
                            {
                                c = self.names.byte_mem[w as usize][k as usize] as i32;
                                if c != 95 {
                                    if c >= 97 {
                                        c -= 32;
                                    }
                                    if self.identifiers.chopped_id[s as usize] as i32 != c {
                                        break 'l32;
                                    }
                                    s += 1;
                                }
                                k += 1;
                            }
                            if k == self.names.byte_start[(q + WW).index()] as i32
                                && self.identifiers.chopped_id[s as usize] as i32 != 0
                            {
                                break 'l32;
                            }
                            self.files.term_out.write_ln();
                            self.files
                                .term_out
                                .write_text(b"! Identifier conflict with ");
                            for i0 in self.names.byte_start[q.index()]
                                as i32..=self.names.byte_start[(q + WW).index()] as i32 - 1
                            {
                                k = i0;
                                self.files
                                    .term_out
                                    .write_char(
                                        self
                                            .chars
                                            .xchr[self.names.byte_mem[w as usize][k as usize] as i32
                                            as usize],
                                    );
                            }
                            self.error();
                            q = NamePointer(0);
                        };
                        q = NamePointer(self.names.equiv[q.index()] as i32);
                    }
                    self.names.equiv[p.index()] = NamePointer(
                            self.identifiers.chop_hash[h as usize] as i32,
                        )
                        .0 as u16;
                    self.identifiers.chop_hash[h as usize] = p.0 as u16;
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
                i = self.identifiers.id_first;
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
                if self.files.buffer[self.identifiers.id_first as usize] as i32 != 34 {
                    self.names.ilk[p.index()] = t as u16;
                } else {
                    self.names.ilk[p.index()] = NUMERIC as u16;
                    if l - self.identifiers.double_chars == 2 {
                        self.names.equiv[p.index()] = (self
                            .files
                            .buffer[(self.identifiers.id_first + 1) as usize] as i32
                            + 32768) as u16;
                    } else {
                        self.names.equiv[p.index()] = (self.names.string_ptr + 32768).0
                            as u16;
                        l = l - self.identifiers.double_chars - 1;
                        if l > 99 {
                            self.files.term_out.write_ln();
                            self.files
                                .term_out
                                .write_text(b"! Preprocessed string is too long");
                            self.error();
                        }
                        self.names.string_ptr += 1;
                        self.files
                            .pool
                            .write_char(self.chars.xchr[(48 + l / 10) as usize]);
                        self.files
                            .pool
                            .write_char(self.chars.xchr[(48 + l % 10) as usize]);
                        self.names.pool_check_sum = self.names.pool_check_sum
                            + self.names.pool_check_sum + l;
                        while self.names.pool_check_sum > 536870839 {
                            self.names.pool_check_sum -= 536870839;
                        }
                        i = self.identifiers.id_first + 1;
                        while i < self.identifiers.id_loc {
                            self.files
                                .pool
                                .write_char(
                                    self
                                        .chars
                                        .xchr[self.files.buffer[i as usize] as i32 as usize],
                                );
                            self.names.pool_check_sum = self.names.pool_check_sum
                                + self.names.pool_check_sum
                                + self.files.buffer[i as usize] as i32;
                            while self.names.pool_check_sum > 536870839 {
                                self.names.pool_check_sum -= 536870839;
                            }
                            if self.files.buffer[i as usize] as i32 == 34
                                || self.files.buffer[i as usize] as i32 == 64
                            {
                                i += 2;
                            } else {
                                i += 1;
                            };
                        }
                        self.files.pool.write_ln();
                    };
                };
            };
        }
        ret = p;
        Ok(ret)
    }
}
