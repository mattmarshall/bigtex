//! From `trees`.

use crate::Tex;
use crate::system::search::tree;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    fn tr_static_init(&mut self) {

    }

    pub(crate) fn _tr_init(&mut self, s: Ptr<InternalState>) {
        self.tr_static_init();
        self.external.c.memory.set(s.l_desc().dyn_tree(), s.dyn_ltree());
        self.external.c.memory.set(s.l_desc().stat_desc(), self.external.c.static_l_desc);
        self.external.c.memory.set(s.d_desc().dyn_tree(), s.dyn_dtree());
        self.external.c.memory.set(s.d_desc().stat_desc(), self.external.c.static_d_desc);
        self.external.c.memory.set(s.bl_desc().dyn_tree(), s.bl_tree());
        self.external.c.memory.set(s.bl_desc().stat_desc(), self.external.c.static_bl_desc);
        self.external.c.memory.set(s.bi_buf(), 0);
        self.external.c.memory.set(s.bi_valid(), 0);
        self.init_block(s);
    }

    fn init_block(&mut self, s: Ptr<InternalState>) {
        let mut n: i32 = 0;
        n = 0;
        while n < 286 {
            self.external.c.memory.set(s.dyn_ltree().at(n).fc().freq(), 0);
            n += 1;
        }
        n = 0;
        while n < 30 {
            self.external.c.memory.set(s.dyn_dtree().at(n).fc().freq(), 0);
            n += 1;
        }
        n = 0;
        while n < 19 {
            self.external.c.memory.set(s.bl_tree().at(n).fc().freq(), 0);
            n += 1;
        }
        self.external.c.memory.set(s.dyn_ltree().at(256).fc().freq(), 1);
        self.external.c.memory.set(s.static_len(), 0);
        self.external.c.memory.set(s.opt_len(), 0);
        self.external.c.memory.set(s.matches(), 0);
        self.external.c.memory.set(s.sym_next(), 0);
    }

    fn pqdownheap(&mut self, s: Ptr<InternalState>, tree: Ptr<CtDataS>, mut k: i32) {
        let v: i32 = self.external.c.memory.get(s.heap().at(k));
        let mut j: i32 = k << 1;
        while j <= self.external.c.memory.get(s.heap_len()) {
            if j < self.external.c.memory.get(s.heap_len()) && ((self.external.c.memory.get(tree.at(self.external.c.memory.get(s.heap().at(j + 1))).fc().freq()) as i32) < self.external.c.memory.get(tree.at(self.external.c.memory.get(s.heap().at(j))).fc().freq()) as i32 || self.external.c.memory.get(tree.at(self.external.c.memory.get(s.heap().at(j + 1))).fc().freq()) as i32 == self.external.c.memory.get(tree.at(self.external.c.memory.get(s.heap().at(j))).fc().freq()) as i32 && (self.external.c.memory.get(s.depth().at(self.external.c.memory.get(s.heap().at(j + 1)))) as i32) <= self.external.c.memory.get(s.depth().at(self.external.c.memory.get(s.heap().at(j)))) as i32) {
                j += 1;
            }
            if (self.external.c.memory.get(tree.at(v).fc().freq()) as i32) < self.external.c.memory.get(tree.at(self.external.c.memory.get(s.heap().at(j))).fc().freq()) as i32 || self.external.c.memory.get(tree.at(v).fc().freq()) as i32 == self.external.c.memory.get(tree.at(self.external.c.memory.get(s.heap().at(j))).fc().freq()) as i32 && (self.external.c.memory.get(s.depth().at(v)) as i32) <= self.external.c.memory.get(s.depth().at(self.external.c.memory.get(s.heap().at(j)))) as i32 {
                break;
            }
            self.external.c.memory.set(s.heap().at(k), self.external.c.memory.get(s.heap().at(j)));
            k = j;
            j <<= 1;
        }
        self.external.c.memory.set(s.heap().at(k), v);
    }

    fn gen_bitlen(&mut self, s: Ptr<InternalState>, desc: Ptr<TreeDescS>) {
        let tree: Ptr<CtDataS> = self.external.c.memory.get(desc.dyn_tree());
        let max_code: i32 = self.external.c.memory.get(desc.max_code());
        let stree: Ptr<CtDataS> = self.external.c.memory.get(self.external.c.memory.get(desc.stat_desc()).static_tree());
        let extra: Ptr<i32> = self.external.c.memory.get(self.external.c.memory.get(desc.stat_desc()).extra_bits());
        let base: i32 = self.external.c.memory.get(self.external.c.memory.get(desc.stat_desc()).extra_base());
        let max_length: i32 = self.external.c.memory.get(self.external.c.memory.get(desc.stat_desc()).max_length());
        let mut h: i32 = 0;
        let mut n: i32 = 0;
        let mut m: i32 = 0;
        let mut bits: i32 = 0;
        let mut xbits: i32 = 0;
        let mut f: u16 = 0;
        let mut overflow: i32 = 0;
        bits = 0;
        while bits <= 15 {
            self.external.c.memory.set(s.bl_count().at(bits), 0);
            bits += 1;
        }
        self.external.c.memory.set(tree.at(self.external.c.memory.get(s.heap().at(self.external.c.memory.get(s.heap_max())))).dl().len(), 0);
        h = self.external.c.memory.get(s.heap_max()) + 1;
        while h < 573 {
            'step: {
                n = self.external.c.memory.get(s.heap().at(h));
                bits = self.external.c.memory.get(tree.at(self.external.c.memory.get(tree.at(n).dl().dad())).dl().len()) as i32 + 1;
                if bits > max_length {
                    bits = max_length;
                    overflow += 1;
                }
                self.external.c.memory.set(tree.at(n).dl().len(), bits as u16);
                if n > max_code {
                    break 'step;
                }
                let place = s.bl_count().at(bits);
                self.external.c.memory.set(place, self.external.c.memory.get(place).wrapping_add(1));
                xbits = 0;
                if n >= base {
                    xbits = self.external.c.memory.get(extra.at(n - base));
                }
                f = self.external.c.memory.get(tree.at(n).fc().freq());
                self.external.c.memory.set(s.opt_len(), self.external.c.memory.get(s.opt_len()).wrapping_add((f as u64).wrapping_mul((bits + xbits) as u32 as u64)));
                if !stree.is_null() {
                    self.external.c.memory.set(s.static_len(), self.external.c.memory.get(s.static_len()).wrapping_add((f as u64).wrapping_mul((self.external.c.memory.get(stree.at(n).dl().len()) as i32 + xbits) as u32 as u64)));
                }
            }
            h += 1;
        }
        if overflow == 0 {
            return;
        }
        loop {
            bits = max_length - 1;
            while self.external.c.memory.get(s.bl_count().at(bits)) as i32 == 0 {
                bits -= 1;
            }
            let place_2 = s.bl_count().at(bits);
            self.external.c.memory.set(place_2, self.external.c.memory.get(place_2).wrapping_sub(1));
            let place_3 = s.bl_count().at(bits + 1);
            self.external.c.memory.set(place_3, (self.external.c.memory.get(place_3) as i32 + 2) as u16);
            let place_4 = s.bl_count().at(max_length);
            self.external.c.memory.set(place_4, self.external.c.memory.get(place_4).wrapping_sub(1));
            overflow -= 2;
            if !(overflow > 0) {
                break;
            }
        }
        bits = max_length;
        while bits != 0 {
            n = self.external.c.memory.get(s.bl_count().at(bits)) as i32;
            while n != 0 {
                h -= 1;
                m = self.external.c.memory.get(s.heap().at(h));
                if m > max_code {
                    continue;
                }
                if self.external.c.memory.get(tree.at(m).dl().len()) as u32 != bits as u32 {
                    self.external.c.memory.set(s.opt_len(), self.external.c.memory.get(s.opt_len()).wrapping_add((bits as u64).wrapping_sub(self.external.c.memory.get(tree.at(m).dl().len()) as u64).wrapping_mul(self.external.c.memory.get(tree.at(m).fc().freq()) as u64)));
                    self.external.c.memory.set(tree.at(m).dl().len(), bits as u16);
                }
                n -= 1;
            }
            bits -= 1;
        }
    }

    fn gen_codes(&mut self, tree: Ptr<CtDataS>, max_code: i32, bl_count: Ptr<u16>) {
        let frame = self.external.c.memory.enter();
        let next_code = self.external.c.memory.local::<u16>(16);
        let mut code: u32 = 0;
        let mut bits: i32 = 0;
        let mut n: i32 = 0;
        bits = 1;
        while bits <= 15 {
            code = code.wrapping_add(self.external.c.memory.get(bl_count.at(bits - 1)) as u32) << 1;
            self.external.c.memory.set(next_code.at(bits), code as u16);
            bits += 1;
        }
        n = 0;
        while n <= max_code {
            'step: {
                let len: i32 = self.external.c.memory.get(tree.at(n).dl().len()) as i32;
                if len == 0 {
                    break 'step;
                }
                let place = next_code.at(len);
                let old = self.external.c.memory.get(place);
                self.external.c.memory.set(place, old.wrapping_add(1));
                let value = self.bi_reverse(old as u32, len) as u16;
                self.external.c.memory.set(tree.at(n).fc().code(), value);
            }
            n += 1;
        }
        self.external.c.memory.leave(frame);
    }

    fn build_tree(&mut self, s: Ptr<InternalState>, desc: Ptr<TreeDescS>) {
        let tree: Ptr<CtDataS> = self.external.c.memory.get(desc.dyn_tree());
        let stree: Ptr<CtDataS> = self.external.c.memory.get(self.external.c.memory.get(desc.stat_desc()).static_tree());
        let elems: i32 = self.external.c.memory.get(self.external.c.memory.get(desc.stat_desc()).elems());
        let mut n: i32 = 0;
        let mut m: i32 = 0;
        let mut max_code: i32 = -1;
        let mut node: i32 = 0;
        self.external.c.memory.set(s.heap_len(), 0);
        self.external.c.memory.set(s.heap_max(), 573);
        n = 0;
        while n < elems {
            if self.external.c.memory.get(tree.at(n).fc().freq()) as i32 != 0 {
                max_code = n;
                self.external.c.memory.set(s.heap_len(), self.external.c.memory.get(s.heap_len()) + 1);
                self.external.c.memory.set(s.heap().at(self.external.c.memory.get(s.heap_len())), max_code);
                self.external.c.memory.set(s.depth().at(n), 0);
            } else {
                self.external.c.memory.set(tree.at(n).dl().len(), 0);
            }
            n += 1;
        }
        while self.external.c.memory.get(s.heap_len()) < 2 {
            self.external.c.memory.set(s.heap_len(), self.external.c.memory.get(s.heap_len()) + 1);
            let value = if max_code < 2 {
                max_code += 1;
                max_code
            } else { 0 };
            self.external.c.memory.set(s.heap().at(self.external.c.memory.get(s.heap_len())), value);
            node = value;
            self.external.c.memory.set(tree.at(node).fc().freq(), 1);
            self.external.c.memory.set(s.depth().at(node), 0);
            self.external.c.memory.set(s.opt_len(), self.external.c.memory.get(s.opt_len()).wrapping_sub(1));
            if !stree.is_null() {
                self.external.c.memory.set(s.static_len(), self.external.c.memory.get(s.static_len()).wrapping_sub(self.external.c.memory.get(stree.at(node).dl().len()) as u64));
            }
        }
        self.external.c.memory.set(desc.max_code(), max_code);
        n = self.external.c.memory.get(s.heap_len()) / 2;
        while n >= 1 {
            self.pqdownheap(s, tree, n);
            n -= 1;
        }
        node = elems;
        loop {
            {
                n = self.external.c.memory.get(s.heap().at(1));
                let old = self.external.c.memory.get(s.heap_len());
                self.external.c.memory.set(s.heap_len(), old - 1);
                self.external.c.memory.set(s.heap().at(1), self.external.c.memory.get(s.heap().at(old)));
                self.pqdownheap(s, tree, 1);
            }
            m = self.external.c.memory.get(s.heap().at(1));
            self.external.c.memory.set(s.heap_max(), self.external.c.memory.get(s.heap_max()) - 1);
            self.external.c.memory.set(s.heap().at(self.external.c.memory.get(s.heap_max())), n);
            self.external.c.memory.set(s.heap_max(), self.external.c.memory.get(s.heap_max()) - 1);
            self.external.c.memory.set(s.heap().at(self.external.c.memory.get(s.heap_max())), m);
            self.external.c.memory.set(tree.at(node).fc().freq(), (self.external.c.memory.get(tree.at(n).fc().freq()) as i32 + self.external.c.memory.get(tree.at(m).fc().freq()) as i32) as u16);
            self.external.c.memory.set(s.depth().at(node), ((if self.external.c.memory.get(s.depth().at(n)) as i32 >= self.external.c.memory.get(s.depth().at(m)) as i32 { self.external.c.memory.get(s.depth().at(n)) as i32 } else { self.external.c.memory.get(s.depth().at(m)) as i32 }) + 1) as u8);
            let value_2 = node as u16;
            self.external.c.memory.set(tree.at(m).dl().dad(), value_2);
            self.external.c.memory.set(tree.at(n).dl().dad(), value_2);
            let old_2 = node;
            node += 1;
            self.external.c.memory.set(s.heap().at(1), old_2);
            self.pqdownheap(s, tree, 1);
            if !(self.external.c.memory.get(s.heap_len()) >= 2) {
                break;
            }
        }
        self.external.c.memory.set(s.heap_max(), self.external.c.memory.get(s.heap_max()) - 1);
        self.external.c.memory.set(s.heap().at(self.external.c.memory.get(s.heap_max())), self.external.c.memory.get(s.heap().at(1)));
        self.gen_bitlen(s, desc);
        self.gen_codes(tree, max_code, s.bl_count());
    }

    fn scan_tree(&mut self, s: Ptr<InternalState>, tree: Ptr<CtDataS>, max_code: i32) {
        let mut n: i32 = 0;
        let mut prevlen: i32 = -1;
        let mut curlen: i32 = 0;
        let mut nextlen: i32 = self.external.c.memory.get(tree.dl().len()) as i32;
        let mut count: i32 = 0;
        let mut max_count: i32 = 7;
        let mut min_count: i32 = 4;
        if nextlen == 0 {
            max_count = 138;
            min_count = 3;
        }
        self.external.c.memory.set(tree.at(max_code + 1).dl().len(), 65535);
        n = 0;
        while n <= max_code {
            'step: {
                curlen = nextlen;
                nextlen = self.external.c.memory.get(tree.at(n + 1).dl().len()) as i32;
                count += 1;
                if count < max_count && curlen == nextlen {
                    break 'step;
                } else if count < min_count {
                    let place = s.bl_tree().at(curlen).fc().freq();
                    self.external.c.memory.set(place, (self.external.c.memory.get(place) as i32 + count) as u16);
                } else if curlen != 0 {
                    if curlen != prevlen {
                        let place_2 = s.bl_tree().at(curlen).fc().freq();
                        self.external.c.memory.set(place_2, self.external.c.memory.get(place_2).wrapping_add(1));
                    }
                    let place_3 = s.bl_tree().at(16).fc().freq();
                    self.external.c.memory.set(place_3, self.external.c.memory.get(place_3).wrapping_add(1));
                } else if count <= 10 {
                    let place_4 = s.bl_tree().at(17).fc().freq();
                    self.external.c.memory.set(place_4, self.external.c.memory.get(place_4).wrapping_add(1));
                } else {
                    let place_5 = s.bl_tree().at(18).fc().freq();
                    self.external.c.memory.set(place_5, self.external.c.memory.get(place_5).wrapping_add(1));
                }
                count = 0;
                prevlen = curlen;
                if nextlen == 0 {
                    max_count = 138;
                    min_count = 3;
                } else if curlen == nextlen {
                    max_count = 6;
                    min_count = 3;
                } else {
                    max_count = 7;
                    min_count = 4;
                }
            }
            n += 1;
        }
    }

    fn send_tree(&mut self, s: Ptr<InternalState>, tree: Ptr<CtDataS>, max_code: i32) {
        let mut n: i32 = 0;
        let mut prevlen: i32 = -1;
        let mut curlen: i32 = 0;
        let mut nextlen: i32 = self.external.c.memory.get(tree.dl().len()) as i32;
        let mut count: i32 = 0;
        let mut max_count: i32 = 7;
        let mut min_count: i32 = 4;
        if nextlen == 0 {
            max_count = 138;
            min_count = 3;
        }
        n = 0;
        while n <= max_code {
            'step: {
                curlen = nextlen;
                nextlen = self.external.c.memory.get(tree.at(n + 1).dl().len()) as i32;
                count += 1;
                if count < max_count && curlen == nextlen {
                    break 'step;
                } else if count < min_count {
                    loop {
                        {
                            let len: i32 = self.external.c.memory.get(s.bl_tree().at(curlen).dl().len()) as i32;
                            if self.external.c.memory.get(s.bi_valid()) > 16 - len {
                                let val: i32 = self.external.c.memory.get(s.bl_tree().at(curlen).fc().code()) as i32;
                                self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | (val as u16 as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                                {
                                    {
                                        let old = self.external.c.memory.get(s.pending());
                                        self.external.c.memory.set(s.pending(), old.wrapping_add(1));
                                        self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old), (self.external.c.memory.get(s.bi_buf()) as i32 & 255) as u8);
                                    }
                                    {
                                        let old_2 = self.external.c.memory.get(s.pending());
                                        self.external.c.memory.set(s.pending(), old_2.wrapping_add(1));
                                        self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_2), (self.external.c.memory.get(s.bi_buf()) as i32 >> 8) as u8);
                                    }
                                }
                                self.external.c.memory.set(s.bi_buf(), (val as u16 as i32 >> 16 - self.external.c.memory.get(s.bi_valid())) as u16);
                                self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + (len - 16));
                            } else {
                                self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | (self.external.c.memory.get(s.bl_tree().at(curlen).fc().code()) as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                                self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + len);
                            }
                        }
                        count -= 1;
                        if count == 0 {
                            break;
                        }
                    }
                } else if curlen != 0 {
                    if curlen != prevlen {
                        {
                            let len: i32 = self.external.c.memory.get(s.bl_tree().at(curlen).dl().len()) as i32;
                            if self.external.c.memory.get(s.bi_valid()) > 16 - len {
                                let val: i32 = self.external.c.memory.get(s.bl_tree().at(curlen).fc().code()) as i32;
                                self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | (val as u16 as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                                {
                                    {
                                        let old_3 = self.external.c.memory.get(s.pending());
                                        self.external.c.memory.set(s.pending(), old_3.wrapping_add(1));
                                        self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_3), (self.external.c.memory.get(s.bi_buf()) as i32 & 255) as u8);
                                    }
                                    {
                                        let old_4 = self.external.c.memory.get(s.pending());
                                        self.external.c.memory.set(s.pending(), old_4.wrapping_add(1));
                                        self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_4), (self.external.c.memory.get(s.bi_buf()) as i32 >> 8) as u8);
                                    }
                                }
                                self.external.c.memory.set(s.bi_buf(), (val as u16 as i32 >> 16 - self.external.c.memory.get(s.bi_valid())) as u16);
                                self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + (len - 16));
                            } else {
                                self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | (self.external.c.memory.get(s.bl_tree().at(curlen).fc().code()) as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                                self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + len);
                            }
                        }
                        count -= 1;
                    }
                    {
                        let len: i32 = self.external.c.memory.get(s.bl_tree().at(16).dl().len()) as i32;
                        if self.external.c.memory.get(s.bi_valid()) > 16 - len {
                            let val: i32 = self.external.c.memory.get(s.bl_tree().at(16).fc().code()) as i32;
                            self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | (val as u16 as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                            {
                                {
                                    let old_5 = self.external.c.memory.get(s.pending());
                                    self.external.c.memory.set(s.pending(), old_5.wrapping_add(1));
                                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_5), (self.external.c.memory.get(s.bi_buf()) as i32 & 255) as u8);
                                }
                                {
                                    let old_6 = self.external.c.memory.get(s.pending());
                                    self.external.c.memory.set(s.pending(), old_6.wrapping_add(1));
                                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_6), (self.external.c.memory.get(s.bi_buf()) as i32 >> 8) as u8);
                                }
                            }
                            self.external.c.memory.set(s.bi_buf(), (val as u16 as i32 >> 16 - self.external.c.memory.get(s.bi_valid())) as u16);
                            self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + (len - 16));
                        } else {
                            self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | (self.external.c.memory.get(s.bl_tree().at(16).fc().code()) as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                            self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + len);
                        }
                    }
                    {
                        let len: i32 = 2;
                        if self.external.c.memory.get(s.bi_valid()) > 16 - len {
                            let val: i32 = count - 3;
                            self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | (val as u16 as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                            {
                                {
                                    let old_7 = self.external.c.memory.get(s.pending());
                                    self.external.c.memory.set(s.pending(), old_7.wrapping_add(1));
                                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_7), (self.external.c.memory.get(s.bi_buf()) as i32 & 255) as u8);
                                }
                                {
                                    let old_8 = self.external.c.memory.get(s.pending());
                                    self.external.c.memory.set(s.pending(), old_8.wrapping_add(1));
                                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_8), (self.external.c.memory.get(s.bi_buf()) as i32 >> 8) as u8);
                                }
                            }
                            self.external.c.memory.set(s.bi_buf(), (val as u16 as i32 >> 16 - self.external.c.memory.get(s.bi_valid())) as u16);
                            self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + (len - 16));
                        } else {
                            self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | ((count - 3) as u16 as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                            self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + len);
                        }
                    }
                } else if count <= 10 {
                    {
                        let len: i32 = self.external.c.memory.get(s.bl_tree().at(17).dl().len()) as i32;
                        if self.external.c.memory.get(s.bi_valid()) > 16 - len {
                            let val: i32 = self.external.c.memory.get(s.bl_tree().at(17).fc().code()) as i32;
                            self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | (val as u16 as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                            {
                                {
                                    let old_9 = self.external.c.memory.get(s.pending());
                                    self.external.c.memory.set(s.pending(), old_9.wrapping_add(1));
                                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_9), (self.external.c.memory.get(s.bi_buf()) as i32 & 255) as u8);
                                }
                                {
                                    let old_10 = self.external.c.memory.get(s.pending());
                                    self.external.c.memory.set(s.pending(), old_10.wrapping_add(1));
                                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_10), (self.external.c.memory.get(s.bi_buf()) as i32 >> 8) as u8);
                                }
                            }
                            self.external.c.memory.set(s.bi_buf(), (val as u16 as i32 >> 16 - self.external.c.memory.get(s.bi_valid())) as u16);
                            self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + (len - 16));
                        } else {
                            self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | (self.external.c.memory.get(s.bl_tree().at(17).fc().code()) as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                            self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + len);
                        }
                    }
                    {
                        let len: i32 = 3;
                        if self.external.c.memory.get(s.bi_valid()) > 16 - len {
                            let val: i32 = count - 3;
                            self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | (val as u16 as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                            {
                                {
                                    let old_11 = self.external.c.memory.get(s.pending());
                                    self.external.c.memory.set(s.pending(), old_11.wrapping_add(1));
                                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_11), (self.external.c.memory.get(s.bi_buf()) as i32 & 255) as u8);
                                }
                                {
                                    let old_12 = self.external.c.memory.get(s.pending());
                                    self.external.c.memory.set(s.pending(), old_12.wrapping_add(1));
                                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_12), (self.external.c.memory.get(s.bi_buf()) as i32 >> 8) as u8);
                                }
                            }
                            self.external.c.memory.set(s.bi_buf(), (val as u16 as i32 >> 16 - self.external.c.memory.get(s.bi_valid())) as u16);
                            self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + (len - 16));
                        } else {
                            self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | ((count - 3) as u16 as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                            self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + len);
                        }
                    }
                } else {
                    {
                        let len: i32 = self.external.c.memory.get(s.bl_tree().at(18).dl().len()) as i32;
                        if self.external.c.memory.get(s.bi_valid()) > 16 - len {
                            let val: i32 = self.external.c.memory.get(s.bl_tree().at(18).fc().code()) as i32;
                            self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | (val as u16 as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                            {
                                {
                                    let old_13 = self.external.c.memory.get(s.pending());
                                    self.external.c.memory.set(s.pending(), old_13.wrapping_add(1));
                                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_13), (self.external.c.memory.get(s.bi_buf()) as i32 & 255) as u8);
                                }
                                {
                                    let old_14 = self.external.c.memory.get(s.pending());
                                    self.external.c.memory.set(s.pending(), old_14.wrapping_add(1));
                                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_14), (self.external.c.memory.get(s.bi_buf()) as i32 >> 8) as u8);
                                }
                            }
                            self.external.c.memory.set(s.bi_buf(), (val as u16 as i32 >> 16 - self.external.c.memory.get(s.bi_valid())) as u16);
                            self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + (len - 16));
                        } else {
                            self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | (self.external.c.memory.get(s.bl_tree().at(18).fc().code()) as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                            self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + len);
                        }
                    }
                    {
                        let len: i32 = 7;
                        if self.external.c.memory.get(s.bi_valid()) > 16 - len {
                            let val: i32 = count - 11;
                            self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | (val as u16 as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                            {
                                {
                                    let old_15 = self.external.c.memory.get(s.pending());
                                    self.external.c.memory.set(s.pending(), old_15.wrapping_add(1));
                                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_15), (self.external.c.memory.get(s.bi_buf()) as i32 & 255) as u8);
                                }
                                {
                                    let old_16 = self.external.c.memory.get(s.pending());
                                    self.external.c.memory.set(s.pending(), old_16.wrapping_add(1));
                                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_16), (self.external.c.memory.get(s.bi_buf()) as i32 >> 8) as u8);
                                }
                            }
                            self.external.c.memory.set(s.bi_buf(), (val as u16 as i32 >> 16 - self.external.c.memory.get(s.bi_valid())) as u16);
                            self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + (len - 16));
                        } else {
                            self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | ((count - 11) as u16 as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                            self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + len);
                        }
                    }
                }
                count = 0;
                prevlen = curlen;
                if nextlen == 0 {
                    max_count = 138;
                    min_count = 3;
                } else if curlen == nextlen {
                    max_count = 6;
                    min_count = 3;
                } else {
                    max_count = 7;
                    min_count = 4;
                }
            }
            n += 1;
        }
    }

    fn build_bl_tree(&mut self, s: Ptr<InternalState>) -> i32 {
        let mut max_blindex: i32 = 0;
        self.scan_tree(s, s.dyn_ltree(), self.external.c.memory.get(s.l_desc().max_code()));
        self.scan_tree(s, s.dyn_dtree(), self.external.c.memory.get(s.d_desc().max_code()));
        self.build_tree(s, s.bl_desc());
        max_blindex = 18;
        'repeat: while max_blindex >= 3 {
            if self.external.c.memory.get(s.bl_tree().at(self.external.c.memory.get(self.external.c.bl_order.at(max_blindex))).dl().len()) as i32 != 0 {
                break 'repeat;
            }
            max_blindex -= 1;
        }
        self.external.c.memory.set(s.opt_len(), self.external.c.memory.get(s.opt_len()).wrapping_add(3_u64.wrapping_mul((max_blindex as u64).wrapping_add(1)).wrapping_add(5).wrapping_add(5).wrapping_add(4)));
        max_blindex
    }

    fn send_all_trees(&mut self, s: Ptr<InternalState>, lcodes: i32, dcodes: i32, blcodes: i32) {
        let mut rank: i32 = 0;
        {
            let len: i32 = 5;
            if self.external.c.memory.get(s.bi_valid()) > 16 - len {
                let val: i32 = lcodes - 257;
                self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | (val as u16 as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                {
                    {
                        let old = self.external.c.memory.get(s.pending());
                        self.external.c.memory.set(s.pending(), old.wrapping_add(1));
                        self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old), (self.external.c.memory.get(s.bi_buf()) as i32 & 255) as u8);
                    }
                    {
                        let old_2 = self.external.c.memory.get(s.pending());
                        self.external.c.memory.set(s.pending(), old_2.wrapping_add(1));
                        self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_2), (self.external.c.memory.get(s.bi_buf()) as i32 >> 8) as u8);
                    }
                }
                self.external.c.memory.set(s.bi_buf(), (val as u16 as i32 >> 16 - self.external.c.memory.get(s.bi_valid())) as u16);
                self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + (len - 16));
            } else {
                self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | ((lcodes - 257) as u16 as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + len);
            }
        }
        {
            let len: i32 = 5;
            if self.external.c.memory.get(s.bi_valid()) > 16 - len {
                let val: i32 = dcodes - 1;
                self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | (val as u16 as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                {
                    {
                        let old_3 = self.external.c.memory.get(s.pending());
                        self.external.c.memory.set(s.pending(), old_3.wrapping_add(1));
                        self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_3), (self.external.c.memory.get(s.bi_buf()) as i32 & 255) as u8);
                    }
                    {
                        let old_4 = self.external.c.memory.get(s.pending());
                        self.external.c.memory.set(s.pending(), old_4.wrapping_add(1));
                        self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_4), (self.external.c.memory.get(s.bi_buf()) as i32 >> 8) as u8);
                    }
                }
                self.external.c.memory.set(s.bi_buf(), (val as u16 as i32 >> 16 - self.external.c.memory.get(s.bi_valid())) as u16);
                self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + (len - 16));
            } else {
                self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | ((dcodes - 1) as u16 as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + len);
            }
        }
        {
            let len: i32 = 4;
            if self.external.c.memory.get(s.bi_valid()) > 16 - len {
                let val: i32 = blcodes - 4;
                self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | (val as u16 as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                {
                    {
                        let old_5 = self.external.c.memory.get(s.pending());
                        self.external.c.memory.set(s.pending(), old_5.wrapping_add(1));
                        self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_5), (self.external.c.memory.get(s.bi_buf()) as i32 & 255) as u8);
                    }
                    {
                        let old_6 = self.external.c.memory.get(s.pending());
                        self.external.c.memory.set(s.pending(), old_6.wrapping_add(1));
                        self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_6), (self.external.c.memory.get(s.bi_buf()) as i32 >> 8) as u8);
                    }
                }
                self.external.c.memory.set(s.bi_buf(), (val as u16 as i32 >> 16 - self.external.c.memory.get(s.bi_valid())) as u16);
                self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + (len - 16));
            } else {
                self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | ((blcodes - 4) as u16 as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + len);
            }
        }
        rank = 0;
        while rank < blcodes {
            {
                let len: i32 = 3;
                if self.external.c.memory.get(s.bi_valid()) > 16 - len {
                    let val: i32 = self.external.c.memory.get(s.bl_tree().at(self.external.c.memory.get(self.external.c.bl_order.at(rank))).dl().len()) as i32;
                    self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | (val as u16 as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                    {
                        {
                            let old_7 = self.external.c.memory.get(s.pending());
                            self.external.c.memory.set(s.pending(), old_7.wrapping_add(1));
                            self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_7), (self.external.c.memory.get(s.bi_buf()) as i32 & 255) as u8);
                        }
                        {
                            let old_8 = self.external.c.memory.get(s.pending());
                            self.external.c.memory.set(s.pending(), old_8.wrapping_add(1));
                            self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_8), (self.external.c.memory.get(s.bi_buf()) as i32 >> 8) as u8);
                        }
                    }
                    self.external.c.memory.set(s.bi_buf(), (val as u16 as i32 >> 16 - self.external.c.memory.get(s.bi_valid())) as u16);
                    self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + (len - 16));
                } else {
                    self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | (self.external.c.memory.get(s.bl_tree().at(self.external.c.memory.get(self.external.c.bl_order.at(rank))).dl().len()) as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                    self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + len);
                }
            }
            rank += 1;
        }
        self.send_tree(s, s.dyn_ltree(), lcodes - 1);
        self.send_tree(s, s.dyn_dtree(), dcodes - 1);
    }

    pub(crate) fn _tr_stored_block(&mut self, s: Ptr<InternalState>, buf: Ptr<i8>, stored_len: u64, last: i32) {
        {
            let len: i32 = 3;
            if self.external.c.memory.get(s.bi_valid()) > 16 - len {
                let val: i32 = 0 + last;
                self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | (val as u16 as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                {
                    {
                        let old = self.external.c.memory.get(s.pending());
                        self.external.c.memory.set(s.pending(), old.wrapping_add(1));
                        self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old), (self.external.c.memory.get(s.bi_buf()) as i32 & 255) as u8);
                    }
                    {
                        let old_2 = self.external.c.memory.get(s.pending());
                        self.external.c.memory.set(s.pending(), old_2.wrapping_add(1));
                        self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_2), (self.external.c.memory.get(s.bi_buf()) as i32 >> 8) as u8);
                    }
                }
                self.external.c.memory.set(s.bi_buf(), (val as u16 as i32 >> 16 - self.external.c.memory.get(s.bi_valid())) as u16);
                self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + (len - 16));
            } else {
                self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | ((0 + last) as u16 as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + len);
            }
        }
        self.bi_windup(s);
        {
            {
                let old_3 = self.external.c.memory.get(s.pending());
                self.external.c.memory.set(s.pending(), old_3.wrapping_add(1));
                self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_3), (stored_len as u16 as i32 & 255) as u8);
            }
            {
                let old_4 = self.external.c.memory.get(s.pending());
                self.external.c.memory.set(s.pending(), old_4.wrapping_add(1));
                self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_4), (stored_len as u16 as i32 >> 8) as u8);
            }
        }
        {
            {
                let old_5 = self.external.c.memory.get(s.pending());
                self.external.c.memory.set(s.pending(), old_5.wrapping_add(1));
                self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_5), (!stored_len as u16 as i32 & 255) as u8);
            }
            {
                let old_6 = self.external.c.memory.get(s.pending());
                self.external.c.memory.set(s.pending(), old_6.wrapping_add(1));
                self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_6), (!stored_len as u16 as i32 >> 8) as u8);
            }
        }
        if stored_len != 0 {
            self.external.c.memory.memcpy(self.external.c.memory.get(s.pending_buf()).at(self.external.c.memory.get(s.pending())).cast::<Void>(), buf.cast::<u8>().cast::<Void>(), stored_len);
        }
        self.external.c.memory.set(s.pending(), self.external.c.memory.get(s.pending()).wrapping_add(stored_len));
    }

    pub(crate) fn _tr_flush_bits(&mut self, s: Ptr<InternalState>) {
        self.bi_flush(s);
    }

    pub(crate) fn _tr_align(&mut self, s: Ptr<InternalState>) {
        {
            let len: i32 = 3;
            if self.external.c.memory.get(s.bi_valid()) > 16 - len {
                let val: i32 = 2;
                self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | (val as u16 as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                {
                    {
                        let old = self.external.c.memory.get(s.pending());
                        self.external.c.memory.set(s.pending(), old.wrapping_add(1));
                        self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old), (self.external.c.memory.get(s.bi_buf()) as i32 & 255) as u8);
                    }
                    {
                        let old_2 = self.external.c.memory.get(s.pending());
                        self.external.c.memory.set(s.pending(), old_2.wrapping_add(1));
                        self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_2), (self.external.c.memory.get(s.bi_buf()) as i32 >> 8) as u8);
                    }
                }
                self.external.c.memory.set(s.bi_buf(), (val as u16 as i32 >> 16 - self.external.c.memory.get(s.bi_valid())) as u16);
                self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + (len - 16));
            } else {
                self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | 2_i32 << self.external.c.memory.get(s.bi_valid())) as u16);
                self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + len);
            }
        }
        {
            let len: i32 = self.external.c.memory.get(self.external.c.static_ltree.at(256).dl().len()) as i32;
            if self.external.c.memory.get(s.bi_valid()) > 16 - len {
                let val: i32 = self.external.c.memory.get(self.external.c.static_ltree.at(256).fc().code()) as i32;
                self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | (val as u16 as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                {
                    {
                        let old_3 = self.external.c.memory.get(s.pending());
                        self.external.c.memory.set(s.pending(), old_3.wrapping_add(1));
                        self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_3), (self.external.c.memory.get(s.bi_buf()) as i32 & 255) as u8);
                    }
                    {
                        let old_4 = self.external.c.memory.get(s.pending());
                        self.external.c.memory.set(s.pending(), old_4.wrapping_add(1));
                        self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_4), (self.external.c.memory.get(s.bi_buf()) as i32 >> 8) as u8);
                    }
                }
                self.external.c.memory.set(s.bi_buf(), (val as u16 as i32 >> 16 - self.external.c.memory.get(s.bi_valid())) as u16);
                self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + (len - 16));
            } else {
                self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | (self.external.c.memory.get(self.external.c.static_ltree.at(256).fc().code()) as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + len);
            }
        }
        self.bi_flush(s);
    }

    pub(crate) fn _tr_flush_block(&mut self, s: Ptr<InternalState>, buf: Ptr<i8>, stored_len: u64, last: i32) {
        let mut opt_lenb: u64 = 0;
        let mut static_lenb: u64 = 0;
        let mut max_blindex: i32 = 0;
        if self.external.c.memory.get(s.level()) > 0 {
            if self.external.c.memory.get(self.external.c.memory.get(s.strm()).data_type()) == 2 {
                let value = self.detect_data_type(s);
                self.external.c.memory.set(self.external.c.memory.get(s.strm()).data_type(), value);
            }
            self.build_tree(s, s.l_desc());
            self.build_tree(s, s.d_desc());
            max_blindex = self.build_bl_tree(s);
            opt_lenb = self.external.c.memory.get(s.opt_len()).wrapping_add(3).wrapping_add(7) >> 3;
            static_lenb = self.external.c.memory.get(s.static_len()).wrapping_add(3).wrapping_add(7) >> 3;
            if static_lenb <= opt_lenb || self.external.c.memory.get(s.strategy()) == 4 {
                opt_lenb = static_lenb;
            }
        } else {
            static_lenb = stored_len.wrapping_add(5);
            opt_lenb = static_lenb;
        }
        if stored_len.wrapping_add(4) <= opt_lenb && !buf.is_null() {
            self._tr_stored_block(s, buf, stored_len, last);
        } else if static_lenb == opt_lenb {
            {
                let len: i32 = 3;
                if self.external.c.memory.get(s.bi_valid()) > 16 - len {
                    let val: i32 = 2 + last;
                    self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | (val as u16 as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                    {
                        {
                            let old = self.external.c.memory.get(s.pending());
                            self.external.c.memory.set(s.pending(), old.wrapping_add(1));
                            self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old), (self.external.c.memory.get(s.bi_buf()) as i32 & 255) as u8);
                        }
                        {
                            let old_2 = self.external.c.memory.get(s.pending());
                            self.external.c.memory.set(s.pending(), old_2.wrapping_add(1));
                            self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_2), (self.external.c.memory.get(s.bi_buf()) as i32 >> 8) as u8);
                        }
                    }
                    self.external.c.memory.set(s.bi_buf(), (val as u16 as i32 >> 16 - self.external.c.memory.get(s.bi_valid())) as u16);
                    self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + (len - 16));
                } else {
                    self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | ((2 + last) as u16 as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                    self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + len);
                }
            }
            self.compress_block(s, self.external.c.static_ltree, self.external.c.static_dtree);
        } else {
            {
                let len: i32 = 3;
                if self.external.c.memory.get(s.bi_valid()) > 16 - len {
                    let val: i32 = 4 + last;
                    self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | (val as u16 as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                    {
                        {
                            let old_3 = self.external.c.memory.get(s.pending());
                            self.external.c.memory.set(s.pending(), old_3.wrapping_add(1));
                            self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_3), (self.external.c.memory.get(s.bi_buf()) as i32 & 255) as u8);
                        }
                        {
                            let old_4 = self.external.c.memory.get(s.pending());
                            self.external.c.memory.set(s.pending(), old_4.wrapping_add(1));
                            self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_4), (self.external.c.memory.get(s.bi_buf()) as i32 >> 8) as u8);
                        }
                    }
                    self.external.c.memory.set(s.bi_buf(), (val as u16 as i32 >> 16 - self.external.c.memory.get(s.bi_valid())) as u16);
                    self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + (len - 16));
                } else {
                    self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | ((4 + last) as u16 as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                    self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + len);
                }
            }
            self.send_all_trees(s, self.external.c.memory.get(s.l_desc().max_code()) + 1, self.external.c.memory.get(s.d_desc().max_code()) + 1, max_blindex + 1);
            self.compress_block(s, s.dyn_ltree(), s.dyn_dtree());
        }
        self.init_block(s);
        if last != 0 {
            self.bi_windup(s);
        }
    }

    fn compress_block(&mut self, s: Ptr<InternalState>, ltree: Ptr<CtDataS>, dtree: Ptr<CtDataS>) {
        let mut dist: u32 = 0;
        let mut lc: i32 = 0;
        let mut sx: u32 = 0;
        let mut code: u32 = 0;
        let mut extra: i32 = 0;
        if self.external.c.memory.get(s.sym_next()) != 0 {
            loop {
                let old = sx;
                sx = old.wrapping_add(1);
                dist = (self.external.c.memory.get(self.external.c.memory.get(s.sym_buf()).at(old)) as i32 & 255) as u32;
                let old_2 = sx;
                sx = old_2.wrapping_add(1);
                dist = dist.wrapping_add(((self.external.c.memory.get(self.external.c.memory.get(s.sym_buf()).at(old_2)) as i32 & 255) as u32) << 8);
                let old_3 = sx;
                sx = old_3.wrapping_add(1);
                lc = self.external.c.memory.get(self.external.c.memory.get(s.sym_buf()).at(old_3)) as i32;
                if dist == 0 {
                    {
                        let len: i32 = self.external.c.memory.get(ltree.at(lc).dl().len()) as i32;
                        if self.external.c.memory.get(s.bi_valid()) > 16 - len {
                            let val: i32 = self.external.c.memory.get(ltree.at(lc).fc().code()) as i32;
                            self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | (val as u16 as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                            {
                                {
                                    let old_4 = self.external.c.memory.get(s.pending());
                                    self.external.c.memory.set(s.pending(), old_4.wrapping_add(1));
                                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_4), (self.external.c.memory.get(s.bi_buf()) as i32 & 255) as u8);
                                }
                                {
                                    let old_5 = self.external.c.memory.get(s.pending());
                                    self.external.c.memory.set(s.pending(), old_5.wrapping_add(1));
                                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_5), (self.external.c.memory.get(s.bi_buf()) as i32 >> 8) as u8);
                                }
                            }
                            self.external.c.memory.set(s.bi_buf(), (val as u16 as i32 >> 16 - self.external.c.memory.get(s.bi_valid())) as u16);
                            self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + (len - 16));
                        } else {
                            self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | (self.external.c.memory.get(ltree.at(lc).fc().code()) as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                            self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + len);
                        }
                    }
                } else {
                    code = self.external.c.memory.get(self.external.c._length_code.at(lc)) as u32;
                    {
                        let len: i32 = self.external.c.memory.get(ltree.at(code.wrapping_add(256).wrapping_add(1)).dl().len()) as i32;
                        if self.external.c.memory.get(s.bi_valid()) > 16 - len {
                            let val: i32 = self.external.c.memory.get(ltree.at(code.wrapping_add(256).wrapping_add(1)).fc().code()) as i32;
                            self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | (val as u16 as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                            {
                                {
                                    let old_6 = self.external.c.memory.get(s.pending());
                                    self.external.c.memory.set(s.pending(), old_6.wrapping_add(1));
                                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_6), (self.external.c.memory.get(s.bi_buf()) as i32 & 255) as u8);
                                }
                                {
                                    let old_7 = self.external.c.memory.get(s.pending());
                                    self.external.c.memory.set(s.pending(), old_7.wrapping_add(1));
                                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_7), (self.external.c.memory.get(s.bi_buf()) as i32 >> 8) as u8);
                                }
                            }
                            self.external.c.memory.set(s.bi_buf(), (val as u16 as i32 >> 16 - self.external.c.memory.get(s.bi_valid())) as u16);
                            self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + (len - 16));
                        } else {
                            self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | (self.external.c.memory.get(ltree.at(code.wrapping_add(256).wrapping_add(1)).fc().code()) as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                            self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + len);
                        }
                    }
                    extra = self.external.c.memory.get(self.external.c.extra_lbits.at(code));
                    if extra != 0 {
                        lc -= self.external.c.memory.get(self.external.c.base_length.at(code));
                        {
                            let len: i32 = extra;
                            if self.external.c.memory.get(s.bi_valid()) > 16 - len {
                                let val: i32 = lc;
                                self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | (val as u16 as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                                {
                                    {
                                        let old_8 = self.external.c.memory.get(s.pending());
                                        self.external.c.memory.set(s.pending(), old_8.wrapping_add(1));
                                        self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_8), (self.external.c.memory.get(s.bi_buf()) as i32 & 255) as u8);
                                    }
                                    {
                                        let old_9 = self.external.c.memory.get(s.pending());
                                        self.external.c.memory.set(s.pending(), old_9.wrapping_add(1));
                                        self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_9), (self.external.c.memory.get(s.bi_buf()) as i32 >> 8) as u8);
                                    }
                                }
                                self.external.c.memory.set(s.bi_buf(), (val as u16 as i32 >> 16 - self.external.c.memory.get(s.bi_valid())) as u16);
                                self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + (len - 16));
                            } else {
                                self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | (lc as u16 as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                                self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + len);
                            }
                        }
                    }
                    dist = dist.wrapping_sub(1);
                    code = (if dist < 256 { self.external.c.memory.get(self.external.c._dist_code.at(dist)) as i32 } else { self.external.c.memory.get(self.external.c._dist_code.at(256_u32.wrapping_add(dist >> 7))) as i32 }) as u32;
                    {
                        let len: i32 = self.external.c.memory.get(dtree.at(code).dl().len()) as i32;
                        if self.external.c.memory.get(s.bi_valid()) > 16 - len {
                            let val: i32 = self.external.c.memory.get(dtree.at(code).fc().code()) as i32;
                            self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | (val as u16 as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                            {
                                {
                                    let old_10 = self.external.c.memory.get(s.pending());
                                    self.external.c.memory.set(s.pending(), old_10.wrapping_add(1));
                                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_10), (self.external.c.memory.get(s.bi_buf()) as i32 & 255) as u8);
                                }
                                {
                                    let old_11 = self.external.c.memory.get(s.pending());
                                    self.external.c.memory.set(s.pending(), old_11.wrapping_add(1));
                                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_11), (self.external.c.memory.get(s.bi_buf()) as i32 >> 8) as u8);
                                }
                            }
                            self.external.c.memory.set(s.bi_buf(), (val as u16 as i32 >> 16 - self.external.c.memory.get(s.bi_valid())) as u16);
                            self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + (len - 16));
                        } else {
                            self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | (self.external.c.memory.get(dtree.at(code).fc().code()) as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                            self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + len);
                        }
                    }
                    extra = self.external.c.memory.get(self.external.c.extra_dbits.at(code));
                    if extra != 0 {
                        dist = dist.wrapping_sub(self.external.c.memory.get(self.external.c.base_dist.at(code)) as u32);
                        {
                            let len: i32 = extra;
                            if self.external.c.memory.get(s.bi_valid()) > 16 - len {
                                let val: i32 = dist as i32;
                                self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | (val as u16 as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                                {
                                    {
                                        let old_12 = self.external.c.memory.get(s.pending());
                                        self.external.c.memory.set(s.pending(), old_12.wrapping_add(1));
                                        self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_12), (self.external.c.memory.get(s.bi_buf()) as i32 & 255) as u8);
                                    }
                                    {
                                        let old_13 = self.external.c.memory.get(s.pending());
                                        self.external.c.memory.set(s.pending(), old_13.wrapping_add(1));
                                        self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_13), (self.external.c.memory.get(s.bi_buf()) as i32 >> 8) as u8);
                                    }
                                }
                                self.external.c.memory.set(s.bi_buf(), (val as u16 as i32 >> 16 - self.external.c.memory.get(s.bi_valid())) as u16);
                                self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + (len - 16));
                            } else {
                                self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | (dist as u16 as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                                self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + len);
                            }
                        }
                    }
                }
                if !(sx < self.external.c.memory.get(s.sym_next())) {
                    break;
                }
            }
        }
        {
            let len: i32 = self.external.c.memory.get(ltree.at(256).dl().len()) as i32;
            if self.external.c.memory.get(s.bi_valid()) > 16 - len {
                let val: i32 = self.external.c.memory.get(ltree.at(256).fc().code()) as i32;
                self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | (val as u16 as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                {
                    {
                        let old_14 = self.external.c.memory.get(s.pending());
                        self.external.c.memory.set(s.pending(), old_14.wrapping_add(1));
                        self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_14), (self.external.c.memory.get(s.bi_buf()) as i32 & 255) as u8);
                    }
                    {
                        let old_15 = self.external.c.memory.get(s.pending());
                        self.external.c.memory.set(s.pending(), old_15.wrapping_add(1));
                        self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_15), (self.external.c.memory.get(s.bi_buf()) as i32 >> 8) as u8);
                    }
                }
                self.external.c.memory.set(s.bi_buf(), (val as u16 as i32 >> 16 - self.external.c.memory.get(s.bi_valid())) as u16);
                self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + (len - 16));
            } else {
                self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 | (self.external.c.memory.get(ltree.at(256).fc().code()) as i32) << self.external.c.memory.get(s.bi_valid())) as u16);
                self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) + len);
            }
        }
    }

    fn detect_data_type(&mut self, s: Ptr<InternalState>) -> i32 {
        let mut block_mask: u64 = 4093624447;
        let mut n: i32 = 0;
        n = 0;
        while n <= 31 {
            if block_mask & 1 != 0 && self.external.c.memory.get(s.dyn_ltree().at(n).fc().freq()) as i32 != 0 {
                return 0;
            }
            n += 1;
            block_mask >>= 1;
        }
        if self.external.c.memory.get(s.dyn_ltree().at(9).fc().freq()) as i32 != 0 || self.external.c.memory.get(s.dyn_ltree().at(10).fc().freq()) as i32 != 0 || self.external.c.memory.get(s.dyn_ltree().at(13).fc().freq()) as i32 != 0 {
            return 1;
        }
        n = 32;
        while n < 256 {
            if self.external.c.memory.get(s.dyn_ltree().at(n).fc().freq()) as i32 != 0 {
                return 1;
            }
            n += 1;
        }
        0
    }

    fn bi_reverse(&mut self, mut code: u32, mut len: i32) -> u32 {
        let mut res: u32 = 0;
        loop {
            res |= code & 1;
            code >>= 1;
            res <<= 1;
            len -= 1;
            if !(len > 0) {
                break;
            }
        }
        res >> 1
    }

    fn bi_flush(&mut self, s: Ptr<InternalState>) {
        if self.external.c.memory.get(s.bi_valid()) == 16 {
            {
                {
                    let old = self.external.c.memory.get(s.pending());
                    self.external.c.memory.set(s.pending(), old.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old), (self.external.c.memory.get(s.bi_buf()) as i32 & 255) as u8);
                }
                {
                    let old_2 = self.external.c.memory.get(s.pending());
                    self.external.c.memory.set(s.pending(), old_2.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_2), (self.external.c.memory.get(s.bi_buf()) as i32 >> 8) as u8);
                }
            }
            self.external.c.memory.set(s.bi_buf(), 0);
            self.external.c.memory.set(s.bi_valid(), 0);
        } else if self.external.c.memory.get(s.bi_valid()) >= 8 {
            {
                let old_3 = self.external.c.memory.get(s.pending());
                self.external.c.memory.set(s.pending(), old_3.wrapping_add(1));
                self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_3), self.external.c.memory.get(s.bi_buf()) as u8);
            }
            self.external.c.memory.set(s.bi_buf(), (self.external.c.memory.get(s.bi_buf()) as i32 >> 8) as u16);
            self.external.c.memory.set(s.bi_valid(), self.external.c.memory.get(s.bi_valid()) - 8);
        }
    }

    fn bi_windup(&mut self, s: Ptr<InternalState>) {
        if self.external.c.memory.get(s.bi_valid()) > 8 {
            {
                {
                    let old = self.external.c.memory.get(s.pending());
                    self.external.c.memory.set(s.pending(), old.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old), (self.external.c.memory.get(s.bi_buf()) as i32 & 255) as u8);
                }
                {
                    let old_2 = self.external.c.memory.get(s.pending());
                    self.external.c.memory.set(s.pending(), old_2.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_2), (self.external.c.memory.get(s.bi_buf()) as i32 >> 8) as u8);
                }
            }
        } else if self.external.c.memory.get(s.bi_valid()) > 0 {
            {
                let old_3 = self.external.c.memory.get(s.pending());
                self.external.c.memory.set(s.pending(), old_3.wrapping_add(1));
                self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_3), self.external.c.memory.get(s.bi_buf()) as u8);
            }
        }
        self.external.c.memory.set(s.bi_buf(), 0);
        self.external.c.memory.set(s.bi_valid(), 0);
    }
}
