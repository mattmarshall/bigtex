//! The hash table of symbolic tokens and their equivalents.
//!
//! Methods of [`Mf`]:
//!
//! - [`primitive`](crate::Mf::primitive): We need to put METAFONT’s “primitive” symbolic tokens into the hash table, together with their command code (which will be the `eq_type`) and an operand (which will be the `equiv`).
//!
//! # The hash table
//!
//! Part 13 of the book, §200 to §213.
//!
//! ## §200
//!
//! Symbolic tokens are stored and retrieved by means of a fairly standard hash
//! table algorithm called the method of “coalescing lists” (cf. Algorithm 6.4C
//! in *The Art of Computer Programming*). Once a symbolic token enters the
//! table, it is never removed.
//!
//! The actual sequence of characters forming a symbolic token is
//! stored in the [`str_pool`] array together with all the other strings. An
//! auxiliary array [`hash`] consists of items with two halfword fields per
//! word. The first of these, called [`next(p)`], points to the next identifier
//! belonging to the same coalesced list as the identifier corresponding to `p`;
//! and the other, called [`text(p)`], points to the [`str_start`] entry for
//! `p`’s identifier. If position `p` of the hash table is empty, we have
//! `text(p)=0`; if position `p` is either empty or the end of a coalesced
//! hash list, we have `next(p)=0`.
//!
//! An auxiliary pointer variable called [`hash_used`] is maintained in such a
//! way that all locations `p>=hash_used` are nonempty. The global variable
//! [`st_count`] tells how many symbolic tokens have been defined, if statistics
//! are being kept.
//!
//! The first 256 locations of [`hash`] are reserved for symbols of length one.
//!
//! There’s a parallel array called [`eqtb`] that contains the current equivalent
//! values of each symbolic token. The entries of this array consist of
//! two halfwords called [`eq_type`] (a command code) and [`equiv`] (a secondary
//! piece of information that qualifies the [`eq_type`]).
//!
//! ## §201
//!
//! Certain entries in the hash table are “frozen” and not redefinable,
//! since they are used in error recovery.
//!
//! ## §208
//!
//! The value of [`hash_prime`] should be roughly 85% of [`hash_size`], and it
//! should be a prime number.  The theory of hashing tells us to expect fewer
//! than two table probes, on the average, when the search is successful.
//! \[See J. S. Vitter, *Journal of the ACM 30* (1983), 231–258.\]
//!
//! ## §211
//!
//! Many of METAFONT’s primitives need no [`equiv`], since they are identifiable
//! by their [`eq_type`] alone. These primitives are loaded into the hash table
//! as follows:
//!
//! ## §212
//!
//! Each primitive has a corresponding inverse, so that it is possible to
//! display the cryptic numeric contents of [`eqtb`] in symbolic form.
//! Every call of [`primitive`] in this program is therefore accompanied by some
//! straightforward code that forms part of the [`print_cmd_mod`] routine
//! explained below.
//!
//! ## §213
//!
//! We will deal with the other primitives later, at some point in the program
//! where their [`eq_type`] and [`equiv`] values are more meaningful.  For example,
//! the primitives for macro definitions will be loaded when we consider the
//! routines that define macros.
//! It is easy to find where each particular
//! primitive was treated by looking in the index at the end; for example, the
//! section where `"def"` entered [`eqtb`] is listed under ‘`def` primitive’.
//!
//! [`eq_type`]: crate::symbols::Symbols::eq_type
//! [`eqtb`]: field@crate::symbols::Symbols::eqtb
//! [`equiv`]: crate::symbols::Symbols::equiv
//! [`hash`]: field@crate::symbols::Symbols::hash
//! [`hash_prime`]: crate::config::HASH_PRIME
//! [`hash_size`]: crate::config::HASH_SIZE
//! [`hash_used`]: field@crate::symbols::Symbols::hash_used
//! [`next(p)`]: crate::symbols::Symbols::next
//! [`primitive`]: crate::Mf::primitive
//! [`print_cmd_mod`]: crate::Mf::print_cmd_mod
//! [`st_count`]: field@crate::symbols::Symbols::st_count
//! [`str_pool`]: field@crate::strings::StringPool::str_pool
//! [`str_start`]: field@crate::strings::StringPool::str_start
//! [`text(p)`]: crate::symbols::Symbols::text

