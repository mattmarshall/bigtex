//! Part 41: Post-hyphenation
//!
//! # §1084
//!
//! If a hyphen may be inserted between `hc[j]` and `hc[j+1]`, the hyphenation
//! procedure will set `hyf[j]` to some small odd number. But before we look
//! at TeX’s hyphenation procedure, which is independent of the rest of the
//! line-breaking algorithm, let us consider what we will do with the hyphens
//! it finds, since it is better to work on this part of the program before
//! forgetting what `ha` and `hb`, etc., are all about.
//!
//! # §1086
//!
//! TeX will never insert a hyphen that has fewer than
//! `\lefthyphenmin` letters before it or fewer than
//! `\righthyphenmin` after it; hence, a short word has
//! comparatively little chance of being hyphenated. If no hyphens have
//! been found, we can save time by not having to make any changes to the
//! paragraph.
//!
//! # §1087
//!
//! If hyphens are in fact going to be inserted, TeX first deletes the
//! subsequence of nodes between `ha` and `hb`. An attempt is made to
//! preserve the effect that implicit boundary characters and punctuation marks
//! had on ligatures inside the hyphenated word, by storing a left boundary or
//! preceding character in `hu[0]` and by storing a possible right boundary
//! in `bchar`. We set `j:=0` if `hu[0]` is to be part of the reconstruction;
//! otherwise `j:=1`.
//! The variable `s` will point to the tail of the current hlist, and
//! `q` will point to the node following `hb`, so that
//! things can be hooked up after we reconstitute the hyphenated word.
//!
//! # §1088
//!
//! We must now face the fact that the battle is not over, even though the
//! hyphens have been found: The process of reconstituting a word can be nontrivial
//! because ligatures might change when a hyphen is present. *The TeXbook*
//! discusses the difficulties of the word “difficult”, and
//! the discretionary material surrounding a
//! hyphen can be considerably more complex than that. Suppose
//! `abcdef` is a word in a font for which the only ligatures are `bc`,
//! `cd`, `de`, and `ef`. If this word permits hyphenation
//! between `b` and `c`, the two patterns with and without hyphenation are
//! `a b - cd ef` and `a bc de f`.
//! Thus the insertion of a hyphen might cause effects to ripple arbitrarily
//! far into the rest of the word. A further complication arises if additional
//! hyphens appear together with such rippling, e.g., if the word in the
//! example just given could also be hyphenated between `c` and `d`; TeX avoids this by simply ignoring the additional hyphens in such weird cases.
//!
//! Still further complications arise in the presence of ligatures that do not
//! delete the original characters. When punctuation precedes the word being
//! hyphenated, TeX’s method is not perfect under all possible scenarios,
//! because punctuation marks and letters can propagate information back and forth.
//! For example, suppose the original pre-hyphenation pair
//! `*a` changes to `*y` via a `?=:` ligature, which changes to `xy`
//! via a `=:?` ligature; if `p_(a-1)=x` and `p_a=y`, the reconstitution
//! procedure isn’t smart enough to obtain `xy` again. In such cases the
//! font designer should include a ligature that goes from `xa` to `xy`.
//!
//! # §1089
//!
//! The processing is facilitated by a subroutine called `reconstitute`. Given
//! a string of characters `x_j…x_n`, there is a smallest index `m≥j`
//! such that the “translation” of `x_j…x_n` by ligatures and kerning
//! has the form `y_1…y_t` followed by the translation of `x_(m+1)…x_n`,
//! where `y_1…y_t` is some nonempty sequence of character, ligature, and
//! kern nodes. We call `x_j…x_m` a “cut prefix” of `x_j…x_n`.
//! For example, if `x_1x_2x_3=fly`, and if the font contains ‘fl’ as a
//! ligature and a kern between ‘fl’ and ‘y’, then `m=2`, `t=2`, and `y_1` will
//! be a ligature node for ‘fl’ followed by an appropriate kern node `y_2`.
//! In the most common case, `x_j` forms no ligature with `x_(j+1)` and we
//! simply have `m=j`, `y_1=x_j`. If `m<n` we can repeat the procedure on
//! `x_(m+1)…x_n` until the entire translation has been found.
//!
//! The `reconstitute` function returns the integer `m` and puts the nodes
//! `y_1…y_t` into a linked list starting at `link(hold_head)`,
//! getting the input `x_j…x_n` from the `hu` array. If `x_j=256`,
//! we consider `x_j` to be an implicit left boundary character; in this
//! case `j` must be strictly less than `n`. There is a
//! parameter `bchar`, which is either 256 or an implicit right boundary character
//! assumed to be present just following `x_n`. (The value `hu[n+1]` is never
//! explicitly examined, but the algorithm imagines that `bchar` is there.)
//!
//! If there exists an index `k` in the range `j≤k≤m` such that `hyf[k]`
//! is odd and such that the result of `reconstitute` would have been different
//! if `x_(k+1)` had been `hchar`, then `reconstitute` sets `hyphen_passed`
//! to the smallest such `k`. Otherwise it sets `hyphen_passed` to zero.
//!
//! A special convention is used in the case `j=0`: Then we assume that the
//! translation of `hu[0]` appears in a special list of charnodes starting at
//! `init_list`; moreover, if `init_lig` is `true`, then `hu[0]` will be
//! a ligature character, involving a left boundary if `init_lft` is `true`.
//! This facility is provided for cases when a hyphenated
//! word is preceded by punctuation (like single or double quotes) that might
//! affect the translation of the beginning of the word.
//!
//! # §1091
//!
//! The reconstitution procedure shares many of the global data structures
//! by which TeX has processed the words before they were hyphenated.
//! There is an implied “cursor” between characters `cur_l` and `cur_r`;
//! these characters will be tested for possible ligature activity. If
//! `ligature_present` then `cur_l` is a ligature character formed from the
//! original characters following `cur_q` in the current translation list.
//! There is a “ligature stack” between the cursor and character `j+1`,
//! consisting of pseudo-ligature nodes linked together by their `link` fields.
//! This stack is normally empty unless a ligature command has created a new
//! character that will need to be processed later. A pseudo-ligature is
//! a special node having a `character` field that represents a potential
//! ligature and a `lig_ptr` field that points to a `char_node` or is `null`.
//! We have
//!
//! ~~~text
//! |cur_r|=\cases{|character(lig_stack)|,&if |lig_stack>null|;\cr
//!   |qi(hu[j+1])|,&if |lig_stack=null| and |j<n|;\cr
//!   bchar,&if |lig_stack=null| and |j=n|.\cr}
//! ~~~
//!
//! # §1093
//!
//! We may want to look at the lig/kern program twice, once for a hyphen
//! and once for a normal letter. (The hyphen might appear after the letter
//! in the program, so we’d better not try to look for both at once.)
//!
//! # §1096
//!
//! Okay, we’re ready to insert the potential hyphenations that were found.
//! When the following program is executed, we want to append the word
//! `hu[1..hn]` after node `ha`, and node `q` should be appended to the result.
//! During this process, the variable `i` will be a temporary
//! index into `hu`; the variable `j` will be an index to our current position
//! in `hu`; the variable `l` will be the counterpart of `j`, in a discretionary
//! branch; the variable `r` will point to new nodes being created; and
//! we need a few new local variables:
//!
//! # §1097
//!
//! When the following code is performed, `hyf[0]` and `hyf[hn]` will be zero.
//!
//! # §1098
//!
//! In this repeat loop we will insert another discretionary if `hyf[j-1]` is
//! odd, when both branches of the previous discretionary end at position `j-1`.
//! Strictly speaking, we aren’t justified in doing this, because we don’t know
//! that a hyphen after `j-1` is truly independent of those branches. But in almost
//! all applications we would rather not lose a potentially valuable hyphenation
//! point. (Consider the word ‘difficult’, where the letter ‘c’ is in position `j`.)
//!
//! # §1099
//!
//! The new hyphen might combine with the previous character via ligature
//! or kern. At this point we have `l-1<=i<j` and `i<hn`.
//!
//! # §1100
//!
//! The synchronization algorithm begins with `l=i+1<=j`.
//!
//! # §1102
//!
//! Ligature insertion can cause a word to grow exponentially in size. Therefore
//! we must test the size of `r_count` here, even though the hyphenated text
//! was at most 63 characters long.
use super::*;
impl Tex {
    /// §1090
    pub fn reconstitute(
        &mut self,
        mut j: i32,
        mut n: i32,
        mut bchar: i32,
        mut hchar: i32,
    ) -> i32 {
        let mut ret: i32 = 0;
        let mut p: i32 = 0;
        let mut t: i32 = 0;
        let mut q: FourQuarters = zero();
        let mut cur_rh: i32 = 0;
        let mut test_char: i32 = 0;
        let mut w: i32 = 0;
        let mut k: i32 = 0;
        self.hyphen_passed = 0;
        t = 4999995;
        w = 0;
        self.set_link(4999995, 0);
        self.cur_l = self.hu[j as usize] as i32;
        self.cur_q = t;
        if j == 0 {
            self.ligature_present = self.init_lig;
            p = self.init_list;
            if self.ligature_present {
                self.lft_hit = self.init_lft;
            }
            while p > 0 {
                let t0 = self.get_avail();
                self.set_link(t, t0);
                t = self.link(t);
                self.set_type(t, self.hf);
                self.set_subtype(t, self.subtype(p));
                p = self.link(p);
            }
        } else if self.cur_l < 256 {
            let t1 = self.get_avail();
            self.set_link(t, t1);
            t = self.link(t);
            self.set_type(t, self.hf);
            self.set_subtype(t, self.cur_l);
        }
        self.lig_stack = 0;
        if j < n {
            self.cur_r = self.hu[(j + 1) as usize] as i32;
        } else {
            self.cur_r = bchar;
        };
        if odd(self.hyf[j as usize] as i32) {
            cur_rh = hchar;
        } else {
            cur_rh = 256;
        };
        'l22_loop: loop {
            'l30: {
                if self.cur_l == 256 {
                    k = self.bchar_label[self.hf as usize];
                    if k == NON_ADDRESS {
                        break 'l30;
                    } else {
                        q = self.font_info[k as usize].qqqq();
                    };
                } else {
                    q = self
                        .font_info[(self.char_base[self.hf as usize] + self.cur_l)
                            as usize]
                        .qqqq();
                    if q.b2() % 4 != LIG_TAG {
                        break 'l30;
                    }
                    k = self.lig_kern_base[self.hf as usize] + q.b3();
                    q = self.font_info[k as usize].qqqq();
                    if q.b0() > 128 {
                        k = self.lig_kern_base[self.hf as usize] + 256 * q.b2()
                            + q.b3();
                        q = self.font_info[k as usize].qqqq();
                    }
                };
                if cur_rh < 256 {
                    test_char = cur_rh;
                } else {
                    test_char = self.cur_r;
                };
                loop {
                    if q.b1() == test_char {
                        if q.b0() <= 128 {
                            if cur_rh < 256 {
                                self.hyphen_passed = j;
                                hchar = 256;
                                cur_rh = 256;
                                continue 'l22_loop;
                            } else {
                                if hchar < 256 {
                                    if odd(self.hyf[j as usize] as i32) {
                                        self.hyphen_passed = j;
                                        hchar = 256;
                                    }
                                }
                                if q.b2() < 128 {
                                    if self.cur_l == 256 {
                                        self.lft_hit = true;
                                    }
                                    if j == n {
                                        if self.lig_stack == 0 {
                                            self.rt_hit = true;
                                        }
                                    }
                                    if self.interrupt != 0 {
                                        self.pause_for_instructions();
                                    }
                                    match q.b2() {
                                        1 | 5 => {
                                            self.cur_l = q.b3();
                                            self.ligature_present = true;
                                        }
                                        2 | 6 => {
                                            self.cur_r = q.b3();
                                            if self.lig_stack > 0 {
                                                self.set_subtype(self.lig_stack, self.cur_r);
                                            } else {
                                                self.lig_stack = self.new_lig_item(self.cur_r);
                                                if j == n {
                                                    bchar = 256;
                                                } else {
                                                    p = self.get_avail();
                                                    self.set_lig_ptr(self.lig_stack, p);
                                                    self.set_subtype(p, self.hu[(j + 1) as usize] as i32);
                                                    self.set_type(p, self.hf);
                                                };
                                            };
                                        }
                                        3 => {
                                            self.cur_r = q.b3();
                                            p = self.lig_stack;
                                            self.lig_stack = self.new_lig_item(self.cur_r);
                                            self.set_link(self.lig_stack, p);
                                        }
                                        7 | 11 => {
                                            if self.ligature_present {
                                                p = self
                                                    .new_ligature(self.hf, self.cur_l, self.link(self.cur_q));
                                                if self.lft_hit {
                                                    self.set_subtype(p, 2);
                                                    self.lft_hit = false;
                                                }
                                                if false {
                                                    if self.lig_stack == 0 {
                                                        self.set_subtype(p, self.subtype(p) + 1);
                                                        self.rt_hit = false;
                                                    }
                                                }
                                                self.set_link(self.cur_q, p);
                                                t = p;
                                                self.ligature_present = false;
                                            }
                                            self.cur_q = t;
                                            self.cur_l = q.b3();
                                            self.ligature_present = true;
                                        }
                                        _ => {
                                            self.cur_l = q.b3();
                                            self.ligature_present = true;
                                            if self.lig_stack > 0 {
                                                if self.lig_ptr(self.lig_stack) > 0 {
                                                    self.set_link(t, self.lig_ptr(self.lig_stack));
                                                    t = self.link(t);
                                                    j += 1;
                                                }
                                                p = self.lig_stack;
                                                self.lig_stack = self.link(p);
                                                self.free_node(p, SMALL_NODE_SIZE);
                                                if self.lig_stack == 0 {
                                                    if j < n {
                                                        self.cur_r = self.hu[(j + 1) as usize] as i32;
                                                    } else {
                                                        self.cur_r = bchar;
                                                    };
                                                    if odd(self.hyf[j as usize] as i32) {
                                                        cur_rh = hchar;
                                                    } else {
                                                        cur_rh = 256;
                                                    };
                                                } else {
                                                    self.cur_r = self.subtype(self.lig_stack);
                                                };
                                            } else if j == n {
                                                break 'l30;
                                            } else {
                                                let t3 = self.get_avail();
                                                self.set_link(t, t3);
                                                t = self.link(t);
                                                self.set_type(t, self.hf);
                                                self.set_subtype(t, self.cur_r);
                                                j += 1;
                                                if j < n {
                                                    self.cur_r = self.hu[(j + 1) as usize] as i32;
                                                } else {
                                                    self.cur_r = bchar;
                                                };
                                                if odd(self.hyf[j as usize] as i32) {
                                                    cur_rh = hchar;
                                                } else {
                                                    cur_rh = 256;
                                                };
                                            };
                                        }
                                    };
                                    if q.b2() > 4 {
                                        if q.b2() != 7 {
                                            break 'l30;
                                        }
                                    }
                                    continue 'l22_loop;
                                }
                                w = self
                                    .font_info[(self.kern_base[self.hf as usize] + 256 * q.b2()
                                        + q.b3()) as usize]
                                    .int();
                                break 'l30;
                            };
                        }
                    }
                    if q.b0() >= 128 {
                        if cur_rh == 256 {
                            break 'l30;
                        } else {
                            cur_rh = 256;
                            continue 'l22_loop;
                        };
                    }
                    k = k + q.b0() + 1;
                    q = self.font_info[k as usize].qqqq();
                };
            };
            if self.ligature_present {
                p = self.new_ligature(self.hf, self.cur_l, self.link(self.cur_q));
                if self.lft_hit {
                    self.set_subtype(p, 2);
                    self.lft_hit = false;
                }
                if self.rt_hit {
                    if self.lig_stack == 0 {
                        self.set_subtype(p, self.subtype(p) + 1);
                        self.rt_hit = false;
                    }
                }
                self.set_link(self.cur_q, p);
                t = p;
                self.ligature_present = false;
            }
            if w != 0 {
                let t2 = self.new_kern(w);
                self.set_link(t, t2);
                t = self.link(t);
                w = 0;
            }
            if self.lig_stack > 0 {
                self.cur_q = t;
                self.cur_l = self.subtype(self.lig_stack);
                self.ligature_present = true;
                if self.lig_ptr(self.lig_stack) > 0 {
                    self.set_link(t, self.lig_ptr(self.lig_stack));
                    t = self.link(t);
                    j += 1;
                }
                p = self.lig_stack;
                self.lig_stack = self.link(p);
                self.free_node(p, SMALL_NODE_SIZE);
                if self.lig_stack == 0 {
                    if j < n {
                        self.cur_r = self.hu[(j + 1) as usize] as i32;
                    } else {
                        self.cur_r = bchar;
                    };
                    if odd(self.hyf[j as usize] as i32) {
                        cur_rh = hchar;
                    } else {
                        cur_rh = 256;
                    };
                } else {
                    self.cur_r = self.subtype(self.lig_stack);
                };
                continue 'l22_loop;
            }
            ret = j;
            break 'l22_loop;
        };
        ret
    }
}
