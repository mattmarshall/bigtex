//! Part 13: Destroying boxes
//!
//! # §202
//!
//! When we are done with a node list, we are obliged to return it to free
//! storage, including all of its sublists. The recursive procedure
//! `flush_node_list` does this for us.
use super::*;
impl Tex {
    /// Reference count preceding a token list.
    ///
    /// §203
    pub fn token_ref_count(&self, p: i32) -> i32 {
        self.info(p)
    }
    /// Reference count preceding a token list.
    ///
    /// §203
    pub fn set_token_ref_count(&mut self, p: i32, v: i32) {
        self.set_info(p, v);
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
    pub fn delete_token_ref(&mut self, mut p: i32) {
        if self.token_ref_count(p) == 0 {
            self.flush_list(p);
        } else {
            self.set_token_ref_count(p, self.token_ref_count(p) - 1);
        };
    }
    /// `p` points to a glue specification.
    ///
    /// Similarly, `delete_glue_ref` is called when a pointer to a glue
    /// specification is being withdrawn.
    ///
    /// §204
    pub fn delete_glue_ref(&mut self, mut p: i32) {
        if self.glue_ref_count(p) == 0 {
            self.free_node(p, GLUE_SPEC_SIZE);
        } else {
            self.set_glue_ref_count(p, self.glue_ref_count(p) - 1);
        };
    }
    /// Erase list of nodes starting at `p`.
    ///
    /// Now we are ready to delete any node list, recursively.
    /// In practice, the nodes deleted are usually charnodes (about 2/3 of the time),
    /// and they are glue nodes in about half of the remaining cases.
    ///
    /// §205
    pub fn flush_node_list(&mut self, mut p: i32) {
        let mut q: i32 = 0;
        while p != 0 {
            q = self.link(p);
            if self.is_char_node(p) {
                self.set_link(p, self.avail);
                self.avail = p;
                self.dyn_used -= 1;
            } else {
                'l30: {
                    match self.type_(p) {
                        HLIST_NODE | VLIST_NODE | UNSET_NODE => {
                            self.flush_node_list(self.list_ptr(p));
                            self.free_node(p, BOX_NODE_SIZE);
                            break 'l30;
                        }
                        RULE_NODE => {
                            self.free_node(p, RULE_NODE_SIZE);
                            break 'l30;
                        }
                        INS_NODE => {
                            self.flush_node_list(self.ins_ptr(p));
                            self.delete_glue_ref(self.split_top_ptr(p));
                            self.free_node(p, INS_NODE_SIZE);
                            break 'l30;
                        }
                        WHATSIT_NODE => {
                            match self.subtype(p) {
                                OPEN_NODE => {
                                    self.free_node(p, OPEN_NODE_SIZE);
                                }
                                WRITE_NODE | SPECIAL_NODE => {
                                    self.delete_token_ref(self.write_tokens(p));
                                    self.free_node(p, WRITE_NODE_SIZE);
                                    break 'l30;
                                }
                                CLOSE_NODE | LANGUAGE_NODE => {
                                    self.free_node(p, SMALL_NODE_SIZE);
                                }
                                _ => {
                                    self.confusion(1297);
                                }
                            };
                            break 'l30;
                        }
                        GLUE_NODE => {
                            if self.glue_ref_count(self.llink(p)) == 0 {
                                self.free_node(self.llink(p), GLUE_SPEC_SIZE);
                            } else {
                                self.set_glue_ref_count(
                                    self.llink(p),
                                    self.glue_ref_count(self.llink(p)) - 1,
                                );
                            };
                            if self.rlink(p) != 0 {
                                self.flush_node_list(self.rlink(p));
                            }
                        }
                        KERN_NODE | MATH_NODE | PENALTY_NODE => {}
                        LIGATURE_NODE => {
                            self.flush_node_list(self.lig_ptr(p));
                        }
                        MARK_NODE => {
                            self.delete_token_ref(self.mark_ptr(p));
                        }
                        DISC_NODE => {
                            self.flush_node_list(self.llink(p));
                            self.flush_node_list(self.rlink(p));
                        }
                        ADJUST_NODE => {
                            self.flush_node_list(self.mark_ptr(p));
                        }
                        STYLE_NODE => {
                            self.free_node(p, STYLE_NODE_SIZE);
                            break 'l30;
                        }
                        CHOICE_NODE => {
                            self.flush_node_list(self.display_mlist(p));
                            self.flush_node_list(self.text_mlist(p));
                            self.flush_node_list(self.script_mlist(p));
                            self.flush_node_list(self.script_script_mlist(p));
                            self.free_node(p, STYLE_NODE_SIZE);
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
                            if self.link(p + 1) >= SUB_BOX {
                                self.flush_node_list(self.info(p + 1));
                            }
                            if self.link(p + 2) >= SUB_BOX {
                                self.flush_node_list(self.info(p + 2));
                            }
                            if self.link(p + 3) >= SUB_BOX {
                                self.flush_node_list(self.info(p + 3));
                            }
                            if self.type_(p) == RADICAL_NOAD {
                                self.free_node(p, RADICAL_NOAD_SIZE);
                            } else if self.type_(p) == ACCENT_NOAD {
                                self.free_node(p, ACCENT_NOAD_SIZE);
                            } else {
                                self.free_node(p, NOAD_SIZE);
                            };
                            break 'l30;
                        }
                        LEFT_NOAD | RIGHT_NOAD => {
                            self.free_node(p, NOAD_SIZE);
                            break 'l30;
                        }
                        FRACTION_NOAD => {
                            self.flush_node_list(self.info(p + 2));
                            self.flush_node_list(self.info(p + 3));
                            self.free_node(p, FRACTION_NOAD_SIZE);
                            break 'l30;
                        }
                        _ => {
                            self.confusion(352);
                        }
                    };
                    self.free_node(p, SMALL_NODE_SIZE);
                };
            };
            p = q;
        }
    }
}
