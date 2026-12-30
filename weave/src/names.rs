//! The tables of names, cross references and tokens.
//!
//! Methods of [`Weave`]:
//!
//! - [`new_xref`](crate::Weave::new_xref): A new cross reference for an identifier is formed by calling `new_xref`, which discards duplicate entries and ignores non-underlined references to one-letter identifiers or Pascal’s reserved words.
//! - [`new_mod_xref`](crate::Weave::new_mod_xref): The cross reference lists for module names are slightly different.
//!
//! # Data structures
//!
//! Part 5 of the book, §36 to §54.
//!
//! ## §36
//!
//! During the first phase of its processing, `WEAVE` puts identifier names,
//! index entries, and module names into the large [`byte_mem`] array, which is
//! packed with eight-bit integers. Allocation is sequential, since names are
//! never deleted.
//!
//! An auxiliary array [`byte_start`] is used as a directory for [`byte_mem`],
//! and the [`link`], [`ilk`], and [`xref`] arrays give further information about names.
//! These auxiliary arrays consist of sixteen-bit items.
//!
//! ## §37
//!
//! `WEAVE` has been designed to avoid the need for indices that are more
//! than sixteen bits wide, so that it can be used on most computers. But
//! there are programs that need more than 65536 bytes; TeX is one of these.
//! To get around this problem, a slight complication has been added to the
//! data structures:  [`byte_mem`] is a two-dimensional array, whose first index
//! is either 0 or 1. (For generality, the first index is actually allowed to
//! run between 0 and `ww-1`, where `ww` is defined to be 2; the program will
//! work for any positive value of `ww`, and it can be simplified in obvious
//! ways if `ww=1`.)
//!
//! ## §38
//!
//! The names of identifiers are found by computing a hash address `h` and
//! then looking at strings of bytes signified by `hash[h]`, `link[hash[h]]`,
//! `link[link[hash[h]]]`, …, until either finding the desired name
//! or encountering a zero.
//!
//! A ‘`name_pointer`’ variable, which signifies a name, is an index into
//! [`byte_start`]. The actual sequence of characters in the name pointed to by
//! `p` appears in positions `byte_start[p]` to `byte_start[p+ww]-1`, inclusive,
//! in the segment of [`byte_mem`] whose first index is `p mod ww`. Thus, when
//! `ww=2` the even-numbered name bytes appear in `byte_mem[0,]`
//! and the odd-numbered ones appear in `byte_mem[1,]`.
//! The pointer 0 is used for undefined module names; we don’t
//! want to use it for the names of identifiers, since 0 stands for a null
//! pointer in a linked list.
//!
//! We usually have `byte_start[name_ptr+w]=byte_ptr[(name_ptr+w) mod ww]`
//! for `0<=w<ww`, since these are the starting positions for the next `ww`
//! names to be stored in [`byte_mem`].
//!
//! ## §42
//!
//! Several types of identifiers are distinguished by their [`ilk`]:
//!
//! - [`normal`] identifiers are part of the Pascal program and
//! will appear in italic type.
//!
//! - [`roman`] identifiers are index entries that appear after
//! `@^` in the `WEB` file.
//!
//! - [`wildcard`] identifiers are index entries that appear after
//! `@:` in the `WEB` file.
//!
//! - [`typewriter`] identifiers are index entries that appear after
//! `@.` in the `WEB` file.
//!
//! - [`array_like`], [`begin_like`], …, [`var_like`]
//! identifiers are Pascal reserved words whose [`ilk`] explains how they are
//! to be treated when Pascal code is being formatted.
//!
//! - Finally, if `c` is an ASCII code, an [`ilk`] equal to
//! `char_like+c` denotes a reserved word that will be converted to character
//! `c`.
//!
//! ## §43
//!
//! The names of modules are stored in [`byte_mem`] together
//! with the identifier names, but a hash table is not used for them because
//! `WEAVE` needs to be able to recognize a module name when given a prefix of
//! that name. A conventional binary search tree is used to retrieve module names,
//! with fields called `llink` and `rlink` in place of [`link`] and [`ilk`]. The
//! root of this tree is `rlink[0]`.
//!
//! ## §45
//!
//! We keep track of the current module number in
//! [`module_count`], which is the total number of modules that have started.
//! Modules which have been altered by a change file entry
//! have their [`changed_module`] flag turned on during the first phase.
//!
//! ## §46
//!
//! The other large memory area in `WEAVE` keeps the cross-reference data.
//! All uses of the name `p` are recorded in a linked list beginning at
//! `xref[p]`, which points into the [`xmem`] array. Entries in [`xmem`] consist
//! of two sixteen-bit items per word, called the [`num`] and [`xlink`] fields.
//! If `x` is an index into [`xmem`], reached from name `p`, the value of [`num(x)`]
//! is either a module number where `p` is used, or it is [`def_flag`] plus a
//! module number where `p` is defined; and [`xlink(x)`] points to the next such
//! cross reference for `p`, if any. This list of cross references is in
//! decreasing order by module number. The current number of cross references
//! is [`xref_ptr`].
//!
//! The global variable [`xref_switch`] is set either to [`def_flag`] or to zero,
//! depending on whether the next cross reference to an identifier is to be
//! underlined or not in the index. This switch is set to [`def_flag`] when
//! `@!` or `@d` or `@f` is scanned, and it is cleared to zero when
//! the next identifier or index entry cross reference has been made. Similarly,
//! the global variable [`mod_xref_switch`] is either [`def_flag`] or zero, depending
//! on whether a module name is being defined or used.
//!
//! ## §52
//!
//! A third large area of memory is used for sixteen-bit ‘tokens’, which appear
//! in short lists similar to the strings of characters in [`byte_mem`]. Token lists
//! are used to contain the result of Pascal code translated into TeX form;
//! further details about them will be explained later. A `text_pointer` variable
//! is an index into [`tok_start`].
//!
//! ## §53
//!
//! The first position of [`tok_mem`]
//! that is unoccupied by replacement text is called [`tok_ptr`], and the first
//! unused location of [`tok_start`] is called [`text_ptr`].
//! Thus, we usually have `tok_start[text_ptr]=tok_ptr`.
//!
//! [`array_like`]: crate::names::ARRAY_LIKE
//! [`begin_like`]: crate::names::BEGIN_LIKE
//! [`byte_mem`]: field@crate::names::Names::byte_mem
//! [`byte_start`]: field@crate::names::Names::byte_start
//! [`changed_module`]: field@crate::names::Names::changed_module
//! [`def_flag`]: crate::names::DEF_FLAG
//! [`ilk`]: field@crate::names::Names::ilk
//! [`link`]: field@crate::names::Names::link
//! [`mod_xref_switch`]: field@crate::names::Names::mod_xref_switch
//! [`module_count`]: field@crate::names::Names::module_count
//! [`normal`]: crate::names::NORMAL
//! [`num`]: crate::names::Names::num
//! [`num(x)`]: crate::names::Names::num
//! [`roman`]: crate::names::ROMAN
//! [`text_ptr`]: field@crate::names::Names::text_ptr
//! [`tok_mem`]: field@crate::names::Names::tok_mem
//! [`tok_ptr`]: field@crate::names::Names::tok_ptr
//! [`tok_start`]: field@crate::names::Names::tok_start
//! [`typewriter`]: crate::names::TYPEWRITER
//! [`var_like`]: crate::names::VAR_LIKE
//! [`wildcard`]: crate::names::WILDCARD
//! [`xlink`]: crate::names::Names::xlink
//! [`xlink(x)`]: crate::names::Names::xlink
//! [`xmem`]: field@crate::names::Names::xmem
//! [`xref`]: field@crate::names::Names::xref
//! [`xref_ptr`]: field@crate::names::Names::xref_ptr
//! [`xref_switch`]: field@crate::names::Names::xref_switch

