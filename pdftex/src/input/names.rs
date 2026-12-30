//! File names and the job name.
//!
//! Methods of [`Tex`]:
//!
//! - [`scan_braced_name`](crate::Tex::scan_braced_name): Read the characters of a name in braces.
//! - [`scan_file_name`](crate::Tex::scan_file_name)
//! - [`prompt_file_name`](crate::Tex::prompt_file_name): If some trouble arises when TeX tries to open a file, the following routine calls upon the user to supply another file name.
//! - [`open_log_file`](crate::Tex::open_log_file): The `open_log_file` routine is used to open the transcript file and to help it catch up to what has previously been printed on the terminal.
//! - [`start_input`](crate::Tex::start_input): TeX will `\input` something.
//! - [`open_fmt_file`](crate::Tex::open_fmt_file): Here is the only place we use `pack_buffered_name`.
//!
//! # File names
//!
//! Part 29 of the book, §543 to §570.
//!
//! ## §543
//!
//! It’s time now to fret about file names.  Besides the fact that different
//! operating systems treat files in different ways, we must cope with the
//! fact that completely different naming conventions are used by different
//! groups of people. The following programs show what is required for one
//! particular operating system; similar routines for other systems are not
//! difficult to devise.
//!
//! TeX assumes that a file name has three parts: the name proper; its
//! “extension”; and a “file area” where it is found in an external file
//! system.  The extension of an input file or a write file is assumed to be
//! ‘`.tex`’ unless otherwise specified; it is ‘`.log`’ on the
//! transcript file that records each run of TeX; it is ‘`.tfm`’ on the font
//! metric files that describe characters in the fonts TeX uses; it is
//! ‘`.dvi`’ on the output files that specify typesetting information; and it
//! is ‘`.fmt`’ on the format files written by `INITEX` to initialize TeX.
//! The file area can be arbitrary on input files, but files are usually
//! output to the user’s current area.  If an input file cannot be
//! found on the specified area, TeX will look for it on a special system
//! area; this special area is intended for commonly used input files like
//! `webmac.tex`.
//!
//! Simple uses of TeX refer only to file names that have no explicit
//! extension or area. For example, a person usually says ‘`\input` `paper`’
//! or ‘`\font\tenrm` `=` `helvetica`’ instead of ‘`\input`
//! `paper.new`’ or ‘`\font\tenrm` `=` `<csd.knuth>test`’. Simple file
//! names are best, because they make the TeX source files portable;
//! whenever a file name consists entirely of letters and digits, it should be
//! treated in the same way by all implementations of TeX. However, users
//! need the ability to refer to other files in their environment, especially
//! when responding to error messages concerning unopenable files; therefore
//! we want to let them use the syntax that appears in their favorite
//! operating system.
//!
//! The following procedures don’t allow spaces to be part of
//! file names; but some users seem to like names that are spaced-out.
//! System-dependent changes to allow such things should probably
//! be made with reluctance, and only when an entire file name that
//! includes spaces is “quoted” somehow.
//!
//! ## §544
//!
//! In order to isolate the system-dependent aspects of file names, the
//! system-independent parts of TeX are expressed in terms
//! of three system-dependent
//! procedures called [`begin_name`], [`more_name`], and [`end_name`]. In
//! essence, if the user-specified characters of the file name are `c_1…c_n`,
//! the system-independent driver program does the operations
//!
//! ~~~text
//! begin_name; more_name(c_1); … ; more_name(c_n);
//!  end_name.
//! ~~~
//!
//! These three procedures communicate with each other via global variables.
//! Afterwards the file name will appear in the string pool as three strings
//! called [`cur_name`],
//! [`cur_area`], and [`cur_ext`]; the latter two are null (i.e.,
//! `""`), unless they were explicitly specified by the user.
//!
//! Actually the situation is slightly more complicated, because TeX needs
//! to know when the file name ends. The [`more_name`] routine is a function
//! (with side effects) that returns `true` on the calls [`more_name`]`(c_1)`,
//! …, [`more_name`]`(c_(n-1))`. The final call [`more_name`]`(c_n)`
//! returns `false`; or, it returns `true` and the token following `c_n` is
//! something like ‘`\hbox`’ (i.e., not a character). In other words,
//! [`more_name`] is supposed to return `true` unless it is sure that the
//! file name has been completely scanned; and [`end_name`] is supposed to be able
//! to finish the assembly of [`cur_name`], [`cur_area`], and [`cur_ext`] regardless of
//! whether [`more_name(c_n)`] returned `true` or `false`.
//!
//! ## §545
//!
//! The file names we shall deal with for illustrative purposes have the
//! following structure:  If the name contains ‘`>`’ or ‘`:`’, the file area
//! consists of all characters up to and including the final such character;
//! otherwise the file area is null.  If the remaining file name contains
//! ‘`.`’, the file extension consists of all such characters from the first
//! remaining ‘`.`’ to the end, otherwise the file extension is null.
//!
//! We can scan such file names easily by using two global variables that keep track
//! of the occurrences of area and extension delimiters:
//!
//! ## §546
//!
//! Input files that can’t be found in the user’s area may appear in a standard
//! system area called `TEX_area`. Font metric files whose areas are not given
//! explicitly are assumed to appear in a standard system area called
//! `TEX_font_area`.  These system area names will, of course, vary from place
//! to place.
//!
//! ## §552
//!
//! A messier routine is also needed, since format file names must be scanned
//! before TeX’s string mechanism has been initialized. We shall use the
//! global variable `TEX_format_default` to supply the text for default system areas
//! and extensions related to format files.
//!
//! ## §559
//!
//! The global variable [`name_in_progress`] is used to prevent recursive
//! use of [`scan_file_name`], since the [`begin_name`] and other procedures
//! communicate via global variables. Recursion would arise only by
//! devious tricks like ‘`\input\input f`’; such attempts at sabotage
//! must be thwarted. Furthermore, [`name_in_progress`] prevents `\input`
//! from being initiated when a font size specification is being scanned.
//!
//! Another global variable, [`job_name`], contains the file name that was first
//! `\input` by the user. This name is extended by ‘`.log`’ and ‘`.dvi`’
//! and ‘`.fmt`’ in the names of TeX’s output files.
//!
//! ## §560
//!
//! Initially `job_name=0`; it becomes nonzero as soon as the true name is known.
//! We have `job_name=0` if and only if the ‘`log`’ file has not been opened,
//! except of course for a short time just after [`job_name`] has become nonzero.
//!
//! ## §564
//!
//! Here’s an example of how these conventions are used. Whenever it is time to
//! ship out a box of stuff, we shall use the macro `ensure_dvi_open`.
//!
//! ## §567
//!
//! Sometimes [`open_log_file`] is called at awkward moments when TeX is
//! unable to print error messages or even to [`show_context`].
//! The [`prompt_file_name`] routine can result in a [`fatal_error`], but the [`error`]
//! routine will not be invoked because [`log_opened`] will be false.
//!
//! The normal idea of [`batch_mode`] is that nothing at all should be written
//! on the terminal. However, in the unusual case that
//! no log file could be opened, we make an exception and allow
//! an explanatory message to be seen.
//!
//! Incidentally, the program always refers to the log file as a ‘`transcript file`’, because some systems cannot use the extension ‘`.log`’ for
//! this file.
//!
//! ## §570
//!
//! Here we have to remember to tell the [`input_ln`] routine not to
//! start with a `get`. If the file is empty, it is considered to
//! contain a single blank line.
//!
//! [`batch_mode`]: crate::errors::BATCH_MODE
//! [`begin_name`]: crate::input::names::FileNames::begin_name
//! [`cur_area`]: field@crate::input::names::FileNames::cur_area
//! [`cur_ext`]: field@crate::input::names::FileNames::cur_ext
//! [`cur_name`]: field@crate::input::names::FileNames::cur_name
//! [`end_name`]: crate::input::names::FileNames::end_name
//! [`error`]: crate::Tex::error
//! [`fatal_error`]: crate::Tex::fatal_error
//! [`input_ln`]: crate::Tex::input_ln
//! [`job_name`]: field@crate::input::names::FileNames::job_name
//! [`log_opened`]: field@crate::input::names::FileNames::log_opened
//! [`more_name`]: crate::input::names::FileNames::more_name
//! [`more_name(c_n)`]: crate::input::names::FileNames::more_name
//! [`name_in_progress`]: field@crate::input::names::FileNames::name_in_progress
//! [`open_log_file`]: crate::Tex::open_log_file
//! [`prompt_file_name`]: crate::Tex::prompt_file_name
//! [`scan_file_name`]: crate::Tex::scan_file_name
//! [`show_context`]: crate::Tex::show_context

