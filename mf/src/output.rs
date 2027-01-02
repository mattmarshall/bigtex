//! Shipping characters out.
//!
//! Methods of [`Mf`]:
//!
//! - [`init_gf`](crate::Mf::init_gf): Here is a routine that gets a `GF` file off to a good start.
//! - [`ship_out`](crate::Mf::ship_out): With those preliminaries out of the way, `ship_out` is not especially difficult.
//! - [`do_special`](crate::Mf::do_special)
//!
//! # Shipping characters out
//!
//! Part 47 of the book, §1149 to §1182.
//!
//! ## §1149
//!
//! The [`ship_out`] procedure, to be described below, is given a pointer to
//! an edge structure. Its mission is to describe the positive pixels
//! in `GF` form, outputting a “character” to [`gf_file`].
//!
//! Several global variables hold information about the font file as a whole: [`gf_min_m`], [`gf_max_m`], [`gf_min_n`], and [`gf_max_n`] are the minimum and
//! maximum `GF` coordinates output so far; [`gf_prev_ptr`] is the byte number
//! following the preamble or the last [`eoc`] command in the output;
//! [`total_chars`] is the total number of characters (i.e., `boc..eoc` segments)
//! shipped out.  There’s also an array, [`char_ptr`], containing the starting
//! positions of each character in the file, as required for the postamble. If
//! character code `c` has not yet been output, `char_ptr[c]=-1`.
//!
//! ## §1151
//!
//! The `GF` bytes are output to a buffer instead of being sent
//! byte-by-byte to [`gf_file`], because this tends to save a lot of
//! subroutine-call overhead. METAFONT uses the same conventions for [`gf_file`]
//! as TeX uses for its `dvi_file`; hence if system-dependent
//! changes are needed, they should probably be the same for both programs.
//!
//! The output buffer is divided into two parts of equal size; the bytes found
//! in `gf_buf[0..half_buf-1]` constitute the first half, and those in
//! `gf_buf[half_buf..gf_buf_size-1]` constitute the second. The global
//! variable [`gf_ptr`] points to the position that will receive the next
//! output byte. When [`gf_ptr`] reaches [`gf_limit`], which is always equal
//! to one of the two values [`half_buf`] or [`gf_buf_size`], the half buffer that
//! is about to be invaded next is sent to the output and [`gf_limit`] is
//! changed to its other value. Thus, there is always at least a half buffer’s
//! worth of information present, except at the very beginning of the job.
//!
//! Bytes of the `GF` file are numbered sequentially starting with 0;
//! the next byte to be generated will be number `gf_offset+gf_ptr`.
//!
//! ## §1152
//!
//! Some systems may find it more efficient to make [`gf_buf`] a `packed`
//! array, since output of four bytes at once may be facilitated.
//!
//! ## §1153
//!
//! Initially the buffer is all in one piece; we will output half of it only
//! after it first fills up.
//!
//! ## §1156
//!
//! Here is how we clean out the buffer when METAFONT is all through; [`gf_ptr`]
//! will be a multiple of 4.
//!
//! ## §1162
//!
//! Two of the parameters to [`gf_boc`] are global.
//!
//! ## §1169
//!
//! In this loop, `prev_w` represents the weight at column `prev_m`, which is
//! the most recent column reflected in the output so far; `w` represents the
//! weight at column `m`, which is the most recent column in the edge data.
//! Several edges might cancel at the same column position, so we need to
//! look ahead to column `mm` before actually outputting anything.
//!
//! ## §1175
//!
//! Now that we’ve finished [`ship_out`], let’s look at the other commands
//! by which a user can send things to the `GF` file.
//!
//! ## §1182
//!
//! At the end of the program we must finish things off by writing the postamble.
//! The `TFM` information should have been computed first.
//!
//! An integer variable `k` and a [`scaled`] variable `x` will be declared for
//! use by this routine.
//!
//! [`char_ptr`]: field@crate::output::GfWriter::char_ptr
//! [`eoc`]: crate::output::format::EOC
//! [`gf_boc`]: crate::output::GfWriter::gf_boc
//! [`gf_buf`]: field@crate::output::GfWriter::gf_buf
//! [`gf_buf_size`]: crate::config::GF_BUF_SIZE
//! [`gf_file`]: field@crate::input::names::FileNames::gf_file
//! [`gf_limit`]: field@crate::output::GfWriter::gf_limit
//! [`gf_max_m`]: field@crate::output::GfWriter::gf_max_m
//! [`gf_max_n`]: field@crate::output::GfWriter::gf_max_n
//! [`gf_min_m`]: field@crate::output::GfWriter::gf_min_m
//! [`gf_min_n`]: field@crate::output::GfWriter::gf_min_n
//! [`gf_prev_ptr`]: field@crate::output::GfWriter::gf_prev_ptr
//! [`gf_ptr`]: field@crate::output::GfWriter::gf_ptr
//! [`half_buf`]: field@crate::output::GfWriter::half_buf
//! [`scaled`]: crate::arith::Scaled
//! [`ship_out`]: crate::Mf::ship_out
//! [`total_chars`]: field@crate::output::GfWriter::total_chars