use crate::Mf;
use crate::config::{HASH_PRIME, HASH_SIZE, POOL_SIZE};
use crate::strings::{MAX_STR_REF, PoolPointer, StringPool};
use crate::errors::Exit;
use crate::memory::Pointer;
use crate::memory::word::TwoHalves;
use crate::input::Input;
use crate::input::lexer::CurCmd;
use pascal_rt::boxed;

pub mod commands;
pub mod groups;

/// Hashing actually starts here.
///
/// §200
pub const HASH_BASE: i32 = 257;

/// The hash table of symbolic tokens and their equivalents.
pub struct Symbols {
    /// Allocation pointer for [`hash`].
    ///
    /// §200
    ///
    /// [`hash`]: field@crate::symbols::Symbols::hash
    pub hash_used: Pointer,
    /// Total number of known identifiers.
    ///
    /// §200
    pub st_count: i32,
    /// The hash table.
    ///
    /// §201
    pub hash: Box<[TwoHalves]>,
    /// The equivalents.
    ///
    /// §201
    pub eqtb: Box<[TwoHalves]>,
}

impl Default for Symbols {
    fn default() -> Self {
        Symbols {
            hash_used: Pointer(0),
            st_count: 0,
            hash: boxed(2369),
            eqtb: boxed(2369),
        }
    }
}

impl Symbols {
    /// Link for coalesced lists.
    ///
    /// §200
    pub fn next(&self, p: Pointer) -> Pointer {
        Pointer(self.hash[(p.0 - 1) as usize].lh as i32)
    }

    /// Link for coalesced lists.
    ///
    /// §200
    pub fn set_next(&mut self, p: Pointer, v: Pointer) {
        self.hash[(p.0 - 1) as usize].lh = v.0 as u16;
    }

    /// String number for symbolic token name.
    ///
    /// §200
    pub fn text(&self, p: Pointer) -> i32 {
        self.hash[(p.0 - 1) as usize].rh as i32
    }

    /// String number for symbolic token name.
    ///
    /// §200
    pub fn set_text(&mut self, p: Pointer, v: i32) {
        self.hash[(p.0 - 1) as usize].rh = v as u16;
    }

    /// The current “meaning” of a symbolic token.
    ///
    /// §200
    pub fn eq_type(&self, p: Pointer) -> CurCmd {
        CurCmd(self.eqtb[(p.0 - 1) as usize].lh as i32)
    }

    /// The current “meaning” of a symbolic token.
    ///
    /// §200
    pub fn set_eq_type(&mut self, p: Pointer, v: CurCmd) {
        self.eqtb[(p.0 - 1) as usize].lh = v.0 as u16;
    }

    /// Parametric part of a token’s meaning.
    ///
    /// §200
    pub fn equiv(&self, p: Pointer) -> Pointer {
        Pointer(self.eqtb[(p.0 - 1) as usize].rh as i32)
    }

