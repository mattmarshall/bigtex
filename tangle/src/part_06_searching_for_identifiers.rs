//! Part 6: Searching for identifiers
//!
//! # §50
//!
//! The hash table described above is updated by the `id_lookup` procedure,
//! which finds a given identifier and returns a pointer to its index in
//! `byte_start`. If the identifier was not already present, it is inserted with
//! a given `ilk` code; and an error message is printed if the identifier is being
//! doubly defined.
//!
//! Because of the way `TANGLE`’s scanning mechanism works, it is most convenient
//! to let `id_lookup` search for an identifier that is present in the `buffer`
//! array. Two other global variables specify its position in the buffer: the
//! first character is `buffer[id_first]`, and the last is `buffer[id_loc-1]`.
//! Furthermore, if the identifier is really a string, the global variable
//! `double_chars` tells how many of the characters in the buffer appear
//! twice (namely `@@` and `""`), since this additional information makes
//! it easy to calculate the true length of the string. The final double-quote
//! of the string is not included in its “identifier,” but the first one is,
//! so the string length is `id_loc-id_first-double_chars-1`.
//!
//! We have mentioned that `normal` identifiers belong to two hash tables,
//! one for their true names as they appear in the `WEB` file and the other
//! when they have been reduced to their first `unambig_length` characters.
//! The hash tables are kept by the method of simple chaining, where the
//! heads of the individual lists appear in the `hash` and `chop_hash` arrays.
//! If `h` is a hash code, the primary hash table list starts at `hash[h]` and
//! proceeds through `link` pointers; the secondary hash table list starts at
//! `chop_hash[h]` and proceeds through `equiv` pointers. Of course, the same
//! identifier will probably have two different values of `h`.
//!
//! The `id_lookup` procedure uses an auxiliary array called `chopped_id` to
//! contain up to `unambig_length` characters of the current identifier, if
//! it is necessary to compute the secondary hash code. (This array could be
//! declared local to `id_lookup`, but in general we are making all array
//! declarations global in this program, because some compilers and some machine
//! architectures make dynamic array allocation inefficient.)
//!
//! # §51
//!
//! Initially all the hash lists are empty.
//!
//! # §54
//!
//! A simple hash code is used: If the sequence of
//! ASCII codes is `c_1c_2…c_n`, its hash value will be
//!
//! ~~~text
//! (2^(n-1)c_1+2^(n-2)c_2+⋯+c_n)  mod  hash_size.
//! ~~~
//!
//! # §55
//!
//! If the identifier is new, it will be placed in position `p=name_ptr`,
//! otherwise `p` will point to its existing location.
//!
//! # §58
//!
//! The following routine, which is called into play when it is necessary to
//! look at the secondary hash table, computes the same hash function as before
//! (but on the chopped data), and places a zero after the chopped identifier
//! in `chopped_id` to serve as a convenient sentinel.
//!
//! # §59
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
//! # §60
//!
//! When we have to remove a secondary hash entry, because a `normal` identifier
//! is changing to another `ilk`, the hash code `h` and chopped identifier have
//! already been computed.
//!
//! # §61
//!
//! The following routine could make good use of a generalized `pack` procedure
//! that puts items into just part of a packed array instead of the whole thing.
//!
//! # §64
//!
//! We compute the string pool check sum by working modulo a prime number
//! that is large but not so large that overflow might occur.
use super::*;
impl Tangle {
    /// Finds current identifier.
    ///
    /// Here now is the main procedure for finding identifiers (and strings).
    /// The parameter `t` is set to `normal` except when the identifier is
    /// a macro name that is just being defined; in the latter case, `t` will be
    /// `numeric`, `simple`, or `parametric`.
    ///
    /// §53
    pub fn id_lookup(&mut self, mut t: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut c: i32 = 0;
        let mut i: i32 = 0;
        let mut h: i32 = 0;
        let mut k: i32 = 0;
        let mut w: i32 = 0;
        let mut l: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut s: i32 = 0;
        'l31: {
            l = self.id_loc - self.id_first;
            h = self.buffer[self.id_first as usize] as i32;
            i = self.id_first + 1;
            while i < self.id_loc {
                h = (h + h + self.buffer[i as usize] as i32) % HASH_SIZE;
                i += 1;
            }
            p = self.hash[h as usize] as i32;
            while p != 0 {
                if self.byte_start[(p + WW) as usize] as i32
                    - self.byte_start[p as usize] as i32 == l
                {
                    i = self.id_first;
                    k = self.byte_start[p as usize] as i32;
                    w = p % WW;
                    while i < self.id_loc
                        && self.buffer[i as usize] as i32
                            == self.byte_mem[w as usize][k as usize] as i32
                    {
                        i += 1;
                        k += 1;
                    }
                    if i == self.id_loc {
                        break 'l31;
                    }
                }
                p = self.link[p as usize] as i32;
            }
            p = self.name_ptr;
            self.link[p as usize] = self.hash[h as usize] as i32 as u16;
            self.hash[h as usize] = p as u16;
        };
        if p == self.name_ptr || t != NORMAL {
            if p != self.name_ptr && t != NORMAL
                && self.ilk[p as usize] as i32 == NORMAL
                || p == self.name_ptr && t == NORMAL
                    && self.buffer[self.id_first as usize] as i32 != 34
            {
                i = self.id_first;
                s = 0;
                h = 0;
                while i < self.id_loc && s < UNAMBIG_LENGTH {
                    if self.buffer[i as usize] as i32 != 95 {
                        if self.buffer[i as usize] as i32 >= 97 {
                            self.chopped_id[s as usize] = (self.buffer[i as usize]
                                as i32 - 32) as u8;
                        } else {
                            self.chopped_id[s as usize] = self.buffer[i as usize] as i32
                                as u8;
                        };
                        h = (h + h + self.chopped_id[s as usize] as i32) % HASH_SIZE;
                        s += 1;
                    }
                    i += 1;
                }
                self.chopped_id[s as usize] = 0;
            }
            if p != self.name_ptr {
                if self.ilk[p as usize] as i32 == NORMAL {
                    if t == NUMERIC {
                        self.term_out.write_ln();
                        self.term_out
                            .write_text(b"! This identifier has already appeared");
                        self.error();
                    }
                    q = self.chop_hash[h as usize] as i32;
                    if q == p {
                        self.chop_hash[h as usize] = self.equiv[p as usize] as i32
                            as u16;
                    } else {
                        while self.equiv[q as usize] as i32 != p {
                            q = self.equiv[q as usize] as i32;
                        }
                        self.equiv[q as usize] = self.equiv[p as usize] as i32
                            as u16;
                    };
                } else {
                    self.term_out.write_ln();
                    self.term_out
                        .write_text(b"! This identifier was defined before");
                    self.error();
                };
                self.ilk[p as usize] = t as u16;
            } else {
                if t == NORMAL && self.buffer[self.id_first as usize] as i32 != 34 {
                    q = self.chop_hash[h as usize] as i32;
                    while q != 0 {
                        'l32: {
                            k = self.byte_start[q as usize] as i32;
                            s = 0;
                            w = q % WW;
                            while k < self.byte_start[(q + WW) as usize] as i32
                                && s < UNAMBIG_LENGTH
                            {
                                c = self.byte_mem[w as usize][k as usize] as i32;
                                if c != 95 {
                                    if c >= 97 {
                                        c -= 32;
                                    }
                                    if self.chopped_id[s as usize] as i32 != c {
                                        break 'l32;
                                    }
                                    s += 1;
                                }
                                k += 1;
                            }
                            if k == self.byte_start[(q + WW) as usize] as i32
                                && self.chopped_id[s as usize] as i32 != 0
                            {
                                break 'l32;
                            }
                            self.term_out.write_ln();
                            self.term_out.write_text(b"! Identifier conflict with ");
                            for i0 in self.byte_start[q as usize]
                                as i32..=self.byte_start[(q + WW) as usize] as i32 - 1
                            {
                                k = i0;
                                self.term_out
                                    .write_char(
                                        self
                                            .xchr[self.byte_mem[w as usize][k as usize] as i32 as usize],
                                    );
                            }
                            self.error();
                            q = 0;
                        };
                        q = self.equiv[q as usize] as i32;
                    }
                    self.equiv[p as usize] = self.chop_hash[h as usize] as i32
                        as u16;
                    self.chop_hash[h as usize] = p as u16;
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
                i = self.id_first;
                while i < self.id_loc {
                    self.byte_mem[w as usize][k as usize] = self.buffer[i as usize]
                        as i32 as u8;
                    k += 1;
                    i += 1;
                }
                self.byte_ptr[w as usize] = k as u16;
                self.byte_start[(self.name_ptr + WW) as usize] = k as u16;
                self.name_ptr += 1;
                if self.buffer[self.id_first as usize] as i32 != 34 {
                    self.ilk[p as usize] = t as u16;
                } else {
                    self.ilk[p as usize] = NUMERIC as u16;
                    if l - self.double_chars == 2 {
                        self.equiv[p as usize] = (self
                            .buffer[(self.id_first + 1) as usize] as i32 + 32768)
                            as u16;
                    } else {
                        self.equiv[p as usize] = (self.string_ptr + 32768) as u16;
                        l = l - self.double_chars - 1;
                        if l > 99 {
                            self.term_out.write_ln();
                            self.term_out
                                .write_text(b"! Preprocessed string is too long");
                            self.error();
                        }
                        self.string_ptr += 1;
                        self.pool.write_char(self.xchr[(48 + l / 10) as usize]);
                        self.pool.write_char(self.xchr[(48 + l % 10) as usize]);
                        self.pool_check_sum = self.pool_check_sum
                            + self.pool_check_sum + l;
                        while self.pool_check_sum > 536870839 {
                            self.pool_check_sum -= 536870839;
                        }
                        i = self.id_first + 1;
                        while i < self.id_loc {
                            self.pool
                                .write_char(
                                    self.xchr[self.buffer[i as usize] as i32 as usize],
                                );
                            self.pool_check_sum = self.pool_check_sum
                                + self.pool_check_sum + self.buffer[i as usize] as i32;
                            while self.pool_check_sum > 536870839 {
                                self.pool_check_sum -= 536870839;
                            }
                            if self.buffer[i as usize] as i32 == 34
                                || self.buffer[i as usize] as i32 == 64
                            {
                                i += 2;
                            } else {
                                i += 1;
                            };
                        }
                        self.pool.write_ln();
                    };
                };
            };
        }
        ret = p;
        ret
    }
}
