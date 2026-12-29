//! Part 42: Hyphenation
//!
//! # §1103
//!
//! When a word `hc[1..hn]` has been set up to contain a candidate for hyphenation,
//! TeX first looks to see if it is in the user’s exception dictionary. If not,
//! hyphens are inserted based on patterns that appear within the given word,
//! using an algorithm due to Frank M. Liang.
//!
//! Let’s consider Liang’s method first, since it is much more interesting than the
//! exception-lookup routine.  The algorithm begins by setting `hyf[j]` to zero
//! for all `j`, and invalid characters are inserted into `hc[0]`
//! and `hc[hn+1]` to serve as delimiters. Then a reasonably fast method is
//! used to see which of a given set of patterns occurs in the word
//! `hc[0..(hn+1)]`. Each pattern `p_1…p_k` of length `k` has an associated
//! sequence of `k+1` numbers `n_0…n_k`; and if the pattern occurs in
//! `hc[(j+1)..(j+k)]`, TeX will set `hyf[j+i]:=(hyf[j+i],)` for
//! `0<=i<=k`. After this has been done for each pattern that occurs, a
//! discretionary hyphen will be inserted between `hc[j]` and `hc[j+1]` when
//! `hyf[j]` is odd, as we have already seen.
//!
//! The set of patterns `p_1…p_k` and associated numbers `n_0…n_k`
//! depends, of course, on the language whose words are being hyphenated, and
//! on the degree of hyphenation that is desired. A method for finding
//! appropriate `p`’s and `n`’s, from a given dictionary of words and acceptable
//! hyphenations, is discussed in Liang’s Ph.D. thesis (Stanford University,
//! 1983); TeX simply starts with the patterns and works from there.
//!
//! # §1104
//!
//! The patterns are stored in a compact table that is also efficient for
//! retrieval, using a variant of “trie memory” \[cf. *The Art of
//! Computer Programming 3* (1973), 481–505\]. We can find each pattern
//! `p_1…p_k` by letting `z_0` be one greater than the relevant language
//! index and then, for `1<=i<=k`,
//! setting `:=trie_link`; the pattern will be
//! identified by the number `z_k`. Since all the pattern information is
//! packed together into a single `trie_link` array, it is necessary to
//! prevent confusion between the data from inequivalent patterns, so another
//! table is provided such that `trie_char` for all `i`. There
//! is also a table `trie_op``(z_k)` to identify the numbers `n_0…n_k`
//! associated with `p_1…p_k`.
//!
//! Comparatively few different number sequences `n_0…n_k` actually occur,
//! since most of the `n`’s are generally zero. Therefore the number sequences
//! are encoded in such a way that `trie_op``(z_k)` is only one byte long.
//! If `trie_op()<>min_quarterword`, when `p_1…p_k` has matched
//! the letters in `hc[(l-k+1)..l]` of language `t`,
//! we perform all of the required operations
//! for this pattern by carrying out the following little program: Set
//! `v:=trie_op()`. Then set `v:=v+op_start[t]`,
//! `hyf[l-hyf_distance[v]]:=(hyf[l-hyf_distance[v]], hyf_num[v])`,
//! and `v:=hyf_next[v]`; repeat, if necessary, until `v=min_quarterword`.
//!
//! # §1107
//!
//! Assuming that these auxiliary tables have been set up properly, the
//! hyphenation algorithm is quite short. In the following code we set `hc[hn+2]`
//! to the impossible value 256, in order to guarantee that `hc[hn+3]` will
//! never be fetched.
//!
//! # §1109
//!
//! The exception table that is built by TeX’s `\hyphenation` primitive is
//! organized as an ordered hash table \[cf. Amble and Knuth, *The Computer
//! Journal 17* (1974), 135–142\] using linear probing. If `α` and
//! `β` are words, we will say that `α<β` if `|α|< |β|` or if `|α|=|β|` and
//! `α` is lexicographically smaller than `β`. (The notation `|α|` stands for the length of `α`.) The idea of ordered hashing
//! is to arrange the table so that a given word `α` can be sought by computing
//! a hash address `h=h(α)` and then looking in table positions `h`, `h-1`,
//! …, until encountering the first word `≤α`. If this word is
//! different from `α`, we can conclude that `α` is not in the table.
//!
//! The words in the table point to lists in `mem` that specify hyphen positions
//! in their `info` fields. The list for `c_1…c_n` contains the number `k` if
//! the word `c_1…c_n` has a discretionary hyphen between `c_k` and
//! `c_(k+1)`.
//!
//! # §1113
//!
//! The algorithm for exception lookup is quite simple, as soon as we have
//! a few more local variables to work with.
//!
//! # §1114
//!
//! First we compute the hash code `h`, then we search until we either
//! find the word or we don’t. Words from different languages are kept
//! separate by appending the language code to the string.
use super::*;
impl Tex {
    /// “downward” link in a trie.
    ///
    /// §1105
    pub fn trie_link(&self, p: i32) -> i32 {
        self.trie[p as usize].rh()
    }
    /// “downward” link in a trie.
    ///
    /// §1105
    pub fn set_trie_link(&mut self, p: i32, v: i32) {
        self.trie[p as usize].set_rh(v);
    }
    /// Character matched at this trie location.
    ///
    /// §1105
    pub fn trie_char(&self, p: i32) -> i32 {
        self.trie[p as usize].b1()
    }
    /// Character matched at this trie location.
    ///
    /// §1105
    pub fn set_trie_char(&mut self, p: i32, v: i32) {
        self.trie[p as usize].set_b1(v);
    }
    /// Program for hyphenation at this trie location.
    ///
    /// §1105
    pub fn trie_op(&self, p: i32) -> i32 {
        self.trie[p as usize].b0()
    }
    /// Program for hyphenation at this trie location.
    ///
    /// §1105
    pub fn set_trie_op(&mut self, p: i32, v: i32) {
        self.trie[p as usize].set_b0(v);
    }
    /// Enters new exceptions.
    ///
    /// We have now completed the hyphenation routine, so the `line_break` procedure
    /// is finished at last. Since the hyphenation exception table is fresh in our
    /// minds, it’s a good time to deal with the routine that adds new entries to it.
    ///
    /// When TeX has scanned ‘`\hyphenation`’, it calls on a procedure named
    /// `new_hyph_exceptions` to do the right thing.
    ///
    /// §1118
    pub fn new_hyph_exceptions(&mut self) {
        let mut n: i32 = 0;
        let mut j: i32 = 0;
        let mut h: i32 = 0;
        let mut k: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut s: i32 = 0;
        let mut t: i32 = 0;
        let mut u: i32 = 0;
        let mut v: i32 = 0;
        'l46: {
            self.scan_left_brace();
            if self.language() <= 0 {
                self.cur_lang = 0;
            } else if self.language() > 255 {
                self.cur_lang = 0;
            } else {
                self.cur_lang = self.language();
            };
            if self.trie_not_ready {
                self.hyph_index = 0;
                break 'l46;
            }
            if self.trie_char(self.hyph_start + self.cur_lang) != self.cur_lang {
                self.hyph_index = 0;
            } else {
                self.hyph_index = self.trie_link(self.hyph_start + self.cur_lang);
            };
        };
        n = 0;
        p = 0;
        loop {
            self.get_x_token();
            'l21_loop: loop {
                match self.cur_cmd {
                    LETTER | OTHER_CHAR | CHAR_GIVEN => {
                        if self.cur_chr == 45 {
                            if n < 63 {
                                q = self.get_avail();
                                self.set_link(q, p);
                                self.set_info(q, n);
                                p = q;
                            }
                        } else {
                            if self.hyph_index == 0 {
                                self.hc[0] = self.lc_code(self.cur_chr) as u16;
                            } else if self.trie_char(self.hyph_index + self.cur_chr)
                                != self.cur_chr
                            {
                                self.hc[0] = 0;
                            } else {
                                self.hc[0] = self.trie_op(self.hyph_index + self.cur_chr)
                                    as u16;
                            };
                            if self.hc[0] as i32 == 0 {
                                if self.interaction == ERROR_STOP_MODE {}
                                self.print_nl(264);
                                self.print(1348);
                                self.help_ptr = 2;
                                self.help_line[1] = 1349;
                                self.help_line[0] = 1350;
                                self.error();
                            } else if n < 63 {
                                n += 1;
                                self.hc[n as usize] = self.hc[0] as i32 as u16;
                            }
                        };
                    }
                    CHAR_NUM => {
                        self.scan_char_num();
                        self.cur_chr = self.cur_val;
                        self.cur_cmd = CHAR_GIVEN;
                        continue 'l21_loop;
                    }
                    SPACER | RIGHT_BRACE => {
                        if n > 1 {
                            n += 1;
                            self.hc[n as usize] = self.cur_lang as u16;
                            if self.pool_ptr + n > POOL_SIZE {
                                self.overflow(259, POOL_SIZE - self.init_pool_ptr);
                            }
                            h = 0;
                            for i0 in 1..=n {
                                j = i0;
                                h = (h + h + self.hc[j as usize] as i32) % HYPH_SIZE;
                                self.str_pool[self.pool_ptr as usize] = self.hc[j as usize]
                                    as i32 as u8;
                                self.pool_ptr += 1;
                            }
                            s = self.make_string();
                            if self.hyph_count == HYPH_SIZE {
                                self.overflow(1351, HYPH_SIZE);
                            }
                            self.hyph_count += 1;
                            while self.hyph_word[h as usize] != 0 {
                                'l45: {
                                    'l40: {
                                        k = self.hyph_word[h as usize];
                                        if self.length(k) < self.length(s) {
                                            break 'l40;
                                        }
                                        if self.length(k) > self.length(s) {
                                            break 'l45;
                                        }
                                        u = self.str_start[k as usize];
                                        v = self.str_start[s as usize];
                                        loop {
                                            if (self.str_pool[u as usize] as i32)
                                                < self.str_pool[v as usize] as i32
                                            {
                                                break 'l40;
                                            }
                                            if self.str_pool[u as usize] as i32
                                                > self.str_pool[v as usize] as i32
                                            {
                                                break 'l45;
                                            }
                                            u += 1;
                                            v += 1;
                                            if u == self.str_start[(k + 1) as usize] {
                                                break;
                                            }
                                        };
                                    };
                                    q = self.hyph_list[h as usize];
                                    self.hyph_list[h as usize] = p;
                                    p = q;
                                    t = self.hyph_word[h as usize];
                                    self.hyph_word[h as usize] = s;
                                    s = t;
                                };
                                if h > 0 {
                                    h -= 1;
                                } else {
                                    h = HYPH_SIZE;
                                };
                            }
                            self.hyph_word[h as usize] = s;
                            self.hyph_list[h as usize] = p;
                        }
                        if self.cur_cmd == RIGHT_BRACE {
                            return;
                        }
                        n = 0;
                        p = 0;
                    }
                    _ => {
                        if self.interaction == ERROR_STOP_MODE {}
                        self.print_nl(264);
                        self.print(770);
                        self.print_esc(1344);
                        self.print(1345);
                        self.help_ptr = 2;
                        self.help_line[1] = 1346;
                        self.help_line[0] = 1347;
                        self.error();
                    }
                };
                break 'l21_loop;
            };
        };
    }
}