use crate::Weave;
use crate::config::{FATAL_MESSAGE, MAX_REFS};
use crate::chars::Chars;
use crate::files::Files;
use crate::errors::jump_out;
use crate::parser::scraps::Exit;
use pascal_rt::{Zero, boxed, index};

pub mod identifiers;
pub mod reserved;
pub mod modules;

/// `array`, `file`, `set`.
///
/// §42
pub const ARRAY_LIKE: i32 = 4;

/// `begin`.
///
/// §42
pub const BEGIN_LIKE: i32 = 5;

/// `case`.
///
/// §42
pub const CASE_LIKE: i32 = 6;

/// `and`, `or`, `not`, `in`.
///
/// §42
pub const CHAR_LIKE: i32 = 24;

/// `const`, `label`, `type`.
///
/// §42
pub const CONST_LIKE: i32 = 7;

/// Must be strictly larger than [`max_modules`].
///
/// §46
///
/// [`max_modules`]: crate::config::MAX_MODULES
pub const DEF_FLAG: i32 = 10240;

/// `div`, `mod`.
///
/// §42
pub const DIV_LIKE: i32 = 8;

/// `do`, `of`, `then`.
///
/// §42
pub const DO_LIKE: i32 = 9;

/// `else`.
///
/// §42
pub const ELSE_LIKE: i32 = 10;

