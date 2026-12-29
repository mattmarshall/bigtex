//! Part 38: File names
//!
//! # §766
//!
//! It’s time now to fret about file names.  Besides the fact that different
//! operating systems treat files in different ways, we must cope with the
//! fact that completely different naming conventions are used by different
//! groups of people. The following programs show what is required for one
//! particular operating system; similar routines for other systems are not
//! difficult to devise.
//!
//! METAFONT assumes that a file name has three parts: the name proper; its
//! “extension”; and a “file area” where it is found in an external file
//! system.  The extension of an input file is assumed to be
//! ‘`.mf`’ unless otherwise specified; it is ‘`.log`’ on the
//! transcript file that records each run of METAFONT; it is ‘`.tfm`’ on the font
//! metric files that describe characters in the fonts METAFONT creates; it is
//! ‘`.gf`’ on the output files that specify generic font information; and it
//! is ‘`.base`’ on the base files written by `INIMF` to initialize METAFONT.
//! The file area can be arbitrary on input files, but files are usually
//! output to the user’s current area.  If an input file cannot be
//! found on the specified area, METAFONT will look for it on a special system
//! area; this special area is intended for commonly used input files.
//!
//! Simple uses of METAFONT refer only to file names that have no explicit
//! extension or area. For example, a person usually says ‘`input` `cmr10`’
//! instead of ‘`input` `cmr10.new`’. Simple file
//! names are best, because they make the METAFONT source files portable;
//! whenever a file name consists entirely of letters and digits, it should be
//! treated in the same way by all implementations of METAFONT. However, users
//! need the ability to refer to other files in their environment, especially
//! when responding to error messages concerning unopenable files; therefore
//! we want to let them use the syntax that appears in their favorite
//! operating system.
//!
//! # §767
//!
//! METAFONT uses the same conventions that have proved to be satisfactory for
//! TeX. In order to isolate the system-dependent aspects of file names, the
//! system-independent parts of METAFONT are expressed in terms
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
//! Actually the situation is slightly more complicated, because METAFONT needs
//! to know when the file name ends. The `more_name` routine is a function
//! (with side effects) that returns `true` on the calls `more_name``(c_1)`,
//! …, `more_name``(c_(n-1))`. The final call `more_name``(c_n)`
//! returns `false`; or, it returns `true` and `c_n` is the last character
//! on the current input line. In other words,
//! `more_name` is supposed to return `true` unless it is sure that the
//! file name has been completely scanned; and `end_name` is supposed to be able
//! to finish the assembly of `cur_name`, `cur_area`, and `cur_ext` regardless of
//! whether `more_name(c_n)` returned `true` or `false`.
//!
//! # §768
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
//! # §769
//!
//! Input files that can’t be found in the user’s area may appear in a standard
//! system area called `MF_area`.
//! This system area name will, of course, vary from place to place.
//!
//! # §775
//!
//! A messier routine is also needed, since base file names must be scanned
//! before METAFONT’s string mechanism has been initialized. We shall use the
//! global variable `MF_base_default` to supply the text for default system areas
//! and extensions related to base files.
//!
//! # §782
//!
//! The global variable `job_name` contains the file name that was first
//! `input` by the user. This name is extended by ‘`.log`’ and ‘`.gf`’ and
//! ‘`.base`’ and ‘`.tfm`’ in the names of METAFONT’s output files.
//!
//! # §783
//!
//! Initially `job_name=0`; it becomes nonzero as soon as the true name is known.
//! We have `job_name=0` if and only if the ‘`log`’ file has not been opened,
//! except of course for a short time just after `job_name` has become nonzero.
//!
//! # §785
//!
//! Actually the main output file extension is usually something like
//! `".300gf"` instead of just `".gf"`; the additional number indicates the
//! resolution in pixels per inch, based on the setting of `hppp` when
//! the file is opened.
//!
//! # §789
//!
//! Sometimes `open_log_file` is called at awkward moments when METAFONT is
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
//! # §791
//!
//! Here’s an example of how these file-name-parsing routines work in practice.
//! We shall use the macro `set_output_file_name` when it is time to
//! crank up the output file.
//!
//! # §794
//!
//! Here we have to remember to tell the `input_ln` routine not to
//! start with a `get`. If the file is empty, it is considered to
//! contain a single blank line.
use super::*;
/// Length of its area part.
///
/// §775
pub const BASE_AREA_LENGTH: i32 = 8;
/// Length of the `MF_base_default` string.
///
/// §775
pub const BASE_DEFAULT_LENGTH: i32 = 18;
/// The extension, as a `WEB` constant.
///
/// §775
pub const BASE_EXTENSION: i32 = 742;
impl Mf {
    /// Conversely, here is a routine that takes three strings and prints a file
    /// name that might have produced them. (The routine is system dependent, because
    /// some operating systems put the file area last instead of first.)
    ///
    /// §773
    pub fn print_file_name(&mut self, mut n: i32, mut a: i32, mut e: i32) {
        self.slow_print(a);
        self.slow_print(n);
        self.slow_print(e);
    }
    /// Here now is the first of the system-dependent routines for file name scanning.
    ///
    /// §770
    pub fn begin_name(&mut self) {
        self.area_delimiter = 0;
        self.ext_delimiter = 0;
    }
    /// And here’s the second.
    ///
    /// §771
    pub fn more_name(&mut self, mut c: i32) -> bool {
        let mut ret: bool = false;
        if c == 32 {
            ret = false;
        } else {
            if c == 62 || c == 58 {
                self.area_delimiter = self.pool_ptr;
                self.ext_delimiter = 0;
            } else if c == 46 && self.ext_delimiter == 0 {
                self.ext_delimiter = self.pool_ptr;
            }
            if self.pool_ptr + 1 > self.max_pool_ptr {
                if self.pool_ptr + 1 > POOL_SIZE {
                    self.overflow(257, POOL_SIZE - self.init_pool_ptr);
                }
                self.max_pool_ptr = self.pool_ptr + 1;
            }
            self.str_pool[self.pool_ptr as usize] = c as u8;
            self.pool_ptr += 1;
            ret = true;
        };
        ret
    }
    /// The third.
    ///
    /// §772
    pub fn end_name(&mut self) {
        if self.str_ptr + 3 > self.max_str_ptr {
            if self.str_ptr + 3 > MAX_STRINGS {
                self.overflow(258, MAX_STRINGS - self.init_str_ptr);
            }
            self.max_str_ptr = self.str_ptr + 3;
        }
        if self.area_delimiter == 0 {
            self.cur_area = 285;
        } else {
            self.cur_area = self.str_ptr;
            self.str_ptr += 1;
            self.str_start[self.str_ptr as usize] = (self.area_delimiter + 1) as u16;
        };
        if self.ext_delimiter == 0 {
            self.cur_ext = 285;
            self.cur_name = self.make_string();
        } else {
            self.cur_name = self.str_ptr;
            self.str_ptr += 1;
            self.str_start[self.str_ptr as usize] = self.ext_delimiter as u16;
            self.cur_ext = self.make_string();
        };
    }
    /// Another system-dependent routine is needed to convert three internal
    /// METAFONT strings
    /// to the `name_of_file` value that is used to open files. The present code
    /// allows both lowercase and uppercase letters in the file name.
    ///
    /// §774
    pub fn pack_file_name(&mut self, mut n: i32, mut a: i32, mut e: i32) {
        let mut k: i32 = 0;
        let mut c: i32 = 0;
        let mut j: i32 = 0;
        k = 0;
        for i0 in self.str_start[a as usize]
            as i32..=self.str_start[(a + 1) as usize] as i32 - 1
        {
            j = i0;
            c = self.str_pool[j as usize] as i32;
            k += 1;
            if k <= FILE_NAME_SIZE {
                self.name_of_file[(k - 1) as usize] = self.xchr[c as usize];
            }
        }
        for i1 in self.str_start[n as usize]
            as i32..=self.str_start[(n + 1) as usize] as i32 - 1
        {
            j = i1;
            c = self.str_pool[j as usize] as i32;
            k += 1;
            if k <= FILE_NAME_SIZE {
                self.name_of_file[(k - 1) as usize] = self.xchr[c as usize];
            }
        }
        for i2 in self.str_start[e as usize]
            as i32..=self.str_start[(e + 1) as usize] as i32 - 1
        {
            j = i2;
            c = self.str_pool[j as usize] as i32;
            k += 1;
            if k <= FILE_NAME_SIZE {
                self.name_of_file[(k - 1) as usize] = self.xchr[c as usize];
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
    /// from the first `n` characters of `MF_base_default`, followed by
    /// `buffer[a..b]`, followed by the last `base_ext_length` characters of
    /// `MF_base_default`.
    ///
    /// We dare not give error messages here, since METAFONT calls this routine before
    /// the `error` routine is ready to roll. Instead, we simply drop excess characters,
    /// since the error will be detected in another way when a strange file name
    /// isn’t found.
    ///
    /// §778
    pub fn pack_buffered_name(&mut self, mut n: i32, mut a: i32, mut b: i32) {
        let mut k: i32 = 0;
        let mut c: i32 = 0;
        let mut j: i32 = 0;
        if n + b - a + 6 > FILE_NAME_SIZE {
            b = a + FILE_NAME_SIZE - n - 6;
        }
        k = 0;
        for i0 in 1..=n {
            j = i0;
            c = self.xord[self.mf_base_default[(j - 1) as usize] as usize] as i32;
            k += 1;
            if k <= FILE_NAME_SIZE {
                self.name_of_file[(k - 1) as usize] = self.xchr[c as usize];
            }
        }
        for i1 in a..=b {
            j = i1;
            c = self.buffer[j as usize] as i32;
            k += 1;
            if k <= FILE_NAME_SIZE {
                self.name_of_file[(k - 1) as usize] = self.xchr[c as usize];
            }
        }
        for i2 in 14..=BASE_DEFAULT_LENGTH {
            j = i2;
            c = self.xord[self.mf_base_default[(j - 1) as usize] as usize] as i32;
            k += 1;
            if k <= FILE_NAME_SIZE {
                self.name_of_file[(k - 1) as usize] = self.xchr[c as usize];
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
    /// which simply makes a METAFONT string from the value of `name_of_file`, should
    /// ideally be changed to deduce the full name of file `f`, which is the file
    /// most recently opened, if it is possible to do this in a Pascal program.
    ///
    /// This routine might be called after string memory has overflowed, hence
    /// we dare not use ‘`str_room`’.
    ///
    /// §780
    pub fn make_name_string(&mut self) -> i32 {
        let mut ret: i32 = 0;
        let mut k: i32 = 0;
        if self.pool_ptr + self.name_length > POOL_SIZE
            || self.str_ptr == MAX_STRINGS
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
    /// §780
    pub fn a_make_name_string(&mut self, f: &mut TextFile) -> i32 {
        let mut ret: i32 = 0;
        ret = self.make_name_string();
        ret
    }
    /// §780
    pub fn b_make_name_string(&mut self, f: &mut PascalFile<u8>) -> i32 {
        let mut ret: i32 = 0;
        ret = self.make_name_string();
        ret
    }
    /// §780
    pub fn w_make_name_string(&mut self, f: &mut PascalFile<MemoryWord>) -> i32 {
        let mut ret: i32 = 0;
        ret = self.make_name_string();
        ret
    }
    /// Now let’s consider the “driver”
    /// routines by which METAFONT deals with file names
    /// in a system-independent manner.  First comes a procedure that looks for a
    /// file name in the input by taking the information from the input buffer.
    /// (We can’t use `get_next`, because the conversion to tokens would
    /// destroy necessary information.)
    ///
    /// This procedure doesn’t allow semicolons or percent signs to be part of
    /// file names, because of other conventions of METAFONT. The manual doesn’t
    /// use semicolons or percents immediately after file names, but some users
    /// no doubt will find it natural to do so; therefore system-dependent
    /// changes to allow such characters in file names should probably
    /// be made with reluctance, and only when an entire file name that
    /// includes special characters is “quoted” somehow.
    ///
    /// §781
    pub fn scan_file_name(&mut self) {
        self.begin_name();
        while self.buffer[self.loc() as usize] as i32 == 32 {
            self.set_loc(self.loc() + 1);
        }
        'l30: loop {
            if self.buffer[self.loc() as usize] as i32 == 59
                || self.buffer[self.loc() as usize] as i32 == 37
            {
                break 'l30;
            }
            if !self.more_name(self.buffer[self.loc() as usize] as i32) {
                break 'l30;
            }
            self.set_loc(self.loc() + 1);
        };
        self.end_name();
    }
    /// `s = ".log"`, `".gf"`, `".tfm"`, or `base_extension`.
    ///
    /// Here is a routine that manufactures the output file names, assuming that
    /// `job_name<>0`. It ignores and changes the current settings of `cur_area`
    /// and `cur_ext`.
    ///
    /// §784
    pub fn pack_job_name(&mut self, mut s: i32) {
        self.cur_area = 285;
        self.cur_ext = s;
        self.cur_name = self.job_name;
        self.pack_file_name(self.cur_name, self.cur_area, self.cur_ext);
    }
    /// If some trouble arises when METAFONT tries to open a file, the following
    /// routine calls upon the user to supply another file name. Parameter `s`
    /// is used in the error message to identify the type of file; parameter `e`
    /// is the default extension if none is given. Upon exit from the routine,
    /// variables `cur_name`, `cur_area`, `cur_ext`, and `name_of_file` are
    /// ready for another attempt at file opening.
    ///
    /// §786
    pub fn prompt_file_name(&mut self, mut s: i32, mut e: i32) {
        let mut k: i32 = 0;
        if self.interaction == SCROLL_MODE {}
        if s == 743 {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(261);
            self.print(744);
        } else {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(261);
            self.print(745);
        };
        self.print_file_name(self.cur_name, self.cur_area, self.cur_ext);
        self.print(746);
        if e == 747 {
            self.show_context();
        }
        self.print_nl(748);
        self.print(s);
        if self.interaction < SCROLL_MODE {
            self.fatal_error(749);
        }
        self.term_in.discard_input();
        self.print(750);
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
        if self.cur_ext == 285 {
            self.cur_ext = e;
        }
        self.pack_file_name(self.cur_name, self.cur_area, self.cur_ext);
    }
    /// The `open_log_file` routine is used to open the transcript file and to help
    /// it catch up to what has previously been printed on the terminal.
    ///
    /// §788
    pub fn open_log_file(&mut self) {
        let mut old_setting: i32 = 0;
        let mut k: i32 = 0;
        let mut l: i32 = 0;
        let mut m: i32 = 0;
        let mut months: [u8; 36] = zero();
        old_setting = self.selector;
        if self.job_name == 0 {
            self.job_name = 751;
        }
        self.pack_job_name(752);
        while !{
            let mut t0 = take(&mut self.log_file);
            let r1 = self.a_open_out(&mut t0);
            self.log_file = t0;
            r1
        } {
            self.selector = TERM_ONLY;
            self.prompt_file_name(754, 752);
        }
        self.log_name = {
            let mut t2 = take(&mut self.log_file);
            let r3 = self.a_make_name_string(&mut t2);
            self.log_file = t2;
            r3
        };
        self.selector = LOG_ONLY;
        self.log_opened = true;
        self.log_file.write_text(b"This is METAFONT, Version 2.71828182");
        self.slow_print(self.base_ident);
        self.print(755);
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
        self.print_dd(self.sys_time / 60);
        self.print_char(58);
        self.print_dd(self.sys_time % 60);
        self.input_stack[self.input_ptr as usize] = self.cur_input;
        self.print_nl(753);
        l = self.input_stack[0].limit_field - 1;
        for i5 in 1..=l {
            k = i5;
            self.print(self.buffer[k as usize] as i32);
        }
        self.print_ln();
        self.selector = old_setting + 2;
    }
    /// METAFONT will `input` something.
    ///
    /// Let’s turn now to the procedure that is used to initiate file reading
    /// when an ‘`input`’ command is being processed.
    /// Beware: For historic reasons, this code foolishly conserves a tiny bit
    /// of string pool space; but that can confuse the interactive ‘`E`’ option.
    ///
    /// §793
    pub fn start_input(&mut self) {
        while self.token_state() && self.loc() == MEM_MIN {
            self.end_token_list();
        }
        if self.token_state() {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(261);
            self.print(757);
            self.help_ptr = 3;
            self.help_line[2] = 758;
            self.help_line[1] = 759;
            self.help_line[0] = 760;
            self.error();
        }
        if self.file_state() {
            self.scan_file_name();
        } else {
            self.cur_name = 285;
            self.cur_ext = 285;
            self.cur_area = 285;
        };
        if self.cur_ext == 285 {
            self.cur_ext = 747;
        }
        self.pack_file_name(self.cur_name, self.cur_area, self.cur_ext);
        'l30: loop {
            self.begin_file_reading();
            if {
                let mut t5 = take(&mut self.input_file[(self.index() - 1) as usize]);
                let r6 = self.a_open_in(&mut t5);
                self.input_file[(self.index() - 1) as usize] = t5;
                r6
            } {
                break 'l30;
            }
            if self.cur_area == 285 {
                self.pack_file_name(self.cur_name, 741, self.cur_ext);
                if {
                    let mut t7 = take(
                        &mut self.input_file[(self.index() - 1) as usize],
                    );
                    let r8 = self.a_open_in(&mut t7);
                    self.input_file[(self.index() - 1) as usize] = t7;
                    r8
                } {
                    break 'l30;
                }
            }
            self.end_file_reading();
            self.prompt_file_name(743, 747);
        };
        let t2 = {
            let mut t0 = take(&mut self.input_file[(self.index() - 1) as usize]);
            let r1 = self.a_make_name_string(&mut t0);
            self.input_file[(self.index() - 1) as usize] = t0;
            r1
        };
        self.set_name(t2);
        self.str_ref[self.cur_name as usize] = MAX_STR_REF as u8;
        if self.job_name == 0 {
            self.job_name = self.cur_name;
            self.open_log_file();
        }
        if self.term_offset + self.length(self.name()) > MAX_PRINT_LINE - 2 {
            self.print_ln();
        } else if self.term_offset > 0 || self.file_offset > 0 {
            self.print_char(32);
        }
        self.print_char(40);
        self.open_parens += 1;
        self.slow_print(self.name());
        self.term_out.flush();
        if self.name() == self.str_ptr - 1 {
            self.flush_string(self.name());
            self.set_name(self.cur_name);
        }
        self.line = 1;
        if {
            let mut t3 = take(&mut self.input_file[(self.index() - 1) as usize]);
            let r4 = self.input_ln(&mut t3, false);
            self.input_file[(self.index() - 1) as usize] = t3;
            r4
        } {}
        self.firm_up_the_line();
        self.buffer[self.limit() as usize] = 37;
        self.first = self.limit() + 1;
        self.set_loc(self.start());
    }
    /// Here is the only place we use `pack_buffered_name`. This part of the program
    /// becomes active when a “virgin” METAFONT is trying to get going, just after
    /// the preliminary initialization, or when the user is substituting another
    /// base file by typing ‘`&`’ after the initial ‘`**`’ prompt.  The buffer
    /// contains the first line of input in `buffer[loc..(last-1)]`, where
    /// `loc<last` and `buffer[loc]<>" "`.
    ///
    /// §779
    pub fn open_base_file(&mut self) -> bool {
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
                if {
                    let mut t0 = take(&mut self.base_file);
                    let r1 = self.w_open_in(&mut t0);
                    self.base_file = t0;
                    r1
                } {
                    break 'l40;
                }
                self.pack_buffered_name(BASE_AREA_LENGTH, self.loc(), j - 1);
                if {
                    let mut t2 = take(&mut self.base_file);
                    let r3 = self.w_open_in(&mut t2);
                    self.base_file = t2;
                    r3
                } {
                    break 'l40;
                }
                self.term_out.write_text(b"Sorry, I can't find that base;");
                self.term_out.write_text(b" will try PLAIN.");
                self.term_out.write_ln();
                self.term_out.flush();
            }
            self.pack_buffered_name(13, 1, 0);
            if !{
                let mut t4 = take(&mut self.base_file);
                let r5 = self.w_open_in(&mut t4);
                self.base_file = t4;
                r5
            } {
                self.term_out.write_text(b"I can't find the PLAIN base file!");
                self.term_out.write_ln();
                ret = false;
                return ret;
            }
        };
        self.set_loc(j);
        ret = true;
        ret
    }
}
