//! The hash table of control sequences.
//!
//! Methods of [`Tex`]:
//!
//! - [`primitive`](crate::Tex::primitive): We need to put TeX’s “primitive” control sequences into the hash table, together with their command code (which will be the `eq_type`) and an operand (which will be the `equiv`).
//!
//! # The hash table
//!
//! Part 18 of the book, §259 to §270.
//!
//! ## §259
//!
//! Control sequences are stored and retrieved by means of a fairly standard hash
//! table algorithm called the method of “coalescing lists” (cf. Algorithm 6.4C
//! in *The Art of Computer Programming*). Once a control sequence enters the
//! table, it is never removed, because there are complicated situations
//! involving `\gdef` where the removal of a control sequence at the end of
//! a group would be a mistake preventable only by the introduction of a
//! complicated reference-count mechanism.
//!
//! The actual sequence of letters forming a control sequence identifier is
//! stored in the [`str_pool`] array together with all the other strings. An
//! auxiliary array [`hash`] consists of items with two halfword fields per
//! word. The first of these, called [`next(p)`], points to the next identifier
//! belonging to the same coalesced list as the identifier corresponding to `p`;
//! and the other, called [`text(p)`], points to the [`str_start`] entry for
//! `p`’s identifier. If position `p` of the hash table is empty, we have
//! `text(p)=0`; if position `p` is either empty or the end of a coalesced
//! hash list, we have `next(p)=0`. An auxiliary pointer variable called
//! [`hash_used`] is maintained in such a way that all locations `p>=hash_used`
//! are nonempty. The global variable [`cs_count`] tells how many multiletter
//! control sequences have been defined, if statistics are being kept.
//!
//! A global boolean variable called [`no_new_control_sequence`] is set to
//! `true` during the time that new hash table entries are forbidden.
//!
//! ## §264
//!
//! The value of [`hash_prime`] should be roughly 85% of [`hash_size`], and it
//! should be a prime number.  The theory of hashing tells us to expect fewer
//! than two table probes, on the average, when the search is successful.
//! \[See J. S. Vitter, *Journal of the ACM 30* (1983), 231–258.\]
//!
//! ## §268
//!
//! Many of TeX’s primitives need no [`equiv`], since they are identifiable
//! by their [`eq_type`] alone. These primitives are loaded into the hash table
//! as follows:
//!
//! ## §269
//!
//! Each primitive has a corresponding inverse, so that it is possible to
//! display the cryptic numeric contents of [`eqtb`] in symbolic form.
//! Every call of [`primitive`] in this program is therefore accompanied by some
//! straightforward code that forms part of the [`print_cmd_chr`] routine
//! below.
//!
//! ## §270
//!
//! We will deal with the other primitives later, at some point in the program
//! where their [`eq_type`] and [`equiv`] values are more meaningful.  For example,
//! the primitives for math mode will be loaded when we consider the routines
//! that deal with formulas. It is easy to find where each particular
//! primitive was treated by looking in the index at the end; for example, the
//! section where `"radical"` entered [`eqtb`] is listed under ‘`\radical`
//! primitive’. (Primitives consisting of a single nonalphabetic character,
//! like ‘`\/`’, are listed under ‘Single-character primitives’.)
//!
//! Meanwhile, this is a convenient place to catch up on something we were unable
//! to do before the hash table was defined:
//!
//! [`cs_count`]: field@crate::equivalents::Equivalents::cs_count
//! [`eq_type`]: crate::equivalents::Equivalents::eq_type
//! [`eqtb`]: field@crate::equivalents::Equivalents::eqtb
//! [`equiv`]: crate::equivalents::Equivalents::equiv
//! [`hash`]: field@crate::equivalents::Equivalents::hash
//! [`hash_prime`]: crate::config::HASH_PRIME
//! [`hash_size`]: crate::config::HASH_SIZE
//! [`hash_used`]: field@crate::equivalents::Equivalents::hash_used
//! [`next(p)`]: crate::equivalents::Equivalents::next
//! [`no_new_control_sequence`]: field@crate::equivalents::Equivalents::no_new_control_sequence
//! [`primitive`]: crate::Tex::primitive
//! [`print_cmd_chr`]: crate::Tex::print_cmd_chr
//! [`str_pool`]: field@crate::strings::StringPool::str_pool
//! [`str_start`]: field@crate::strings::StringPool::str_start
//! [`text(p)`]: crate::equivalents::Equivalents::text

use crate::Tex;
use crate::config::{HASH_PRIME, HASH_SIZE, POOL_SIZE};
use crate::strings::{PoolPointer, StrNumber, StringPool};
use crate::print::Printer;
use crate::errors::Exit;
use crate::memory::Pointer;
use crate::commands::{CurCmd, LETTER};
use crate::equivalents::{
    ACTIVE_BASE, Equivalents, FONT_ID_BASE, HASH_BASE, LEVEL_ONE, NULL_CS, SINGLE_BASE,
    UNDEFINED_CONTROL_SEQUENCE,
};
use crate::input::Input;