/// `end`.
///
/// §42
pub const END_LIKE: i32 = 11;

/// `for`, `while`, `with`.
///
/// §42
pub const FOR_LIKE: i32 = 12;

/// `goto`, `packed`.
///
/// §42
pub const GOTO_LIKE: i32 = 13;

/// `if`.
///
/// §42
pub const IF_LIKE: i32 = 14;

/// `loop`, `xclause`.
///
/// §42
pub const LOOP_LIKE: i32 = 23;

/// `nil`.
///
/// §42
pub const NIL_LIKE: i32 = 16;

/// Ordinary identifiers have `normal` ilk.
///
/// §42
pub const NORMAL: i32 = 0;

/// `function`, `procedure`, `program`.
///
/// §42
pub const PROC_LIKE: i32 = 17;

/// `record`.
///
/// §42
pub const RECORD_LIKE: i32 = 18;

/// `repeat`.
///
/// §42
pub const REPEAT_LIKE: i32 = 19;

/// Normal index entries have `roman` ilk.
///
/// §42
pub const ROMAN: i32 = 1;

/// `downto`, `to`.
///
/// §42
pub const TO_LIKE: i32 = 20;

/// ‘typewriter type’ entries have `typewriter` ilk.
///
/// §42
pub const TYPEWRITER: i32 = 3;

/// `until`.
///
/// §42
pub const UNTIL_LIKE: i32 = 21;

/// `var`.
///
/// §42
pub const VAR_LIKE: i32 = 22;

/// User-formatted index entries have `wildcard` ilk.
///
/// §42
pub const WILDCARD: i32 = 2;

/// We multiply the byte capacity by approximately this amount.
///
/// §37
pub const WW: i32 = 2;

/// Identifies a name.
///
/// §38
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NamePointer(pub i32);

index!(NamePointer);

/// Identifies a token list.
///
/// §52
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TextPointer(pub i32);

index!(TextPointer);

/// §47
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct XrefNumber(pub i32);

index!(XrefNumber);

/// §48
#[derive(Clone, Copy)]
pub struct Xmem {
    pub num_field: i32,
    pub xlink_field: i32,
}

impl Zero for Xmem {
    fn zero() -> Self {
        Xmem {
            num_field: 0,
            xlink_field: 0,
        }
    }
}