use crate::Mf;
use crate::config::{GF_BUF_SIZE, MAX_PRINT_LINE, MEM_MIN};
use crate::strings::{PoolPointer, StringPool};
use crate::arith::{Scaled, round_unscaled};
use crate::print::NEW_STRING;
use crate::errors::Exit;
use crate::memory::Pointer;
use crate::memory::tokens::Type;
use crate::symbols::commands::STRING_TYPE;
use crate::input::names::FileNames;
use crate::edges::{ZERO_FIELD, ZERO_W};
use crate::output::format::*;
use pascal_rt::{boxed, index, take};

pub mod metrics;
pub mod format;

/// An index into the output buffer.
///
/// §1151
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GfIndex(pub i32);

index!(GfIndex);

/// Shipping characters out.
pub struct GfWriter {
    /// Bounding rectangle.
    ///
    /// §1149
    pub gf_min_m: i32,
    /// Bounding rectangle.
    ///
    /// §1149
    pub gf_max_m: i32,
    /// Bounding rectangle.
    ///
    /// §1149
    pub gf_min_n: i32,
    /// Bounding rectangle.
    ///
    /// §1149
    pub gf_max_n: i32,
    /// Where the present/next character started/starts.
    ///
    /// §1149
    pub gf_prev_ptr: i32,
    /// The number of characters output so far.
    ///
    /// §1149
    pub total_chars: i32,
    /// Where individual characters started.
    ///
    /// §1149
    pub char_ptr: Box<[i32]>,
    /// Device escapements.
    ///
    /// §1149
    pub gf_dx: Box<[i32]>,
    /// Device escapements.
    ///
    /// §1149
    pub gf_dy: Box<[i32]>,
    /// Buffer for `GF` output.
    ///
    /// §1152
    pub gf_buf: Box<[u8]>,
    /// Half of [`gf_buf_size`].
    ///
    /// §1152
    ///
    /// [`gf_buf_size`]: crate::config::GF_BUF_SIZE
    pub half_buf: GfIndex,
    /// End of the current half buffer.
    ///
    /// §1152
    pub gf_limit: GfIndex,
    /// The next available buffer address.
    ///
    /// §1152
    pub gf_ptr: GfIndex,
    /// [`gf_buf_size`] times the number of times the output buffer has been fully emptied.
    ///
    /// §1152
    ///
    /// [`gf_buf_size`]: crate::config::GF_BUF_SIZE
    pub gf_offset: i32,
    /// Parameters of the next [`boc`] command.
    ///
    /// §1162
    ///
    /// [`boc`]: crate::output::format::BOC
    pub boc_c: i32,
    /// Parameters of the next [`boc`] command.
    ///
    /// §1162
    ///
    /// [`boc`]: crate::output::format::BOC
    pub boc_p: i32,
}

