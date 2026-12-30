//! `\write`, `\special` and the other extensions.
//!
//! Methods of [`Tex`]:
//!
//! - [`print_write_whatsit`](crate::Tex::print_write_whatsit): Each new type of node that appears in our data structure must be capable of being displayed, copied, destroyed, and so on.
//! - [`special_out`](crate::Tex::special_out): After all this preliminary shuffling, we come finally to the routines that actually send out the requested data.
//! - [`write_out`](crate::Tex::write_out)
//! - [`out_what`](crate::Tex::out_what): The `out_what` procedure takes care of outputting whatsit nodes for `vlist_out` and `hlist_out`.
//! - [`new_whatsit`](crate::Tex::new_whatsit): Here is a subroutine that creates a whatsit node having a given `subtype` and a given number of words.
//! - [`new_write_whatsit`](crate::Tex::new_write_whatsit): The next subroutine uses `cur_chr` to decide what sort of whatsit is involved, and also inserts a `write_stream` number.
//! - [`do_extension`](crate::Tex::do_extension)
//! - [`fix_language`](crate::Tex::fix_language): The `\language` extension is somewhat different.
//!
//! # Extensions
//!
//! Part 53 of the book, §1343 to §1381.
//!
//! ## §1343
//!
//! The program above includes a bunch of “hooks” that allow further
//! capabilities to be added without upsetting TeX’s basic structure.
//! Most of these hooks are concerned with “whatsit” nodes, which are
//! intended to be used for special purposes; whenever a new extension to
//! TeX involves a new kind of whatsit node, a corresponding change needs
//! to be made to the routines below that deal with such nodes,
//! but it will usually be unnecessary to make many changes to the
//! other parts of this program.
//!
//! In order to demonstrate how extensions can be made, we shall treat
//! ‘`\write`’, ‘`\openout`’, ‘`\closeout`’, ‘`\immediate`’,
//! ‘`\special`’, and ‘`\setlanguage`’ as if they were extensions.
//! These commands are actually primitives of TeX, and they should
//! appear in all implementations of the system; but let’s try to imagine
//! that they aren’t. Then the program below illustrates how a person
//! could add them.
//!
//! Sometimes, of course, an extension will require changes to TeX itself;
//! no system of hooks could be complete enough for all conceivable extensions.
//! The features associated with ‘`\write`’ are almost all confined to the
//! following paragraphs, but there are small parts of the [`print_ln`] and
//! [`print_char`] procedures that were introduced specifically to `\write`
//! characters. Furthermore one of the token lists recognized by the scanner
//! is a [`write_text`]; and there are a few other miscellaneous places where we
//! have already provided for some aspect of `\write`.  The goal of a TeX extender should be to minimize alterations to the standard parts of the
//! program, and to avoid them completely if possible. He or she should also
//! be quite sure that there’s no easy way to accomplish the desired goals
//! with the standard features that TeX already has. “Think thrice before
//! extending,” because that may save a lot of work, and it will also keep
//! incompatible extensions of TeX from proliferating.
//!
//! ## §1344
//!
//! First let’s consider the format of whatsit nodes that are used to represent
//! the data associated with `\write` and its relatives. Recall that a whatsit
//! has `type=whatsit_node`, and the [`subtype`] is supposed to distinguish
//! different kinds of whatsits. Each node occupies two or more words; the
//! exact number is immaterial, as long as it is readily determined from the
//! [`subtype`] or other data.
//!
//! We shall introduce five [`subtype`] values here, corresponding to the
//! control sequences `\openout`, `\write`, `\closeout`, `\special`, and
//! `\setlanguage`. The second word of I/O whatsits has a [`write_stream`] field
//! that identifies the write-stream number (0 to 15, or 16 for out-of-range and
//! positive, or 17 for out-of-range and negative).
//! In the case of `\write` and `\special`, there is also a field that
//! points to the reference count of a token list that should be sent. In the
//! case of `\openout`, we need three words and three auxiliary subfields
//! to hold the string numbers for name, area, and extension.
//!
//! ## §1345
//!
//! The sixteen possible `\write` streams are represented by the [`write_file`]
//! array. The `j`th file is open if and only if `write_open[j]=true`. The last
//! two streams are special; `write_open[16]` represents a stream number
//! greater than 15, while `write_open[17]` represents a negative stream number,
//! and both of these variables are always `false`.
//!
//! ## §1347
//!
//! Extensions might introduce new command codes; but it’s best to use
//! [`extension`] with a modifier, whenever possible, so that [`main_control`]
//! stays the same.
//!
//! ## §1348
//!
//! The variable [`write_loc`] just introduced is used to provide an
//! appropriate error message in case of “runaway” write texts.
//!
//! ## §1350
//!
//! When an [`extension`] command occurs in [`main_control`], in any mode,
//! the [`do_extension`] routine is called.
//!
//! ## §1355
//!
//! When ‘`\write 12{...}`’ appears, we scan the token list ‘`{...}`’
//! without expanding its macros; the macros will be expanded later when this
//! token list is rescanned.
//!
//! ## §1357
//!
//! When ‘`\special{...}`’ appears, we expand the macros in the token
//! list as in `\xdef` and `\mark`.
//!
//! ## §1372
//!
//! To write a token list, we must run it through TeX’s scanner, expanding
//! macros and `\the` and `\number`, etc. This might cause runaways,
//! if a delimited macro parameter isn’t matched, and runaways would be
//! extremely confusing since we are calling on TeX’s scanner in the middle
//! of a `\shipout` command. Therefore we will put a dummy control sequence as
//! a “stopper,” right after the token list. This control sequence is
//! artificially defined to be `\outer`.
//!
//! ## §1374
//!
//! The final line of this routine is slightly subtle; at least, the author
//! didn’t think about it until getting burnt! There is a used-up token list
//! on the stack, namely the one that contained `end_write_token`. (We
//! insert this artificial ‘`\endwrite`’ to prevent runaways, as explained
//! above.) If it were not removed, and if there were numerous writes on a
//! single page, the stack would overflow.
//!
//! ## §1377
//!
//! We don’t implement `\write` inside of leaders. (The reason is that
//! the number of times a leader box appears might be different in different
//! implementations, due to machine-dependent rounding in the glue calculations.)
//!
//! ## §1378
//!
//! The presence of ‘`\immediate`’ causes the [`do_extension`] procedure
//! to descend to one level of recursion. Nothing happens unless `\immediate`
//! is followed by ‘`\openout`’, ‘`\write`’, or ‘`\closeout`’.
//!
//! # System-dependent changes
//!
//! Part 54 of the book, §1382 to §1382.
//!
//! ## §1382
//!
//! This section should be replaced, if necessary, by any special
//! modifications of the program
//! that are necessary to make TeX work at a particular installation.
//! It is usually best to design your change file so that all changes to
//! previous sections preserve the section numbering; then everybody’s version
//! will be consistent with the published program. More extensive changes,
//! which introduce new sections, can be inserted here; then only the index
//! itself will get a new section number.
//!
//! [`do_extension`]: crate::Tex::do_extension
//! [`extension`]: crate::commands::EXTENSION
//! [`main_control`]: crate::Tex::main_control
//! [`print_char`]: crate::print::Printer::print_char
//! [`print_ln`]: crate::print::Printer::print_ln
//! [`subtype`]: crate::memory::Memory::subtype
//! [`write_file`]: field@crate::print::Printer::write_file
//! [`write_loc`]: field@crate::print::Printer::write_loc
//! [`write_stream`]: crate::memory::Memory::write_stream
//! [`write_text`]: crate::input::WRITE_TEXT

