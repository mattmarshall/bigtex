//! The hash table of control sequences.
//!
//! Methods of [`Tex`]:
//!
//! - [`primitive`](crate::Tex::primitive): We need to put TeX’s “primitive” control sequences into the hash table, together with their command code (which will be the `eq_type`) and an operand (which will be the `equiv`).
//!
//! # The hash table
//!
//! Part 18 of the book, §280 to §295.
//!
//! ## §280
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
//! ## §281
//!
//! Primitive support needs a few extra variables and definitions
//!
//! ## §286
//!
//! The value of [`hash_prime`] should be roughly 85% of [`hash_size`], and it
//! should be a prime number.  The theory of hashing tells us to expect fewer
//! than two table probes, on the average, when the search is successful.
//! \[See J. S. Vitter, *Journal of the ACM 30* (1983), 231–258.\]
//!
//! ## §289
//!
//! The value of [`prim_prime`] should be roughly 85% of
//! [`prim_size`], and it should be a prime number.
//!
//! ## §293
//!
//! Many of TeX’s primitives need no [`equiv`], since they are identifiable
//! by their [`eq_type`] alone. These primitives are loaded into the hash table
//! as follows:
//!
//! ## §294
//!
//! Each primitive has a corresponding inverse, so that it is possible to
//! display the cryptic numeric contents of [`eqtb`] in symbolic form.
//! Every call of [`primitive`] in this program is therefore accompanied by some
//! straightforward code that forms part of the [`print_cmd_chr`] routine
//! below.
//!
//! ## §295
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
//! [`prim_prime`]: crate::equivalents::hash::PRIM_PRIME
//! [`prim_size`]: crate::equivalents::PRIM_SIZE
//! [`primitive`]: crate::Tex::primitive
//! [`print_cmd_chr`]: crate::Tex::print_cmd_chr
//! [`str_pool`]: field@crate::strings::StringPool::str_pool
//! [`str_start`]: field@crate::strings::StringPool::str_start
//! [`text(p)`]: crate::equivalents::Equivalents::text

use crate::Tex;
use crate::config::{BUF_SIZE, HASH_PRIME, HASH_SIZE, POOL_SIZE};
use crate::strings::{PoolPointer, StrNumber, StringPool};
use crate::print::Printer;
use crate::errors::Exit;
use crate::memory::Pointer;
use crate::commands::{CurCmd, LETTER};
use crate::equivalents::{
    ACTIVE_BASE, Equivalents, FONT_ID_BASE, FROZEN_NULL_FONT, HASH_BASE, LEVEL_ONE, NULL_CS,
    PRIM_EQTB_BASE, PRIM_SIZE, SINGLE_BASE, UNDEFINED_CONTROL_SEQUENCE,
};
use crate::input::Input;
use crate::fonts::InternalFontNumber;

/// 65535 in XeTeX.
///
/// §281
pub const BIGGEST_CHAR: i32 = 255;

/// §281
pub const PRIM_BASE: i32 = 1;

/// About 85% of `primitive_size`.
///
/// §281
pub const PRIM_PRIME: i32 = 1777;

/// §281
pub const UNDEFINED_PRIMITIVE: i32 = 0;

impl Equivalents {
    /// Link for coalesced lists.
    ///
    /// §280
    pub fn next(&self, p: Pointer) -> Pointer {
        Pointer(self.hash[(p.0 - 514) as usize].lh())
    }

    /// Link for coalesced lists.
    ///
    /// §280
    pub fn set_next(&mut self, p: Pointer, v: Pointer) {
        self.hash[(p.0 - 514) as usize].set_lh(v.0);
    }

    /// String number for control sequence name.
    ///
    /// §280
    pub fn text(&self, p: Pointer) -> StrNumber {
        StrNumber(self.hash[(p.0 - 514) as usize].rh())
    }

    /// String number for control sequence name.
    ///
    /// §280
    pub fn set_text(&mut self, p: Pointer, v: StrNumber) {
        self.hash[(p.0 - 514) as usize].set_rh(v.0);
    }

    /// Test if all positions are occupied.
    ///
    /// §280
    pub fn hash_is_full(&self) -> bool {
        self.hash_used == HASH_BASE
    }

    /// A frozen font identifier’s name.
    ///
    /// §280
    pub fn font_id_text(&self, p: InternalFontNumber) -> StrNumber {
        self.text(Pointer((FONT_ID_BASE + p).0))
    }