/// The tables of names, cross references and tokens.
pub struct Names {
    /// Characters of names.
    ///
    /// §37
    pub byte_mem: Box<[[u8; 65536]]>,
    /// Directory into [`byte_mem`].
    ///
    /// §37
    ///
    /// [`byte_mem`]: field@crate::names::Names::byte_mem
    pub byte_start: Box<[u16]>,
    /// Hash table or tree links.
    ///
    /// §37
    pub link: Box<[u16]>,
    /// Type codes or tree links.
    ///
    /// §37
    pub ilk: Box<[u16]>,
    /// Heads of cross-reference lists.
    ///
    /// §37
    pub xref: Box<[u16]>,
    /// First unused position in [`byte_start`].
    ///
    /// §39
    ///
    /// [`byte_start`]: field@crate::names::Names::byte_start
    pub name_ptr: NamePointer,
    /// First unused position in [`byte_mem`].
    ///
    /// §39
    ///
    /// [`byte_mem`]: field@crate::names::Names::byte_mem
    pub byte_ptr: Box<[u16]>,
    /// The current module number.
    ///
    /// §45
    pub module_count: i32,
    /// Is it changed?
    ///
    /// §45
    pub changed_module: Box<[bool]>,
    /// Has any module changed?
    ///
    /// §45
    pub change_exists: bool,
    /// §48
    pub xmem: Box<[Xmem]>,
    /// The largest occupied position in [`xmem`].
    ///
    /// §48
    ///
    /// [`xmem`]: field@crate::names::Names::xmem
    pub xref_ptr: XrefNumber,
    /// Either zero or [`def_flag`].
    ///
    /// §48
    ///
    /// [`def_flag`]: crate::names::DEF_FLAG
    pub xref_switch: i32,
    /// Either zero or [`def_flag`].
    ///
    /// §48
    ///
    /// [`def_flag`]: crate::names::DEF_FLAG
    pub mod_xref_switch: i32,
    /// Tokens.
    ///
    /// §53
    pub tok_mem: Box<[u16]>,
    /// Directory into [`tok_mem`].
    ///
    /// §53
    ///
    /// [`tok_mem`]: field@crate::names::Names::tok_mem
    pub tok_start: Box<[u16]>,
    /// First unused position in [`tok_start`].
    ///
    /// §53
    ///
    /// [`tok_start`]: field@crate::names::Names::tok_start
    pub text_ptr: TextPointer,
    /// First unused position in [`tok_mem`].
    ///
    /// §53
    ///
    /// [`tok_mem`]: field@crate::names::Names::tok_mem
    pub tok_ptr: i32,
}

impl Default for Names {
    fn default() -> Self {
        Names {
            byte_mem: boxed(2),
            byte_start: boxed(10240),
            link: boxed(10240),
            ilk: boxed(10240),
            xref: boxed(10240),
            name_ptr: NamePointer(0),
            byte_ptr: boxed(2),
            module_count: 0,
            changed_module: boxed(4001),
            change_exists: false,
            xmem: boxed(65536),
            xref_ptr: XrefNumber(0),
            xref_switch: 0,
            mod_xref_switch: 0,
            tok_mem: boxed(65536),
            tok_start: boxed(10240),
            text_ptr: TextPointer(0),
            tok_ptr: 0,
        }
    }
}

impl Names {
    /// Tells if a name is a reserved word.
    ///
    /// §42
    pub fn reserved(&self, p: NamePointer) -> bool {
        self.ilk[p.index()] as i32 > TYPEWRITER
    }

    /// The root of the binary search tree for module names.
    ///
    /// §43
    pub fn root(&self) -> NamePointer {
        NamePointer(self.ilk[0] as i32)
    }

    /// The root of the binary search tree for module names.
    ///
    /// §43
    pub fn set_root(&mut self, v: NamePointer) {
        self.ilk[0] = v.0 as u16;
    }

    /// §46
    pub fn num(&self, p: XrefNumber) -> i32 {
        self.xmem[p.index()].num_field
    }

    /// §46
    pub fn set_num(&mut self, p: XrefNumber, v: i32) {
        self.xmem[p.index()].num_field = v;
    }

    /// §46
    pub fn xlink(&self, p: XrefNumber) -> XrefNumber {
        XrefNumber(self.xmem[p.index()].xlink_field)
    }

    /// §46
    pub fn set_xlink(&mut self, p: XrefNumber, v: XrefNumber) {
        self.xmem[p.index()].xlink_field = v.0;
    }

    /// Print identifier or module name.
    ///
    /// Here is a little procedure that prints the text of a given name on the
    /// user’s terminal.
    ///
    /// §44
    pub fn print_id(
        &mut self,
        mut p: NamePointer,
        chars: &mut Chars,
        files: &mut Files,
    ) {
        let mut k: i32 = 0;
        let mut w: i32 = 0;
        if p >= self.name_ptr {
            files.term_out.write_text(b"IMPOSSIBLE");
        } else {
            w = p.0 % WW;
            for i0 in self.byte_start[p.index()]
                as i32..=self.byte_start[(p + WW).index()] as i32 - 1
            {
                k = i0;
                files
                    .term_out
                    .write_char(
                        chars.xchr[self.byte_mem[w as usize][k as usize] as i32 as usize],
                    );
            }
        };
    }
}

