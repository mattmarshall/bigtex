//! Part 14: Copying boxes
//!
//! # §206
//!
//! Another recursive operation that acts on boxes is sometimes needed: The
//! procedure `copy_node_list` returns a pointer to another node list that has
//! the same structure and meaning as the original. Note that since glue
//! specifications and token lists have reference counts, we need not make
//! copies of them. Reference counts can never get too large to fit in a
//! halfword, since each pointer to a node is in a different memory address,
//! and the total number of memory addresses fits in a halfword.
//!
//! (Well, there actually are also references from outside `mem`; if the
//! `save_stack` is made arbitrarily large, it would theoretically be possible
//! to break TeX by overflowing a reference count. But who would want to do that?)
use super::*;
impl Tex {
    /// Makes a duplicate of the node list that starts at `p` and returns a pointer to the new list.
    ///
    /// The copying procedure copies words en masse without bothering
    /// to look at their individual fields. If the node format changes—for
    /// example, if the size is altered, or if some link field is moved to another
    /// relative position—then this code may need to be changed too.
    ///
    /// §207
    pub fn copy_node_list(&mut self, mut p: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut h: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        let mut words: i32 = 0;
        h = self.get_avail();
        q = h;
        while p != 0 {
            words = 1;
            if self.is_char_node(p) {
                r = self.get_avail();
            } else {
                match self.type_(p) {
                    HLIST_NODE | VLIST_NODE | UNSET_NODE => {
                        r = self.get_node(BOX_NODE_SIZE);
                        self.mem[(r + 6) as usize] = self.mem[(p + 6) as usize];
                        self.mem[(r + 5) as usize] = self.mem[(p + 5) as usize];
                        let t0 = self.copy_node_list(self.list_ptr(p));
                        self.set_list_ptr(r, t0);
                        words = 5;
                    }
                    RULE_NODE => {
                        r = self.get_node(RULE_NODE_SIZE);
                        words = RULE_NODE_SIZE;
                    }
                    INS_NODE => {
                        r = self.get_node(INS_NODE_SIZE);
                        self.mem[(r + 4) as usize] = self.mem[(p + 4) as usize];
                        self.set_glue_ref_count(
                            self.split_top_ptr(p),
                            self.glue_ref_count(self.split_top_ptr(p)) + 1,
                        );
                        let t1 = self.copy_node_list(self.ins_ptr(p));
                        self.set_ins_ptr(r, t1);
                        words = 4;
                    }
                    WHATSIT_NODE => {
                        match self.subtype(p) {
                            OPEN_NODE => {
                                r = self.get_node(OPEN_NODE_SIZE);
                                words = OPEN_NODE_SIZE;
                            }
                            WRITE_NODE | SPECIAL_NODE => {
                                r = self.get_node(WRITE_NODE_SIZE);
                                self.set_token_ref_count(
                                    self.write_tokens(p),
                                    self.token_ref_count(self.write_tokens(p)) + 1,
                                );
                                words = WRITE_NODE_SIZE;
                            }
                            CLOSE_NODE | LANGUAGE_NODE => {
                                r = self.get_node(SMALL_NODE_SIZE);
                                words = SMALL_NODE_SIZE;
                            }
                            _ => {
                                self.confusion(1296);
                            }
                        };
                    }
                    GLUE_NODE => {
                        r = self.get_node(SMALL_NODE_SIZE);
                        self.set_glue_ref_count(
                            self.llink(p),
                            self.glue_ref_count(self.llink(p)) + 1,
                        );
                        self.set_llink(r, self.llink(p));
                        let t2 = self.copy_node_list(self.rlink(p));
                        self.set_rlink(r, t2);
                    }
                    KERN_NODE | MATH_NODE | PENALTY_NODE => {
                        r = self.get_node(SMALL_NODE_SIZE);
                        words = SMALL_NODE_SIZE;
                    }
                    LIGATURE_NODE => {
                        r = self.get_node(SMALL_NODE_SIZE);
                        self.mem[(r + 1) as usize] = self.mem[(p + 1) as usize];
                        let t3 = self.copy_node_list(self.lig_ptr(p));
                        self.set_lig_ptr(r, t3);
                    }
                    DISC_NODE => {
                        r = self.get_node(SMALL_NODE_SIZE);
                        let t4 = self.copy_node_list(self.llink(p));
                        self.set_llink(r, t4);
                        let t5 = self.copy_node_list(self.rlink(p));
                        self.set_rlink(r, t5);
                    }
                    MARK_NODE => {
                        r = self.get_node(SMALL_NODE_SIZE);
                        self.set_token_ref_count(
                            self.mark_ptr(p),
                            self.token_ref_count(self.mark_ptr(p)) + 1,
                        );
                        words = SMALL_NODE_SIZE;
                    }
                    ADJUST_NODE => {
                        r = self.get_node(SMALL_NODE_SIZE);
                        let t6 = self.copy_node_list(self.mark_ptr(p));
                        self.set_mark_ptr(r, t6);
                    }
                    _ => {
                        self.confusion(353);
                    }
                };
            };
            while words > 0 {
                words -= 1;
                self.mem[(r + words) as usize] = self.mem[(p + words) as usize];
            }
            self.set_link(q, r);
            q = r;
            p = self.link(p);
        }
        self.set_link(q, 0);
        q = self.link(h);
        self.set_link(h, self.avail);
        self.avail = h;
        self.dyn_used -= 1;
        ret = q;
        ret
    }
}
