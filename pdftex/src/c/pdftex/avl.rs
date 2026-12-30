//! From `avl`.

use crate::Tex;
use crate::system::search::tree;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn avl_create(&mut self, compare: Function, param: Ptr<Void>, mut allocator: Ptr<LibavlAllocator>) -> Ptr<AvlTable> {
        let mut tree: Ptr<AvlTable> = Ptr::null();
        assert!(!compare.is_null());
        if allocator.is_null() {
            allocator = self.external.c.avl_allocator_default;
        }
        tree = self.call_3(self.external.c.memory.get(allocator.libavl_malloc()), allocator, 48).cast::<AvlTable>();
        if tree.is_null() {
            return Ptr::null();
        }
        self.external.c.memory.set(tree.avl_root(), Ptr::null());
        self.external.c.memory.set(tree.avl_compare(), compare);
        self.external.c.memory.set(tree.avl_param(), param);
        self.external.c.memory.set(tree.avl_alloc(), allocator);
        self.external.c.memory.set(tree.avl_count(), 0);
        self.external.c.memory.set(tree.avl_generation(), 0);
        tree
    }

    pub(crate) fn avl_find(&mut self, tree: Ptr<AvlTable>, item: Ptr<Void>) -> Ptr<Void> {
        let mut p: Ptr<AvlNode> = Ptr::null();
        assert!(!tree.is_null() && !item.is_null());
        p = self.external.c.memory.get(tree.avl_root());
        while !p.is_null() {
            let cmp_: i32 = self.call_4(self.external.c.memory.get(tree.avl_compare()), item, self.external.c.memory.get(p.avl_data()), self.external.c.memory.get(tree.avl_param()));
            if cmp_ < 0 {
                p = self.external.c.memory.get(p.avl_link());
            } else if cmp_ > 0 {
                p = self.external.c.memory.get(p.avl_link().at(1));
            } else {
                return self.external.c.memory.get(p.avl_data());
            }
        }
        Ptr::null()
    }

    pub(crate) fn avl_probe(&mut self, tree: Ptr<AvlTable>, item: Ptr<Void>) -> Ptr<Ptr<Void>> {
        let frame = self.external.c.memory.enter();
        let da = self.external.c.memory.local::<u8>(32);
        let mut y: Ptr<AvlNode> = Ptr::null();
        let mut z: Ptr<AvlNode> = Ptr::null();
        let mut p: Ptr<AvlNode> = Ptr::null();
        let mut q: Ptr<AvlNode> = Ptr::null();
        let mut n: Ptr<AvlNode> = Ptr::null();
        let mut w: Ptr<AvlNode> = Ptr::null();
        let mut dir: i32 = 0;
        let mut k: i32 = 0;
        assert!(!tree.is_null() && !item.is_null());
        z = tree.avl_root().cast::<AvlNode>();
        y = self.external.c.memory.get(tree.avl_root());
        dir = 0;
        q = z;
        p = y;
        while !p.is_null() {
            let cmp_: i32 = self.call_4(self.external.c.memory.get(tree.avl_compare()), item, self.external.c.memory.get(p.avl_data()), self.external.c.memory.get(tree.avl_param()));
            if cmp_ == 0 {
                let result = p.avl_data();
                self.external.c.memory.leave(frame);
                return result;
            }
            if self.external.c.memory.get(p.avl_balance()) as i32 != 0 {
                z = q;
                y = p;
                k = 0;
            }
            dir = i32::from(cmp_ > 0);
            let old = k;
            k += 1;
            self.external.c.memory.set(da.at(old), dir as u8);
            q = p;
            p = self.external.c.memory.get(p.avl_link().at(dir));
        }
        let value = self.call_3(self.external.c.memory.get(self.external.c.memory.get(tree.avl_alloc()).libavl_malloc()), self.external.c.memory.get(tree.avl_alloc()), 32).cast::<AvlNode>();
        self.external.c.memory.set(q.avl_link().at(dir), value);
        n = value;
        if n.is_null() {
            let result_2 = Ptr::null();
            self.external.c.memory.leave(frame);
            return result_2;
        }
        self.external.c.memory.set(tree.avl_count(), self.external.c.memory.get(tree.avl_count()).wrapping_add(1));
        self.external.c.memory.set(n.avl_data(), item);
        let value_2 = Ptr::null();
        self.external.c.memory.set(n.avl_link().at(1), value_2);
        self.external.c.memory.set(n.avl_link(), value_2);
        self.external.c.memory.set(n.avl_balance(), 0);
        if y.is_null() {
            let result_3 = n.avl_data();
            self.external.c.memory.leave(frame);
            return result_3;
        }
        p = y;
        k = 0;
        while p != n {
            if self.external.c.memory.get(da.at(k)) as i32 == 0 {
                self.external.c.memory.set(p.avl_balance(), self.external.c.memory.get(p.avl_balance()) - 1);
            } else {
                self.external.c.memory.set(p.avl_balance(), self.external.c.memory.get(p.avl_balance()) + 1);
            }
            p = self.external.c.memory.get(p.avl_link().at(self.external.c.memory.get(da.at(k))));
            k += 1;
        }
        if self.external.c.memory.get(y.avl_balance()) as i32 == -2 {
            let x: Ptr<AvlNode> = self.external.c.memory.get(y.avl_link());
            if self.external.c.memory.get(x.avl_balance()) as i32 == -1 {
                w = x;
                self.external.c.memory.set(y.avl_link(), self.external.c.memory.get(x.avl_link().at(1)));
                self.external.c.memory.set(x.avl_link().at(1), y);
                self.external.c.memory.set(y.avl_balance(), 0);
                self.external.c.memory.set(x.avl_balance(), 0);
            } else {
                assert!(self.external.c.memory.get(x.avl_balance()) as i32 == 1);
                w = self.external.c.memory.get(x.avl_link().at(1));
                self.external.c.memory.set(x.avl_link().at(1), self.external.c.memory.get(w.avl_link()));
                self.external.c.memory.set(w.avl_link(), x);
                self.external.c.memory.set(y.avl_link(), self.external.c.memory.get(w.avl_link().at(1)));
                self.external.c.memory.set(w.avl_link().at(1), y);
                if self.external.c.memory.get(w.avl_balance()) as i32 == -1 {
                    self.external.c.memory.set(x.avl_balance(), 0);
                    self.external.c.memory.set(y.avl_balance(), 1);
                } else if self.external.c.memory.get(w.avl_balance()) as i32 == 0 {
                    self.external.c.memory.set(y.avl_balance(), 0);
                    self.external.c.memory.set(x.avl_balance(), 0);
                } else {
                    self.external.c.memory.set(x.avl_balance(), -1);
                    self.external.c.memory.set(y.avl_balance(), 0);
                }
                self.external.c.memory.set(w.avl_balance(), 0);
            }
        } else if self.external.c.memory.get(y.avl_balance()) as i32 == 2 {
            let x: Ptr<AvlNode> = self.external.c.memory.get(y.avl_link().at(1));
            if self.external.c.memory.get(x.avl_balance()) as i32 == 1 {
                w = x;
                self.external.c.memory.set(y.avl_link().at(1), self.external.c.memory.get(x.avl_link()));
                self.external.c.memory.set(x.avl_link(), y);
                self.external.c.memory.set(y.avl_balance(), 0);
                self.external.c.memory.set(x.avl_balance(), 0);
            } else {
                assert!(self.external.c.memory.get(x.avl_balance()) as i32 == -1);
                w = self.external.c.memory.get(x.avl_link());
                self.external.c.memory.set(x.avl_link(), self.external.c.memory.get(w.avl_link().at(1)));
                self.external.c.memory.set(w.avl_link().at(1), x);
                self.external.c.memory.set(y.avl_link().at(1), self.external.c.memory.get(w.avl_link()));
                self.external.c.memory.set(w.avl_link(), y);
                if self.external.c.memory.get(w.avl_balance()) as i32 == 1 {
                    self.external.c.memory.set(x.avl_balance(), 0);
                    self.external.c.memory.set(y.avl_balance(), -1);
                } else if self.external.c.memory.get(w.avl_balance()) as i32 == 0 {
                    self.external.c.memory.set(y.avl_balance(), 0);
                    self.external.c.memory.set(x.avl_balance(), 0);
                } else {
                    self.external.c.memory.set(x.avl_balance(), 1);
                    self.external.c.memory.set(y.avl_balance(), 0);
                }
                self.external.c.memory.set(w.avl_balance(), 0);
            }
        } else {
            let result_4 = n.avl_data();
            self.external.c.memory.leave(frame);
            return result_4;
        }
        self.external.c.memory.set(z.avl_link().at(i32::from(y != self.external.c.memory.get(z.avl_link()))), w);
        self.external.c.memory.set(tree.avl_generation(), self.external.c.memory.get(tree.avl_generation()).wrapping_add(1));
        let result_5 = n.avl_data();
        self.external.c.memory.leave(frame);
        result_5
    }

    fn avl_insert(&mut self, table: Ptr<AvlTable>, item: Ptr<Void>) -> Ptr<Void> {
        let p: Ptr<Ptr<Void>> = self.avl_probe(table, item);
        if p.is_null() || self.external.c.memory.get(p) == item { Ptr::null() } else { self.external.c.memory.get(p) }
    }

    fn avl_replace(&mut self, table: Ptr<AvlTable>, item: Ptr<Void>) -> Ptr<Void> {
        let p: Ptr<Ptr<Void>> = self.avl_probe(table, item);
        if p.is_null() || self.external.c.memory.get(p) == item {
            return Ptr::null();
        } else {
            let r: Ptr<Void> = self.external.c.memory.get(p);
            self.external.c.memory.set(p, item);
            return r;
        }
    }

    pub(crate) fn avl_delete(&mut self, tree: Ptr<AvlTable>, item: Ptr<Void>) -> Ptr<Void> {
        let frame = self.external.c.memory.enter();
        let pa = self.external.c.memory.local::<Ptr<AvlNode>>(32);
        let da = self.external.c.memory.local::<u8>(32);
        let mut k: i32 = 0;
        let mut p: Ptr<AvlNode> = Ptr::null();
        let mut cmp_: i32 = 0;
        let mut res: Ptr<Void> = Ptr::null();
        assert!(!tree.is_null() && !item.is_null());
        k = 0;
        p = tree.avl_root().cast::<AvlNode>();
        cmp_ = -1;
        while cmp_ != 0 {
            let dir: i32 = i32::from(cmp_ > 0);
            self.external.c.memory.set(pa.at(k), p);
            let old = k;
            k += 1;
            self.external.c.memory.set(da.at(old), dir as u8);
            p = self.external.c.memory.get(p.avl_link().at(dir));
            if p.is_null() {
                let result = Ptr::null();
                self.external.c.memory.leave(frame);
                return result;
            }
            cmp_ = self.call_4(self.external.c.memory.get(tree.avl_compare()), item, self.external.c.memory.get(p.avl_data()), self.external.c.memory.get(tree.avl_param()));
        }
        res = self.external.c.memory.get(p.avl_data());
        if self.external.c.memory.get(p.avl_link().at(1)).is_null() {
            self.external.c.memory.set(self.external.c.memory.get(pa.at(k - 1)).avl_link().at(self.external.c.memory.get(da.at(k - 1))), self.external.c.memory.get(p.avl_link()));
        } else {
            let mut r: Ptr<AvlNode> = self.external.c.memory.get(p.avl_link().at(1));
            if self.external.c.memory.get(r.avl_link()).is_null() {
                self.external.c.memory.set(r.avl_link(), self.external.c.memory.get(p.avl_link()));
                self.external.c.memory.set(r.avl_balance(), self.external.c.memory.get(p.avl_balance()));
                self.external.c.memory.set(self.external.c.memory.get(pa.at(k - 1)).avl_link().at(self.external.c.memory.get(da.at(k - 1))), r);
                self.external.c.memory.set(da.at(k), 1);
                let old_2 = k;
                k += 1;
                self.external.c.memory.set(pa.at(old_2), r);
            } else {
                let mut s: Ptr<AvlNode> = Ptr::null();
                let old_3 = k;
                k += 1;
                let j: i32 = old_3;
                loop {
                    self.external.c.memory.set(da.at(k), 0);
                    let old_4 = k;
                    k += 1;
                    self.external.c.memory.set(pa.at(old_4), r);
                    s = self.external.c.memory.get(r.avl_link());
                    if self.external.c.memory.get(s.avl_link()).is_null() {
                        break;
                    }
                    r = s;
                }
                self.external.c.memory.set(s.avl_link(), self.external.c.memory.get(p.avl_link()));
                self.external.c.memory.set(r.avl_link(), self.external.c.memory.get(s.avl_link().at(1)));
                self.external.c.memory.set(s.avl_link().at(1), self.external.c.memory.get(p.avl_link().at(1)));
                self.external.c.memory.set(s.avl_balance(), self.external.c.memory.get(p.avl_balance()));
                self.external.c.memory.set(self.external.c.memory.get(pa.at(j - 1)).avl_link().at(self.external.c.memory.get(da.at(j - 1))), s);
                self.external.c.memory.set(da.at(j), 1);
                self.external.c.memory.set(pa.at(j), s);
            }
        }
        self.call_5(self.external.c.memory.get(self.external.c.memory.get(tree.avl_alloc()).libavl_free()), self.external.c.memory.get(tree.avl_alloc()), p.cast::<Void>());
        assert!(k > 0);
        while {
            k -= 1;
            k > 0
        } {
            let y: Ptr<AvlNode> = self.external.c.memory.get(pa.at(k));
            if self.external.c.memory.get(da.at(k)) as i32 == 0 {
                self.external.c.memory.set(y.avl_balance(), self.external.c.memory.get(y.avl_balance()) + 1);
                if self.external.c.memory.get(y.avl_balance()) as i32 == 1 {
                    break;
                } else if self.external.c.memory.get(y.avl_balance()) as i32 == 2 {
                    let x: Ptr<AvlNode> = self.external.c.memory.get(y.avl_link().at(1));
                    if self.external.c.memory.get(x.avl_balance()) as i32 == -1 {
                        let mut w: Ptr<AvlNode> = Ptr::null();
                        assert!(self.external.c.memory.get(x.avl_balance()) as i32 == -1);
                        w = self.external.c.memory.get(x.avl_link());
                        self.external.c.memory.set(x.avl_link(), self.external.c.memory.get(w.avl_link().at(1)));
                        self.external.c.memory.set(w.avl_link().at(1), x);
                        self.external.c.memory.set(y.avl_link().at(1), self.external.c.memory.get(w.avl_link()));
                        self.external.c.memory.set(w.avl_link(), y);
                        if self.external.c.memory.get(w.avl_balance()) as i32 == 1 {
                            self.external.c.memory.set(x.avl_balance(), 0);
                            self.external.c.memory.set(y.avl_balance(), -1);
                        } else if self.external.c.memory.get(w.avl_balance()) as i32 == 0 {
                            self.external.c.memory.set(y.avl_balance(), 0);
                            self.external.c.memory.set(x.avl_balance(), 0);
                        } else {
                            self.external.c.memory.set(x.avl_balance(), 1);
                            self.external.c.memory.set(y.avl_balance(), 0);
                        }
                        self.external.c.memory.set(w.avl_balance(), 0);
                        self.external.c.memory.set(self.external.c.memory.get(pa.at(k - 1)).avl_link().at(self.external.c.memory.get(da.at(k - 1))), w);
                    } else {
                        self.external.c.memory.set(y.avl_link().at(1), self.external.c.memory.get(x.avl_link()));
                        self.external.c.memory.set(x.avl_link(), y);
                        self.external.c.memory.set(self.external.c.memory.get(pa.at(k - 1)).avl_link().at(self.external.c.memory.get(da.at(k - 1))), x);
                        if self.external.c.memory.get(x.avl_balance()) as i32 == 0 {
                            self.external.c.memory.set(x.avl_balance(), -1);
                            self.external.c.memory.set(y.avl_balance(), 1);
                            break;
                        } else {
                            self.external.c.memory.set(y.avl_balance(), 0);
                            self.external.c.memory.set(x.avl_balance(), 0);
                        }
                    }
                }
            } else {
                self.external.c.memory.set(y.avl_balance(), self.external.c.memory.get(y.avl_balance()) - 1);
                if self.external.c.memory.get(y.avl_balance()) as i32 == -1 {
                    break;
                } else if self.external.c.memory.get(y.avl_balance()) as i32 == -2 {
                    let x: Ptr<AvlNode> = self.external.c.memory.get(y.avl_link());
                    if self.external.c.memory.get(x.avl_balance()) as i32 == 1 {
                        let mut w: Ptr<AvlNode> = Ptr::null();
                        assert!(self.external.c.memory.get(x.avl_balance()) as i32 == 1);
                        w = self.external.c.memory.get(x.avl_link().at(1));
                        self.external.c.memory.set(x.avl_link().at(1), self.external.c.memory.get(w.avl_link()));
                        self.external.c.memory.set(w.avl_link(), x);
                        self.external.c.memory.set(y.avl_link(), self.external.c.memory.get(w.avl_link().at(1)));
                        self.external.c.memory.set(w.avl_link().at(1), y);
                        if self.external.c.memory.get(w.avl_balance()) as i32 == -1 {
                            self.external.c.memory.set(x.avl_balance(), 0);
                            self.external.c.memory.set(y.avl_balance(), 1);
                        } else if self.external.c.memory.get(w.avl_balance()) as i32 == 0 {
                            self.external.c.memory.set(y.avl_balance(), 0);
                            self.external.c.memory.set(x.avl_balance(), 0);
                        } else {
                            self.external.c.memory.set(x.avl_balance(), -1);
                            self.external.c.memory.set(y.avl_balance(), 0);
                        }
                        self.external.c.memory.set(w.avl_balance(), 0);
                        self.external.c.memory.set(self.external.c.memory.get(pa.at(k - 1)).avl_link().at(self.external.c.memory.get(da.at(k - 1))), w);
                    } else {
                        self.external.c.memory.set(y.avl_link(), self.external.c.memory.get(x.avl_link().at(1)));
                        self.external.c.memory.set(x.avl_link().at(1), y);
                        self.external.c.memory.set(self.external.c.memory.get(pa.at(k - 1)).avl_link().at(self.external.c.memory.get(da.at(k - 1))), x);
                        if self.external.c.memory.get(x.avl_balance()) as i32 == 0 {
                            self.external.c.memory.set(x.avl_balance(), 1);
                            self.external.c.memory.set(y.avl_balance(), -1);
                            break;
                        } else {
                            self.external.c.memory.set(y.avl_balance(), 0);
                            self.external.c.memory.set(x.avl_balance(), 0);
                        }
                    }
                }
            }
        }
        self.external.c.memory.set(tree.avl_count(), self.external.c.memory.get(tree.avl_count()).wrapping_sub(1));
        self.external.c.memory.set(tree.avl_generation(), self.external.c.memory.get(tree.avl_generation()).wrapping_add(1));
        let result_2 = res;
        self.external.c.memory.leave(frame);
        result_2
    }

    fn trav_refresh(&mut self, trav: Ptr<AvlTraverser>) {
        assert!(!trav.is_null());
        self.external.c.memory.set(trav.avl_generation(), self.external.c.memory.get(self.external.c.memory.get(trav.avl_table()).avl_generation()));
        if !self.external.c.memory.get(trav.avl_node()).is_null() {
            let cmp_: Function = self.external.c.memory.get(self.external.c.memory.get(trav.avl_table()).avl_compare());
            let param: Ptr<Void> = self.external.c.memory.get(self.external.c.memory.get(trav.avl_table()).avl_param());
            let node: Ptr<AvlNode> = self.external.c.memory.get(trav.avl_node());
            let mut i: Ptr<AvlNode> = Ptr::null();
            self.external.c.memory.set(trav.avl_height(), 0);
            i = self.external.c.memory.get(self.external.c.memory.get(trav.avl_table()).avl_root());
            while i != node {
                assert!(self.external.c.memory.get(trav.avl_height()) < 32);
                assert!(!i.is_null());
                let old = self.external.c.memory.get(trav.avl_height());
                self.external.c.memory.set(trav.avl_height(), old.wrapping_add(1));
                self.external.c.memory.set(trav.avl_stack().at(old), i);
                let value = self.call_4(cmp_, self.external.c.memory.get(node.avl_data()), self.external.c.memory.get(i.avl_data()), param) > 0;
                i = self.external.c.memory.get(i.avl_link().at(i32::from(value)));
            }
        }
    }

    pub(crate) fn avl_t_init(&mut self, trav: Ptr<AvlTraverser>, tree: Ptr<AvlTable>) {
        self.external.c.memory.set(trav.avl_table(), tree);
        self.external.c.memory.set(trav.avl_node(), Ptr::null());
        self.external.c.memory.set(trav.avl_height(), 0);
        self.external.c.memory.set(trav.avl_generation(), self.external.c.memory.get(tree.avl_generation()));
    }

    pub(crate) fn avl_t_first(&mut self, trav: Ptr<AvlTraverser>, tree: Ptr<AvlTable>) -> Ptr<Void> {
        let mut x: Ptr<AvlNode> = Ptr::null();
        assert!(!tree.is_null() && !trav.is_null());
        self.external.c.memory.set(trav.avl_table(), tree);
        self.external.c.memory.set(trav.avl_height(), 0);
        self.external.c.memory.set(trav.avl_generation(), self.external.c.memory.get(tree.avl_generation()));
        x = self.external.c.memory.get(tree.avl_root());
        if !x.is_null() {
            while !self.external.c.memory.get(x.avl_link()).is_null() {
                assert!(self.external.c.memory.get(trav.avl_height()) < 32);
                let old = self.external.c.memory.get(trav.avl_height());
                self.external.c.memory.set(trav.avl_height(), old.wrapping_add(1));
                self.external.c.memory.set(trav.avl_stack().at(old), x);
                x = self.external.c.memory.get(x.avl_link());
            }
        }
        self.external.c.memory.set(trav.avl_node(), x);
        if !x.is_null() { self.external.c.memory.get(x.avl_data()) } else { Ptr::null() }
    }

    fn avl_t_last(&mut self, trav: Ptr<AvlTraverser>, tree: Ptr<AvlTable>) -> Ptr<Void> {
        let mut x: Ptr<AvlNode> = Ptr::null();
        assert!(!tree.is_null() && !trav.is_null());
        self.external.c.memory.set(trav.avl_table(), tree);
        self.external.c.memory.set(trav.avl_height(), 0);
        self.external.c.memory.set(trav.avl_generation(), self.external.c.memory.get(tree.avl_generation()));
        x = self.external.c.memory.get(tree.avl_root());
        if !x.is_null() {
            while !self.external.c.memory.get(x.avl_link().at(1)).is_null() {
                assert!(self.external.c.memory.get(trav.avl_height()) < 32);
                let old = self.external.c.memory.get(trav.avl_height());
                self.external.c.memory.set(trav.avl_height(), old.wrapping_add(1));
                self.external.c.memory.set(trav.avl_stack().at(old), x);
                x = self.external.c.memory.get(x.avl_link().at(1));
            }
        }
        self.external.c.memory.set(trav.avl_node(), x);
        if !x.is_null() { self.external.c.memory.get(x.avl_data()) } else { Ptr::null() }
    }

    pub(crate) fn avl_t_find(&mut self, trav: Ptr<AvlTraverser>, tree: Ptr<AvlTable>, item: Ptr<Void>) -> Ptr<Void> {
        let mut p: Ptr<AvlNode> = Ptr::null();
        let mut q: Ptr<AvlNode> = Ptr::null();
        assert!(!trav.is_null() && !tree.is_null() && !item.is_null());
        self.external.c.memory.set(trav.avl_table(), tree);
        self.external.c.memory.set(trav.avl_height(), 0);
        self.external.c.memory.set(trav.avl_generation(), self.external.c.memory.get(tree.avl_generation()));
        p = self.external.c.memory.get(tree.avl_root());
        while !p.is_null() {
            let cmp_: i32 = self.call_4(self.external.c.memory.get(tree.avl_compare()), item, self.external.c.memory.get(p.avl_data()), self.external.c.memory.get(tree.avl_param()));
            if cmp_ < 0 {
                q = self.external.c.memory.get(p.avl_link());
            } else if cmp_ > 0 {
                q = self.external.c.memory.get(p.avl_link().at(1));
            } else {
                self.external.c.memory.set(trav.avl_node(), p);
                return self.external.c.memory.get(p.avl_data());
            }
            assert!(self.external.c.memory.get(trav.avl_height()) < 32);
            let old = self.external.c.memory.get(trav.avl_height());
            self.external.c.memory.set(trav.avl_height(), old.wrapping_add(1));
            self.external.c.memory.set(trav.avl_stack().at(old), p);
            p = q;
        }
        self.external.c.memory.set(trav.avl_height(), 0);
        self.external.c.memory.set(trav.avl_node(), Ptr::null());
        Ptr::null()
    }

    fn avl_t_insert(&mut self, trav: Ptr<AvlTraverser>, tree: Ptr<AvlTable>, item: Ptr<Void>) -> Ptr<Void> {
        let mut p: Ptr<Ptr<Void>> = Ptr::null();
        assert!(!trav.is_null() && !tree.is_null() && !item.is_null());
        p = self.avl_probe(tree, item);
        if !p.is_null() {
            self.external.c.memory.set(trav.avl_table(), tree);
            self.external.c.memory.set(trav.avl_node(), p.cast::<i8>().at(-16).cast::<AvlNode>());
            self.external.c.memory.set(trav.avl_generation(), self.external.c.memory.get(tree.avl_generation()).wrapping_sub(1));
            return self.external.c.memory.get(p);
        } else {
            self.avl_t_init(trav, tree);
            return Ptr::null();
        }
    }

    fn avl_t_copy(&mut self, trav: Ptr<AvlTraverser>, src: Ptr<AvlTraverser>) -> Ptr<Void> {
        assert!(!trav.is_null() && !src.is_null());
        if trav != src {
            self.external.c.memory.set(trav.avl_table(), self.external.c.memory.get(src.avl_table()));
            self.external.c.memory.set(trav.avl_node(), self.external.c.memory.get(src.avl_node()));
            self.external.c.memory.set(trav.avl_generation(), self.external.c.memory.get(src.avl_generation()));
            if self.external.c.memory.get(trav.avl_generation()) == self.external.c.memory.get(self.external.c.memory.get(trav.avl_table()).avl_generation()) {
                self.external.c.memory.set(trav.avl_height(), self.external.c.memory.get(src.avl_height()));
                self.external.c.memory.memcpy(trav.avl_stack().cast::<Void>(), src.avl_stack().cast::<Void>(), 8_u64.wrapping_mul(self.external.c.memory.get(trav.avl_height())));
            }
        }
        if !self.external.c.memory.get(trav.avl_node()).is_null() { self.external.c.memory.get(self.external.c.memory.get(trav.avl_node()).avl_data()) } else { Ptr::null() }
    }

    pub(crate) fn avl_t_next(&mut self, trav: Ptr<AvlTraverser>) -> Ptr<Void> {
        let mut x: Ptr<AvlNode> = Ptr::null();
        assert!(!trav.is_null());
        if self.external.c.memory.get(trav.avl_generation()) != self.external.c.memory.get(self.external.c.memory.get(trav.avl_table()).avl_generation()) {
            self.trav_refresh(trav);
        }
        x = self.external.c.memory.get(trav.avl_node());
        if x.is_null() {
            return self.avl_t_first(trav, self.external.c.memory.get(trav.avl_table()));
        } else if !self.external.c.memory.get(x.avl_link().at(1)).is_null() {
            assert!(self.external.c.memory.get(trav.avl_height()) < 32);
            let old = self.external.c.memory.get(trav.avl_height());
            self.external.c.memory.set(trav.avl_height(), old.wrapping_add(1));
            self.external.c.memory.set(trav.avl_stack().at(old), x);
            x = self.external.c.memory.get(x.avl_link().at(1));
            while !self.external.c.memory.get(x.avl_link()).is_null() {
                assert!(self.external.c.memory.get(trav.avl_height()) < 32);
                let old_2 = self.external.c.memory.get(trav.avl_height());
                self.external.c.memory.set(trav.avl_height(), old_2.wrapping_add(1));
                self.external.c.memory.set(trav.avl_stack().at(old_2), x);
                x = self.external.c.memory.get(x.avl_link());
            }
        } else {
            let mut y: Ptr<AvlNode> = Ptr::null();
            loop {
                if self.external.c.memory.get(trav.avl_height()) == 0 {
                    self.external.c.memory.set(trav.avl_node(), Ptr::null());
                    return Ptr::null();
                }
                y = x;
                self.external.c.memory.set(trav.avl_height(), self.external.c.memory.get(trav.avl_height()).wrapping_sub(1));
                x = self.external.c.memory.get(trav.avl_stack().at(self.external.c.memory.get(trav.avl_height())));
                if y != self.external.c.memory.get(x.avl_link().at(1)) {
                    break;
                }
            }
        }
        self.external.c.memory.set(trav.avl_node(), x);
        self.external.c.memory.get(x.avl_data())
    }

    pub(crate) fn avl_t_prev(&mut self, trav: Ptr<AvlTraverser>) -> Ptr<Void> {
        let mut x: Ptr<AvlNode> = Ptr::null();
        assert!(!trav.is_null());
        if self.external.c.memory.get(trav.avl_generation()) != self.external.c.memory.get(self.external.c.memory.get(trav.avl_table()).avl_generation()) {
            self.trav_refresh(trav);
        }
        x = self.external.c.memory.get(trav.avl_node());
        if x.is_null() {
            return self.avl_t_last(trav, self.external.c.memory.get(trav.avl_table()));
        } else if !self.external.c.memory.get(x.avl_link()).is_null() {
            assert!(self.external.c.memory.get(trav.avl_height()) < 32);
            let old = self.external.c.memory.get(trav.avl_height());
            self.external.c.memory.set(trav.avl_height(), old.wrapping_add(1));
            self.external.c.memory.set(trav.avl_stack().at(old), x);
            x = self.external.c.memory.get(x.avl_link());
            while !self.external.c.memory.get(x.avl_link().at(1)).is_null() {
                assert!(self.external.c.memory.get(trav.avl_height()) < 32);
                let old_2 = self.external.c.memory.get(trav.avl_height());
                self.external.c.memory.set(trav.avl_height(), old_2.wrapping_add(1));
                self.external.c.memory.set(trav.avl_stack().at(old_2), x);
                x = self.external.c.memory.get(x.avl_link().at(1));
            }
        } else {
            let mut y: Ptr<AvlNode> = Ptr::null();
            loop {
                if self.external.c.memory.get(trav.avl_height()) == 0 {
                    self.external.c.memory.set(trav.avl_node(), Ptr::null());
                    return Ptr::null();
                }
                y = x;
                self.external.c.memory.set(trav.avl_height(), self.external.c.memory.get(trav.avl_height()).wrapping_sub(1));
                x = self.external.c.memory.get(trav.avl_stack().at(self.external.c.memory.get(trav.avl_height())));
                if y != self.external.c.memory.get(x.avl_link()) {
                    break;
                }
            }
        }
        self.external.c.memory.set(trav.avl_node(), x);
        self.external.c.memory.get(x.avl_data())
    }

    fn avl_t_cur(&mut self, trav: Ptr<AvlTraverser>) -> Ptr<Void> {
        assert!(!trav.is_null());
        if !self.external.c.memory.get(trav.avl_node()).is_null() { self.external.c.memory.get(self.external.c.memory.get(trav.avl_node()).avl_data()) } else { Ptr::null() }
    }

    fn avl_t_replace(&mut self, trav: Ptr<AvlTraverser>, new: Ptr<Void>) -> Ptr<Void> {
        let mut old: Ptr<Void> = Ptr::null();
        assert!(!trav.is_null() && !self.external.c.memory.get(trav.avl_node()).is_null() && !new.is_null());
        old = self.external.c.memory.get(self.external.c.memory.get(trav.avl_node()).avl_data());
        self.external.c.memory.set(self.external.c.memory.get(trav.avl_node()).avl_data(), new);
        old
    }

    fn copy_error_recovery(&mut self, stack: Ptr<Ptr<AvlNode>>, mut height: i32, new: Ptr<AvlTable>, destroy: Function) {
        assert!(!stack.is_null() && height >= 0 && !new.is_null());
        while height > 2 {
            self.external.c.memory.set(self.external.c.memory.get(stack.at(height - 1)).avl_link().at(1), Ptr::null());
            height -= 2;
        }
        self.avl_destroy(new, destroy);
    }

    fn avl_copy(&mut self, org: Ptr<AvlTable>, copy: Function, destroy: Function, allocator: Ptr<LibavlAllocator>) -> Ptr<AvlTable> {
        let frame = self.external.c.memory.enter();
        let stack = self.external.c.memory.local::<Ptr<AvlNode>>(66);
        let org_head = self.external.c.memory.local::<AvlNode>(1);
        let mut height: i32 = 0;
        let mut new: Ptr<AvlTable> = Ptr::null();
        let mut x: Ptr<AvlNode> = Ptr::null();
        let mut y: Ptr<AvlNode> = Ptr::null();
        assert!(!org.is_null());
        new = self.avl_create(self.external.c.memory.get(org.avl_compare()), self.external.c.memory.get(org.avl_param()), if !allocator.is_null() { allocator } else { self.external.c.memory.get(org.avl_alloc()) });
        if new.is_null() {
            let result = Ptr::null();
            self.external.c.memory.leave(frame);
            return result;
        }
        self.external.c.memory.set(new.avl_count(), self.external.c.memory.get(org.avl_count()));
        if self.external.c.memory.get(new.avl_count()) == 0 {
            let result_2 = new;
            self.external.c.memory.leave(frame);
            return result_2;
        }
        self.external.c.memory.set(org_head.avl_link(), self.external.c.memory.get(org.avl_root()));
        x = org_head;
        y = new.avl_root().cast::<AvlNode>();
        loop {
            while !self.external.c.memory.get(x.avl_link()).is_null() {
                assert!(height < 66);
                let value = self.call_3(self.external.c.memory.get(self.external.c.memory.get(new.avl_alloc()).libavl_malloc()), self.external.c.memory.get(new.avl_alloc()), 32).cast::<AvlNode>();
                self.external.c.memory.set(y.avl_link(), value);
                if self.external.c.memory.get(y.avl_link()).is_null() {
                    if y != new.avl_root().cast::<AvlNode>() {
                        self.external.c.memory.set(y.avl_data(), Ptr::null());
                        self.external.c.memory.set(y.avl_link().at(1), Ptr::null());
                    }
                    self.copy_error_recovery(stack, height, new, destroy);
                    let result_3 = Ptr::null();
                    self.external.c.memory.leave(frame);
                    return result_3;
                }
                let old = height;
                height += 1;
                self.external.c.memory.set(stack.at(old), x);
                let old_2 = height;
                height += 1;
                self.external.c.memory.set(stack.at(old_2), y);
                x = self.external.c.memory.get(x.avl_link());
                y = self.external.c.memory.get(y.avl_link());
            }
            self.external.c.memory.set(y.avl_link(), Ptr::null());
            loop {
                self.external.c.memory.set(y.avl_balance(), self.external.c.memory.get(x.avl_balance()));
                if copy.is_null() {
                    self.external.c.memory.set(y.avl_data(), self.external.c.memory.get(x.avl_data()));
                } else {
                    let value_2 = self.call_6(copy, self.external.c.memory.get(x.avl_data()), self.external.c.memory.get(org.avl_param()));
                    self.external.c.memory.set(y.avl_data(), value_2);
                    if self.external.c.memory.get(y.avl_data()).is_null() {
                        self.external.c.memory.set(y.avl_link().at(1), Ptr::null());
                        self.copy_error_recovery(stack, height, new, destroy);
                        let result_4 = Ptr::null();
                        self.external.c.memory.leave(frame);
                        return result_4;
                    }
                }
                if !self.external.c.memory.get(x.avl_link().at(1)).is_null() {
                    let value_3 = self.call_3(self.external.c.memory.get(self.external.c.memory.get(new.avl_alloc()).libavl_malloc()), self.external.c.memory.get(new.avl_alloc()), 32).cast::<AvlNode>();
                    self.external.c.memory.set(y.avl_link().at(1), value_3);
                    if self.external.c.memory.get(y.avl_link().at(1)).is_null() {
                        self.copy_error_recovery(stack, height, new, destroy);
                        let result_5 = Ptr::null();
                        self.external.c.memory.leave(frame);
                        return result_5;
                    }
                    x = self.external.c.memory.get(x.avl_link().at(1));
                    y = self.external.c.memory.get(y.avl_link().at(1));
                    break;
                } else {
                    self.external.c.memory.set(y.avl_link().at(1), Ptr::null());
                }
                if height <= 2 {
                    let result_6 = new;
                    self.external.c.memory.leave(frame);
                    return result_6;
                }
                height -= 1;
                y = self.external.c.memory.get(stack.at(height));
                height -= 1;
                x = self.external.c.memory.get(stack.at(height));
            }
        }
        self.external.c.memory.leave(frame);
        unreachable!("C gives this no value")
    }

    pub(crate) fn avl_destroy(&mut self, tree: Ptr<AvlTable>, destroy: Function) {
        let mut p: Ptr<AvlNode> = Ptr::null();
        let mut q: Ptr<AvlNode> = Ptr::null();
        assert!(!tree.is_null());
        p = self.external.c.memory.get(tree.avl_root());
        while !p.is_null() {
            if self.external.c.memory.get(p.avl_link()).is_null() {
                q = self.external.c.memory.get(p.avl_link().at(1));
                if !destroy.is_null() && !self.external.c.memory.get(p.avl_data()).is_null() {
                    self.call_7(destroy, self.external.c.memory.get(p.avl_data()), self.external.c.memory.get(tree.avl_param()));
                }
                self.call_5(self.external.c.memory.get(self.external.c.memory.get(tree.avl_alloc()).libavl_free()), self.external.c.memory.get(tree.avl_alloc()), p.cast::<Void>());
            } else {
                q = self.external.c.memory.get(p.avl_link());
                self.external.c.memory.set(p.avl_link(), self.external.c.memory.get(q.avl_link().at(1)));
                self.external.c.memory.set(q.avl_link().at(1), p);
            }
            p = q;
        }
        self.call_5(self.external.c.memory.get(self.external.c.memory.get(tree.avl_alloc()).libavl_free()), self.external.c.memory.get(tree.avl_alloc()), tree.cast::<Void>());
    }

    pub(crate) fn avl_malloc(&mut self, allocator: Ptr<LibavlAllocator>, size: u64) -> Ptr<Void> {
        assert!(!allocator.is_null() && size > 0);
        self.external.c.memory.malloc(size)
    }

    pub(crate) fn avl_free(&mut self, allocator: Ptr<LibavlAllocator>, block_: Ptr<Void>) {
        assert!(!allocator.is_null() && !block_.is_null());
        self.external.c.memory.free(block_);
    }

    fn avl_assert_insert(&mut self, table: Ptr<AvlTable>, item: Ptr<Void>) {
        let p: Ptr<Ptr<Void>> = self.avl_probe(table, item);
        assert!(!p.is_null() && self.external.c.memory.get(p) == item);
    }

    fn avl_assert_delete(&mut self, table: Ptr<AvlTable>, item: Ptr<Void>) -> Ptr<Void> {
        let p: Ptr<Void> = self.avl_delete(table, item);
        assert!(!p.is_null());
        p
    }
}