    /// A frozen font identifier’s name.
    ///
    /// §280
    pub fn set_font_id_text(&mut self, p: InternalFontNumber, v: StrNumber) {
        self.set_text(Pointer((FONT_ID_BASE + p).0), v);
    }

    /// Link for coalesced lists.
    ///
    /// §281
    pub fn prim_next(&self, p: Pointer) -> Pointer {
        Pointer(self.prim[p.index()].lh())
    }

    /// Link for coalesced lists.
    ///
    /// §281
    pub fn set_prim_next(&mut self, p: Pointer, v: Pointer) {
        self.prim[p.index()].set_lh(v.0);
    }

    /// String number for control sequence name, plus one.
    ///
    /// §281
    pub fn prim_text(&self, p: Pointer) -> StrNumber {
        StrNumber(self.prim[p.index()].rh())
    }

    /// String number for control sequence name, plus one.
    ///
    /// §281
    pub fn set_prim_text(&mut self, p: Pointer, v: StrNumber) {
        self.prim[p.index()].set_rh(v.0);
    }

    /// Test if all positions are occupied.
    ///
    /// §281
    pub fn prim_is_full(&self) -> bool {
        self.prim_used == PRIM_BASE
    }

    /// Level of definition.
    ///
    /// §281
    pub fn set_prim_eq_level(&mut self, p: i32, v: i32) {
        self.eqtb[(PRIM_EQTB_BASE + p - 1) as usize].set_hh_b1(v);
    }

    /// Command code for equivalent.
    ///
    /// §281
    pub fn prim_eq_type(&self, p: Pointer) -> CurCmd {
        CurCmd(self.eqtb[((PRIM_EQTB_BASE + p).0 - 1) as usize].hh_b0())
    }

    /// Command code for equivalent.
    ///
    /// §281
    pub fn set_prim_eq_type(&mut self, p: Pointer, v: CurCmd) {
        self.eqtb[((PRIM_EQTB_BASE + p).0 - 1) as usize].set_hh_b0(v.0);
    }

    /// Equivalent value.
    ///
    /// §281
    pub fn prim_equiv(&self, p: Pointer) -> i32 {
        self.eqtb[((PRIM_EQTB_BASE + p).0 - 1) as usize].hh_rh()
    }

    /// Equivalent value.
    ///
    /// §281
    pub fn set_prim_equiv(&mut self, p: Pointer, v: i32) {
        self.eqtb[((PRIM_EQTB_BASE + p).0 - 1) as usize].set_hh_rh(v);
    }

