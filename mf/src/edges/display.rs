//! Online graphic output.
//!
//! Methods of [`Mf`]:
//!
//! - [`open_a_window`](crate::Mf::open_a_window): Opening a window isn’t like opening a file, because you can open it as often as you like, and you never have to close it again.
//! - [`disp_edges`](crate::Mf::disp_edges): Now here comes METAFONT’s most complicated operation related to window display.
//!
//! # Online graphic output
//!
//! Part 27 of the book, §564 to §584.
//!
//! ## §565
//!
//! The user’s screen is assumed to be a rectangular area, [`screen_width`]
//! pixels wide and [`screen_depth`] pixels deep. The pixel in the upper left
//! corner is said to be in column 0 of row 0; the pixel in the lower right
//! corner is said to be in column `screen_width-1` of row `screen_depth-1`.
//! Notice that row numbers increase from top to bottom, contrary to METAFONT’s
//! other coordinates.
//!
//! Each pixel is assumed to have two states, referred to in this documentation
//! as [`black`] and [`white`]. The background color is called [`white`] and the
//! other color is called [`black`]; but any two distinct pixel values
//! can actually be used. For example, the author developed METAFONT on a
//! system for which [`white`] was black and [`black`] was bright green.
//!
//! ## §566
//!
//! We’ll illustrate the [`blank_rectangle`] and [`paint_row`] operations by
//! pretending to declare a screen buffer called `screen_pixel`. This code
//! is actually commented out, but it does specify the intended effects.
//!
//! ## §569
//!
//! The remainder of METAFONT’s screen routines are system-independent calls
//! on the four primitives just defined.
//!
//! First we have a global boolean variable that tells if [`init_screen`]
//! has been called, and another one that tells if [`init_screen`] has
//! given a `true` response.
//!
//! ## §571
//!
//! METAFONT provides the user with 16 “window” areas on the screen, in each
//! of which it is possible to produce independent displays.
//!
//! It should be noted that METAFONT’s windows aren’t really independent
//! “clickable” entities in the sense of multi-window graphic workstations;
//! METAFONT simply maps them into subsets of a single screen image that is
//! controlled by [`init_screen`], [`blank_rectangle`], [`paint_row`], and
//! [`update_screen`] as described above. Implementations of METAFONT on a
//! multi-window workstation probably therefore make use of only two
//! windows in the other sense: one for the terminal output and another
//! for the screen with METAFONT’s 16 areas. Henceforth we shall
//! use the term window only in METAFONT’s sense.
//!
//! ## §572
//!
//! A user doesn’t have to use any of the 16 windows. But when a window is
//! “opened,” it is allocated to a specific rectangular portion of the screen
//! and to a specific rectangle with respect to METAFONT’s coordinates. The relevant
//! data is stored in global arrays [`window_open`], [`left_col`], [`right_col`],
//! [`top_row`], [`bot_row`], [`m_window`], and [`n_window`].
//!
//! The [`window_open`] array is boolean, and its significance is obvious. The
//! [`left_col`], …, [`bot_row`] arrays contain screen coordinates that
//! can be used to blank the entire window with [`blank_rectangle`]. And the
//! other two arrays just mentioned handle the conversion between
//! actual coordinates and screen coordinates: METAFONT’s pixel in column `m`
//! of row `n` will appear in screen column `m_window+m` and in screen row
//! `n_window-n`, provided that these lie inside the boundaries of the window.
//!
//! Another array [`window_time`] holds the number of times this window has
//! been updated.
//!
//! ## §575
//!
//! A window whose coordinates don’t fit the existing screen size will be
//! truncated until they do.
//!
//! ## §576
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
//! ## §578
//!
//! Since it takes some work to display a row, we try to avoid recomputation
//! whenever we can.
//!
//! ## §579
//!
//! The transition-specification parameter to [`paint_row`] is always the same
//! array.
//!
//! ## §580
//!
//! The job remaining is to go through the list [`sorted(p)`], unpacking the
//! [`info`] fields into `m` and weight, then making [`black`] the pixels whose
//! accumulated weight `w` is positive.
//!
//! ## §581
//!
//! Some precomputed constants make the display calculations faster.
//!
//! ## §583
//!
//! Now `m` is a screen column `<right_col[k]`.
//!
//! ## §584
//!
//! If the entire row is [`white`] in the window area, we can omit painting it
//! when `already_there` is false, since it has already been blanked out in
//! that case.
//!
//! When the following code is invoked, `row_transition[n]` will be
//! strictly less than `right_col[k]`.
//!
//! [`black`]: crate::edges::display::BLACK
//! [`blank_rectangle`]: crate::print::Printer::blank_rectangle
//! [`bot_row`]: field@crate::edges::display::Display::bot_row
//! [`info`]: crate::memory::Memory::info
//! [`init_screen`]: crate::edges::display::init_screen
//! [`left_col`]: field@crate::edges::display::Display::left_col
//! [`m_window`]: field@crate::edges::display::Display::m_window
//! [`n_window`]: field@crate::edges::display::Display::n_window
//! [`paint_row`]: crate::print::Printer::paint_row
//! [`right_col`]: field@crate::edges::display::Display::right_col
//! [`screen_depth`]: crate::config::SCREEN_DEPTH
//! [`screen_width`]: crate::config::SCREEN_WIDTH
//! [`sorted(p)`]: crate::memory::Memory::sorted
//! [`top_row`]: field@crate::edges::display::Display::top_row
//! [`update_screen`]: crate::print::Printer::update_screen
//! [`white`]: crate::edges::display::WHITE
//! [`window_open`]: field@crate::edges::display::Display::window_open
//! [`window_time`]: field@crate::edges::display::Display::window_time

