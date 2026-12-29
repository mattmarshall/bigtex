//! Part 53: Extensions
//!
//! # §1527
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
//! following paragraphs, but there are small parts of the `print_ln` and
//! `print_char` procedures that were introduced specifically to `\write`
//! characters. Furthermore one of the token lists recognized by the scanner
//! is a `write_text`; and there are a few other miscellaneous places where we
//! have already provided for some aspect of `\write`.  The goal of a TeX extender should be to minimize alterations to the standard parts of the
//! program, and to avoid them completely if possible. He or she should also
//! be quite sure that there’s no easy way to accomplish the desired goals
//! with the standard features that TeX already has. “Think thrice before
//! extending,” because that may save a lot of work, and it will also keep
//! incompatible extensions of TeX from proliferating.
//!
//! # §1528
//!
//! First let’s consider the format of whatsit nodes that are used to represent
//! the data associated with `\write` and its relatives. Recall that a whatsit
//! has `type=whatsit_node`, and the `subtype` is supposed to distinguish
//! different kinds of whatsits. Each node occupies two or more words; the
//! exact number is immaterial, as long as it is readily determined from the
//! `subtype` or other data.
//!
//! We shall introduce five `subtype` values here, corresponding to the
//! control sequences `\openout`, `\write`, `\closeout`, `\special`, and
//! `\setlanguage`. The second word of I/O whatsits has a `write_stream` field
//! that identifies the write-stream number (0 to 15, or 16 for out-of-range and
//! positive, or 17 for out-of-range and negative).
//! In the case of `\write` and `\special`, there is also a field that
//! points to the reference count of a token list that should be sent. In the
//! case of `\openout`, we need three words and three auxiliary subfields
//! to hold the string numbers for name, area, and extension.
//!
//! # §1529
//!
//! The sixteen possible `\write` streams are represented by the `write_file`
//! array. The `j`th file is open if and only if `write_open[j]=true`. The last
//! two streams are special; `write_open[16]` represents a stream number
//! greater than 15, while `write_open[17]` represents a negative stream number,
//! and both of these variables are always `false`.
//!
//! # §1531
//!
//! Extensions might introduce new command codes; but it’s best to use
//! `extension` with a modifier, whenever possible, so that `main_control`
//! stays the same.
//!
//! # §1532
//!
//! The variable `write_loc` just introduced is used to provide an
//! appropriate error message in case of “runaway” write texts.
//!
//! # §1534
//!
//! When an `extension` command occurs in `main_control`, in any mode,
//! the `do_extension` routine is called.
//!
//! # §1539
//!
//! When ‘`\write 12{...}`’ appears, we scan the token list ‘`{...}`’
//! without expanding its macros; the macros will be expanded later when this
//! token list is rescanned.
//!
//! # §1541
//!
//! When ‘`\special{...}`’ appears, we expand the macros in the token
//! list as in `\xdef` and `\mark`.  When marked with `shipout`, we keep
//! tokens unexpanded for now.
//!
//! Unfortunately, the `write_stream(tail):=null` done here is not a valid
//! assignment in Web2C, because `null` (a.k.a. `min_halfword`) is a large
//! negative number (`-268435455 = -0xFFFFFFF`, set in `tex.ch`); too
//! large to fit in the **short** structure element that’s being assigned.
//! The warning from gcc 8.5.0 was:
//!
//! ~~~text
//! \.{pdftex0.c: In function 'doextension':}
//! \.{pdftex0.c:37849:40: warning: overflow in conversion from 'long int' to 'short int'}
//! \.{changes value from '-268435455' to '1' [-Woverflow]}\hfil\break
//! \.{  mem [curlist .tailfield + 1 ].hh.b0 = -268435455L ;}
//! ~~~
//!
//! The correct thing to do is not immediately evident. However, for Web2C,
//! it does not matter, because these lines are changed for encTeX, in
//! `enctex2.ch`, and now zero is assigned, instead of `null`.
//!
//! # §1543
//!
//! The following macros are needed for further manipulation with whatsit nodes
//! for pdfTeX extensions (copying, destroying, etc.).
//!
//! # §1550
//!
//! The `\pdfobj` primitive is used to create a “raw” object in the PDF
//! output file. The object contents will be hold in memory and will be written
//! out only when the object is referenced by `\pdfrefobj`. When `\pdfobj`
//! is used with `\immediate`, the object contents will be written out
//! immediately. Objects referenced in the current page are appended into
//! `pdf_obj_list`.
//!
//! # §1554
//!
//! `\pdfxform` and `\pdfrefxform` are similar to `\pdfobj` and
//! `\pdfrefobj`.
//!
//! # §1557
//!
//! `\pdfximage` and `\pdfrefximage` are similar to `\pdfxform` and
//! `\pdfrefxform`. As we have to scan `<rule spec>` quite often, it is better
//! have a `rule_node` that holds the most recently scanned `<rule spec>`.
//!
//! # §1566
//!
//! `\pdflastlink` needs an extra global variable.
//!
//! # §1572
//!
//! Notice that `scan_keyword` doesn’t care if two words have same prefix; so
//! we should be careful when scan keywords with same prefix. The main rule: if
//! there are two or more keywords with the same prefix, then always test in
//! order from the longest one to the shortest one.
//!
//! # §1592
//!
//! Negative random seed values are silently converted to positive ones.
//!
//! # §1623
//!
//! To write a token list, we must run it through TeX’s scanner, expanding
//! macros and `\the` and `\number`, etc. This might cause runaways,
//! if a delimited macro parameter isn’t matched, and runaways would be
//! extremely confusing since we are calling on TeX’s scanner in the middle
//! of a `\shipout` command. Therefore we will put a dummy control sequence as
//! a “stopper,” right after the token list. This control sequence is
//! artificially defined to be `\outer`.
//!
//! # §1625
//!
//! The final line of this routine is slightly subtle; at least, the author
//! didn’t think about it until getting burnt! There is a used-up token list
//! on the stack, namely the one that contained `end_write_token`. (We
//! insert this artificial ‘`\endwrite`’ to prevent runaways, as explained
//! above.) If it were not removed, and if there were numerous writes on a
//! single page, the stack would overflow.
//!
//! # §1629
//!
//! We don’t implement `\write` inside of leaders. (The reason is that
//! the number of times a leader box appears might be different in different
//! implementations, due to machine-dependent rounding in the glue calculations.)
//!
//! # §1630
//!
//! The presence of ‘`\immediate`’ causes the `do_extension` procedure
//! to descend to one level of recursion. Nothing happens unless `\immediate`
//! is followed by ‘`\openout`’, ‘`\write`’, or ‘`\closeout`’.
//!
//! # §1634
//!
//! Shipping out PDF marks.
//!
//! # §1638
//!
//! To implement nested link annotations, we need a stack to hold copy of
//! `pdf_start_link_node`’s that are being written out, together with their box
//! nesting level.
use super::*;
/// Maximum depth of link nesting.
///
/// §1638
pub const PDF_MAX_LINK_LEVEL: i32 = 10;
/// `subtype` in whatsits that represent streams to `\closeout`.
///
/// §1528
pub const CLOSE_NODE: i32 = 2;
/// Command modifier for `\immediate`.
///
/// §1531
pub const IMMEDIATE_CODE: i32 = 5;
/// `subtype` in whatsits that change the current language.
///
/// §1528
pub const LANGUAGE_NODE: i32 = 5;
/// `subtype` in whatsits that represent files to `\openout`.
///
/// §1528
pub const OPEN_NODE: i32 = 0;
/// Number of words in an open/whatsit node.
///
/// §1528
pub const OPEN_NODE_SIZE: i32 = 3;
/// §1531
pub const PDFTEX_FIRST_EXTENSION_CODE: i32 = 7;
/// Command modifier for `\setlanguage`.
///
/// §1531
pub const SET_LANGUAGE_CODE: i32 = 6;
/// `subtype` in whatsits that represent `\special` things.
///
/// §1528
pub const SPECIAL_NODE: i32 = 3;
/// `subtype` in whatsits that represent things to `\write`.
///
/// §1528
pub const WRITE_NODE: i32 = 1;
/// Number of words in a write/whatsit node.
///
/// §1528
pub const WRITE_NODE_SIZE: i32 = 2;
impl Tex {
    /// Language number, in the range `0..255`.
    ///
    /// §1528
    pub fn what_lang(&self, p: i32) -> i32 {
        self.link(p + 1)
    }
    /// Language number, in the range `0..255`.
    ///
    /// §1528
    pub fn set_what_lang(&mut self, p: i32, v: i32) {
        self.set_link(p + 1, v);
    }
    /// Minimum left fragment, in the range `1..63`.
    ///
    /// §1528
    pub fn what_lhm(&self, p: i32) -> i32 {
        self.type_(p + 1)
    }
    /// Minimum left fragment, in the range `1..63`.
    ///
    /// §1528
    pub fn set_what_lhm(&mut self, p: i32, v: i32) {
        self.set_type(p + 1, v);
    }
    /// Minimum right fragment, in the range `1..63`.
    ///
    /// §1528
    pub fn what_rhm(&self, p: i32) -> i32 {
        self.subtype(p + 1)
    }
    /// Minimum right fragment, in the range `1..63`.
    ///
    /// §1528
    pub fn set_what_rhm(&mut self, p: i32, v: i32) {
        self.set_subtype(p + 1, v);
    }
    /// Reference count of token list to write.
    ///
    /// §1528
    pub fn write_tokens(&self, p: i32) -> i32 {
        self.link(p + 1)
    }
    /// Reference count of token list to write.
    ///
    /// §1528
    pub fn set_write_tokens(&mut self, p: i32, v: i32) {
        self.set_link(p + 1, v);
    }
    /// Stream number (0 to 17).
    ///
    /// §1528
    pub fn write_stream(&self, p: i32) -> i32 {
        self.info(p + 1)
    }
    /// Stream number (0 to 17).
    ///
    /// §1528
    pub fn set_write_stream(&mut self, p: i32, v: i32) {
        self.set_info(p + 1, v);
    }
    /// String number of file name to open.
    ///
    /// §1528
    pub fn open_name(&self, p: i32) -> i32 {
        self.link(p + 1)
    }
    /// String number of file name to open.
    ///
    /// §1528
    pub fn set_open_name(&mut self, p: i32, v: i32) {
        self.set_link(p + 1, v);
    }
    /// String number of file area for `open_name`.
    ///
    /// §1528
    pub fn open_area(&self, p: i32) -> i32 {
        self.info(p + 2)
    }
    /// String number of file area for `open_name`.
    ///
    /// §1528
    pub fn set_open_area(&mut self, p: i32, v: i32) {
        self.set_info(p + 2, v);
    }
    /// String number of file extension for `open_name`.
    ///
    /// §1528
    pub fn open_ext(&self, p: i32) -> i32 {
        self.link(p + 2)
    }
    /// String number of file extension for `open_name`.
    ///
    /// §1528
    pub fn set_open_ext(&mut self, p: i32, v: i32) {
        self.set_link(p + 2, v);
    }
    /// Each new type of node that appears in our data structure must be capable
    /// of being displayed, copied, destroyed, and so on. The routines that we
    /// need for write-oriented whatsits are somewhat like those for mark nodes;
    /// other extensions might, of course, involve more subtlety here.
    ///
    /// §1609
    pub fn print_write_whatsit(&mut self, mut s: i32, mut p: i32) {
        self.print_esc(s);
        if self.write_stream(p) < 16 {
            self.print_int(self.write_stream(p));
        } else if self.write_stream(p) == 16 {
            self.print_char(42);
        } else {
            self.print_char(45);
        };
    }
    /// Finds the node preceding the rightmost node `e`; `s` is some node before `e`.
    ///
    /// We need to check whether the referenced object exists.
    ///
    /// §1552
    pub fn prev_rightmost(&mut self, mut s: i32, mut e: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut p: i32 = 0;
        ret = 0;
        p = s;
        if p == 0 {
            return ret;
        }
        while self.link(p) != e {
            p = self.link(p);
            if p == 0 {
                return ret;
            }
        }
        ret = p;
        ret
    }
    /// §1552
    pub fn pdf_check_obj(&mut self, mut t: i32, mut n: i32) {
        let mut k: i32 = 0;
        k = self.head_tab[(t - 1) as usize];
        while k != 0 && k != n {
            k = self.obj_link(k);
        }
        if k == 0 {
            self.pdf_error(1753, 1778);
        }
    }
    /// The following function finds object with identifier `i` and type `t`.
    /// `i < 0` indicates that `-i` should be treated as a string number. If no
    /// such object exists then it will be created. This function is used mainly to
    /// find destination for link annotations and outlines; however it is also used
    /// in `pdf_ship_out` (to check whether a Page object already exists) so we need
    /// to declare it together with subroutines needed in `pdf_hlist_out` and
    /// `pdf_vlist_out`.
    ///
    /// §1562
    pub fn find_obj(&mut self, mut t: i32, mut i: i32, mut byname: bool) -> i32 {
        let mut ret: i32 = 0;
        ret = self.avl_find_obj(t, i, byname);
        ret
    }
    /// Flush a string if possible.
    ///
    /// §1562
    pub fn flush_str(&mut self, mut s: i32) {
        if self.flushable(s) {
            self.str_ptr -= 1;
            self.pool_ptr = self.str_start[self.str_ptr as usize];
        }
    }
    /// §1562
    pub fn get_obj(&mut self, mut t: i32, mut i: i32, mut byname: bool) -> i32 {
        let mut ret: i32 = 0;
        let mut r: i32 = 0;
        let mut s: i32 = 0;
        if (byname) as i32 > 0 {
            s = self.tokens_to_string(i);
            r = self.find_obj(t, s, true);
        } else {
            s = 0;
            r = self.find_obj(t, i, false);
        };
        if r == 0 {
            if (byname) as i32 > 0 {
                self.pdf_create_obj(t, -s);
                s = 0;
            } else {
                self.pdf_create_obj(t, i);
            };
            r = self.obj_ptr;
            if t == 5 || t == 6 {
                self.set_obj_aux(r, 0);
            }
        }
        if s != 0 {
            self.flush_str(s);
        }
        ret = r;
        ret
    }
    /// §1562
    pub fn get_microinterval(&mut self) -> i32 {
        let mut ret: i32 = 0;
        let mut s: i32 = 0;
        let mut m: i32 = 0;
        self.seconds_and_micros(&mut s, &mut m);
        if s - self.epochseconds > 32767 {
            ret = 2147483647;
        } else if self.microseconds > m {
            ret = (((s - 1 - self.epochseconds) * 65536) as f64
                + (m + 1000000 - self.microseconds) as f64 / 100.0 * 65536.0
                    / 10000.0) as i32;
        } else {
            ret = (((s - self.epochseconds) * 65536) as f64
                + (m - self.microseconds) as f64 / 100.0 * 65536.0 / 10000.0) as i32;
        };
        ret
    }
    /// After all this preliminary shuffling, we come finally to the routines
    /// that actually send out the requested data. Let’s do `\special` first
    /// (it’s easier).
    ///
    /// §1622
    pub fn special_out(&mut self, mut p: i32) {
        let mut old_setting: i32 = 0;
        let mut k: i32 = 0;
        let mut h: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        let mut old_mode: i32 = 0;
        if self.cur_h != self.dvi_h {
            self.movement(self.cur_h - self.dvi_h, RIGHT1);
            self.dvi_h = self.cur_h;
        }
        if self.cur_v != self.dvi_v {
            self.movement(self.cur_v - self.dvi_v, DOWN1);
            self.dvi_v = self.cur_v;
        }
        old_setting = self.selector;
        self.selector = NEW_STRING;
        self.selector = old_setting;
        if self.subtype(p) == 4 {
            q = self.get_avail();
            self.set_info(q, 637);
            r = self.get_avail();
            self.set_link(q, r);
            self.set_info(r, 619617);
            self.begin_token_list(q, INSERTED);
            self.begin_token_list(self.write_tokens(p), WRITE_TEXT);
            q = self.get_avail();
            self.set_info(q, 379);
            self.begin_token_list(q, INSERTED);
            old_mode = self.mode();
            self.set_mode(0);
            self.cur_cs = self.write_loc;
            q = self.scan_toks(false, true);
            self.get_token();
            if self.cur_tok != 619617 {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(264);
                self.print(1895);
                self.help_ptr = 2;
                self.help_line[1] = 1896;
                self.help_line[0] = 1416;
                self.error();
                loop {
                    self.get_token();
                    if self.cur_tok == 619617 {
                        break;
                    }
                };
            }
            self.set_mode(old_mode);
            self.end_token_list();
            h = self.def_ref;
        } else {
            h = self.write_tokens(p);
        };
        self.selector = NEW_STRING;
        self.show_token_list(self.link(h), 0, POOL_SIZE - self.pool_ptr);
        self.selector = old_setting;
        if self.pool_ptr + 1 > POOL_SIZE {
            self.overflow(259, POOL_SIZE - self.init_pool_ptr);
        }
        if self.cur_length() < 256 {
            self.dvi_buf[self.dvi_ptr as usize] = XXX1 as u8;
            self.dvi_ptr += 1;
            if self.dvi_ptr == self.dvi_limit {
                self.dvi_swap();
            }
            self.dvi_buf[self.dvi_ptr as usize] = self.cur_length() as u8;
            self.dvi_ptr += 1;
            if self.dvi_ptr == self.dvi_limit {
                self.dvi_swap();
            }
        } else {
            self.dvi_buf[self.dvi_ptr as usize] = XXX4 as u8;
            self.dvi_ptr += 1;
            if self.dvi_ptr == self.dvi_limit {
                self.dvi_swap();
            }
            self.dvi_four(self.cur_length());
        };
        for i0 in self.str_start[self.str_ptr as usize]..=self.pool_ptr - 1 {
            k = i0;
            self.dvi_buf[self.dvi_ptr as usize] = self.str_pool[k as usize] as i32
                as u8;
            self.dvi_ptr += 1;
            if self.dvi_ptr == self.dvi_limit {
                self.dvi_swap();
            }
        }
        self.pool_ptr = self.str_start[self.str_ptr as usize];
        if self.subtype(p) == 4 {
            self.flush_list(self.def_ref);
        }
    }
    /// §1624
    pub fn write_out(&mut self, mut p: i32) {
        let mut old_setting: i32 = 0;
        let mut old_mode: i32 = 0;
        let mut j: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        q = self.get_avail();
        self.set_info(q, 637);
        r = self.get_avail();
        self.set_link(q, r);
        self.set_info(r, 619617);
        self.begin_token_list(q, INSERTED);
        self.begin_token_list(self.write_tokens(p), WRITE_TEXT);
        q = self.get_avail();
        self.set_info(q, 379);
        self.begin_token_list(q, INSERTED);
        old_mode = self.mode();
        self.set_mode(0);
        self.cur_cs = self.write_loc;
        q = self.scan_toks(false, true);
        self.get_token();
        if self.cur_tok != 619617 {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(264);
            self.print(1895);
            self.help_ptr = 2;
            self.help_line[1] = 1896;
            self.help_line[0] = 1416;
            self.error();
            loop {
                self.get_token();
                if self.cur_tok == 619617 {
                    break;
                }
            };
        }
        self.set_mode(old_mode);
        self.end_token_list();
        old_setting = self.selector;
        j = self.write_stream(p);
        if self.write_open[j as usize] {
            self.selector = j;
        } else {
            if j == 17 && self.selector == TERM_AND_LOG {
                self.selector = LOG_ONLY;
            }
            self.print_nl(347);
        };
        self.token_show(self.def_ref);
        self.print_ln();
        self.flush_list(self.def_ref);
        self.selector = old_setting;
    }
    /// The `out_what` procedure takes care of outputting whatsit nodes for
    /// `vlist_out` and `hlist_out`.
    ///
    /// §1627
    pub fn out_what(&mut self, mut p: i32) {
        let mut j: i32 = 0;
        let mut old_setting: i32 = 0;
        match self.subtype(p) {
            OPEN_NODE | WRITE_NODE | CLOSE_NODE => {
                if !self.doing_leaders {
                    j = self.write_stream(p);
                    if self.subtype(p) == WRITE_NODE {
                        self.write_out(p);
                    } else {
                        if self.write_open[j as usize] {
                            let mut t0 = take(&mut self.write_file[j as usize]);
                            let r1 = self.a_close(&mut t0);
                            self.write_file[j as usize] = t0;
                            r1;
                        }
                        if self.subtype(p) == CLOSE_NODE {
                            self.write_open[j as usize] = false;
                        } else if j < 16 {
                            self.cur_name = self.open_name(p);
                            self.cur_area = self.open_area(p);
                            self.cur_ext = self.open_ext(p);
                            if self.cur_ext == 347 {
                                self.cur_ext = 936;
                            }
                            self.pack_file_name(
                                self.cur_name,
                                self.cur_area,
                                self.cur_ext,
                            );
                            while !{
                                let mut t2 = take(&mut self.write_file[j as usize]);
                                let r3 = self.a_open_out(&mut t2);
                                self.write_file[j as usize] = t2;
                                r3
                            } {
                                self.prompt_file_name(1898, 936);
                            }
                            self.write_open[j as usize] = true;
                            if self.log_opened {
                                old_setting = self.selector;
                                if self.tracing_online() <= 0 {
                                    self.selector = LOG_ONLY;
                                } else {
                                    self.selector = TERM_AND_LOG;
                                };
                                self.print_nl(1899);
                                self.print_int(j);
                                self.print(1900);
                                self.print_file_name(
                                    self.cur_name,
                                    self.cur_area,
                                    self.cur_ext,
                                );
                                self.print(935);
                                self.print_nl(347);
                                self.print_ln();
                                self.selector = old_setting;
                            }
                        }
                    };
                }
            }
            SPECIAL_NODE | 4 => {
                self.special_out(p);
            }
            LANGUAGE_NODE => {}
            23 => {
                self.pdf_last_x_pos = self.cur_h + 4736286;
                self.pdf_last_y_pos = self.cur_page_height - self.cur_v - 4736286;
            }
            _ => {
                if PDFTEX_FIRST_EXTENSION_CODE <= self.subtype(p)
                    && self.subtype(p) <= 50
                {
                    self.pdf_error(1836, 1897);
                } else {
                    self.confusion(1836);
                };
            }
        };
    }
    /// When a destination is created we need to check whether another destination
    /// with the same identifier already exists and give a warning if needed.
    ///
    /// §1571
    pub fn warn_dest_dup(
        &mut self,
        mut id: i32,
        mut byname: i32,
        mut s1: i32,
        mut s2: i32,
    ) {
        if self.pdf_suppress_warning_dup_dest() > 0 {
            return;
        }
        self.pdf_warning(s1, 1822, true, false);
        if byname > 0 {
            self.print(1806);
            self.print_mark(id);
        } else {
            self.print(1184);
            self.print_int(id);
        };
        self.print(1823);
        self.print(s2);
        self.print_ln();
        self.show_context();
    }
    /// Write an action specification.
    ///
    /// The following procedures are needed for outputting whatsit nodes for
    /// pdfTeX.
    ///
    /// §1637
    pub fn write_action(&mut self, mut p: i32) {
        let mut s: i32 = 0;
        let mut d: i32 = 0;
        if self.type_(p) == 3 {
            self.pdf_print_toks_ln(self.pdf_action_user_tokens(p));
            return;
        }
        self.pdf_print(1230);
        if self.pdf_action_file(p) != 0 {
            self.pdf_print(1903);
            s = self.tokens_to_string(self.pdf_action_file(p));
            if self.str_pool[self.str_start[s as usize] as usize] as i32 == 40
                && self
                    .str_pool[(self.str_start[s as usize] + self.length(s) - 1)
                    as usize] as i32 == 41
            {
                self.pdf_print(s);
            } else {
                self.pdf_print_str(s);
            };
            self.flush_str(s);
            self.pdf_print(32);
            if self.pdf_action_new_window(p) > 0 {
                self.pdf_print(1904);
                if self.pdf_action_new_window(p) == 1 {
                    self.pdf_print(1905);
                } else {
                    self.pdf_print(1906);
                };
            }
        }
        match self.type_(p) {
            0 => {
                if self.pdf_action_file(p) == 0 {
                    self.pdf_print(1907);
                    let t0 = self.get_obj(1, self.link(p), false);
                    self.pdf_print_int(t0);
                    self.pdf_print(1063);
                } else {
                    self.pdf_print(1908);
                    self.pdf_print_int(self.link(p) - 1);
                };
                if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                    self.pdf_os_get_os_buf(1);
                } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                    self.overflow(994, PDF_OP_BUF_SIZE);
                } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                    self.pdf_flush();
                }
                ({
                    if self.pdf_buf == 0 {
                        &mut self.pdf_op_buf
                    } else {
                        &mut self.pdf_os_buf
                    }
                })[self.pdf_ptr as usize] = 32;
                self.pdf_ptr += 1;
                let t1 = self.tokens_to_string(self.pdf_action_page_tokens(p));
                self.pdf_print(t1);
                self.flush_str(self.last_tokens_string);
                if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                    self.pdf_os_get_os_buf(1);
                } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                    self.overflow(994, PDF_OP_BUF_SIZE);
                } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                    self.pdf_flush();
                }
                ({
                    if self.pdf_buf == 0 {
                        &mut self.pdf_op_buf
                    } else {
                        &mut self.pdf_os_buf
                    }
                })[self.pdf_ptr as usize] = 93;
                self.pdf_ptr += 1;
            }
            1 => {
                if self.pdf_action_file(p) == 0 {
                    self.pdf_print(1909);
                    d = self.get_obj(5, self.link(p), (self.subtype(p) % 2 != 0));
                } else {
                    self.pdf_print(1910);
                };
                if self.subtype(p) % 2 == 1 {
                    let t2 = self.tokens_to_string(self.link(p));
                    self.pdf_str_entry(68, t2);
                    self.flush_str(self.last_tokens_string);
                } else if self.pdf_action_file(p) == 0 {
                    self.pdf_indirect(68, d);
                } else {
                    self.pdf_error(1836, 1811);
                };
            }
            2 => {
                self.pdf_print(1911);
                if self.pdf_action_file(p) == 0 {
                    d = self.get_obj(10, self.link(p), (self.subtype(p) % 2 != 0));
                }
                if self.subtype(p) % 2 == 1 {
                    let t3 = self.tokens_to_string(self.link(p));
                    self.pdf_str_entry(68, t3);
                    self.flush_str(self.last_tokens_string);
                } else if self.pdf_action_file(p) == 0 {
                    self.pdf_indirect(68, d);
                } else {
                    self.pdf_int_entry(68, self.link(p));
                };
            }
            _ => {}
        };
        if self.pdf_action_struct_id(p) != 0 {
            if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_os_get_os_buf(1);
            } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                self.overflow(994, PDF_OP_BUF_SIZE);
            } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_flush();
            }
            ({
                if self.pdf_buf == 0 {
                    &mut self.pdf_op_buf
                } else {
                    &mut self.pdf_os_buf
                }
            })[self.pdf_ptr as usize] = 32;
            self.pdf_ptr += 1;
            if self.pdf_action_file(p) == 0 {
                let t4 = self
                    .get_obj(
                        6,
                        self.pdf_action_struct_id(p),
                        (self.subtype(p) / 2 % 2 != 0),
                    );
                self.pdf_indirect(1912, t4);
            } else {
                self.pdf_print(1913);
                let t5 = self.tokens_to_string(self.pdf_action_struct_id(p));
                self.pdf_print(t5);
                self.flush_str(self.last_tokens_string);
            };
        }
        self.pdf_print(1231);
        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        ({
            if self.pdf_buf == 0 {
                &mut self.pdf_op_buf
            } else {
                &mut self.pdf_os_buf
            }
        })[self.pdf_ptr as usize] = 10;
        self.pdf_ptr += 1;
    }
    /// §1637
    pub fn set_rect_dimens(
        &mut self,
        mut p: i32,
        mut parent_box: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut d: i32,
        mut margin: i32,
    ) {
        self.set_pdf_left(p, self.cur_h);
        if w == -1073741824 {
            self.set_pdf_right(p, x + self.width(parent_box));
        } else {
            self.set_pdf_right(p, self.cur_h + w);
        };
        if h == -1073741824 {
            self.set_pdf_top(p, y - self.height(parent_box));
        } else {
            self.set_pdf_top(p, self.cur_v - h);
        };
        if d == -1073741824 {
            self.set_pdf_bottom(p, y + self.depth(parent_box));
        } else {
            self.set_pdf_bottom(p, self.cur_v + d);
        };
        if self.is_shipping_page && self.matrixused() {
            self.matrixtransformrect(
                self.pdf_left(p),
                self.cur_page_height - self.pdf_bottom(p),
                self.pdf_right(p),
                self.cur_page_height - self.pdf_top(p),
            );
            let t0 = self.getllx();
            self.set_pdf_left(p, t0);
            let t1 = self.cur_page_height - self.getlly();
            self.set_pdf_bottom(p, t1);
            let t2 = self.geturx();
            self.set_pdf_right(p, t2);
            let t3 = self.cur_page_height - self.getury();
            self.set_pdf_top(p, t3);
        }
        self.set_pdf_left(p, self.pdf_left(p) - margin);
        self.set_pdf_top(p, self.pdf_top(p) - margin);
        self.set_pdf_right(p, self.pdf_right(p) + margin);
        self.set_pdf_bottom(p, self.pdf_bottom(p) + margin);
    }
    /// §1637
    pub fn do_annot(
        &mut self,
        mut p: i32,
        mut parent_box: i32,
        mut x: i32,
        mut y: i32,
    ) {
        if !self.is_shipping_page {
            self.pdf_error(1836, 1914);
        }
        if self.doing_leaders {
            return;
        }
        if self.is_obj_scheduled(self.pdf_annot_objnum(p)) {
            let t0 = self.pdf_new_objnum();
            self.set_pdf_annot_objnum(p, t0);
        }
        self.set_rect_dimens(
            p,
            parent_box,
            x,
            y,
            self.pdf_width(p),
            self.pdf_height(p),
            self.pdf_depth(p),
            0,
        );
        self.set_obj_aux(self.pdf_annot_objnum(p), p);
        self.pdf_append_list_arg = self.pdf_annot_objnum(p);
        self.pdf_annot_list = self
            .append_ptr(self.pdf_annot_list, self.pdf_append_list_arg);
        if self.obj_offset(self.pdf_annot_objnum(p)) == -2 {
            self.set_obj_offset(self.pdf_annot_objnum(p), -1);
        }
    }
    /// §1642
    pub fn push_link_level(&mut self, mut p: i32) {
        if self.pdf_link_stack_ptr >= PDF_MAX_LINK_LEVEL {
            self.overflow(1915, PDF_MAX_LINK_LEVEL);
        }
        self.pdfassert(self.type_(p) == WHATSIT_NODE && self.subtype(p) == 16);
        self.pdf_link_stack_ptr += 1;
        self.pdf_link_stack[(self.pdf_link_stack_ptr - 1) as usize].nesting_level = self
            .cur_s;
        self.pdf_link_stack[(self.pdf_link_stack_ptr - 1) as usize].link_node = self
            .copy_node_list(p);
        self.pdf_link_stack[(self.pdf_link_stack_ptr - 1) as usize].ref_link_node = p;
    }
    /// §1642
    pub fn pop_link_level(&mut self) {
        self.pdfassert(self.pdf_link_stack_ptr > 0);
        self.flush_node_list(
            self.pdf_link_stack[(self.pdf_link_stack_ptr - 1) as usize].link_node,
        );
        self.pdf_link_stack_ptr -= 1;
    }
    /// §1642
    pub fn do_link(
        &mut self,
        mut p: i32,
        mut parent_box: i32,
        mut x: i32,
        mut y: i32,
    ) {
        if !self.is_shipping_page {
            self.pdf_error(1836, 1916);
        }
        self.pdfassert(self.type_(parent_box) == HLIST_NODE);
        if self.is_obj_scheduled(self.pdf_link_objnum(p)) {
            let t0 = self.pdf_new_objnum();
            self.set_pdf_link_objnum(p, t0);
        }
        self.push_link_level(p);
        self.set_rect_dimens(
            p,
            parent_box,
            x,
            y,
            self.pdf_width(p),
            self.pdf_height(p),
            self.pdf_depth(p),
            self.pdf_link_margin(),
        );
        self.set_obj_aux(self.pdf_link_objnum(p), p);
        self.pdf_append_list_arg = self.pdf_link_objnum(p);
        self.pdf_link_list = self
            .append_ptr(self.pdf_link_list, self.pdf_append_list_arg);
        if self.obj_offset(self.pdf_link_objnum(p)) == -2 {
            self.set_obj_offset(self.pdf_link_objnum(p), -1);
        }
    }
    /// §1642
    pub fn end_link(&mut self) {
        let mut p: i32 = 0;
        if self.pdf_link_stack_ptr < 1 {
            self.pdf_error(1836, 1917);
        }
        if self.pdf_link_stack[(self.pdf_link_stack_ptr - 1) as usize].nesting_level
            != self.cur_s
        {
            self.pdf_warning(0, 1918, true, true);
        }
        if self
            .pdf_width(
                self.pdf_link_stack[(self.pdf_link_stack_ptr - 1) as usize].link_node,
            ) == -1073741824
        {
            p = self
                .pdf_link_stack[(self.pdf_link_stack_ptr - 1) as usize]
                .ref_link_node;
            if self.is_shipping_page && self.matrixused() {
                self.matrixrecalculate(self.cur_h + self.pdf_link_margin());
                let t0 = self.getllx() - self.pdf_link_margin();
                self.set_pdf_left(p, t0);
                let t1 = self.cur_page_height - self.getury()
                    - self.pdf_link_margin();
                self.set_pdf_top(p, t1);
                let t2 = self.geturx() + self.pdf_link_margin();
                self.set_pdf_right(p, t2);
                let t3 = self.cur_page_height - self.getlly()
                    + self.pdf_link_margin();
                self.set_pdf_bottom(p, t3);
            } else {
                self.set_pdf_right(p, self.cur_h + self.pdf_link_margin());
            };
        }
        self.pop_link_level();
    }
    /// Append a new pdf annot to `pdf_link_list`.
    ///
    /// For “running” annotations we must append a new node when the end of
    /// annotation is in other box than its start. The new created node is identical to
    /// corresponding whatsit node representing the start of annotation,  but its
    /// `info` field is `max_halfword`. We set `info` field just before destroying the
    /// node, in order to use `flush_node_list` to do the job.
    ///
    /// §1643
    pub fn append_link(
        &mut self,
        mut parent_box: i32,
        mut x: i32,
        mut y: i32,
        mut i: i32,
    ) {
        let mut p: i32 = 0;
        self.pdfassert(self.type_(parent_box) == HLIST_NODE);
        p = self.copy_node_list(self.pdf_link_stack[(i - 1) as usize].link_node);
        self.pdf_link_stack[(i - 1) as usize].ref_link_node = p;
        self.set_info(p, 268435455);
        self.set_link(p, 0);
        self.set_rect_dimens(
            p,
            parent_box,
            x,
            y,
            self.pdf_width(p),
            self.pdf_height(p),
            self.pdf_depth(p),
            self.pdf_link_margin(),
        );
        self.pdf_create_obj(0, 0);
        self.set_obj_aux(self.obj_ptr, p);
        self.pdf_append_list_arg = self.obj_ptr;
        self.pdf_link_list = self
            .append_ptr(self.pdf_link_list, self.pdf_append_list_arg);
    }
    /// Threads are handled in similar way as link annotations.
    ///
    /// §1644
    pub fn append_bead(&mut self, mut p: i32) {
        let mut a: i32 = 0;
        let mut b: i32 = 0;
        let mut c: i32 = 0;
        let mut t: i32 = 0;
        if !self.is_shipping_page {
            self.pdf_error(1836, 1919);
        }
        t = self
            .get_obj(10, self.pdf_thread_id(p), (self.pdf_thread_named_id(p) != 0));
        b = self.pdf_new_objnum();
        let t0 = self.pdf_get_mem(5);
        self.set_obj_aux(b, t0);
        self.set_obj_bead_page(b, self.pdf_last_page);
        self.set_obj_bead_rect(b, p);
        if self.pdf_thread_attr(p) != 0 {
            let t1 = self.tokens_to_string(self.pdf_thread_attr(p));
            self.set_obj_bead_attr(b, t1);
        } else {
            self.set_obj_bead_attr(b, 0);
        };
        if self.obj_aux(t) == 0 {
            self.set_obj_aux(t, b);
            self.set_obj_bead_next(b, b);
            self.set_obj_bead_prev(b, b);
        } else {
            a = self.obj_aux(t);
            c = self.obj_bead_prev(a);
            self.set_obj_bead_prev(b, c);
            self.set_obj_bead_next(b, a);
            self.set_obj_bead_prev(a, b);
            self.set_obj_bead_next(c, b);
        };
        self.pdf_append_list_arg = b;
        self.pdf_bead_list = self
            .append_ptr(self.pdf_bead_list, self.pdf_append_list_arg);
    }
    /// §1644
    pub fn do_thread(
        &mut self,
        mut p: i32,
        mut parent_box: i32,
        mut x: i32,
        mut y: i32,
    ) {
        if self.doing_leaders {
            return;
        }
        if self.subtype(p) == 21 {
            self.pdf_thread_wd = self.pdf_width(p);
            self.pdf_thread_ht = self.pdf_height(p);
            self.pdf_thread_dp = self.pdf_depth(p);
            self.pdf_last_thread_id = self.pdf_thread_id(p);
            self.pdf_last_thread_named_id = self.pdf_thread_named_id(p) > 0;
            if self.pdf_last_thread_named_id {
                self.set_token_ref_count(
                    self.pdf_thread_id(p),
                    self.token_ref_count(self.pdf_thread_id(p)) + 1,
                );
            }
            self.pdf_thread_level = self.cur_s;
        }
        self.set_rect_dimens(
            p,
            parent_box,
            x,
            y,
            self.pdf_width(p),
            self.pdf_height(p),
            self.pdf_depth(p),
            self.pdf_thread_margin(),
        );
        self.append_bead(p);
        self.last_thread = p;
    }
    /// §1644
    pub fn append_thread(&mut self, mut parent_box: i32, mut x: i32, mut y: i32) {
        let mut p: i32 = 0;
        p = self.get_node(7);
        self.set_info(p, 268435455);
        self.set_link(p, 0);
        self.set_pdf_width(p, self.pdf_thread_wd);
        self.set_pdf_height(p, self.pdf_thread_ht);
        self.set_pdf_depth(p, self.pdf_thread_dp);
        self.set_pdf_thread_attr(p, 0);
        self.set_pdf_thread_id(p, self.pdf_last_thread_id);
        if self.pdf_last_thread_named_id {
            self.set_token_ref_count(
                self.pdf_thread_id(p),
                self.token_ref_count(self.pdf_thread_id(p)) + 1,
            );
            self.set_pdf_thread_named_id(p, 1);
        } else {
            self.set_pdf_thread_named_id(p, 0);
        };
        self.set_rect_dimens(
            p,
            parent_box,
            x,
            y,
            self.pdf_width(p),
            self.pdf_height(p),
            self.pdf_depth(p),
            self.pdf_thread_margin(),
        );
        self.append_bead(p);
        self.last_thread = p;
    }
    /// §1644
    pub fn end_thread(&mut self) {
        if self.pdf_thread_level != self.cur_s {
            self.pdf_error(1836, 1920);
        }
        if self.pdf_thread_dp == -1073741824 && self.last_thread != 0 {
            self.set_pdf_bottom(
                self.last_thread,
                self.cur_v + self.pdf_thread_margin(),
            );
        }
        if self.pdf_last_thread_named_id {
            self.delete_token_ref(self.pdf_last_thread_id);
        }
        self.last_thread = 0;
    }
    /// §1644
    pub fn open_subentries(&mut self, mut p: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut k: i32 = 0;
        let mut c: i32 = 0;
        let mut l: i32 = 0;
        let mut r: i32 = 0;
        k = 0;
        if self.obj_outline_first(p) != 0 {
            l = self.obj_outline_first(p);
            loop {
                k += 1;
                c = self.open_subentries(l);
                if self.obj_info(l) > 0 {
                    k += c;
                }
                self.set_obj_outline_parent(l, p);
                r = self.obj_outline_next(l);
                if r == 0 {
                    self.set_obj_outline_last(p, l);
                }
                l = r;
                if l == 0 {
                    break;
                }
            };
        }
        if self.obj_info(p) > 0 {
            self.set_obj_info(p, k);
        } else {
            self.set_obj_info(p, -k);
        };
        ret = k;
        ret
    }
    /// §1644
    pub fn do_dest(
        &mut self,
        mut p: i32,
        mut parent_box: i32,
        mut x: i32,
        mut y: i32,
    ) {
        let mut k: i32 = 0;
        if !self.is_shipping_page {
            self.pdf_error(1836, 1921);
        }
        if self.doing_leaders {
            return;
        }
        if self.pdf_dest_objnum(p) == 0 {
            k = self
                .get_obj(5, self.pdf_dest_id(p), (self.pdf_dest_named_id(p) != 0));
        } else {
            k = self
                .get_obj(6, self.pdf_dest_id(p), (self.pdf_dest_named_id(p) != 0));
        };
        if self.obj_aux(k) != 0 {
            self.warn_dest_dup(
                self.pdf_dest_id(p),
                self.pdf_dest_named_id(p),
                1836,
                1837,
            );
            return;
        }
        self.set_obj_aux(k, p);
        self.pdf_append_list_arg = k;
        self.pdf_dest_list = self
            .append_ptr(self.pdf_dest_list, self.pdf_append_list_arg);
        match self.pdf_dest_type(p) {
            0 => {
                if self.matrixused() {
                    self.set_rect_dimens(
                        p,
                        parent_box,
                        x,
                        y,
                        self.pdf_width(p),
                        self.pdf_height(p),
                        self.pdf_depth(p),
                        self.pdf_dest_margin(),
                    );
                } else {
                    self.set_pdf_left(p, self.cur_h);
                    self.set_pdf_top(p, self.cur_v);
                };
            }
            2 | 5 => {
                if self.matrixused() {
                    self.set_rect_dimens(
                        p,
                        parent_box,
                        x,
                        y,
                        self.pdf_width(p),
                        self.pdf_height(p),
                        self.pdf_depth(p),
                        self.pdf_dest_margin(),
                    );
                } else {
                    self.set_pdf_top(p, self.cur_v);
                };
            }
            3 | 6 => {
                if self.matrixused() {
                    self.set_rect_dimens(
                        p,
                        parent_box,
                        x,
                        y,
                        self.pdf_width(p),
                        self.pdf_height(p),
                        self.pdf_depth(p),
                        self.pdf_dest_margin(),
                    );
                } else {
                    self.set_pdf_left(p, self.cur_h);
                };
            }
            1 | 4 => {}
            7 => {
                self.set_rect_dimens(
                    p,
                    parent_box,
                    x,
                    y,
                    self.pdf_width(p),
                    self.pdf_height(p),
                    self.pdf_depth(p),
                    self.pdf_dest_margin(),
                );
            }
            _ => {}
        };
    }
    /// §1644
    pub fn out_form(&mut self, mut p: i32) {
        self.pdf_end_text();
        self.pdf_print(113);
        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        ({
            if self.pdf_buf == 0 {
                &mut self.pdf_op_buf
            } else {
                &mut self.pdf_os_buf
            }
        })[self.pdf_ptr as usize] = 10;
        self.pdf_ptr += 1;
        if self.pdf_lookup_list(self.pdf_xform_list, self.pdf_xform_objnum(p)) == 0 {
            self.pdf_append_list_arg = self.pdf_xform_objnum(p);
            self.pdf_xform_list = self
                .append_ptr(self.pdf_xform_list, self.pdf_append_list_arg);
        }
        self.cur_v += self.obj_xform_depth(self.pdf_xform_objnum(p));
        self.pdf_print(1022);
        self.pdf_print_bp(self.pdf_x(self.cur_h));
        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        ({
            if self.pdf_buf == 0 {
                &mut self.pdf_op_buf
            } else {
                &mut self.pdf_os_buf
            }
        })[self.pdf_ptr as usize] = 32;
        self.pdf_ptr += 1;
        self.pdf_print_bp(self.pdf_origin_v - self.cur_v);
        self.pdf_print(1023);
        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        ({
            if self.pdf_buf == 0 {
                &mut self.pdf_op_buf
            } else {
                &mut self.pdf_os_buf
            }
        })[self.pdf_ptr as usize] = 10;
        self.pdf_ptr += 1;
        self.pdf_print(1138);
        self.pdf_print_int(self.obj_info(self.pdf_xform_objnum(p)));
        if self.pdf_resname_prefix != 0 {
            self.pdf_print(self.pdf_resname_prefix);
        }
        self.pdf_print(1922);
        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        ({
            if self.pdf_buf == 0 {
                &mut self.pdf_op_buf
            } else {
                &mut self.pdf_os_buf
            }
        })[self.pdf_ptr as usize] = 10;
        self.pdf_ptr += 1;
        self.pdf_print(81);
        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        ({
            if self.pdf_buf == 0 {
                &mut self.pdf_op_buf
            } else {
                &mut self.pdf_os_buf
            }
        })[self.pdf_ptr as usize] = 10;
        self.pdf_ptr += 1;
    }
    /// §1644
    pub fn out_image(&mut self, mut p: i32) {
        let mut image: i32 = 0;
        let mut groupref: i32 = 0;
        let mut img_w: i32 = 0;
        let mut img_h: i32 = 0;
        image = self.obj_ximage_data(self.pdf_ximage_objnum(p));
        if self.image_rotate(image) == 90 || self.image_rotate(image) == 270 {
            img_h = self.image_width(image);
            img_w = self.image_height(image);
        } else {
            img_w = self.image_width(image);
            img_h = self.image_height(image);
        };
        self.pdf_end_text();
        self.pdf_print(113);
        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        ({
            if self.pdf_buf == 0 {
                &mut self.pdf_op_buf
            } else {
                &mut self.pdf_os_buf
            }
        })[self.pdf_ptr as usize] = 10;
        self.pdf_ptr += 1;
        if self.pdf_lookup_list(self.pdf_ximage_list, self.pdf_ximage_objnum(p)) == 0
        {
            self.pdf_append_list_arg = self.pdf_ximage_objnum(p);
            self.pdf_ximage_list = self
                .append_ptr(self.pdf_ximage_list, self.pdf_append_list_arg);
        }
        if !self.is_pdf_image(image) {
            if self.is_png_image(image) {
                groupref = self.get_image_group_ref(image);
                if groupref > 0 && self.pdf_page_group_val == 0 {
                    self.pdf_page_group_val = groupref;
                }
            }
            let t0 = self
                .ext_xn_over_d(
                    self.pdf_width(p),
                    self.ten_pow[6],
                    self.one_hundred_bp,
                );
            self.pdf_print_real(t0, 4);
            self.pdf_print(1133);
            let t1 = self
                .ext_xn_over_d(
                    self.pdf_height(p) + self.pdf_depth(p),
                    self.ten_pow[6],
                    self.one_hundred_bp,
                );
            self.pdf_print_real(t1, 4);
            if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_os_get_os_buf(1);
            } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                self.overflow(994, PDF_OP_BUF_SIZE);
            } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_flush();
            }
            ({
                if self.pdf_buf == 0 {
                    &mut self.pdf_op_buf
                } else {
                    &mut self.pdf_os_buf
                }
            })[self.pdf_ptr as usize] = 32;
            self.pdf_ptr += 1;
            self.pdf_print_bp(self.pdf_x(self.cur_h));
            if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_os_get_os_buf(1);
            } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                self.overflow(994, PDF_OP_BUF_SIZE);
            } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_flush();
            }
            ({
                if self.pdf_buf == 0 {
                    &mut self.pdf_op_buf
                } else {
                    &mut self.pdf_os_buf
                }
            })[self.pdf_ptr as usize] = 32;
            self.pdf_ptr += 1;
            self.pdf_print_bp(self.pdf_origin_v - self.cur_v);
        } else {
            groupref = self.get_image_group_ref(image);
            if groupref != 0 && self.pdf_page_group_val == 0 {
                if groupref == -1 {
                    self.pdf_page_group_val = self.pdf_new_objnum();
                    self.set_image_group_ref(image, self.pdf_page_group_val);
                } else {
                    self.pdf_page_group_val = groupref;
                };
            }
            let t2 = self.ext_xn_over_d(self.pdf_width(p), self.ten_pow[6], img_w);
            self.pdf_print_real(t2, 6);
            self.pdf_print(1133);
            let t3 = self
                .ext_xn_over_d(
                    self.pdf_height(p) + self.pdf_depth(p),
                    self.ten_pow[6],
                    img_h,
                );
            self.pdf_print_real(t3, 6);
            if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_os_get_os_buf(1);
            } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                self.overflow(994, PDF_OP_BUF_SIZE);
            } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_flush();
            }
            ({
                if self.pdf_buf == 0 {
                    &mut self.pdf_op_buf
                } else {
                    &mut self.pdf_os_buf
                }
            })[self.pdf_ptr as usize] = 32;
            self.pdf_ptr += 1;
            let t6 = self.pdf_x(self.cur_h)
                - {
                    let t4 = self.pdf_width(p);
                    let t5 = self.epdf_orig_x(image);
                    self.ext_xn_over_d(t4, t5, img_w)
                };
            self.pdf_print_bp(t6);
            if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_os_get_os_buf(1);
            } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                self.overflow(994, PDF_OP_BUF_SIZE);
            } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_flush();
            }
            ({
                if self.pdf_buf == 0 {
                    &mut self.pdf_op_buf
                } else {
                    &mut self.pdf_os_buf
                }
            })[self.pdf_ptr as usize] = 32;
            self.pdf_ptr += 1;
            let t9 = self.pdf_origin_v - self.cur_v
                - {
                    let t7 = self.pdf_height(p) + self.pdf_depth(p);
                    let t8 = self.epdf_orig_y(image);
                    self.ext_xn_over_d(t7, t8, img_h)
                };
            self.pdf_print_bp(t9);
        };
        self.pdf_print(1023);
        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        ({
            if self.pdf_buf == 0 {
                &mut self.pdf_op_buf
            } else {
                &mut self.pdf_os_buf
            }
        })[self.pdf_ptr as usize] = 10;
        self.pdf_ptr += 1;
        self.pdf_print(1139);
        self.pdf_print_int(self.obj_info(self.pdf_ximage_objnum(p)));
        if self.pdf_resname_prefix != 0 {
            self.pdf_print(self.pdf_resname_prefix);
        }
        self.pdf_print(1922);
        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        ({
            if self.pdf_buf == 0 {
                &mut self.pdf_op_buf
            } else {
                &mut self.pdf_os_buf
            }
        })[self.pdf_ptr as usize] = 10;
        self.pdf_ptr += 1;
        self.pdf_print(81);
        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        ({
            if self.pdf_buf == 0 {
                &mut self.pdf_op_buf
            } else {
                &mut self.pdf_os_buf
            }
        })[self.pdf_ptr as usize] = 10;
        self.pdf_ptr += 1;
    }
    /// Find the gap between the position of the current snap node `p` and the nearest point on the grid.
    ///
    /// §1644
    pub fn gap_amount(&mut self, mut p: i32, mut cur_pos: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut snap_unit: i32 = 0;
        let mut stretch_amount: i32 = 0;
        let mut shrink_amount: i32 = 0;
        let mut last_pos: i32 = 0;
        let mut next_pos: i32 = 0;
        let mut g: i32 = 0;
        let mut g2: i32 = 0;
        snap_unit = self.width(self.snap_glue_ptr(p));
        if self.type_(self.snap_glue_ptr(p)) > NORMAL {
            stretch_amount = 1073741823;
        } else {
            stretch_amount = self.stretch(self.snap_glue_ptr(p));
        };
        if self.subtype(self.snap_glue_ptr(p)) > NORMAL {
            shrink_amount = 1073741823;
        } else {
            shrink_amount = self.shrink(self.snap_glue_ptr(p));
        };
        if self.subtype(p) == 37 {
            last_pos = self.pdf_snapy_refpos
                + snap_unit * ((cur_pos - self.pdf_snapy_refpos) / snap_unit);
        } else {
            self.pdf_error(1923, 1924);
        };
        next_pos = last_pos + snap_unit;
        g = 1073741823;
        g2 = 1073741823;
        ret = 0;
        if cur_pos - last_pos < shrink_amount {
            g = cur_pos - last_pos;
        }
        if next_pos - cur_pos < stretch_amount {
            g2 = next_pos - cur_pos;
        }
        if g == 1073741823 && g2 == 1073741823 {
            return ret;
        }
        if g2 <= g {
            ret = g2;
        } else {
            ret = -g;
        };
        ret
    }
    /// Find the vertical position of node `q` in the output PDF page; this functions is called when the current node is `p` and current position is `cur_v` (global variable); `b` is the parent box;.
    ///
    /// §1644
    pub fn get_vpos(&mut self, mut p: i32, mut q: i32, mut b: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut tmp_v: i32 = 0;
        let mut g_order: i32 = 0;
        let mut g_sign: i32 = 0;
        let mut glue_temp: f64 = 0.0;
        let mut cur_glue: f64 = 0.0;
        let mut cur_g: i32 = 0;
        let mut this_box: i32 = 0;
        tmp_v = self.cur_v;
        this_box = b;
        cur_g = 0;
        cur_glue = 0.0;
        g_order = self.glue_order(this_box);
        g_sign = self.glue_sign(this_box);
        while p != q && p != 0 {
            if self.is_char_node(p) {
                self.confusion(1933);
            } else {
                match self.type_(p) {
                    HLIST_NODE | VLIST_NODE | RULE_NODE => {
                        tmp_v = tmp_v + self.height(p) + self.depth(p);
                    }
                    WHATSIT_NODE => {
                        if self.subtype(p) == 12 || self.subtype(p) == 14 {
                            tmp_v = tmp_v + self.pdf_height(p) + self.pdf_depth(p);
                        }
                    }
                    GLUE_NODE => {
                        self.g = self.llink(p);
                        self.rule_ht = self.width(self.g) - cur_g;
                        if g_sign != NORMAL {
                            if g_sign == STRETCHING {
                                if self.type_(self.g) == g_order {
                                    cur_glue = cur_glue + self.stretch(self.g) as f64;
                                    glue_temp = self.glue_set(this_box) * cur_glue;
                                    if glue_temp > 1000000000.0 {
                                        glue_temp = 1000000000.0;
                                    } else if glue_temp < -1000000000.0 {
                                        glue_temp = -1000000000.0;
                                    }
                                    cur_g = round(glue_temp);
                                }
                            } else if self.subtype(self.g) == g_order {
                                cur_glue = cur_glue - self.shrink(self.g) as f64;
                                glue_temp = self.glue_set(this_box) * cur_glue;
                                if glue_temp > 1000000000.0 {
                                    glue_temp = 1000000000.0;
                                } else if glue_temp < -1000000000.0 {
                                    glue_temp = -1000000000.0;
                                }
                                cur_g = round(glue_temp);
                            }
                        }
                        self.rule_ht += cur_g;
                        tmp_v += self.rule_ht;
                    }
                    KERN_NODE => {
                        tmp_v += self.width(p);
                    }
                    _ => {}
                };
            };
            p = self.link(p);
        }
        ret = tmp_v;
        ret
    }
    /// Do snapping compensation in vertical direction; search for the next snap node and do the compensation if found.
    ///
    /// §1644
    pub fn do_snapy_comp(&mut self, mut p: i32, mut b: i32) {
        let mut q: i32 = 0;
        let mut tmp_v: i32 = 0;
        let mut g: i32 = 0;
        let mut g2: i32 = 0;
        if !(!self.is_char_node(p) && self.type_(p) == WHATSIT_NODE
            && self.subtype(p) == 38)
        {
            self.pdf_error(1923, 1934);
        }
        q = p;
        while q != 0 {
            if !self.is_char_node(q) && self.type_(q) == WHATSIT_NODE
                && self.subtype(q) == 37
            {
                tmp_v = self.get_vpos(p, q, b);
                g = self.gap_amount(q, tmp_v);
                g2 = self.round_xn_over_d(g, self.snapy_comp_ratio(p), 1000);
                self.cur_v += g2;
                self.set_final_skip(q, g - g2);
                if self.final_skip(q) == 0 {
                    self.set_final_skip(q, 1);
                }
                return;
            }
            q = self.link(q);
        }
    }
    /// §1644
    pub fn do_snapy(&mut self, mut p: i32) {
        self.count_do_snapy += 1;
        if self.final_skip(p) != 0 {
            self.cur_v += self.final_skip(p);
        } else {
            self.cur_v = self.cur_v + self.gap_amount(p, self.cur_v);
        };
    }
    /// Here is a subroutine that creates a whatsit node having a given `subtype`
    /// and a given number of words. It initializes only the first word of the whatsit,
    /// and appends it to the current list.
    ///
    /// §1536
    pub fn new_whatsit(&mut self, mut s: i32, mut w: i32) {
        let mut p: i32 = 0;
        p = self.get_node(w);
        self.set_type(p, WHATSIT_NODE);
        self.set_subtype(p, s);
        self.set_link(self.tail(), p);
        self.set_tail(p);
    }
    /// The next subroutine uses `cur_chr` to decide what sort of whatsit is
    /// involved, and also inserts a `write_stream` number.
    ///
    /// §1537
    pub fn new_write_whatsit(&mut self, mut w: i32) {
        self.new_whatsit(self.cur_chr, w);
        if w != WRITE_NODE_SIZE {
            self.scan_four_bit_int();
        } else {
            self.scan_int();
            if self.cur_val < 0 {
                self.cur_val = 17;
            } else if self.cur_val > 15 {
                self.cur_val = 16;
            }
        };
        self.set_write_stream(self.tail(), self.cur_val);
    }
    /// We have to check whether `\pdfoutput` is set for using pdfTeX
    /// extensions.
    ///
    /// §1544
    pub fn check_pdfoutput(&mut self, mut s: i32, mut is_error: bool) {
        if self.pdf_output() <= 0 {
            if is_error {
                self.pdf_error(s, 1754);
            } else {
                self.pdf_warning(s, 1755, true, true);
            };
        }
    }
    /// §1544
    pub fn scan_pdf_ext_toks(&mut self) {
        if self.scan_toks(false, true) != 0 {}
    }
    /// §1544
    pub fn scan_pdf_ext_late_toks(&mut self) {
        if self.scan_toks(false, false) != 0 {}
    }
    /// To implement `\pdfstrcmp`.
    ///
    /// §1544
    pub fn compare_strings(&mut self) {
        let mut s1: i32 = 0;
        let mut s2: i32 = 0;
        let mut i1: i32 = 0;
        let mut i2: i32 = 0;
        let mut j1: i32 = 0;
        let mut j2: i32 = 0;
        let mut save_cur_cs: i32 = 0;
        'l30: {
            save_cur_cs = self.cur_cs;
            if self.scan_toks(false, true) != 0 {}
            s1 = self.tokens_to_string(self.def_ref);
            self.delete_token_ref(self.def_ref);
            self.cur_cs = save_cur_cs;
            if self.scan_toks(false, true) != 0 {}
            s2 = self.tokens_to_string(self.def_ref);
            self.delete_token_ref(self.def_ref);
            i1 = self.str_start[s1 as usize];
            j1 = self.str_start[(s1 + 1) as usize];
            i2 = self.str_start[s2 as usize];
            j2 = self.str_start[(s2 + 1) as usize];
            while i1 < j1 && i2 < j2 {
                if (self.str_pool[i1 as usize] as i32)
                    < self.str_pool[i2 as usize] as i32
                {
                    self.cur_val = -1;
                    break 'l30;
                }
                if self.str_pool[i1 as usize] as i32
                    > self.str_pool[i2 as usize] as i32
                {
                    self.cur_val = 1;
                    break 'l30;
                }
                i1 += 1;
                i2 += 1;
            }
            if i1 == j1 && i2 == j2 {
                self.cur_val = 0;
            } else if i1 < j1 {
                self.cur_val = 1;
            } else {
                self.cur_val = -1;
            };
        };
        self.flush_str(s2);
        self.flush_str(s1);
        self.cur_val_level = INT_VAL;
    }
    /// §1559
    pub fn scale_image(&mut self, mut n: i32) {
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let mut xr: i32 = 0;
        let mut yr: i32 = 0;
        let mut w: i32 = 0;
        let mut h: i32 = 0;
        let mut default_res: i32 = 0;
        let mut image: i32 = 0;
        image = self.obj_ximage_data(n);
        if self.image_rotate(image) == 90 || self.image_rotate(image) == 270 {
            y = self.image_width(image);
            x = self.image_height(image);
            yr = self.image_x_res(image);
            xr = self.image_y_res(image);
        } else {
            x = self.image_width(image);
            y = self.image_height(image);
            xr = self.image_x_res(image);
            yr = self.image_y_res(image);
        };
        if xr > 65535 || yr > 65535 {
            xr = 0;
            yr = 0;
            self.pdf_warning(1753, 1784, true, true);
        }
        if x <= 0 || y <= 0 || xr < 0 || yr < 0 {
            self.pdf_error(1753, 1785);
        }
        if !(xr == 0 && yr == 0) {
            if x as f64 / self.one_inch as f64 >= xr as f64
                || y as f64 / self.one_inch as f64 >= yr as f64
            {
                xr = 0;
                yr = 0;
                self.pdf_warning(1753, 1786, true, true);
            }
        }
        if self.is_pdf_image(image) {
            w = x;
            h = y;
        } else {
            default_res = self.fix_int(self.pdf_image_resolution(), 0, 65535);
            if default_res > 0 && (xr == 0 || yr == 0) {
                xr = default_res;
                yr = default_res;
            }
            if self.obj_ximage_width(n) == -1073741824
                && self.obj_ximage_height(n) == -1073741824
            {
                if xr > 0 && yr > 0 {
                    w = self.ext_xn_over_d(self.one_hundred_inch, x, 100 * xr);
                    h = self.ext_xn_over_d(self.one_hundred_inch, y, 100 * yr);
                } else {
                    w = self.ext_xn_over_d(self.one_hundred_inch, x, 7200);
                    h = self.ext_xn_over_d(self.one_hundred_inch, y, 7200);
                };
            }
        };
        if self.obj_ximage_width(n) == -1073741824
            && self.obj_ximage_height(n) == -1073741824
            && self.obj_ximage_depth(n) == -1073741824
        {
            self.set_obj_ximage_width(n, w);
            self.set_obj_ximage_height(n, h);
            self.set_obj_ximage_depth(n, 0);
        } else if self.obj_ximage_width(n) == -1073741824 {
            if self.obj_ximage_height(n) == -1073741824 {
                let t0 = self.ext_xn_over_d(h, x, y);
                self.set_obj_ximage_width(n, t0);
                self.set_obj_ximage_height(n, h - self.obj_ximage_depth(n));
            } else if self.obj_ximage_depth(n) == -1073741824 {
                let t1 = self.ext_xn_over_d(self.obj_ximage_height(n), x, y);
                self.set_obj_ximage_width(n, t1);
                self.set_obj_ximage_depth(n, 0);
            } else {
                let t2 = self
                    .ext_xn_over_d(
                        self.obj_ximage_height(n) + self.obj_ximage_depth(n),
                        x,
                        y,
                    );
                self.set_obj_ximage_width(n, t2);
            };
        } else if self.obj_ximage_height(n) == -1073741824
            && self.obj_ximage_depth(n) == -1073741824
        {
            let t3 = self.ext_xn_over_d(self.obj_ximage_width(n), y, x);
            self.set_obj_ximage_height(n, t3);
            self.set_obj_ximage_depth(n, 0);
        } else if self.obj_ximage_height(n) == -1073741824 {
            let t4 = self.ext_xn_over_d(self.obj_ximage_width(n), y, x)
                - self.obj_ximage_depth(n);
            self.set_obj_ximage_height(n, t4);
        } else if self.obj_ximage_depth(n) == -1073741824 {
            self.set_obj_ximage_depth(n, 0);
        }
    }
    /// Scans PDF pagebox specification.
    ///
    /// §1559
    pub fn scan_pdf_box_spec(&mut self) -> i32 {
        let mut ret: i32 = 0;
        ret = 0;
        if self.scan_keyword(1787) {
            ret = self.pdf_box_spec_media;
        } else if self.scan_keyword(1788) {
            ret = self.pdf_box_spec_crop;
        } else if self.scan_keyword(1789) {
            ret = self.pdf_box_spec_bleed;
        } else if self.scan_keyword(1790) {
            ret = self.pdf_box_spec_trim;
        } else if self.scan_keyword(1791) {
            ret = self.pdf_box_spec_art;
        }
        ret
    }
    /// Scans rule spec to `alt_rule`.
    ///
    /// §1559
    pub fn scan_alt_rule(&mut self) {
        if self.alt_rule == 0 {
            self.alt_rule = self.new_rule();
        }
        self.set_width(self.alt_rule, -1073741824);
        self.set_height(self.alt_rule, -1073741824);
        self.set_depth(self.alt_rule, -1073741824);
        'l21_loop: loop {
            if self.scan_keyword(825) {
                self.scan_dimen(false, false, false);
                self.set_width(self.alt_rule, self.cur_val);
                continue 'l21_loop;
            }
            if self.scan_keyword(826) {
                self.scan_dimen(false, false, false);
                self.set_height(self.alt_rule, self.cur_val);
                continue 'l21_loop;
            }
            if self.scan_keyword(827) {
                self.scan_dimen(false, false, false);
                self.set_depth(self.alt_rule, self.cur_val);
                continue 'l21_loop;
            }
            break 'l21_loop;
        };
    }
    /// §1559
    pub fn scan_image(&mut self) {
        let mut k: i32 = 0;
        let mut named: i32 = 0;
        let mut s: i32 = 0;
        let mut page: i32 = 0;
        let mut pagebox: i32 = 0;
        let mut colorspace: i32 = 0;
        self.pdf_ximage_count += 1;
        self.pdf_create_obj(9, self.pdf_ximage_count);
        k = self.obj_ptr;
        let t0 = self.pdf_get_mem(5);
        self.set_obj_aux(k, t0);
        self.scan_alt_rule();
        self.set_obj_ximage_width(k, self.width(self.alt_rule));
        self.set_obj_ximage_height(k, self.height(self.alt_rule));
        self.set_obj_ximage_depth(k, self.depth(self.alt_rule));
        if self.scan_keyword(1777) {
            self.scan_pdf_ext_toks();
            self.set_obj_ximage_attr(k, self.def_ref);
        } else {
            self.set_obj_ximage_attr(k, 0);
        };
        named = 0;
        if self.scan_keyword(1792) {
            self.scan_pdf_ext_toks();
            named = self.tokens_to_string(self.def_ref);
            self.delete_token_ref(self.def_ref);
        } else if self.scan_keyword(878) {
            self.scan_int();
            page = self.cur_val;
        } else {
            page = 1;
        };
        if self.scan_keyword(1793) {
            self.scan_int();
            colorspace = self.cur_val;
        } else {
            colorspace = 0;
        };
        pagebox = self.scan_pdf_box_spec();
        if pagebox == 0 {
            pagebox = self.pdf_pagebox();
        }
        self.scan_pdf_ext_toks();
        s = self.tokens_to_string(self.def_ref);
        self.delete_token_ref(self.def_ref);
        if self.pdf_option_always_use_pdfpagebox() != 0 {
            self.pdf_warning(1794, 1795, true, true);
            self.set_pdf_force_pagebox(self.pdf_option_always_use_pdfpagebox());
            self.set_pdf_option_always_use_pdfpagebox(0);
            self.warn_pdfpagebox = false;
        }
        if self.pdf_option_pdf_inclusion_errorlevel() != 0 {
            self.pdf_warning(1794, 1796, true, true);
            self.set_pdf_inclusion_errorlevel(
                self.pdf_option_pdf_inclusion_errorlevel(),
            );
            self.set_pdf_option_pdf_inclusion_errorlevel(0);
        }
        if self.pdf_force_pagebox() > 0 {
            if self.warn_pdfpagebox {
                self.pdf_warning(1794, 1797, true, true);
                self.warn_pdfpagebox = false;
            }
            pagebox = self.pdf_force_pagebox();
        }
        if pagebox == 0 {
            pagebox = self.pdf_box_spec_crop;
        }
        let t1 = self
            .read_image(
                s,
                page,
                named,
                colorspace,
                pagebox,
                self.pdf_major_version(),
                self.pdf_minor_version(),
                self.pdf_inclusion_errorlevel(),
            );
        self.set_obj_ximage_data(k, t1);
        if named != 0 {
            self.flush_str(named);
        }
        self.flush_str(s);
        self.scale_image(k);
        self.pdf_last_ximage = k;
        self.pdf_last_ximage_pages = self.image_pages(self.obj_ximage_data(k));
        self.pdf_last_ximage_colordepth = self
            .image_colordepth(self.obj_ximage_data(k));
    }
    /// Read an action specification.
    ///
    /// §1563
    pub fn scan_action(&mut self) -> i32 {
        let mut ret: i32 = 0;
        let mut p: i32 = 0;
        p = self.get_node(4);
        ret = p;
        self.set_pdf_action_file(p, 0);
        self.set_pdf_action_refcount(p, 0);
        if self.scan_keyword(1800) {
            self.set_type(p, 3);
        } else if self.scan_keyword(1801) {
            self.set_type(p, 1);
        } else if self.scan_keyword(1802) {
            self.set_type(p, 2);
        } else {
            self.pdf_error(1753, 1803);
        };
        if self.type_(p) == 3 {
            self.scan_pdf_ext_toks();
            self.set_pdf_action_user_tokens(p, self.def_ref);
            return ret;
        }
        self.set_subtype(p, 0);
        if self.scan_keyword(867) {
            self.scan_pdf_ext_toks();
            self.set_pdf_action_file(p, self.def_ref);
        }
        if self.scan_keyword(1804) {
            if self.type_(p) != 1 {
                self.pdf_error(1753, 1805);
            }
            if self.pdf_action_file(p) != 0 {
                self.scan_pdf_ext_toks();
                self.set_subtype(p, self.subtype(p) + 2);
                self.set_pdf_action_struct_id(p, self.def_ref);
            } else if self.scan_keyword(1806) {
                self.scan_pdf_ext_toks();
                self.set_subtype(p, self.subtype(p) + 2);
                self.set_pdf_action_struct_id(p, self.def_ref);
            } else if self.scan_keyword(1184) {
                self.scan_int();
                if self.cur_val <= 0 {
                    self.pdf_error(1753, 1807);
                }
                self.set_pdf_action_struct_id(p, self.cur_val);
            } else {
                self.pdf_error(1753, 1808);
            };
        } else {
            self.set_pdf_action_struct_id(p, 0);
        };
        if self.scan_keyword(878) {
            if self.type_(p) != 1 {
                self.pdf_error(1753, 1809);
            }
            self.set_type(p, 0);
            self.scan_int();
            if self.cur_val <= 0 {
                self.pdf_error(1753, 1810);
            }
            self.set_link(p, self.cur_val);
            self.scan_pdf_ext_toks();
            self.set_pdf_action_page_tokens(p, self.def_ref);
        } else if self.scan_keyword(1806) {
            self.scan_pdf_ext_toks();
            self.set_subtype(p, self.subtype(p) + 1);
            self.set_link(p, self.def_ref);
        } else if self.scan_keyword(1184) {
            if self.type_(p) == 1 && self.pdf_action_file(p) != 0 {
                self.pdf_error(1753, 1811);
            }
            self.scan_int();
            if self.cur_val <= 0 {
                self.pdf_error(1753, 1807);
            }
            self.set_link(p, self.cur_val);
        } else {
            self.pdf_error(1753, 1808);
        };
        if self.scan_keyword(1812) {
            self.set_pdf_action_new_window(p, 1);
            self.get_x_token();
            if self.cur_cmd != SPACER {
                self.back_input();
            }
        } else if self.scan_keyword(1813) {
            self.set_pdf_action_new_window(p, 2);
            self.get_x_token();
            if self.cur_cmd != SPACER {
                self.back_input();
            }
        } else {
            self.set_pdf_action_new_window(p, 0);
        };
        if self.pdf_action_new_window(p) > 0
            && (self.type_(p) != 1 && self.type_(p) != 0
                || self.pdf_action_file(p) == 0)
        {
            self.pdf_error(1753, 1814);
        }
        ret
    }
    /// Create a new whatsit node for annotation.
    ///
    /// §1563
    pub fn new_annot_whatsit(&mut self, mut w: i32, mut s: i32) {
        self.new_whatsit(w, s);
        self.scan_alt_rule();
        self.set_pdf_width(self.tail(), self.width(self.alt_rule));
        self.set_pdf_height(self.tail(), self.height(self.alt_rule));
        self.set_pdf_depth(self.tail(), self.depth(self.alt_rule));
        if w == 16 {
            if self.scan_keyword(1777) {
                self.scan_pdf_ext_toks();
                self.set_pdf_link_attr(self.tail(), self.def_ref);
            } else {
                self.set_pdf_link_attr(self.tail(), 0);
            };
        }
        if w == 20 || w == 21 {
            if self.scan_keyword(1777) {
                self.scan_pdf_ext_toks();
                self.set_pdf_thread_attr(self.tail(), self.def_ref);
            } else {
                self.set_pdf_thread_attr(self.tail(), 0);
            };
        }
    }
    /// Return number of outline entries in the same level with `p`.
    ///
    /// §1569
    pub fn outline_list_count(&mut self, mut p: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut k: i32 = 0;
        k = 1;
        while self.obj_outline_prev(p) != 0 {
            k += 1;
            p = self.obj_outline_prev(p);
        }
        ret = k;
        ret
    }
    /// §1573
    pub fn scan_thread_id(&mut self) {
        if self.scan_keyword(1184) {
            self.scan_int();
            if self.cur_val <= 0 {
                self.pdf_error(1753, 1807);
            }
            if self.cur_val > 268435455 {
                self.pdf_error(1753, 1021);
            }
            self.set_pdf_thread_id(self.tail(), self.cur_val);
            self.set_pdf_thread_named_id(self.tail(), 0);
        } else if self.scan_keyword(1806) {
            self.scan_pdf_ext_toks();
            self.set_pdf_thread_id(self.tail(), self.def_ref);
            self.set_pdf_thread_named_id(self.tail(), 1);
        } else {
            self.pdf_error(1753, 1808);
        };
    }
    /// §1580
    pub fn new_snap_node(&mut self, mut s: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut p: i32 = 0;
        self.scan_glue(GLUE_VAL);
        if self.width(self.cur_val) < 0 {
            self.pdf_error(1753, 1842);
        }
        p = self.get_node(3);
        self.set_type(p, WHATSIT_NODE);
        self.set_subtype(p, s);
        self.set_link(p, 0);
        self.set_snap_glue_ptr(p, self.cur_val);
        self.set_final_skip(p, 0);
        ret = p;
        ret
    }
    /// Concat `q` and `r` and returns the result tokens list.
    ///
    /// To implement primitives as `\pdfinfo`, `\pdfcatalog` or
    /// `\pdfnames` we need to concatenate tokens lists.
    ///
    /// §1584
    pub fn concat_tokens(&mut self, mut q: i32, mut r: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut p: i32 = 0;
        if q == 0 {
            ret = r;
            return ret;
        }
        p = q;
        while self.link(p) != 0 {
            p = self.link(p);
        }
        self.set_link(p, self.link(r));
        self.set_link(r, self.avail);
        self.avail = r;
        self.dyn_used -= 1;
        ret = q;
        ret
    }
    /// The following subroutines are about PDF-specific font issues.
    ///
    /// §1594
    pub fn pdf_include_chars(&mut self) {
        let mut s: i32 = 0;
        let mut k: i32 = 0;
        let mut f: i32 = 0;
        self.scan_font_ident();
        f = self.cur_val;
        if f == FONT_BASE {
            self.pdf_error(586, 862);
        }
        self.pdf_check_vf_cur_val();
        if !self.font_used[f as usize] {
            self.pdf_init_font(f);
        }
        self.scan_pdf_ext_toks();
        s = self.tokens_to_string(self.def_ref);
        self.delete_token_ref(self.def_ref);
        k = self.str_start[s as usize];
        while k < self.str_start[(s + 1) as usize] {
            self.pdf_mark_char(f, self.str_pool[k as usize] as i32);
            k += 1;
        }
        self.flush_str(s);
    }
    /// §1594
    pub fn glyph_to_unicode(&mut self) {
        let mut s1: i32 = 0;
        let mut s2: i32 = 0;
        self.scan_pdf_ext_toks();
        s1 = self.tokens_to_string(self.def_ref);
        self.delete_token_ref(self.def_ref);
        self.scan_pdf_ext_toks();
        s2 = self.tokens_to_string(self.def_ref);
        self.delete_token_ref(self.def_ref);
        self.def_tounicode(s1, s2);
        self.flush_str(s2);
        self.flush_str(s1);
    }
    /// The following function are needed for outputting article thread.
    ///
    /// §1607
    pub fn thread_title(&mut self, mut thread: i32) {
        self.pdf_print(1862);
        if self.obj_info(thread) < 0 {
            self.pdf_print(-self.obj_info(thread));
        } else {
            self.pdf_print_int(self.obj_info(thread));
        };
        self.pdf_print(41);
        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        ({
            if self.pdf_buf == 0 {
                &mut self.pdf_op_buf
            } else {
                &mut self.pdf_os_buf
            }
        })[self.pdf_ptr as usize] = 10;
        self.pdf_ptr += 1;
    }
    /// §1607
    pub fn pdf_fix_thread(&mut self, mut thread: i32) {
        let mut a: i32 = 0;
        self.pdf_warning(1802, 1863, true, false);
        if self.obj_info(thread) < 0 {
            self.print(1183);
            self.print(-self.obj_info(thread));
            self.print(125);
        } else {
            self.print(1184);
            self.print_int(self.obj_info(thread));
        };
        self.print(1185);
        self.print_ln();
        self.print_ln();
        self.pdf_new_dict(0, 0, 0);
        a = self.obj_ptr;
        self.pdf_indirect_ln(84, thread);
        self.pdf_indirect_ln(86, a);
        self.pdf_indirect_ln(78, a);
        self.pdf_indirect_ln(80, self.head_tab[0]);
        self.pdf_print(1864);
        self.pdf_print_bp(self.pdf_page_width());
        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        ({
            if self.pdf_buf == 0 {
                &mut self.pdf_op_buf
            } else {
                &mut self.pdf_os_buf
            }
        })[self.pdf_ptr as usize] = 32;
        self.pdf_ptr += 1;
        self.pdf_print_bp(self.pdf_page_height());
        self.pdf_print(93);
        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        ({
            if self.pdf_buf == 0 {
                &mut self.pdf_op_buf
            } else {
                &mut self.pdf_os_buf
            }
        })[self.pdf_ptr as usize] = 10;
        self.pdf_ptr += 1;
        self.pdf_end_dict();
        self.pdf_begin_dict(thread, 1);
        self.pdf_print(1865);
        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        ({
            if self.pdf_buf == 0 {
                &mut self.pdf_op_buf
            } else {
                &mut self.pdf_os_buf
            }
        })[self.pdf_ptr as usize] = 10;
        self.pdf_ptr += 1;
        self.thread_title(thread);
        self.pdf_print(1011);
        if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_os_get_os_buf(1);
        } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
            self.overflow(994, PDF_OP_BUF_SIZE);
        } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
            self.pdf_flush();
        }
        ({
            if self.pdf_buf == 0 {
                &mut self.pdf_op_buf
            } else {
                &mut self.pdf_os_buf
            }
        })[self.pdf_ptr as usize] = 10;
        self.pdf_ptr += 1;
        self.pdf_indirect_ln(70, a);
        self.pdf_end_dict();
    }
    /// §1607
    pub fn out_thread(&mut self, mut thread: i32) {
        let mut a: i32 = 0;
        let mut b: i32 = 0;
        let mut last_attr: i32 = 0;
        if self.obj_aux(thread) == 0 {
            self.pdf_fix_thread(thread);
            return;
        }
        self.pdf_begin_dict(thread, 1);
        a = self.obj_aux(thread);
        b = a;
        last_attr = 0;
        loop {
            if self.obj_bead_attr(a) != 0 {
                last_attr = self.obj_bead_attr(a);
            }
            a = self.obj_bead_next(a);
            if a == b {
                break;
            }
        };
        if last_attr != 0 {
            self.pdf_print(last_attr);
            if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_os_get_os_buf(1);
            } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                self.overflow(994, PDF_OP_BUF_SIZE);
            } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_flush();
            }
            ({
                if self.pdf_buf == 0 {
                    &mut self.pdf_op_buf
                } else {
                    &mut self.pdf_os_buf
                }
            })[self.pdf_ptr as usize] = 10;
            self.pdf_ptr += 1;
        } else {
            self.pdf_print(1865);
            if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_os_get_os_buf(1);
            } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                self.overflow(994, PDF_OP_BUF_SIZE);
            } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_flush();
            }
            ({
                if self.pdf_buf == 0 {
                    &mut self.pdf_op_buf
                } else {
                    &mut self.pdf_os_buf
                }
            })[self.pdf_ptr as usize] = 10;
            self.pdf_ptr += 1;
            self.thread_title(thread);
            self.pdf_print(1011);
            if self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_os_get_os_buf(1);
            } else if !self.pdf_os_mode && 1 > self.pdf_buf_size {
                self.overflow(994, PDF_OP_BUF_SIZE);
            } else if !self.pdf_os_mode && 1 + self.pdf_ptr > self.pdf_buf_size {
                self.pdf_flush();
            }
            ({
                if self.pdf_buf == 0 {
                    &mut self.pdf_op_buf
                } else {
                    &mut self.pdf_os_buf
                }
            })[self.pdf_ptr as usize] = 10;
            self.pdf_ptr += 1;
        };
        self.pdf_indirect_ln(70, a);
        self.pdf_end_dict();
        loop {
            self.pdf_begin_dict(a, 1);
            if a == b {
                self.pdf_indirect_ln(84, thread);
            }
            self.pdf_indirect_ln(86, self.obj_bead_prev(a));
            self.pdf_indirect_ln(78, self.obj_bead_next(a));
            self.pdf_indirect_ln(80, self.obj_bead_page(a));
            self.pdf_indirect_ln(82, self.obj_bead_rect(a));
            self.pdf_end_dict();
            a = self.obj_bead_next(a);
            if a == b {
                break;
            }
        };
    }
    /// §1535
    pub fn do_extension(&mut self) {
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        match self.cur_chr {
            OPEN_NODE => {
                self.new_write_whatsit(OPEN_NODE_SIZE);
                self.scan_optional_equals();
                self.scan_file_name();
                self.set_open_name(self.tail(), self.cur_name);
                self.set_open_area(self.tail(), self.cur_area);
                self.set_open_ext(self.tail(), self.cur_ext);
            }
            WRITE_NODE => {
                k = self.cur_cs;
                self.new_write_whatsit(WRITE_NODE_SIZE);
                self.cur_cs = k;
                p = self.scan_toks(false, false);
                self.set_write_tokens(self.tail(), self.def_ref);
            }
            CLOSE_NODE => {
                self.new_write_whatsit(WRITE_NODE_SIZE);
                self.set_write_tokens(self.tail(), 0);
            }
            SPECIAL_NODE => {
                if self.scan_keyword(1465) {
                    self.new_whatsit(4, WRITE_NODE_SIZE);
                    self.set_write_stream(self.tail(), 0);
                    p = self.scan_toks(false, false);
                    self.set_write_tokens(self.tail(), self.def_ref);
                } else {
                    self.new_whatsit(SPECIAL_NODE, WRITE_NODE_SIZE);
                    self.set_write_stream(self.tail(), 0);
                    p = self.scan_toks(false, true);
                    self.set_write_tokens(self.tail(), self.def_ref);
                };
            }
            IMMEDIATE_CODE => {
                self.get_x_token();
                if self.cur_cmd == EXTENSION {
                    if self.cur_chr <= CLOSE_NODE {
                        p = self.tail();
                        self.do_extension();
                        self.out_what(self.tail());
                        self.flush_node_list(self.tail());
                        self.set_tail(p);
                        self.set_link(p, 0);
                    } else {
                        match self.cur_chr {
                            9 => {
                                self.do_extension();
                                if self.obj_aux(self.pdf_last_obj) == 0 {
                                    self.pdf_error(1753, 1901);
                                }
                                self.pdf_write_obj(self.pdf_last_obj);
                            }
                            11 => {
                                self.do_extension();
                                self.pdf_cur_form = self.pdf_last_xform;
                                self.pdf_ship_out(
                                    self.obj_xform_box(self.pdf_last_xform),
                                    false,
                                );
                            }
                            13 => {
                                self.do_extension();
                                self.pdf_write_image(self.pdf_last_ximage);
                            }
                            _ => {
                                self.back_input();
                            }
                        };
                    };
                } else {
                    self.back_input();
                };
            }
            SET_LANGUAGE_CODE => {
                if (self.mode()).abs() != HMODE {
                    self.report_illegal_case();
                } else {
                    self.new_whatsit(LANGUAGE_NODE, SMALL_NODE_SIZE);
                    self.scan_int();
                    if self.cur_val <= 0 {
                        self.set_clang(0);
                    } else if self.cur_val > 255 {
                        self.set_clang(0);
                    } else {
                        self.set_clang(self.cur_val);
                    };
                    self.set_what_lang(self.tail(), self.clang());
                    let t0 = self.norm_min(self.left_hyphen_min());
                    self.set_what_lhm(self.tail(), t0);
                    let t1 = self.norm_min(self.right_hyphen_min());
                    self.set_what_rhm(self.tail(), t1);
                };
            }
            15 => {
                self.check_pdfoutput(1815, true);
                if self.scan_keyword(1774) {
                    self.pdf_last_annot = self.pdf_new_objnum();
                    self.get_x_token();
                    if self.cur_cmd != SPACER {
                        self.back_input();
                    }
                } else {
                    if self.scan_keyword(1775) {
                        self.scan_int();
                        k = self.cur_val;
                        if k <= 0 || k > self.obj_ptr || self.obj_aux(k) != 0 {
                            self.pdf_error(1753, 1816);
                        }
                    } else {
                        k = self.pdf_new_objnum();
                    };
                    self.new_annot_whatsit(15, 7);
                    self.set_pdf_annot_objnum(self.tail(), k);
                    self.scan_pdf_ext_toks();
                    self.set_pdf_annot_data(self.tail(), self.def_ref);
                    self.pdf_last_annot = k;
                };
            }
            25 => {
                self.check_pdfoutput(1846, false);
                self.scan_pdf_ext_toks();
                if self.pdf_output() > 0 {
                    self.pdf_catalog_toks = self
                        .concat_tokens(self.pdf_catalog_toks, self.def_ref);
                }
                if self.scan_keyword(1847) {
                    if self.pdf_catalog_openaction != 0 {
                        self.pdf_error(1753, 1848);
                    } else {
                        p = self.scan_action();
                        self.pdf_new_obj(0, 0, 1);
                        if self.pdf_output() > 0 {
                            self.pdf_catalog_openaction = self.obj_ptr;
                        }
                        self.write_action(p);
                        self.pdf_end_obj();
                        if self.pdf_action_refcount(p) == 0 {
                            if self.type_(p) == 3 {
                                self.delete_token_ref(self.pdf_action_user_tokens(p));
                            } else {
                                if self.pdf_action_file(p) != 0 {
                                    self.delete_token_ref(self.pdf_action_file(p));
                                }
                                if self.type_(p) == 0 {
                                    self.delete_token_ref(self.pdf_action_page_tokens(p));
                                } else if ((self.subtype(p) != 0) && (1 != 0)) as i32 == 1 {
                                    self.delete_token_ref(self.link(p));
                                }
                                if ((self.subtype(p) != 0) && (2 != 0)) as i32 == 2 {
                                    self.delete_token_ref(self.pdf_action_struct_id(p));
                                }
                            };
                            self.free_node(p, 4);
                        } else {
                            self.set_pdf_action_refcount(
                                p,
                                self.pdf_action_refcount(p) - 1,
                            );
                        };
                    };
                }
            }
            19 => {
                self.check_pdfoutput(1824, true);
                q = self.tail();
                self.new_whatsit(19, 7);
                if self.scan_keyword(1804) {
                    self.scan_int();
                    if self.cur_val <= 0 {
                        self.pdf_error(1753, 1825);
                    }
                    self.set_pdf_dest_objnum(self.tail(), self.cur_val);
                    j = 6;
                } else {
                    self.set_pdf_dest_objnum(self.tail(), 0);
                    j = 5;
                };
                if self.scan_keyword(1184) {
                    self.scan_int();
                    if self.cur_val <= 0 {
                        self.pdf_error(1753, 1807);
                    }
                    if self.cur_val > 268435455 {
                        self.pdf_error(1753, 1021);
                    }
                    self.set_pdf_dest_id(self.tail(), self.cur_val);
                    self.set_pdf_dest_named_id(self.tail(), 0);
                } else if self.scan_keyword(1806) {
                    self.scan_pdf_ext_toks();
                    self.set_pdf_dest_id(self.tail(), self.def_ref);
                    self.set_pdf_dest_named_id(self.tail(), 1);
                } else {
                    self.pdf_error(1753, 1808);
                };
                if self.scan_keyword(1826) {
                    self.set_pdf_dest_type(self.tail(), 0);
                    if self.scan_keyword(1827) {
                        self.scan_int();
                        if self.cur_val > 268435455 {
                            self.pdf_error(1753, 1021);
                        }
                        self.set_pdf_dest_xyz_zoom(self.tail(), self.cur_val);
                    } else {
                        self.set_pdf_dest_xyz_zoom(self.tail(), 0);
                    };
                } else if self.scan_keyword(1828) {
                    self.set_pdf_dest_type(self.tail(), 5);
                } else if self.scan_keyword(1829) {
                    self.set_pdf_dest_type(self.tail(), 6);
                } else if self.scan_keyword(1830) {
                    self.set_pdf_dest_type(self.tail(), 4);
                } else if self.scan_keyword(1831) {
                    self.set_pdf_dest_type(self.tail(), 2);
                } else if self.scan_keyword(1832) {
                    self.set_pdf_dest_type(self.tail(), 3);
                } else if self.scan_keyword(1833) {
                    self.set_pdf_dest_type(self.tail(), 7);
                } else if self.scan_keyword(1834) {
                    self.set_pdf_dest_type(self.tail(), 1);
                } else {
                    self.pdf_error(1753, 1835);
                };
                self.get_x_token();
                if self.cur_cmd != SPACER {
                    self.back_input();
                }
                if self.pdf_dest_type(self.tail()) == 7 {
                    self.scan_alt_rule();
                    self.set_pdf_width(self.tail(), self.width(self.alt_rule));
                    self.set_pdf_height(self.tail(), self.height(self.alt_rule));
                    self.set_pdf_depth(self.tail(), self.depth(self.alt_rule));
                }
                if self.pdf_dest_named_id(self.tail()) != 0 {
                    i = self.tokens_to_string(self.pdf_dest_id(self.tail()));
                    k = self.find_obj(j, i, true);
                    self.flush_str(i);
                } else {
                    k = self.find_obj(j, self.pdf_dest_id(self.tail()), false);
                };
                if k != 0 && self.obj_aux(k) != 0 {
                    self.warn_dest_dup(
                        self.pdf_dest_id(self.tail()),
                        self.pdf_dest_named_id(self.tail()),
                        1836,
                        1837,
                    );
                    self.flush_node_list(self.tail());
                    self.set_tail(q);
                    self.set_link(q, 0);
                }
            }
            17 => {
                self.check_pdfoutput(1819, true);
                if (self.mode()).abs() == VMODE {
                    self.pdf_error(1753, 1820);
                }
                self.new_whatsit(17, SMALL_NODE_SIZE);
            }
            22 => {
                self.check_pdfoutput(1840, true);
                self.new_whatsit(22, SMALL_NODE_SIZE);
            }
            27 => {
                self.check_pdfoutput(1191, true);
                self.scan_font_ident();
                k = self.cur_val;
                if k == FONT_BASE {
                    self.pdf_error(586, 862);
                }
                self.scan_pdf_ext_toks();
                self.pdf_font_attr[k as usize] = self.tokens_to_string(self.def_ref);
            }
            34 => {
                self.read_expand_font();
            }
            28 => {
                self.check_pdfoutput(1852, true);
                self.pdf_include_chars();
            }
            24 => {
                self.check_pdfoutput(1845, false);
                self.scan_pdf_ext_toks();
                if self.pdf_output() > 0 {
                    self.pdf_info_toks = self
                        .concat_tokens(self.pdf_info_toks, self.def_ref);
                }
            }
            7 => {
                self.check_pdfoutput(1756, true);
                if self.scan_keyword(1465) {
                    k = 8;
                } else {
                    k = 7;
                };
                self.new_whatsit(k, WRITE_NODE_SIZE);
                if self.scan_keyword(879) {
                    self.set_pdf_literal_mode(self.tail(), 2);
                } else if self.scan_keyword(878) {
                    self.set_pdf_literal_mode(self.tail(), 1);
                } else {
                    self.set_pdf_literal_mode(self.tail(), 0);
                };
                if k == 7 {
                    self.scan_pdf_ext_toks();
                } else {
                    self.scan_pdf_ext_late_toks();
                };
                self.set_pdf_literal_data(self.tail(), self.def_ref);
            }
            40 => {
                self.check_pdfoutput(1757, true);
                self.scan_int();
                if self.cur_val >= self.colorstackused() {
                    if self.interaction == ERROR_STOP_MODE {}
                    self.print_nl(264);
                    self.print(1758);
                    self.print_int(self.cur_val);
                    self.help_ptr = 3;
                    self.help_line[2] = 1759;
                    self.help_line[1] = 1760;
                    self.help_line[0] = 1761;
                    self.error();
                    self.cur_val = 0;
                }
                if self.cur_val < 0 {
                    if self.interaction == ERROR_STOP_MODE {}
                    self.print_nl(264);
                    self.print(1762);
                    self.help_ptr = 2;
                    self.help_line[1] = 1760;
                    self.help_line[0] = 1761;
                    self.error();
                    self.cur_val = 0;
                }
                if self.scan_keyword(1763) {
                    i = 0;
                    j = 3;
                } else if self.scan_keyword(1764) {
                    i = 1;
                    j = 3;
                } else if self.scan_keyword(1765) {
                    i = 2;
                    j = 2;
                } else if self.scan_keyword(1766) {
                    i = 3;
                    j = 2;
                } else {
                    i = -1;
                };
                if i >= 0 {
                    self.new_whatsit(40, j);
                    self.set_pdf_colorstack_stack(self.tail(), self.cur_val);
                    self.set_pdf_colorstack_cmd(self.tail(), i);
                    if i <= 1 {
                        self.scan_pdf_ext_toks();
                        self.set_pdf_colorstack_data(self.tail(), self.def_ref);
                    }
                } else {
                    if self.interaction == ERROR_STOP_MODE {}
                    self.print_nl(264);
                    self.print(1767);
                    self.help_ptr = 3;
                    self.help_line[2] = 1768;
                    self.help_line[1] = 1769;
                    self.help_line[0] = 1770;
                    self.error();
                };
            }
            41 => {
                self.check_pdfoutput(1122, true);
                self.new_whatsit(41, 2);
                self.scan_pdf_ext_toks();
                self.set_pdf_setmatrix_data(self.tail(), self.def_ref);
            }
            42 => {
                self.check_pdfoutput(1771, true);
                self.new_whatsit(42, 2);
            }
            43 => {
                self.check_pdfoutput(1772, true);
                self.new_whatsit(43, 2);
            }
            29 => {
                self.check_pdfoutput(1853, true);
                self.scan_pdf_ext_toks();
                self.pdfmapfile(self.def_ref);
                self.delete_token_ref(self.def_ref);
            }
            30 => {
                self.check_pdfoutput(1854, true);
                self.scan_pdf_ext_toks();
                self.pdfmapline(self.def_ref);
                self.delete_token_ref(self.def_ref);
            }
            26 => {
                self.check_pdfoutput(1849, true);
                self.scan_pdf_ext_toks();
                self.pdf_names_toks = self
                    .concat_tokens(self.pdf_names_toks, self.def_ref);
            }
            9 => {
                self.check_pdfoutput(1773, true);
                if self.scan_keyword(1774) {
                    self.get_x_token();
                    if self.cur_cmd != SPACER {
                        self.back_input();
                    }
                    self.pdf_obj_count += 1;
                    self.pdf_create_obj(7, self.pdf_obj_count);
                    self.pdf_last_obj = self.obj_ptr;
                } else {
                    k = -1;
                    if self.scan_keyword(1775) {
                        self.scan_int();
                        k = self.cur_val;
                        if k <= 0 || k > self.obj_ptr || self.obj_aux(k) != 0 {
                            self.pdf_warning(1773, 1776, true, true);
                            self.pdf_retval = -1;
                            k = -1;
                        }
                    }
                    if k < 0 {
                        self.pdf_obj_count += 1;
                        self.pdf_create_obj(7, self.pdf_obj_count);
                        k = self.obj_ptr;
                    }
                    let t2 = self.pdf_get_mem(4);
                    self.set_obj_aux(k, t2);
                    if self.scan_keyword(1012) {
                        self.set_obj_obj_is_stream(k, 1);
                        if self.scan_keyword(1777) {
                            self.scan_pdf_ext_toks();
                            self.set_obj_obj_stream_attr(k, self.def_ref);
                        } else {
                            self.set_obj_obj_stream_attr(k, 0);
                        };
                    } else {
                        self.set_obj_obj_is_stream(k, 0);
                    };
                    if self.scan_keyword(867) {
                        self.set_obj_obj_is_file(k, 1);
                    } else {
                        self.set_obj_obj_is_file(k, 0);
                    };
                    self.scan_pdf_ext_toks();
                    self.set_obj_obj_data(k, self.def_ref);
                    self.pdf_last_obj = k;
                };
            }
            18 => {
                self.check_pdfoutput(1821, true);
                if self.scan_keyword(1777) {
                    self.scan_pdf_ext_toks();
                    r = self.def_ref;
                } else {
                    r = 0;
                };
                p = self.scan_action();
                if self.scan_keyword(529) {
                    self.scan_int();
                    i = self.cur_val;
                } else {
                    i = 0;
                };
                self.scan_pdf_ext_toks();
                q = self.def_ref;
                self.pdf_new_obj(0, 0, 1);
                j = self.obj_ptr;
                self.write_action(p);
                self.pdf_end_obj();
                if self.pdf_action_refcount(p) == 0 {
                    if self.type_(p) == 3 {
                        self.delete_token_ref(self.pdf_action_user_tokens(p));
                    } else {
                        if self.pdf_action_file(p) != 0 {
                            self.delete_token_ref(self.pdf_action_file(p));
                        }
                        if self.type_(p) == 0 {
                            self.delete_token_ref(self.pdf_action_page_tokens(p));
                        } else if ((self.subtype(p) != 0) && (1 != 0)) as i32 == 1 {
                            self.delete_token_ref(self.link(p));
                        }
                        if ((self.subtype(p) != 0) && (2 != 0)) as i32 == 2 {
                            self.delete_token_ref(self.pdf_action_struct_id(p));
                        }
                    };
                    self.free_node(p, 4);
                } else {
                    self.set_pdf_action_refcount(p, self.pdf_action_refcount(p) - 1);
                };
                self.pdf_create_obj(4, 0);
                k = self.obj_ptr;
                let t3 = self.pdf_get_mem(8);
                self.set_obj_aux(k, t3);
                self.set_obj_outline_action_objnum(k, j);
                self.set_obj_info(k, i);
                self.pdf_new_obj(0, 0, 1);
                let t4 = self.tokens_to_string(q);
                self.pdf_print_str_ln(t4);
                self.flush_str(self.last_tokens_string);
                self.delete_token_ref(q);
                self.pdf_end_obj();
                self.set_obj_outline_title(k, self.obj_ptr);
                self.set_obj_outline_prev(k, 0);
                self.set_obj_outline_next(k, 0);
                self.set_obj_outline_first(k, 0);
                self.set_obj_outline_last(k, 0);
                self.set_obj_outline_parent(k, self.pdf_parent_outline);
                self.set_obj_outline_attr(k, r);
                if self.pdf_first_outline == 0 {
                    self.pdf_first_outline = k;
                }
                if self.pdf_last_outline == 0 {
                    if self.pdf_parent_outline != 0 {
                        self.set_obj_outline_first(self.pdf_parent_outline, k);
                    }
                } else {
                    self.set_obj_outline_next(self.pdf_last_outline, k);
                    self.set_obj_outline_prev(k, self.pdf_last_outline);
                };
                self.pdf_last_outline = k;
                if self.obj_info(k) != 0 {
                    self.pdf_parent_outline = k;
                    self.pdf_last_outline = 0;
                } else if self.pdf_parent_outline != 0
                    && self.outline_list_count(k)
                        == (self.obj_info(self.pdf_parent_outline)).abs()
                {
                    j = self.pdf_last_outline;
                    loop {
                        self.set_obj_outline_last(self.pdf_parent_outline, j);
                        j = self.pdf_parent_outline;
                        self.pdf_parent_outline = self
                            .obj_outline_parent(self.pdf_parent_outline);
                        if self.pdf_parent_outline == 0
                            || self.outline_list_count(j)
                                < (self.obj_info(self.pdf_parent_outline)).abs()
                        {
                            break;
                        }
                    };
                    if self.pdf_parent_outline == 0 {
                        self.pdf_last_outline = self.pdf_first_outline;
                    } else {
                        self.pdf_last_outline = self
                            .obj_outline_first(self.pdf_parent_outline);
                    };
                    while self.obj_outline_next(self.pdf_last_outline) != 0 {
                        self.pdf_last_outline = self
                            .obj_outline_next(self.pdf_last_outline);
                    }
                }
            }
            10 => {
                self.check_pdfoutput(1779, true);
                self.scan_int();
                self.pdf_check_obj(7, self.cur_val);
                self.new_whatsit(10, 2);
                self.set_pdf_obj_objnum(self.tail(), self.cur_val);
            }
            12 => {
                self.check_pdfoutput(1783, true);
                self.scan_int();
                self.pdf_check_obj(8, self.cur_val);
                self.new_whatsit(12, 5);
                self.set_pdf_xform_objnum(self.tail(), self.cur_val);
                self.set_pdf_width(self.tail(), self.obj_xform_width(self.cur_val));
                self.set_pdf_height(
                    self.tail(),
                    self.obj_xform_height(self.cur_val),
                );
                self.set_pdf_depth(self.tail(), self.obj_xform_depth(self.cur_val));
            }
            14 => {
                self.check_pdfoutput(1799, true);
                self.scan_int();
                self.pdf_check_obj(9, self.cur_val);
                self.new_whatsit(14, 5);
                self.set_pdf_ximage_objnum(self.tail(), self.cur_val);
                self.set_pdf_width(self.tail(), self.obj_ximage_width(self.cur_val));
                self.set_pdf_height(
                    self.tail(),
                    self.obj_ximage_height(self.cur_val),
                );
                self.set_pdf_depth(self.tail(), self.obj_ximage_depth(self.cur_val));
            }
            23 => {
                self.new_whatsit(23, SMALL_NODE_SIZE);
            }
            36 => {
                self.check_pdfoutput(1841, true);
                self.new_whatsit(36, SMALL_NODE_SIZE);
            }
            38 => {
                self.check_pdfoutput(1844, true);
                self.new_whatsit(38, SMALL_NODE_SIZE);
                self.scan_int();
                let t5 = self.fix_int(self.cur_val, 0, 1000);
                self.set_snapy_comp_ratio(self.tail(), t5);
            }
            37 => {
                self.check_pdfoutput(1843, true);
                self.prev_tail = self.tail();
                let t6 = self.new_snap_node(37);
                self.set_link(self.tail(), t6);
                self.set_tail(self.link(self.tail()));
            }
            16 => {
                self.check_pdfoutput(1817, true);
                if (self.mode()).abs() == VMODE {
                    self.pdf_error(1753, 1818);
                }
                k = self.pdf_new_objnum();
                self.new_annot_whatsit(16, 7);
                let t7 = self.scan_action();
                self.set_pdf_link_action(self.tail(), t7);
                self.set_pdf_link_objnum(self.tail(), k);
                self.pdf_last_link = k;
            }
            21 => {
                self.check_pdfoutput(1839, true);
                self.new_annot_whatsit(21, 7);
                self.scan_thread_id();
            }
            20 => {
                self.check_pdfoutput(1838, true);
                self.new_annot_whatsit(20, 7);
                self.scan_thread_id();
            }
            31 => {
                self.check_pdfoutput(1850, false);
                self.scan_pdf_ext_toks();
                if self.pdf_output() > 0 {
                    self.pdf_trailer_toks = self
                        .concat_tokens(self.pdf_trailer_toks, self.def_ref);
                }
            }
            32 => {
                self.check_pdfoutput(1851, false);
                self.scan_pdf_ext_toks();
                if self.pdf_output() > 0 {
                    self.pdf_trailer_id_toks = self
                        .concat_tokens(self.pdf_trailer_id_toks, self.def_ref);
                }
            }
            11 => {
                self.check_pdfoutput(1780, true);
                self.pdf_xform_count += 1;
                self.pdf_create_obj(8, self.pdf_xform_count);
                k = self.obj_ptr;
                let t8 = self.pdf_get_mem(6);
                self.set_obj_aux(k, t8);
                if self.scan_keyword(1777) {
                    self.scan_pdf_ext_toks();
                    self.set_obj_xform_attr(k, self.def_ref);
                } else {
                    self.set_obj_xform_attr(k, 0);
                };
                if self.scan_keyword(1781) {
                    self.scan_pdf_ext_toks();
                    self.set_obj_xform_resources(k, self.def_ref);
                } else {
                    self.set_obj_xform_resources(k, 0);
                };
                self.scan_register_num();
                if self.cur_val < 256 {
                    p = self.box_(self.cur_val);
                } else {
                    self.find_sa_element(4, self.cur_val, false);
                    if self.cur_ptr == 0 {
                        p = 0;
                    } else {
                        p = self.sa_ptr(self.cur_ptr);
                    };
                };
                if p == 0 {
                    self.pdf_error(1753, 1782);
                }
                self.set_obj_xform_width(k, self.width(p));
                self.set_obj_xform_height(k, self.height(p));
                self.set_obj_xform_depth(k, self.depth(p));
                self.set_obj_xform_box(k, p);
                if self.cur_val < 256 {
                    self.set_box(self.cur_val, 0);
                } else {
                    self.find_sa_element(4, self.cur_val, false);
                    if self.cur_ptr != 0 {
                        self.set_sa_ptr(self.cur_ptr, 0);
                        self.set_sa_ref(self.cur_ptr, self.sa_ref(self.cur_ptr) + 1);
                        self.delete_sa_ref(self.cur_ptr);
                    }
                };
                self.pdf_last_xform = k;
            }
            13 => {
                self.check_pdfoutput(1798, true);
                self.check_pdfversion();
                self.scan_image();
            }
            33 => {
                let mut t9 = take(&mut self.epochseconds);
                let mut t10 = take(&mut self.microseconds);
                let r11 = self.seconds_and_micros(&mut t9, &mut t10);
                self.epochseconds = t9;
                self.microseconds = t10;
                r11;
            }
            35 => {
                self.scan_int();
                if self.cur_val < 0 {
                    self.cur_val = -self.cur_val;
                }
                self.random_seed = self.cur_val;
                self.init_randoms(self.random_seed);
            }
            39 => {
                self.glyph_to_unicode();
            }
            44 => {
                self.check_pdfoutput(1855, true);
                self.scan_font_ident();
                k = self.cur_val;
                if k == FONT_BASE {
                    self.pdf_error(586, 862);
                }
                self.pdf_font_nobuiltin_tounicode[k as usize] = true;
            }
            45 => {
                self.check_pdfoutput(1856, true);
                self.new_whatsit(45, SMALL_NODE_SIZE);
            }
            46 => {
                self.check_pdfoutput(1857, true);
                self.new_whatsit(46, SMALL_NODE_SIZE);
            }
            47 => {
                self.check_pdfoutput(1858, true);
                self.new_whatsit(47, SMALL_NODE_SIZE);
            }
            48 => {
                self.check_pdfoutput(1859, true);
                self.new_whatsit(48, SMALL_NODE_SIZE);
            }
            49 => {
                self.check_pdfoutput(1860, true);
                self.new_whatsit(49, SMALL_NODE_SIZE);
            }
            50 => {
                self.check_pdfoutput(1861, true);
                self.scan_pdf_ext_toks();
                self.pdf_space_font_name = self.tokens_to_string(self.def_ref);
                self.delete_token_ref(self.def_ref);
            }
            _ => {
                self.confusion(1753);
            }
        };
    }
    /// The `\language` extension is somewhat different.
    /// We need a subroutine that comes into play when a character of
    /// a non-`clang` language is being appended to the current paragraph.
    ///
    /// §1631
    pub fn fix_language(&mut self) {
        let mut l: i32 = 0;
        if self.language() <= 0 {
            l = 0;
        } else if self.language() > 255 {
            l = 0;
        } else {
            l = self.language();
        };
        if l != self.clang() {
            self.new_whatsit(LANGUAGE_NODE, SMALL_NODE_SIZE);
            self.set_what_lang(self.tail(), l);
            self.set_clang(l);
            let t0 = self.norm_min(self.left_hyphen_min());
            self.set_what_lhm(self.tail(), t0);
            let t1 = self.norm_min(self.right_hyphen_min());
            self.set_what_rhm(self.tail(), t1);
        }
    }
}
