//! Part 6: Searching for identifiers
//!
//! # §55
//!
//! The hash table described above is updated by the `id_lookup` procedure,
//! which finds a given identifier and returns a pointer to its index in
//! `byte_start`. The identifier is supposed to match character by character
//! and it is also supposed to have a given `ilk` code; the same name may be
//! present more than once if it is supposed to appear in the index with
//! different typesetting conventions.
//! If the identifier was not already present, it is inserted into the table.
//!
//! Because of the way `WEAVE`’s scanning mechanism works, it is most convenient
//! to let `id_lookup` search for an identifier that is present in the `buffer`
//! array. Two other global variables specify its position in the buffer: the
//! first character is `buffer[id_first]`, and the last is `buffer[id_loc-1]`.
//!
//! # §56
//!
//! Initially all the hash lists are empty.
//!
//! # §59
//!
//! A simple hash code is used: If the sequence of
//! ASCII codes is `c_1c_2…c_n`, its hash value will be
//!
//! ~~~text
//! (2^(n-1)c_1+2^(n-2)c_2+⋯+c_n)  mod  hash_size.
//! ~~~
//!
//! # §60
//!
//! If the identifier is new, it will be placed in position `p=name_ptr`,
//! otherwise `p` will point to its existing location.
//!
//! # §62
//!
//! When we begin the following segment of the program, `p=name_ptr`.
use super::*;
impl Weave {
    /// Finds current identifier.
    ///
    /// Here now is the main procedure for finding identifiers (and index
    /// entries).  The parameter `t` is set to the desired `ilk` code. The
    /// identifier must either have `ilk=t`, or we must have
    /// `t=normal` and the identifier must be a reserved word.
    ///
    /// §58
    pub fn id_lookup(&mut self, mut t: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut i: i32 = 0;
        let mut h: i32 = 0;
        let mut k: i32 = 0;
        let mut w: i32 = 0;
        let mut l: i32 = 0;
        let mut p: i32 = 0;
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
                    && (self.ilk[p as usize] as i32 == t
                        || t == NORMAL && self.reserved(p))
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
        if p == self.name_ptr {
            w = self.name_ptr % WW;
            if self.byte_ptr[w as usize] as i32 + l > MAX_BYTES {
                self.term_out.write_ln();
                self.term_out.write_text(b"! Sorry, ");
                self.term_out.write_text(b"byte memory");
                self.term_out.write_text(b" capacity exceeded");
                self.error();
                self.history = FATAL_MESSAGE;
                self.jump_out();
            }
            if self.name_ptr + WW > MAX_NAMES {
                self.term_out.write_ln();
                self.term_out.write_text(b"! Sorry, ");
                self.term_out.write_text(b"name");
                self.term_out.write_text(b" capacity exceeded");
                self.error();
                self.history = FATAL_MESSAGE;
                self.jump_out();
            }
            i = self.id_first;
            k = self.byte_ptr[w as usize] as i32;
            while i < self.id_loc {
                self.byte_mem[w as usize][k as usize] = self.buffer[i as usize]
                    as i32 as u8;
                k += 1;
                i += 1;
            }
            self.byte_ptr[w as usize] = k as u16;
            self.byte_start[(self.name_ptr + WW) as usize] = k as u16;
            self.name_ptr += 1;
            self.ilk[p as usize] = t as u16;
            self.xref[p as usize] = 0;
        }
        ret = p;
        ret
    }
}
