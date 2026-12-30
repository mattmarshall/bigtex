//! The hyphenation patterns.
//!
//! Methods of [`Tex`]:
//!
//! - [`new_hyph_exceptions`](crate::Tex::new_hyph_exceptions): Enters new exceptions.
//! - [`new_patterns`](crate::Tex::new_patterns): Initializes the hyphenation pattern data.
//!
//! # Hyphenation
//!
//! Part 42 of the book, §1103 to §1125.
//!
//! ## §1103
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
//! ## §1104
//!
//! The patterns are stored in a compact table that is also efficient for
//! retrieval, using a variant of “trie memory” \[cf. *The Art of
//! Computer Programming 3* (1973), 481–505\]. We can find each pattern
//! `p_1…p_k` by letting `z_0` be one greater than the relevant language
//! index and then, for `1<=i<=k`,
//! setting `:=trie_link`; the pattern will be
//! identified by the number `z_k`. Since all the pattern information is
//! packed together into a single [`trie_link`] array, it is necessary to
//! prevent confusion between the data from inequivalent patterns, so another
//! table is provided such that [`trie_char`] for all `i`. There
//! is also a table [`trie_op`]`(z_k)` to identify the numbers `n_0…n_k`
//! associated with `p_1…p_k`.
//!
//! Comparatively few different number sequences `n_0…n_k` actually occur,
//! since most of the `n`’s are generally zero. Therefore the number sequences
//! are encoded in such a way that [`trie_op`]`(z_k)` is only one byte long.
//! If `trie_op()<>min_quarterword`, when `p_1…p_k` has matched
//! the letters in `hc[(l-k+1)..l]` of language `t`,
//! we perform all of the required operations
//! for this pattern by carrying out the following little program: Set
//! `v:=trie_op()`. Then set `v:=v+op_start[t]`,
//! `hyf[l-hyf_distance[v]]:=(hyf[l-hyf_distance[v]], hyf_num[v])`,
//! and `v:=hyf_next[v]`; repeat, if necessary, until `v=min_quarterword`.
//!
//! ## §1107
//!
//! Assuming that these auxiliary tables have been set up properly, the
//! hyphenation algorithm is quite short. In the following code we set `hc[hn+2]`
//! to the impossible value 256, in order to guarantee that `hc[hn+3]` will
//! never be fetched.
//!
//! ## §1109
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
//! The words in the table point to lists in [`mem`] that specify hyphen positions
//! in their [`info`] fields. The list for `c_1…c_n` contains the number `k` if
//! the word `c_1…c_n` has a discretionary hyphen between `c_k` and
//! `c_(k+1)`.
//!
//! ## §1113
//!
//! The algorithm for exception lookup is quite simple, as soon as we have
//! a few more local variables to work with.
//!
//! ## §1114
//!
//! First we compute the hash code `h`, then we search until we either
//! find the word or we don’t. Words from different languages are kept
//! separate by appending the language code to the string.
//!
//! # Initializing the hyphenation tables
//!
//! Part 43 of the book, §1126 to §1150.
//!
//! ## §1126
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
//! ## §1127
//!
//! Before we discuss trie building in detail, let’s consider the simpler
//! problem of creating the [`hyf_distance`], [`hyf_num`], and [`hyf_next`] arrays.
//!
//! Suppose, for example, that TeX reads the pattern ‘`ab2cde1`’. This is
//! a pattern of length 5, with `n_0…n_5=0 0 2 0 0 1` in the
//! notation above. We want the corresponding [`trie_op`] code `v` to have
//! `hyf_distance[v]=3`, `hyf_num[v]=2`, and `hyf_next[v]=`,
//! where the auxiliary [`trie_op`] code `v^′` has
//! `hyf_distance[]=0`, `hyf_num[]=1`, and
//! `hyf_next[]=min_quarterword`.
//!
//! TeX computes an appropriate value `v` with the [`new_trie_op`] subroutine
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
//! The hash table is called [`trie_op_hash`], and the number of entries it contains
//! is [`trie_op_ptr`].
//!
//! ## §1129
//!
//! After [`new_trie_op`] has compressed the necessary opcode information,
//! plenty of information is available to unscramble the data into the
//! final form needed by our hyphenation algorithm.
//!
//! ## §1130
//!
//! Before we forget how to initialize the data structures that have been
//! mentioned so far, let’s write down the code that gets them started.
//!
//! ## §1131
//!
//! The linked trie that is used to preprocess hyphenation patterns appears
//! in several global arrays. Each node represents an instruction of the form
//! “if you see character `c`, then perform operation `o`, move to the
//! next character, and go to node `l`; otherwise go to node `r`.”
//! The four quantities `c`, `o`, `l`, and `r` are stored in four arrays
//! [`trie_c`], [`trie_o`], [`trie_l`], and [`trie_r`]. The root of the trie
//! is `trie_l[0]`, and the number of nodes is [`trie_ptr`]. Null trie
//! pointers are represented by zero. To initialize the trie, we simply
//! set `trie_l[0]` and [`trie_ptr`] to zero. We also set `trie_c[0]` to some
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
//! ## §1134
//!
//! The compressed trie will be packed into the [`trie`] array using a
//! “top-down first-fit” procedure. This is a little tricky, so the reader
//! should pay close attention: The [`trie_hash`] array is cleared to zero
//! again and renamed `trie_ref` for this phase of the operation; later on,
//! `trie_ref[p]` will be nonzero only if the linked trie node `p` is the
//! smallest character
//! in a family and if the characters `c` of that family have been allocated to
//! locations `trie_ref[p]+c` in the [`trie`] array. Locations of [`trie`] that
//! are in use will have `trie_link=0`, while the unused holes in [`trie`]
//! will be doubly linked with [`trie_link`] pointing to the next larger vacant
//! location and [`trie_back`] pointing to the next smaller one. This double
//! linking will have been carried out only as far as [`trie_max`], where
//! [`trie_max`] is the largest index of [`trie`] that will be needed.
//! To save time at the low end of the trie, we maintain array entries
//! `trie_min[c]` pointing to the smallest hole that is greater than `c`.
//! Another array [`trie_taken`] tells whether or not a given location is
//! equal to `trie_ref[p]` for some `p`; this array is used to ensure that
//! distinct nodes in the compressed trie will have distinct `trie_ref`
//! entries.
//!
//! ## §1135
//!
//! Each time `\patterns` appears, it contributes further patterns to
//! the future trie, which will be built only when hyphenation is attempted or
//! when a format file is dumped. The boolean variable [`trie_not_ready`]
//! will change to `false` when the trie is compressed; this will disable
//! further patterns.
//!
//! ## §1136
//!
//! Here is how the trie-compression data structures are initialized.
//! If storage is tight, it would be possible to overlap [`trie_op_hash`],
//! [`trie_op_lang`], and [`trie_op_val`] with [`trie`], [`trie_hash`], and [`trie_taken`],
//! because we finish with the former just before we need the latter.
//!
//! ## §1138
//!
//! By making sure that [`trie_max`] is at least `h+256`, we can be sure that
//! `trie_max>z`, since `h=z-c`. It follows that location [`trie_max`] will
//! never be occupied in [`trie`], and we will have `trie_max>=trie_link(z)`.
//!
//! ## §1142
//!
//! When the whole trie has been allocated into the sequential table, we
//! must go through it once again so that [`trie`] contains the correct
//! information. Null pointers in the linked trie will be represented by the
//! value 0, which properly implements an “empty” family.
//!
//! ## §1145
//!
//! Novices are not supposed to be using `\patterns`, so the error
//! messages are terse. (Note that all error messages appear in TeX’s string
//! pool, even if they are used only by `INITEX`.)
//!
//! ## §1147
//!
//! When the following code comes into play, the pattern `p_1…p_k`
//! appears in `hc[1..k]`, and the corresponding sequence of numbers `n_0…n_k` appears in `hyf[0..k]`.
//!
//! [`hyf_distance`]: field@crate::paragraph::patterns::Patterns::hyf_distance
//! [`hyf_next`]: field@crate::paragraph::patterns::Patterns::hyf_next
//! [`hyf_num`]: field@crate::paragraph::patterns::Patterns::hyf_num
//! [`info`]: crate::memory::Memory::info
//! [`mem`]: field@crate::memory::Memory::mem
//! [`new_trie_op`]: crate::paragraph::patterns::Patterns::new_trie_op
//! [`trie`]: field@crate::paragraph::patterns::Patterns::trie
//! [`trie_back`]: crate::paragraph::patterns::Patterns::trie_back
//! [`trie_c`]: field@crate::paragraph::patterns::Patterns::trie_c
//! [`trie_char`]: crate::paragraph::patterns::Patterns::trie_char
//! [`trie_hash`]: field@crate::paragraph::patterns::Patterns::trie_hash
//! [`trie_l`]: field@crate::paragraph::patterns::Patterns::trie_l
//! [`trie_link`]: crate::paragraph::patterns::Patterns::trie_link
//! [`trie_max`]: field@crate::paragraph::patterns::Patterns::trie_max
//! [`trie_not_ready`]: field@crate::paragraph::patterns::Patterns::trie_not_ready
//! [`trie_o`]: field@crate::paragraph::patterns::Patterns::trie_o
//! [`trie_op`]: crate::paragraph::patterns::Patterns::trie_op
//! [`trie_op_hash`]: field@crate::paragraph::patterns::Patterns::trie_op_hash
//! [`trie_op_lang`]: field@crate::paragraph::patterns::Patterns::trie_op_lang
//! [`trie_op_ptr`]: field@crate::paragraph::patterns::Patterns::trie_op_ptr
//! [`trie_op_val`]: field@crate::paragraph::patterns::Patterns::trie_op_val
//! [`trie_ptr`]: field@crate::paragraph::patterns::Patterns::trie_ptr
//! [`trie_r`]: field@crate::paragraph::patterns::Patterns::trie_r
//! [`trie_taken`]: field@crate::paragraph::patterns::Patterns::trie_taken