use crate::Mf;
use crate::config::{SCREEN_DEPTH, SCREEN_WIDTH};
use crate::arith::{Scaled, round_unscaled};
use crate::print::Printer;
use crate::memory::Pointer;
use crate::edges::{ZERO_FIELD, ZERO_W};
use pascal_rt::{boxed, index, take};

/// Visible pixels.
///
/// §565
pub const BLACK: i32 = 1;

/// Background pixels.
///
/// §565
pub const WHITE: i32 = 0;

/// A column number on the screen.
///
/// §565
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ScreenCol(pub i32);

index!(ScreenCol);

/// Online graphic output.
pub struct Display {
    /// Have the screen primitives been initialized?
    ///
    /// §569
    pub screen_started: bool,
    /// Is it legitimate to call [`blank_rectangle`], [`paint_row`], and [`update_screen`]?
    ///
    /// §569
    ///
    /// [`blank_rectangle`]: crate::print::Printer::blank_rectangle
    /// [`paint_row`]: crate::print::Printer::paint_row
    /// [`update_screen`]: crate::print::Printer::update_screen
    pub screen_ok: bool,
    /// Has this window been opened?
    ///
    /// §572
    pub window_open: Box<[bool]>,
    /// Leftmost column position on screen.
    ///
    /// §572
    pub left_col: Box<[u16]>,
    /// Rightmost column position, plus 1.
    ///
    /// §572
    pub right_col: Box<[u16]>,
    /// Topmost row position on screen.
    ///
    /// §572
    pub top_row: Box<[u16]>,
    /// Bottommost row position, plus 1.
    ///
    /// §572
    pub bot_row: Box<[u16]>,
    /// Offset between user and screen columns.
    ///
    /// §572
    pub m_window: Box<[i32]>,
    /// Offset between user and screen rows.
    ///
    /// §572
    pub n_window: Box<[i32]>,
    /// It has been updated this often.
    ///
    /// §572
    pub window_time: Box<[i32]>,
    /// An array of [`black`]/[`white`] transitions.
    ///
    /// §579
    ///
    /// [`black`]: crate::edges::display::BLACK
    /// [`white`]: crate::edges::display::WHITE
    pub row_transition: Box<[u16]>,
}

impl Default for Display {
    fn default() -> Self {
        Display {
            screen_started: false,
            screen_ok: false,
            window_open: boxed(16),
            left_col: boxed(16),
            right_col: boxed(16),
            top_row: boxed(16),
            bot_row: boxed(16),
            m_window: boxed(16),
            n_window: boxed(16),
            window_time: boxed(16),
            row_transition: boxed(769),
        }
    }
}

