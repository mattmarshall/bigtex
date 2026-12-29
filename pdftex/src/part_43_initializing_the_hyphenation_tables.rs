//! Part 43: Initializing the hyphenation tables
//!
//! # §1126
//!
//! The trie for TeX’s hyphenation algorithm is built from a sequence of
//! patterns following a `\patterns` specification. Such a specification
//! is allowed only in `INITEX`, since the extra memory for auxiliary tables
//! and for the initialization program itself would only clutter up the
//! production version of TeX with a lot of deadwood.
//!
//! The first step is to build a trie that is linked, instead of packed
//! into sequential storage, so that insertions are readily made.
//! After all patterns have been processed, `INITEX`
//! compresses the linked trie by identifying common subtries. Finally the
//! trie is packed into the efficient sequential form that the hyphenation
//! algorithm actually uses.
//!
//! # §1127
//!
//! Before we discuss trie building in detail, let’s consider the simpler
//! problem of creating the `hyf_distance`, `hyf_num`, and `hyf_next` arrays.
//!
//! Suppose, for example, that TeX reads the pattern ‘`ab2cde1`’. This is
//! a pattern of length 5, with `n_0…n_5=0 0 2 0 0 1` in the
//! notation above. We want the corresponding `trie_op` code `v` to have
//! `hyf_distance[v]=3`, `hyf_num[v]=2`, and `hyf_next[v]=`,
//! where the auxiliary `trie_op` code `v^′` has
//! `hyf_distance[]=0`, `hyf_num[]=1`, and
//! `hyf_next[]=min_quarterword`.
//!
//! TeX computes an appropriate value `v` with the `new_trie_op` subroutine
//! below, by setting
//!
//! ~~~text
//! :=new_trie_op(0,1,min_quarterword),    v:=new_trie_op(3,2,).
//! ~~~
//!
//! This subroutine looks up its three
//! parameters in a special hash table, assigning a new value only if these
//! three have not appeared before for the current language.
//!
//! The hash table is called `trie_op_hash`, and the number of entries it contains
//! is `trie_op_ptr`.
//!
//! # §1129
//!
//! After `new_trie_op` has compressed the necessary opcode information,
//! plenty of information is available to unscramble the data into the
//! final form needed by our hyphenation algorithm.
//!
//! # §1130
//!
//! Before we forget how to initialize the data structures that have been
//! mentioned so far, let’s write down the code that gets them started.
//!
//! # §1131
//!
//! The linked trie that is used to preprocess hyphenation patterns appears
//! in several global arrays. Each node represents an instruction of the form
//! “if you see character `c`, then perform operation `o`, move to the
//! next character, and go to node `l`; otherwise go to node `r`.”
//! The four quantities `c`, `o`, `l`, and `r` are stored in four arrays
//! `trie_c`, `trie_o`, `trie_l`, and `trie_r`. The root of the trie
//! is `trie_l[0]`, and the number of nodes is `trie_ptr`. Null trie
//! pointers are represented by zero. To initialize the trie, we simply
//! set `trie_l[0]` and `trie_ptr` to zero. We also set `trie_c[0]` to some
//! arbitrary value, since the algorithm may access it.
//!
//! The algorithms maintain the condition
//!
//! ~~~text
//! trie_c[trie_r[z]]>trie_c[z]    whenever z<>0 and trie_r[z]<>0;
//! ~~~
//!
//! in other words, sibling nodes are
//! ordered by their `c` fields.
//!
//! # §1134
//!
//! The compressed trie will be packed into the `trie` array using a
//! “top-down first-fit” procedure. This is a little tricky, so the reader
//! should pay close attention: The `trie_hash` array is cleared to zero
//! again and renamed `trie_ref` for this phase of the operation; later on,
//! `trie_ref[p]` will be nonzero only if the linked trie node `p` is the
//! smallest character
//! in a family and if the characters `c` of that family have been allocated to
//! locations `trie_ref[p]+c` in the `trie` array. Locations of `trie` that
//! are in use will have `trie_link=0`, while the unused holes in `trie`
//! will be doubly linked with `trie_link` pointing to the next larger vacant
//! location and `trie_back` pointing to the next smaller one. This double
//! linking will have been carried out only as far as `trie_max`, where
//! `trie_max` is the largest index of `trie` that will be needed.
//! To save time at the low end of the trie, we maintain array entries
//! `trie_min[c]` pointing to the smallest hole that is greater than `c`.
//! Another array `trie_taken` tells whether or not a given location is
//! equal to `trie_ref[p]` for some `p`; this array is used to ensure that
//! distinct nodes in the compressed trie will have distinct `trie_ref`
//! entries.
//!
//! # §1135
//!
//! Each time `\patterns` appears, it contributes further patterns to
//! the future trie, which will be built only when hyphenation is attempted or
//! when a format file is dumped. The boolean variable `trie_not_ready`
//! will change to `false` when the trie is compressed; this will disable
//! further patterns.
//!
//! # §1136
//!
//! Here is how the trie-compression data structures are initialized.
//! If storage is tight, it would be possible to overlap `trie_op_hash`,
//! `trie_op_lang`, and `trie_op_val` with `trie`, `trie_hash`, and `trie_taken`,
//! because we finish with the former just before we need the latter.
//!
//! # §1138
//!
//! By making sure that `trie_max` is at least `h+256`, we can be sure that
//! `trie_max>z`, since `h=z-c`. It follows that location `trie_max` will
//! never be occupied in `trie`, and we will have `trie_max>=trie_link(z)`.
//!
//! # §1142
//!
//! When the whole trie has been allocated into the sequential table, we
//! must go through it once again so that `trie` contains the correct
//! information. Null pointers in the linked trie will be represented by the
//! value 0, which properly implements an “empty” family.
//!
//! # §1145
//!
//! Novices are not supposed to be using `\patterns`, so the error
//! messages are terse. (Note that all error messages appear in TeX’s string
//! pool, even if they are used only by `INITEX`.)
//!
//! # §1147
//!
//! When the following code comes into play, the pattern `p_1…p_k`
//! appears in `hc[1..k]`, and the corresponding sequence of numbers `n_0…n_k` appears in `hyf[0..k]`.
use super::*;
impl Tex {
    /// Root of the linked trie.
    ///
    /// §1131
    pub fn trie_root(&self) -> i32 {
        self.trie_l[0]
    }
    /// Root of the linked trie.
    ///
    /// §1131
    pub fn set_trie_root(&mut self, v: i32) {
        self.trie_l[0] = v;
    }
    /// Backward links in `trie` holes.
    ///
    /// §1134
    pub fn trie_back(&self, p: i32) -> i32 {
        self.trie[p as usize].lh()
    }
    /// Backward links in `trie` holes.
    ///
    /// §1134
    pub fn set_trie_back(&mut self, p: i32, v: i32) {
        self.trie[p as usize].set_lh(v);
    }
    /// It’s tempting to remove the `overflow` stops in the following procedure;
    /// `new_trie_op` could return `min_quarterword` (thereby simply ignoring
    /// part of a hyphenation pattern) instead of aborting the job. However, that would
    /// lead to different hyphenation results on different installations of TeX using the same patterns. The `overflow` stops are necessary for portability
    /// of patterns.
    ///
    /// §1128
    pub fn new_trie_op(&mut self, mut d: i32, mut n: i32, mut v: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut h: i32 = 0;
        let mut u: i32 = 0;
        let mut l: i32 = 0;
        h = (n + 313 * d + 361 * v + 1009 * self.cur_lang).abs()
            % (TRIE_OP_SIZE + TRIE_OP_SIZE) - TRIE_OP_SIZE;
        loop {
            l = self.trie_op_hash[(h + 35111) as usize] as i32;
            if l == 0 {
                if self.trie_op_ptr == TRIE_OP_SIZE {
                    self.overflow(1352, TRIE_OP_SIZE);
                }
                u = self.trie_used[self.cur_lang as usize] as i32;
                if u == MAX_QUARTERWORD {
                    self.overflow(1353, 255);
                }
                self.trie_op_ptr += 1;
                u += 1;
                self.trie_used[self.cur_lang as usize] = u as u16;
                self.hyf_distance[(self.trie_op_ptr - 1) as usize] = d as u8;
                self.hyf_num[(self.trie_op_ptr - 1) as usize] = n as u8;
                self.hyf_next[(self.trie_op_ptr - 1) as usize] = v as u16;
                self.trie_op_lang[(self.trie_op_ptr - 1) as usize] = self.cur_lang
                    as u8;
                self.trie_op_hash[(h + 35111) as usize] = self.trie_op_ptr as u16;
                self.trie_op_val[(self.trie_op_ptr - 1) as usize] = u as u16;
                ret = u;
                return ret;
            }
            if self.hyf_distance[(l - 1) as usize] as i32 == d
                && self.hyf_num[(l - 1) as usize] as i32 == n
                && self.hyf_next[(l - 1) as usize] as i32 == v
                && self.trie_op_lang[(l - 1) as usize] as i32 == self.cur_lang
            {
                ret = self.trie_op_val[(l - 1) as usize] as i32;
                return ret;
            }
            if h > -TRIE_OP_SIZE {
                h -= 1;
            } else {
                h = TRIE_OP_SIZE;
            };
        };
        ret
    }
    /// Converts to a canonical form.
    ///
    /// Let us suppose that a linked trie has already been constructed.
    /// Experience shows that we can often reduce its size by recognizing common
    /// subtries; therefore another hash table is introduced for this purpose,
    /// somewhat similar to `trie_op_hash`. The new hash table will be
    /// initialized to zero.
    ///
    /// The function `trie_node(p)` returns `p` if `p` is distinct from other nodes
    /// that it has seen, otherwise it returns the number of the first equivalent
    /// node that it has seen.
    ///
    /// Notice that we might make subtries equivalent even if they correspond to
    /// patterns for different languages, in which the trie ops might mean quite
    /// different things. That’s perfectly all right.
    ///
    /// §1132
    pub fn trie_node(&mut self, mut p: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut h: i32 = 0;
        let mut q: i32 = 0;
        h = (self.trie_c[p as usize] as i32 + 1009 * self.trie_o[p as usize] as i32
            + 2718 * self.trie_l[p as usize] + 3142 * self.trie_r[p as usize])
            .abs() % TRIE_SIZE;
        loop {
            q = self.trie_hash[h as usize];
            if q == 0 {
                self.trie_hash[h as usize] = p;
                ret = p;
                return ret;
            }
            if self.trie_c[q as usize] as i32 == self.trie_c[p as usize] as i32
                && self.trie_o[q as usize] as i32 == self.trie_o[p as usize] as i32
                && self.trie_l[q as usize] == self.trie_l[p as usize]
                && self.trie_r[q as usize] == self.trie_r[p as usize]
            {
                ret = q;
                return ret;
            }
            if h > 0 {
                h -= 1;
            } else {
                h = TRIE_SIZE;
            };
        };
        ret
    }
    /// A neat recursive procedure is now able to compress a trie by
    /// traversing it and applying `trie_node` to its nodes in “bottom up”
    /// fashion. We will compress the entire trie by clearing `trie_hash` to
    /// zero and then saying ‘`trie_root:=compress_trie(trie_root)`’.
    ///
    /// §1133
    pub fn compress_trie(&mut self, mut p: i32) -> i32 {
        let mut ret: i32 = 0;
        if p == 0 {
            ret = 0;
        } else {
            self.trie_l[p as usize] = self.compress_trie(self.trie_l[p as usize]);
            self.trie_r[p as usize] = self.compress_trie(self.trie_r[p as usize]);
            ret = self.trie_node(p);
        };
        ret
    }
    /// Packs a family into `trie`.
    ///
    /// The `first_fit` procedure finds the smallest hole `z` in `trie` such that
    /// a trie family starting at a given node `p` will fit into vacant positions
    /// starting at `z`. If `c=trie_c[p]`, this means that location `z-c` must
    /// not already be taken by some other family, and that `z-c+`
    /// must be vacant for all characters `c^′` in the family. The procedure
    /// sets `trie_ref[p]` to `z-c` when the first fit has been found.
    ///
    /// §1137
    pub fn first_fit(&mut self, mut p: i32) {
        let mut h: i32 = 0;
        let mut z: i32 = 0;
        let mut q: i32 = 0;
        let mut c: i32 = 0;
        let mut l: i32 = 0;
        let mut r: i32 = 0;
        let mut ll: i32 = 0;
        c = self.trie_c[p as usize] as i32;
        z = self.trie_min[c as usize];
        'l40: loop {
            'l45: {
                h = z - c;
                if self.trie_max < h + 256 {
                    if TRIE_SIZE <= h + 256 {
                        self.overflow(1354, TRIE_SIZE);
                    }
                    loop {
                        self.trie_max += 1;
                        self.trie_taken[(self.trie_max - 1) as usize] = false;
                        self.set_trie_link(self.trie_max, self.trie_max + 1);
                        self.set_trie_back(self.trie_max, self.trie_max - 1);
                        if self.trie_max == h + 256 {
                            break;
                        }
                    };
                }
                if self.trie_taken[(h - 1) as usize] {
                    break 'l45;
                }
                q = self.trie_r[p as usize];
                while q > 0 {
                    if self.trie_link(h + self.trie_c[q as usize] as i32) == 0 {
                        break 'l45;
                    }
                    q = self.trie_r[q as usize];
                }
                break 'l40;
            };
            z = self.trie_link(z);
        };
        self.trie_taken[(h - 1) as usize] = true;
        self.trie_hash[p as usize] = h;
        q = p;
        loop {
            z = h + self.trie_c[q as usize] as i32;
            l = self.trie_back(z);
            r = self.trie_link(z);
            self.set_trie_back(r, l);
            self.set_trie_link(l, r);
            self.set_trie_link(z, 0);
            if l < 256 {
                if z < 256 {
                    ll = z;
                } else {
                    ll = 256;
                };
                loop {
                    self.trie_min[l as usize] = r;
                    l += 1;
                    if l == ll {
                        break;
                    }
                };
            }
            q = self.trie_r[q as usize];
            if q == 0 {
                break;
            }
        };
    }
    /// Pack subtries of a family.
    ///
    /// To pack the entire linked trie, we use the following recursive procedure.
    ///
    /// §1141
    pub fn trie_pack(&mut self, mut p: i32) {
        let mut q: i32 = 0;
        loop {
            q = self.trie_l[p as usize];
            if q > 0 && self.trie_hash[q as usize] == 0 {
                self.first_fit(q);
                self.trie_pack(q);
            }
            p = self.trie_r[p as usize];
            if p == 0 {
                break;
            }
        };
    }
    /// Moves `p` and its siblings into `trie`.
    ///
    /// The fixing-up procedure is, of course, recursive. Since the linked trie
    /// usually has overlapping subtries, the same data may be moved several
    /// times; but that causes no harm, and at most as much work is done as it
    /// took to build the uncompressed trie.
    ///
    /// §1143
    pub fn trie_fix(&mut self, mut p: i32) {
        let mut q: i32 = 0;
        let mut c: i32 = 0;
        let mut z: i32 = 0;
        z = self.trie_hash[p as usize];
        loop {
            q = self.trie_l[p as usize];
            c = self.trie_c[p as usize] as i32;
            self.set_trie_link(z + c, self.trie_hash[q as usize]);
            self.set_trie_char(z + c, c);
            self.set_trie_op(z + c, self.trie_o[p as usize] as i32);
            if q > 0 {
                self.trie_fix(q);
            }
            p = self.trie_r[p as usize];
            if p == 0 {
                break;
            }
        };
    }
    /// Initializes the hyphenation pattern data.
    ///
    /// Now let’s go back to the easier problem, of building the linked
    /// trie.  When `INITEX` has scanned the ‘`\patterns`’ control
    /// sequence, it calls on `new_patterns` to do the right thing.
    ///
    /// §1144
    pub fn new_patterns(&mut self) {
        let mut k: i32 = 0;
        let mut l: i32 = 0;
        let mut digit_sensed: bool = false;
        let mut v: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut first_child: bool = false;
        let mut c: i32 = 0;
        if self.trie_not_ready {
            if self.language() <= 0 {
                self.cur_lang = 0;
            } else if self.language() > 255 {
                self.cur_lang = 0;
            } else {
                self.cur_lang = self.language();
            };
            self.scan_left_brace();
            k = 0;
            self.hyf[0] = 0;
            digit_sensed = false;
            'l30: loop {
                self.get_x_token();
                match self.cur_cmd {
                    LETTER | OTHER_CHAR => {
                        if digit_sensed || self.cur_chr < 48 || self.cur_chr > 57 {
                            if self.cur_chr == 46 {
                                self.cur_chr = 0;
                            } else {
                                self.cur_chr = self.lc_code(self.cur_chr);
                                if self.cur_chr == 0 {
                                    if self.interaction == ERROR_STOP_MODE {}
                                    self.print_nl(264);
                                    self.print(1360);
                                    self.help_ptr = 1;
                                    self.help_line[0] = 1359;
                                    self.error();
                                }
                            };
                            if k < 63 {
                                k += 1;
                                self.hc[k as usize] = self.cur_chr as u16;
                                self.hyf[k as usize] = 0;
                                digit_sensed = false;
                            }
                        } else if k < 63 {
                            self.hyf[k as usize] = (self.cur_chr - 48) as u8;
                            digit_sensed = true;
                        }
                    }
                    SPACER | RIGHT_BRACE => {
                        if k > 0 {
                            if self.hc[1] as i32 == 0 {
                                self.hyf[0] = 0;
                            }
                            if self.hc[k as usize] as i32 == 0 {
                                self.hyf[k as usize] = 0;
                            }
                            l = k;
                            v = MIN_QUARTERWORD;
                            'l31: loop {
                                if self.hyf[l as usize] as i32 != 0 {
                                    v = self.new_trie_op(k - l, self.hyf[l as usize] as i32, v);
                                }
                                if l > 0 {
                                    l -= 1;
                                } else {
                                    break 'l31;
                                };
                            };
                            q = 0;
                            self.hc[0] = self.cur_lang as u16;
                            while l <= k {
                                c = self.hc[l as usize] as i32;
                                l += 1;
                                p = self.trie_l[q as usize];
                                first_child = true;
                                while p > 0 && c > self.trie_c[p as usize] as i32 {
                                    q = p;
                                    p = self.trie_r[q as usize];
                                    first_child = false;
                                }
                                if p == 0 || c < self.trie_c[p as usize] as i32 {
                                    if self.trie_ptr == TRIE_SIZE {
                                        self.overflow(1354, TRIE_SIZE);
                                    }
                                    self.trie_ptr += 1;
                                    self.trie_r[self.trie_ptr as usize] = p;
                                    p = self.trie_ptr;
                                    self.trie_l[p as usize] = 0;
                                    if first_child {
                                        self.trie_l[q as usize] = p;
                                    } else {
                                        self.trie_r[q as usize] = p;
                                    };
                                    self.trie_c[p as usize] = c as u8;
                                    self.trie_o[p as usize] = MIN_QUARTERWORD as u16;
                                }
                                q = p;
                            }
                            if self.trie_o[q as usize] as i32 != MIN_QUARTERWORD {
                                if self.interaction == ERROR_STOP_MODE {}
                                self.print_nl(264);
                                self.print(1361);
                                self.help_ptr = 1;
                                self.help_line[0] = 1359;
                                self.error();
                            }
                            self.trie_o[q as usize] = v as u16;
                        }
                        if self.cur_cmd == RIGHT_BRACE {
                            break 'l30;
                        }
                        k = 0;
                        self.hyf[0] = 0;
                        digit_sensed = false;
                    }
                    _ => {
                        if self.interaction == ERROR_STOP_MODE {}
                        self.print_nl(264);
                        self.print(1358);
                        self.print_esc(1356);
                        self.help_ptr = 1;
                        self.help_line[0] = 1359;
                        self.error();
                    }
                };
            };
            if self.saving_hyph_codes() > 0 {
                c = self.cur_lang;
                first_child = false;
                p = 0;
                loop {
                    q = p;
                    p = self.trie_r[q as usize];
                    if p == 0 || c <= self.trie_c[p as usize] as i32 {
                        break;
                    }
                };
                if p == 0 || c < self.trie_c[p as usize] as i32 {
                    if self.trie_ptr == TRIE_SIZE {
                        self.overflow(1354, TRIE_SIZE);
                    }
                    self.trie_ptr += 1;
                    self.trie_r[self.trie_ptr as usize] = p;
                    p = self.trie_ptr;
                    self.trie_l[p as usize] = 0;
                    if first_child {
                        self.trie_l[q as usize] = p;
                    } else {
                        self.trie_r[q as usize] = p;
                    };
                    self.trie_c[p as usize] = c as u8;
                    self.trie_o[p as usize] = MIN_QUARTERWORD as u16;
                }
                q = p;
                p = self.trie_l[q as usize];
                first_child = true;
                for i0 in 0..=255 {
                    c = i0;
                    if self.lc_code(c) > 0 || c == 255 && first_child {
                        if p == 0 {
                            if self.trie_ptr == TRIE_SIZE {
                                self.overflow(1354, TRIE_SIZE);
                            }
                            self.trie_ptr += 1;
                            self.trie_r[self.trie_ptr as usize] = p;
                            p = self.trie_ptr;
                            self.trie_l[p as usize] = 0;
                            if first_child {
                                self.trie_l[q as usize] = p;
                            } else {
                                self.trie_r[q as usize] = p;
                            };
                            self.trie_c[p as usize] = c as u8;
                            self.trie_o[p as usize] = MIN_QUARTERWORD as u16;
                        } else {
                            self.trie_c[p as usize] = c as u8;
                        };
                        self.trie_o[p as usize] = self.lc_code(c) as u16;
                        q = p;
                        p = self.trie_r[q as usize];
                        first_child = false;
                    }
                }
                if first_child {
                    self.trie_l[q as usize] = 0;
                } else {
                    self.trie_r[q as usize] = 0;
                };
            }
        } else {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(264);
            self.print(1355);
            self.print_esc(1356);
            self.help_ptr = 1;
            self.help_line[0] = 1357;
            self.error();
            let t1 = self.scan_toks(false, false);
            self.set_link(4999987, t1);
            self.flush_list(self.def_ref);
        };
    }
    /// Finally we put everything together: Here is how the trie gets to its
    /// final, efficient form.
    /// The following packing routine is rigged so that the root of the linked
    /// tree gets mapped into location 1 of `trie`, as required by the hyphenation
    /// algorithm. This happens because the first call of `first_fit` will
    /// “take” location 1.
    ///
    /// §1150
    pub fn init_trie(&mut self) {
        let mut p: i32 = 0;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut t: i32 = 0;
        let mut r: i32 = 0;
        let mut s: i32 = 0;
        let mut h: TwoHalves = zero();
        self.op_start[0] = 0;
        for i0 in 1..=255 {
            j = i0;
            self.op_start[j as usize] = (self.op_start[(j - 1) as usize] as i32
                + self.trie_used[(j - 1) as usize] as i32) as u16;
        }
        for i1 in 1..=self.trie_op_ptr {
            j = i1;
            self.trie_op_hash[(j + 35111) as usize] = (self
                .op_start[self.trie_op_lang[(j - 1) as usize] as i32 as usize] as i32
                + self.trie_op_val[(j - 1) as usize] as i32) as u16;
        }
        for i2 in 1..=self.trie_op_ptr {
            j = i2;
            while self.trie_op_hash[(j + 35111) as usize] as i32 > j {
                k = self.trie_op_hash[(j + 35111) as usize] as i32;
                t = self.hyf_distance[(k - 1) as usize] as i32;
                self.hyf_distance[(k - 1) as usize] = self
                    .hyf_distance[(j - 1) as usize] as i32 as u8;
                self.hyf_distance[(j - 1) as usize] = t as u8;
                t = self.hyf_num[(k - 1) as usize] as i32;
                self.hyf_num[(k - 1) as usize] = self.hyf_num[(j - 1) as usize]
                    as i32 as u8;
                self.hyf_num[(j - 1) as usize] = t as u8;
                t = self.hyf_next[(k - 1) as usize] as i32;
                self.hyf_next[(k - 1) as usize] = self.hyf_next[(j - 1) as usize]
                    as i32 as u16;
                self.hyf_next[(j - 1) as usize] = t as u16;
                self.trie_op_hash[(j + 35111) as usize] = self
                    .trie_op_hash[(k + 35111) as usize] as i32 as u16;
                self.trie_op_hash[(k + 35111) as usize] = k as u16;
            }
        }
        for i3 in 0..=TRIE_SIZE {
            p = i3;
            self.trie_hash[p as usize] = 0;
        }
        let t4 = self.compress_trie(self.hyph_root());
        self.set_hyph_root(t4);
        let t5 = self.compress_trie(self.trie_root());
        self.set_trie_root(t5);
        for i6 in 0..=self.trie_ptr {
            p = i6;
            self.trie_hash[p as usize] = 0;
        }
        for i7 in 0..=255 {
            p = i7;
            self.trie_min[p as usize] = p + 1;
        }
        self.set_trie_link(0, 1);
        self.trie_max = 0;
        if self.trie_root() != 0 {
            self.first_fit(self.trie_root());
            self.trie_pack(self.trie_root());
        }
        if self.hyph_root() != 0 {
            if self.trie_root() == 0 {
                for i8 in 0..=255 {
                    p = i8;
                    self.trie_min[p as usize] = p + 2;
                }
            }
            self.first_fit(self.hyph_root());
            self.trie_pack(self.hyph_root());
            self.hyph_start = self.trie_hash[self.hyph_root() as usize];
        }
        h.set_rh(0);
        h.set_b0(MIN_QUARTERWORD);
        h.set_b1(MIN_QUARTERWORD);
        if self.trie_max == 0 {
            for i9 in 0..=256 {
                r = i9;
                self.trie[r as usize] = h;
            }
            self.trie_max = 256;
        } else {
            if self.hyph_root() > 0 {
                self.trie_fix(self.hyph_root());
            }
            if self.trie_root() > 0 {
                self.trie_fix(self.trie_root());
            }
            r = 0;
            loop {
                s = self.trie_link(r);
                self.trie[r as usize] = h;
                r = s;
                if r > self.trie_max {
                    break;
                }
            };
        };
        self.set_trie_char(0, 63);
        self.trie_not_ready = false;
    }
}
