//! Destroying and copying lists of nodes.
//!
//! Methods of [`Tex`]:
//!
//! - [`flush_node_list`](crate::Tex::flush_node_list): Erase list of nodes starting at `p`.
//! - [`copy_node_list`](crate::Tex::copy_node_list): Makes a duplicate of the node list that starts at `p` and returns a pointer to the new list.
//!
//! # Destroying boxes
//!
//! Part 13 of the book, §202 to §205.
//!
//! ## §202
//!
//! When we are done with a node list, we are obliged to return it to free
//! storage, including all of its sublists. The recursive procedure
//! [`flush_node_list`] does this for us.
//!
//! # Copying boxes
//!
//! Part 14 of the book, §206 to §209.
//!
//! ## §206
//!
//! Another recursive operation that acts on boxes is sometimes needed: The
//! procedure [`copy_node_list`] returns a pointer to another node list that has
//! the same structure and meaning as the original. Note that since glue
//! specifications and token lists have reference counts, we need not make
//! copies of them. Reference counts can never get too large to fit in a
//! halfword, since each pointer to a node is in a different memory address,
//! and the total number of memory addresses fits in a halfword.
//!
//! (Well, there actually are also references from outside [`mem`]; if the
//! [`save_stack`] is made arbitrarily large, it would theoretically be possible
//! to break TeX by overflowing a reference count. But who would want to do that?)
//!
//! [`copy_node_list`]: crate::Tex::copy_node_list
//! [`flush_node_list`]: crate::Tex::flush_node_list
//! [`mem`]: field@crate::memory::Memory::mem
//! [`save_stack`]: field@crate::equivalents::groups::Groups::save_stack

use crate::Tex;
use crate::strings::StrNumber;
use crate::memory::{Memory, Pointer};
use crate::memory::nodes::*;
use crate::math::*;
use crate::extensions::{
    CLOSE_NODE, LANGUAGE_NODE, OPEN_NODE, OPEN_NODE_SIZE, SPECIAL_NODE, WRITE_NODE, WRITE_NODE_SIZE,
};

impl Memory {
    /// Reference count preceding a token list.
    ///
    /// §203
    pub fn token_ref_count(&self, p: i32) -> i32 {
        self.info(Pointer(p))
    }

    /// Reference count preceding a token list.
    ///
    /// §203
    pub fn set_token_ref_count(&mut self, p: i32, v: i32) {
        self.set_info(Pointer(p), v);
    }

    /// `p` points to the reference count of a token list that is losing one reference.
    ///
    /// First, however, we shall consider two non-recursive procedures that do
    /// simpler tasks. The first of these, `delete_token_ref`, is called when
    /// a pointer to a token list’s reference count is being removed. This means
    /// that the token list should disappear if the reference count was `null`,
    /// otherwise the count should be decreased by one.
    ///
    /// §203
    pub fn delete_token_ref(&mut self, mut p: Pointer) {
        if self.token_ref_count(p.0) == 0 {
            self.flush_list(p);
        } else {
            self.set_token_ref_count(p.0, self.token_ref_count(p.0) - 1);
        };
    }

    /// `p` points to a glue specification.
    ///
    /// Similarly, `delete_glue_ref` is called when a pointer to a glue
    /// specification is being withdrawn.
    ///
    /// §204
    pub fn delete_glue_ref(&mut self, mut p: Pointer) {
        if self.glue_ref_count(p) == 0 {
            self.free_node(p, GLUE_SPEC_SIZE);
        } else {
            self.set_glue_ref_count(p, self.glue_ref_count(p) - 1);
        };
    }
}