impl Printer {
    /// Will be called only if [`init_screen`] returns `true`.
    ///
    /// §564
    ///
    /// [`init_screen`]: crate::edges::display::init_screen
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
        mut left_col: ScreenCol,
        mut right_col: ScreenCol,
        mut top_row: i32,
        mut bot_row: i32,
    ) {
        let mut r: i32 = 0;
        let mut c: ScreenCol = ScreenCol(0);
        self.log_file.write_ln();
        self.log_file.write_text(b"Calling BLANKRECTANGLE(");
        self.log_file.write_int(left_col.0, 1);
        self.log_file.write_char(b',');
        self.log_file.write_int(right_col.0, 1);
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
    pub fn paint_row(
        &mut self,
        mut r: i32,
        mut b: i32,
        a: &mut [u16],
        mut n: ScreenCol,
    ) {
        let mut k: ScreenCol = ScreenCol(0);
        let mut c: ScreenCol = ScreenCol(0);
        self.log_file.write_text(b"Calling PAINTROW(");
        self.log_file.write_int(r, 1);
        self.log_file.write_char(b',');
        self.log_file.write_int(b, 1);
        self.log_file.write_char(b';');
        for i0 in 0..=n.0 {
            k = ScreenCol(i0);
            self.log_file.write_int(ScreenCol((*a)[k.index()] as i32).0, 1);
            if k != n {
                self.log_file.write_char(b',');
            }
        }
        self.log_file.write_char(b')');
        self.log_file.write_ln();
    }
}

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
/// - [`blank_rectangle`] updates a buffer area in memory so that
/// all pixels in a specified rectangle will be set to the background color.
///
/// - [`paint_row`] assigns values to specified pixels in a row of
/// the buffer just mentioned, based on “transition” indices explained below.
///
/// - [`update_screen`] displays the current screen buffer; the
/// effects of [`blank_rectangle`] and [`paint_row`] commands may or may not
/// become visible until the next [`update_screen`] operation is performed.
/// (Thus, [`update_screen`] is analogous to `update_terminal`.)
///
/// The Pascal code here is a minimum version of `init_screen` and
/// [`update_screen`], usable on METAFONT installations that don’t
/// support screen output. If `init_screen` is changed to return `true`
/// instead of `false`, the other routines will simply log the fact
/// that they have been called; they won’t really display anything.
/// The standard test routines for METAFONT use this log information to check
/// that METAFONT is working properly, but the `wlog` instructions should be
/// removed from production versions of METAFONT.
///
/// §564
///
/// [`blank_rectangle`]: crate::print::Printer::blank_rectangle
/// [`paint_row`]: crate::print::Printer::paint_row
/// [`update_screen`]: crate::print::Printer::update_screen
pub fn init_screen() -> bool {
    let mut ret: bool = false;
    ret = false;
    ret
}