use crate::Tex;
use crate::config::{FILE_NAME_SIZE, MAX_PRINT_LINE, MAX_STRINGS, POOL_SIZE};
use crate::system::External;
use crate::strings::{PoolPointer, StrNumber, StringPool};
use crate::print::{LOG_ONLY, NEW_STRING, Printer, Selector, TERM_ONLY};
use crate::errors::{ERROR_STOP_MODE, Exit, SCROLL_MODE};
use crate::memory::Pointer;
use crate::memory::word::MemoryWord;
use crate::commands::{LEFT_BRACE, OTHER_CHAR, SPACER};
use crate::equivalents::Equivalents;
use crate::input::{Input, NEW_LINE, ScannerStatus, TOKEN_LIST};
use pascal_rt::{PascalFile, TextFile, boxed, set_text, take, zero};

/// Length of the `TEX_format_default` string.
///
/// §552
pub const FORMAT_DEFAULT_LENGTH: i32 = 9;

/// The extension, as a `WEB` constant.
///
/// §552
pub const FORMAT_EXTENSION: i32 = 931;

/// File names and the job name.
pub struct FileNames {
    /// On some systems this may be a `record` variable.
    ///
    /// §32
    pub name_of_file: Box<[u8]>,
    /// This many characters are actually relevant in [`name_of_file`] (the rest are blank).
    ///
    /// §32
    ///
    /// [`name_of_file`]: field@crate::input::names::FileNames::name_of_file
    pub name_length: i32,
    /// Was the file found in the current directory?
    ///
    /// §20
    pub name_is_local: bool,
    /// Name of file just scanned.
    ///
    /// §544
    pub cur_name: StrNumber,
    /// File area just scanned, or `""`.
    ///
    /// §544
    pub cur_area: StrNumber,
    /// File extension just scanned, or `""`.
    ///
    /// §544
    pub cur_ext: StrNumber,
    /// The most recent ‘`/`’, if any.
    ///
    /// §545
    pub area_delimiter: PoolPointer,
    /// The most recent ‘`.`’, if any.
    ///
    /// §545
    pub ext_delimiter: PoolPointer,
    /// Are we between quotes?
    ///
    /// §545
    pub quoted_filename: bool,
    /// Does a space end the name?
    ///
    /// §545
    pub stop_at_space: bool,
    /// §552
    pub tex_format_default: Box<[u8]>,
    /// Is a file name being scanned?
    ///
    /// §559
    pub name_in_progress: bool,
    /// Principal file name.
    ///
    /// §559
    pub job_name: StrNumber,
    /// Has the transcript file been opened?
    ///
    /// §559
    pub log_opened: bool,
    /// Full name of the output file.
    ///
    /// §564
    pub output_file_name: StrNumber,
    /// Full name of the log file.
    ///
    /// §564
    pub log_name: StrNumber,
}