impl Default for GfWriter {
    fn default() -> Self {
        GfWriter {
            gf_min_m: 0,
            gf_max_m: 0,
            gf_min_n: 0,
            gf_max_n: 0,
            gf_prev_ptr: 0,
            total_chars: 0,
            char_ptr: boxed(256),
            gf_dx: boxed(256),
            gf_dy: boxed(256),
            gf_buf: boxed(801),
            half_buf: GfIndex(0),
            gf_limit: GfIndex(0),
            gf_ptr: GfIndex(0),
            gf_offset: 0,
            boc_c: 0,
            boc_p: 0,
        }
    }
}

impl GfWriter {
    /// The actual output of `gf_buf[a..b]` to [`gf_file`] is performed by calling
    /// `write_gf(a,b)`. It is safe to assume that `a` and `b+1` will both be
    /// multiples of 4 when `write_gf(a,b)` is called; therefore it is possible on
    /// many machines to use efficient methods to pack four bytes per word and to
    /// output an array of words with one system call.
    ///
    /// §1154
    ///
    /// [`gf_file`]: field@crate::input::names::FileNames::gf_file
    pub fn write_gf(&mut self, mut a: GfIndex, mut b: GfIndex, files: &mut FileNames) {
        let mut k: GfIndex = GfIndex(0);
        for i0 in a.0..=b.0 {
            k = GfIndex(i0);
            files.gf_file.write_item(self.gf_buf[k.index()] as i32 as u8);
        }
    }

    /// Outputs half of the buffer.
    ///
    /// To put a byte in the buffer without paying the cost of invoking a procedure
    /// each time, we use the macro `gf_out`.
    ///
    /// §1155
    pub fn gf_swap(&mut self, files: &mut FileNames) {
        if self.gf_limit == GF_BUF_SIZE {
            self.write_gf(GfIndex(0), self.half_buf - 1, files);
            self.gf_limit = self.half_buf;
            self.gf_offset += GF_BUF_SIZE;
            self.gf_ptr = GfIndex(0);
        } else {
            self.write_gf(self.half_buf, GfIndex(GF_BUF_SIZE - 1), files);
            self.gf_limit = GfIndex(GF_BUF_SIZE);
        };
    }

    /// The `gf_four` procedure outputs four bytes in two’s complement notation,
    /// without risking arithmetic overflow.
    ///
    /// §1157
    pub fn gf_four(&mut self, mut x: i32, files: &mut FileNames) {
        if x >= 0 {
            self.gf_buf[self.gf_ptr.index()] = (x / 16777216) as u8;
            self.gf_ptr += 1;
            if self.gf_ptr == self.gf_limit {
                self.gf_swap(files);
            }
        } else {
            x += 1073741824;
            x += 1073741824;
            self.gf_buf[self.gf_ptr.index()] = (x / 16777216 + 128) as u8;
            self.gf_ptr += 1;
            if self.gf_ptr == self.gf_limit {
                self.gf_swap(files);
            }
        };
        x = x % 16777216;
        self.gf_buf[self.gf_ptr.index()] = (x / 65536) as u8;
        self.gf_ptr += 1;
        if self.gf_ptr == self.gf_limit {
            self.gf_swap(files);
        }
        x = x % 65536;
        self.gf_buf[self.gf_ptr.index()] = (x / 256) as u8;
        self.gf_ptr += 1;
        if self.gf_ptr == self.gf_limit {
            self.gf_swap(files);
        }
        self.gf_buf[self.gf_ptr.index()] = (x % 256) as u8;
        self.gf_ptr += 1;
        if self.gf_ptr == self.gf_limit {
            self.gf_swap(files);
        }
    }

    /// Of course, it’s even easier to output just two or three bytes.
    ///
    /// §1158
    pub fn gf_two(&mut self, mut x: i32, files: &mut FileNames) {
        self.gf_buf[self.gf_ptr.index()] = (x / 256) as u8;
        self.gf_ptr += 1;
        if self.gf_ptr == self.gf_limit {
            self.gf_swap(files);
        }
        self.gf_buf[self.gf_ptr.index()] = (x % 256) as u8;
        self.gf_ptr += 1;
        if self.gf_ptr == self.gf_limit {
            self.gf_swap(files);
        }
    }