/// # Destroying and copying lists of nodes
///
/// See [`memory::lists`](crate::memory::lists).
impl Tex {
    /// Erase list of nodes starting at `p`.
    ///
    /// Now we are ready to delete any node list, recursively.
    /// In practice, the nodes deleted are usually charnodes (about 2/3 of the time),
    /// and they are glue nodes in about half of the remaining cases.
    ///
    /// §205
    pub fn flush_node_list(&mut self, mut p: Pointer) {
        let mut q: Pointer = Pointer(0);
        while p != 0 {
            q = self.memory.link(p);
            if self.memory.is_char_node(p) {
                self.memory.set_link(p, self.memory.avail);
                self.memory.avail = p;
                self.memory.dyn_used -= 1;
            } else {
                'l30: {
                    match self.memory.type_(p) {
                        HLIST_NODE | VLIST_NODE | UNSET_NODE => {
                            self.flush_node_list(self.memory.list_ptr(p));
                            self.memory.free_node(p, BOX_NODE_SIZE);
                            break 'l30;
                        }
                        RULE_NODE => {
                            self.memory.free_node(p, RULE_NODE_SIZE);
                            break 'l30;
                        }
                        INS_NODE => {
                            self.flush_node_list(self.memory.ins_ptr(p));
                            self.memory.delete_glue_ref(self.memory.split_top_ptr(p));
                            self.memory.free_node(p, INS_NODE_SIZE);
                            break 'l30;
                        }
                        WHATSIT_NODE => {
                            match self.memory.subtype(p) {
                                OPEN_NODE => {
                                    self.memory.free_node(p, OPEN_NODE_SIZE);
                                }
                                WRITE_NODE | SPECIAL_NODE => {
                                    self.memory.delete_token_ref(self.memory.write_tokens(p));
                                    self.memory.free_node(p, WRITE_NODE_SIZE);
                                    break 'l30;
                                }
                                CLOSE_NODE | LANGUAGE_NODE => {
                                    self.memory.free_node(p, SMALL_NODE_SIZE);
                                }
                                _ => {
                                    self.confusion(StrNumber(1297));
                                }
                            };
                            break 'l30;
                        }
                        GLUE_NODE => {
                            if self.memory.glue_ref_count(self.memory.llink(p)) == 0 {
                                self.memory.free_node(self.memory.llink(p), GLUE_SPEC_SIZE);
                            } else {
                                self.memory
                                    .set_glue_ref_count(
                                        self.memory.llink(p),
                                        self.memory.glue_ref_count(self.memory.llink(p)) - 1,
                                    );
                            };
                            if self.memory.rlink(p) != 0 {
                                self.flush_node_list(self.memory.rlink(p));
                            }
                        }
                        KERN_NODE | MATH_NODE | PENALTY_NODE => {}
                        LIGATURE_NODE => {
                            self.flush_node_list(self.memory.lig_ptr(p));
                        }
                        MARK_NODE => {
                            self.memory
                                .delete_token_ref(Pointer(self.memory.mark_ptr(p)));
                        }
                        DISC_NODE => {
                            self.flush_node_list(self.memory.llink(p));
                            self.flush_node_list(self.memory.rlink(p));
                        }
                        ADJUST_NODE => {
                            self.flush_node_list(Pointer(self.memory.mark_ptr(p)));
                        }
                        STYLE_NODE => {
                            self.memory.free_node(p, STYLE_NODE_SIZE);
                            break 'l30;
                        }
                        CHOICE_NODE => {
                            self.flush_node_list(self.memory.display_mlist(p));
                            self.flush_node_list(self.memory.text_mlist(p));
                            self.flush_node_list(self.memory.script_mlist(p));
                            self.flush_node_list(self.memory.script_script_mlist(p));
                            self.memory.free_node(p, STYLE_NODE_SIZE);
                            break 'l30;
                        }
                        ORD_NOAD
                        | OP_NOAD
                        | BIN_NOAD
                        | REL_NOAD
                        | OPEN_NOAD
                        | CLOSE_NOAD
                        | PUNCT_NOAD
                        | INNER_NOAD
                        | RADICAL_NOAD
                        | OVER_NOAD
                        | UNDER_NOAD
                        | VCENTER_NOAD
                        | ACCENT_NOAD => {
                            if self.memory.link(p + 1) >= SUB_BOX {
                                self.flush_node_list(Pointer(self.memory.info(p + 1)));
                            }
                            if self.memory.link(p + 2) >= SUB_BOX {
                                self.flush_node_list(Pointer(self.memory.info(p + 2)));
                            }
                            if self.memory.link(p + 3) >= SUB_BOX {
                                self.flush_node_list(Pointer(self.memory.info(p + 3)));
                            }
                            if self.memory.type_(p) == RADICAL_NOAD {
                                self.memory.free_node(p, RADICAL_NOAD_SIZE);
                            } else if self.memory.type_(p) == ACCENT_NOAD {
                                self.memory.free_node(p, ACCENT_NOAD_SIZE);
                            } else {
                                self.memory.free_node(p, NOAD_SIZE);
                            };
                            break 'l30;
                        }
                        LEFT_NOAD | RIGHT_NOAD => {
                            self.memory.free_node(p, NOAD_SIZE);
                            break 'l30;
                        }
                        FRACTION_NOAD => {
                            self.flush_node_list(Pointer(self.memory.info(p + 2)));
                            self.flush_node_list(Pointer(self.memory.info(p + 3)));
                            self.memory.free_node(p, FRACTION_NOAD_SIZE);
                            break 'l30;
                        }
                        _ => {
                            self.confusion(StrNumber(352));
                        }
                    };
                    self.memory.free_node(p, SMALL_NODE_SIZE);
                };
            };
            p = q;
        }
    }

    /// Makes a duplicate of the node list that starts at `p` and returns a pointer to the new list.
    ///
    /// The copying procedure copies words en masse without bothering
    /// to look at their individual fields. If the node format changes—for
    /// example, if the size is altered, or if some link field is moved to another
    /// relative position—then this code may need to be changed too.
    ///
    /// §207
    pub fn copy_node_list(&mut self, mut p: Pointer) -> Pointer {
        let mut ret: Pointer = Pointer(0);
        let mut h: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut words: i32 = 0;
        h = self.get_avail();
        q = h;
        while p != 0 {
            words = 1;
            if self.memory.is_char_node(p) {
                r = self.get_avail();
            } else {
                match self.memory.type_(p) {
                    HLIST_NODE | VLIST_NODE | UNSET_NODE => {
                        r = self.get_node(BOX_NODE_SIZE);
                        self.memory.mem[(r + 6).index()] = self
                            .memory
                            .mem[(p + 6).index()];
                        self.memory.mem[(r + 5).index()] = self
                            .memory
                            .mem[(p + 5).index()];
                        let t0 = self.copy_node_list(self.memory.list_ptr(p));
                        self.memory.set_list_ptr(r, t0);
                        words = 5;
                    }
                    RULE_NODE => {
                        r = self.get_node(RULE_NODE_SIZE);
                        words = RULE_NODE_SIZE;
                    }
                    INS_NODE => {
                        r = self.get_node(INS_NODE_SIZE);
                        self.memory.mem[(r + 4).index()] = self
                            .memory
                            .mem[(p + 4).index()];
                        self.memory
                            .set_glue_ref_count(
                                self.memory.split_top_ptr(p),
                                self.memory.glue_ref_count(self.memory.split_top_ptr(p)) + 1,
                            );
                        let t1 = self.copy_node_list(self.memory.ins_ptr(p));
                        self.memory.set_ins_ptr(r, t1);
                        words = 4;
                    }
                    WHATSIT_NODE => {
                        match self.memory.subtype(p) {
                            OPEN_NODE => {
                                r = self.get_node(OPEN_NODE_SIZE);
                                words = OPEN_NODE_SIZE;
                            }
                            WRITE_NODE | SPECIAL_NODE => {
                                r = self.get_node(WRITE_NODE_SIZE);
                                self.memory
                                    .set_token_ref_count(
                                        self.memory.write_tokens(p).0,
                                        self.memory.token_ref_count(self.memory.write_tokens(p).0)
                                            + 1,
                                    );
                                words = WRITE_NODE_SIZE;
                            }
                            CLOSE_NODE | LANGUAGE_NODE => {
                                r = self.get_node(SMALL_NODE_SIZE);
                                words = SMALL_NODE_SIZE;
                            }
                            _ => {
                                self.confusion(StrNumber(1296));
                            }
                        };
                    }
                    GLUE_NODE => {
                        r = self.get_node(SMALL_NODE_SIZE);
                        self.memory
                            .set_glue_ref_count(
                                self.memory.llink(p),
                                self.memory.glue_ref_count(self.memory.llink(p)) + 1,
                            );
                        self.memory.set_llink(r, self.memory.llink(p));
                        let t2 = self.copy_node_list(self.memory.rlink(p));
                        self.memory.set_rlink(r, t2);
                    }
                    KERN_NODE | MATH_NODE | PENALTY_NODE => {
                        r = self.get_node(SMALL_NODE_SIZE);
                        words = SMALL_NODE_SIZE;
                    }
                    LIGATURE_NODE => {
                        r = self.get_node(SMALL_NODE_SIZE);
                        self.memory.mem[(r + 1).index()] = self
                            .memory
                            .mem[(p + 1).index()];
                        let t3 = self.copy_node_list(self.memory.lig_ptr(p));
                        self.memory.set_lig_ptr(r, t3);
                    }
                    DISC_NODE => {
                        r = self.get_node(SMALL_NODE_SIZE);
                        let t4 = self.copy_node_list(self.memory.llink(p));
                        self.memory.set_llink(r, t4);
                        let t5 = self.copy_node_list(self.memory.rlink(p));
                        self.memory.set_rlink(r, t5);
                    }
                    MARK_NODE => {
                        r = self.get_node(SMALL_NODE_SIZE);
                        self.memory
                            .set_token_ref_count(
                                self.memory.mark_ptr(p),
                                self.memory.token_ref_count(self.memory.mark_ptr(p)) + 1,
                            );
                        words = SMALL_NODE_SIZE;
                    }
                    ADJUST_NODE => {
                        r = self.get_node(SMALL_NODE_SIZE);
                        let t6 = self.copy_node_list(Pointer(self.memory.mark_ptr(p))).0;
                        self.memory.set_mark_ptr(r, t6);
                    }
                    _ => {
                        self.confusion(StrNumber(353));
                    }
                };
            };
            while words > 0 {
                words -= 1;
                self.memory.mem[(r + words).index()] = self
                    .memory
                    .mem[(p + words).index()];
            }
            self.memory.set_link(q, r);
            q = r;
            p = self.memory.link(p);
        }
        self.memory.set_link(q, Pointer(0));
        q = self.memory.link(h);
        self.memory.set_link(h, self.memory.avail);
        self.memory.avail = h;
        self.memory.dyn_used -= 1;
        ret = q;
        ret
    }
}