use crate::Tex;
use crate::config::POOL_SIZE;
use crate::strings::{PoolPointer, StrNumber};
use crate::print::{LOG_ONLY, NEW_STRING, Selector, TERM_AND_LOG};
use crate::errors::{ERROR_STOP_MODE, Exit};
use crate::memory::{Memory, Pointer};
use crate::memory::nodes::{SMALL_NODE_SIZE, Type, WHATSIT_NODE};
use crate::commands::EXTENSION;
use crate::modes::HMODE;
use crate::input::{INSERTED, WRITE_TEXT};
use crate::input::files::a_close;
use crate::dvi::{DOWN1, RIGHT1, XXX1, XXX4};
use crate::build::norm_min;
use pascal_rt::take;

/// [`subtype`] in whatsits that represent streams to `\closeout`.
///
/// §1344
///
/// [`subtype`]: crate::memory::Memory::subtype
pub const CLOSE_NODE: i32 = 2;

/// Command modifier for `\immediate`.
///
/// §1347
pub const IMMEDIATE_CODE: i32 = 4;

/// [`subtype`] in whatsits that change the current language.
///
/// §1344
///
/// [`subtype`]: crate::memory::Memory::subtype
pub const LANGUAGE_NODE: i32 = 4;

/// [`subtype`] in whatsits that represent files to `\openout`.
///
/// §1344
///
/// [`subtype`]: crate::memory::Memory::subtype
pub const OPEN_NODE: i32 = 0;