    /// §1158
    pub fn gf_three(&mut self, mut x: i32, files: &mut FileNames) {
        self.gf_buf[self.gf_ptr.index()] = (x / 65536) as u8;
        self.gf_ptr += 1;
        if self.gf_ptr == self.gf_limit {
            self.gf_swap(files);
        }
        self.gf_buf[self.gf_ptr.index()] = (x % 65536 / 256) as u8;
        self.gf_ptr += 1;
        if self.gf_ptr == self.gf_limit {
            self.gf_swap(files);
        }
        self.gf_buf[self.gf_ptr.index()] = (x % 256) as u8;
        self.gf_ptr += 1;
        if self.gf_ptr == self.gf_limit {
            self.gf_swap(files);
        }
    }

    /// Here `0<=d<65536`.
    ///
    /// We need a simple routine to generate a `paint`
    /// command of the appropriate type.
    ///
    /// §1159
    pub fn gf_paint(&mut self, mut d: i32, files: &mut FileNames) {
        if d < 64 {
            self.gf_buf[self.gf_ptr.index()] = (PAINT_0 + d) as u8;
            self.gf_ptr += 1;
            if self.gf_ptr == self.gf_limit {
                self.gf_swap(files);
            }
        } else if d < 256 {
            self.gf_buf[self.gf_ptr.index()] = PAINT1 as u8;
            self.gf_ptr += 1;
            if self.gf_ptr == self.gf_limit {
                self.gf_swap(files);
            }
            self.gf_buf[self.gf_ptr.index()] = d as u8;
            self.gf_ptr += 1;
            if self.gf_ptr == self.gf_limit {
                self.gf_swap(files);
            }
        } else {
            self.gf_buf[self.gf_ptr.index()] = 65;
            self.gf_ptr += 1;
            if self.gf_ptr == self.gf_limit {
                self.gf_swap(files);
            }
            self.gf_two(d, files);
        };
    }

    /// And `gf_string` outputs one or two strings. If the first string number
    /// is nonzero, an `xxx` command is generated.
    ///
    /// §1160
    pub fn gf_string(
        &mut self,
        mut s: i32,
        mut t: i32,
        files: &mut FileNames,
        strings: &mut StringPool,
    ) {
        let mut k: PoolPointer = PoolPointer(0);
        let mut l: i32 = 0;
        if s != 0 {
            l = strings.length(s);
            if t != 0 {
                l += strings.length(t);
            }
            if l <= 255 {
                self.gf_buf[self.gf_ptr.index()] = XXX1 as u8;
                self.gf_ptr += 1;
                if self.gf_ptr == self.gf_limit {
                    self.gf_swap(files);
                }
                self.gf_buf[self.gf_ptr.index()] = l as u8;
                self.gf_ptr += 1;
                if self.gf_ptr == self.gf_limit {
                    self.gf_swap(files);
                }
            } else {
                self.gf_buf[self.gf_ptr.index()] = XXX3 as u8;
                self.gf_ptr += 1;
                if self.gf_ptr == self.gf_limit {
                    self.gf_swap(files);
                }
                self.gf_three(l, files);
            };
            for i0 in PoolPointer(strings.str_start[s as usize] as i32)
                .0..=(PoolPointer(strings.str_start[(s + 1) as usize] as i32) - 1).0
            {
                k = PoolPointer(i0);
                self.gf_buf[self.gf_ptr.index()] = strings.str_pool[k.index()] as i32
                    as u8;
                self.gf_ptr += 1;
                if self.gf_ptr == self.gf_limit {
                    self.gf_swap(files);
                }
            }
        }
        if t != 0 {
            for i1 in PoolPointer(strings.str_start[t as usize] as i32)
                .0..=(PoolPointer(strings.str_start[(t + 1) as usize] as i32) - 1).0
            {
                k = PoolPointer(i1);
                self.gf_buf[self.gf_ptr.index()] = strings.str_pool[k.index()] as i32
                    as u8;
                self.gf_ptr += 1;
                if self.gf_ptr == self.gf_limit {
                    self.gf_swap(files);
                }
            }
        }
    }