impl Default for FileNames {
    fn default() -> Self {
        FileNames {
            name_of_file: boxed(4096),
            name_length: 0,
            name_is_local: false,
            cur_name: StrNumber(0),
            cur_area: StrNumber(0),
            cur_ext: StrNumber(0),
            area_delimiter: PoolPointer(0),
            ext_delimiter: PoolPointer(0),
            quoted_filename: false,
            stop_at_space: false,
            tex_format_default: boxed(9),
            name_in_progress: false,
            job_name: StrNumber(0),
            log_opened: false,
            output_file_name: StrNumber(0),
            log_name: StrNumber(0),
        }
    }
}

impl Equivalents {
    /// §550
    pub fn print_file_name(
        &mut self,
        mut n: i32,
        mut a: i32,
        mut e: i32,
        printer: &mut Printer,
        strings: &mut StringPool,
    ) {
        let mut must_quote: bool = false;
        must_quote = strings.has_space(a) || strings.has_space(n)
            || strings.has_space(e);
        if must_quote {
            printer.print_char(34, self, strings);
        }
        strings.print_unquoted(a, self, printer);
        strings.print_unquoted(n, self, printer);
        strings.print_unquoted(e, self, printer);
        if must_quote {
            printer.print_char(34, self, strings);
        }
    }
}

impl FileNames {
    /// Here now is the first of the system-dependent routines for file name scanning.
    ///
    /// §547
    pub fn begin_name(&mut self) {
        self.area_delimiter = PoolPointer(0);
        self.ext_delimiter = PoolPointer(0);
        self.quoted_filename = false;
    }

    /// And here’s the second. The string pool might change as the file name is
    /// being scanned, since a new `\csname` might be entered; therefore we keep
    /// [`area_delimiter`] and [`ext_delimiter`] relative to the beginning of the current
    /// string, instead of assigning an absolute address like [`pool_ptr`] to them.
    ///
    /// §548
    ///
    /// [`area_delimiter`]: field@crate::input::names::FileNames::area_delimiter
    /// [`ext_delimiter`]: field@crate::input::names::FileNames::ext_delimiter
    /// [`pool_ptr`]: field@crate::strings::StringPool::pool_ptr
    pub fn more_name(
        &mut self,
        mut c: i32,
        strings: &mut StringPool,
    ) -> Result<bool, Exit> {
        let mut ret: bool = false;
        if c == 32 && self.stop_at_space && !self.quoted_filename {
            ret = false;
        } else if c == 34 {
            self.quoted_filename = !self.quoted_filename;
            ret = true;
        } else {
            if strings.pool_ptr + 1 > POOL_SIZE {
                return Err(
                    Exit::Overflow(StrNumber(259), POOL_SIZE - strings.init_pool_ptr.0),
                );
            }
            strings.str_pool[strings.pool_ptr.index()] = c as u8;
            strings.pool_ptr += 1;
            if c == 47 {
                self.area_delimiter = PoolPointer(strings.cur_length());
                self.ext_delimiter = PoolPointer(0);
            } else if c == 46 {
                self.ext_delimiter = PoolPointer(strings.cur_length());
            }
            ret = true;
        };
        Ok(ret)
    }

    /// Put quotes around `str_pool[s..t-1]` if there is a space in it.
    ///
    /// The third.
    ///
    /// §549
    pub fn quote_part(
        &mut self,
        mut s: PoolPointer,
        mut t: PoolPointer,
        strings: &mut StringPool,
    ) {
        let mut j: PoolPointer = PoolPointer(0);
        let mut must_quote: bool = false;
        must_quote = false;
        for i0 in s.0..=(t - 1).0 {
            j = PoolPointer(i0);
            if strings.str_pool[j.index()] as i32 == 32 {
                must_quote = true;
            }
        }
        if must_quote {
            for i1 in (t.0..=(strings.pool_ptr - 1).0).rev() {
                j = PoolPointer(i1);
                strings.str_pool[(j + 2).index()] = strings.str_pool[j.index()] as i32
                    as u8;
            }
            strings.str_pool[(t + 1).index()] = 34;
            for i2 in (s.0..=(t - 1).0).rev() {
                j = PoolPointer(i2);
                strings.str_pool[(j + 1).index()] = strings.str_pool[j.index()] as i32
                    as u8;
            }
            strings.str_pool[s.index()] = 34;
            strings.pool_ptr += 2;
            if s.0 < strings.str_start[strings.str_ptr.index()].0 + self.area_delimiter.0
            {
                self.area_delimiter += 2;
            }
            if self.ext_delimiter != 0
                && s.0
                    < strings.str_start[strings.str_ptr.index()].0 + self.ext_delimiter.0
                        - 1
            {
                self.ext_delimiter += 2;
            }
        }
    }