/// Number of words in an open/whatsit node.
///
/// §1344
pub const OPEN_NODE_SIZE: i32 = 3;

/// Command modifier for `\setlanguage`.
///
/// §1347
pub const SET_LANGUAGE_CODE: i32 = 5;

/// [`subtype`] in whatsits that represent `\special` things.
///
/// §1344
///
/// [`subtype`]: crate::memory::Memory::subtype
pub const SPECIAL_NODE: i32 = 3;

/// [`subtype`] in whatsits that represent things to `\write`.
///
/// §1344
///
/// [`subtype`]: crate::memory::Memory::subtype
pub const WRITE_NODE: i32 = 1;

/// Number of words in a write/whatsit node.
///
/// §1344
pub const WRITE_NODE_SIZE: i32 = 2;

impl Memory {
    /// Language number, in the range `0..255`.
    ///
    /// §1344
    pub fn what_lang(&self, p: Pointer) -> i32 {
        self.link(p + 1).0
    }

    /// Language number, in the range `0..255`.
    ///
    /// §1344
    pub fn set_what_lang(&mut self, p: Pointer, v: i32) {
        self.set_link(p + 1, Pointer(v));
    }

    /// Minimum left fragment, in the range `1..63`.
    ///
    /// §1344
    pub fn what_lhm(&self, p: Pointer) -> i32 {
        self.type_(p + 1).0
    }

    /// Minimum left fragment, in the range `1..63`.
    ///
    /// §1344
    pub fn set_what_lhm(&mut self, p: Pointer, v: i32) {
        self.set_type(p + 1, Type(v));
    }

    /// Minimum right fragment, in the range `1..63`.
    ///
    /// §1344
    pub fn what_rhm(&self, p: Pointer) -> i32 {
        self.subtype(p + 1)
    }

    /// Minimum right fragment, in the range `1..63`.
    ///
    /// §1344
    pub fn set_what_rhm(&mut self, p: Pointer, v: i32) {
        self.set_subtype(p + 1, v);
    }

    /// Reference count of token list to write.
    ///
    /// §1344
    pub fn write_tokens(&self, p: Pointer) -> Pointer {
        self.link(p + 1)
    }

    /// Reference count of token list to write.
    ///
    /// §1344
    pub fn set_write_tokens(&mut self, p: Pointer, v: Pointer) {
        self.set_link(p + 1, v);
    }

    /// Stream number (0 to 17).
    ///
    /// §1344
    pub fn write_stream(&self, p: Pointer) -> i32 {
        self.info(p + 1)
    }

    /// Stream number (0 to 17).
    ///
    /// §1344
    pub fn set_write_stream(&mut self, p: Pointer, v: i32) {
        self.set_info(p + 1, v);
    }

    /// String number of file name to open.
    ///
    /// §1344
    pub fn open_name(&self, p: Pointer) -> i32 {
        self.link(p + 1).0
    }

    /// String number of file name to open.
    ///
    /// §1344
    pub fn set_open_name(&mut self, p: Pointer, v: i32) {
        self.set_link(p + 1, Pointer(v));
    }

    /// String number of file area for [`open_name`].
    ///
    /// §1344
    ///
    /// [`open_name`]: crate::memory::Memory::open_name
    pub fn open_area(&self, p: Pointer) -> i32 {
        self.info(p + 2)
    }

    /// String number of file area for [`open_name`].
    ///
    /// §1344
    ///
    /// [`open_name`]: crate::memory::Memory::open_name
    pub fn set_open_area(&mut self, p: Pointer, v: i32) {
        self.set_info(p + 2, v);
    }

    /// String number of file extension for [`open_name`].
    ///
    /// §1344
    ///
    /// [`open_name`]: crate::memory::Memory::open_name
    pub fn open_ext(&self, p: Pointer) -> i32 {
        self.link(p + 2).0
    }

    /// String number of file extension for [`open_name`].
    ///
    /// §1344
    ///
    /// [`open_name`]: crate::memory::Memory::open_name
    pub fn set_open_ext(&mut self, p: Pointer, v: i32) {
        self.set_link(p + 2, Pointer(v));
    }
}