    /// Prints a control sequence.
    ///
    /// Here is a similar procedure; it avoids the error checks, and it never
    /// prints a space after the control sequence.
    ///
    /// §291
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
                printer.print_esc(StrNumber(572), self, strings);
                printer.print_esc(StrNumber(573), self, strings);
            };
        } else if p >= PRIM_EQTB_BASE && p < FROZEN_NULL_FONT {
            printer.print_esc(self.prim_text(p - PRIM_EQTB_BASE) - 1, self, strings);
        } else {
            printer.print_esc(self.text(p), self, strings);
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
    /// §290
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
                    printer.print_esc(StrNumber(572), equivalents, self);
                    printer.print_esc(StrNumber(573), equivalents, self);
                    printer.print_char(32, equivalents, self);
                } else {
                    printer.print_esc(StrNumber(p - SINGLE_BASE), equivalents, self);
                    if equivalents.cat_code(p - SINGLE_BASE) == LETTER {
                        printer.print_char(32, equivalents, self);
                    }
                };
            } else if p < ACTIVE_BASE {
                printer.print_esc(StrNumber(574), equivalents, self);
            } else {
                printer.print(p - ACTIVE_BASE, equivalents, self);
            };
        } else if p >= UNDEFINED_CONTROL_SEQUENCE {
            printer.print_esc(StrNumber(574), equivalents, self);
        } else if equivalents.text(Pointer(p)) < 0
            || equivalents.text(Pointer(p)) >= self.str_ptr
        {
            printer.print_esc(StrNumber(575), equivalents, self);
        } else {
            if p >= PRIM_EQTB_BASE && p < FROZEN_NULL_FONT {
                printer
                    .print_esc(
                        equivalents.prim_text(Pointer(p - PRIM_EQTB_BASE)) - 1,
                        equivalents,
                        self,
                    );
            } else {
                printer.print_esc(equivalents.text(Pointer(p)), equivalents, self);
            };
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
    /// §284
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
            if equivalents.text(p) > 0 {
                if self.length(equivalents.text(p)) == l {
                    if self.str_eq_buf(equivalents.text(p), j, input) {
                        break 'l40;
                    }
                }
            }
            if equivalents.next(p) == 0 {
                if equivalents.no_new_control_sequence {
                    p = Pointer(UNDEFINED_CONTROL_SEQUENCE);
                } else {
                    if equivalents.text(p) > 0 {
                        loop {
                            if equivalents.hash_is_full() {
                                return Err(Exit::Overflow(StrNumber(570), HASH_SIZE));
                            }
                            equivalents.hash_used -= 1;
                            if equivalents.text(equivalents.hash_used) == 0 {
                                break;
                            }
                        };
                        equivalents.set_next(p, equivalents.hash_used);
                        p = equivalents.hash_used;
                    }
                    if self.pool_ptr + l > POOL_SIZE {
                        return Err(
                            Exit::Overflow(
                                StrNumber(259),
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
                    equivalents.set_text(p, t2);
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

    /// Search the primitives table.
    ///
    /// Here is the subroutine that searches the primitive table for an identifier:
    ///
    /// §287
    pub fn prim_lookup(
        &mut self,
        mut s: StrNumber,
        equivalents: &mut Equivalents,
    ) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut h: i32 = 0;
        let mut p: Pointer = Pointer(0);
        let mut k: Pointer = Pointer(0);
        let mut j: i32 = 0;
        let mut l: i32 = 0;
        'l40: {
            if s <= BIGGEST_CHAR {
                if s < 0 {
                    p = Pointer(UNDEFINED_PRIMITIVE);
                    break 'l40;
                } else {
                    p = Pointer(s.0 % PRIM_PRIME + PRIM_BASE);
                };
            } else {
                j = self.str_start[s.index()].0;
                if s == self.str_ptr {
                    l = self.cur_length();
                } else {
                    l = self.length(s);
                };
                h = self.str_pool[j as usize] as i32;
                for i0 in j + 1..=j + l - 1 {
                    k = Pointer(i0);
                    h = h + h + self.str_pool[k.index()] as i32;
                    while h >= PRIM_PRIME {
                        h -= PRIM_PRIME;
                    }
                }
                p = Pointer(h + PRIM_BASE);
            };
            loop {
                if equivalents.prim_text(p) > 256 {
                    if self.length(equivalents.prim_text(p) - 1) == l {
                        if self.str_eq_str(equivalents.prim_text(p) - 1, s) {
                            break 'l40;
                        }
                    }
                } else if equivalents.prim_text(p) == 1 + s {
                    break 'l40;
                }
                if equivalents.prim_next(p) == 0 {
                    if equivalents.no_new_control_sequence {
                        p = Pointer(UNDEFINED_PRIMITIVE);
                    } else {
                        if equivalents.prim_text(p) > 0 {
                            loop {
                                if equivalents.prim_is_full() {
                                    return Err(Exit::Overflow(StrNumber(571), PRIM_SIZE));
                                }
                                equivalents.prim_used -= 1;
                                if equivalents.prim_text(equivalents.prim_used) == 0 {
                                    break;
                                }
                            };
                            equivalents.set_prim_next(p, equivalents.prim_used);
                            p = equivalents.prim_used;
                        }
                        equivalents.set_prim_text(p, s + 1);
                    };
                    break 'l40;
                }
                p = equivalents.prim_next(p);
            };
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
    /// Until pdfTeX 1.40.19 (released in 2018), a bug in primitive handling
    /// caused, e.g., `\pdfprimitive\ \q` to swallow the `\q` instead of
    /// giving an undefined control sequence error. The original report was
    /// posted by Hironori Kitagawa
    /// (`tug.org/pipermail/tex-k/2017-October/002816.html`). Largely
    /// quoting from that message:
    ///
    /// The cause was [`cur_tok`] not being set in the “Cases of [`main_control`]…”
    /// module, because [`back_input`] unscans the token, but only looks at
    /// [`cur_tok`], which represents the internalized `\pdfprimitive` at that
    /// time.  So `\pdfprimitive\vrule\q` becomes “(internalized
    /// `\pdfprimitive`)”`\q`, hence no error (and `\vrule` disappears).
    ///
    /// Hironori’s explanation of the previous behavior and fix continues (off-list):
    ///
    /// - \* [`back_input`] (and similar routine `⟨`Insert token
    /// `p` into TeX’s input`⟩`) only stores [`cur_tok`] to a token list.
    ///
    /// - \* When TeX gets input from a token list (at module
    /// `⟨`Input from token list, `goto restart` …`⟩`),
    /// TeX looks at the saved [`cur_tok`] value `t`, and recover the command
    /// code ([`cur_cmd`]) and its modifier ([`cur_chr`]) from it:
    ///
    /// ~~~text
    /// {\advance\leftskip by 1.5em
    /// \textindent{--} If |t>=cs_token_flag|, $t$ points to an |eqtb| location
    /// |t - cs_token_flag|.
    /// ~~~
    ///
    /// - – If `t<cs_token_flag`, [`cur_cmd`] and [`cur_chr`] are set
    /// with `cur_cmd:=t div 0o400; cur_chr:=t mod 0o400`.
    ///
    /// ~~~text
    /// \textindent{--} This $t$ is used to display the token (|show_token_list|).
    /// \par}
    /// ~~~
    ///
    /// - \* pdfTeX defines `cs_token_flag` as `"FFF`.  So simply
    /// using `cur_tok:=(cur_cmd*0o400)+cur_chr` by `\pdfprimitive` does not
    /// work correctly with primitives whose command codes [`cur_cmd`] `≥16`.
    ///
    /// Increasing `cs_token_flag` to `"FFFF` or somewhat higher
    /// might suffice for fixing this situation in pdfTeX.
    /// However, this approach does not seem good, because
    ///
    /// - 1\) an (indirect) mapping from [`cur_tok`] to control sequence
    /// name is needed anyway, for displaying the token, and
    ///
    /// - 2\) this does not work in Japanese e-(u)pTeX.
    ///
    /// Thus, we now put `prim_eqtb` entries into the end of region 2 of
    /// [`eqtb`] (which contains some frozen primitives, such as “frozen `\fi`”
    /// and “frozen `\cr`”), thus treating `prim_eqtb` entries as a permanent
    /// location for primitives.
    ///
    /// §292
    ///
    /// [`back_input`]: crate::Tex::back_input
    /// [`cur_chr`]: field@crate::input::Input::cur_chr
    /// [`cur_cmd`]: field@crate::input::Input::cur_cmd
    /// [`cur_tok`]: field@crate::input::Input::cur_tok
    /// [`cur_val`]: field@crate::input::scan::Scanner::cur_val
    /// [`eq_type`]: crate::equivalents::Equivalents::eq_type
    /// [`eqtb`]: field@crate::equivalents::Equivalents::eqtb
    /// [`equiv`]: crate::equivalents::Equivalents::equiv
    /// [`main_control`]: crate::Tex::main_control
    pub fn primitive(
        &mut self,
        mut s: StrNumber,
        mut c: CurCmd,
        mut o: i32,
    ) -> Result<(), Exit> {
        let mut k: PoolPointer = PoolPointer(0);
        let mut j: i32 = 0;
        let mut l: i32 = 0;
        let mut prim_val: i32 = 0;
        if s < 256 {
            self.scanner.cur_val = (s + SINGLE_BASE).0;
            prim_val = self.strings.prim_lookup(s, &mut self.equivalents)?.0;
        } else {
            k = self.strings.str_start[s.index()];
            l = self.strings.str_start[(s + 1).index()] - k;
            if self.input.first + l > BUF_SIZE + 1 {
                return Err(Exit::Overflow(StrNumber(258), BUF_SIZE));
            }
            for i0 in 0..=l - 1 {
                j = i0;
                self.input.buffer[(self.input.first + j) as usize] = self
                    .strings
                    .str_pool[(k + j).index()] as i32 as u8;
            }
            self.scanner.cur_val = self
                .strings
                .id_lookup(self.input.first, l, &mut self.equivalents, &mut self.input)?
                .0;
            self.strings.str_ptr -= 1;
            self.strings.pool_ptr = self.strings.str_start[self.strings.str_ptr.index()];
            self.equivalents.set_text(Pointer(self.scanner.cur_val), s);
            prim_val = self.strings.prim_lookup(s, &mut self.equivalents)?.0;
        };
        self.equivalents.set_eq_level(self.scanner.cur_val, LEVEL_ONE);
        self.equivalents.set_eq_type(self.scanner.cur_val, c);
        self.equivalents.set_equiv(self.scanner.cur_val, o);
        self.equivalents.set_prim_eq_level(prim_val, LEVEL_ONE);
        self.equivalents.set_prim_eq_type(Pointer(prim_val), c);
        self.equivalents.set_prim_equiv(Pointer(prim_val), o);
        Ok(())
    }
}
