//! From `inftrees`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn inflate_table(&mut self, type_: u32, lens: Ptr<u16>, codes: u32, table: Ptr<Ptr<Code>>, bits: Ptr<u32>, work: Ptr<u16>) -> i32 {
        let frame = self.external.c.memory.enter();
        let here = self.external.c.memory.local::<Code>(1);
        let count = self.external.c.memory.local::<u16>(16);
        let offs = self.external.c.memory.local::<u16>(16);
        let mut len: u32 = 0;
        let mut sym: u32 = 0;
        let mut min: u32 = 0;
        let mut max: u32 = 0;
        let mut root: u32 = 0;
        let mut curr: u32 = 0;
        let mut drop: u32 = 0;
        let mut left: i32 = 0;
        let mut used: u32 = 0;
        let mut huff: u32 = 0;
        let mut incr: u32 = 0;
        let mut fill: u32 = 0;
        let mut low: u32 = 0;
        let mut mask: u32 = 0;
        let mut next: Ptr<Code> = Ptr::null();
        let mut base: Ptr<u16> = Ptr::null();
        let mut extra: Ptr<u16> = Ptr::null();
        let mut match_: u32 = 0;
        len = 0;
        while len <= 15 {
            self.external.c.memory.set(count.at(len), 0);
            len = len.wrapping_add(1);
        }
        sym = 0;
        while sym < codes {
            let place = count.at(self.external.c.memory.get(lens.at(sym)));
            self.external.c.memory.set(place, self.external.c.memory.get(place).wrapping_add(1));
            sym = sym.wrapping_add(1);
        }
        root = self.external.c.memory.get(bits);
        max = 15;
        'repeat: while max >= 1 {
            if self.external.c.memory.get(count.at(max)) as i32 != 0 {
                break 'repeat;
            }
            max = max.wrapping_sub(1);
        }
        if root > max {
            root = max;
        }
        if max == 0 {
            self.external.c.memory.set(here.op(), 64);
            self.external.c.memory.set(here.bits(), 1);
            self.external.c.memory.set(here.val(), 0);
            let old = self.external.c.memory.get(table);
            self.external.c.memory.set(table, old.at(1));
            self.external.c.memory.copy(old, here);
            let old_2 = self.external.c.memory.get(table);
            self.external.c.memory.set(table, old_2.at(1));
            self.external.c.memory.copy(old_2, here);
            self.external.c.memory.set(bits, 1);
            self.external.c.memory.leave(frame);
            return 0;
        }
        min = 1;
        'repeat_2: while min < max {
            if self.external.c.memory.get(count.at(min)) as i32 != 0 {
                break 'repeat_2;
            }
            min = min.wrapping_add(1);
        }
        if root < min {
            root = min;
        }
        left = 1;
        len = 1;
        while len <= 15 {
            left <<= 1;
            left -= self.external.c.memory.get(count.at(len)) as i32;
            if left < 0 {
                self.external.c.memory.leave(frame);
                return -1;
            }
            len = len.wrapping_add(1);
        }
        if left > 0 && (type_ == 0 || max != 1) {
            self.external.c.memory.leave(frame);
            return -1;
        }
        self.external.c.memory.set(offs.at(1), 0);
        len = 1;
        while len < 15 {
            self.external.c.memory.set(offs.at(len.wrapping_add(1)), (self.external.c.memory.get(offs.at(len)) as i32 + self.external.c.memory.get(count.at(len)) as i32) as u16);
            len = len.wrapping_add(1);
        }
        sym = 0;
        while sym < codes {
            if self.external.c.memory.get(lens.at(sym)) as i32 != 0 {
                let place_2 = offs.at(self.external.c.memory.get(lens.at(sym)));
                let old_3 = self.external.c.memory.get(place_2);
                self.external.c.memory.set(place_2, old_3.wrapping_add(1));
                self.external.c.memory.set(work.at(old_3), sym as u16);
            }
            sym = sym.wrapping_add(1);
        }
        match type_ {
            0 => {
                extra = work;
                base = extra;
                match_ = 20;
            }
            1 => {
                base = self.external.c.inflate_table_lbase;
                extra = self.external.c.inflate_table_lext;
                match_ = 257;
            }
            _ => {
                base = self.external.c.inflate_table_dbase;
                extra = self.external.c.inflate_table_dext;
                match_ = 0;
            }
        }
        huff = 0;
        sym = 0;
        len = min;
        next = self.external.c.memory.get(table);
        curr = root;
        drop = 0;
        low = 4294967295;
        used = 1_u32 << root;
        mask = used.wrapping_sub(1);
        if type_ == 1 && used > 852 || type_ == 2 && used > 592 {
            self.external.c.memory.leave(frame);
            return 1;
        }
        loop {
            self.external.c.memory.set(here.bits(), len.wrapping_sub(drop) as u8);
            if (self.external.c.memory.get(work.at(sym)) as u32).wrapping_add(1) < match_ {
                self.external.c.memory.set(here.op(), 0);
                self.external.c.memory.set(here.val(), self.external.c.memory.get(work.at(sym)));
            } else if self.external.c.memory.get(work.at(sym)) as u32 >= match_ {
                self.external.c.memory.set(here.op(), self.external.c.memory.get(extra.at((self.external.c.memory.get(work.at(sym)) as u32).wrapping_sub(match_))) as u8);
                self.external.c.memory.set(here.val(), self.external.c.memory.get(base.at((self.external.c.memory.get(work.at(sym)) as u32).wrapping_sub(match_))));
            } else {
                self.external.c.memory.set(here.op(), 96);
                self.external.c.memory.set(here.val(), 0);
            }
            incr = 1_u32 << len.wrapping_sub(drop);
            fill = 1_u32 << curr;
            min = fill;
            loop {
                fill = fill.wrapping_sub(incr);
                self.external.c.memory.copy(next.at((huff >> drop).wrapping_add(fill)), here);
                if fill == 0 {
                    break;
                }
            }
            incr = 1_u32 << len.wrapping_sub(1);
            while huff & incr != 0 {
                incr >>= 1;
            }
            if incr != 0 {
                huff &= incr.wrapping_sub(1);
                huff = huff.wrapping_add(incr);
            } else {
                huff = 0;
            }
            sym = sym.wrapping_add(1);
            let place_3 = count.at(len);
            self.external.c.memory.set(place_3, self.external.c.memory.get(place_3).wrapping_sub(1));
            if self.external.c.memory.get(place_3) as i32 == 0 {
                if len == max {
                    break;
                }
                len = self.external.c.memory.get(lens.at(self.external.c.memory.get(work.at(sym)))) as u32;
            }
            if len > root && huff & mask != low {
                if drop == 0 {
                    drop = root;
                }
                next = next.at(min);
                curr = len.wrapping_sub(drop);
                left = 1_i32 << curr;
                while curr.wrapping_add(drop) < max {
                    left -= self.external.c.memory.get(count.at(curr.wrapping_add(drop))) as i32;
                    if left <= 0 {
                        break;
                    }
                    curr = curr.wrapping_add(1);
                    left <<= 1;
                }
                used = used.wrapping_add(1_u32 << curr);
                if type_ == 1 && used > 852 || type_ == 2 && used > 592 {
                    self.external.c.memory.leave(frame);
                    return 1;
                }
                low = huff & mask;
                self.external.c.memory.set(self.external.c.memory.get(table).at(low).op(), curr as u8);
                self.external.c.memory.set(self.external.c.memory.get(table).at(low).bits(), root as u8);
                self.external.c.memory.set(self.external.c.memory.get(table).at(low).val(), next.since(self.external.c.memory.get(table)) as u16);
            }
        }
        if huff != 0 {
            self.external.c.memory.set(here.op(), 64);
            self.external.c.memory.set(here.bits(), len.wrapping_sub(drop) as u8);
            self.external.c.memory.set(here.val(), 0);
            self.external.c.memory.copy(next.at(huff), here);
        }
        self.external.c.memory.set(table, self.external.c.memory.get(table).at(used));
        self.external.c.memory.set(bits, root);
        self.external.c.memory.leave(frame);
        0
    }
}