    /// The choice between [`boc`] commands is handled by `gf_boc`.
    ///
    /// §1161
    ///
    /// [`boc`]: crate::output::format::BOC
    pub fn gf_boc(
        &mut self,
        mut min_m: i32,
        mut max_m: i32,
        mut min_n: i32,
        mut max_n: i32,
        files: &mut FileNames,
    ) {
        if min_m < self.gf_min_m {
            self.gf_min_m = min_m;
        }
        if max_n > self.gf_max_n {
            self.gf_max_n = max_n;
        }
        if self.boc_p == -1 {
            if self.boc_c >= 0 {
                if self.boc_c < 256 {
                    if max_m - min_m >= 0 {
                        if max_m - min_m < 256 {
                            if max_m >= 0 {
                                if max_m < 256 {
                                    if max_n - min_n >= 0 {
                                        if max_n - min_n < 256 {
                                            if max_n >= 0 {
                                                if max_n < 256 {
                                                    self.gf_buf[self.gf_ptr.index()] = BOC1 as u8;
                                                    self.gf_ptr += 1;
                                                    if self.gf_ptr == self.gf_limit {
                                                        self.gf_swap(files);
                                                    }
                                                    self.gf_buf[self.gf_ptr.index()] = self.boc_c as u8;
                                                    self.gf_ptr += 1;
                                                    if self.gf_ptr == self.gf_limit {
                                                        self.gf_swap(files);
                                                    }
                                                    self.gf_buf[self.gf_ptr.index()] = (max_m - min_m) as u8;
                                                    self.gf_ptr += 1;
                                                    if self.gf_ptr == self.gf_limit {
                                                        self.gf_swap(files);
                                                    }
                                                    self.gf_buf[self.gf_ptr.index()] = max_m as u8;
                                                    self.gf_ptr += 1;
                                                    if self.gf_ptr == self.gf_limit {
                                                        self.gf_swap(files);
                                                    }
                                                    self.gf_buf[self.gf_ptr.index()] = (max_n - min_n) as u8;
                                                    self.gf_ptr += 1;
                                                    if self.gf_ptr == self.gf_limit {
                                                        self.gf_swap(files);
                                                    }
                                                    self.gf_buf[self.gf_ptr.index()] = max_n as u8;
                                                    self.gf_ptr += 1;
                                                    if self.gf_ptr == self.gf_limit {
                                                        self.gf_swap(files);
                                                    }
                                                    return;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        self.gf_buf[self.gf_ptr.index()] = BOC as u8;
        self.gf_ptr += 1;
        if self.gf_ptr == self.gf_limit {
            self.gf_swap(files);
        }
        self.gf_four(self.boc_c, files);
        self.gf_four(self.boc_p, files);
        self.gf_four(min_m, files);
        self.gf_four(max_m, files);
        self.gf_four(min_n, files);
        self.gf_four(max_n, files);
    }
}

/// # Shipping characters out
///
/// See [`output`](crate::output).
impl Mf {
    /// Here is a routine that gets a `GF` file off to a good start.
    ///
    /// §1163
    pub fn init_gf(&mut self) -> Result<(), Exit> {
        let mut k: i32 = 0;
        let mut t: i32 = 0;
        self.gf.gf_min_m = 4096;
        self.gf.gf_max_m = -4096;
        self.gf.gf_min_n = 4096;
        self.gf.gf_max_n = -4096;
        for i0 in 0..=255 {
            k = i0;
            self.gf.char_ptr[k as usize] = -1;
        }
        if self.internals.internal[26] <= 0 {
            self.files.gf_ext = 1054;
        } else {
            self.internals.old_setting = self.printer.selector;
            self.printer.selector = NEW_STRING;
            self.print_char(46);
            let t1 = self.arith.make_scaled(self.internals.internal[26].0, 59429463).0;
            self.print_int(t1);
            self.print(1055);
            self.files.gf_ext = self.strings.make_string()?;
            self.printer.selector = self.internals.old_setting;
        };
        if self.files.job_name == 0 {
            self.open_log_file()?;
        }
        self.files.pack_job_name(self.files.gf_ext, &mut self.chars, &mut self.strings);
        while !{
            let mut t2 = take(&mut self.files.gf_file);
            let r3 = self.files.b_open_out(&mut t2);
            self.files.gf_file = t2;
            r3
        } {
            self.prompt_file_name(756, self.files.gf_ext)?;
        }
        self.files.output_file_name = {
            let mut t4 = take(&mut self.files.gf_file);
            let r5 = self
                .files
                .b_make_name_string(&mut t4, &mut self.chars, &mut self.strings);
            self.files.gf_file = t4;
            r5?
        };
        self.gf.gf_buf[self.gf.gf_ptr.index()] = PRE as u8;
        self.gf.gf_ptr += 1;
        if self.gf.gf_ptr == self.gf.gf_limit {
            self.gf.gf_swap(&mut self.files);
        }
        self.gf.gf_buf[self.gf.gf_ptr.index()] = GF_ID_BYTE as u8;
        self.gf.gf_ptr += 1;
        if self.gf.gf_ptr == self.gf.gf_limit {
            self.gf.gf_swap(&mut self.files);
        }
        self.internals.old_setting = self.printer.selector;
        self.printer.selector = NEW_STRING;
        self.print(1053);
        let t6 = round_unscaled(self.internals.internal[13]);
        self.print_int(t6);
        self.print_char(46);
        let t7 = round_unscaled(self.internals.internal[14]);
        self.print_dd(t7);
        self.print_char(46);
        let t8 = round_unscaled(self.internals.internal[15]);
        self.print_dd(t8);
        self.print_char(58);
        t = round_unscaled(self.internals.internal[16]);
        self.print_dd(t / 60);
        self.print_dd(t % 60);
        self.printer.selector = self.internals.old_setting;
        self.gf.gf_buf[self.gf.gf_ptr.index()] = self.strings.cur_length() as u8;
        self.gf.gf_ptr += 1;
        if self.gf.gf_ptr == self.gf.gf_limit {
            self.gf.gf_swap(&mut self.files);
        }
        let t9 = self.strings.make_string()?;
        self.gf.gf_string(0, t9, &mut self.files, &mut self.strings);
        self.strings.str_ptr -= 1;
        self.strings.pool_ptr = PoolPointer(
            self.strings.str_start[self.strings.str_ptr as usize] as i32,
        );
        self.gf.gf_prev_ptr = (self.gf.gf_offset + self.gf.gf_ptr).0;
        Ok(())
    }

    /// With those preliminaries out of the way, `ship_out` is not especially
    /// difficult.
    ///
    /// §1165
    pub fn ship_out(&mut self, mut c: i32) -> Result<(), Exit> {
        let mut f: i32 = 0;
        let mut prev_m: i32 = 0;
        let mut m: i32 = 0;
        let mut mm: i32 = 0;
        let mut prev_n: i32 = 0;
        let mut n: i32 = 0;
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut prev_w: i32 = 0;
        let mut w: i32 = 0;
        let mut ww: i32 = 0;
        let mut d: i32 = 0;
        let mut delta: i32 = 0;
        let mut cur_min_m: i32 = 0;
        let mut x_off: i32 = 0;
        let mut y_off: i32 = 0;
        if self.files.output_file_name == 0 {
            self.init_gf()?;
        }
        f = round_unscaled(self.internals.internal[18]);
        x_off = round_unscaled(self.internals.internal[28]);
        y_off = round_unscaled(self.internals.internal[29]);
        if self.printer.term_offset > MAX_PRINT_LINE - 9 {
            self.printer.print_ln(&mut self.input);
        } else if self.printer.term_offset > 0 || self.printer.file_offset > 0 {
            self.print_char(32);
        }
        self.print_char(91);
        self.print_int(c);
        if f != 0 {
            self.print_char(46);
            self.print_int(f);
        }
        self.input.term_out.flush();
        self.gf.boc_c = 256 * f + c;
        self.gf.boc_p = self.gf.char_ptr[c as usize];
        self.gf.char_ptr[c as usize] = self.gf.gf_prev_ptr;
        if self.internals.internal[33] > 0 {
            if x_off != 0 {
                self.gf.gf_string(438, 0, &mut self.files, &mut self.strings);
                self.gf.gf_buf[self.gf.gf_ptr.index()] = YYY as u8;
                self.gf.gf_ptr += 1;
                if self.gf.gf_ptr == self.gf.gf_limit {
                    self.gf.gf_swap(&mut self.files);
                }
                self.gf.gf_four(x_off * 65536, &mut self.files);
            }
            if y_off != 0 {
                self.gf.gf_string(439, 0, &mut self.files, &mut self.strings);
                self.gf.gf_buf[self.gf.gf_ptr.index()] = YYY as u8;
                self.gf.gf_ptr += 1;
                if self.gf.gf_ptr == self.gf.gf_limit {
                    self.gf.gf_swap(&mut self.files);
                }
                self.gf.gf_four(y_off * 65536, &mut self.files);
            }
        }
        prev_n = 4096;
        p = self.memory.info(self.edges.cur_edges);
        n = self.memory.n_max(self.edges.cur_edges) - ZERO_FIELD;
        while p != self.edges.cur_edges {
            if self.memory.unsorted(p) > 1 {
                self.memory.sort_edges(p);
            }
            q = self.memory.sorted(p);
            w = 0;
            prev_m = -268435456;
            ww = 0;
            prev_w = 0;
            m = prev_m;
            loop {
                if q == 30000 {
                    mm = 268435456;
                } else {
                    d = self.memory.info(q).0;
                    mm = d / 8;
                    ww = ww + d % 8 - ZERO_W;
                };
                if mm != m {
                    if prev_w <= 0 {
                        if w > 0 {
                            if prev_m == -268435456 {
                                'l30: {
                                    if prev_n == 4096 {
                                        self.gf
                                            .gf_boc(
                                                self.memory.m_min(self.edges.cur_edges) + x_off
                                                    - ZERO_FIELD,
                                                self.memory.m_max(self.edges.cur_edges) + x_off
                                                    - ZERO_FIELD,
                                                self.memory.n_min(self.edges.cur_edges) + y_off
                                                    - ZERO_FIELD,
                                                n + y_off,
                                                &mut self.files,
                                            );
                                        cur_min_m = self.memory.m_min(self.edges.cur_edges)
                                            - ZERO_FIELD + self.memory.m_offset(self.edges.cur_edges);
                                    } else if prev_n > n + 1 {
                                        delta = prev_n - n - 1;
                                        if delta < 256 {
                                            self.gf.gf_buf[self.gf.gf_ptr.index()] = SKIP1 as u8;
                                            self.gf.gf_ptr += 1;
                                            if self.gf.gf_ptr == self.gf.gf_limit {
                                                self.gf.gf_swap(&mut self.files);
                                            }
                                            self.gf.gf_buf[self.gf.gf_ptr.index()] = delta as u8;
                                            self.gf.gf_ptr += 1;
                                            if self.gf.gf_ptr == self.gf.gf_limit {
                                                self.gf.gf_swap(&mut self.files);
                                            }
                                        } else {
                                            self.gf.gf_buf[self.gf.gf_ptr.index()] = 72;
                                            self.gf.gf_ptr += 1;
                                            if self.gf.gf_ptr == self.gf.gf_limit {
                                                self.gf.gf_swap(&mut self.files);
                                            }
                                            self.gf.gf_two(delta, &mut self.files);
                                        };
                                    } else {
                                        delta = m - cur_min_m;
                                        if delta > MAX_NEW_ROW {
                                            self.gf.gf_buf[self.gf.gf_ptr.index()] = SKIP0 as u8;
                                            self.gf.gf_ptr += 1;
                                            if self.gf.gf_ptr == self.gf.gf_limit {
                                                self.gf.gf_swap(&mut self.files);
                                            }
                                        } else {
                                            self.gf.gf_buf[self.gf.gf_ptr.index()] = (NEW_ROW_0 + delta)
                                                as u8;
                                            self.gf.gf_ptr += 1;
                                            if self.gf.gf_ptr == self.gf.gf_limit {
                                                self.gf.gf_swap(&mut self.files);
                                            }
                                            break 'l30;
                                        };
                                    };
                                    self.gf.gf_paint(m - cur_min_m, &mut self.files);
                                };
                                prev_n = n;
                            } else {
                                self.gf.gf_paint(m - prev_m, &mut self.files);
                            };
                            prev_m = m;
                            prev_w = w;
                        }
                    } else if w <= 0 {
                        self.gf.gf_paint(m - prev_m, &mut self.files);
                        prev_m = m;
                        prev_w = w;
                    }
                    m = mm;
                }
                w = ww;
                q = self.memory.link(q);
                if mm == 268435456 {
                    break;
                }
            };
            if w != 0 {
                self.print_nl(1057);
            }
            if prev_m - self.memory.m_offset(self.edges.cur_edges) + x_off
                > self.gf.gf_max_m
            {
                self.gf.gf_max_m = prev_m - self.memory.m_offset(self.edges.cur_edges)
                    + x_off;
            }
            p = self.memory.info(p);
            n -= 1;
        }
        if prev_n == 4096 {
            self.gf.gf_boc(0, 0, 0, 0, &mut self.files);
            if self.gf.gf_max_m < 0 {
                self.gf.gf_max_m = 0;
            }
            if self.gf.gf_min_n > 0 {
                self.gf.gf_min_n = 0;
            }
        } else if prev_n + y_off < self.gf.gf_min_n {
            self.gf.gf_min_n = prev_n + y_off;
        }
        self.gf.gf_buf[self.gf.gf_ptr.index()] = EOC as u8;
        self.gf.gf_ptr += 1;
        if self.gf.gf_ptr == self.gf.gf_limit {
            self.gf.gf_swap(&mut self.files);
        }
        self.gf.gf_prev_ptr = (self.gf.gf_offset + self.gf.gf_ptr).0;
        self.gf.total_chars += 1;
        self.print_char(93);
        self.input.term_out.flush();
        if self.internals.internal[10] > 0 {
            self.print_edges(1056, true, x_off, y_off);
        }
        Ok(())
    }

    /// §1177
    pub fn do_special(&mut self) -> Result<(), Exit> {
        let mut m: Type = Type(0);
        m = Type(self.scanner.cur_mod);
        self.get_x_next()?;
        self.scan_expression()?;
        if self.internals.internal[33] >= 0 {
            if self.parser.cur_type != m {
                self.disp_err(Pointer(MEM_MIN), 1060)?;
                self.errors.help_ptr = 1;
                self.errors.help_line[0] = 1061;
                self.put_get_error()?;
            } else {
                if self.files.output_file_name == 0 {
                    self.init_gf()?;
                }
                if m == STRING_TYPE {
                    self.gf
                        .gf_string(
                            self.parser.cur_exp,
                            0,
                            &mut self.files,
                            &mut self.strings,
                        );
                } else {
                    self.gf.gf_buf[self.gf.gf_ptr.index()] = YYY as u8;
                    self.gf.gf_ptr += 1;
                    if self.gf.gf_ptr == self.gf.gf_limit {
                        self.gf.gf_swap(&mut self.files);
                    }
                    self.gf.gf_four(self.parser.cur_exp, &mut self.files);
                };
            };
        }
        self.flush_cur_exp(Scaled(0))?;
        Ok(())
    }
}