impl Equivalents {
    /// Link for coalesced lists.
    ///
    /// §259
    pub fn next(&self, p: Pointer) -> Pointer {
        Pointer(self.hash[(p.0 - 514) as usize].lh())
    }

    /// Link for coalesced lists.
    ///
    /// §259
    pub fn set_next(&mut self, p: Pointer, v: Pointer) {
        self.hash[(p.0 - 514) as usize].set_lh(v.0);
    }

    /// String number for control sequence name.
    ///
    /// §259
    pub fn text(&self, p: i32) -> StrNumber {
        StrNumber(self.hash[(p - 514) as usize].rh())
    }

    /// String number for control sequence name.
    ///
    /// §259
    pub fn set_text(&mut self, p: i32, v: StrNumber) {
        self.hash[(p - 514) as usize].set_rh(v.0);
    }

    /// Test if all positions are occupied.
    ///
    /// §259
    pub fn hash_is_full(&self) -> bool {
        self.hash_used == HASH_BASE
    }

    /// A frozen font identifier’s name.
    ///
    /// §259
    pub fn font_id_text(&self, p: i32) -> StrNumber {
        self.text(FONT_ID_BASE + p)
    }

    /// A frozen font identifier’s name.
    ///
    /// §259
    pub fn set_font_id_text(&mut self, p: i32, v: StrNumber) {
        self.set_text(FONT_ID_BASE + p, v);
    }

    /// Prints a control sequence.
    ///
    /// Here is a similar procedure; it avoids the error checks, and it never
    /// prints a space after the control sequence.
    ///
    /// §266
    pub fn sprint_cs(
        &mut self,
        mut p: Pointer,
        printer: &mut Printer,
        strings: &mut StringPool,
    ) {
        if p < HASH_BASE {
            if p < SINGLE_BASE {
                printer.print((p - ACTIVE_BASE).0, self, strings);
            } else if p < NULL_CS {
                printer.print_esc(StrNumber((p - SINGLE_BASE).0), self, strings);
            } else {
                printer.print_esc(StrNumber(503), self, strings);
                printer.print_esc(StrNumber(504), self, strings);
            };
        } else {
            printer.print_esc(self.text(p.0), self, strings);
        };
    }
}

impl StringPool {
    /// Prints a purported control sequence.
    ///
    /// Single-character control sequences do not need to be looked up in a hash
    /// table, since we can use the character code itself as a direct address.
    /// The procedure `print_cs` prints the name of a control sequence, given
    /// a pointer to its address in [`eqtb`]. A space is printed after the name
    /// unless it is a single nonletter or an active character. This procedure
    /// might be invoked with invalid data, so it is “extra robust.” The
    /// individual characters must be printed one at a time using [`print`], since
    /// they may be unprintable.
    ///
    /// §265
    ///
    /// [`eqtb`]: field@crate::equivalents::Equivalents::eqtb
    /// [`print`]: crate::print::Printer::print
    pub fn print_cs(
        &mut self,
        mut p: i32,
        equivalents: &mut Equivalents,
        printer: &mut Printer,
    ) {
        if p < HASH_BASE {
            if p >= SINGLE_BASE {
                if p == NULL_CS {
                    printer.print_esc(StrNumber(503), equivalents, self);
                    printer.print_esc(StrNumber(504), equivalents, self);
                    printer.print_char(32, equivalents, self);
                } else {
                    printer.print_esc(StrNumber(p - SINGLE_BASE), equivalents, self);
                    if equivalents.cat_code(p - SINGLE_BASE) == LETTER {
                        printer.print_char(32, equivalents, self);
                    }
                };
            } else if p < ACTIVE_BASE {
                printer.print_esc(StrNumber(505), equivalents, self);
            } else {
                printer.print(p - ACTIVE_BASE, equivalents, self);
            };
        } else if p >= UNDEFINED_CONTROL_SEQUENCE {
            printer.print_esc(StrNumber(505), equivalents, self);
        } else if equivalents.text(p) < 0 || equivalents.text(p) >= self.str_ptr {
            printer.print_esc(StrNumber(506), equivalents, self);
        } else {
            printer.print_esc(equivalents.text(p), equivalents, self);
            printer.print_char(32, equivalents, self);
        };
    }

