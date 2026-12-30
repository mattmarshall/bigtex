//! Checking for ligature loops.
//!
//! Methods of [`Tftopl`]:
//!
//! - [`hash_input`](crate::Tftopl::hash_input): Enter data for character `c` and command `i`.
//!
//! # Checking for ligature loops
//!
//! Part 6 of the book, §88 to §95.
//!
//! ## §88
//!
//! We have programmed almost everything but the most interesting calculation of
//! all, which has been saved for last as a special treat. TeX’s extended ligature
//! mechanism allows unwary users to specify sequences of ligature replacements
//! that never terminate. For example, the pair of commands
//!
//! ~~~text
//! (/LIG $x$ $y$) (/LIG $y$ $x$)
//! ~~~
//!
//! alternately replaces character `x` by character `y` and vice versa. A similar
//! loop occurs if `(LIG/ $z$ $y$)` occurs in the program for `x` and
//! `(LIG/ $z$ $x$)` occurs in the program for `y`.
//!
//! More complicated loops are also possible. For example, suppose the ligature
//! programs for `x` and `y` are
//!
//! ~~~text
//! \vcenter{\halign{#\hfil\cr
//! \.{(LABEL $x$)(/LIG/ $z$ $w$)(/LIG/> $w$ $y$)} \dots,\cr
//! \.{(LABEL $y$)(LIG $w$ $x$)} \dots;\cr}}
//! ~~~
//!
//! then the adjacent characters `xz` change to `xwz`, `xywz`, `xxz`, `xxwz`,
//! …, ad infinitum.
//!
//! ## §89
//!
//! To detect such loops, `TFtoPL` attempts to evaluate the function
//! `f(x,y)` for all character pairs `x` and `y`, where `f` is defined as
//! follows: If the current character is `x` and the next character is
//! `y`, we say the “cursor” is between `x` and `y`; when the cursor
//! first moves past `y`, the character immediately to its left is
//! `f(x,y)`. This function is defined if and only if no infinite loop is
//! generated when the cursor is between `x` and `y`.
//!
//! The function `f(x,y)` can be defined recursively. It turns out that all pairs
//! `(x,y)` belong to one of five classes. The simplest class has `f(x,y)=y`; this
//! happens if there’s no ligature between `x` and `y`, or in the cases
//! `LIG/>` and `/LIG/>>`. Another simple class arises when there’s a
//! `LIG` or `/LIG>` between `x` and `y`, generating the character `z`;
//! then `f(x,y)=z`. Otherwise we always have `f(x,y)` equal to
//! either `f(x,z)` or `f(z,y)` or `f(f(x,z),y)`, where `z` is the inserted
//! ligature character.
//!
//! The first two of these classes can be merged; we can also consider
//! `(x,y)` to belong to the simple class when `f(x,y)` has been evaluated.
//! For technical reasons we allow `x` to be 256 (for the boundary character
//! at the left) or 257 (in cases when an error has been detected).
//!
//! For each pair `(x,y)` having a ligature program step, we store
//! `(x,y)` in a hash table from which the values `z` and [`class`] can be read.
//!
//! ## §93
//!
//! We must store kern commands as well as ligature commands, because the former
//! might make the latter inapplicable.
//!
//! [`class`]: field@crate::characters::loops::LigatureLoops::class

use crate::Tftopl;
use crate::config::HASH_SIZE;
use crate::format::KERN_FLAG;
use crate::metrics::Index;
use pascal_rt::boxed;

/// `f(x,y)=f(f(x,z),y)`.
///
/// §89
pub const BOTH_Z: i32 = 3;

/// `f(x,y)=f(z,y)`.
///
/// §89
pub const LEFT_Z: i32 = 1;

/// `f(x,y)` is being evaluated.
///
/// §89
pub const PENDING: i32 = 4;

/// `f(x,y)=f(x,z)`.
///
/// §89
pub const RIGHT_Z: i32 = 2;

/// `f(x,y)=z`.
///
/// §89
pub const SIMPLE: i32 = 0;

/// Checking for ligature loops.
pub struct LigatureLoops {
    /// `256x+y+1` for `x≤257` and `y≤255`.
    ///
    /// §89
    pub hash: Box<[i32]>,
    /// §89
    pub class: Box<[u8]>,
    /// §89
    pub lig_z: Box<[u16]>,
    /// The number of nonzero entries in [`hash`].
    ///
    /// §89
    ///
    /// [`hash`]: field@crate::characters::loops::LigatureLoops::hash
    pub hash_ptr: i32,
    /// List of those nonzero entries.
    ///
    /// §89
    pub hash_list: Box<[u16]>,
    /// Indices into the hash table.
    ///
    /// §89
    pub h: i32,
    /// Indices into the hash table.
    ///
    /// §89
    pub hh: i32,
    /// Problematic ligature pair.
    ///
    /// §89
    pub x_lig_cycle: i32,
    /// Problematic ligature pair.
    ///
    /// §89
    pub y_lig_cycle: i32,
}

impl Default for LigatureLoops {
    fn default() -> Self {
        LigatureLoops {
            hash: boxed(5004),
            class: boxed(5004),
            lig_z: boxed(5004),
            hash_ptr: 0,
            hash_list: boxed(5004),
            h: 0,
            hh: 0,
            x_lig_cycle: 0,
            y_lig_cycle: 0,
        }
    }
}