    /// §549
    pub fn end_name(&mut self, strings: &mut StringPool) -> Result<(), Exit> {
        if strings.str_ptr + 3 > MAX_STRINGS {
            return Err(
                Exit::Overflow(StrNumber(260), MAX_STRINGS - strings.init_str_ptr.0),
            );
        }
        if strings.pool_ptr + 6 > POOL_SIZE {
            return Err(
                Exit::Overflow(StrNumber(259), POOL_SIZE - strings.init_pool_ptr.0),
            );
        }
        if self.area_delimiter != 0 {
            self.quote_part(
                strings.str_start[strings.str_ptr.index()],
                PoolPointer(
                    strings.str_start[strings.str_ptr.index()].0 + self.area_delimiter.0,
                ),
                strings,
            );
        }
        if self.ext_delimiter == 0 {
            self.quote_part(
                PoolPointer(
                    strings.str_start[strings.str_ptr.index()].0 + self.area_delimiter.0,
                ),
                strings.pool_ptr,
                strings,
            );
        } else {
            self.quote_part(
                PoolPointer(
                    strings.str_start[strings.str_ptr.index()].0 + self.area_delimiter.0,
                ),
                PoolPointer(
                    strings.str_start[strings.str_ptr.index()].0 + self.ext_delimiter.0
                        - 1,
                ),
                strings,
            );
            self.quote_part(
                PoolPointer(
                    strings.str_start[strings.str_ptr.index()].0 + self.ext_delimiter.0
                        - 1,
                ),
                strings.pool_ptr,
                strings,
            );
        };
        if self.area_delimiter == 0 {
            self.cur_area = StrNumber(347);
        } else {
            self.cur_area = strings.str_ptr;
            strings.str_start[(strings.str_ptr + 1).index()] = PoolPointer(
                strings.str_start[strings.str_ptr.index()].0 + self.area_delimiter.0,
            );
            strings.str_ptr += 1;
        };
        if self.ext_delimiter == 0 {
            self.cur_ext = StrNumber(347);
            self.cur_name = strings.make_string()?;
        } else {
            self.cur_name = strings.str_ptr;
            strings.str_start[(strings.str_ptr + 1).index()] = PoolPointer(
                strings.str_start[strings.str_ptr.index()].0 + self.ext_delimiter.0
                    - self.area_delimiter.0 - 1,
            );
            strings.str_ptr += 1;
            self.cur_ext = strings.make_string()?;
        };
        Ok(())
    }

    /// Another system-dependent routine is needed to convert three internal
    /// TeX strings
    /// into the [`name_of_file`] value that is used to open files. The present code
    /// allows both lowercase and uppercase letters in the file name.
    ///
    /// §551
    ///
    /// [`name_of_file`]: field@crate::input::names::FileNames::name_of_file
    pub fn pack_file_name(
        &mut self,
        mut n: StrNumber,
        mut a: StrNumber,
        mut e: StrNumber,
        strings: &mut StringPool,
    ) {
        let mut k: i32 = 0;
        let mut c: i32 = 0;
        let mut j: PoolPointer = PoolPointer(0);
        k = 0;
        for i0 in strings
            .str_start[a.index()]
            .0..=(strings.str_start[(a + 1).index()] - 1).0
        {
            j = PoolPointer(i0);
            c = strings.str_pool[j.index()] as i32;
            if c != 34 {
                k += 1;
                if k <= FILE_NAME_SIZE {
                    self.name_of_file[(k - 1) as usize] = strings.xchr[c as usize];
                }
            }
        }
        for i1 in strings
            .str_start[n.index()]
            .0..=(strings.str_start[(n + 1).index()] - 1).0
        {
            j = PoolPointer(i1);
            c = strings.str_pool[j.index()] as i32;
            if c != 34 {
                k += 1;
                if k <= FILE_NAME_SIZE {
                    self.name_of_file[(k - 1) as usize] = strings.xchr[c as usize];
                }
            }
        }
        for i2 in strings
            .str_start[e.index()]
            .0..=(strings.str_start[(e + 1).index()] - 1).0
        {
            j = PoolPointer(i2);
            c = strings.str_pool[j.index()] as i32;
            if c != 34 {
                k += 1;
                if k <= FILE_NAME_SIZE {
                    self.name_of_file[(k - 1) as usize] = strings.xchr[c as usize];
                }
            }
        }
        if k <= FILE_NAME_SIZE {
            self.name_length = k;
        } else {
            self.name_length = FILE_NAME_SIZE;
        };
        for i3 in self.name_length + 1..=FILE_NAME_SIZE {
            k = i3;
            self.name_of_file[(k - 1) as usize] = b' ';
        }
    }

    /// Here is the messy routine that was just mentioned. It sets [`name_of_file`]
    /// from the first `n` characters of `TEX_format_default`, followed by
    /// `buffer[a..b]`, followed by the last `format_ext_length` characters of
    /// `TEX_format_default`.
    ///
    /// We dare not give error messages here, since TeX calls this routine before
    /// the [`error`] routine is ready to roll. Instead, we simply drop excess characters,
    /// since the error will be detected in another way when a strange file name
    /// isn’t found.
    ///
    /// §555
    ///
    /// [`error`]: crate::Tex::error
    /// [`name_of_file`]: field@crate::input::names::FileNames::name_of_file
    pub fn pack_buffered_name(
        &mut self,
        mut n: i32,
        mut a: i32,
        mut b: i32,
        input: &mut Input,
        strings: &mut StringPool,
    ) {
        let mut k: i32 = 0;
        let mut c: i32 = 0;
        let mut j: i32 = 0;
        if n + b - a + 5 > FILE_NAME_SIZE {
            b = a + FILE_NAME_SIZE - n - 5;
        }
        k = 0;
        for i0 in 1..=n {
            j = i0;
            c = strings.xord[self.tex_format_default[(j - 1) as usize] as usize] as i32;
            if c != 34 {
                k += 1;
                if k <= FILE_NAME_SIZE {
                    self.name_of_file[(k - 1) as usize] = strings.xchr[c as usize];
                }
            }
        }
        for i1 in a..=b {
            j = i1;
            c = input.buffer[j as usize] as i32;
            if c != 34 {
                k += 1;
                if k <= FILE_NAME_SIZE {
                    self.name_of_file[(k - 1) as usize] = strings.xchr[c as usize];
                }
            }
        }
        for i2 in 6..=FORMAT_DEFAULT_LENGTH {
            j = i2;
            c = strings.xord[self.tex_format_default[(j - 1) as usize] as usize] as i32;
            if c != 34 {
                k += 1;
                if k <= FILE_NAME_SIZE {
                    self.name_of_file[(k - 1) as usize] = strings.xchr[c as usize];
                }
            }
        }
        if k <= FILE_NAME_SIZE {
            self.name_length = k;
        } else {
            self.name_length = FILE_NAME_SIZE;
        };
        for i3 in self.name_length + 1..=FILE_NAME_SIZE {
            k = i3;
            self.name_of_file[(k - 1) as usize] = b' ';
        }
    }