use crate::Tex;
use crate::config::{HYPH_SIZE, POOL_SIZE, TRIE_OP_SIZE, TRIE_SIZE};
use crate::strings::{PoolPointer, StrNumber};
use crate::errors::{ERROR_STOP_MODE, Exit};
use crate::memory::Pointer;
use crate::memory::word::{MAX_QUARTERWORD, MIN_QUARTERWORD, TwoHalves};
use crate::commands::{CHAR_GIVEN, CHAR_NUM, LETTER, OTHER_CHAR, RIGHT_BRACE, SPACER};
use crate::paragraph::hyphenate::Hyphenator;
use crate::etex::Etex;
use pascal_rt::{boxed, index, zero};

/// An index into `trie`.
///
/// §1104
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TriePointer(pub i32);

index!(TriePointer);

/// The hyphenation patterns.
pub struct Patterns {
    /// [`trie_link`], [`trie_char`], [`trie_op`].
    ///
    /// §1105
    ///
    /// [`trie_char`]: crate::paragraph::patterns::Patterns::trie_char
    /// [`trie_link`]: crate::paragraph::patterns::Patterns::trie_link
    /// [`trie_op`]: crate::paragraph::patterns::Patterns::trie_op
    pub trie: Box<[TwoHalves]>,
    /// Position `k-j` of `n_j`.
    ///
    /// §1105
    pub hyf_distance: Box<[u8]>,
    /// Value of `n_j`.
    ///
    /// §1105
    pub hyf_num: Box<[u8]>,
    /// Continuation code.
    ///
    /// §1105
    pub hyf_next: Box<[u16]>,
    /// Offset for current language.
    ///
    /// §1105
    pub op_start: Box<[u16]>,
    /// Exception words.
    ///
    /// §1110
    pub hyph_word: Box<[StrNumber]>,
    /// Lists of hyphen positions.
    ///
    /// §1110
    pub hyph_list: Box<[Pointer]>,
    /// The number of words in the exception dictionary.
    ///
    /// §1110
    pub hyph_count: i32,
    /// Trie op codes for quadruples.
    ///
    /// §1127
    pub trie_op_hash: Box<[u16]>,
    /// Largest opcode used so far for this language.
    ///
    /// §1127
    pub trie_used: Box<[u16]>,
    /// Language part of a hashed quadruple.
    ///
    /// §1127
    pub trie_op_lang: Box<[u8]>,
    /// Opcode corresponding to a hashed quadruple.
    ///
    /// §1127
    pub trie_op_val: Box<[u16]>,
    /// Number of stored ops so far.
    ///
    /// §1127
    pub trie_op_ptr: i32,
    /// Characters to match.
    ///
    /// §1131
    pub trie_c: Box<[u8]>,
    /// Operations to perform.
    ///
    /// §1131
    pub trie_o: Box<[u16]>,
    /// Left subtrie links.
    ///
    /// §1131
    pub trie_l: Box<[TriePointer]>,
    /// Right subtrie links.
    ///
    /// §1131
    pub trie_r: Box<[TriePointer]>,
    /// The number of nodes in the trie.
    ///
    /// §1131
    pub trie_ptr: TriePointer,
    /// Used to identify equivalent subtries.
    ///
    /// §1131
    pub trie_hash: Box<[TriePointer]>,
    /// Does a family start here?
    ///
    /// §1134
    pub trie_taken: Box<[bool]>,
    /// The first possible slot for each character.
    ///
    /// §1134
    pub trie_min: Box<[TriePointer]>,
    /// Largest location used in [`trie`].
    ///
    /// §1134
    ///
    /// [`trie`]: field@crate::paragraph::patterns::Patterns::trie
    pub trie_max: TriePointer,
    /// Is the trie still in linked form?
    ///
    /// §1134
    pub trie_not_ready: bool,
}