/// # The tables of names, cross references and tokens
///
/// See [`names`](crate::names).
impl Weave {
    /// A new cross reference for an identifier is formed by calling `new_xref`,
    /// which discards duplicate entries and ignores non-underlined references
    /// to one-letter identifiers or Pascal’s reserved words.
    ///
    /// §50
    pub fn new_xref(&mut self, mut p: NamePointer) -> Result<(), Exit> {
        let mut q: XrefNumber = XrefNumber(0);
        let mut m: i32 = 0;
        let mut n: i32 = 0;
        if (self.names.reserved(p)
            || self.names.byte_start[p.index()] as i32 + 1
                == self.names.byte_start[(p + WW).index()] as i32)
            && self.names.xref_switch == 0
        {
            return Ok(());
        }
        m = self.names.module_count + self.names.xref_switch;
        self.names.xref_switch = 0;
        q = XrefNumber(self.names.xref[p.index()] as i32);
        if q > 0 {
            n = self.names.num(q);
            if n == m || n == m + DEF_FLAG {
                return Ok(());
            } else if m == n + DEF_FLAG {
                self.names.set_num(q, m);
                return Ok(());
            }
        }
        if self.names.xref_ptr == MAX_REFS {
            self.files.term_out.write_ln();
            self.files.term_out.write_text(b"! Sorry, ");
            self.files.term_out.write_text(b"cross reference");
            self.files.term_out.write_text(b" capacity exceeded");
            self.error();
            self.errors.history = FATAL_MESSAGE;
            jump_out()?;
        } else {
            self.names.xref_ptr += 1;
            self.names.set_num(self.names.xref_ptr, m);
        };
        self.names.set_xlink(self.names.xref_ptr, q);
        self.names.xref[p.index()] = self.names.xref_ptr.0 as u16;
        Ok(())
    }

    /// The cross reference lists for module names are slightly different. Suppose
    /// that a module name is defined in modules `m_1`, …, `m_k` and used in
    /// modules `n_1`, …, `n_l`. Then its list will contain `m_1+def_flag`,
    /// `m_k+def_flag`, …, `m_2+def_flag`, `n_l`, …, `n_1`, in
    /// this order.  After Phase II, however, the order will be
    /// `m_1+def_flag`, …, `m_k+def_flag`, `n_1`, …, `n_l`.
    ///
    /// §51
    pub fn new_mod_xref(&mut self, mut p: NamePointer) -> Result<(), Exit> {
        let mut q: XrefNumber = XrefNumber(0);
        let mut r: XrefNumber = XrefNumber(0);
        q = XrefNumber(self.names.xref[p.index()] as i32);
        r = XrefNumber(0);
        if q > 0 {
            if self.names.mod_xref_switch == 0 {
                while self.names.num(q) >= DEF_FLAG {
                    r = q;
                    q = self.names.xlink(q);
                }
            } else if self.names.num(q) >= DEF_FLAG {
                r = q;
                q = self.names.xlink(q);
            }
        }
        if self.names.xref_ptr == MAX_REFS {
            self.files.term_out.write_ln();
            self.files.term_out.write_text(b"! Sorry, ");
            self.files.term_out.write_text(b"cross reference");
            self.files.term_out.write_text(b" capacity exceeded");
            self.error();
            self.errors.history = FATAL_MESSAGE;
            jump_out()?;
        } else {
            self.names.xref_ptr += 1;
            self.names
                .set_num(
                    self.names.xref_ptr,
                    self.names.module_count + self.names.mod_xref_switch,
                );
        };
        self.names.set_xlink(self.names.xref_ptr, q);
        self.names.mod_xref_switch = 0;
        if r == 0 {
            self.names.xref[p.index()] = self.names.xref_ptr.0 as u16;
        } else {
            self.names.set_xlink(r, self.names.xref_ptr);
        };
        Ok(())
    }
}
