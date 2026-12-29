//! Part 13: The hash table
//!
//! # §200
//!
//! Symbolic tokens are stored and retrieved by means of a fairly standard hash
//! table algorithm called the method of “coalescing lists” (cf. Algorithm 6.4C
//! in *The Art of Computer Programming*). Once a symbolic token enters the
//! table, it is never removed.
//!
//! The actual sequence of characters forming a symbolic token is
//! stored in the `str_pool` array together with all the other strings. An
//! auxiliary array `hash` consists of items with two halfword fields per
//! word. The first of these, called `next(p)`, points to the next identifier
//! belonging to the same coalesced list as the identifier corresponding to `p`;
//! and the other, called `text(p)`, points to the `str_start` entry for
//! `p`’s identifier. If position `p` of the hash table is empty, we have
//! `text(p)=0`; if position `p` is either empty or the end of a coalesced
//! hash list, we have `next(p)=0`.
//!
//! An auxiliary pointer variable called `hash_used` is maintained in such a
//! way that all locations `p>=hash_used` are nonempty. The global variable
//! `st_count` tells how many symbolic tokens have been defined, if statistics
//! are being kept.
//!
//! The first 256 locations of `hash` are reserved for symbols of length one.
//!
//! There’s a parallel array called `eqtb` that contains the current equivalent
//! values of each symbolic token. The entries of this array consist of
//! two halfwords called `eq_type` (a command code) and `equiv` (a secondary
//! piece of information that qualifies the `eq_type`).
//!
//! # §201
//!
//! Certain entries in the hash table are “frozen” and not redefinable,
//! since they are used in error recovery.
//!
//! # §208
//!
//! The value of `hash_prime` should be roughly 85% of `hash_size`, and it
//! should be a prime number.  The theory of hashing tells us to expect fewer
//! than two table probes, on the average, when the search is successful.
//! \[See J. S. Vitter, *Journal of the ACM 30* (1983), 231–258.\]
//!
//! # §211
//!
//! Many of METAFONT’s primitives need no `equiv`, since they are identifiable
//! by their `eq_type` alone. These primitives are loaded into the hash table
//! as follows:
//!
//! # §212
//!
//! Each primitive has a corresponding inverse, so that it is possible to
//! display the cryptic numeric contents of `eqtb` in symbolic form.
//! Every call of `primitive` in this program is therefore accompanied by some
//! straightforward code that forms part of the `print_cmd_mod` routine
//! explained below.
//!
//! # §213
//!
//! We will deal with the other primitives later, at some point in the program
//! where their `eq_type` and `equiv` values are more meaningful.  For example,
//! the primitives for macro definitions will be loaded when we consider the
//! routines that define macros.
//! It is easy to find where each particular
//! primitive was treated by looking in the index at the end; for example, the
//! section where `"def"` entered `eqtb` is listed under ‘`def` primitive’.
use super::*;
/// Hashing actually starts here.
///
/// §200
pub const HASH_BASE: i32 = 257;
impl Mf {
    /// Link for coalesced lists.
    ///
    /// §200
    pub fn next(&self, p: i32) -> i32 {
        self.hash[(p - 1) as usize].lh()
    }
    /// Link for coalesced lists.
    ///
    /// §200
    pub fn set_next(&mut self, p: i32, v: i32) {
        self.hash[(p - 1) as usize].set_lh(v);
    }
    /// String number for symbolic token name.
    ///
    /// §200
    pub fn text(&self, p: i32) -> i32 {
        self.hash[(p - 1) as usize].rh()
    }
    /// String number for symbolic token name.
    ///
    /// §200
    pub fn set_text(&mut self, p: i32, v: i32) {
        self.hash[(p - 1) as usize].set_rh(v);
    }
    /// The current “meaning” of a symbolic token.
    ///
    /// §200
    pub fn eq_type(&self, p: i32) -> i32 {
        self.eqtb[(p - 1) as usize].lh()
    }
    /// The current “meaning” of a symbolic token.
    ///
    /// §200
    pub fn set_eq_type(&mut self, p: i32, v: i32) {
        self.eqtb[(p - 1) as usize].set_lh(v);
    }
    /// Parametric part of a token’s meaning.
    ///
    /// §200
    pub fn equiv(&self, p: i32) -> i32 {
        self.eqtb[(p - 1) as usize].rh()
    }
    /// Parametric part of a token’s meaning.
    ///
    /// §200
    pub fn set_equiv(&mut self, p: i32, v: i32) {
        self.eqtb[(p - 1) as usize].set_rh(v);
    }
    /// Are all positions occupied?
    ///
    /// §200
    pub fn hash_is_full(&self) -> bool {
        self.hash_used == HASH_BASE
    }
    /// Search the hash table.
    ///
    /// Here is the subroutine that searches the hash table for an identifier
    /// that matches a given string of length `l` appearing in `buffer[j.. (j+l-1)]`. If the identifier is not found, it is inserted; hence it
    /// will always be found, and the corresponding hash table address
    /// will be returned.
    ///
    /// §205
    pub fn id_lookup(&mut self, mut j: i32, mut l: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut h: i32 = 0;
        let mut p: i32 = 0;
        let mut k: i32 = 0;
        'l40: {
            if l == 1 {
                p = self.buffer[j as usize] as i32 + 1;
                self.set_text(p, p - 1);
                break 'l40;
            }
            h = self.buffer[j as usize] as i32;
            for i0 in j + 1..=j + l - 1 {
                k = i0;
                h = h + h + self.buffer[k as usize] as i32;
                while h >= HASH_PRIME {
                    h -= HASH_PRIME;
                }
            }
            p = h + HASH_BASE;
            loop {
                if self.text(p) > 0 {
                    if self.length(self.text(p)) == l {
                        if self.str_eq_buf(self.text(p), j) {
                            break 'l40;
                        }
                    }
                }
                if self.next(p) == 0 {
                    if self.text(p) > 0 {
                        loop {
                            if self.hash_is_full() {
                                self.overflow(457, HASH_SIZE);
                            }
                            self.hash_used -= 1;
                            if self.text(self.hash_used) == 0 {
                                break;
                            }
                        };
                        self.set_next(p, self.hash_used);
                        p = self.hash_used;
                    }
                    if self.pool_ptr + l > self.max_pool_ptr {
                        if self.pool_ptr + l > POOL_SIZE {
                            self.overflow(257, POOL_SIZE - self.init_pool_ptr);
                        }
                        self.max_pool_ptr = self.pool_ptr + l;
                    }
                    for i1 in j..=j + l - 1 {
                        k = i1;
                        self.str_pool[self.pool_ptr as usize] = self
                            .buffer[k as usize] as i32 as u8;
                        self.pool_ptr += 1;
                    }
                    let t2 = self.make_string();
                    self.set_text(p, t2);
                    self.str_ref[self.text(p) as usize] = MAX_STR_REF as u8;
                    break 'l40;
                }
                p = self.next(p);
            };
        };
        ret = p;
        ret
    }
    /// We need to put METAFONT’s “primitive” symbolic tokens into the hash
    /// table, together with their command code (which will be the `eq_type`)
    /// and an operand (which will be the `equiv`). The `primitive` procedure
    /// does this, in a way that no METAFONT user can. The global value `cur_sym`
    /// contains the new `eqtb` pointer after `primitive` has acted.
    ///
    /// §210
    pub fn primitive(&mut self, mut s: i32, mut c: i32, mut o: i32) {
        let mut k: i32 = 0;
        let mut j: i32 = 0;
        let mut l: i32 = 0;
        k = self.str_start[s as usize] as i32;
        l = self.str_start[(s + 1) as usize] as i32 - k;
        for i0 in 0..=l - 1 {
            j = i0;
            self.buffer[j as usize] = self.str_pool[(k + j) as usize] as i32 as u8;
        }
        self.cur_sym = self.id_lookup(0, l);
        if s >= 256 {
            self.flush_string(self.str_ptr - 1);
            self.set_text(self.cur_sym, s);
        }
        self.set_eq_type(self.cur_sym, c);
        self.set_equiv(self.cur_sym, o);
    }
}
