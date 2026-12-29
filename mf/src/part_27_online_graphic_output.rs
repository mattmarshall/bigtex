//! Part 27: Online graphic output
//!
//! # §565
//!
//! The user’s screen is assumed to be a rectangular area, `screen_width`
//! pixels wide and `screen_depth` pixels deep. The pixel in the upper left
//! corner is said to be in column 0 of row 0; the pixel in the lower right
//! corner is said to be in column `screen_width-1` of row `screen_depth-1`.
//! Notice that row numbers increase from top to bottom, contrary to METAFONT’s
//! other coordinates.
//!
//! Each pixel is assumed to have two states, referred to in this documentation
//! as `black` and `white`. The background color is called `white` and the
//! other color is called `black`; but any two distinct pixel values
//! can actually be used. For example, the author developed METAFONT on a
//! system for which `white` was black and `black` was bright green.
//!
//! # §566
//!
//! We’ll illustrate the `blank_rectangle` and `paint_row` operations by
//! pretending to declare a screen buffer called `screen_pixel`. This code
//! is actually commented out, but it does specify the intended effects.
//!
//! # §569
//!
//! The remainder of METAFONT’s screen routines are system-independent calls
//! on the four primitives just defined.
//!
//! First we have a global boolean variable that tells if `init_screen`
//! has been called, and another one that tells if `init_screen` has
//! given a `true` response.
//!
//! # §571
//!
//! METAFONT provides the user with 16 “window” areas on the screen, in each
//! of which it is possible to produce independent displays.
//!
//! It should be noted that METAFONT’s windows aren’t really independent
//! “clickable” entities in the sense of multi-window graphic workstations;
//! METAFONT simply maps them into subsets of a single screen image that is
//! controlled by `init_screen`, `blank_rectangle`, `paint_row`, and
//! `update_screen` as described above. Implementations of METAFONT on a
//! multi-window workstation probably therefore make use of only two
//! windows in the other sense: one for the terminal output and another
//! for the screen with METAFONT’s 16 areas. Henceforth we shall
//! use the term window only in METAFONT’s sense.
//!
//! # §572
//!
//! A user doesn’t have to use any of the 16 windows. But when a window is
//! “opened,” it is allocated to a specific rectangular portion of the screen
//! and to a specific rectangle with respect to METAFONT’s coordinates. The relevant
//! data is stored in global arrays `window_open`, `left_col`, `right_col`,
//! `top_row`, `bot_row`, `m_window`, and `n_window`.
//!
//! The `window_open` array is boolean, and its significance is obvious. The
//! `left_col`, …, `bot_row` arrays contain screen coordinates that
//! can be used to blank the entire window with `blank_rectangle`. And the
//! other two arrays just mentioned handle the conversion between
//! actual coordinates and screen coordinates: METAFONT’s pixel in column `m`
//! of row `n` will appear in screen column `m_window+m` and in screen row
//! `n_window-n`, provided that these lie inside the boundaries of the window.
//!
//! Another array `window_time` holds the number of times this window has
//! been updated.
//!
//! # §575
//!
//! A window whose coordinates don’t fit the existing screen size will be
//! truncated until they do.
//!
//! # §576
//!
//! Three sets of coordinates are rampant, and they must be kept straight!
//! (i) METAFONT’s main coordinates refer to the edges between pixels. (ii) METAFONT’s
//! pixel coordinates (within edge structures) say that the pixel bounded by
//! `(m,n)`, `(m,n+1)`, `(m+1,n)`, and `(m+1,n+1)` is in pixel row number `n`
//! and pixel column number `m`. (iii) Screen coordinates, on the other hand,
//! have rows numbered in increasing order from top to bottom, as mentioned
//! above.
//!
//! The program here first computes integers `m` and `n` such that
//! pixel column `m` of pixel row `n` will be at the upper left corner
//! of the window. Hence pixel column `m-c0` of pixel row `n+r0`
//! will be at the upper left corner of the screen.
//!
//! # §578
//!
//! Since it takes some work to display a row, we try to avoid recomputation
//! whenever we can.
//!
//! # §579
//!
//! The transition-specification parameter to `paint_row` is always the same
//! array.
//!
//! # §580
//!
//! The job remaining is to go through the list `sorted(p)`, unpacking the
//! `info` fields into `m` and weight, then making `black` the pixels whose
//! accumulated weight `w` is positive.
//!
//! # §581
//!
//! Some precomputed constants make the display calculations faster.
//!
//! # §583
//!
//! Now `m` is a screen column `<right_col[k]`.
//!
//! # §584
//!
//! If the entire row is `white` in the window area, we can omit painting it
//! when `already_there` is false, since it has already been blanked out in
//! that case.
//!
//! When the following code is invoked, `row_transition[n]` will be
//! strictly less than `right_col[k]`.
use super::*;
/// Visible pixels.
///
/// §565
pub const BLACK: i32 = 1;
/// Background pixels.
///
/// §565
pub const WHITE: i32 = 0;
impl Mf {
    /// METAFONT displays images on the user’s screen by means of a few primitive
    /// operations that are defined below. These operations have deliberately been
    /// kept simple so that they can be implemented without great difficulty on a
    /// wide variety of machines. Since Pascal has no traditional standards for
    /// graphic output, some system-dependent code needs to be written in order to
    /// support this aspect of METAFONT; but the necessary routines are usually quite
    /// easy to write.
    ///
    /// In fact, there are exactly four such routines:
    ///
    /// - `init_screen` does whatever initialization is necessary to
    /// support the other operations; it is a boolean function that returns
    /// `false` if graphic output cannot be supported (e.g., if the other three
    /// routines have not been written, or if the user doesn’t have the
    /// right kind of terminal).
    ///
    /// - `blank_rectangle` updates a buffer area in memory so that
    /// all pixels in a specified rectangle will be set to the background color.
    ///
    /// - `paint_row` assigns values to specified pixels in a row of
    /// the buffer just mentioned, based on “transition” indices explained below.
    ///
    /// - `update_screen` displays the current screen buffer; the
    /// effects of `blank_rectangle` and `paint_row` commands may or may not
    /// become visible until the next `update_screen` operation is performed.
    /// (Thus, `update_screen` is analogous to `update_terminal`.)
    ///
    /// The Pascal code here is a minimum version of `init_screen` and
    /// `update_screen`, usable on METAFONT installations that don’t
    /// support screen output. If `init_screen` is changed to return `true`
    /// instead of `false`, the other routines will simply log the fact
    /// that they have been called; they won’t really display anything.
    /// The standard test routines for METAFONT use this log information to check
    /// that METAFONT is working properly, but the `wlog` instructions should be
    /// removed from production versions of METAFONT.
    ///
    /// §564
    pub fn init_screen(&mut self) -> bool {
        let mut ret: bool = false;
        ret = false;
        ret
    }
    /// Will be called only if `init_screen` returns `true`.
    ///
    /// §564
    pub fn update_screen(&mut self) {
        self.log_file.write_text(b"Calling UPDATESCREEN");
        self.log_file.write_ln();
    }
    /// The `blank_rectangle` routine simply whitens all pixels that lie in
    /// columns `left_col` through `right_col-1`, inclusive, of rows
    /// `top_row` through `bot_row-1`, inclusive, given four parameters that satisfy
    /// the relations
    ///
    /// ~~~text
    /// 0<=left_col<=right_col<=screen_width,  0<=top_row<=bot_row<=screen_depth.
    /// ~~~
    ///
    /// If `left_col=right_col` or `top_row=bot_row`, nothing happens.
    ///
    /// The commented-out code in the following procedure is for illustrative
    /// purposes only.
    ///
    /// §567
    pub fn blank_rectangle(
        &mut self,
        mut left_col: i32,
        mut right_col: i32,
        mut top_row: i32,
        mut bot_row: i32,
    ) {
        let mut r: i32 = 0;
        let mut c: i32 = 0;
        self.log_file.write_ln();
        self.log_file.write_text(b"Calling BLANKRECTANGLE(");
        self.log_file.write_int(left_col, 1);
        self.log_file.write_char(b',');
        self.log_file.write_int(right_col, 1);
        self.log_file.write_char(b',');
        self.log_file.write_int(top_row, 1);
        self.log_file.write_char(b',');
        self.log_file.write_int(bot_row, 1);
        self.log_file.write_char(b')');
        self.log_file.write_ln();
    }
    /// The real work of screen display is done by `paint_row`. But it’s not
    /// hard work, because the operation affects only
    /// one of the screen rows, and it affects only a contiguous set of columns
    /// in that row. There are four parameters: `r` (the row),
    /// `b` (the initial color),
    /// `a` (the array of transition specifications),
    /// and `n` (the number of transitions). The elements of `a` will satisfy
    ///
    /// ~~~text
    /// 0≤a[0]<a[1]<⋯<a[n]≤screen_width;
    /// ~~~
    ///
    /// the value of `r` will satisfy `0<=r<screen_depth`; and `n` will be positive.
    ///
    /// The general idea is to paint blocks of pixels in alternate colors;
    /// the precise details are best conveyed by means of a Pascal program (see the commented-out code below).
    ///
    /// §568
    pub fn paint_row(&mut self, mut r: i32, mut b: i32, a: &mut [u16], mut n: i32) {
        let mut k: i32 = 0;
        let mut c: i32 = 0;
        self.log_file.write_text(b"Calling PAINTROW(");
        self.log_file.write_int(r, 1);
        self.log_file.write_char(b',');
        self.log_file.write_int(b, 1);
        self.log_file.write_char(b';');
        for i0 in 0..=n {
            k = i0;
            self.log_file.write_int((*a)[k as usize] as i32, 1);
            if k != n {
                self.log_file.write_char(b',');
            }
        }
        self.log_file.write_char(b')');
        self.log_file.write_ln();
    }
    /// Opening a window isn’t like opening a file, because you can open it
    /// as often as you like, and you never have to close it again. The idea is
    /// simply to define special points on the current screen display.
    ///
    /// Overlapping window specifications may cause complex effects that can
    /// be understood only by scrutinizing METAFONT’s display algorithms; thus it
    /// has been left undefined in the METAFONT user manual, although the behavior
    /// is in fact predictable.
    ///
    /// Here is a subroutine that implements the command ‘`openwindow` `k`
    /// `from` `(r0,c0)` `to` `(r1,c1)` `at` `(x,y)`’.
    ///
    /// §574
    pub fn open_a_window(
        &mut self,
        mut k: i32,
        mut r0: i32,
        mut c0: i32,
        mut r1: i32,
        mut c1: i32,
        mut x: i32,
        mut y: i32,
    ) {
        let mut m: i32 = 0;
        let mut n: i32 = 0;
        if r0 < 0 {
            r0 = 0;
        } else {
            r0 = self.round_unscaled(r0);
        };
        r1 = self.round_unscaled(r1);
        if r1 > SCREEN_DEPTH {
            r1 = SCREEN_DEPTH;
        }
        if r1 < r0 {
            if r0 > SCREEN_DEPTH {
                r0 = r1;
            } else {
                r1 = r0;
            };
        }
        if c0 < 0 {
            c0 = 0;
        } else {
            c0 = self.round_unscaled(c0);
        };
        c1 = self.round_unscaled(c1);
        if c1 > SCREEN_WIDTH {
            c1 = SCREEN_WIDTH;
        }
        if c1 < c0 {
            if c0 > SCREEN_WIDTH {
                c0 = c1;
            } else {
                c1 = c0;
            };
        }
        self.window_open[k as usize] = true;
        self.window_time[k as usize] = self.window_time[k as usize] + 1;
        self.left_col[k as usize] = c0 as u16;
        self.right_col[k as usize] = c1 as u16;
        self.top_row[k as usize] = r0 as u16;
        self.bot_row[k as usize] = r1 as u16;
        m = self.round_unscaled(x);
        n = self.round_unscaled(y) - 1;
        self.m_window[k as usize] = c0 - m;
        self.n_window[k as usize] = r0 + n;
        if !self.screen_started {
            self.screen_ok = self.init_screen();
            self.screen_started = true;
        }
        if self.screen_ok {
            self.blank_rectangle(c0, c1, r0, r1);
            self.update_screen();
        }
    }
    /// Now here comes METAFONT’s most complicated operation related to window
    /// display: Given the number `k` of an open window, the pixels of positive
    /// weight in `cur_edges` will be shown as `black` in the window; all other
    /// pixels will be shown as `white`.
    ///
    /// §577
    pub fn disp_edges(&mut self, mut k: i32) {
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut already_there: bool = false;
        let mut r: i32 = 0;
        let mut n: i32 = 0;
        let mut w: i32 = 0;
        let mut ww: i32 = 0;
        let mut b: i32 = 0;
        let mut m: i32 = 0;
        let mut mm: i32 = 0;
        let mut d: i32 = 0;
        let mut m_adjustment: i32 = 0;
        let mut right_edge: i32 = 0;
        let mut min_col: i32 = 0;
        if self.screen_ok {
            if (self.left_col[k as usize] as i32) < self.right_col[k as usize] as i32
            {
                if (self.top_row[k as usize] as i32)
                    < self.bot_row[k as usize] as i32
                {
                    already_there = false;
                    if self.last_window(self.cur_edges) == k {
                        if self.last_window_time(self.cur_edges)
                            == self.window_time[k as usize]
                        {
                            already_there = true;
                        }
                    }
                    if !already_there {
                        self.blank_rectangle(
                            self.left_col[k as usize] as i32,
                            self.right_col[k as usize] as i32,
                            self.top_row[k as usize] as i32,
                            self.bot_row[k as usize] as i32,
                        );
                    }
                    m_adjustment = self.m_window[k as usize]
                        - self.m_offset(self.cur_edges);
                    right_edge = 8
                        * (self.right_col[k as usize] as i32 - m_adjustment);
                    min_col = self.left_col[k as usize] as i32;
                    p = self.link(self.cur_edges);
                    r = self.n_window[k as usize]
                        - (self.n_min(self.cur_edges) - ZERO_FIELD);
                    while p != self.cur_edges && r >= self.top_row[k as usize] as i32
                    {
                        if r < self.bot_row[k as usize] as i32 {
                            'l30: {
                                if self.unsorted(p) > 1 {
                                    self.sort_edges(p);
                                } else if self.unsorted(p) == 1 {
                                    if already_there {
                                        break 'l30;
                                    }
                                }
                                self.set_unsorted(p, 1);
                                n = 0;
                                ww = 0;
                                m = -1;
                                w = 0;
                                q = self.sorted(p);
                                self.row_transition[0] = min_col as u16;
                                'l40: loop {
                                    if q == 30000 {
                                        d = right_edge;
                                    } else {
                                        d = self.info(q);
                                    };
                                    mm = d / 8 + m_adjustment;
                                    if mm != m {
                                        if w <= 0 {
                                            if ww > 0 {
                                                if m > min_col {
                                                    if n == 0 {
                                                        if already_there {
                                                            b = WHITE;
                                                            n += 1;
                                                        } else {
                                                            b = BLACK;
                                                        };
                                                    } else {
                                                        n += 1;
                                                    };
                                                    self.row_transition[n as usize] = m as u16;
                                                }
                                            }
                                        } else if ww <= 0 {
                                            if m > min_col {
                                                if n == 0 {
                                                    b = BLACK;
                                                }
                                                n += 1;
                                                self.row_transition[n as usize] = m as u16;
                                            }
                                        }
                                        m = mm;
                                        w = ww;
                                    }
                                    if d >= right_edge {
                                        break 'l40;
                                    }
                                    ww = ww + d % 8 - ZERO_W;
                                    q = self.link(q);
                                };
                                if already_there || ww > 0 {
                                    if n == 0 {
                                        if ww > 0 {
                                            b = BLACK;
                                        } else {
                                            b = WHITE;
                                        };
                                    }
                                    n += 1;
                                    self.row_transition[n as usize] = self.right_col[k as usize]
                                        as i32 as u16;
                                } else if n == 0 {
                                    break 'l30;
                                }
                                let mut t0 = take(&mut self.row_transition);
                                let r1 = self.paint_row(r, b, &mut t0, n);
                                self.row_transition = t0;
                                r1;
                            };
                        }
                        p = self.link(p);
                        r -= 1;
                    }
                    self.update_screen();
                    self.window_time[k as usize] = self.window_time[k as usize] + 1;
                    self.set_last_window(self.cur_edges, k);
                    self.set_last_window_time(
                        self.cur_edges,
                        self.window_time[k as usize],
                    );
                }
            }
        }
    }
}