    /// Operating systems often make it possible to determine the exact name (and
    /// possible version number) of a file that has been opened. The following routine,
    /// which simply makes a TeX string from the value of [`name_of_file`], should
    /// ideally be changed to deduce the full name of file `f`, which is the file
    /// most recently opened, if it is possible to do this in a Pascal program.
    ///
    /// This routine might be called after string memory has overflowed, hence
    /// we dare not use ‘`str_room`’.
    ///
    /// §557
    ///
    /// [`name_of_file`]: field@crate::input::names::FileNames::name_of_file
    pub fn make_name_string(
        &mut self,
        strings: &mut StringPool,
    ) -> Result<StrNumber, Exit> {
        let mut ret: StrNumber = StrNumber(0);
        let mut k: i32 = 0;
        if strings.pool_ptr + self.name_length > POOL_SIZE
            || strings.str_ptr == MAX_STRINGS || strings.cur_length() > 0
        {
            ret = StrNumber(63);
        } else {
            for i0 in 1..=self.name_length {
                k = i0;
                strings.str_pool[strings.pool_ptr.index()] = strings
                    .xord[self.name_of_file[(k - 1) as usize] as usize] as i32 as u8;
                strings.pool_ptr += 1;
            }
            ret = strings.make_string()?;
        };
        Ok(ret)
    }

    /// §557
    pub fn a_make_name_string(
        &mut self,
        f: &mut TextFile,
        strings: &mut StringPool,
    ) -> Result<StrNumber, Exit> {
        let mut ret: StrNumber = StrNumber(0);
        ret = self.make_name_string(strings)?;
        Ok(ret)
    }

    /// §557
    pub fn b_make_name_string(
        &mut self,
        f: &mut PascalFile<u8>,
        strings: &mut StringPool,
    ) -> Result<StrNumber, Exit> {
        let mut ret: StrNumber = StrNumber(0);
        ret = self.make_name_string(strings)?;
        Ok(ret)
    }

    /// §557
    pub fn w_make_name_string(
        &mut self,
        f: &mut PascalFile<MemoryWord>,
        strings: &mut StringPool,
    ) -> Result<StrNumber, Exit> {
        let mut ret: StrNumber = StrNumber(0);
        ret = self.make_name_string(strings)?;
        Ok(ret)
    }

    /// `s = ".log"`, `".dvi"`, or [`format_extension`].
    ///
    /// Here is a routine that manufactures the output file names, assuming that
    /// `job_name<>0`. It ignores and changes the current settings of [`cur_area`]
    /// and [`cur_ext`].
    ///
    /// §561
    ///
    /// [`cur_area`]: field@crate::input::names::FileNames::cur_area
    /// [`cur_ext`]: field@crate::input::names::FileNames::cur_ext
    /// [`format_extension`]: crate::input::names::FORMAT_EXTENSION
    pub fn pack_job_name(&mut self, mut s: StrNumber, strings: &mut StringPool) {
        self.cur_area = StrNumber(347);
        self.cur_ext = s;
        self.cur_name = self.job_name;
        self.pack_file_name(self.cur_name, self.cur_area, self.cur_ext, strings);
    }
}

impl StringPool {
    /// Is there a space in string `s`?
    ///
    /// Conversely, here is a routine that takes three strings and prints a file
    /// name that might have produced them. (The routine is system dependent, because
    /// some operating systems put the file area last instead of first.)
    ///
    /// §550
    pub fn has_space(&mut self, mut s: i32) -> bool {
        let mut ret: bool = false;
        let mut j: PoolPointer = PoolPointer(0);
        ret = false;
        if s != 0 {
            for i0 in self
                .str_start[s as usize]
                .0..=(self.str_start[(s + 1) as usize] - 1).0
            {
                j = PoolPointer(i0);
                if self.str_pool[j.index()] as i32 == 32 {
                    ret = true;
                }
            }
        }
        ret
    }

    /// Print string `s` without its quotes.
    ///
    /// §550
    pub fn print_unquoted(
        &mut self,
        mut s: i32,
        equivalents: &mut Equivalents,
        printer: &mut Printer,
    ) {
        let mut j: PoolPointer = PoolPointer(0);
        if s != 0 {
            for i0 in self
                .str_start[s as usize]
                .0..=(self.str_start[(s + 1) as usize] - 1).0
            {
                j = PoolPointer(i0);
                if self.str_pool[j.index()] as i32 != 34 {
                    printer.print(self.str_pool[j.index()] as i32, equivalents, self);
                }
            }
        }
    }
}