impl Default for Patterns {
    fn default() -> Self {
        Patterns {
            trie: boxed(1100001),
            hyf_distance: boxed(35111),
            hyf_num: boxed(35111),
            hyf_next: boxed(35111),
            op_start: boxed(256),
            hyph_word: boxed(8192),
            hyph_list: boxed(8192),
            hyph_count: 0,
            trie_op_hash: boxed(70223),
            trie_used: boxed(256),
            trie_op_lang: boxed(35111),
            trie_op_val: boxed(35111),
            trie_op_ptr: 0,
            trie_c: boxed(1100001),
            trie_o: boxed(1100001),
            trie_l: boxed(1100001),
            trie_r: boxed(1100001),
            trie_ptr: TriePointer(0),
            trie_hash: boxed(1100001),
            trie_taken: boxed(1100000),
            trie_min: boxed(256),
            trie_max: TriePointer(0),
            trie_not_ready: false,
        }
    }
}

impl Patterns {
    /// “downward” link in a trie.
    ///
    /// §1105
    pub fn trie_link(&self, p: TriePointer) -> TriePointer {
        TriePointer(self.trie[p.index()].rh())
    }

    /// “downward” link in a trie.
    ///
    /// §1105
    pub fn set_trie_link(&mut self, p: TriePointer, v: TriePointer) {
        self.trie[p.index()].set_rh(v.0);
    }

    /// Character matched at this trie location.
    ///
    /// §1105
    pub fn trie_char(&self, p: TriePointer) -> i32 {
        self.trie[p.index()].b1()
    }

    /// Character matched at this trie location.
    ///
    /// §1105
    pub fn set_trie_char(&mut self, p: TriePointer, v: i32) {
        self.trie[p.index()].set_b1(v);
    }

    /// Program for hyphenation at this trie location.
    ///
    /// §1105
    pub fn trie_op(&self, p: TriePointer) -> i32 {
        self.trie[p.index()].b0()
    }

    /// Program for hyphenation at this trie location.
    ///
    /// §1105
    pub fn set_trie_op(&mut self, p: TriePointer, v: i32) {
        self.trie[p.index()].set_b0(v);
    }

    /// Root of the linked trie.
    ///
    /// §1131
    pub fn trie_root(&self) -> TriePointer {
        self.trie_l[0]
    }

    /// Root of the linked trie.
    ///
    /// §1131
    pub fn set_trie_root(&mut self, v: TriePointer) {
        self.trie_l[0] = v;
    }

    /// Backward links in [`trie`] holes.
    ///
    /// §1134
    ///
    /// [`trie`]: field@crate::paragraph::patterns::Patterns::trie
    pub fn trie_back(&self, p: TriePointer) -> TriePointer {
        TriePointer(self.trie[p.index()].lh())
    }

    /// Backward links in [`trie`] holes.
    ///
    /// §1134
    ///
    /// [`trie`]: field@crate::paragraph::patterns::Patterns::trie
    pub fn set_trie_back(&mut self, p: TriePointer, v: TriePointer) {
        self.trie[p.index()].set_lh(v.0);
    }