impl LigatureLoops {
    /// Compute `f(x,y)` with hashtable lookup.
    ///
    /// Evaluation of `f(x,y)` is handled by two mutually recursive procedures.
    /// Kind of a neat algorithm, generalizing a depth-first search.
    ///
    /// §94
    pub fn eval(&mut self, mut x: Index, mut y: Index) -> Index {
        let mut ret: Index = Index(0);
        let mut key: i32 = 0;
        key = (256 * x.0 + y + 1).0;
        self.h = 1009 * key % HASH_SIZE;
        while self.hash[self.h as usize] > key {
            if self.h > 0 {
                self.h -= 1;
            } else {
                self.h = HASH_SIZE;
            };
        }
        if self.hash[self.h as usize] < key {
            ret = y;
        } else {
            ret = self.f(Index(self.h), x, y);
        };
        ret
    }

    /// Pascal’s beastly convention for `forward` declarations prevents us from
    /// saying `function f(h,x,y:index):index` here.
    ///
    /// §95
    pub fn f(&mut self, mut h: Index, mut x: Index, mut y: Index) -> Index {
        let mut ret: Index = Index(0);
        match self.class[h.index()] as i32 {
            SIMPLE => {}
            LEFT_Z => {
                self.class[h.index()] = PENDING as u8;
                self.lig_z[h.index()] = self
                    .eval(Index(self.lig_z[h.index()] as i32), y)
                    .0 as u16;
                self.class[h.index()] = SIMPLE as u8;
            }
            RIGHT_Z => {
                self.class[h.index()] = PENDING as u8;
                self.lig_z[h.index()] = self
                    .eval(x, Index(self.lig_z[h.index()] as i32))
                    .0 as u16;
                self.class[h.index()] = SIMPLE as u8;
            }
            BOTH_Z => {
                self.class[h.index()] = PENDING as u8;
                self.lig_z[h.index()] = {
                    let t0 = self.eval(x, Index(self.lig_z[h.index()] as i32));
                    self.eval(t0, y)
                }
                    .0 as u16;
                self.class[h.index()] = SIMPLE as u8;
            }
            PENDING => {
                self.x_lig_cycle = x.0;
                self.y_lig_cycle = y.0;
                self.lig_z[h.index()] = 257;
                self.class[h.index()] = SIMPLE as u8;
            }
            _ => {}
        };
        ret = Index(self.lig_z[h.index()] as i32);
        ret
    }
}

/// # Checking for ligature loops
///
/// See [`characters::loops`](crate::characters::loops).
impl Tftopl {
    /// Enter data for character `c` and command `i`.
    ///
    /// We use an “ordered hash table” with linear probing, because such a table
    /// is efficient when the lookup of a random key tends to be unsuccessful.
    ///
    /// §92
    pub fn hash_input(&mut self) {
        let mut cc: i32 = 0;
        let mut zz: i32 = 0;
        let mut y: i32 = 0;
        let mut key: i32 = 0;
        let mut t: i32 = 0;
        if self.loops.hash_ptr == HASH_SIZE {
            return;
        }
        self.characters.k = Index(4 * (self.metrics.lig_kern_base + self.characters.i));
        y = self.metrics.tfm[((self.characters.k + 1).0 + 1000) as usize] as i32;
        t = self.metrics.tfm[((self.characters.k + 2).0 + 1000) as usize] as i32;
        cc = SIMPLE;
        zz = self.metrics.tfm[((self.characters.k + 3).0 + 1000) as usize] as i32;
        if t >= KERN_FLAG {
            zz = y;
        } else {
            match t {
                0 | 6 => {}
                5 | 11 => {
                    zz = y;
                }
                1 | 7 => {
                    cc = LEFT_Z;
                }
                2 => {
                    cc = RIGHT_Z;
                }
                3 => {
                    cc = BOTH_Z;
                }
                _ => {}
            };
        };
        key = 256 * self.characters.c + y + 1;
        self.loops.h = 1009 * key % HASH_SIZE;
        while self.loops.hash[self.loops.h as usize] > 0 {
            if self.loops.hash[self.loops.h as usize] <= key {
                if self.loops.hash[self.loops.h as usize] == key {
                    return;
                }
                t = self.loops.hash[self.loops.h as usize];
                self.loops.hash[self.loops.h as usize] = key;
                key = t;
                t = self.loops.class[self.loops.h as usize] as i32;
                self.loops.class[self.loops.h as usize] = cc as u8;
                cc = t;
                t = Index(self.loops.lig_z[self.loops.h as usize] as i32).0;
                self.loops.lig_z[self.loops.h as usize] = zz as u16;
                zz = t;
            }
            if self.loops.h > 0 {
                self.loops.h -= 1;
            } else {
                self.loops.h = HASH_SIZE;
            };
        }
        self.loops.hash[self.loops.h as usize] = key;
        self.loops.class[self.loops.h as usize] = cc as u8;
        self.loops.lig_z[self.loops.h as usize] = zz as u16;
        self.loops.hash_ptr += 1;
        self.loops.hash_list[self.loops.hash_ptr as usize] = self.loops.h as u16;
    }
}