/// # File names and the job name
///
/// See [`input::names`](crate::input::names).
impl Tex {
    /// Read the characters of a name in braces.
    ///
    /// Now let’s consider the “driver”
    /// routines by which TeX deals with file names
    /// in a system-independent manner.  First comes a procedure that looks for a
    /// file name in the input by calling [`get_x_token`] for the information.
    ///
    /// §558
    ///
    /// [`get_x_token`]: crate::Tex::get_x_token
    pub fn scan_braced_name(&mut self) -> Result<(), Exit> {
        let mut old_setting: Selector = Selector(0);
        let mut save_scanner_status: ScannerStatus = ScannerStatus(0);
        let mut save_def_ref: Pointer = Pointer(0);
        let mut save_cur_cs: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        let mut s: StrNumber = StrNumber(0);
        let mut i: PoolPointer = PoolPointer(0);
        let mut b: bool = false;
        save_scanner_status = self.input.scanner_status;
        save_def_ref = self.input.def_ref;
        save_cur_cs = self.input.cur_cs;
        self.input.cur_cs = self.input.warning_index;
        p = self.scan_toks(false, true)?;
        old_setting = self.printer.selector;
        self.printer.selector = NEW_STRING;
        self.show_token_list(
            self.memory.link(self.input.def_ref).0,
            0,
            POOL_SIZE - self.strings.pool_ptr.0,
        );
        self.printer.selector = old_setting;
        s = self.strings.make_string()?;
        self.memory.delete_token_ref(self.input.def_ref);
        self.input.def_ref = save_def_ref;
        self.input.cur_cs = save_cur_cs;
        self.input.scanner_status = save_scanner_status;
        self.files.stop_at_space = false;
        self.files.begin_name();
        for i0 in self
            .strings
            .str_start[s.index()]
            .0..=(self.strings.str_start[(s + 1).index()] - 1).0
        {
            i = PoolPointer(i0);
            b = self
                .files
                .more_name(self.strings.str_pool[i.index()] as i32, &mut self.strings)?;
        }
        self.files.stop_at_space = true;
        Ok(())
    }