    /// It’s tempting to remove the [`overflow`] stops in the following procedure;
    /// `new_trie_op` could return [`min_quarterword`] (thereby simply ignoring
    /// part of a hyphenation pattern) instead of aborting the job. However, that would
    /// lead to different hyphenation results on different installations of TeX using the same patterns. The [`overflow`] stops are necessary for portability
    /// of patterns.
    ///
    /// §1128
    ///
    /// [`min_quarterword`]: crate::memory::word::MIN_QUARTERWORD
    /// [`overflow`]: crate::Tex::overflow
    pub fn new_trie_op(
        &mut self,
        mut d: i32,
        mut n: i32,
        mut v: i32,
        hyphenator: &mut Hyphenator,
    ) -> Result<i32, Exit> {
        let mut ret: i32 = 0;
        let mut h: i32 = 0;
        let mut u: i32 = 0;
        let mut l: i32 = 0;
        h = (n + 313 * d + 361 * v + 1009 * hyphenator.cur_lang).abs()
            % (TRIE_OP_SIZE + TRIE_OP_SIZE) - TRIE_OP_SIZE;
        loop {
            l = self.trie_op_hash[(h + 35111) as usize] as i32;
            if l == 0 {
                if self.trie_op_ptr == TRIE_OP_SIZE {
                    return Err(Exit::Overflow(StrNumber(1352), TRIE_OP_SIZE));
                }
                u = self.trie_used[hyphenator.cur_lang as usize] as i32;
                if u == MAX_QUARTERWORD {
                    return Err(Exit::Overflow(StrNumber(1353), 255));
                }
                self.trie_op_ptr += 1;
                u += 1;
                self.trie_used[hyphenator.cur_lang as usize] = u as u16;
                self.hyf_distance[(self.trie_op_ptr - 1) as usize] = d as u8;
                self.hyf_num[(self.trie_op_ptr - 1) as usize] = n as u8;
                self.hyf_next[(self.trie_op_ptr - 1) as usize] = v as u16;
                self.trie_op_lang[(self.trie_op_ptr - 1) as usize] = hyphenator.cur_lang
                    as u8;
                self.trie_op_hash[(h + 35111) as usize] = self.trie_op_ptr as u16;
                self.trie_op_val[(self.trie_op_ptr - 1) as usize] = u as u16;
                ret = u;
                return Ok(ret);
            }
            if self.hyf_distance[(l - 1) as usize] as i32 == d
                && self.hyf_num[(l - 1) as usize] as i32 == n
                && self.hyf_next[(l - 1) as usize] as i32 == v
                && self.trie_op_lang[(l - 1) as usize] as i32 == hyphenator.cur_lang
            {
                ret = self.trie_op_val[(l - 1) as usize] as i32;
                return Ok(ret);
            }
            if h > -TRIE_OP_SIZE {
                h -= 1;
            } else {
                h = TRIE_OP_SIZE;
            };
        };
        Ok(ret)
    }

    /// Converts to a canonical form.
    ///
    /// Let us suppose that a linked trie has already been constructed.
    /// Experience shows that we can often reduce its size by recognizing common
    /// subtries; therefore another hash table is introduced for this purpose,
    /// somewhat similar to [`trie_op_hash`]. The new hash table will be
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
    ///
    /// [`trie_op_hash`]: field@crate::paragraph::patterns::Patterns::trie_op_hash
    pub fn trie_node(&mut self, mut p: TriePointer) -> TriePointer {
        let mut ret: TriePointer = TriePointer(0);
        let mut h: TriePointer = TriePointer(0);
        let mut q: TriePointer = TriePointer(0);
        h = TriePointer(
            (self.trie_c[p.index()] as i32 + 1009 * self.trie_o[p.index()] as i32
                + 2718 * self.trie_l[p.index()].0 + 3142 * self.trie_r[p.index()].0)
                .abs() % TRIE_SIZE,
        );
        loop {
            q = self.trie_hash[h.index()];
            if q == 0 {
                self.trie_hash[h.index()] = p;
                ret = p;
                return ret;
            }
            if self.trie_c[q.index()] as i32 == self.trie_c[p.index()] as i32
                && self.trie_o[q.index()] as i32 == self.trie_o[p.index()] as i32
                && self.trie_l[q.index()] == self.trie_l[p.index()]
                && self.trie_r[q.index()] == self.trie_r[p.index()]
            {
                ret = q;
                return ret;
            }
            if h > 0 {
                h -= 1;
            } else {
                h = TriePointer(TRIE_SIZE);
            };
        };
        ret
    }

    /// A neat recursive procedure is now able to compress a trie by
    /// traversing it and applying [`trie_node`] to its nodes in “bottom up”
    /// fashion. We will compress the entire trie by clearing [`trie_hash`] to
    /// zero and then saying ‘`trie_root:=compress_trie(trie_root)`’.
    ///
    /// §1133
    ///
    /// [`trie_hash`]: field@crate::paragraph::patterns::Patterns::trie_hash
    /// [`trie_node`]: crate::paragraph::patterns::Patterns::trie_node
    pub fn compress_trie(&mut self, mut p: TriePointer) -> TriePointer {
        let mut ret: TriePointer = TriePointer(0);
        if p == 0 {
            ret = TriePointer(0);
        } else {
            self.trie_l[p.index()] = self.compress_trie(self.trie_l[p.index()]);
            self.trie_r[p.index()] = self.compress_trie(self.trie_r[p.index()]);
            ret = self.trie_node(p);
        };
        ret
    }