/// # `\write`, `\special` and the other extensions
///
/// See [`extensions`](crate::extensions).
impl Tex {
    /// Each new type of node that appears in our data structure must be capable
    /// of being displayed, copied, destroyed, and so on. The routines that we
    /// need for write-oriented whatsits are somewhat like those for mark nodes;
    /// other extensions might, of course, involve more subtlety here.
    ///
    /// §1358
    pub fn print_write_whatsit(&mut self, mut s: StrNumber, mut p: Pointer) {
        self.printer.print_esc(s, &mut self.equivalents, &mut self.strings);
        if self.memory.write_stream(p) < 16 {
            self.printer
                .print_int(
                    self.memory.write_stream(p),
                    &mut self.equivalents,
                    &mut self.strings,
                );
        } else if self.memory.write_stream(p) == 16 {
            self.printer.print_char(42, &mut self.equivalents, &mut self.strings);
        } else {
            self.printer.print_char(45, &mut self.equivalents, &mut self.strings);
        };
    }

    /// After all this preliminary shuffling, we come finally to the routines
    /// that actually send out the requested data. Let’s do `\special` first
    /// (it’s easier).
    ///
    /// §1371
    pub fn special_out(&mut self, mut p: Pointer) -> Result<(), Exit> {
        let mut old_setting: Selector = Selector(0);
        let mut k: PoolPointer = PoolPointer(0);
        if self.dvi.cur_h != self.dvi.dvi_h {
            self.movement(self.dvi.cur_h - self.dvi.dvi_h, RIGHT1)?;
            self.dvi.dvi_h = self.dvi.cur_h;
        }
        if self.dvi.cur_v != self.dvi.dvi_v {
            self.movement(self.dvi.cur_v - self.dvi.dvi_v, DOWN1)?;
            self.dvi.dvi_v = self.dvi.cur_v;
        }
        old_setting = self.printer.selector;
        self.printer.selector = NEW_STRING;
        self.show_token_list(
            self.memory.link(self.memory.write_tokens(p)).0,
            0,
            POOL_SIZE - self.strings.pool_ptr.0,
        );
        self.printer.selector = old_setting;
        if self.strings.pool_ptr + 1 > POOL_SIZE {
            return Err(
                Exit::Overflow(StrNumber(257), POOL_SIZE - self.strings.init_pool_ptr.0),
            );
        }
        if self.strings.cur_length() < 256 {
            self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = XXX1 as u8;
            self.dvi.dvi_ptr += 1;
            if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                self.dvi.dvi_swap();
            }
            self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = self.strings.cur_length() as u8;
            self.dvi.dvi_ptr += 1;
            if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                self.dvi.dvi_swap();
            }
        } else {
            self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = XXX4 as u8;
            self.dvi.dvi_ptr += 1;
            if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                self.dvi.dvi_swap();
            }
            self.dvi.dvi_four(self.strings.cur_length());
        };
        for i0 in self
            .strings
            .str_start[self.strings.str_ptr.index()]
            .0..=(self.strings.pool_ptr - 1).0
        {
            k = PoolPointer(i0);
            self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = self.strings.str_pool[k.index()]
                as i32 as u8;
            self.dvi.dvi_ptr += 1;
            if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                self.dvi.dvi_swap();
            }
        }
        self.strings.pool_ptr = self.strings.str_start[self.strings.str_ptr.index()];
        Ok(())
    }

    /// §1373
    pub fn write_out(&mut self, mut p: Pointer) -> Result<(), Exit> {
        let mut old_setting: Selector = Selector(0);
        let mut old_mode: i32 = 0;
        let mut j: i32 = 0;
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        q = self.get_avail()?;
        self.memory.set_info(q, 637);
        r = self.get_avail()?;
        self.memory.set_link(q, r);
        self.memory.set_info(r, 619617);
        self.begin_token_list(q, INSERTED)?;
        self.begin_token_list(self.memory.write_tokens(p), WRITE_TEXT)?;
        q = self.get_avail()?;
        self.memory.set_info(q, 379);
        self.begin_token_list(q, INSERTED)?;
        old_mode = self.modes.mode();
        self.modes.set_mode(0);
        self.input.cur_cs = self.printer.write_loc;
        q = self.scan_toks(false, true)?;
        self.get_token()?;
        if self.input.cur_tok != 619617 {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(262), &mut self.equivalents, &mut self.strings);
            self.printer.print(1299, &mut self.equivalents, &mut self.strings);
            self.errors.help_ptr = 2;
            self.errors.help_line[1] = StrNumber(1300);
            self.errors.help_line[0] = StrNumber(1014);
            self.error()?;
            loop {
                self.get_token()?;
                if self.input.cur_tok == 619617 {
                    break;
                }
            };
        }
        self.modes.set_mode(old_mode);
        self.end_token_list()?;
        old_setting = self.printer.selector;
        j = self.memory.write_stream(p);
        if self.printer.write_open[j as usize] {
            self.printer.selector = Selector(j);
        } else {
            if j == 17 && self.printer.selector == TERM_AND_LOG {
                self.printer.selector = LOG_ONLY;
            }
            self.printer
                .print_nl(StrNumber(337), &mut self.equivalents, &mut self.strings);
        };
        self.token_show(self.input.def_ref);
        self.printer.print_ln();
        self.memory.flush_list(self.input.def_ref);
        self.printer.selector = old_setting;
        Ok(())
    }

    /// The `out_what` procedure takes care of outputting whatsit nodes for
    /// [`vlist_out`] and [`hlist_out`].
    ///
    /// §1376
    ///
    /// [`hlist_out`]: crate::Tex::hlist_out
    /// [`vlist_out`]: crate::Tex::vlist_out
    pub fn out_what(&mut self, mut p: Pointer) -> Result<(), Exit> {
        let mut j: i32 = 0;
        match self.memory.subtype(p) {
            OPEN_NODE | WRITE_NODE | CLOSE_NODE => {
                if !self.dvi.doing_leaders {
                    j = self.memory.write_stream(p);
                    if self.memory.subtype(p) == WRITE_NODE {
                        self.write_out(p)?;
                    } else {
                        if self.printer.write_open[j as usize] {
                            let mut t0 = take(&mut self.printer.write_file[j as usize]);
                            let r1 = a_close(&mut t0);
                            self.printer.write_file[j as usize] = t0;
                            r1;
                        }
                        if self.memory.subtype(p) == CLOSE_NODE {
                            self.printer.write_open[j as usize] = false;
                        } else if j < 16 {
                            self.files.cur_name = StrNumber(self.memory.open_name(p));
                            self.files.cur_area = StrNumber(self.memory.open_area(p));
                            self.files.cur_ext = StrNumber(self.memory.open_ext(p));
                            if self.files.cur_ext == 337 {
                                self.files.cur_ext = StrNumber(790);
                            }
                            self.files
                                .pack_file_name(
                                    self.files.cur_name,
                                    self.files.cur_area,
                                    self.files.cur_ext,
                                    &mut self.strings,
                                );
                            while !{
                                let mut t2 = take(&mut self.printer.write_file[j as usize]);
                                let r3 = self.files.a_open_out(&mut t2);
                                self.printer.write_file[j as usize] = t2;
                                r3
                            } {
                                self.prompt_file_name(StrNumber(1302), StrNumber(790))?;
                            }
                            self.printer.write_open[j as usize] = true;
                        }
                    };
                }
            }
            SPECIAL_NODE => {
                self.special_out(p)?;
            }
            LANGUAGE_NODE => {}
            _ => {
                return Err(Exit::Confusion(StrNumber(1301)));
            }
        };
        Ok(())
    }

    /// Here is a subroutine that creates a whatsit node having a given [`subtype`]
    /// and a given number of words. It initializes only the first word of the whatsit,
    /// and appends it to the current list.
    ///
    /// §1352
    ///
    /// [`subtype`]: crate::memory::Memory::subtype
    pub fn new_whatsit(&mut self, mut s: i32, mut w: i32) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        p = self.get_node(w)?;
        self.memory.set_type(p, WHATSIT_NODE);
        self.memory.set_subtype(p, s);
        self.memory.set_link(self.modes.tail(), p);
        self.modes.set_tail(p);
        Ok(())
    }

    /// The next subroutine uses [`cur_chr`] to decide what sort of whatsit is
    /// involved, and also inserts a [`write_stream`] number.
    ///
    /// §1353
    ///
    /// [`cur_chr`]: field@crate::input::Input::cur_chr
    /// [`write_stream`]: crate::memory::Memory::write_stream
    pub fn new_write_whatsit(&mut self, mut w: i32) -> Result<(), Exit> {
        self.new_whatsit(self.input.cur_chr, w)?;
        if w != WRITE_NODE_SIZE {
            self.scan_four_bit_int()?;
        } else {
            self.scan_int()?;
            if self.scanner.cur_val < 0 {
                self.scanner.cur_val = 17;
            } else if self.scanner.cur_val > 15 {
                self.scanner.cur_val = 16;
            }
        };
        self.memory.set_write_stream(self.modes.tail(), self.scanner.cur_val);
        Ok(())
    }

    /// §1351
    pub fn do_extension(&mut self) -> Result<(), Exit> {
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        match self.input.cur_chr {
            OPEN_NODE => {
                self.new_write_whatsit(OPEN_NODE_SIZE)?;
                self.scan_optional_equals()?;
                self.scan_file_name()?;
                self.memory.set_open_name(self.modes.tail(), self.files.cur_name.0);
                self.memory.set_open_area(self.modes.tail(), self.files.cur_area.0);
                self.memory.set_open_ext(self.modes.tail(), self.files.cur_ext.0);
            }
            WRITE_NODE => {
                k = self.input.cur_cs.0;
                self.new_write_whatsit(WRITE_NODE_SIZE)?;
                self.input.cur_cs = Pointer(k);
                p = self.scan_toks(false, false)?;
                self.memory.set_write_tokens(self.modes.tail(), self.input.def_ref);
            }
            CLOSE_NODE => {
                self.new_write_whatsit(WRITE_NODE_SIZE)?;
                self.memory.set_write_tokens(self.modes.tail(), Pointer(0));
            }
            SPECIAL_NODE => {
                self.new_whatsit(SPECIAL_NODE, WRITE_NODE_SIZE)?;
                self.memory.set_write_stream(self.modes.tail(), 0);
                p = self.scan_toks(false, true)?;
                self.memory.set_write_tokens(self.modes.tail(), self.input.def_ref);
            }
            IMMEDIATE_CODE => {
                self.get_x_token()?;
                if self.input.cur_cmd == EXTENSION && self.input.cur_chr <= CLOSE_NODE {
                    p = self.modes.tail();
                    self.do_extension()?;
                    self.out_what(self.modes.tail())?;
                    self.memory.flush_node_list(self.modes.tail())?;
                    self.modes.set_tail(p);
                    self.memory.set_link(p, Pointer(0));
                } else {
                    self.back_input()?;
                };
            }
            SET_LANGUAGE_CODE => {
                if (self.modes.mode()).abs() != HMODE {
                    self.report_illegal_case()?;
                } else {
                    self.new_whatsit(LANGUAGE_NODE, SMALL_NODE_SIZE)?;
                    self.scan_int()?;
                    if self.scanner.cur_val <= 0 {
                        self.modes.set_clang(0);
                    } else if self.scanner.cur_val > 255 {
                        self.modes.set_clang(0);
                    } else {
                        self.modes.set_clang(self.scanner.cur_val);
                    };
                    self.memory.set_what_lang(self.modes.tail(), self.modes.clang());
                    let t0 = norm_min(self.equivalents.left_hyphen_min());
                    self.memory.set_what_lhm(self.modes.tail(), t0);
                    let t1 = norm_min(self.equivalents.right_hyphen_min());
                    self.memory.set_what_rhm(self.modes.tail(), t1);
                };
            }
            _ => {
                return Err(Exit::Confusion(StrNumber(1293)));
            }
        };
        Ok(())
    }

    /// The `\language` extension is somewhat different.
    /// We need a subroutine that comes into play when a character of
    /// a non-[`clang`] language is being appended to the current paragraph.
    ///
    /// §1379
    ///
    /// [`clang`]: crate::modes::SemanticNest::clang
    pub fn fix_language(&mut self) -> Result<(), Exit> {
        let mut l: i32 = 0;
        if self.equivalents.language() <= 0 {
            l = 0;
        } else if self.equivalents.language() > 255 {
            l = 0;
        } else {
            l = self.equivalents.language();
        };
        if l != self.modes.clang() {
            self.new_whatsit(LANGUAGE_NODE, SMALL_NODE_SIZE)?;
            self.memory.set_what_lang(self.modes.tail(), l);
            self.modes.set_clang(l);
            let t0 = norm_min(self.equivalents.left_hyphen_min());
            self.memory.set_what_lhm(self.modes.tail(), t0);
            let t1 = norm_min(self.equivalents.right_hyphen_min());
            self.memory.set_what_rhm(self.modes.tail(), t1);
        }
        Ok(())
    }
}