    /// §558
    pub fn scan_file_name(&mut self) -> Result<(), Exit> {
        let mut save_warning_index: Pointer = Pointer(0);
        'l30: {
            self.files.name_in_progress = true;
            save_warning_index = self.input.warning_index;
            self.input.warning_index = self.input.cur_cs;
            loop {
                self.get_x_token()?;
                if self.input.cur_cmd != SPACER {
                    break;
                }
            };
            self.back_input()?;
            if self.input.cur_cmd == LEFT_BRACE {
                self.scan_braced_name()?;
            } else {
                self.files.begin_name();
                loop {
                    self.get_x_token()?;
                    if self.input.cur_cmd != SPACER {
                        break;
                    }
                };
                loop {
                    if self.input.cur_cmd > OTHER_CHAR || self.input.cur_chr > 255 {
                        self.back_input()?;
                        break 'l30;
                    }
                    if self.input.cur_chr == 32 && self.input.state() != TOKEN_LIST
                        && self.input.loc() > self.input.limit()
                    {
                        break 'l30;
                    }
                    if !self.files.more_name(self.input.cur_chr, &mut self.strings)? {
                        break 'l30;
                    }
                    self.get_x_token()?;
                };
            };
        };
        self.files.end_name(&mut self.strings)?;
        self.files.name_in_progress = false;
        self.input.warning_index = save_warning_index;
        Ok(())
    }

    /// If some trouble arises when TeX tries to open a file, the following
    /// routine calls upon the user to supply another file name. Parameter `s`
    /// is used in the error message to identify the type of file; parameter `e`
    /// is the default extension if none is given. Upon exit from the routine,
    /// variables [`cur_name`], [`cur_area`], [`cur_ext`], and [`name_of_file`] are
    /// ready for another attempt at file opening.
    ///
    /// §562
    ///
    /// [`cur_area`]: field@crate::input::names::FileNames::cur_area
    /// [`cur_ext`]: field@crate::input::names::FileNames::cur_ext
    /// [`cur_name`]: field@crate::input::names::FileNames::cur_name
    /// [`name_of_file`]: field@crate::input::names::FileNames::name_of_file
    pub fn prompt_file_name(
        &mut self,
        mut s: StrNumber,
        mut e: StrNumber,
    ) -> Result<(), Exit> {
        let mut k: i32 = 0;
        let mut saved_cur_name: StrNumber = StrNumber(0);
        let mut saved_cur_ext: StrNumber = StrNumber(0);
        let mut saved_cur_area: StrNumber = StrNumber(0);
        if self.errors.interaction == SCROLL_MODE {}
        if s == 932 {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
            self.printer.print(933, &mut self.equivalents, &mut self.strings);
        } else {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
            self.printer.print(934, &mut self.equivalents, &mut self.strings);
        };
        self.equivalents
            .print_file_name(
                self.files.cur_name.0,
                self.files.cur_area.0,
                self.files.cur_ext.0,
                &mut self.printer,
                &mut self.strings,
            );
        self.printer.print(935, &mut self.equivalents, &mut self.strings);
        if e == 936 || e == 347 {
            self.show_context();
        }
        self.printer.print_ln();
        self.printer.print(937, &mut self.equivalents, &mut self.strings);
        if e != 347 {
            self.printer.print(938, &mut self.equivalents, &mut self.strings);
            self.printer.print(e.0, &mut self.equivalents, &mut self.strings);
            self.printer.print(39, &mut self.equivalents, &mut self.strings);
        }
        self.printer.print(41, &mut self.equivalents, &mut self.strings);
        self.printer.print_ln();
        self.printer.print_nl(StrNumber(939), &mut self.equivalents, &mut self.strings);
        self.printer.print(s.0, &mut self.equivalents, &mut self.strings);
        if self.errors.interaction < SCROLL_MODE {
            return Err(Exit::FatalError(StrNumber(940)));
        }
        saved_cur_name = self.files.cur_name;
        saved_cur_ext = self.files.cur_ext;
        saved_cur_area = self.files.cur_area;
        self.input.term_in.discard_input();
        self.printer.print(642, &mut self.equivalents, &mut self.strings);
        self.term_input()?;
        self.files.begin_name();
        k = self.input.first;
        while self.input.buffer[k as usize] as i32 == 32 && k < self.input.last {
            k += 1;
        }
        'l30: loop {
            if k == self.input.last {
                break 'l30;
            }
            if !self
                .files
                .more_name(self.input.buffer[k as usize] as i32, &mut self.strings)?
            {
                break 'l30;
            }
            k += 1;
        };
        self.files.end_name(&mut self.strings)?;
        if self.strings.length(self.files.cur_name) == 0 && self.files.cur_ext == 347
            && self.files.cur_area == 347
        {
            self.files.cur_name = saved_cur_name;
            self.files.cur_ext = saved_cur_ext;
            self.files.cur_area = saved_cur_area;
        } else if self.files.cur_ext == 347 {
            self.files.cur_ext = e;
        }
        self.files
            .pack_file_name(
                self.files.cur_name,
                self.files.cur_area,
                self.files.cur_ext,
                &mut self.strings,
            );
        Ok(())
    }

    /// The `open_log_file` routine is used to open the transcript file and to help
    /// it catch up to what has previously been printed on the terminal.
    ///
    /// §566
    pub fn open_log_file(&mut self) -> Result<(), Exit> {
        let mut old_setting: Selector = Selector(0);
        let mut k: i32 = 0;
        let mut l: i32 = 0;
        let mut months: [u8; 36] = zero();
        old_setting = self.printer.selector;
        if self.files.job_name == 0 {
            self.files.job_name = StrNumber(943);
        }
        self.files.pack_job_name(StrNumber(944), &mut self.strings);
        while !{
            let mut t0 = take(&mut self.printer.log_file);
            let r1 = self.files.a_open_out(&mut t0);
            self.printer.log_file = t0;
            r1
        } {
            self.printer.selector = TERM_ONLY;
            self.prompt_file_name(StrNumber(946), StrNumber(944))?;
        }
        self.files.log_name = {
            let mut t2 = take(&mut self.printer.log_file);
            let r3 = self.files.a_make_name_string(&mut t2, &mut self.strings);
            self.printer.log_file = t2;
            r3?
        };
        self.printer.selector = LOG_ONLY;
        self.files.log_opened = true;
        self.printer.log_file.write_text(b"This is pdfTeX, Version 3.141592653");
        self.printer.log_file.write_text(b"-2.6");
        self.printer.log_file.write_text(b"-1.40.29");
        self.printer
            .slow_print(
                self.job.format_ident.0,
                &mut self.equivalents,
                &mut self.strings,
            );
        self.printer.print(947, &mut self.equivalents, &mut self.strings);
        self.printer
            .print_int(
                self.equivalents.sys_day,
                &mut self.equivalents,
                &mut self.strings,
            );
        self.printer.print_char(32, &mut self.equivalents, &mut self.strings);
        set_text(&mut months, b"JANFEBMARAPRMAYJUNJULAUGSEPOCTNOVDEC");
        for i4 in 3 * self.equivalents.sys_month - 2..=3 * self.equivalents.sys_month {
            k = i4;
            self.printer.log_file.write_char(months[(k - 1) as usize]);
        }
        self.printer.print_char(32, &mut self.equivalents, &mut self.strings);
        self.printer
            .print_int(
                self.equivalents.sys_year,
                &mut self.equivalents,
                &mut self.strings,
            );
        self.printer.print_char(32, &mut self.equivalents, &mut self.strings);
        self.printer
            .print_two(
                self.equivalents.sys_time / 60,
                &mut self.equivalents,
                &mut self.strings,
            );
        self.printer.print_char(58, &mut self.equivalents, &mut self.strings);
        self.printer
            .print_two(
                self.equivalents.sys_time % 60,
                &mut self.equivalents,
                &mut self.strings,
            );
        if self.etex.etex_ex() {
            self.printer.log_file.write_ln();
            self.printer.log_file.write_text(b"entering extended mode");
        }
        self.input.input_stack[self.input.input_ptr as usize] = self.input.cur_input;
        self.printer.print_nl(StrNumber(945), &mut self.equivalents, &mut self.strings);
        l = self.input.input_stack[0].limit_field;
        if self.input.buffer[l as usize] as i32 == self.equivalents.end_line_char() {
            l -= 1;
        }
        for i5 in 1..=l {
            k = i5;
            self.printer
                .print(
                    self.input.buffer[k as usize] as i32,
                    &mut self.equivalents,
                    &mut self.strings,
                );
        }
        self.printer.print_ln();
        self.printer.selector = Selector(old_setting.0 + 2);
        Ok(())
    }

    /// TeX will `\input` something.
    ///
    /// Let’s turn now to the procedure that is used to initiate file reading
    /// when an ‘`\input`’ command is being processed.
    /// Beware: For historic reasons, this code foolishly conserves a tiny bit
    /// of string pool space; but that can confuse the interactive ‘`E`’ option.
    ///
    /// §569
    pub fn start_input(&mut self) -> Result<(), Exit> {
        let mut k: i32 = 0;
        let mut b: bool = false;
        let mut l: i32 = 0;
        let mut local: bool = false;
        self.scan_file_name()?;
        self.files
            .pack_file_name(
                self.files.cur_name,
                self.files.cur_area,
                self.files.cur_ext,
                &mut self.strings,
            );
        'l30: loop {
            self.begin_file_reading()?;
            if self.find_input() {
                if {
                    let mut t6 = take(
                        &mut self.input.input_file[(self.input.index() - 1) as usize],
                    );
                    let r7 = self.files.a_open_in(&mut t6);
                    self.input.input_file[(self.input.index() - 1) as usize] = t6;
                    r7
                } {
                    break 'l30;
                }
            }
            self.input.end_file_reading(&mut self.etex, &mut self.memory);
            self.prompt_file_name(StrNumber(932), StrNumber(347))?;
        };
        let t2 = {
            let mut t0 = take(
                &mut self.input.input_file[(self.input.index() - 1) as usize],
            );
            let r1 = self.files.a_make_name_string(&mut t0, &mut self.strings);
            self.input.input_file[(self.input.index() - 1) as usize] = t0;
            r1?
        }
            .0;
        self.input.set_name(t2);
        local = self.files.name_is_local;
        self.files.stop_at_space = false;
        self.files.begin_name();
        for i3 in 1..=self.files.name_length {
            k = i3;
            b = self
                .files
                .more_name(
                    self.strings.xord[self.files.name_of_file[(k - 1) as usize] as usize]
                        as i32,
                    &mut self.strings,
                )?;
        }
        self.files.stop_at_space = true;
        self.files.end_name(&mut self.strings)?;
        if self.files.job_name == 0 {
            self.files.job_name = self.files.cur_name;
            self.open_log_file()?;
        }
        if local {
            l = self.strings.length(StrNumber(self.input.name())) + 2;
        } else {
            l = self.strings.length(StrNumber(self.input.name()));
        };
        if self.printer.term_offset + l > MAX_PRINT_LINE - 2 {
            self.printer.print_ln();
        } else if self.printer.term_offset > 0 || self.printer.file_offset > 0 {
            self.printer.print_char(32, &mut self.equivalents, &mut self.strings);
        }
        self.printer.print_char(40, &mut self.equivalents, &mut self.strings);
        self.input.open_parens += 1;
        if local {
            self.printer.print(948, &mut self.equivalents, &mut self.strings);
        }
        self.printer
            .slow_print(self.input.name(), &mut self.equivalents, &mut self.strings);
        self.printer.term_out.flush();
        self.input.set_state(NEW_LINE);
        self.input.line = 1;
        if {
            let mut t4 = take(
                &mut self.input.input_file[(self.input.index() - 1) as usize],
            );
            let r5 = self.input_ln(&mut t4, false);
            self.input.input_file[(self.input.index() - 1) as usize] = t4;
            r5?
        } {}
        self.firm_up_the_line()?;
        if self.equivalents.end_line_char() < 0 || self.equivalents.end_line_char() > 255
        {
            self.input.set_limit(self.input.limit() - 1);
        } else {
            self.input.buffer[self.input.limit() as usize] = self
                .equivalents
                .end_line_char() as u8;
        };
        self.input.first = self.input.limit() + 1;
        self.input.set_loc(self.input.start());
        Ok(())
    }

    /// Here is the only place we use [`pack_buffered_name`]. This part of the program
    /// becomes active when a “virgin” TeX is trying to get going, just after
    /// the preliminary initialization, or when the user is substituting another
    /// format file by typing ‘`&`’ after the initial ‘`**`’ prompt.  The buffer
    /// contains the first line of input in `buffer[loc..(last-1)]`, where
    /// `loc<last` and `buffer[loc]<>" "`.
    ///
    /// §556
    ///
    /// [`pack_buffered_name`]: crate::input::names::FileNames::pack_buffered_name
    pub fn open_fmt_file(&mut self) -> bool {
        let mut ret: bool = false;
        let mut j: i32 = 0;
        'l40: {
            j = self.input.loc();
            if self.input.buffer[self.input.loc() as usize] as i32 == 38 {
                self.input.set_loc(self.input.loc() + 1);
                j = self.input.loc();
                self.input.buffer[self.input.last as usize] = 32;
                while self.input.buffer[j as usize] as i32 != 32 {
                    j += 1;
                }
                self.files
                    .pack_buffered_name(
                        0,
                        self.input.loc(),
                        j - 1,
                        &mut self.input,
                        &mut self.strings,
                    );
                if self.find_format() {
                    if {
                        let mut t0 = take(&mut self.job.fmt_file);
                        let r1 = self.files.w_open_in(&mut t0);
                        self.job.fmt_file = t0;
                        r1
                    } {
                        break 'l40;
                    }
                }
                self.printer.term_out.write_text(b"Sorry, I can't find that format;");
                self.printer.term_out.write_text(b" will try PLAIN.");
                self.printer.term_out.write_ln();
                self.printer.term_out.flush();
            }
            self.files.pack_buffered_name(5, 1, 0, &mut self.input, &mut self.strings);
            if self.find_format() {
                if {
                    let mut t2 = take(&mut self.job.fmt_file);
                    let r3 = self.files.w_open_in(&mut t2);
                    self.job.fmt_file = t2;
                    r3
                } {
                    break 'l40;
                }
            }
            self.printer.term_out.write_text(b"I can't find the PLAIN format file!");
            self.printer.term_out.write_ln();
            ret = false;
            return ret;
        };
        self.input.set_loc(j);
        ret = true;
        ret
    }
}