    /// Parametric part of a token’s meaning.
    ///
    /// §200
    pub fn set_equiv(&mut self, p: Pointer, v: Pointer) {
        self.eqtb[(p.0 - 1) as usize].rh = v.0 as u16;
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
    pub fn id_lookup(
        &mut self,
        mut j: i32,
        mut l: i32,
        input: &mut Input,
        strings: &mut StringPool,
    ) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut h: i32 = 0;
        let mut p: Pointer = Pointer(0);
        let mut k: Pointer = Pointer(0);
        'l40: {
            if l == 1 {
                p = Pointer(input.buffer[j as usize] as i32 + 1);
                self.set_text(p, (p - 1).0);
                break 'l40;
            }
            h = input.buffer[j as usize] as i32;
            for i0 in j + 1..=j + l - 1 {
                k = Pointer(i0);
                h = h + h + input.buffer[k.index()] as i32;
                while h >= HASH_PRIME {
                    h -= HASH_PRIME;
                }
            }
            p = Pointer(h + HASH_BASE);
            loop {
                if self.text(p) > 0 {
                    if strings.length(self.text(p)) == l {
                        if strings.str_eq_buf(self.text(p), j, input) {
                            break 'l40;
                        }
                    }
                }
                if self.next(p) == 0 {
                    if self.text(p) > 0 {
                        loop {
                            if self.hash_is_full() {
                                return Err(Exit::Overflow(457, HASH_SIZE));
                            }
                            self.hash_used -= 1;
                            if self.text(self.hash_used) == 0 {
                                break;
                            }
                        };
                        self.set_next(p, self.hash_used);
                        p = self.hash_used;
                    }
                    if strings.pool_ptr + l > strings.max_pool_ptr {
                        if strings.pool_ptr + l > POOL_SIZE {
                            return Err(
                                Exit::Overflow(257, POOL_SIZE - strings.init_pool_ptr.0),
                            );
                        }
                        strings.max_pool_ptr = strings.pool_ptr + l;
                    }
                    for i1 in j..=j + l - 1 {
                        k = Pointer(i1);
                        strings.str_pool[strings.pool_ptr.index()] = input
                            .buffer[k.index()] as i32 as u8;
                        strings.pool_ptr += 1;
                    }
                    let t2 = strings.make_string()?;
                    self.set_text(p, t2);
                    strings.str_ref[self.text(p) as usize] = MAX_STR_REF as u8;
                    break 'l40;
                }
                p = self.next(p);
            };
        };
        ret = p;
        Ok(ret)
    }
}

/// # The hash table of symbolic tokens and their equivalents
///
/// See [`symbols`](crate::symbols).
impl Mf {
    /// We need to put METAFONT’s “primitive” symbolic tokens into the hash
    /// table, together with their command code (which will be the [`eq_type`])
    /// and an operand (which will be the [`equiv`]). The `primitive` procedure
    /// does this, in a way that no METAFONT user can. The global value [`cur_sym`]
    /// contains the new [`eqtb`] pointer after `primitive` has acted.
    ///
    /// §210
    ///
    /// [`cur_sym`]: field@crate::input::lexer::Scanner::cur_sym
    /// [`eq_type`]: crate::symbols::Symbols::eq_type
    /// [`eqtb`]: field@crate::symbols::Symbols::eqtb
    /// [`equiv`]: crate::symbols::Symbols::equiv
    pub fn primitive(
        &mut self,
        mut s: i32,
        mut c: CurCmd,
        mut o: i32,
    ) -> Result<(), Exit> {
        let mut k: PoolPointer = PoolPointer(0);
        let mut j: i32 = 0;
        let mut l: i32 = 0;
        k = PoolPointer(self.strings.str_start[s as usize] as i32);
        l = PoolPointer(self.strings.str_start[(s + 1) as usize] as i32) - k;
        for i0 in 0..=l - 1 {
            j = i0;
            self.input.buffer[j as usize] = self.strings.str_pool[(k + j).index()] as i32
                as u8;
        }
        self.scanner.cur_sym = self
            .symbols
            .id_lookup(0, l, &mut self.input, &mut self.strings)?;
        if s >= 256 {
            self.strings.flush_string(self.strings.str_ptr - 1);
            self.symbols.set_text(self.scanner.cur_sym, s);
        }
        self.symbols.set_eq_type(self.scanner.cur_sym, c);
        self.symbols.set_equiv(self.scanner.cur_sym, Pointer(o));
        Ok(())
    }
}
