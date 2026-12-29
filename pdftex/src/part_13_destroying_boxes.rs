//! Part 13: Destroying boxes
//!
//! # §223
//!
//! When we are done with a node list, we are obliged to return it to free
//! storage, including all of its sublists. The recursive procedure
//! `flush_node_list` does this for us.
use super::*;
impl Tex {
    /// Reference count preceding a token list.
    ///
    /// §224
    pub fn token_ref_count(&self, p: i32) -> i32 {
        self.info(p)
    }
    /// Reference count preceding a token list.
    ///
    /// §224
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
    /// §224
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
    /// §225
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
    /// §226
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
                                WRITE_NODE | SPECIAL_NODE | 4 => {
                                    self.delete_token_ref(self.write_tokens(p));
                                    self.free_node(p, WRITE_NODE_SIZE);
                                    break 'l30;
                                }
                                CLOSE_NODE | LANGUAGE_NODE => {
                                    self.free_node(p, SMALL_NODE_SIZE);
                                }
                                7 | 8 => {
                                    self.delete_token_ref(self.pdf_literal_data(p));
                                    self.free_node(p, WRITE_NODE_SIZE);
                                }
                                40 => {
                                    if self.pdf_colorstack_cmd(p) <= 1 {
                                        self.delete_token_ref(self.pdf_colorstack_data(p));
                                        self.free_node(p, 3);
                                    } else {
                                        self.free_node(p, 2);
                                    };
                                }
                                41 => {
                                    self.delete_token_ref(self.pdf_setmatrix_data(p));
                                    self.free_node(p, 2);
                                }
                                42 => {
                                    self.free_node(p, 2);
                                }
                                43 => {
                                    self.free_node(p, 2);
                                }
                                10 => {
                                    self.free_node(p, 2);
                                }
                                12 => {
                                    self.free_node(p, 5);
                                }
                                14 => {
                                    self.free_node(p, 5);
                                }
                                15 => {
                                    self.delete_token_ref(self.pdf_annot_data(p));
                                    self.free_node(p, 7);
                                }
                                16 => {
                                    if self.pdf_link_attr(p) != 0 {
                                        self.delete_token_ref(self.pdf_link_attr(p));
                                    }
                                    if self.pdf_action_refcount(self.pdf_link_action(p)) == 0 {
                                        if self.type_(self.pdf_link_action(p)) == 3 {
                                            self.delete_token_ref(
                                                self.pdf_action_user_tokens(self.pdf_link_action(p)),
                                            );
                                        } else {
                                            if self.pdf_action_file(self.pdf_link_action(p)) != 0 {
                                                self.delete_token_ref(
                                                    self.pdf_action_file(self.pdf_link_action(p)),
                                                );
                                            }
                                            if self.type_(self.pdf_link_action(p)) == 0 {
                                                self.delete_token_ref(
                                                    self.pdf_action_page_tokens(self.pdf_link_action(p)),
                                                );
                                            } else if ((self.subtype(self.pdf_link_action(p)) != 0)
                                                && (1 != 0)) as i32 == 1
                                            {
                                                self.delete_token_ref(self.link(self.pdf_link_action(p)));
                                            }
                                            if ((self.subtype(self.pdf_link_action(p)) != 0)
                                                && (2 != 0)) as i32 == 2
                                            {
                                                self.delete_token_ref(
                                                    self.pdf_action_struct_id(self.pdf_link_action(p)),
                                                );
                                            }
                                        };
                                        self.free_node(self.pdf_link_action(p), 4);
                                    } else {
                                        self.set_pdf_action_refcount(
                                            self.pdf_link_action(p),
                                            self.pdf_action_refcount(self.pdf_link_action(p)) - 1,
                                        );
                                    };
                                    self.free_node(p, 7);
                                }
                                17 => {
                                    self.free_node(p, SMALL_NODE_SIZE);
                                }
                                19 => {
                                    if self.pdf_dest_named_id(p) > 0 {
                                        self.delete_token_ref(self.pdf_dest_id(p));
                                    }
                                    self.free_node(p, 7);
                                }
                                20 | 21 => {
                                    if self.pdf_thread_named_id(p) > 0 {
                                        self.delete_token_ref(self.pdf_thread_id(p));
                                    }
                                    if self.pdf_thread_attr(p) != 0 {
                                        self.delete_token_ref(self.pdf_thread_attr(p));
                                    }
                                    self.free_node(p, 7);
                                }
                                22 => {
                                    self.free_node(p, SMALL_NODE_SIZE);
                                }
                                23 => {
                                    self.free_node(p, SMALL_NODE_SIZE);
                                }
                                36 => {
                                    self.free_node(p, SMALL_NODE_SIZE);
                                }
                                37 => {
                                    self.delete_glue_ref(self.snap_glue_ptr(p));
                                    self.free_node(p, 3);
                                }
                                38 => {
                                    self.free_node(p, SMALL_NODE_SIZE);
                                }
                                45 => {
                                    self.free_node(p, SMALL_NODE_SIZE);
                                }
                                46 => {
                                    self.free_node(p, SMALL_NODE_SIZE);
                                }
                                47 => {
                                    self.free_node(p, SMALL_NODE_SIZE);
                                }
                                48 => {
                                    self.free_node(p, SMALL_NODE_SIZE);
                                }
                                49 => {
                                    self.free_node(p, SMALL_NODE_SIZE);
                                }
                                _ => {
                                    self.confusion(1893);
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
                        MARGIN_KERN_NODE => {
                            self.set_link(self.margin_char(p), self.avail);
                            self.avail = self.margin_char(p);
                            self.dyn_used -= 1;
                            self.free_node(p, MARGIN_KERN_NODE_SIZE);
                            break 'l30;
                        }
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
                            self.flush_node_list(self.adjust_ptr(p));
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
                            self.confusion(365);
                        }
                    };
                    self.free_node(p, SMALL_NODE_SIZE);
                };
            };
            p = q;
        }
    }
}