    /// Packs a family into [`trie`].
    ///
    /// The `first_fit` procedure finds the smallest hole `z` in [`trie`] such that
    /// a trie family starting at a given node `p` will fit into vacant positions
    /// starting at `z`. If `c=trie_c[p]`, this means that location `z-c` must
    /// not already be taken by some other family, and that `z-c+`
    /// must be vacant for all characters `c^′` in the family. The procedure
    /// sets `trie_ref[p]` to `z-c` when the first fit has been found.
    ///
    /// §1137
    ///
    /// [`trie`]: field@crate::paragraph::patterns::Patterns::trie
    pub fn first_fit(&mut self, mut p: TriePointer) -> Result<(), Exit> {
        let mut h: TriePointer = TriePointer(0);
        let mut z: TriePointer = TriePointer(0);
        let mut q: TriePointer = TriePointer(0);
        let mut c: i32 = 0;
        let mut l: TriePointer = TriePointer(0);
        let mut r: TriePointer = TriePointer(0);
        let mut ll: TriePointer = TriePointer(0);
        c = self.trie_c[p.index()] as i32;
        z = self.trie_min[c as usize];
        'l40: loop {
            'l45: {
                h = z - c;
                if self.trie_max < h + 256 {
                    if TRIE_SIZE <= h + 256 {
                        return Err(Exit::Overflow(StrNumber(1354), TRIE_SIZE));
                    }
                    loop {
                        self.trie_max += 1;
                        self.trie_taken[(self.trie_max.0 - 1) as usize] = false;
                        self.set_trie_link(self.trie_max, self.trie_max + 1);
                        self.set_trie_back(self.trie_max, self.trie_max - 1);
                        if self.trie_max == h + 256 {
                            break;
                        }
                    };
                }
                if self.trie_taken[(h.0 - 1) as usize] {
                    break 'l45;
                }
                q = self.trie_r[p.index()];
                while q > 0 {
                    if self.trie_link(h + self.trie_c[q.index()] as i32) == 0 {
                        break 'l45;
                    }
                    q = self.trie_r[q.index()];
                }
                break 'l40;
            };
            z = self.trie_link(z);
        };
        self.trie_taken[(h.0 - 1) as usize] = true;
        self.trie_hash[p.index()] = h;
        q = p;
        loop {
            z = h + self.trie_c[q.index()] as i32;
            l = self.trie_back(z);
            r = self.trie_link(z);
            self.set_trie_back(r, l);
            self.set_trie_link(l, r);
            self.set_trie_link(z, TriePointer(0));
            if l < 256 {
                if z < 256 {
                    ll = z;
                } else {
                    ll = TriePointer(256);
                };
                loop {
                    self.trie_min[l.index()] = r;
                    l += 1;
                    if l == ll {
                        break;
                    }
                };
            }
            q = self.trie_r[q.index()];
            if q == 0 {
                break;
            }
        };
        Ok(())
    }

    /// Pack subtries of a family.
    ///
    /// To pack the entire linked trie, we use the following recursive procedure.
    ///
    /// §1141
    pub fn trie_pack(&mut self, mut p: TriePointer) -> Result<(), Exit> {
        let mut q: TriePointer = TriePointer(0);
        loop {
            q = self.trie_l[p.index()];
            if q > 0 && self.trie_hash[q.index()] == 0 {
                self.first_fit(q)?;
                self.trie_pack(q)?;
            }
            p = self.trie_r[p.index()];
            if p == 0 {
                break;
            }
        };
        Ok(())
    }

    /// Moves `p` and its siblings into [`trie`].
    ///
    /// The fixing-up procedure is, of course, recursive. Since the linked trie
    /// usually has overlapping subtries, the same data may be moved several
    /// times; but that causes no harm, and at most as much work is done as it
    /// took to build the uncompressed trie.
    ///
    /// §1143
    ///
    /// [`trie`]: field@crate::paragraph::patterns::Patterns::trie
    pub fn trie_fix(&mut self, mut p: TriePointer) {
        let mut q: TriePointer = TriePointer(0);
        let mut c: i32 = 0;
        let mut z: TriePointer = TriePointer(0);
        z = self.trie_hash[p.index()];
        loop {
            q = self.trie_l[p.index()];
            c = self.trie_c[p.index()] as i32;
            self.set_trie_link(z + c, self.trie_hash[q.index()]);
            self.set_trie_char(z + c, c);
            self.set_trie_op(z + c, self.trie_o[p.index()] as i32);
            if q > 0 {
                self.trie_fix(q);
            }
            p = self.trie_r[p.index()];
            if p == 0 {
                break;
            }
        };
    }

    /// Finally we put everything together: Here is how the trie gets to its
    /// final, efficient form.
    /// The following packing routine is rigged so that the root of the linked
    /// tree gets mapped into location 1 of [`trie`], as required by the hyphenation
    /// algorithm. This happens because the first call of [`first_fit`] will
    /// “take” location 1.
    ///
    /// §1150
    ///
    /// [`first_fit`]: crate::paragraph::patterns::Patterns::first_fit
    /// [`trie`]: field@crate::paragraph::patterns::Patterns::trie
    pub fn init_trie(&mut self, etex: &mut Etex) -> Result<(), Exit> {
        let mut p: TriePointer = TriePointer(0);
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut t: i32 = 0;
        let mut r: TriePointer = TriePointer(0);
        let mut s: TriePointer = TriePointer(0);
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
                self.hyf_distance[(k - 1) as usize] = self.hyf_distance[(j - 1) as usize]
                    as i32 as u8;
                self.hyf_distance[(j - 1) as usize] = t as u8;
                t = self.hyf_num[(k - 1) as usize] as i32;
                self.hyf_num[(k - 1) as usize] = self.hyf_num[(j - 1) as usize] as i32
                    as u8;
                self.hyf_num[(j - 1) as usize] = t as u8;
                t = self.hyf_next[(k - 1) as usize] as i32;
                self.hyf_next[(k - 1) as usize] = self.hyf_next[(j - 1) as usize] as i32
                    as u16;
                self.hyf_next[(j - 1) as usize] = t as u16;
                self.trie_op_hash[(j + 35111) as usize] = self
                    .trie_op_hash[(k + 35111) as usize] as i32 as u16;
                self.trie_op_hash[(k + 35111) as usize] = k as u16;
            }
        }
        for i3 in 0..=TRIE_SIZE {
            p = TriePointer(i3);
            self.trie_hash[p.index()] = TriePointer(0);
        }
        let t4 = self.compress_trie(self.hyph_root());
        self.set_hyph_root(t4);
        let t5 = self.compress_trie(self.trie_root());
        self.set_trie_root(t5);
        for i6 in 0..=self.trie_ptr.0 {
            p = TriePointer(i6);
            self.trie_hash[p.index()] = TriePointer(0);
        }
        for i7 in 0..=255 {
            p = TriePointer(i7);
            self.trie_min[p.index()] = p + 1;
        }
        self.set_trie_link(TriePointer(0), TriePointer(1));
        self.trie_max = TriePointer(0);
        if self.trie_root() != 0 {
            self.first_fit(self.trie_root())?;
            self.trie_pack(self.trie_root())?;
        }
        if self.hyph_root() != 0 {
            if self.trie_root() == 0 {
                for i8 in 0..=255 {
                    p = TriePointer(i8);
                    self.trie_min[p.index()] = p + 2;
                }
            }
            self.first_fit(self.hyph_root())?;
            self.trie_pack(self.hyph_root())?;
            etex.hyph_start = self.trie_hash[self.hyph_root().index()];
        }
        h.set_rh(0);
        h.set_b0(MIN_QUARTERWORD);
        h.set_b1(MIN_QUARTERWORD);
        if self.trie_max == 0 {
            for i9 in 0..=256 {
                r = TriePointer(i9);
                self.trie[r.index()] = h;
            }
            self.trie_max = TriePointer(256);
        } else {
            if self.hyph_root() > 0 {
                self.trie_fix(self.hyph_root());
            }
            if self.trie_root() > 0 {
                self.trie_fix(self.trie_root());
            }
            r = TriePointer(0);
            loop {
                s = self.trie_link(r);
                self.trie[r.index()] = h;
                r = s;
                if r > self.trie_max {
                    break;
                }
            };
        };
        self.set_trie_char(TriePointer(0), 63);
        self.trie_not_ready = false;
        Ok(())
    }
}