/// # Online graphic output
///
/// See [`edges::display`](crate::edges::display).
impl Mf {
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
        mut r0: Scaled,
        mut c0: Scaled,
        mut r1: Scaled,
        mut c1: Scaled,
        mut x: Scaled,
        mut y: Scaled,
    ) {
        let mut m: i32 = 0;
        let mut n: i32 = 0;
        if r0 < 0 {
            r0 = Scaled(0);
        } else {
            r0 = Scaled(round_unscaled(r0));
        };
        r1 = Scaled(round_unscaled(r1));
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
            c0 = Scaled(0);
        } else {
            c0 = Scaled(round_unscaled(c0));
        };
        c1 = Scaled(round_unscaled(c1));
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
        self.display.window_open[k as usize] = true;
        self.display.window_time[k as usize] = self.display.window_time[k as usize] + 1;
        self.display.left_col[k as usize] = c0.0 as u16;
        self.display.right_col[k as usize] = c1.0 as u16;
        self.display.top_row[k as usize] = r0.0 as u16;
        self.display.bot_row[k as usize] = r1.0 as u16;
        m = round_unscaled(x);
        n = round_unscaled(y) - 1;
        self.display.m_window[k as usize] = (c0 - Scaled(m)).0;
        self.display.n_window[k as usize] = (r0 + Scaled(n)).0;
        if !self.display.screen_started {
            self.display.screen_ok = init_screen();
            self.display.screen_started = true;
        }
        if self.display.screen_ok {
            self.printer.blank_rectangle(ScreenCol(c0.0), ScreenCol(c1.0), r0.0, r1.0);
            self.printer.update_screen();
        }
    }

    /// Now here comes METAFONT’s most complicated operation related to window
    /// display: Given the number `k` of an open window, the pixels of positive
    /// weight in [`cur_edges`] will be shown as [`black`] in the window; all other
    /// pixels will be shown as [`white`].
    ///
    /// §577
    ///
    /// [`black`]: crate::edges::display::BLACK
    /// [`cur_edges`]: field@crate::edges::Edges::cur_edges
    /// [`white`]: crate::edges::display::WHITE
    pub fn disp_edges(&mut self, mut k: i32) {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut already_there: bool = false;
        let mut r: i32 = 0;
        let mut n: ScreenCol = ScreenCol(0);
        let mut w: i32 = 0;
        let mut ww: i32 = 0;
        let mut b: i32 = 0;
        let mut m: i32 = 0;
        let mut mm: i32 = 0;
        let mut d: i32 = 0;
        let mut m_adjustment: i32 = 0;
        let mut right_edge: i32 = 0;
        let mut min_col: ScreenCol = ScreenCol(0);
        if self.display.screen_ok {
            if ScreenCol(self.display.left_col[k as usize] as i32)
                < ScreenCol(self.display.right_col[k as usize] as i32)
            {
                if (self.display.top_row[k as usize] as i32)
                    < self.display.bot_row[k as usize] as i32
                {
                    already_there = false;
                    if self.memory.last_window(self.edges.cur_edges) == k {
                        if self.memory.last_window_time(self.edges.cur_edges)
                            == self.display.window_time[k as usize]
                        {
                            already_there = true;
                        }
                    }
                    if !already_there {
                        self.printer
                            .blank_rectangle(
                                ScreenCol(self.display.left_col[k as usize] as i32),
                                ScreenCol(self.display.right_col[k as usize] as i32),
                                self.display.top_row[k as usize] as i32,
                                self.display.bot_row[k as usize] as i32,
                            );
                    }
                    m_adjustment = self.display.m_window[k as usize]
                        - self.memory.m_offset(self.edges.cur_edges);
                    right_edge = 8
                        * (ScreenCol(self.display.right_col[k as usize] as i32)
                            - m_adjustment)
                            .0;
                    min_col = ScreenCol(self.display.left_col[k as usize] as i32);
                    p = self.memory.link(self.edges.cur_edges);
                    r = self.display.n_window[k as usize]
                        - (self.memory.n_min(self.edges.cur_edges) - ZERO_FIELD);
                    while p != self.edges.cur_edges
                        && r >= self.display.top_row[k as usize] as i32
                    {
                        if r < self.display.bot_row[k as usize] as i32 {
                            'l30: {
                                if self.memory.unsorted(p) > 1 {
                                    self.memory.sort_edges(p);
                                } else if self.memory.unsorted(p) == 1 {
                                    if already_there {
                                        break 'l30;
                                    }
                                }
                                self.memory.set_unsorted(p, Pointer(1));
                                n = ScreenCol(0);
                                ww = 0;
                                m = -1;
                                w = 0;
                                q = self.memory.sorted(p);
                                self.display.row_transition[0] = min_col.0 as u16;
                                'l40: loop {
                                    if q == 30000 {
                                        d = right_edge;
                                    } else {
                                        d = self.memory.info(q).0;
                                    };
                                    mm = d / 8 + m_adjustment;
                                    if mm != m {
                                        if w <= 0 {
                                            if ww > 0 {
                                                if m > min_col.0 {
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
                                                    self.display.row_transition[n.index()] = m as u16;
                                                }
                                            }
                                        } else if ww <= 0 {
                                            if m > min_col.0 {
                                                if n == 0 {
                                                    b = BLACK;
                                                }
                                                n += 1;
                                                self.display.row_transition[n.index()] = m as u16;
                                            }
                                        }
                                        m = mm;
                                        w = ww;
                                    }
                                    if d >= right_edge {
                                        break 'l40;
                                    }
                                    ww = ww + d % 8 - ZERO_W;
                                    q = self.memory.link(q);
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
                                    self.display.row_transition[n.index()] = ScreenCol(
                                            self.display.right_col[k as usize] as i32,
                                        )
                                        .0 as u16;
                                } else if n == 0 {
                                    break 'l30;
                                }
                                let mut t0 = take(&mut self.display.row_transition);
                                let r1 = self.printer.paint_row(r, b, &mut t0, n);
                                self.display.row_transition = t0;
                                r1;
                            };
                        }
                        p = self.memory.link(p);
                        r -= 1;
                    }
                    self.printer.update_screen();
                    self.display.window_time[k as usize] = self
                        .display
                        .window_time[k as usize] + 1;
                    self.memory.set_last_window(self.edges.cur_edges, k);
                    self.memory
                        .set_last_window_time(
                            self.edges.cur_edges,
                            self.display.window_time[k as usize],
                        );
                }
            }
        }
    }
}
