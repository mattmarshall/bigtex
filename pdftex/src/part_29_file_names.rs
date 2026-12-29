//! Part 29: File names
//!
//! # §543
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
//! # §544
//!
//! In order to isolate the system-dependent aspects of file names, the
//! system-independent parts of TeX are expressed in terms
//! of three system-dependent
//! procedures called `begin_name`, `more_name`, and `end_name`. In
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
//! called `cur_name`,
//! `cur_area`, and `cur_ext`; the latter two are null (i.e.,
//! `""`), unless they were explicitly specified by the user.
//!
//! Actually the situation is slightly more complicated, because TeX needs
//! to know when the file name ends. The `more_name` routine is a function
//! (with side effects) that returns `true` on the calls `more_name``(c_1)`,
//! …, `more_name``(c_(n-1))`. The final call `more_name``(c_n)`
//! returns `false`; or, it returns `true` and the token following `c_n` is
//! something like ‘`\hbox`’ (i.e., not a character). In other words,
//! `more_name` is supposed to return `true` unless it is sure that the
//! file name has been completely scanned; and `end_name` is supposed to be able
//! to finish the assembly of `cur_name`, `cur_area`, and `cur_ext` regardless of
//! whether `more_name(c_n)` returned `true` or `false`.
//!
//! # §545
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
//! # §546
//!
//! Input files that can’t be found in the user’s area may appear in a standard
//! system area called `TEX_area`. Font metric files whose areas are not given
//! explicitly are assumed to appear in a standard system area called
//! `TEX_font_area`.  These system area names will, of course, vary from place
//! to place.
//!
//! # §552
//!
//! A messier routine is also needed, since format file names must be scanned
//! before TeX’s string mechanism has been initialized. We shall use the
//! global variable `TEX_format_default` to supply the text for default system areas
//! and extensions related to format files.
//!
//! # §559
//!
//! The global variable `name_in_progress` is used to prevent recursive
//! use of `scan_file_name`, since the `begin_name` and other procedures
//! communicate via global variables. Recursion would arise only by
//! devious tricks like ‘`\input\input f`’; such attempts at sabotage
//! must be thwarted. Furthermore, `name_in_progress` prevents `\input`
//! from being initiated when a font size specification is being scanned.
//!
//! Another global variable, `job_name`, contains the file name that was first
//! `\input` by the user. This name is extended by ‘`.log`’ and ‘`.dvi`’
//! and ‘`.fmt`’ in the names of TeX’s output files.
//!
//! # §560
//!
//! Initially `job_name=0`; it becomes nonzero as soon as the true name is known.
//! We have `job_name=0` if and only if the ‘`log`’ file has not been opened,
//! except of course for a short time just after `job_name` has become nonzero.
//!
//! # §564
//!
//! Here’s an example of how these conventions are used. Whenever it is time to
//! ship out a box of stuff, we shall use the macro `ensure_dvi_open`.
//!
//! # §567
//!
//! Sometimes `open_log_file` is called at awkward moments when TeX is
//! unable to print error messages or even to `show_context`.
//! The `prompt_file_name` routine can result in a `fatal_error`, but the `error`
//! routine will not be invoked because `log_opened` will be false.
//!
//! The normal idea of `batch_mode` is that nothing at all should be written
//! on the terminal. However, in the unusual case that
//! no log file could be opened, we make an exception and allow
//! an explanatory message to be seen.
//!
//! Incidentally, the program always refers to the log file as a ‘`transcript file`’, because some systems cannot use the extension ‘`.log`’ for
//! this file.
//!
//! # §570
//!
//! Here we have to remember to tell the `input_ln` routine not to
//! start with a `get`. If the file is empty, it is considered to
//! contain a single blank line.
use super::*;
/// Length of the `TEX_format_default` string.
///
/// §552
pub const FORMAT_DEFAULT_LENGTH: i32 = 9;
/// The extension, as a `WEB` constant.
///
/// §552
pub const FORMAT_EXTENSION: i32 = 931;
impl Tex {
    /// Is there a space in string `s`?
    ///
    /// Conversely, here is a routine that takes three strings and prints a file
    /// name that might have produced them. (The routine is system dependent, because
    /// some operating systems put the file area last instead of first.)
    ///
    /// §550
    pub fn has_space(&mut self, mut s: i32) -> bool {
        let mut ret: bool = false;
        let mut j: i32 = 0;
        ret = false;
        if s != 0 {
            for i0 in self
                .str_start[s as usize]..=self.str_start[(s + 1) as usize] - 1
            {
                j = i0;
                if self.str_pool[j as usize] as i32 == 32 {
                    ret = true;
                }
            }
        }
        ret
    }
    /// Print string `s` without its quotes.
    ///
    /// §550
    pub fn print_unquoted(&mut self, mut s: i32) {
        let mut j: i32 = 0;
        if s != 0 {
            for i0 in self
                .str_start[s as usize]..=self.str_start[(s + 1) as usize] - 1
            {
                j = i0;
                if self.str_pool[j as usize] as i32 != 34 {
                    self.print(self.str_pool[j as usize] as i32);
                }
            }
        }
    }
    /// §550
    pub fn print_file_name(&mut self, mut n: i32, mut a: i32, mut e: i32) {
        let mut must_quote: bool = false;
        must_quote = self.has_space(a) || self.has_space(n) || self.has_space(e);
        if must_quote {
            self.print_char(34);
        }
        self.print_unquoted(a);
        self.print_unquoted(n);
        self.print_unquoted(e);
        if must_quote {
            self.print_char(34);
        }
    }
    /// Here now is the first of the system-dependent routines for file name scanning.
    ///
    /// §547
    pub fn begin_name(&mut self) {
        self.area_delimiter = 0;
        self.ext_delimiter = 0;
        self.quoted_filename = false;
    }
    /// And here’s the second. The string pool might change as the file name is
    /// being scanned, since a new `\csname` might be entered; therefore we keep
    /// `area_delimiter` and `ext_delimiter` relative to the beginning of the current
    /// string, instead of assigning an absolute address like `pool_ptr` to them.
    ///
    /// §548
    pub fn more_name(&mut self, mut c: i32) -> bool {
        let mut ret: bool = false;
        if c == 32 && self.stop_at_space && !self.quoted_filename {
            ret = false;
        } else if c == 34 {
            self.quoted_filename = !self.quoted_filename;
            ret = true;
        } else {
            if self.pool_ptr + 1 > POOL_SIZE {
                self.overflow(259, POOL_SIZE - self.init_pool_ptr);
            }
            self.str_pool[self.pool_ptr as usize] = c as u8;
            self.pool_ptr += 1;
            if c == 47 {
                self.area_delimiter = self.cur_length();
                self.ext_delimiter = 0;
            } else if c == 46 {
                self.ext_delimiter = self.cur_length();
            }
            ret = true;
        };
        ret
    }
    /// Put quotes around `str_pool[s..t-1]` if there is a space in it.
    ///
    /// The third.
    ///
    /// §549
    pub fn quote_part(&mut self, mut s: i32, mut t: i32) {
        let mut j: i32 = 0;
        let mut must_quote: bool = false;
        must_quote = false;
        for i0 in s..=t - 1 {
            j = i0;
            if self.str_pool[j as usize] as i32 == 32 {
                must_quote = true;
            }
        }
        if must_quote {
            for i1 in (t..=self.pool_ptr - 1).rev() {
                j = i1;
                self.str_pool[(j + 2) as usize] = self.str_pool[j as usize] as i32
                    as u8;
            }
            self.str_pool[(t + 1) as usize] = 34;
            for i2 in (s..=t - 1).rev() {
                j = i2;
                self.str_pool[(j + 1) as usize] = self.str_pool[j as usize] as i32
                    as u8;
            }
            self.str_pool[s as usize] = 34;
            self.pool_ptr += 2;
            if s < self.str_start[self.str_ptr as usize] + self.area_delimiter {
                self.area_delimiter += 2;
            }
            if self.ext_delimiter != 0
                && s < self.str_start[self.str_ptr as usize] + self.ext_delimiter - 1
            {
                self.ext_delimiter += 2;
            }
        }
    }
    /// §549
    pub fn end_name(&mut self) {
        if self.str_ptr + 3 > MAX_STRINGS {
            self.overflow(260, MAX_STRINGS - self.init_str_ptr);
        }
        if self.pool_ptr + 6 > POOL_SIZE {
            self.overflow(259, POOL_SIZE - self.init_pool_ptr);
        }
        if self.area_delimiter != 0 {
            self.quote_part(
                self.str_start[self.str_ptr as usize],
                self.str_start[self.str_ptr as usize] + self.area_delimiter,
            );
        }
        if self.ext_delimiter == 0 {
            self.quote_part(
                self.str_start[self.str_ptr as usize] + self.area_delimiter,
                self.pool_ptr,
            );
        } else {
            self.quote_part(
                self.str_start[self.str_ptr as usize] + self.area_delimiter,
                self.str_start[self.str_ptr as usize] + self.ext_delimiter - 1,
            );
            self.quote_part(
                self.str_start[self.str_ptr as usize] + self.ext_delimiter - 1,
                self.pool_ptr,
            );
        };
        if self.area_delimiter == 0 {
            self.cur_area = 347;
        } else {
            self.cur_area = self.str_ptr;
            self.str_start[(self.str_ptr + 1) as usize] = self
                .str_start[self.str_ptr as usize] + self.area_delimiter;
            self.str_ptr += 1;
        };
        if self.ext_delimiter == 0 {
            self.cur_ext = 347;
            self.cur_name = self.make_string();
        } else {
            self.cur_name = self.str_ptr;
            self.str_start[(self.str_ptr + 1) as usize] = self
                .str_start[self.str_ptr as usize] + self.ext_delimiter
                - self.area_delimiter - 1;
            self.str_ptr += 1;
            self.cur_ext = self.make_string();
        };
    }
    /// Another system-dependent routine is needed to convert three internal
    /// TeX strings
    /// into the `name_of_file` value that is used to open files. The present code
    /// allows both lowercase and uppercase letters in the file name.
    ///
    /// §551
    pub fn pack_file_name(&mut self, mut n: i32, mut a: i32, mut e: i32) {
        let mut k: i32 = 0;
        let mut c: i32 = 0;
        let mut j: i32 = 0;
        k = 0;
        for i0 in self.str_start[a as usize]..=self.str_start[(a + 1) as usize] - 1 {
            j = i0;
            c = self.str_pool[j as usize] as i32;
            if c != 34 {
                k += 1;
                if k <= FILE_NAME_SIZE {
                    self.name_of_file[(k - 1) as usize] = self.xchr[c as usize];
                }
            }
        }
        for i1 in self.str_start[n as usize]..=self.str_start[(n + 1) as usize] - 1 {
            j = i1;
            c = self.str_pool[j as usize] as i32;
            if c != 34 {
                k += 1;
                if k <= FILE_NAME_SIZE {
                    self.name_of_file[(k - 1) as usize] = self.xchr[c as usize];
                }
            }
        }
        for i2 in self.str_start[e as usize]..=self.str_start[(e + 1) as usize] - 1 {
            j = i2;
            c = self.str_pool[j as usize] as i32;
            if c != 34 {
                k += 1;
                if k <= FILE_NAME_SIZE {
                    self.name_of_file[(k - 1) as usize] = self.xchr[c as usize];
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
    /// Here is the messy routine that was just mentioned. It sets `name_of_file`
    /// from the first `n` characters of `TEX_format_default`, followed by
    /// `buffer[a..b]`, followed by the last `format_ext_length` characters of
    /// `TEX_format_default`.
    ///
    /// We dare not give error messages here, since TeX calls this routine before
    /// the `error` routine is ready to roll. Instead, we simply drop excess characters,
    /// since the error will be detected in another way when a strange file name
    /// isn’t found.
    ///
    /// §555
    pub fn pack_buffered_name(&mut self, mut n: i32, mut a: i32, mut b: i32) {
        let mut k: i32 = 0;
        let mut c: i32 = 0;
        let mut j: i32 = 0;
        if n + b - a + 5 > FILE_NAME_SIZE {
            b = a + FILE_NAME_SIZE - n - 5;
        }
        k = 0;
        for i0 in 1..=n {
            j = i0;
            c = self.xord[self.tex_format_default[(j - 1) as usize] as usize] as i32;
            if c != 34 {
                k += 1;
                if k <= FILE_NAME_SIZE {
                    self.name_of_file[(k - 1) as usize] = self.xchr[c as usize];
                }
            }
        }
        for i1 in a..=b {
            j = i1;
            c = self.buffer[j as usize] as i32;
            if c != 34 {
                k += 1;
                if k <= FILE_NAME_SIZE {
                    self.name_of_file[(k - 1) as usize] = self.xchr[c as usize];
                }
            }
        }
        for i2 in 6..=FORMAT_DEFAULT_LENGTH {
            j = i2;
            c = self.xord[self.tex_format_default[(j - 1) as usize] as usize] as i32;
            if c != 34 {
                k += 1;
                if k <= FILE_NAME_SIZE {
                    self.name_of_file[(k - 1) as usize] = self.xchr[c as usize];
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
    /// which simply makes a TeX string from the value of `name_of_file`, should
    /// ideally be changed to deduce the full name of file `f`, which is the file
    /// most recently opened, if it is possible to do this in a Pascal program.
    ///
    /// This routine might be called after string memory has overflowed, hence
    /// we dare not use ‘`str_room`’.
    ///
    /// §557
    pub fn make_name_string(&mut self) -> i32 {
        let mut ret: i32 = 0;
        let mut k: i32 = 0;
        if self.pool_ptr + self.name_length > POOL_SIZE
            || self.str_ptr == MAX_STRINGS || self.cur_length() > 0
        {
            ret = 63;
        } else {
            for i0 in 1..=self.name_length {
                k = i0;
                self.str_pool[self.pool_ptr as usize] = self
                    .xord[self.name_of_file[(k - 1) as usize] as usize] as i32 as u8;
                self.pool_ptr += 1;
            }
            ret = self.make_string();
        };
        ret
    }
    /// §557
    pub fn a_make_name_string(&mut self, f: &mut TextFile) -> i32 {
        let mut ret: i32 = 0;
        ret = self.make_name_string();
        ret
    }
    /// §557
    pub fn b_make_name_string(&mut self, f: &mut PascalFile<u8>) -> i32 {
        let mut ret: i32 = 0;
        ret = self.make_name_string();
        ret
    }
    /// §557
    pub fn w_make_name_string(&mut self, f: &mut PascalFile<MemoryWord>) -> i32 {
        let mut ret: i32 = 0;
        ret = self.make_name_string();
        ret
    }
    /// Read the characters of a name in braces.
    ///
    /// Now let’s consider the “driver”
    /// routines by which TeX deals with file names
    /// in a system-independent manner.  First comes a procedure that looks for a
    /// file name in the input by calling `get_x_token` for the information.
    ///
    /// §558
    pub fn scan_braced_name(&mut self) {
        let mut old_setting: i32 = 0;
        let mut save_scanner_status: i32 = 0;
        let mut save_def_ref: i32 = 0;
        let mut save_cur_cs: i32 = 0;
        let mut p: i32 = 0;
        let mut s: i32 = 0;
        let mut i: i32 = 0;
        let mut b: bool = false;
        save_scanner_status = self.scanner_status;
        save_def_ref = self.def_ref;
        save_cur_cs = self.cur_cs;
        self.cur_cs = self.warning_index;
        p = self.scan_toks(false, true);
        old_setting = self.selector;
        self.selector = NEW_STRING;
        self.show_token_list(self.link(self.def_ref), 0, POOL_SIZE - self.pool_ptr);
        self.selector = old_setting;
        s = self.make_string();
        self.delete_token_ref(self.def_ref);
        self.def_ref = save_def_ref;
        self.cur_cs = save_cur_cs;
        self.scanner_status = save_scanner_status;
        self.stop_at_space = false;
        self.begin_name();
        for i0 in self.str_start[s as usize]..=self.str_start[(s + 1) as usize] - 1 {
            i = i0;
            b = self.more_name(self.str_pool[i as usize] as i32);
        }
        self.stop_at_space = true;
    }
    /// §558
    pub fn scan_file_name(&mut self) {
        let mut save_warning_index: i32 = 0;
        'l30: {
            self.name_in_progress = true;
            save_warning_index = self.warning_index;
            self.warning_index = self.cur_cs;
            loop {
                self.get_x_token();
                if self.cur_cmd != SPACER {
                    break;
                }
            };
            self.back_input();
            if self.cur_cmd == LEFT_BRACE {
                self.scan_braced_name();
            } else {
                self.begin_name();
                loop {
                    self.get_x_token();
                    if self.cur_cmd != SPACER {
                        break;
                    }
                };
                loop {
                    if self.cur_cmd > OTHER_CHAR || self.cur_chr > 255 {
                        self.back_input();
                        break 'l30;
                    }
                    if self.cur_chr == 32 && self.state() != TOKEN_LIST
                        && self.loc() > self.limit()
                    {
                        break 'l30;
                    }
                    if !self.more_name(self.cur_chr) {
                        break 'l30;
                    }
                    self.get_x_token();
                };
            };
        };
        self.end_name();
        self.name_in_progress = false;
        self.warning_index = save_warning_index;
    }
    /// `s = ".log"`, `".dvi"`, or `format_extension`.
    ///
    /// Here is a routine that manufactures the output file names, assuming that
    /// `job_name<>0`. It ignores and changes the current settings of `cur_area`
    /// and `cur_ext`.
    ///
    /// §561
    pub fn pack_job_name(&mut self, mut s: i32) {
        self.cur_area = 347;
        self.cur_ext = s;
        self.cur_name = self.job_name;
        self.pack_file_name(self.cur_name, self.cur_area, self.cur_ext);
    }
    /// If some trouble arises when TeX tries to open a file, the following
    /// routine calls upon the user to supply another file name. Parameter `s`
    /// is used in the error message to identify the type of file; parameter `e`
    /// is the default extension if none is given. Upon exit from the routine,
    /// variables `cur_name`, `cur_area`, `cur_ext`, and `name_of_file` are
    /// ready for another attempt at file opening.
    ///
    /// §562
    pub fn prompt_file_name(&mut self, mut s: i32, mut e: i32) {
        let mut k: i32 = 0;
        let mut saved_cur_name: i32 = 0;
        let mut saved_cur_ext: i32 = 0;
        let mut saved_cur_area: i32 = 0;
        if self.interaction == SCROLL_MODE {}
        if s == 932 {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(264);
            self.print(933);
        } else {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(264);
            self.print(934);
        };
        self.print_file_name(self.cur_name, self.cur_area, self.cur_ext);
        self.print(935);
        if e == 936 || e == 347 {
            self.show_context();
        }
        self.print_ln();
        self.print(937);
        if e != 347 {
            self.print(938);
            self.print(e);
            self.print(39);
        }
        self.print(41);
        self.print_ln();
        self.print_nl(939);
        self.print(s);
        if self.interaction < SCROLL_MODE {
            self.fatal_error(940);
        }
        saved_cur_name = self.cur_name;
        saved_cur_ext = self.cur_ext;
        saved_cur_area = self.cur_area;
        self.term_in.discard_input();
        self.print(642);
        self.term_input();
        self.begin_name();
        k = self.first;
        while self.buffer[k as usize] as i32 == 32 && k < self.last {
            k += 1;
        }
        'l30: loop {
            if k == self.last {
                break 'l30;
            }
            if !self.more_name(self.buffer[k as usize] as i32) {
                break 'l30;
            }
            k += 1;
        };
        self.end_name();
        if self.length(self.cur_name) == 0 && self.cur_ext == 347
            && self.cur_area == 347
        {
            self.cur_name = saved_cur_name;
            self.cur_ext = saved_cur_ext;
            self.cur_area = saved_cur_area;
        } else if self.cur_ext == 347 {
            self.cur_ext = e;
        }
        self.pack_file_name(self.cur_name, self.cur_area, self.cur_ext);
    }
    /// The `open_log_file` routine is used to open the transcript file and to help
    /// it catch up to what has previously been printed on the terminal.
    ///
    /// §566
    pub fn open_log_file(&mut self) {
        let mut old_setting: i32 = 0;
        let mut k: i32 = 0;
        let mut l: i32 = 0;
        let mut months: [u8; 36] = zero();
        old_setting = self.selector;
        if self.job_name == 0 {
            self.job_name = 943;
        }
        self.pack_job_name(944);
        while !{
            let mut t0 = take(&mut self.log_file);
            let r1 = self.a_open_out(&mut t0);
            self.log_file = t0;
            r1
        } {
            self.selector = TERM_ONLY;
            self.prompt_file_name(946, 944);
        }
        self.log_name = {
            let mut t2 = take(&mut self.log_file);
            let r3 = self.a_make_name_string(&mut t2);
            self.log_file = t2;
            r3
        };
        self.selector = LOG_ONLY;
        self.log_opened = true;
        self.log_file.write_text(b"This is pdfTeX, Version 3.141592653");
        self.log_file.write_text(b"-2.6");
        self.log_file.write_text(b"-1.40.29");
        self.slow_print(self.format_ident);
        self.print(947);
        self.print_int(self.sys_day);
        self.print_char(32);
        set_text(&mut months, b"JANFEBMARAPRMAYJUNJULAUGSEPOCTNOVDEC");
        for i4 in 3 * self.sys_month - 2..=3 * self.sys_month {
            k = i4;
            self.log_file.write_char(months[(k - 1) as usize]);
        }
        self.print_char(32);
        self.print_int(self.sys_year);
        self.print_char(32);
        self.print_two(self.sys_time / 60);
        self.print_char(58);
        self.print_two(self.sys_time % 60);
        if self.etex_ex() {
            self.log_file.write_ln();
            self.log_file.write_text(b"entering extended mode");
        }
        self.input_stack[self.input_ptr as usize] = self.cur_input;
        self.print_nl(945);
        l = self.input_stack[0].limit_field;
        if self.buffer[l as usize] as i32 == self.end_line_char() {
            l -= 1;
        }
        for i5 in 1..=l {
            k = i5;
            self.print(self.buffer[k as usize] as i32);
        }
        self.print_ln();
        self.selector = old_setting + 2;
    }
    /// TeX will `\input` something.
    ///
    /// Let’s turn now to the procedure that is used to initiate file reading
    /// when an ‘`\input`’ command is being processed.
    /// Beware: For historic reasons, this code foolishly conserves a tiny bit
    /// of string pool space; but that can confuse the interactive ‘`E`’ option.
    ///
    /// §569
    pub fn start_input(&mut self) {
        let mut k: i32 = 0;
        let mut b: bool = false;
        let mut l: i32 = 0;
        let mut local: bool = false;
        self.scan_file_name();
        self.pack_file_name(self.cur_name, self.cur_area, self.cur_ext);
        'l30: loop {
            self.begin_file_reading();
            if self.find_input() {
                if {
                    let mut t6 = take(
                        &mut self.input_file[(self.index() - 1) as usize],
                    );
                    let r7 = self.a_open_in(&mut t6);
                    self.input_file[(self.index() - 1) as usize] = t6;
                    r7
                } {
                    break 'l30;
                }
            }
            self.end_file_reading();
            self.prompt_file_name(932, 347);
        };
        let t2 = {
            let mut t0 = take(&mut self.input_file[(self.index() - 1) as usize]);
            let r1 = self.a_make_name_string(&mut t0);
            self.input_file[(self.index() - 1) as usize] = t0;
            r1
        };
        self.set_name(t2);
        local = self.name_is_local;
        self.stop_at_space = false;
        self.begin_name();
        for i3 in 1..=self.name_length {
            k = i3;
            b = self
                .more_name(
                    self.xord[self.name_of_file[(k - 1) as usize] as usize] as i32,
                );
        }
        self.stop_at_space = true;
        self.end_name();
        if self.job_name == 0 {
            self.job_name = self.cur_name;
            self.open_log_file();
        }
        if local {
            l = self.length(self.name()) + 2;
        } else {
            l = self.length(self.name());
        };
        if self.term_offset + l > MAX_PRINT_LINE - 2 {
            self.print_ln();
        } else if self.term_offset > 0 || self.file_offset > 0 {
            self.print_char(32);
        }
        self.print_char(40);
        self.open_parens += 1;
        if local {
            self.print(948);
        }
        self.slow_print(self.name());
        self.term_out.flush();
        self.set_state(NEW_LINE);
        self.line = 1;
        if {
            let mut t4 = take(&mut self.input_file[(self.index() - 1) as usize]);
            let r5 = self.input_ln(&mut t4, false);
            self.input_file[(self.index() - 1) as usize] = t4;
            r5
        } {}
        self.firm_up_the_line();
        if self.end_line_char() < 0 || self.end_line_char() > 255 {
            self.set_limit(self.limit() - 1);
        } else {
            self.buffer[self.limit() as usize] = self.end_line_char() as u8;
        };
        self.first = self.limit() + 1;
        self.set_loc(self.start());
    }
    /// Here is the only place we use `pack_buffered_name`. This part of the program
    /// becomes active when a “virgin” TeX is trying to get going, just after
    /// the preliminary initialization, or when the user is substituting another
    /// format file by typing ‘`&`’ after the initial ‘`**`’ prompt.  The buffer
    /// contains the first line of input in `buffer[loc..(last-1)]`, where
    /// `loc<last` and `buffer[loc]<>" "`.
    ///
    /// §556
    pub fn open_fmt_file(&mut self) -> bool {
        let mut ret: bool = false;
        let mut j: i32 = 0;
        'l40: {
            j = self.loc();
            if self.buffer[self.loc() as usize] as i32 == 38 {
                self.set_loc(self.loc() + 1);
                j = self.loc();
                self.buffer[self.last as usize] = 32;
                while self.buffer[j as usize] as i32 != 32 {
                    j += 1;
                }
                self.pack_buffered_name(0, self.loc(), j - 1);
                if self.find_format() {
                    if {
                        let mut t0 = take(&mut self.fmt_file);
                        let r1 = self.w_open_in(&mut t0);
                        self.fmt_file = t0;
                        r1
                    } {
                        break 'l40;
                    }
                }
                self.term_out.write_text(b"Sorry, I can't find that format;");
                self.term_out.write_text(b" will try PLAIN.");
                self.term_out.write_ln();
                self.term_out.flush();
            }
            self.pack_buffered_name(5, 1, 0);
            if self.find_format() {
                if {
                    let mut t2 = take(&mut self.fmt_file);
                    let r3 = self.w_open_in(&mut t2);
                    self.fmt_file = t2;
                    r3
                } {
                    break 'l40;
                }
            }
            self.term_out.write_text(b"I can't find the PLAIN format file!");
            self.term_out.write_ln();
            ret = false;
            return ret;
        };
        self.set_loc(j);
        ret = true;
        ret
    }
}