/// # The hyphenation patterns
///
/// See [`paragraph::patterns`](crate::paragraph::patterns).
impl Tex {
    /// Enters new exceptions.
    ///
    /// We have now completed the hyphenation routine, so the [`line_break`] procedure
    /// is finished at last. Since the hyphenation exception table is fresh in our
    /// minds, it’s a good time to deal with the routine that adds new entries to it.
    ///
    /// When TeX has scanned ‘`\hyphenation`’, it calls on a procedure named
    /// `new_hyph_exceptions` to do the right thing.
    ///
    /// §1118
    ///
    /// [`line_break`]: crate::Tex::line_break
    pub fn new_hyph_exceptions(&mut self) -> Result<(), Exit> {
        let mut n: i32 = 0;
        let mut j: i32 = 0;
        let mut h: i32 = 0;
        let mut k: StrNumber = StrNumber(0);
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut s: StrNumber = StrNumber(0);
        let mut t: StrNumber = StrNumber(0);
        let mut u: PoolPointer = PoolPointer(0);
        let mut v: PoolPointer = PoolPointer(0);
        'l46: {
            self.scan_left_brace()?;
            if self.equivalents.language() <= 0 {
                self.hyphenator.cur_lang = 0;
            } else if self.equivalents.language() > 255 {
                self.hyphenator.cur_lang = 0;
            } else {
                self.hyphenator.cur_lang = self.equivalents.language();
            };
            if self.patterns.trie_not_ready {
                self.etex.hyph_index = TriePointer(0);
                break 'l46;
            }
            if self.patterns.trie_char(self.etex.hyph_start + self.hyphenator.cur_lang)
                != self.hyphenator.cur_lang
            {
                self.etex.hyph_index = TriePointer(0);
            } else {
                self.etex.hyph_index = self
                    .patterns
                    .trie_link(self.etex.hyph_start + self.hyphenator.cur_lang);
            };
        };
        n = 0;
        p = Pointer(0);
        loop {
            self.get_x_token()?;
            'l21_loop: loop {
                match self.input.cur_cmd {
                    LETTER | OTHER_CHAR | CHAR_GIVEN => {
                        if self.input.cur_chr == 45 {
                            if n < 63 {
                                q = self.get_avail()?;
                                self.memory.set_link(q, p);
                                self.memory.set_info(q, n);
                                p = q;
                            }
                        } else {
                            if self.etex.hyph_index == 0 {
                                self.hyphenator.hc[0] = self
                                    .equivalents
                                    .lc_code(self.input.cur_chr) as u16;
                            } else if self
                                .patterns
                                .trie_char(self.etex.hyph_index + self.input.cur_chr)
                                != self.input.cur_chr
                            {
                                self.hyphenator.hc[0] = 0;
                            } else {
                                self.hyphenator.hc[0] = self
                                    .patterns
                                    .trie_op(self.etex.hyph_index + self.input.cur_chr) as u16;
                            };
                            if self.hyphenator.hc[0] as i32 == 0 {
                                if self.errors.interaction == ERROR_STOP_MODE {}
                                self.printer
                                    .print_nl(
                                        StrNumber(264),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print(1348, &mut self.equivalents, &mut self.strings);
                                self.errors.help_ptr = 2;
                                self.errors.help_line[1] = StrNumber(1349);
                                self.errors.help_line[0] = StrNumber(1350);
                                self.error()?;
                            } else if n < 63 {
                                n += 1;
                                self.hyphenator.hc[n as usize] = self.hyphenator.hc[0]
                                    as i32 as u16;
                            }
                        };
                    }
                    CHAR_NUM => {
                        self.scan_char_num()?;
                        self.input.cur_chr = self.scanner.cur_val;
                        self.input.cur_cmd = CHAR_GIVEN;
                        continue 'l21_loop;
                    }
                    SPACER | RIGHT_BRACE => {
                        if n > 1 {
                            n += 1;
                            self.hyphenator.hc[n as usize] = self.hyphenator.cur_lang
                                as u16;
                            if self.strings.pool_ptr + n > POOL_SIZE {
                                return Err(
                                    Exit::Overflow(
                                        StrNumber(259),
                                        POOL_SIZE - self.strings.init_pool_ptr.0,
                                    ),
                                );
                            }
                            h = 0;
                            for i0 in 1..=n {
                                j = i0;
                                h = (h + h + self.hyphenator.hc[j as usize] as i32)
                                    % HYPH_SIZE;
                                self.strings.str_pool[self.strings.pool_ptr.index()] = self
                                    .hyphenator
                                    .hc[j as usize] as i32 as u8;
                                self.strings.pool_ptr += 1;
                            }
                            s = self.strings.make_string()?;
                            if self.patterns.hyph_count == HYPH_SIZE {
                                return Err(Exit::Overflow(StrNumber(1351), HYPH_SIZE));
                            }
                            self.patterns.hyph_count += 1;
                            while self.patterns.hyph_word[h as usize] != 0 {
                                'l45: {
                                    'l40: {
                                        k = self.patterns.hyph_word[h as usize];
                                        if self.strings.length(k) < self.strings.length(s) {
                                            break 'l40;
                                        }
                                        if self.strings.length(k) > self.strings.length(s) {
                                            break 'l45;
                                        }
                                        u = self.strings.str_start[k.index()];
                                        v = self.strings.str_start[s.index()];
                                        loop {
                                            if (self.strings.str_pool[u.index()] as i32)
                                                < self.strings.str_pool[v.index()] as i32
                                            {
                                                break 'l40;
                                            }
                                            if self.strings.str_pool[u.index()] as i32
                                                > self.strings.str_pool[v.index()] as i32
                                            {
                                                break 'l45;
                                            }
                                            u += 1;
                                            v += 1;
                                            if u == self.strings.str_start[(k + 1).index()] {
                                                break;
                                            }
                                        };
                                    };
                                    q = self.patterns.hyph_list[h as usize];
                                    self.patterns.hyph_list[h as usize] = p;
                                    p = q;
                                    t = self.patterns.hyph_word[h as usize];
                                    self.patterns.hyph_word[h as usize] = s;
                                    s = t;
                                };
                                if h > 0 {
                                    h -= 1;
                                } else {
                                    h = HYPH_SIZE;
                                };
                            }
                            self.patterns.hyph_word[h as usize] = s;
                            self.patterns.hyph_list[h as usize] = p;
                        }
                        if self.input.cur_cmd == RIGHT_BRACE {
                            return Ok(());
                        }
                        n = 0;
                        p = Pointer(0);
                    }
                    _ => {
                        if self.errors.interaction == ERROR_STOP_MODE {}
                        self.printer
                            .print_nl(
                                StrNumber(264),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.printer
                            .print(770, &mut self.equivalents, &mut self.strings);
                        self.printer
                            .print_esc(
                                StrNumber(1344),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.printer
                            .print(1345, &mut self.equivalents, &mut self.strings);
                        self.errors.help_ptr = 2;
                        self.errors.help_line[1] = StrNumber(1346);
                        self.errors.help_line[0] = StrNumber(1347);
                        self.error()?;
                    }
                };
                break 'l21_loop;
            };
        };
    }

    /// Initializes the hyphenation pattern data.
    ///
    /// Now let’s go back to the easier problem, of building the linked
    /// trie.  When `INITEX` has scanned the ‘`\patterns`’ control
    /// sequence, it calls on `new_patterns` to do the right thing.
    ///
    /// §1144
    pub fn new_patterns(&mut self) -> Result<(), Exit> {
        let mut k: i32 = 0;
        let mut l: i32 = 0;
        let mut digit_sensed: bool = false;
        let mut v: i32 = 0;
        let mut p: TriePointer = TriePointer(0);
        let mut q: TriePointer = TriePointer(0);
        let mut first_child: bool = false;
        let mut c: i32 = 0;
        if self.patterns.trie_not_ready {
            if self.equivalents.language() <= 0 {
                self.hyphenator.cur_lang = 0;
            } else if self.equivalents.language() > 255 {
                self.hyphenator.cur_lang = 0;
            } else {
                self.hyphenator.cur_lang = self.equivalents.language();
            };
            self.scan_left_brace()?;
            k = 0;
            self.hyphenator.hyf[0] = 0;
            digit_sensed = false;
            'l30: loop {
                self.get_x_token()?;
                match self.input.cur_cmd {
                    LETTER | OTHER_CHAR => {
                        if digit_sensed || self.input.cur_chr < 48
                            || self.input.cur_chr > 57
                        {
                            if self.input.cur_chr == 46 {
                                self.input.cur_chr = 0;
                            } else {
                                self.input.cur_chr = self
                                    .equivalents
                                    .lc_code(self.input.cur_chr);
                                if self.input.cur_chr == 0 {
                                    if self.errors.interaction == ERROR_STOP_MODE {}
                                    self.printer
                                        .print_nl(
                                            StrNumber(264),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                    self.printer
                                        .print(1360, &mut self.equivalents, &mut self.strings);
                                    self.errors.help_ptr = 1;
                                    self.errors.help_line[0] = StrNumber(1359);
                                    self.error()?;
                                }
                            };
                            if k < 63 {
                                k += 1;
                                self.hyphenator.hc[k as usize] = self.input.cur_chr as u16;
                                self.hyphenator.hyf[k as usize] = 0;
                                digit_sensed = false;
                            }
                        } else if k < 63 {
                            self.hyphenator.hyf[k as usize] = (self.input.cur_chr - 48)
                                as u8;
                            digit_sensed = true;
                        }
                    }
                    SPACER | RIGHT_BRACE => {
                        if k > 0 {
                            if self.hyphenator.hc[1] as i32 == 0 {
                                self.hyphenator.hyf[0] = 0;
                            }
                            if self.hyphenator.hc[k as usize] as i32 == 0 {
                                self.hyphenator.hyf[k as usize] = 0;
                            }
                            l = k;
                            v = MIN_QUARTERWORD;
                            'l31: loop {
                                if self.hyphenator.hyf[l as usize] as i32 != 0 {
                                    v = self
                                        .patterns
                                        .new_trie_op(
                                            k - l,
                                            self.hyphenator.hyf[l as usize] as i32,
                                            v,
                                            &mut self.hyphenator,
                                        )?;
                                }
                                if l > 0 {
                                    l -= 1;
                                } else {
                                    break 'l31;
                                };
                            };
                            q = TriePointer(0);
                            self.hyphenator.hc[0] = self.hyphenator.cur_lang as u16;
                            while l <= k {
                                c = self.hyphenator.hc[l as usize] as i32;
                                l += 1;
                                p = self.patterns.trie_l[q.index()];
                                first_child = true;
                                while p > 0 && c > self.patterns.trie_c[p.index()] as i32 {
                                    q = p;
                                    p = self.patterns.trie_r[q.index()];
                                    first_child = false;
                                }
                                if p == 0 || c < self.patterns.trie_c[p.index()] as i32 {
                                    if self.patterns.trie_ptr == TRIE_SIZE {
                                        return Err(Exit::Overflow(StrNumber(1354), TRIE_SIZE));
                                    }
                                    self.patterns.trie_ptr += 1;
                                    self.patterns.trie_r[self.patterns.trie_ptr.index()] = p;
                                    p = self.patterns.trie_ptr;
                                    self.patterns.trie_l[p.index()] = TriePointer(0);
                                    if first_child {
                                        self.patterns.trie_l[q.index()] = p;
                                    } else {
                                        self.patterns.trie_r[q.index()] = p;
                                    };
                                    self.patterns.trie_c[p.index()] = c as u8;
                                    self.patterns.trie_o[p.index()] = MIN_QUARTERWORD as u16;
                                }
                                q = p;
                            }
                            if self.patterns.trie_o[q.index()] as i32 != MIN_QUARTERWORD
                            {
                                if self.errors.interaction == ERROR_STOP_MODE {}
                                self.printer
                                    .print_nl(
                                        StrNumber(264),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print(1361, &mut self.equivalents, &mut self.strings);
                                self.errors.help_ptr = 1;
                                self.errors.help_line[0] = StrNumber(1359);
                                self.error()?;
                            }
                            self.patterns.trie_o[q.index()] = v as u16;
                        }
                        if self.input.cur_cmd == RIGHT_BRACE {
                            break 'l30;
                        }
                        k = 0;
                        self.hyphenator.hyf[0] = 0;
                        digit_sensed = false;
                    }
                    _ => {
                        if self.errors.interaction == ERROR_STOP_MODE {}
                        self.printer
                            .print_nl(
                                StrNumber(264),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.printer
                            .print(1358, &mut self.equivalents, &mut self.strings);
                        self.printer
                            .print_esc(
                                StrNumber(1356),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.errors.help_ptr = 1;
                        self.errors.help_line[0] = StrNumber(1359);
                        self.error()?;
                    }
                };
            };
            if self.equivalents.saving_hyph_codes() > 0 {
                c = self.hyphenator.cur_lang;
                first_child = false;
                p = TriePointer(0);
                loop {
                    q = p;
                    p = self.patterns.trie_r[q.index()];
                    if p == 0 || c <= self.patterns.trie_c[p.index()] as i32 {
                        break;
                    }
                };
                if p == 0 || c < self.patterns.trie_c[p.index()] as i32 {
                    if self.patterns.trie_ptr == TRIE_SIZE {
                        return Err(Exit::Overflow(StrNumber(1354), TRIE_SIZE));
                    }
                    self.patterns.trie_ptr += 1;
                    self.patterns.trie_r[self.patterns.trie_ptr.index()] = p;
                    p = self.patterns.trie_ptr;
                    self.patterns.trie_l[p.index()] = TriePointer(0);
                    if first_child {
                        self.patterns.trie_l[q.index()] = p;
                    } else {
                        self.patterns.trie_r[q.index()] = p;
                    };
                    self.patterns.trie_c[p.index()] = c as u8;
                    self.patterns.trie_o[p.index()] = MIN_QUARTERWORD as u16;
                }
                q = p;
                p = self.patterns.trie_l[q.index()];
                first_child = true;
                for i0 in 0..=255 {
                    c = i0;
                    if self.equivalents.lc_code(c) > 0 || c == 255 && first_child {
                        if p == 0 {
                            if self.patterns.trie_ptr == TRIE_SIZE {
                                return Err(Exit::Overflow(StrNumber(1354), TRIE_SIZE));
                            }
                            self.patterns.trie_ptr += 1;
                            self.patterns.trie_r[self.patterns.trie_ptr.index()] = p;
                            p = self.patterns.trie_ptr;
                            self.patterns.trie_l[p.index()] = TriePointer(0);
                            if first_child {
                                self.patterns.trie_l[q.index()] = p;
                            } else {
                                self.patterns.trie_r[q.index()] = p;
                            };
                            self.patterns.trie_c[p.index()] = c as u8;
                            self.patterns.trie_o[p.index()] = MIN_QUARTERWORD as u16;
                        } else {
                            self.patterns.trie_c[p.index()] = c as u8;
                        };
                        self.patterns.trie_o[p.index()] = self.equivalents.lc_code(c)
                            as u16;
                        q = p;
                        p = self.patterns.trie_r[q.index()];
                        first_child = false;
                    }
                }
                if first_child {
                    self.patterns.trie_l[q.index()] = TriePointer(0);
                } else {
                    self.patterns.trie_r[q.index()] = TriePointer(0);
                };
            }
        } else {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
            self.printer.print(1355, &mut self.equivalents, &mut self.strings);
            self.printer
                .print_esc(StrNumber(1356), &mut self.equivalents, &mut self.strings);
            self.errors.help_ptr = 1;
            self.errors.help_line[0] = StrNumber(1357);
            self.error()?;
            let t1 = self.scan_toks(false, false)?;
            self.memory.set_link(Pointer(4999987), t1);
            self.memory.flush_list(self.input.def_ref);
        };
        Ok(())
    }
}