    /// Search the hash table.
    ///
    /// Here is the subroutine that searches the hash table for an identifier
    /// that matches a given string of length `l>1` appearing in `buffer[j.. (j+l-1)]`. If the identifier is found, the corresponding hash table address
    /// is returned. Otherwise, if the global variable [`no_new_control_sequence`]
    /// is `true`, the dummy address [`undefined_control_sequence`] is returned.
    /// Otherwise the identifier is inserted into the hash table and its location
    /// is returned.
    ///
    /// §262
    ///
    /// [`no_new_control_sequence`]: field@crate::equivalents::Equivalents::no_new_control_sequence
    /// [`undefined_control_sequence`]: crate::equivalents::UNDEFINED_CONTROL_SEQUENCE
    pub fn id_lookup(
        &mut self,
        mut j: i32,
        mut l: i32,
        equivalents: &mut Equivalents,
        input: &mut Input,
    ) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut h: i32 = 0;
        let mut d: i32 = 0;
        let mut p: Pointer = Pointer(0);
        let mut k: Pointer = Pointer(0);
        h = input.buffer[j as usize] as i32;
        for i0 in j + 1..=j + l - 1 {
            k = Pointer(i0);
            h = h + h + input.buffer[k.index()] as i32;
            while h >= HASH_PRIME {
                h -= HASH_PRIME;
            }
        }
        p = Pointer(h + HASH_BASE);
        'l40: loop {
            if equivalents.text(p.0) > 0 {
                if self.length(equivalents.text(p.0)) == l {
                    if self.str_eq_buf(equivalents.text(p.0), j, input) {
                        break 'l40;
                    }
                }
            }
            if equivalents.next(p) == 0 {
                if equivalents.no_new_control_sequence {
                    p = Pointer(UNDEFINED_CONTROL_SEQUENCE);
                } else {
                    if equivalents.text(p.0) > 0 {
                        loop {
                            if equivalents.hash_is_full() {
                                return Err(Exit::Overflow(StrNumber(502), HASH_SIZE));
                            }
                            equivalents.hash_used -= 1;
                            if equivalents.text(equivalents.hash_used.0) == 0 {
                                break;
                            }
                        };
                        equivalents.set_next(p, equivalents.hash_used);
                        p = equivalents.hash_used;
                    }
                    if self.pool_ptr + l > POOL_SIZE {
                        return Err(
                            Exit::Overflow(
                                StrNumber(257),
                                POOL_SIZE - self.init_pool_ptr.0,
                            ),
                        );
                    }
                    d = self.cur_length();
                    while self.pool_ptr > self.str_start[self.str_ptr.index()] {
                        self.pool_ptr -= 1;
                        self.str_pool[(self.pool_ptr + l).index()] = self
                            .str_pool[self.pool_ptr.index()] as i32 as u8;
                    }
                    for i1 in j..=j + l - 1 {
                        k = Pointer(i1);
                        self.str_pool[self.pool_ptr.index()] = input.buffer[k.index()]
                            as i32 as u8;
                        self.pool_ptr += 1;
                    }
                    let t2 = self.make_string()?;
                    equivalents.set_text(p.0, t2);
                    self.pool_ptr += d;
                    equivalents.cs_count += 1;
                };
                break 'l40;
            }
            p = equivalents.next(p);
        };
        ret = p;
        Ok(ret)
    }
}

/// # The hash table of control sequences
///
/// See [`equivalents::hash`](crate::equivalents::hash).
impl Tex {
    /// We need to put TeX’s “primitive” control sequences into the hash
    /// table, together with their command code (which will be the [`eq_type`])
    /// and an operand (which will be the [`equiv`]). The `primitive` procedure
    /// does this, in a way that no TeX user can. The global value [`cur_val`]
    /// contains the new [`eqtb`] pointer after `primitive` has acted.
    ///
    /// §267
    ///
    /// [`cur_val`]: field@crate::input::scan::Scanner::cur_val
    /// [`eq_type`]: crate::equivalents::Equivalents::eq_type
    /// [`eqtb`]: field@crate::equivalents::Equivalents::eqtb
    /// [`equiv`]: crate::equivalents::Equivalents::equiv
    pub fn primitive(
        &mut self,
        mut s: StrNumber,
        mut c: CurCmd,
        mut o: i32,
    ) -> Result<(), Exit> {
        let mut k: PoolPointer = PoolPointer(0);
        let mut j: i32 = 0;
        let mut l: i32 = 0;
        if s < 256 {
            self.scanner.cur_val = (s + SINGLE_BASE).0;
        } else {
            k = self.strings.str_start[s.index()];
            l = self.strings.str_start[(s + 1).index()] - k;
            for i0 in 0..=l - 1 {
                j = i0;
                self.input.buffer[j as usize] = self.strings.str_pool[(k + j).index()]
                    as i32 as u8;
            }
            self.scanner.cur_val = self
                .strings
                .id_lookup(0, l, &mut self.equivalents, &mut self.input)?
                .0;
            self.strings.str_ptr -= 1;
            self.strings.pool_ptr = self.strings.str_start[self.strings.str_ptr.index()];
            self.equivalents.set_text(self.scanner.cur_val, s);
        };
        self.equivalents.set_eq_level(self.scanner.cur_val, LEVEL_ONE);
        self.equivalents.set_eq_type(self.scanner.cur_val, c);
        self.equivalents.set_equiv(self.scanner.cur_val, o);
        Ok(())
    }
}
